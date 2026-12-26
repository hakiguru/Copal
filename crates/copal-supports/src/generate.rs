//! Automatic and manual supports.
//!
//! 1. Contact points, most important first:
//!    - islands, found on test layers: parts of a layer with nothing under them,
//!    - the lowest zone of the mesh (the very first things that print),
//!    - edges: the free rims of overhangs, at even steps,
//!    - a regular grid over faces that point down more steeply than the overhang angle,
//!    - a wider grid over faces that look down less steeply than that (they print, but they
//!      pull on the film and the layers below),
//!    - thin parts that lean out or look down.
//!
//!    How much of this is used depends on the level: light takes the obvious overhangs and a
//!    wide grid on the steep faces, medium adds the places that may break, heavy adds
//!    everything that might fail to print.
//!
//!    An overhang gets a point only where the model itself does not hold it: a ledge that
//!    has the model within a couple of millimetres below or beside it prints as a bridge.
//!    Points are spread out with a minimum distance. The lowest 2 mm of a model get denser and
//!    thicker supports, because the first layers pull hardest on them.
//! 2. Each point gets a tip cone that comes out of the surface and points down, then a vertical
//!    body to the plate. When something is in the way, the body bends around it (a knee), and if
//!    that does not work either, it stands on the model below. Close neighbours share one trunk
//!    when parenting is on.
//! 3. Neighbouring supports get cross braces, and the feet get a base on the plate. A support
//!    placed by hand is tied into what is there; one that is taken away takes its ties with it.

use copal_mesh::bvh::{Bvh, Hit};
use copal_presets::{BaseKind, SupportLevel, SupportSettings};
use glam::{Vec2, Vec3};

use crate::islands::find_islands_in;
use crate::model::{Brace, Foot, Support, SupportSet};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Mode {
    /// Islands and overhangs.
    #[default]
    Auto,
    /// Only islands (the minimum to print at all).
    Islands,
}

impl Mode {
    pub fn parse(s: &str) -> Option<Mode> {
        match s {
            "auto" | "all" => Some(Mode::Auto),
            "islands" | "island" => Some(Mode::Islands),
            _ => None,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Mode::Auto => "auto",
            Mode::Islands => "islands",
        }
    }
}

/// Distance between supports at density 1.
const BASE_SPACING: f32 = 3.0;

/// Distance between supports for these settings: closer at a higher density.
pub fn spacing_for(s: &SupportSettings) -> f32 {
    BASE_SPACING / s.density.max(0.05).sqrt()
}
/// The lowest part of a model that gets stronger supports.
const HEAVY_ZONE: f32 = 2.0;
/// Supports in the heavy zone stand this much closer.
const HEAVY_DENSER: f32 = 0.75;
/// Overhangs closer than this above the model print as a bridge and get no support, mm.
const SHALLOW: f32 = 2.5;
/// How far the model beside an overhang holds it: a ledge that small prints as a bridge, mm.
const BRIDGE: f32 = 1.8;
/// Ridges between two steep faces need supports only where the print starts, mm above the
/// lowest point of the model. Higher up they lean on the layers below.
const START_ZONE: f32 = 4.0;
/// Supports that stand on the model are at least this long, unless they hold an island, mm.
const MIN_MODEL_DROP: f32 = 6.0;
/// At most this many supports join one trunk.
const MAX_CHILDREN: u8 = 2;

/// Why a contact point is there. Lower values are placed first.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Reason {
    /// A part of a layer with nothing under it.
    Island,
    /// Where the print starts: the lowest part of the model, which prints in mid-air.
    Minimum,
    /// The free rim of an overhang.
    Edge,
    /// The grid over an overhang.
    Grid,
    /// The grid over a face that looks down, but less steeply than an overhang.
    Steep,
    /// A thin part that leans out or looks down.
    Thin,
}

impl Reason {
    /// Islands and the start of the print must be supported; the others may be skipped when
    /// they can't be routed.
    fn must(self) -> bool {
        matches!(self, Reason::Island | Reason::Minimum)
    }
}

/// What a level of automatic supports adds, and how close its supports stand.
#[derive(Debug, Clone, Copy)]
struct Plan {
    /// Distance between supports on the overhangs, as a share of the spacing of the settings.
    pitch: f32,
    /// Faces that look down less steeply than the overhang angle, up to this angle from the
    /// horizontal, get a grid of their own. `None`: none.
    steep_angle_deg: Option<f32>,
    /// Distance between those supports, as a share of the spacing.
    steep_pitch: f32,
    /// Parts thinner than this get supports on the faces that lean out or look down, mm.
    /// `None`: thin parts are not looked for.
    thin_mm: Option<f32>,
    /// Only faces whose normal points lower than this are looked at for thin parts: steep
    /// faces for the lower levels, walls too for the highest.
    thin_max_nz: f32,
    /// Distance between the supports on thin parts, as a share of the spacing.
    thin_pitch: f32,
}

impl Plan {
    fn for_level(level: SupportLevel) -> Plan {
        match level {
            SupportLevel::Light => Plan {
                pitch: 1.0,
                steep_angle_deg: Some(65.0),
                steep_pitch: 1.9,
                thin_mm: None,
                thin_max_nz: 0.0,
                thin_pitch: 1.0,
            },
            SupportLevel::Medium => Plan {
                pitch: 0.9,
                steep_angle_deg: Some(75.0),
                steep_pitch: 1.5,
                thin_mm: Some(2.0),
                thin_max_nz: -0.15,
                thin_pitch: 1.4,
            },
            SupportLevel::Heavy => Plan {
                pitch: 0.75,
                steep_angle_deg: Some(85.0),
                steep_pitch: 1.2,
                thin_mm: Some(4.0),
                thin_max_nz: 0.3,
                thin_pitch: 1.1,
            },
        }
    }
}

/// A point on the model that should get a support.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Contact {
    pub point: Vec3,
    pub normal: Vec3,
    pub reason: Reason,
}

/// What the overhang analysis of a model found. Used by the generator and by `overhangs`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Overhangs {
    /// Contact points on the overhangs (no islands, no start of the print), unsorted and not
    /// spread out yet.
    pub contacts: Vec<Contact>,
    /// Area of all faces that point down more steeply than the overhang angle, mm².
    pub area: f32,
    /// Length of the free rims of the overhangs, mm.
    pub rim_length: f32,
}

/// Faces lower than this lie on the plate and need nothing.
const ON_PLATE: f32 = 0.05;

/// Finds the overhangs of a model: the faces that point down more steeply than the overhang
/// angle, with the places for supports on them: along the free rims (an edge with nothing
/// beside it that holds it) and on a regular grid over the faces.
///
/// Nothing here looks at how the triangles are connected, so meshes with open edges or
/// T-junctions get the same supports as watertight ones.
///
/// `cos_limit` is the cosine of the overhang angle, `spacing` the distance between supports at
/// this density, `zmin` the lowest point of the model.
pub fn find_overhangs(bvh: &Bvh, cos_limit: f32, spacing: f32, zmin: f32) -> Overhangs {
    let mut out = Overhangs::default();
    let pitch_at = |z: f32| {
        spacing
            * if z - zmin < HEAVY_ZONE {
                HEAVY_DENSER
            } else {
                1.0
            }
    };
    for t in bvh.triangles() {
        let (a, b, c) = (t[0], t[1], t[2]);
        let e = (b - a).cross(c - a);
        let len = e.length();
        if len < 1e-9 {
            continue;
        }
        let n = e / len;
        if -n.z <= cos_limit || a.z.max(b.z).max(c.z) <= ON_PLATE {
            continue;
        }
        out.area += len / 2.0;

        // The free rim. An edge is free when the surface beside it goes up (or ends) instead
        // of going on or down: a face that goes on is found by a ray that dips into the solid
        // just past the edge, a wall that goes down by a point below and beside the edge.
        for k in 0..3 {
            let (p, q) = (t[k], t[(k + 1) % 3]);
            let length = p.distance(q);
            if length < 1e-6 {
                continue;
            }
            let outward = ((q - p) / length).cross(n).normalize_or_zero();
            let mid = (p + q) / 2.0;
            let start = mid + n * 0.02 + outward * 0.01;
            let dips = (outward - n).normalize_or_zero();
            if bvh.raycast(start, dips, 0.0, 0.1).is_some() {
                continue;
            }
            if bvh.winding(mid + outward * 0.1 - n * 0.5) >= 1 {
                continue;
            }
            out.rim_length += length;
            let pitch = pitch_at(p.z.min(q.z));
            let count = (length / pitch).ceil().max(1.0) as u32;
            let inset = -outward * (0.25 * pitch).min(0.35);
            for i in 0..count {
                let f = (i as f32 + 0.5) / count as f32;
                out.contacts.push(Contact {
                    point: p + (q - p) * f + inset,
                    normal: n,
                    reason: Reason::Edge,
                });
            }
        }

        // A regular grid over the face: rows shifted by half a step, like a honeycomb.
        let pitch = pitch_at(a.z.min(b.z).min(c.z));
        honeycomb(a, b, c, n, pitch, Reason::Grid, &mut out.contacts);
    }
    out
}

/// Points of a honeycomb grid (rows shifted by half a step) over the triangle `a`, `b`, `c`
/// with the face normal `n`. `pitch` is the step seen from above.
fn honeycomb(
    a: Vec3,
    b: Vec3,
    c: Vec3,
    n: Vec3,
    pitch: f32,
    reason: Reason,
    out: &mut Vec<Contact>,
) {
    let (s, t) = ([a.x, b.x, c.x], [a.y, b.y, c.y]);
    grid_2d(a, b, c, n, s, t, pitch, reason, out);
}

/// Like [`honeycomb`], with the step measured on the face itself. A wall has no area seen from
/// above, so its points have to be laid out in its own plane.
fn honeycomb_on_face(
    a: Vec3,
    b: Vec3,
    c: Vec3,
    n: Vec3,
    pitch: f32,
    reason: Reason,
    out: &mut Vec<Contact>,
) {
    let u = Vec3::Z.cross(n).normalize_or_zero();
    if u == Vec3::ZERO {
        return honeycomb(a, b, c, n, pitch, reason, out);
    }
    let v = n.cross(u);
    let (s, t) = (
        [a.dot(u), b.dot(u), c.dot(u)],
        [a.dot(v), b.dot(v), c.dot(v)],
    );
    grid_2d(a, b, c, n, s, t, pitch, reason, out);
}

