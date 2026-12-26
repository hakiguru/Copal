//! Slices a project and writes the printer file.

use std::fs::File;
use std::io::{BufWriter, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};

use copal_core::presets::{PrintSettings, Printer, SupportSettings};
use copal_core::time::DateTime;
use copal_core::{Document, library};
pub use copal_slice::SectionQuad;
use copal_slice::{Raster, Slicer, cross_section, section_quads};
use glam::Vec3;
use rayon::prelude::*;

use crate::goo::{self, Header, LayerDef, LayerEncoder, Preview};
use crate::thumbnail;

#[derive(Debug, thiserror::Error)]
pub enum ExportError {
    #[error("choose a printer first (project.set_printer)")]
    NoPrinter,
    #[error("unknown printer `{0}`")]
    UnknownPrinter(String),
    #[error("Copal can not write `.{0}` files yet")]
    UnsupportedFormat(String),
    #[error(
        "Copal writes .{format} {written}, this printer reads {wanted}. Fix `format_version` in \
         the printer file if that is wrong"
    )]
    UnsupportedVersion {
        format: String,
        written: &'static str,
        wanted: String,
    },
    #[error("these print settings can not be printed: {0}")]
    BadSettings(String),
    #[error("there is nothing to slice: the plate is empty")]
    Empty,
    #[error("`{0}` is outside the build plate")]
    OutsidePlate(String),
    #[error("`{0}` is taller than the printer can build")]
    TooTall(String),
    #[error("`{0}` floats above the plate without supports: add supports or drop it to the plate")]
    Floating(String),
    #[error("cancelled")]
    Cancelled,
    #[error("could not write the file: {0}")]
    Io(#[from] std::io::Error),
}

/// What was written.
#[derive(Debug, Clone, PartialEq)]
pub struct ExportReport {
    pub path: PathBuf,
    pub layers: u32,
    pub height_mm: f32,
    pub volume_ml: f32,
    pub weight_g: f32,
    /// Price of the resin, when the resin price is known (see `CostSettings`).
    pub price: Option<f32>,
    /// Currency of the price.
    pub currency: String,
    pub print_time_s: f32,
    pub file_bytes: u64,
    /// The big preview as RGB, for the print history.
    pub preview_rgb: Vec<u8>,
    pub preview_size: u32,
}

/// The triangles of a scene in plate coordinates, by what they do in a slice.
#[derive(Debug, Clone, Default)]
pub struct SceneTriangles {
    /// The models. Shells that overlap count once.
    pub body: Vec<[Vec3; 3]>,
    /// Hollows and drain holes, inside out: removed from the models.
    pub cuts: Vec<[Vec3; 3]>,
    /// Supports and rafts: printed whatever the cuts say.
    pub keep: Vec<[Vec3; 3]>,
}

impl SceneTriangles {
    /// What you see from outside: models and supports.
    pub fn visible(&self) -> Vec<[Vec3; 3]> {
        let mut v = self.body.clone();
        v.extend_from_slice(&self.keep);
        v
    }
}

/// Every triangle of every object, in plate coordinates.
/// Seen from below the plate: the plate itself and the outline of the base of the supports,
/// as flat triangles at z = 0. The plate hides everything that stands on it.
pub fn plate_from_below(doc: &Document, line_mm: f32) -> (Vec<[Vec3; 3]>, Vec<[Vec3; 3]>) {
    let v = doc.build_volume();
    let (w, d) = (v.x / 2.0, v.y / 2.0);
    let plate = vec![
        [
            Vec3::new(-w, -d, 0.0),
            Vec3::new(w, -d, 0.0),
            Vec3::new(w, d, 0.0),
        ],
        [
            Vec3::new(-w, -d, 0.0),
            Vec3::new(w, d, 0.0),
            Vec3::new(-w, d, 0.0),
        ],
    ];
    let mut lines = Vec::new();
    for o in doc.objects() {
        let Some(set) = &o.prep.supports else {
            continue;
        };
        let shift = o.transform.translation.truncate();
        for [a, b] in set.base_outline() {
            let (a, b) = (a + shift, b + shift);
            let dir = (b - a).normalize_or_zero();
            if dir == glam::Vec2::ZERO {
                continue;
            }
            let side = dir.perp() * (line_mm / 2.0);
            let (p, q, r, t) = (a - side, b - side, b + side, a + side);
            lines.push([p.extend(0.0), q.extend(0.0), r.extend(0.0)]);
            lines.push([p.extend(0.0), r.extend(0.0), t.extend(0.0)]);
        }
    }
    (plate, lines)
}