/// The honeycomb grid of a triangle whose corners are at `(s, t)` in some plane.
#[allow(clippy::too_many_arguments)]
fn grid_2d(
    a: Vec3,
    b: Vec3,
    c: Vec3,
    n: Vec3,
    s: [f32; 3],
    t: [f32; 3],
    pitch: f32,
    reason: Reason,
    out: &mut Vec<Contact>,
) {
    let det = (t[1] - t[2]) * (s[0] - s[2]) + (s[2] - s[1]) * (t[0] - t[2]);
    if det.abs() < 1e-9 {
        return;
    }
    let row = pitch * 0.866_025_4;
    let (lo_s, hi_s) = (s[0].min(s[1]).min(s[2]), s[0].max(s[1]).max(s[2]));
    let (lo_t, hi_t) = (t[0].min(t[1]).min(t[2]), t[0].max(t[1]).max(t[2]));
    let (j0, j1) = ((lo_t / row).ceil() as i64, (hi_t / row).floor() as i64);
    for j in j0..=j1 {
        let y = j as f32 * row;
        let shift = if j & 1 == 1 { 0.5 * pitch } else { 0.0 };
        let i0 = ((lo_s - shift) / pitch).ceil() as i64;
        let i1 = ((hi_s - shift) / pitch).floor() as i64;
        for ii in i0..=i1 {
            let x = ii as f32 * pitch + shift;
            let u = ((t[1] - t[2]) * (x - s[2]) + (s[2] - s[1]) * (y - t[2])) / det;
            let v = ((t[2] - t[0]) * (x - s[2]) + (s[0] - s[2]) * (y - t[2])) / det;
            let w = 1.0 - u - v;
            if u < 0.0 || v < 0.0 || w < 0.0 {
                continue;
            }
            out.push(Contact {
                point: a * u + b * v + c * w,
                normal: n,
                reason,
            });
        }
    }
}

/// The step of a grid seen from above for a face with the normal `n`, so that the points are
/// about `pitch` apart on the face itself: a steep face is a thin strip seen from above.
fn pitch_seen_from_above(n: Vec3, pitch: f32, z: f32, zmin: f32) -> f32 {
    let zone = if z - zmin < HEAVY_ZONE {
        HEAVY_DENSER
    } else {
        1.0
    };
    pitch * zone * n.z.abs().clamp(0.25, 1.0)
}

/// A grid over the faces that look down less steeply than an overhang: `-n.z` is above
/// `cos_low` and at most `cos_high`. They print without supports, but every layer of them
/// grows outwards and pulls on the film, so a model that stands on them is held badly.
fn find_steep(bvh: &Bvh, cos_low: f32, cos_high: f32, pitch: f32, zmin: f32) -> Vec<Contact> {
    let mut out = Vec::new();
    if cos_low >= cos_high {
        return out;
    }
    for t in bvh.triangles() {
        let (a, b, c) = (t[0], t[1], t[2]);
        let e = (b - a).cross(c - a);
        let len = e.length();
        if len < 1e-9 {
            continue;
        }
        let n = e / len;
        if -n.z <= cos_low || -n.z > cos_high || a.z.max(b.z).max(c.z) <= ON_PLATE {
            continue;
        }
        let p = pitch_seen_from_above(n, pitch, a.z.min(b.z).min(c.z), zmin);
        honeycomb(a, b, c, n, p, Reason::Steep, &mut out);
    }
    out
}

/// Points on the thin parts of a model: where a face that leans out or looks down (its normal
/// is lower than `max_nz`, and it is not an overhang already) has less than `limit` mm of
/// material behind it. Thin parts snap under the pull of the layers above them.
fn find_thin(
    bvh: &Bvh,
    cos_limit: f32,
    limit: f32,
    max_nz: f32,
    pitch: f32,
    zmin: f32,
) -> Vec<Contact> {
    let mut out = Vec::new();
    let mut grid = Vec::new();
    for t in bvh.triangles() {
        let (a, b, c) = (t[0], t[1], t[2]);
        let e = (b - a).cross(c - a);
        let len = e.length();
        if len < 1e-9 {
            continue;
        }
        let n = e / len;
        if n.z >= max_nz || -n.z > cos_limit || a.z.max(b.z).max(c.z) <= ON_PLATE {
            continue;
        }
        let zone = if a.z.min(b.z).min(c.z) - zmin < HEAVY_ZONE {
            HEAVY_DENSER
        } else {
            1.0
        };
        grid.clear();
        honeycomb_on_face(a, b, c, n, pitch * zone, Reason::Thin, &mut grid);
        for c in &grid {
            // From just inside the surface straight through the part.
            if let Some(hit) = bvh.raycast(c.point - n * 0.05, -n, 0.0, limit)
                && hit.t + 0.05 < limit
            {
                out.push(*c);
            }
        }
    }
    out
}

/// Where the print starts: points on the lowest part of the model, which prints in mid-air
/// and has to be held from the first layer. They are found by looking up at the model from
/// below on a grid, so nothing depends on the mesh being watertight.
fn find_start(
    target: &Target,
    router: &Router,
    spacing: f32,
    zmin: f32,
    lo: Vec3,
    hi: Vec3,
) -> Vec<Contact> {
    let mut out = Vec::new();
    let pitch = spacing * HEAVY_DENSER;
    let row = pitch * 0.866_025_4;
    let (j0, j1) = ((lo.y / row).floor() as i64, (hi.y / row).ceil() as i64);
    for j in j0..=j1 {
        let y = j as f32 * row;
        let shift = if j & 1 == 1 { 0.5 * pitch } else { 0.0 };
        let i0 = ((lo.x - shift) / pitch).floor() as i64;
        let i1 = ((hi.x - shift) / pitch).ceil() as i64;
        for i in i0..=i1 {
            let origin = Vec3::new(i as f32 * pitch + shift, y, zmin - 0.1);
            let Some(hit) = router.raycast(origin, Vec3::Z, 0.0, START_ZONE + 0.1) else {
                continue;
            };
            if hit.normal.z < 0.05 && hit.point.z > ON_PLATE && !target.avoids(hit.point) {
                out.push(Contact {
                    point: hit.point,
                    normal: hit.normal,
                    reason: Reason::Minimum,
                });
            }
        }
    }
    out
}

/// Spatial hash for "is there an accepted point within r".
struct Grid {
    cell: f32,
    map: std::collections::HashMap<(i32, i32, i32), Vec<Vec3>>,
}

impl Grid {
    fn new(cell: f32) -> Self {
        Self {
            cell,
            map: Default::default(),
        }
    }
    fn key(&self, p: Vec3) -> (i32, i32, i32) {
        (
            (p.x / self.cell).floor() as i32,
            (p.y / self.cell).floor() as i32,
            (p.z / self.cell).floor() as i32,
        )
    }
    fn near(&self, p: Vec3, r: f32) -> bool {
        let k = self.key(p);
        let n = (r / self.cell).ceil() as i32;
        for dx in -n..=n {
            for dy in -n..=n {
                for dz in -n..=n {
                    if let Some(v) = self.map.get(&(k.0 + dx, k.1 + dy, k.2 + dz))
                        && v.iter().any(|q| q.distance_squared(p) < r * r)
                    {
                        return true;
                    }
                }
            }
        }
        false
    }
    fn add(&mut self, p: Vec3) {
        let k = self.key(p);
        self.map.entry(k).or_default().push(p);
    }
}

/// Where one support goes: tip, joint, optional knee and foot (absolute coordinates).
struct Route {
    joint: Vec3,
    knee: Option<Vec3>,
    foot: Foot,
}

struct Router<'a> {
    bvh: &'a Bvh,
    /// The wall of the hollow inside the model, if it has one.
    inner: Option<&'a Bvh>,
    s: &'a SupportSettings,
    /// Absolute height where plate supports end (raft top + base cone).
    base_top: f32,
}

impl Router<'_> {
    /// Is anything of the model on the ray between `min_t` and `max_t`?
    fn occluded(&self, origin: Vec3, dir: Vec3, min_t: f32, max_t: f32) -> bool {
        self.bvh.occluded(origin, dir, min_t, max_t)
            || self
                .inner
                .is_some_and(|b| b.occluded(origin, dir, min_t, max_t))
    }

    /// The first thing the ray hits: the model or the wall of its hollow.
    fn raycast(&self, origin: Vec3, dir: Vec3, min_t: f32, max_t: f32) -> Option<Hit> {
        let a = self.bvh.raycast(origin, dir, min_t, max_t);
        let b = self
            .inner
            .and_then(|b| b.raycast(origin, dir, min_t, max_t));
        match (a, b) {
            (Some(a), Some(b)) => Some(if b.t < a.t { b } else { a }),
            (a, b) => a.or(b),
        }
    }

    /// Does the model itself hold the overhang at `p` (surface normal `n`)? It does when
    /// something solid lies right below the point (a floor under a ledge) or beside it in the
    /// open half-space under the surface (the wall a ledge sticks out of). Such an overhang
    /// prints as a short bridge and needs no support.
    fn held(&self, p: Vec3, n: Vec3) -> bool {
        // Two starts a hair apart, so a point that lies exactly in the plane of a wall
        // beside it is tested from the open side as well. The step is taken along the
        // surface, so both starts stay the same distance above it.
        for off in [Vec3::new(0.037, 0.041, 0.0), Vec3::new(-0.037, -0.041, 0.0)] {
            let start = p + n * 0.03 + (off - n * off.dot(n));
            if self.raycast(start, Vec3::NEG_Z, 0.02, SHALLOW).is_some() {
                return true;
            }
            for tilt in [30.0f32, 50.0, 70.0, 85.0] {
                let (s, c) = (tilt.to_radians().sin(), tilt.to_radians().cos());
                for k in 0..8 {
                    let a = k as f32 * std::f32::consts::FRAC_PI_4;
                    let d = Vec3::new(a.cos() * s, a.sin() * s, -c);
                    // A ray that goes into the surface would hit it at once.
                    if d.dot(n) < 0.0 {
                        continue;
                    }
                    if self.raycast(start, d, 0.02, BRIDGE).is_some() {
                        return true;
                    }
                }
            }
        }
        false
    }

    /// Is the straight segment from `a` to `b` free, with `clearance` around it?
    fn clear(&self, a: Vec3, b: Vec3, clearance: f32) -> bool {
        let d = b - a;
        let len = d.length();
        if len < 1e-4 {
            return true;
        }
        if clearance <= 0.0 {
            return !self.occluded(a, d / len, 1e-4, len);
        }
        // The whole tube around the segment, not a few rays beside it: a thin wall of the model
        // can lie between two rays, and a support driven through it would be printed inside
        // the model.
        self.bvh.segment_clear(a, b, clearance)
            && self
                .inner
                .is_none_or(|inner| inner.segment_clear(a, b, clearance))
    }

    /// Radius of the body at its foot, for a body of `diameter` at the top.
    fn foot_radius(&self, diameter: f32) -> f32 {
        diameter / 2.0 * self.s.body_base_diameter_mm / self.s.diameter_mm.max(1e-3)
    }

    /// Can a vertical body stand from `top` down to the plate?
    fn column_clear(&self, top: Vec3, radius: f32) -> bool {
        top.z > self.base_top + 0.3
            && self.clear(
                top,
                Vec3::new(top.x, top.y, self.base_top),
                radius + self.s.safe_distance_mm,
            )
    }

    /// Finds a way from the contact point `p` (surface normal `n`) to the plate or the model
    /// below, for a body of this `diameter` and a tip cone `tip_length` long.
    fn route(&self, p: Vec3, n: Vec3, diameter: f32, tip_length: f32) -> Option<Route> {
        let len = tip_length.max(0.5);
        let r = diameter / 2.0;
        // The body is widest at its foot.
        let rb = self.foot_radius(diameter);
        // Tip directions: along the normal but pointing down, then some alternatives.
        let mut base = (n + Vec3::NEG_Z).normalize_or(Vec3::NEG_Z);
        if base.z > -0.5 {
            let h = base.truncate().normalize_or_zero() * (1.0f32 - 0.25).sqrt();
            base = h.extend(-0.5);
        }
        let mut dirs = vec![base, Vec3::NEG_Z];
        let hz = base.truncate();
        for angle in [35f32, -35.0, 70.0, -70.0] {
            let rot = Vec2::from_angle(angle.to_radians()).rotate(hz);
            dirs.push(rot.extend(base.z).normalize());
        }
        for d in dirs {
            let joint = p + d * len;
            if joint.z < self.base_top + 0.5 {
                continue;
            }
            // The tip must not run through the model.
            let start = p + d * 0.25;
            if !self.clear(start, joint, 0.0) {
                continue;
            }
            if self.column_clear(joint, rb) {
                return Some(Route {
                    joint,
                    knee: None,
                    foot: Foot::Plate,
                });
            }
            // Bend around what is below: 45° away, up to 12 mm.
            let away = d.truncate().normalize_or(Vec2::X);
            for radius in [1.5f32, 3.0, 4.5, 6.0, 8.0, 10.0, 12.0] {
                for k in 0..12 {
                    let a = away.rotate(Vec2::from_angle(k as f32 / 12.0 * std::f32::consts::TAU));
                    let knee = joint + (a * radius).extend(-radius);
                    if knee.z < self.base_top + 0.5 {
                        continue;
                    }
                    if self.clear(joint, knee, r + self.s.safe_distance_mm * 0.5)
                        && self.column_clear(knee, rb)
                    {
                        return Some(Route {
                            joint,
                            knee: Some(knee),
                            foot: Foot::Plate,
                        });
                    }
                }
            }
            // Stand on the model below.
            if let Some(hit) = self.raycast(joint, Vec3::NEG_Z, 0.05, joint.z)
                && hit.normal.z > 0.3
                && joint.z - hit.point.z > 1.5
            {
                return Some(Route {
                    joint,
                    knee: None,
                    foot: Foot::Model { point: hit.point },
                });
            }
        }
        None
    }
}

/// A straight support that stands on the plate. Others may lean over and join it.
struct Trunk {
    xy: Vec2,
    /// Height of its top (absolute).
    top: f32,
    /// Which support it is: an index for the caller.
    index: usize,
    /// Supports that joined it.
    children: u8,
}

impl Router<'_> {
    /// Looks for a trunk the body under `joint` can join: the closest one in reach that is tall
    /// enough, with a free way to it. Returns the trunk and where the branch meets it.
    /// A trunk takes at most `room` supports.
    fn join(
        &self,
        trunks: &[Trunk],
        joint: Vec3,
        dia: f32,
        reach: f32,
        room: u8,
    ) -> Option<(usize, Vec3)> {
        let r = dia / 2.0;
        let rb = self.foot_radius(dia);
        let here = joint.truncate();
        let mut near: Vec<(f32, usize)> = trunks
            .iter()
            .enumerate()
            .filter_map(|(k, t)| {
                let d = t.xy.distance(here);
                // A little steeper than 45°, so the branch prints cleanly.
                let knee_z = joint.z - d * 1.2;
                (t.children < room
                    && (0.5..=reach).contains(&d)
                    && (self.base_top + 1.0..=t.top).contains(&knee_z))
                .then_some((d, k))
            })
            .collect();
        near.sort_by(|a, b| a.0.total_cmp(&b.0));
        for (d, k) in near.into_iter().take(3) {
            let knee = trunks[k].xy.extend(joint.z - d * 1.2);
            if self.clear(joint, knee, r + self.s.safe_distance_mm * 0.5)
                && self.column_clear(knee, rb)
            {
                return Some((k, knee));
            }
        }
        None
    }
}

impl Router<'_> {
    /// The last resort for a point that must be held and has no way down: a short strut to the
    /// nearest part of the model below it, whatever its slope. Tiny islands in tight corners
    /// and inside hollows are held this way.
    fn strut(&self, p: Vec3, n: Vec3, tip_length: f32) -> Option<Route> {
        let len = tip_length.clamp(0.5, 1.2);
        let mut dirs = vec![Vec3::NEG_Z];
        let away = (n.truncate()).normalize_or(Vec2::X);
        for down in [0.5f32, 0.8] {
            let flat = (1.0 - down * down).sqrt();
            for k in 0..12 {
                let a = away.rotate(Vec2::from_angle(k as f32 / 12.0 * std::f32::consts::TAU));
                dirs.push((a * flat).extend(-down));
            }
        }
        let mut best: Option<(f32, Route)> = None;
        for d in dirs {
            // The strut leaves the surface, so it must not start into the model.
            if d.dot(n) < 0.05 {
                continue;
            }
            let joint = p + d * len;
            if !self.clear(p + d * 0.25, joint, 0.0) {
                continue;
            }
            if let Some(hit) = self.raycast(joint, d, 0.05, 25.0)
                && hit.t > 0.6
                && best.as_ref().is_none_or(|(t, _)| hit.t < *t)
            {
                best = Some((
                    hit.t,
                    Route {
                        joint,
                        knee: None,
                        foot: Foot::Model { point: hit.point },
                    },
                ));
            }
        }
        best.map(|(_, r)| r)
    }
}

/// The model supports are made for, in world space.
#[derive(Clone, Copy)]
pub struct Target<'a> {
    /// The outside of the model.
    pub body: &'a Bvh,
    /// The wall of its hollow (inside out), if it is hollow. Islands inside the hollow get
    /// supports that stand on the floor of the hollow.
    pub cavity: Option<&'a Bvh>,
    /// Places to keep free, with their radius: the mouths of drain holes.
    pub avoid: &'a [(Vec3, f32)],
    /// The drain holes as meshes (inside out). What they cut away is gone, so the rim of a hole
    /// at the lowest point of a model is where that model starts to print.
    pub holes: &'a [[Vec3; 3]],
}

impl<'a> Target<'a> {
    pub fn solid(body: &'a Bvh) -> Self {
        Target {
            body,
            cavity: None,
            avoid: &[],
            holes: &[],
        }
    }

    /// Everything that is cut out of the body: the hollow and the drain holes.
    pub fn cuts(&self) -> Vec<[Vec3; 3]> {
        let mut cuts = self
            .cavity
            .map(|c| c.triangles().to_vec())
            .unwrap_or_default();
        cuts.extend_from_slice(self.holes);
        cuts
    }

    /// The first thing a ray hits: the model or the wall of its hollow.
    pub fn raycast(&self, origin: Vec3, dir: Vec3, min_t: f32, max_t: f32) -> Option<Hit> {
        let a = self.body.raycast(origin, dir, min_t, max_t);
        let b = self
            .cavity
            .and_then(|b| b.raycast(origin, dir, min_t, max_t));
        match (a, b) {
            (Some(a), Some(b)) => Some(if b.t < a.t { b } else { a }),
            (a, b) => a.or(b),
        }
    }