pub fn scene_triangles(doc: &Document) -> SceneTriangles {
    let mut out = SceneTriangles::default();
    for o in doc.objects() {
        object_triangles(o, &doc.settings.supports, &mut out);
    }
    out
}

fn mesh_triangles(m: &copal_core::supports::Mesh, out: &mut Vec<[Vec3; 3]>) {
    out.extend(
        m.triangles
            .iter()
            .map(|t| t.map(|i| m.positions[i as usize])),
    );
}

/// Everything one object adds to the slices: the model, its hollow inside (inside out), drain
/// holes (inside out) and its supports with the raft.
pub fn object_triangles(
    o: &copal_core::SceneObject,
    supports: &SupportSettings,
    out: &mut SceneTriangles,
) {
    let m = o.transform.matrix();
    let flip = m.determinant() < 0.0;
    let placed = |mesh: &copal_core::supports::Mesh, out: &mut Vec<[Vec3; 3]>| {
        let p: Vec<Vec3> = mesh
            .positions
            .iter()
            .map(|v| m.transform_point3(*v))
            .collect();
        out.extend(mesh.triangles.iter().map(|t| {
            let (a, b, c) = (p[t[0] as usize], p[t[1] as usize], p[t[2] as usize]);
            // A mirrored object turns its triangles inside out; turn them back.
            if flip { [a, c, b] } else { [a, b, c] }
        }));
    };
    placed(&o.mesh, &mut out.body);
    if let Some(c) = &o.prep.cavity {
        placed(c, &mut out.cuts);
    }
    for h in &o.prep.holes {
        let point = m.transform_point3(h.point);
        let dir = m.transform_vector3(h.dir).normalize_or(Vec3::NEG_Z);
        let hole = copal_core::supports::hollow::drain_hole(point, dir, h.diameter, h.depth);
        mesh_triangles(&hole, &mut out.cuts);
    }
    if let Some(s) = &o.prep.supports {
        mesh_triangles(
            &copal_core::supports::build_mesh(s, o.transform.translation, supports).mesh,
            &mut out.keep,
        );
    }
}

/// Bounds of what an object prints, supports and raft included.
pub fn object_print_bounds(
    o: &copal_core::SceneObject,
    supports: &SupportSettings,
) -> Option<(Vec3, Vec3)> {
    let mut b = o.world_bounds().map(|b| (b.min, b.max))?;
    if let Some(s) = &o.prep.supports {
        let mesh = copal_core::supports::build_mesh(s, o.transform.translation, supports);
        if let Some(sb) = mesh.mesh.bounds() {
            b = (b.0.min(sb.min), b.1.max(sb.max));
        }
    }
    Some(b)
}

/// Triangles of a mesh in plate coordinates. A mirrored object turns its triangles inside out;
/// turn them back.
fn placed(
    mesh: &copal_core::supports::Mesh,
    m: glam::Mat4,
) -> impl Iterator<Item = [Vec3; 3]> + '_ {
    let flip = m.determinant() < 0.0;
    mesh.triangles.iter().map(move |t| {
        let (a, b, c) = (
            m.transform_point3(mesh.positions[t[0] as usize]),
            m.transform_point3(mesh.positions[t[1] as usize]),
            m.transform_point3(mesh.positions[t[2] as usize]),
        );
        if flip { [a, c, b] } else { [a, b, c] }
    })
}