    fn router(&self, s: &'a SupportSettings, base_top: f32) -> Router<'a> {
        Router {
            bvh: self.body,
            inner: self.cavity,
            s,
            base_top,
        }
    }

    fn avoids(&self, p: Vec3) -> bool {
        // Only what the hole removes: its rim is solid and often needs a support.
        self.avoid.iter().any(|(c, r)| c.distance(p) < r * 0.9)
    }
}

/// Makes supports for a solid model given in world space (`bvh`) at `position`.
///
/// Manual supports in `keep` stay. The result is relative to `position`.
pub fn generate(
    bvh: &Bvh,
    position: Vec3,
    s: &SupportSettings,
    mode: Mode,
    keep: Option<&SupportSet>,
) -> SupportSet {
    generate_for(&Target::solid(bvh), position, s, mode, keep)
}

/// Makes supports for a model that may be hollow and have drain holes. See [`generate`].
pub fn generate_for(
    target: &Target,
    position: Vec3,
    s: &SupportSettings,
    mode: Mode,
    keep: Option<&SupportSet>,
) -> SupportSet {
    let bvh = target.body;
    let mut set = SupportSet {
        raft_thickness: s.raft_thickness_mm,
        base_diameter: s.base_diameter_mm,
        base_height: s.base_height_mm,
        ..SupportSet::default()
    };
    if let Some(k) = keep {
        for m in k.supports.iter().filter(|m| m.manual) {
            set.push(*m);
        }
    }
    set.base = s.base;
    if s.raft && s.base == BaseKind::Raft {
        // A placeholder outline so base_top() counts the raft while routing. The other bases
        // keep the feet on the plate itself.
        set.raft = vec![Vec2::ZERO; 3];
    }
    let router = target.router(s, set.base_top());
    let Some((lo, hi)) = bvh.bounds() else {
        return set;
    };
    let zmin = lo.z;
    let spacing = spacing_for(s);

    // 1. Contact points.
    let mut cands: Vec<Contact> = find_start(target, &router, spacing, zmin, lo, hi);
    if s.support_islands || mode == Mode::Islands {
        // Big models are tested on a coarser grid, so the search stays quick.
        let size = hi - lo;
        let pixel = (size.x.max(size.y) / 1500.0).max(0.1);
        let layer = (size.z / 3000.0).max(0.05);
        let cuts = target.cuts();
        let probe = |o: Vec3, d: Vec3, t0: f32, t1: f32| router.raycast(o, d, t0, t1);
        for island in find_islands_in(bvh, &cuts, &probe, layer, pixel, spacing * 0.8) {
            for (p, n) in island.contacts {
                cands.push(Contact {
                    point: p,
                    normal: n,
                    reason: Reason::Island,
                });
            }
        }
    }
    if mode == Mode::Auto {
        let plan = Plan::for_level(s.level);
        let cos_limit = s.overhang_angle_deg.to_radians().cos();
        let mut found = find_overhangs(bvh, cos_limit, spacing * plan.pitch, zmin).contacts;
        if let Some(angle) = plan.steep_angle_deg {
            found.extend(find_steep(
                bvh,
                angle.to_radians().cos(),
                cos_limit,
                spacing * plan.steep_pitch,
                zmin,
            ));
        }
        if let Some(limit) = plan.thin_mm {
            found.extend(find_thin(
                bvh,
                cos_limit,
                limit,
                plan.thin_max_nz,
                spacing * plan.thin_pitch,
                zmin,
            ));
        }
        cands.extend(found.into_iter().filter(|c| {
            // Models are often made of parts that overlap. The underside of a part that is
            // buried in another one is not a surface: a support there would only poke out of
            // the model as a stub somewhere above.
            bvh.winding(c.point + c.normal * 0.05) < 1
                // Only what may fail to print: an overhang the model itself holds (a floor
                // right under it, the wall it sticks out of) prints as a short bridge, and a
                // support there would stand on the model and leave a stub that is hard to cut off.
                && !router.held(c.point, c.normal)
        }));
    }
    // The most important first, then from the bottom up: low points matter most.
    cands.sort_by(|a, b| {
        a.reason
            .cmp(&b.reason)
            .then(a.point.z.total_cmp(&b.point.z))
            .then(a.point.x.total_cmp(&b.point.x))
            .then(a.point.y.total_cmp(&b.point.y))
    });

    // 2. Spread them out and route them.
    let mut grid = Grid::new(spacing.max(0.5));
    for m in &set.supports {
        grid.add(m.tip + position);
    }
    let mut placed: Vec<Support> = Vec::new();
    let mut trunks: Vec<Trunk> = Vec::new();
    let join_reach = spacing * 0.8;
    let plan = Plan::for_level(s.level);
    for c in cands {
        let heavy = c.point.z - zmin < HEAVY_ZONE;
        let zone = if heavy { HEAVY_DENSER } else { 1.0 };
        let min_dist = match c.reason {
            // Every island needs a support of its own; two that almost touch share one.
            Reason::Island => 0.6,
            // Rough surfaces have many tiny low points; one support holds a group of them.
            Reason::Minimum => 0.8 * spacing * HEAVY_DENSER,
            Reason::Edge => 0.8 * spacing * plan.pitch * zone,
            Reason::Grid => 0.75 * spacing * plan.pitch * zone,
            Reason::Steep => 0.75 * spacing * plan.steep_pitch * zone,
            Reason::Thin => 0.75 * spacing * plan.thin_pitch,
        };
        if grid.near(c.point, min_dist) || target.avoids(c.point) {
            continue;
        }
        // Supports are made as large as their job needs, never thinner than the setting:
        // the first layers of an island must stick to the tip, and the lowest part of a model
        // pulls hardest on its supports.
        let (mut tip_d, mut dia) = (s.tip_diameter_mm, s.diameter_mm);
        if c.reason == Reason::Island {
            tip_d *= 1.3;
        }
        if heavy {
            tip_d *= 1.15;
            dia *= 1.25;
        }
        let mut found = router
            .route(c.point, c.normal, dia, s.tip_length_mm)
            .map(|r| (r, tip_d, dia));
        if found.is_none() && c.reason.must() {
            // A tight spot: a shorter tip cone, but a support of the full size. A thin one
            // would snap and leave debris in the resin.
            found = router
                .route(c.point, c.normal, dia, s.tip_length_mm * 0.5)
                .map(|r| (r, tip_d, dia));
        }
        if found.is_none() && c.reason.must() {
            found = router
                .strut(c.point, c.normal, s.tip_length_mm * 0.5)
                .map(|r| (r, tip_d, dia));
        }
        let Some((mut route, tip_d, mut dia)) = found else {
            continue;
        };
        // A short support from the model to the model leaves two marks and a stub that is hard
        // to cut off, for an overhang that prints well without it.
        if let Foot::Model { point } = route.foot
            && !c.reason.must()
            && c.point.z - point.z < MIN_MODEL_DROP
        {
            continue;
        }
        // Tall supports sway; they get a thicker body, up to half as much again at 13 cm.
        let length = route.knee.unwrap_or(route.joint).z - router.base_top;
        if route.foot == Foot::Plate {
            dia *= 1.0 + ((length - 30.0) / 200.0).clamp(0.0, 0.5);
        }
        // Parenting: a support next to a trunk leans over and joins it instead of going down on
        // its own. Fewer feet, a smaller raft, and trunks that hold each other.
        let own_column = route.knee.is_none() && route.foot == Foot::Plate;
        let mut joined = false;
        if s.auto_parent
            && own_column
            && let Some((k, knee)) =
                router.join(&trunks, route.joint, dia, join_reach, MAX_CHILDREN)
        {
            route.knee = Some(knee);
            trunks[k].children += 1;
            // A trunk that carries more gets thicker.
            let trunk = &mut placed[trunks[k].index];
            trunk.diameter = trunk.diameter.max(dia) * 1.15;
            joined = true;
        }
        if own_column && !joined {
            trunks.push(Trunk {
                xy: route.joint.truncate(),
                top: route.joint.z,
                index: placed.len(),
                children: 0,
            });
        }
        grid.add(c.point);
        placed.push(Support {
            id: 0,
            tip: c.point - position,
            normal: c.normal,
            joint: route.joint - position,
            knee: route.knee.map(|k| k - position),
            foot: match route.foot {
                Foot::Plate => Foot::Plate,
                Foot::Model { point } => Foot::Model {
                    point: point - position,
                },
            },
            tip_diameter: tip_d,
            diameter: dia,
            manual: false,
        });
    }
    for p in placed {
        set.push(p);
    }

    // 3. Braces and raft.
    if s.auto_bracing {
        brace_all(&mut set, &router, position);
    }
    set.rebuild_raft(s.raft, s.raft_margin_mm);
    set
}

/// Vertical span of a plate support's body, absolute heights.
fn column_span(set: &SupportSet, s: &Support, position: Vec3) -> Option<(f32, f32)> {
    (s.foot == Foot::Plate).then(|| {
        (
            set.base_top() + 0.6,
            s.column_top().z + position.z - s.diameter * 0.6,
        )
    })
}

/// Adds diagonal braces between the trunks `a` and `b`, where both stand next to each other and
/// the braces miss the model. Returns how many were added.
fn brace_pair(set: &mut SupportSet, router: &Router, position: Vec3, a: u32, b: u32) -> usize {
    let (Some(sa), Some(sb)) = (set.get(a).copied(), set.get(b).copied()) else {
        return 0;
    };
    let (Some((a0, a1)), Some((b0, b1))) = (
        column_span(set, &sa, position),
        column_span(set, &sb, position),
    ) else {
        return 0;
    };
    let pa = sa.column_top().truncate() + position.truncate();
    let pb = sb.column_top().truncate() + position.truncate();
    let dist = pa.distance(pb);
    let (lo, hi) = (a0.max(b0), a1.min(b1));
    if dist < 0.8 || hi - lo < 1.0 {
        return 0;
    }
    // Each brace climbs at 45°; flatter ones (down to about 25°) only where the trunks are short.
    let rise = dist.min(hi - lo);
    if rise < dist * 0.45 {
        return 0;
    }
    // Close trunks get a brace every `bracing_spacing_mm`, far ones an unbroken zigzag.
    let period = router.s.bracing_spacing_mm.max(1.0).max(rise);
    let dia = (0.6 * sa.diameter.min(sb.diameter)).max(0.4);
    let mut added = 0;
    let mut forward = true;
    let mut z = lo;
    while z + rise <= hi + 1e-3 {
        let (from, to) = if forward { (pa, pb) } else { (pb, pa) };
        let p0 = from.extend(z);
        let d = to.extend(z + rise) - p0;
        let len = d.length();
        // The ends sit inside the bodies, so only the middle has to be clear.
        if len > 1.0
            && router.clear(
                p0 + d / len * 0.5,
                p0 + d / len * (len - 0.5),
                dia / 2.0 + 0.1,
            )
        {
            let (ia, ib) = if forward { (a, b) } else { (b, a) };
            set.braces.push(Brace {
                a: ia,
                b: ib,
                za: z - position.z,
                zb: z + rise - position.z,
                diameter: dia,
            });
            added += 1;
        }
        forward = !forward;
        z += period;
    }
    added
}

/// The trunks of a set: supports with their own straight body down to the plate, one per place
/// (supports that joined a trunk share its place). Returns (id, place), sorted by id.
fn trunk_nodes(set: &SupportSet) -> Vec<(u32, Vec2)> {
    let mut best: std::collections::HashMap<(i32, i32), (f32, u32, Vec2)> = Default::default();
    for p in set.plate_feet() {
        let c = p.column_top();
        let key = ((c.x * 20.0).round() as i32, (c.y * 20.0).round() as i32);
        // The tallest body at a place stands for it.
        if best.get(&key).is_none_or(|(z, _, _)| c.z > *z) {
            best.insert(key, (c.z, p.id, c.truncate()));
        }
    }
    let mut nodes: Vec<(u32, Vec2)> = best.into_values().map(|(_, id, xy)| (id, xy)).collect();
    nodes.sort_by_key(|n| n.0);
    nodes
}

/// How far apart two trunks may stand and still get braces.
fn brace_reach(s: &SupportSettings) -> f32 {
    (spacing_for(s) * 2.5).clamp(4.0, 10.0)
}

/// Every trunk is tied to this many neighbours, if it has them.
const BRACE_NEIGHBOURS: usize = 3;

/// Connects the trunks into a lattice: every trunk is tied to its nearest neighbours, and a
/// spanning tree over all of them makes sure no group stands alone.
fn brace_all(set: &mut SupportSet, router: &Router, position: Vec3) {
    let max_d = brace_reach(router.s);
    let nodes = trunk_nodes(set);
    let n = nodes.len();
    // Near pairs, found through a grid so big sets stay quick.
    let mut cells: std::collections::HashMap<(i32, i32), Vec<usize>> = Default::default();
    let cell_of = |p: Vec2| ((p.x / max_d).floor() as i32, (p.y / max_d).floor() as i32);
    for (i, (_, p)) in nodes.iter().enumerate() {
        cells.entry(cell_of(*p)).or_default().push(i);
    }
    let mut edges: Vec<(f32, usize, usize)> = Vec::new();
    for (i, (_, p)) in nodes.iter().enumerate() {
        let (cx, cy) = cell_of(*p);
        for dx in -1..=1 {
            for dy in -1..=1 {
                for &j in cells.get(&(cx + dx, cy + dy)).into_iter().flatten() {
                    let d = p.distance(nodes[j].1);
                    if j > i && d <= max_d {
                        edges.push((d, i, j));
                    }
                }
            }
        }
    }
    // Shortest first; a fixed order, so the same model always gets the same braces.
    edges.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)).then(a.2.cmp(&b.2)));
    let mut parent: Vec<usize> = (0..n).collect();
    fn find(p: &mut [usize], x: usize) -> usize {
        let mut r = x;
        while p[r] != r {
            p[r] = p[p[r]];
            r = p[r];
        }
        r
    }
    let mut degree = vec![0usize; n];
    for &(_, i, j) in &edges {
        let (ri, rj) = (find(&mut parent, i), find(&mut parent, j));
        let wanted = degree[i] < BRACE_NEIGHBOURS || degree[j] < BRACE_NEIGHBOURS;
        // Too many ties to one trunk only make the supports hard to remove.
        let room = degree[i] < 2 * BRACE_NEIGHBOURS && degree[j] < 2 * BRACE_NEIGHBOURS;
        if (ri != rj || (wanted && room))
            && brace_pair(set, router, position, nodes[i].0, nodes[j].0) > 0
        {
            parent[ri] = rj;
            degree[i] += 1;
            degree[j] += 1;
        }
    }
}