/// The flat faces that close a cut through one object at height `z`: what the layer there looks
/// like. The first list is the model with its hollow and drain holes cut out, the second its
/// supports. `support_mesh` is the object's support mesh with the matrix that puts it on the
/// plate, if it has supports. `max_pixels` is the resolution of the section along its longer
/// side; the faces are exact for a model that fills it.
///
/// The 3D view draws these where its layer slider cuts, so a solid model looks solid.
pub fn object_cut_faces(
    o: &copal_core::SceneObject,
    support_mesh: Option<(&copal_core::supports::Mesh, glam::Mat4)>,
    z: f32,
    max_pixels: u32,
) -> (Vec<SectionQuad>, Vec<SectionQuad>) {
    let Some(bounds) = o.world_bounds() else {
        return (Vec::new(), Vec::new());
    };
    let (mut lo, mut hi) = (bounds.min.truncate(), bounds.max.truncate());
    if let Some((mesh, m)) = support_mesh
        && let Some(b) = mesh.bounds()
    {
        let (a, c) = (m.transform_point3(b.min), m.transform_point3(b.max));
        lo = lo.min(a.truncate().min(c.truncate()));
        hi = hi.max(a.truncate().max(c.truncate()));
    }
    let raster = Raster::window(lo, hi, max_pixels, 0.05);
    let m = o.transform.matrix();
    let holes: Vec<copal_core::supports::Mesh> = o
        .prep
        .holes
        .iter()
        .map(|h| {
            copal_core::supports::hollow::drain_hole(
                m.transform_point3(h.point),
                m.transform_vector3(h.dir).normalize_or(Vec3::NEG_Z),
                h.diameter,
                h.depth,
            )
        })
        .collect();
    let cuts = o
        .prep
        .cavity
        .as_deref()
        .into_iter()
        .flat_map(|c| placed(c, m))
        .chain(holes.iter().flat_map(|h| placed(h, glam::Mat4::IDENTITY)));
    let (image, _) = cross_section(placed(&o.mesh, m), cuts, std::iter::empty(), &raster, z, 4);
    let model = section_quads(&image, &raster, z);
    let keep = match support_mesh {
        Some((mesh, m)) => {
            let (image, _) = cross_section(
                std::iter::empty(),
                std::iter::empty(),
                placed(mesh, m),
                &raster,
                z,
                4,
            );
            section_quads(&image, &raster, z)
        }
        None => Vec::new(),
    };
    (model, keep)
}

/// [`object_cut_faces`] for an object as it is in the document: its support mesh is built here,
/// in plate coordinates.
pub fn cut_faces(
    o: &copal_core::SceneObject,
    supports: &SupportSettings,
    z: f32,
    max_pixels: u32,
) -> (Vec<SectionQuad>, Vec<SectionQuad>) {
    let mesh = o.prep.supports.as_ref().map(|s| {
        copal_core::supports::build_mesh(s, o.transform.translation, supports)
            .mesh
            .clone()
    });
    object_cut_faces(
        o,
        mesh.as_ref().map(|m| (m, glam::Mat4::IDENTITY)),
        z,
        max_pixels,
    )
}

/// The printer of the project, or an error saying what is missing.
pub fn project_printer(doc: &Document) -> Result<Printer, ExportError> {
    let id = doc.printer.as_deref().ok_or(ExportError::NoPrinter)?;
    library()
        .printer(id)
        .cloned()
        .ok_or_else(|| ExportError::UnknownPrinter(id.to_string()))
}

/// Checks that every object fits on the plate.
pub fn check_fits(doc: &Document, printer: &Printer) -> Result<(), ExportError> {
    if doc.objects().is_empty() {
        return Err(ExportError::Empty);
    }
    let [w, d, h] = printer.volume_mm();
    let eps = 1e-3;
    for o in doc.objects() {
        let Some((min, max)) = object_print_bounds(o, &doc.settings.supports) else {
            continue;
        };
        if min.x < -w / 2.0 - eps
            || max.x > w / 2.0 + eps
            || min.y < -d / 2.0 - eps
            || max.y > d / 2.0 + eps
        {
            return Err(ExportError::OutsidePlate(o.name.clone()));
        }
        if !o.prep.has_supports() && min.z > 0.05 {
            return Err(ExportError::Floating(o.name.clone()));
        }
        if max.z > h + eps {
            return Err(ExportError::TooTall(o.name.clone()));
        }
    }
    Ok(())
}

/// The slicer for a project, ready to render layers (also used by the layer preview).
pub fn slicer_for(doc: &Document, printer: &Printer, settings: &PrintSettings) -> Slicer {
    let mut raster = Raster::new(printer.screen.resolution, printer.screen.size_mm);
    raster.mirror_x = printer.screen.mirror_x;
    raster.mirror_y = printer.screen.mirror_y;
    let t = scene_triangles(doc);
    Slicer::with_cuts(
        t.body,
        t.cuts,
        t.keep,
        raster,
        settings.exposure.layer_height_mm,
        settings.motion.anti_aliasing as u32,
    )
}

fn layer_def(s: &PrintSettings, i: u32) -> LayerDef {
    let e = &s.exposure;
    let m = &s.motion;
    let bottom = e.is_bottom(i);
    let pair = |d: [f32; 2], v: [f32; 2]| [(d[0], v[0]), (d[1], v[1])];
    LayerDef {
        pause: false,
        pause_z_mm: 0.0,
        z_mm: (i + 1) as f32 * e.layer_height_mm,
        exposure_s: e.exposure_of(i),
        turn_off_time_s: 0.0,
        before_lift_s: if bottom {
            m.bottom_rest_after_exposure_s
        } else {
            m.rest_after_exposure_s
        },
        after_lift_s: 0.0,
        after_retract_s: if bottom {
            m.bottom_rest_after_retract_s
        } else {
            m.rest_after_retract_s
        },
        lift: if bottom {
            pair(m.bottom_lift_mm, m.bottom_lift_speed)
        } else {
            pair(m.lift_mm, m.lift_speed)
        },
        retract: if bottom {
            pair(m.bottom_retract_mm, m.bottom_retract_speed)
        } else {
            pair(m.retract_mm, m.retract_speed)
        },
        pwm: e.light_pwm as u16,
    }
}

/// Name of the settings in the file header (32 bytes at most), e.g. `Acme Tough Grey 50u`.
pub fn profile_name(doc: &Document) -> String {
    let microns = (doc.settings.print.exposure.layer_height_mm * 1000.0).round() as u32;
    let lib = library();
    let names: Vec<String> = match doc.resin.as_deref().and_then(|id| lib.resin(id)) {
        Some(r) => vec![
            r.title(),
            format!("{} {}", r.brand, r.name),
            format!("{} {}", r.name, r.color),
            r.name.clone(),
        ],
        None => vec!["Custom".into()],
    };
    names
        .iter()
        .map(|n| format!("{} {microns}u", n.trim()))
        .find(|n| n.len() <= 32)
        .unwrap_or_else(|| format!("{microns}u"))
}

/// The version of the `.goo` format Copal writes.
pub const GOO_VERSION: &str = "V3.0";