/// A horizontal bar between the trunks `a` and `b`, at a height where both have a body. Short
/// supports have no room for a zigzag of braces; the bar makes them one piece with their
/// neighbours. Returns how many were added.
fn tie_pair(set: &mut SupportSet, router: &Router, position: Vec3, a: u32, b: u32) -> usize {
    let (Some(sa), Some(sb)) = (set.get(a).copied(), set.get(b).copied()) else {
        return 0;
    };
    let (Some((a0, a1)), Some((b0, b1))) = (
        column_span(set, &sa, position),
        column_span(set, &sb, position),
    ) else {
        return 0;
    };
    let pa = sa.column_top().truncate() + position.truncate();
    let pb = sb.column_top().truncate() + position.truncate();
    let dist = pa.distance(pb);
    let (lo, hi) = (a0.max(b0), a1.min(b1));
    if dist < 0.8 || hi - lo < 0.4 {
        return 0;
    }
    let z = (lo + hi) / 2.0;
    let p0 = pa.extend(z);
    let d = pb.extend(z) - p0;
    let len = d.length();
    let diameter = (0.6 * sa.diameter.min(sb.diameter)).max(0.4);
    // The ends sit inside the bodies, so only the middle has to be clear.
    if !router.clear(
        p0 + d / len * 0.5,
        p0 + d / len * (len - 0.5),
        diameter / 2.0 + 0.1,
    ) {
        return 0;
    }
    set.braces.push(Brace {
        a,
        b,
        za: z - position.z,
        zb: z - position.z,
        diameter,
    });
    1
}

/// Ties the support `id` to the trunks next to it: cross braces where there is room for them, a
/// bar where there is none. Returns the trunks it is tied to.
fn link_new(
    set: &mut SupportSet,
    router: &Router,
    position: Vec3,
    id: u32,
    reach: f32,
) -> Vec<u32> {
    let Some(me) = set.get(id).copied() else {
        return Vec::new();
    };
    // A support that stands on the model has nothing below it to be tied to.
    if me.foot != Foot::Plate {
        return Vec::new();
    }
    let here = me.column_top().truncate();
    let mut near: Vec<(f32, u32)> = trunk_nodes(set)
        .into_iter()
        .filter(|(o, _)| *o != id)
        .map(|(o, xy)| (xy.distance(here), o))
        .filter(|(d, _)| *d <= reach)
        .collect();
    near.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
    let mut tied = Vec::new();
    for (_, o) in near {
        if tied.len() >= BRACE_NEIGHBOURS {
            break;
        }
        let (a, b) = (id.min(o), id.max(o));
        if brace_pair(set, router, position, a, b) > 0 || tie_pair(set, router, position, a, b) > 0
        {
            tied.push(o);
        }
    }
    tied
}

/// Ties every trunk that has no brace to the trunks next to it, so that taking a support away
/// never leaves a neighbour standing alone.
pub fn relink(set: &mut SupportSet, target: &Target, position: Vec3, s: &SupportSettings) {
    if set.supports.len() < 2 {
        return;
    }
    let router = target.router(s, set.base_top());
    let reach = brace_reach(s).max(20.0);
    let nodes = trunk_nodes(set);
    let mut tied: std::collections::HashSet<u32> =
        set.braces.iter().flat_map(|b| [b.a, b.b]).collect();
    for (id, _) in nodes {
        if tied.contains(&id) {
            continue;
        }
        for o in link_new(set, &router, position, id, reach) {
            tied.insert(o);
        }
        tied.insert(id);
    }
}

/// Adds one support by hand at `point` (on the model surface, world space) with the surface
/// `normal`. It becomes part of what is there already: next to a trunk it leans over and joins
/// it (when parenting is on), otherwise it gets its own body and, with `brace`, braces to the
/// trunks around it. Returns its id.
pub fn add_manual(
    set: &mut SupportSet,
    bvh: &Bvh,
    position: Vec3,
    point: Vec3,
    normal: Vec3,
    s: &SupportSettings,
    brace: bool,
) -> Option<u32> {
    add_manual_for(set, &Target::solid(bvh), position, point, normal, s, brace)
}