/// Checks the printer file and the print settings before anything is sliced: settings no printer
/// could print are refused with the reason, instead of being written into a file.
pub fn check_printable(printer: &Printer, s: &PrintSettings) -> Result<(), ExportError> {
    let wanted = printer.file.format_version.trim();
    if printer.file.format == "goo"
        && !wanted.is_empty()
        && !wanted.eq_ignore_ascii_case(GOO_VERSION)
    {
        return Err(ExportError::UnsupportedVersion {
            format: "goo".into(),
            written: GOO_VERSION,
            wanted: wanted.to_string(),
        });
    }
    let e = &s.exposure;
    let m = &s.motion;
    let bad = |what: String| Err(ExportError::BadSettings(what));
    if !(0.005..=0.5).contains(&e.layer_height_mm) {
        return bad("the layer height must be between 0.005 and 0.5 mm".into());
    }
    if !e.exposure_s.is_finite() || e.exposure_s <= 0.0 {
        return bad("the exposure time must be above 0 s".into());
    }
    if e.bottom_layers > 0 && (!e.bottom_exposure_s.is_finite() || e.bottom_exposure_s <= 0.0) {
        return bad("the bottom exposure time must be above 0 s".into());
    }
    if e.light_pwm == 0 {
        return bad("the light power is 0, so nothing would be exposed".into());
    }
    for (what, d, v) in [
        ("bottom lift", m.bottom_lift_mm, m.bottom_lift_speed),
        (
            "bottom retract",
            m.bottom_retract_mm,
            m.bottom_retract_speed,
        ),
        ("lift", m.lift_mm, m.lift_speed),
        ("retract", m.retract_mm, m.retract_speed),
    ] {
        for i in 0..2 {
            if !d[i].is_finite() || d[i] < 0.0 {
                return bad(format!(
                    "the {what} distance of stage {} must be 0 or more",
                    i + 1
                ));
            }
            if d[i] > 0.0 && (!v[i].is_finite() || v[i] <= 0.0) {
                return bad(format!(
                    "the {what} of stage {} moves {} mm at a speed of 0: set a speed in mm/min",
                    i + 1,
                    d[i]
                ));
            }
        }
    }
    for (what, w) in [
        (
            "wait after exposure (bottom)",
            m.bottom_rest_after_exposure_s,
        ),
        ("wait after retract (bottom)", m.bottom_rest_after_retract_s),
        ("wait after exposure", m.rest_after_exposure_s),
        ("wait after retract", m.rest_after_retract_s),
    ] {
        if !w.is_finite() || w < 0.0 {
            return bad(format!("the {what} must be 0 s or more"));
        }
    }
    Ok(())
}

/// Slices `doc` and writes a `.goo` file to `path`.
///
/// `progress` gets values from 0 to 1. Setting `cancel` stops the export and removes the
/// half-written file.
pub fn export(
    doc: &Document,
    path: &Path,
    progress: &(dyn Fn(f32) + Sync),
    cancel: &AtomicBool,
) -> Result<ExportReport, ExportError> {
    let printer = project_printer(doc)?;
    if printer.file.format != "goo" {
        return Err(ExportError::UnsupportedFormat(printer.file.format.clone()));
    }
    check_fits(doc, &printer)?;
    let settings = doc.settings.print;
    check_printable(&printer, &settings)?;
    let slicer = slicer_for(doc, &printer, &settings);
    let layers = slicer.layer_count();
    let tris = scene_triangles(doc).visible();
    let style = thumbnail::PreviewStyle::default();
    let big = thumbnail::render(&tris, goo::BIG_PREVIEW, goo::BIG_PREVIEW, style);
    let small = thumbnail::render(&tris, goo::SMALL_PREVIEW, goo::SMALL_PREVIEW, style);

    let tmp = path.with_extension("goo.part");
    let result = (|| -> Result<(f64, u64), ExportError> {
        let mut file = BufWriter::with_capacity(1 << 20, File::create(&tmp)?);
        let mut header = make_header(doc, &printer, &settings, layers);
        header.small_preview = Preview::from_rgb(goo::SMALL_PREVIEW, goo::SMALL_PREVIEW, &small);
        header.big_preview = Preview::from_rgb(goo::BIG_PREVIEW, goo::BIG_PREVIEW, &big);
        // Volume and time are known only after slicing: write the header, patch it at the end.
        goo::write_header(&mut file, &header)?;
        let mut lit = 0f64;
        let batch = (rayon::current_num_threads() * 2).max(4) as u32;
        let mut start = 0;
        while start < layers {
            if cancel.load(Ordering::Relaxed) {
                return Err(ExportError::Cancelled);
            }
            let end = (start + batch).min(layers);
            let encoded: Vec<(Vec<u8>, f64)> = (start..end)
                .into_par_iter()
                .map(|i| {
                    let mut enc = LayerEncoder::new();
                    let stats = slicer.render_layer(i, &mut enc);
                    (enc.finish(), stats.lit_pixels)
                })
                .collect();
            for (k, (data, px)) in encoded.into_iter().enumerate() {
                lit += px;
                goo::write_layer(&mut file, &layer_def(&settings, start + k as u32), &data)?;
            }
            start = end;
            progress(start as f32 / layers.max(1) as f32);
        }
        goo::write_ending(&mut file)?;
        let mut file = file.into_inner().map_err(|e| e.into_error())?;
        // Patch the totals into the header.
        let px = printer.pixel_mm();
        let volume_mm3 = lit * (px[0] * px[1] * settings.exposure.layer_height_mm) as f64;
        header.volume_mm3 = volume_mm3 as f32;
        let ml = (volume_mm3 / 1000.0) as f32;
        header.weight_g = settings.cost.weight_g(ml);
        if let Some(price) = settings.cost.price(ml) {
            header.price = price;
            header.price_unit = settings.cost.currency.to_string();
        }
        header.print_time_s = settings.estimate_time_s(layers) as u32;
        use std::io::Seek;
        file.seek(std::io::SeekFrom::Start(0))?;
        let mut w = BufWriter::new(&mut file);
        goo::write_header(&mut w, &header)?;
        w.flush()?;
        drop(w);
        file.sync_all()?;
        let bytes = file.metadata()?.len();
        Ok((volume_mm3, bytes))
    })();
    match result {
        Ok((volume_mm3, file_bytes)) => {
            std::fs::rename(&tmp, path)?;
            let volume_ml = (volume_mm3 / 1000.0) as f32;
            Ok(ExportReport {
                path: path.to_path_buf(),
                layers,
                height_mm: layers as f32 * settings.exposure.layer_height_mm,
                volume_ml,
                weight_g: settings.cost.weight_g(volume_ml),
                price: settings.cost.price(volume_ml),
                currency: settings.cost.currency.to_string(),
                print_time_s: settings.estimate_time_s(layers),
                file_bytes,
                preview_rgb: big,
                preview_size: goo::BIG_PREVIEW,
            })
        }
        Err(e) => {
            let _ = std::fs::remove_file(&tmp);
            Err(e)
        }
    }
}

fn make_header(doc: &Document, printer: &Printer, s: &PrintSettings, layers: u32) -> Header {
    let e = &s.exposure;
    let m = &s.motion;
    let aa = m.anti_aliasing.max(1) as u16;
    let name = printer.name();
    Header {
        version: GOO_VERSION.into(),
        file_time: DateTime::now().iso(),
        printer_name: name.clone(),
        printer_type: name,
        profile_name: profile_name(doc),
        anti_aliasing_level: aa,
        grey_level: (aa > 1) as u16,
        blur_level: (aa > 1) as u16,
        layer_count: layers,
        resolution: [
            printer.screen.resolution[0] as u16,
            printer.screen.resolution[1] as u16,
        ],
        mirror_x: printer.screen.mirror_x,
        mirror_y: printer.screen.mirror_y,
        size_mm: printer.volume_mm(),
        layer_height_mm: e.layer_height_mm,
        exposure_s: e.exposure_s,
        delay_mode: true,
        turn_off_time_s: 0.0,
        bottom_before_lift_s: m.bottom_rest_after_exposure_s,
        bottom_after_lift_s: 0.0,
        bottom_after_retract_s: m.bottom_rest_after_retract_s,
        before_lift_s: m.rest_after_exposure_s,
        after_lift_s: 0.0,
        after_retract_s: m.rest_after_retract_s,
        bottom_exposure_s: e.bottom_exposure_s,
        bottom_layers: e.bottom_layers,
        bottom_lift: [
            (m.bottom_lift_mm[0], m.bottom_lift_speed[0]),
            (m.bottom_lift_mm[1], m.bottom_lift_speed[1]),
        ],
        lift: [
            (m.lift_mm[0], m.lift_speed[0]),
            (m.lift_mm[1], m.lift_speed[1]),
        ],
        bottom_retract: [
            (m.bottom_retract_mm[0], m.bottom_retract_speed[0]),
            (m.bottom_retract_mm[1], m.bottom_retract_speed[1]),
        ],
        retract: [
            (m.retract_mm[0], m.retract_speed[0]),
            (m.retract_mm[1], m.retract_speed[1]),
        ],
        bottom_pwm: e.light_pwm as u16,
        pwm: e.light_pwm as u16,
        advance_mode: false,
        grey_scale: aa > 1,
        transition_layers: e.transition_layers as u16,
        ..Header::default()
    }
}