/// Like [`add_manual`], for a model that may be hollow.
pub fn add_manual_for(
    set: &mut SupportSet,
    target: &Target,
    position: Vec3,
    point: Vec3,
    normal: Vec3,
    s: &SupportSettings,
    brace: bool,
) -> Option<u32> {
    if set.is_empty() {
        set.raft_thickness = s.raft_thickness_mm;
        set.base_diameter = s.base_diameter_mm;
    }
    // The height of the feet follows the setting, so a new support stands on what is drawn.
    set.base_height = s.base_height_mm;
    let raft_wanted = s.raft;
    set.base = s.base;
    if raft_wanted && s.base == BaseKind::Raft && !set.has_base() {
        set.raft = vec![Vec2::ZERO; 3];
    }
    let router = target.router(s, set.base_top());
    let mut route = router.route(point, normal, s.diameter_mm, s.tip_length_mm)?;
    // Join a trunk that stands close by.
    let own_column = route.knee.is_none() && route.foot == Foot::Plate;
    if s.auto_parent && own_column {
        let nodes = trunk_nodes(set);
        let trunks: Vec<Trunk> = nodes
            .iter()
            .enumerate()
            .filter_map(|(index, (id, xy))| {
                let t = set.get(*id)?;
                let c = t.column_top();
                let children = set
                    .plate_feet()
                    .filter(|o| {
                        o.id != *id && o.column_top().truncate().distance(c.truncate()) < 0.05
                    })
                    .count();
                Some(Trunk {
                    xy: *xy + position.truncate(),
                    top: c.z + position.z,
                    index,
                    children: children.min(255) as u8,
                })
            })
            .collect();
        // A support asked for by hand reaches further and may join a trunk that is full for
        // the automatic ones: the user wants it there.
        if let Some((k, knee)) = router.join(
            &trunks,
            route.joint,
            s.diameter_mm,
            spacing_for(s) * 1.6,
            2 * MAX_CHILDREN,
        ) {
            route.knee = Some(knee);
            let id = nodes[trunks[k].index].0;
            if let Some(t) = set.supports.iter_mut().find(|t| t.id == id) {
                t.diameter = t.diameter.max(s.diameter_mm) * 1.15;
            }
        }
    }
    let joined = own_column && route.knee.is_some();
    let id = set.push(Support {
        id: 0,
        tip: point - position,
        normal,
        joint: route.joint - position,
        knee: route.knee.map(|k| k - position),
        foot: match route.foot {
            Foot::Plate => Foot::Plate,
            Foot::Model { point } => Foot::Model {
                point: point - position,
            },
        },
        tip_diameter: s.tip_diameter_mm,
        diameter: s.diameter_mm,
        manual: true,
    });
    if brace && !joined {
        // A support asked for by hand reaches further than the automatic ones: the user wants
        // it to be part of what is there.
        link_new(set, &router, position, id, brace_reach(s).max(20.0));
    }
    set.rebuild_raft(raft_wanted, s.raft_margin_mm);
    Some(id)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::geometry::build_mesh;
    use copal_mesh::Mesh;
    use glam::{EulerRot, Mat4, Quat};

    fn tilted_cube(lift: f32) -> (Bvh, Vec3) {
        let cube = Mesh::cuboid(Vec3::splat(20.0));
        let rot = Quat::from_euler(EulerRot::XYZ, 33f32.to_radians(), -16f32.to_radians(), 0.0);
        let m = Mat4::from_quat(rot);
        let b = Bvh::from_mesh(&cube, &m);
        let lo = b.bounds().unwrap().0;
        let position = Vec3::new(0.0, 0.0, lift - lo.z);
        (
            Bvh::from_mesh(&cube, &(Mat4::from_translation(position) * m)),
            position,
        )
    }

    /// A wall (5 mm thick, 22 mm tall) with a level plate (20 mm long, 2 mm thick) sticking
    /// out of it, as one welded mesh. The wall stands on z = 0, the plate is at z = 20..22.
    fn l_shape() -> Mesh {
        let profile: [(f32, f32); 7] = [
            (0.0, 0.0),
            (5.0, 0.0),
            (5.0, 20.0),
            (25.0, 20.0),
            (25.0, 22.0),
            (5.0, 22.0),
            (0.0, 22.0),
        ];
        let mut m = Mesh::default();
        for y in [-10.0f32, 10.0] {
            for (x, z) in profile {
                m.positions.push(Vec3::new(x, y, z));
            }
        }
        let n = profile.len() as u32;
        let mut tris = Vec::new();
        for i in 0..n {
            let (a, b) = (i, (i + 1) % n);
            tris.push([a, b, n + b]);
            tris.push([a, n + b, n + a]);
        }
        // The caps: the wall and the plate are two convex pieces.
        for base in [0, n] {
            for [a, b, c] in [[0, 1, 2], [0, 2, 5], [0, 5, 6], [2, 3, 4], [2, 4, 5]] {
                tris.push([base + a, base + b, base + c]);
            }
        }
        let inside = |p: Vec3| {
            p.y.abs() <= 10.0
                && ((0.0..=5.0).contains(&p.x) && (0.0..=22.0).contains(&p.z)
                    || (5.0..=25.0).contains(&p.x) && (20.0..=22.0).contains(&p.z))
        };
        for t in tris {
            let (a, b, c) = (
                m.positions[t[0] as usize],
                m.positions[t[1] as usize],
                m.positions[t[2] as usize],
            );
            let nrm = (b - a).cross(c - a).normalize_or_zero();
            let c = (a + b + c) / 3.0;
            m.triangles.push(if inside(c + nrm * 0.01) {
                [t[0], t[2], t[1]]
            } else {
                t
            });
        }
        assert!(m.volume() > 0.0);
        m
    }

    #[test]
    fn tilted_cube_is_held_from_below() {
        let s = SupportSettings::default();
        let (bvh, pos) = tilted_cube(5.0 + s.raft_thickness_mm);
        let set = generate(&bvh, pos, &s, Mode::Auto, None);
        eprintln!(
            "cube: {} supports, {} with knees, {} on the model, {} braces",
            set.supports.len(),
            set.supports.iter().filter(|x| x.knee.is_some()).count(),
            set.supports
                .iter()
                .filter(|x| matches!(x.foot, Foot::Model { .. }))
                .count(),
            set.braces.len()
        );
        assert!(
            set.supports.len() >= 25,
            "only {} supports",
            set.supports.len()
        );
        // The lowest corner is supported.
        let lowest = set
            .supports
            .iter()
            .map(|x| x.tip.z + pos.z)
            .fold(f32::INFINITY, f32::min);
        assert!(
            lowest < 5.0 + s.raft_thickness_mm + 0.3,
            "lowest tip at {lowest}"
        );
        // Every plate support stands on the raft and no body goes through the cube.
        for sp in set.plate_feet() {
            let top = sp.column_top() + pos;
            assert!(
                !bvh.occluded(top, Vec3::NEG_Z, 0.01, top.z - set.base_top()),
                "support {} hits the model",
                sp.id
            );
        }
        assert!(!set.braces.is_empty());
        // The feet are tied into one piece by a lattice on the plate.
        assert!(set.raft.is_empty() && set.pads.is_empty());
        assert!(set.bars.len() >= 5, "{} bars", set.bars.len());
        let mesh = build_mesh(&set, pos, &s);
        assert!(mesh.mesh.volume() > 0.0);
        assert_eq!(mesh.ranges.len(), set.supports.len());
    }

    #[test]
    fn every_level_adds_supports() {
        let (bvh, pos) = tilted_cube(8.0);
        let count = |level| {
            let s = SupportSettings {
                level,
                ..SupportSettings::default()
            };
            generate(&bvh, pos, &s, Mode::Auto, None).supports.len()
        };
        let (light, medium, heavy) = (
            count(SupportLevel::Light),
            count(SupportLevel::Medium),
            count(SupportLevel::Heavy),
        );
        assert!(light > 25, "only {light} supports in light");
        assert!(light < medium && medium < heavy, "{light} {medium} {heavy}");
    }

    #[test]
    fn thin_walls_get_supports_only_on_the_highest_level() {
        // A wall 1.5 mm thick standing straight up: it prints, but it is thin.
        let mut m = Mesh::cuboid(Vec3::new(1.5, 12.0, 20.0));
        let pos = Vec3::new(0.0, 0.0, 6.0);
        let bvh = Bvh::from_mesh(&m, &Mat4::from_translation(pos));
        let count = |level| {
            let s = SupportSettings {
                level,
                ..SupportSettings::default()
            };
            generate(&bvh, pos, &s, Mode::Auto, None)
                .supports
                .iter()
                .filter(|x| (x.tip.z + pos.z) > 10.0)
                .count()
        };
        assert_eq!(count(SupportLevel::Light), 0);
        assert_eq!(count(SupportLevel::Medium), 0);
        assert!(
            count(SupportLevel::Heavy) >= 4,
            "{}",
            count(SupportLevel::Heavy)
        );
        m.positions.clear();
    }

    #[test]
    fn a_support_that_loses_its_neighbour_is_tied_to_the_next() {
        let (bvh, pos) = tilted_cube(20.0);
        let s = SupportSettings::default();
        let mut set = SupportSet {
            raft_thickness: s.raft_thickness_mm,
            base_diameter: s.base_diameter_mm,
            ..SupportSet::default()
        };
        // Three trunks under the cube, away from it: only the first two are tied.
        let mut trunk = |x: f32| {
            set.push(Support {
                id: 0,
                tip: Vec3::new(x, -25.0, 18.0) - pos,
                normal: Vec3::NEG_Z,
                joint: Vec3::new(x, -25.0, 16.0) - pos,
                knee: None,
                foot: Foot::Plate,
                tip_diameter: 0.45,
                diameter: 1.2,
                manual: true,
            })
        };
        let (a, b, c) = (trunk(0.0), trunk(4.0), trunk(-4.0));
        set.braces.push(Brace {
            a,
            b,
            za: 8.0 - pos.z,
            zb: 8.0 - pos.z,
            diameter: 0.7,
        });
        // Taking the second one away takes the tie with it.
        assert_eq!(set.remove(&[b]), 1);
        assert!(set.braces.is_empty());
        relink(&mut set, &Target::solid(&bvh), pos, &s);
        assert!(
            set.braces
                .iter()
                .any(|x| (x.a == a && x.b == c) || (x.a == c && x.b == a)),
            "{:?}",
            set.braces
        );
    }

    #[test]
    fn a_raft_base_is_still_there_when_asked_for() {
        let s = SupportSettings {
            base: BaseKind::Raft,
            ..SupportSettings::default()
        };
        let (bvh, pos) = tilted_cube(5.0 + s.raft_thickness_mm);
        let set = generate(&bvh, pos, &s, Mode::Auto, None);
        assert!(set.raft.len() >= 3 && set.bars.is_empty());
        // The feet stand on the raft, not on the plate.
        assert!(set.base_top() > s.raft_thickness_mm);
    }

    #[test]
    fn no_stubs_from_buried_parts_or_narrow_grooves() {
        let s = SupportSettings::default();
        let lift = 5.0 + s.raft_thickness_mm;
        // A slab, a block sunk into its top (its underside is buried), and a lid that hangs
        // 1 mm over the slab (a groove under it).
        let mut m = Mesh::cuboid(Vec3::new(30.0, 30.0, 10.0));
        let mut block = Mesh::cuboid(Vec3::new(6.0, 8.0, 8.0));
        for p in &mut block.positions {
            *p += Vec3::new(-14.0, 0.0, 6.0);
        }
        let mut lid = Mesh::cuboid(Vec3::new(10.0, 30.0, 3.0));
        for p in &mut lid.positions {
            *p += Vec3::new(7.0, 0.0, 11.0);
        }
        m.append(&block);
        m.append(&lid);
        let mut post = Mesh::cuboid(Vec3::new(4.0, 30.0, 2.0));
        for p in &mut post.positions {
            *p += Vec3::new(13.0, 0.0, 9.5);
        }
        m.append(&post);
        let pos = Vec3::new(0.0, 0.0, lift);
        let bvh = Bvh::from_mesh(&m, &Mat4::from_translation(pos));
        let set = generate(&bvh, pos, &s, Mode::Auto, None);
        assert!(!set.supports.is_empty());
        for sp in &set.supports {
            let tip = sp.tip + pos;
            assert_eq!(
                bvh.winding(tip + sp.normal * 0.05),
                0,
                "a support inside at {tip}"
            );
            // Only the slab and the free part of the block hang over.
            assert!(
                tip.z < lift + 0.5 || (tip.x < -15.0 && tip.z < lift + 6.5),
                "{tip}"
            );
        }
    }

    #[test]
    fn a_ledge_the_model_holds_gets_no_support() {
        // A wall with a level plate sticking out of it, 5 mm above the plate. The underside
        // of the plate is a real overhang, but the strip next to the wall prints as a bridge.
        let m = l_shape();
        let pos = Vec3::ZERO;
        let bvh = Bvh::from_mesh(&m, &Mat4::IDENTITY);
        let s = SupportSettings::default();
        let set = generate(&bvh, pos, &s, Mode::Auto, None);
        assert!(
            set.supports.len() >= 10,
            "only {} supports",
            set.supports.len()
        );
        for sp in &set.supports {
            let tip = sp.tip + pos;
            // The wall's face is at x = 5; nothing closer than the bridge length.
            assert!(
                tip.x > 5.0 + BRIDGE - 0.05,
                "a support right at the wall: {tip}"
            );
            // Only the underside of the plate hangs over (the wall stands on the plate).
            assert!(
                (tip.z - 20.0).abs() < 0.05 && (5.0..=25.0).contains(&tip.x),
                "{tip}"
            );
        }
    }

    #[test]
    fn the_walls_of_an_engraved_groove_get_no_support() {
        // A slab with a 2 mm wide, 1 mm deep groove across its top, stood up steeply. The
        // groove wall that looks down is an overhang by its angle, but its lower edge sits on
        // the floor of the groove: it prints, and a support there would only leave a stub.
        let mut m = Mesh::cuboid(Vec3::new(30.0, 30.0, 9.0));
        for (y0, y1) in [(0.0, 14.0), (16.0, 30.0)] {
            let mut top = Mesh::cuboid(Vec3::new(30.0, y1 - y0, 1.0));
            for p in &mut top.positions {
                *p += Vec3::new(0.0, y0, 9.0);
            }
            m.append(&top);
        }
        let rot = Quat::from_euler(EulerRot::XYZ, 55f32.to_radians(), 0.0, 0.0);
        let mat = Mat4::from_quat(rot);
        let b = Bvh::from_mesh(&m, &mat);
        let pos = Vec3::new(0.0, 0.0, 5.0 - b.bounds().unwrap().0.z);
        let bvh = Bvh::from_mesh(&m, &(Mat4::from_translation(pos) * mat));
        let s = SupportSettings::default();
        let set = generate(&bvh, pos, &s, Mode::Auto, None);
        let found = find_overhangs(&bvh, 45f32.to_radians().cos(), 3.0, pos.z);
        // The groove wall is among the overhangs the analysis finds…
        let wall = Vec3::new(
            0.0,
            -(55f32.to_radians()).cos(),
            -(55f32.to_radians()).sin(),
        );
        assert!(
            found.contacts.iter().any(|c| c.normal.dot(wall) > 0.99),
            "the groove wall is not an overhang"
        );
        // …and the big face with the same direction is held from below.
        assert!(
            set.supports.len() >= 10,
            "only {} supports",
            set.supports.len()
        );
        for sp in &set.supports {
            // Back to the model's own coordinates.
            let local = rot.inverse() * (sp.tip + pos - pos);
            let on_wall = (local.y - 14.0).abs() < 0.02 && (8.9..=10.1).contains(&local.z);
            assert!(!on_wall, "a support on the groove wall at {local}");
        }
    }

    #[test]
    fn overhang_analysis_of_the_tilted_cube() {
        let (bvh, _) = tilted_cube(6.0);
        let zmin = bvh.bounds().unwrap().0.z;
        let o = find_overhangs(&bvh, 45f32.to_radians().cos(), 3.0, zmin);
        // Only the bottom face hangs over: one 20 × 20 mm area with four free rims.
        assert!((o.area - 400.0).abs() < 1.0, "{}", o.area);
        assert!((o.rim_length - 80.0).abs() < 0.5, "{}", o.rim_length);
        let count = |r: Reason| o.contacts.iter().filter(|c| c.reason == r).count();
        let (edge, grid) = (count(Reason::Edge), count(Reason::Grid));
        assert!((28..=36).contains(&edge), "{edge} edge points");
        assert!((60..=85).contains(&grid), "{grid} grid points");
        // Every point lies on the bottom face and looks down.
        for c in &o.contacts {
            assert!(c.normal.z < 0.0, "{c:?}");
            let (q, _) = bvh.closest_point(c.point, 1.0).expect("on the model");
            assert!(q.distance(c.point) < 1e-2, "{c:?}");
        }
    }

    #[test]
    fn a_smooth_ball_gets_no_rim_and_a_wall_under_a_shelf_counts() {
        // A ball: the overhang ends where the surface gets steep, with no edge there.
        let mut ball = Mesh::default();
        crate::geometry::sphere(&mut ball, Vec3::new(0.0, 0.0, 16.0), 10.0, 24, 32);
        let bvh = Bvh::from_mesh(&ball, &Mat4::IDENTITY);
        let o = find_overhangs(&bvh, 45f32.to_radians().cos(), 3.0, 6.0);
        assert!(o.rim_length < 1.0, "{}", o.rim_length);
        assert!(o.contacts.iter().any(|c| c.reason == Reason::Grid));

        // A plate sticking out of a wall: three rims are free, the one along the wall is held.
        let bvh = Bvh::from_mesh(&l_shape(), &Mat4::IDENTITY);
        let o = find_overhangs(&bvh, 45f32.to_radians().cos(), 3.0, 0.0);
        assert!((o.area - 400.0).abs() < 1.0, "{}", o.area);
        // 20 mm at the end and 20 mm on each side.
        assert!((o.rim_length - 60.0).abs() < 0.5, "{}", o.rim_length);
        let rims = o.contacts.iter().filter(|c| c.reason == Reason::Edge);
        assert!(rims.clone().count() >= 15, "{}", rims.clone().count());
        assert!(
            rims.clone().all(|c| c.point.x > 6.0),
            "{:?}",
            rims.collect::<Vec<_>>()
        );
    }

    #[test]
    fn close_supports_share_a_trunk_when_parenting_is_on() {
        let mut s = SupportSettings::default();
        let (bvh, pos) = tilted_cube(8.0 + s.raft_thickness_mm);
        s.auto_parent = false;
        let alone = generate(&bvh, pos, &s, Mode::Auto, None);
        assert!(alone.supports.iter().all(|x| x.knee.is_none()));
        s.auto_parent = true;
        let joined = generate(&bvh, pos, &s, Mode::Auto, None);
        assert_eq!(joined.supports.len(), alone.supports.len());
        let feet = |set: &SupportSet| {
            let mut places: Vec<(i32, i32)> = set
                .plate_feet()
                .map(|x| {
                    let c = x.column_top();
                    ((c.x * 100.0).round() as i32, (c.y * 100.0).round() as i32)
                })
                .collect();
            places.sort();
            places.dedup();
            places.len()
        };
        assert!(
            feet(&joined) < feet(&alone),
            "{} feet with parenting, {} without",
            feet(&joined),
            feet(&alone)
        );
    }

    #[test]
    fn islands_mode_supports_only_islands() {
        let s = SupportSettings::default();
        let (bvh, pos) = tilted_cube(6.0);
        let auto = generate(&bvh, pos, &s, Mode::Auto, None);
        let islands = generate(&bvh, pos, &s, Mode::Islands, None);
        assert!(!islands.supports.is_empty());
        assert!(islands.supports.len() < auto.supports.len());
    }

    /// Trunks of a set as (id, place), and for each trunk the trunks it is braced to.
    fn lattice(set: &SupportSet) -> (Vec<(u32, Vec2)>, Vec<Vec<usize>>) {
        let nodes = trunk_nodes(set);
        let index = |id: u32| nodes.iter().position(|n| n.0 == id);
        let mut ties = vec![Vec::new(); nodes.len()];
        for b in &set.braces {
            if let (Some(i), Some(j)) = (index(b.a), index(b.b))
                && !ties[i].contains(&j)
            {
                ties[i].push(j);
                ties[j].push(i);
            }
        }
        (nodes, ties)
    }

    #[test]
    fn supports_are_tied_into_one_lattice() {
        let s = SupportSettings::default();
        // High enough that every trunk has room for braces.
        let (bvh, pos) = tilted_cube(20.0);
        let set = generate(&bvh, pos, &s, Mode::Auto, None);
        let (nodes, ties) = lattice(&set);
        assert!(nodes.len() >= 20, "{} trunks", nodes.len());
        // Every trunk is tied to a neighbour, most of them to several.
        let alone = ties.iter().filter(|t| t.is_empty()).count();
        assert_eq!(alone, 0, "{alone} trunks stand alone");
        let well_tied = ties.iter().filter(|t| t.len() >= 2).count();
        assert!(
            well_tied * 10 >= nodes.len() * 8,
            "only {well_tied} of {} trunks have two ties",
            nodes.len()
        );
        // And all of them hang together: one group, reachable from the first trunk.
        let mut seen = vec![false; nodes.len()];
        let mut stack = vec![0];
        seen[0] = true;
        while let Some(i) = stack.pop() {
            for &j in &ties[i] {
                if !seen[j] {
                    seen[j] = true;
                    stack.push(j);
                }
            }
        }
        assert!(seen.iter().all(|x| *x), "the lattice is in several pieces");
        // No brace goes through the cube, and none is flatter than about 25°.
        for b in &set.braces {
            let (sa, sb) = (set.get(b.a).unwrap(), set.get(b.b).unwrap());
            let p0 = sa.column_top().truncate().extend(b.za) + pos;
            let p1 = sb.column_top().truncate().extend(b.zb) + pos;
            let d = p1 - p0;
            assert!(!bvh.occluded(p0, d.normalize(), 0.5, d.length() - 0.5));
            assert!(d.z.abs() >= d.truncate().length() * 0.44, "{b:?}");
        }
        // The same model, the same lattice.
        assert_eq!(generate(&bvh, pos, &s, Mode::Auto, None), set);
    }

    #[test]
    fn a_manual_support_joins_what_is_there_and_is_kept_on_regenerate() {
        let mut s = SupportSettings::default();
        let (bvh, pos) = tilted_cube(20.0);
        let mut set = generate(&bvh, pos, &s, Mode::Auto, None);
        // A point on the underside right next to a trunk: the new support becomes its branch.
        let middle = Vec2::new(-5.0, -3.0);
        let trunk = *set
            .plate_feet()
            .filter(|t| t.knee.is_none())
            .min_by(|a, b| {
                let d = |t: &Support| (t.joint + pos).truncate().distance(middle);
                d(a).total_cmp(&d(b))
            })
            .unwrap();
        let beside = trunk.joint + pos + Vec3::new(1.2, 0.8, 0.0);
        let hit = bvh
            .raycast(beside.truncate().extend(0.0), Vec3::Z, 0.0, 100.0)
            .unwrap();
        let before = set.plate_feet().count();
        let id = add_manual(&mut set, &bvh, pos, hit.point, hit.normal, &s, true).unwrap();
        let new = *set.get(id).unwrap();
        assert!(new.manual);
        let knee = new.knee.expect("it leans over to a trunk");
        let joined = set
            .plate_feet()
            .filter(|t| t.id != id && t.knee.is_none())
            .any(|t| t.joint.truncate().distance(knee.truncate()) < 1e-3 && t.joint.z >= knee.z);
        assert!(joined, "the branch ends on a trunk");
        assert_eq!(set.plate_feet().count(), before + 1);

        // With parenting off it gets its own body, tied to the trunks around it with braces.
        s.auto_parent = false;
        let mut set = generate(&bvh, pos, &s, Mode::Auto, None);
        let braces = set.braces.len();
        let hit = bvh
            .raycast(Vec3::new(-5.3, -3.1, 0.0), Vec3::Z, 0.0, 100.0)
            .unwrap();
        let id = add_manual(&mut set, &bvh, pos, hit.point, hit.normal, &s, true).unwrap();
        assert!(set.get(id).unwrap().knee.is_none());
        let mine = set.braces[braces..]
            .iter()
            .filter(|b| b.a == id || b.b == id)
            .count();
        assert!(mine >= 2, "{mine} braces to the new support");
        let tied: std::collections::HashSet<u32> = set.braces[braces..]
            .iter()
            .map(|b| if b.a == id { b.b } else { b.a })
            .collect();
        assert!(tied.len() >= 2, "tied to {} neighbours", tied.len());

        // Alone on a model without supports it still stands, and it stays when the automatic
        // supports are made again.
        let mut lone = SupportSet::default();
        let id = add_manual(&mut lone, &bvh, pos, hit.point, hit.normal, &s, true).unwrap();
        let again = generate(&bvh, pos, &s, Mode::Auto, Some(&lone));
        assert!(
            again
                .supports
                .iter()
                .any(|x| x.manual && x.tip == lone.get(id).unwrap().tip)
        );
    }

    #[test]
    fn an_island_inside_a_hollow_stands_on_the_floor_of_the_hollow() {
        let cube = |lo: Vec3, hi: Vec3| {
            let mut m = Mesh::cuboid(hi - lo);
            for p in &mut m.positions {
                *p += Vec3::new((lo.x + hi.x) / 2.0, (lo.y + hi.y) / 2.0, lo.z);
            }
            m
        };
        let s = SupportSettings::default();
        let lift = 5.0 + s.raft_thickness_mm;
        let pos = Vec3::new(0.0, 0.0, lift);
        let at = Mat4::from_translation(pos);
        // A 30 mm box with a 24 mm hollow, and a post that hangs from the ceiling of the hollow.
        let body = Bvh::from_mesh(
            &cube(Vec3::new(-15.0, -15.0, 0.0), Vec3::new(15.0, 15.0, 30.0)),
            &at,
        );
        let mut cavity = cube(Vec3::new(-12.0, -12.0, 3.0), Vec3::new(12.0, 12.0, 27.0));
        for t in &mut cavity.triangles {
            t.swap(1, 2);
        }
        cavity.append(&cube(
            Vec3::new(-2.0, -2.0, 15.0),
            Vec3::new(2.0, 2.0, 28.0),
        ));
        let cavity = Bvh::from_mesh(&cavity, &at);
        let target = Target {
            body: &body,
            cavity: Some(&cavity),
            avoid: &[],
            holes: &[],
        };
        let set = generate_for(&target, pos, &s, Mode::Islands, None);
        let inside: Vec<&Support> = set
            .supports
            .iter()
            .filter(|x| (x.tip.z - 15.0).abs() < 0.3 && x.tip.truncate().length() < 3.0)
            .collect();
        assert!(
            !inside.is_empty(),
            "the post got no support: {:?}",
            set.supports
        );
        for x in inside {
            let Foot::Model { point } = x.foot else {
                panic!("a support inside the hollow went to the plate: {x:?}");
            };
            assert!((point.z - 3.0).abs() < 0.05, "{point}");
        }
        // The same box seen as solid has only its bottom to hold.
        let solid = generate(&body, pos, &s, Mode::Islands, None);
        assert!(solid.supports.iter().all(|x| x.tip.z < 0.5));
    }

    /// How deep the vertices of a support mesh reach into the model, and how many do.
    fn reach_into(set: &SupportSet, bvh: &Bvh, pos: Vec3, s: &SupportSettings) -> (usize, f32) {
        let built = build_mesh(set, pos, s);
        let (mut count, mut deepest) = (0usize, 0.0f32);
        for (_, range) in &built.ranges {
            for t in &built.mesh.triangles[range.clone()] {
                for i in t {
                    let v = built.mesh.positions[*i as usize];
                    if bvh.winding(v) >= 1 {
                        let d = bvh
                            .closest_point(v, 5.0)
                            .map_or(5.0, |(q, _)| q.distance(v));
                        count += 1;
                        deepest = deepest.max(d);
                    }
                }
            }
        }
        (count, deepest)
    }

    #[test]
    fn supports_reach_into_the_model_only_at_their_tips() {
        let s = SupportSettings::default();
        let (bvh, pos) = tilted_cube(6.0);
        let set = generate(&bvh, pos, &s, Mode::Auto, None);
        assert!(!set.supports.is_empty());
        // With the tip depth of the settings the round tips reach 0.1 mm in, a hair more where
        // the face is sloped. With no depth at all they only touch.
        let (count, deepest) = reach_into(&set, &bvh, pos, &s);
        assert!(count > 0 && deepest <= s.tip_embed_mm + 0.15, "{deepest}");
        let touch = SupportSettings {
            tip_embed_mm: 0.0,
            ..s
        };
        let (_, deepest) = reach_into(&set, &bvh, pos, &touch);
        assert!(deepest <= 0.15, "{deepest}");
        // Twice the depth, twice as deep.
        let deeper = SupportSettings {
            tip_embed_mm: 0.2,
            ..s
        };
        let (_, deepest) = reach_into(&set, &bvh, pos, &deeper);
        assert!(
            deepest > s.tip_embed_mm + 0.05 && deepest <= 0.35,
            "{deepest}"
        );
    }

    #[test]
    fn nothing_is_driven_through_a_thin_wall() {
        // A plate with a thin fin hanging under it. Supports under the plate stand right next
        // to the fin, and a body that only checks a few rays beside it would cut through.
        let lift = 6.0;
        let mut plate = Mesh::cuboid(Vec3::new(24.0, 12.0, 3.0));
        for p in &mut plate.positions {
            *p += Vec3::new(0.0, 0.0, lift + 10.0);
        }
        let mut fin = Mesh::cuboid(Vec3::new(0.2, 12.0, 9.0));
        for p in &mut fin.positions {
            *p += Vec3::new(0.6, 0.0, lift + 1.0);
        }
        let fin_bvh = Bvh::from_mesh(&fin, &Mat4::IDENTITY);
        let mut both = plate.clone();
        both.append(&fin);
        let pos = Vec3::ZERO;
        let bvh = Bvh::from_mesh(&both, &Mat4::IDENTITY);
        let s = SupportSettings::default();
        let set = generate(&bvh, pos, &s, Mode::Auto, None);
        let under = set
            .supports
            .iter()
            .filter(|x| x.tip.z > lift + 9.0 && (x.tip.x - 0.6).abs() < 4.0)
            .count();
        assert!(
            under >= 4,
            "only {under} supports under the plate: {:?}",
            set.supports
        );
        for sp in &set.supports {
            let joint = sp.joint + pos;
            let top = sp.column_top() + pos;
            // The body and the bend stay out of the fin.
            assert!(
                fin_bvh.segment_clear(joint, top, sp.diameter / 2.0 - 0.05),
                "support {} goes through the fin: {sp:?}",
                sp.id
            );
            if sp.foot == Foot::Plate {
                let bottom = Vec3::new(top.x, top.y, set.base_top());
                assert!(
                    fin_bvh.segment_clear(top, bottom, sp.diameter / 2.0 - 0.05),
                    "support {} goes through the fin: {sp:?}",
                    sp.id
                );
            }
        }
        for b in &set.braces {
            let (sa, sb) = (set.get(b.a).unwrap(), set.get(b.b).unwrap());
            let p0 = sa.column_top().truncate().extend(b.za) + pos;
            let p1 = sb.column_top().truncate().extend(b.zb) + pos;
            assert!(
                fin_bvh.segment_clear(p0, p1, b.diameter / 2.0 - 0.05),
                "a brace goes through the fin: {b:?}"
            );
        }
        // The tip of a support on the plate right beside the fin must not be inside it.
        for sp in &set.supports {
            assert!(
                fin_bvh.segment_clear(sp.tip + pos, sp.joint + pos, 0.0) || sp.tip.z < lift + 1.5
            );
        }
    }

    #[test]
    fn a_wider_foot_keeps_clear_of_the_model() {
        // The plate and the thin fin of the test above, with bodies that grow from 1.2 mm at
        // the top to 3 mm at the foot: the foot is what has to stay out of the fin.
        let lift = 6.0;
        let mut plate = Mesh::cuboid(Vec3::new(24.0, 12.0, 3.0));
        for p in &mut plate.positions {
            *p += Vec3::new(0.0, 0.0, lift + 10.0);
        }
        let mut fin = Mesh::cuboid(Vec3::new(0.2, 12.0, 9.0));
        for p in &mut fin.positions {
            *p += Vec3::new(0.6, 0.0, lift + 1.0);
        }
        let fin_bvh = Bvh::from_mesh(&fin, &Mat4::IDENTITY);
        let mut both = plate.clone();
        both.append(&fin);
        let bvh = Bvh::from_mesh(&both, &Mat4::IDENTITY);
        let s = SupportSettings {
            body_base_diameter_mm: 3.0,
            ..SupportSettings::default()
        };
        let set = generate(&bvh, Vec3::ZERO, &s, Mode::Auto, None);
        assert!(!set.supports.is_empty());
        for sp in &set.supports {
            if sp.foot != Foot::Plate {
                continue;
            }
            let top = sp.column_top();
            let bottom = Vec3::new(top.x, top.y, set.base_top());
            let foot = sp.diameter / 2.0 * s.body_base_diameter_mm / s.diameter_mm;
            assert!(
                fin_bvh.segment_clear(top, bottom, foot - 0.05),
                "support {} with a wide foot goes through the fin: {sp:?}",
                sp.id
            );
        }
    }

    #[test]
    fn supports_keep_away_from_drain_holes() {
        let s = SupportSettings::default();
        let (bvh, pos) = tilted_cube(8.0);
        let free = generate(&bvh, pos, &s, Mode::Auto, None);
        // A hole right where a support stands.
        let spot = free.supports[free.supports.len() / 2].tip + pos;
        let avoid = [(spot, 1.5)];
        let target = Target {
            body: &bvh,
            cavity: None,
            avoid: &avoid,
            holes: &[],
        };
        let set = generate_for(&target, pos, &s, Mode::Auto, None);
        assert!(
            set.supports
                .iter()
                .all(|x| (x.tip + pos).distance(spot) >= 1.35)
        );
        assert!(set.supports.len() + 6 >= free.supports.len());
    }
}