/// A file name for the export of a project: `<project>.<ext>` with unsafe characters replaced.
pub fn default_file_name(doc: &Document, printer: &Printer) -> String {
    let stem: String = doc
        .name
        .chars()
        .map(|c| {
            if c.is_alphanumeric() || "-_ .".contains(c) {
                c
            } else {
                '_'
            }
        })
        .collect();
    let stem = stem.trim();
    format!(
        "{}.{}",
        if stem.is_empty() { "copal" } else { stem },
        printer.file.format
    )
}

/// Encodes an RGB image as PNG.
pub fn png(rgb: &[u8], width: u32, height: u32) -> Vec<u8> {
    let mut out = Vec::new();
    let enc = image::codecs::png::PngEncoder::new(&mut out);
    use image::ImageEncoder;
    if enc
        .write_image(rgb, width, height, image::ExtendedColorType::Rgb8)
        .is_err()
    {
        out.clear();
    }
    out
}

/// Exports and, when `history` is given, saves a record with a snapshot of the project.
pub fn export_and_record(
    doc: &Document,
    path: &Path,
    progress: &(dyn Fn(f32) + Sync),
    cancel: &AtomicBool,
    history: Option<&copal_core::prints::PrintHistory>,
) -> Result<(ExportReport, Option<copal_core::prints::PrintRecord>), ExportError> {
    let report = export(doc, path, progress, cancel)?;
    let record = match history {
        None => None,
        Some(h) => {
            let mut r = copal_core::prints::PrintRecord::new(doc, &report.path);
            r.layers = report.layers;
            r.height_mm = report.height_mm;
            r.volume_ml = report.volume_ml;
            r.weight_g = report.weight_g;
            r.price = report.price;
            r.currency = report.currency.clone();
            r.print_time_s = report.print_time_s;
            let preview = png(
                &report.preview_rgb,
                report.preview_size,
                report.preview_size,
            );
            // The file is written already; a history problem must not fail the export.
            h.add(doc, r, Some(&preview)).ok()
        }
    };
    Ok((report, record))
}

#[cfg(test)]
mod tests {
    use super::*;
    use copal_core::Session;
    use std::io::BufReader;

    /// Copal ships no printers: tests that need one put it in the library.
    fn test_library() -> copal_core::presets::Library {
        let mut lib = copal_core::presets::Library::default();
        lib.printers.push(copal_core::presets::test_printer());
        lib
    }

    #[test]
    fn exports_a_cube_that_reads_back() {
        copal_core::set_library(test_library());
        let dir = tempfile::tempdir().unwrap();
        let mut s = Session::new(Document::new("cube test"));
        s.run_script(
            "project.set_printer printer=my/test-printer\n\
             print.set layer_height_mm=0.05 anti_aliasing=1 exposure_s=2.5 \
             bottom_exposure_s=30 bottom_lift_mm=5,3 bottom_lift_speed=60,150\n\
             object.add_cube size=2",
        )
        .unwrap();
        let path = dir.path().join("cube.goo");
        let history = copal_core::prints::PrintHistory::new(dir.path().join("history"));
        let (report, record) = export_and_record(
            &s.doc,
            &path,
            &|_| {},
            &AtomicBool::new(false),
            Some(&history),
        )
        .unwrap();
        assert_eq!(report.layers, 40);
        assert!(
            (report.volume_ml - 0.008).abs() < 0.0005,
            "{}",
            report.volume_ml
        );
        assert!(!dir.path().join("cube.goo.part").exists());
        let record = record.unwrap();
        assert_eq!(history.list().len(), 1);
        assert_eq!(history.load_snapshot(&record.id).unwrap(), s.doc);

        let mut f = crate::goo::GooFile::open(BufReader::new(File::open(&path).unwrap())).unwrap();
        assert_eq!(f.header.layer_count, 40);
        assert_eq!(f.header.printer_name, "Test Printer");
        assert_eq!(f.header.profile_name, "Custom 50u");
        assert!((f.header.volume_mm3 - 8.0).abs() < 0.5);
        let (def, img) = f.layer(10).unwrap();
        assert!((def.z_mm - 0.55).abs() < 1e-5);
        assert_eq!(def.exposure_s, 2.5);
        // The test screen has 20 µm pixels, so a 2 mm cube is 100 × 100 pixels.
        let lit = img.iter().filter(|p| **p == 255).count();
        assert!((lit as f32 - 100.0 * 100.0).abs() < 400.0, "{lit}");
        let (def0, _) = f.layer(0).unwrap();
        assert_eq!(def0.exposure_s, 30.0);
        assert_eq!(def0.lift[0], (5.0, 60.0));
    }

    #[test]
    fn refuses_settings_no_printer_could_print() {
        copal_core::set_library(test_library());
        let dir = tempfile::tempdir().unwrap();
        let mut s = Session::new(Document::new("x"));
        s.run_script("project.set_printer printer=my/test-printer\nobject.add_cube size=2")
            .unwrap();
        let path = dir.path().join("x.goo");
        let run = |s: &Session| export(&s.doc, &path, &|_| {}, &AtomicBool::new(false));
        let printer = copal_core::presets::test_printer();
        assert!(check_printable(&printer, &s.doc.settings.print).is_ok());

        // A second stage that moves, at a speed of 0.
        s.doc.settings.print.motion.lift_mm = [2.0, 1.0];
        s.doc.settings.print.motion.lift_speed = [45.0, 0.0];
        let err = run(&s).unwrap_err();
        assert!(matches!(err, ExportError::BadSettings(_)), "{err}");
        assert!(!path.exists());
        s.doc.settings.print.motion.lift_speed = [45.0, 180.0];
        assert!(run(&s).is_ok());

        // No light, no exposure, no layers thick enough to see.
        let mut p = s.doc.settings.print;
        p.exposure.light_pwm = 0;
        let err = check_printable(&printer, &p).unwrap_err();
        assert!(matches!(err, ExportError::BadSettings(_)), "{err}");
        let mut p = s.doc.settings.print;
        p.exposure.exposure_s = 0.0;
        let err = check_printable(&printer, &p).unwrap_err();
        assert!(matches!(err, ExportError::BadSettings(_)), "{err}");
        let mut p = s.doc.settings.print;
        p.exposure.layer_height_mm = 0.0;
        let err = check_printable(&printer, &p).unwrap_err();
        assert!(matches!(err, ExportError::BadSettings(_)), "{err}");

        // A printer that reads another version of the format.
        let mut old = printer.clone();
        old.file.format_version = "V1.2".into();
        let err = check_printable(&old, &s.doc.settings.print).unwrap_err();
        assert!(
            matches!(err, ExportError::UnsupportedVersion { .. }),
            "{err}"
        );
    }

    #[test]
    fn refuses_models_off_the_plate_and_cancels_cleanly() {
        copal_core::set_library(test_library());
        let dir = tempfile::tempdir().unwrap();
        let mut s = Session::new(Document::new("x"));
        s.run_script("project.set_printer printer=my/test-printer\nobject.add_cube size=5\nobject.move id=1 x=200")
            .unwrap();
        let path = dir.path().join("x.goo");
        let err = export(&s.doc, &path, &|_| {}, &AtomicBool::new(false)).unwrap_err();
        assert!(matches!(err, ExportError::OutsidePlate(_)));
        s.run_line("object.move id=1 x=-200").unwrap();
        let err = export(&s.doc, &path, &|_| {}, &AtomicBool::new(true)).unwrap_err();
        assert!(matches!(err, ExportError::Cancelled));
        assert!(!path.exists() && !dir.path().join("x.goo.part").exists());
    }
}
