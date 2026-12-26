//! The Prepare step: supports (auto, islands only, by hand, select and delete), island check,
//! hollowing and drain holes. Heavy work runs in the background.

use std::collections::HashMap;
use std::ops::Range;
use std::sync::Arc;
use std::thread::JoinHandle;

use copal_core::prepare::{
    AutoHoles, AutoPrepare, AutoSupports, EditHoles, HoleOp, Hollow, HollowResult, Orient,
    OrientResult, PrepareOptions, PreparedObject,
};
use copal_core::supports::{Goal, Island, Mode, SupportLevel, SupportSet};
use copal_core::{Batch, Command, Document, ObjectId};
use copal_mesh::Mesh;
use egui::{DragValue, RichText, Ui};
use glam::Vec3;

use crate::camera::Ray;
use crate::look::Look;
use crate::panels::tab_button;
use crate::t;
use crate::widgets::{self, ButtonKind};
use crate::workspace::{LineKind, Workspace};

/// What a click in the 3D view does in the Prepare step.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum PrepTool {
    /// Pick models, orbit the view.
    #[default]
    Look,
    /// Click supports to select them (Shift adds), Delete removes them.
    Select,
    /// Click on the model to add a support there.
    AddSupport,
    /// Click a support to remove it with everything that ties it to its neighbours.
    Erase,
    /// Click on the model to add a drain hole there.
    AddHole,
}

/// Supports made for one object in the background: the set and where the object goes.
type SupportJob = (ObjectId, Mode, Result<(SupportSet, Vec3), String>);

pub(crate) enum JobResult {
    Orient(Vec<(ObjectId, Goal, Result<OrientResult, String>)>),
    Prepare(Vec<(ObjectId, PrepareOptions, Result<PreparedObject, String>)>),
    Supports(Vec<SupportJob>),
    Hollow(Vec<(ObjectId, f32, f32, Result<HollowResult, String>)>),
    Holes(Vec<(ObjectId, Result<AutoHoles, String>)>),
    Islands(Vec<(ObjectId, Result<Vec<Island>, String>)>),
}

/// The steps of "Prepare for printing", in the order they run. The number is the place of the
/// step in `PreparedObject::steps` and in the marks of the panel.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PrepStep {
    Orient = 0,
    Hollow = 1,
    Holes = 2,
    Supports = 3,
}

impl PrepStep {
    pub const ALL: [PrepStep; 4] = [
        PrepStep::Orient,
        PrepStep::Hollow,
        PrepStep::Holes,
        PrepStep::Supports,
    ];

    pub fn index(self) -> usize {
        self as usize
    }
}

/// How long a step shows its loading sign before the model changes, even when the work itself
/// took less. A change that comes at once is hard to notice; half a second is easy to follow.
const STEP_TIME: std::time::Duration = std::time::Duration::from_millis(500);

/// Work running in the background.
pub struct PrepJob {
    pub label: String,
    /// The steps it works on (they show the loading sign).
    pub steps: [bool; 4],
    /// It is the island check that follows automatic supports: its result is how the supports
    /// are marked.
    pub after_supports: bool,
    pub started: std::time::Instant,
    pub(crate) handle: Option<JoinHandle<JobResult>>,
}

/// A support mesh ready to draw, cached per object.
pub(crate) struct CachedSupports {
    key: (usize, u32, u64),
    pub mesh: Arc<Mesh>,
    pub ranges: Vec<(u32, Range<usize>)>,
    /// Mesh of the selected supports only (for highlighting).
    pub selected: Option<(Vec<u32>, Arc<Mesh>)>,
}

pub(crate) struct PrepState {
    /// The diameter of the support body at its foot the last time the Supports tab was drawn,
    /// so a change there makes the supports again.
    pub(crate) foot_diameter_seen: Option<f32>,
    pub tool: PrepTool,
    pub mode: Mode,
    /// Selected supports: (object, support id).
    pub selection: Vec<(ObjectId, u32)>,
    pub job: Option<PrepJob>,
    /// Last island check: islands without supports.
    pub islands: Option<Vec<(ObjectId, Vec<Island>)>>,
    pub cache: HashMap<ObjectId, CachedSupports>,
    pub resize_diameter: f32,
    pub resize_tip: f32,
    /// What automatic orientation aims for.
    pub goal: Goal,
    /// What "Prepare for printing" runs: orientation, drain holes, supports. (Hollowing follows
    /// the project setting `hollow.enabled`.)
    pub steps: [bool; 3],
    /// How the last run of each step went and when it ended (see [`PrepStep`]).
    pub status: [Option<(bool, std::time::Instant)>; 4],
    /// The drain hole check of the selected object, remembered until something changes:
    /// (what it was made for, the check, the number of holes).
    pub(crate) hole_status: Option<(HoleKey, copal_core::prepare::HoleCheck, usize)>,
}

impl Default for PrepState {
    fn default() -> Self {
        Self {
            foot_diameter_seen: None,
            tool: PrepTool::default(),
            mode: Mode::default(),
            selection: Vec::new(),
            job: None,
            islands: None,
            cache: HashMap::new(),
            resize_diameter: 0.0,
            resize_tip: 0.0,
            goal: Goal::default(),
            steps: [true; 3],
            status: [None; 4],
            hole_status: None,
        }
    }
}

/// The three levels of automatic supports: (label, hint) in the chosen language.
pub(crate) fn levels() -> [(String, String); 3] {
    [
        (t!("prep-level-light"), t!("prep-level-light-hint")),
        (t!("prep-level-medium"), t!("prep-level-medium-hint")),
        (t!("prep-level-heavy"), t!("prep-level-heavy-hint")),
    ]
}

/// The kinds of base under the supports: (label, hint) in the chosen language.
pub(crate) fn bases() -> [(String, String); 3] {
    [
        (t!("prep-base-raft"), t!("prep-base-raft-hint")),
        (t!("prep-base-pads"), t!("prep-base-pads-hint")),
        (t!("prep-base-none"), t!("prep-base-none-hint")),
    ]
}

impl Workspace {
    /// Which of [`bases()`] the project uses.
    pub(crate) fn base_choice(&self) -> usize {
        let s = &self.doc().settings.supports;
        if !s.raft {
            return 2;
        }
        match s.base {
            copal_core::supports::BaseKind::Raft => 0,
            // `grid` is the old name of the lattice base.
            copal_core::supports::BaseKind::Pads | copal_core::supports::BaseKind::Grid => 1,
        }
    }

    /// Picks a base and rebuilds it under the supports that are there, as one undo step each.
    pub(crate) fn set_base(&mut self, i: usize) {
        let line = match i {
            0 => "supports.set raft=true base=raft",
            1 => "supports.set raft=true base=pads",
            _ => "supports.set raft=false",
        };
        self.run(line);
        let ids: Vec<ObjectId> = self
            .doc()
            .objects()
            .iter()
            .filter(|o| o.prep.has_supports())
            .map(|o| o.id)
            .collect();
        for id in ids {
            self.run(&format!("supports.base id={id}"));
        }
    }
}

/// What a drain hole check depends on: object, hollow, number and depth of the holes.
type HoleKey = (ObjectId, usize, usize, u32);

/// The line of [`copal_core::prepare::HoleCheck::summary`] in the language of the windows.
fn hole_line(check: &copal_core::prepare::HoleCheck, holes: usize) -> String {
    if check.cavities == 0 {
        return if holes == 0 {
            t!("prep-hole-solid")
        } else {
            t!("prep-hole-solid-with-holes", "holes" => holes)
        };
    }
    let mut parts = Vec::new();
    if check.closed > 0 {
        parts.push(if check.cavities == 1 {
            t!("prep-hole-closed-one")
        } else {
            t!(
                "prep-hole-closed-many",
                "closed" => check.closed,
                "cavities" => check.cavities
            )
        });
    }
    if !check.blind.is_empty() {
        parts.push(if check.blind.len() == 1 {
            t!("prep-hole-blind-one", "holes" => check.blind.len())
        } else {
            t!("prep-hole-blind-many", "holes" => check.blind.len())
        });
    }
    if check.single > 0 && check.closed == 0 {
        parts.push(t!("prep-hole-second"));
    }
    if parts.is_empty() {
        t!("prep-hole-open", "holes" => holes)
    } else {
        parts.join("; ")
    }
}

/// Mesh of a support set placed at height `z` (and X = Y = 0); the view adds X and Y.
pub(crate) fn support_mesh<'a>(
    state: &'a mut PrepState,
    id: ObjectId,
    set: &Arc<SupportSet>,
    z: f32,
    s: &copal_core::presets::SupportSettings,
) -> &'a CachedSupports {
    let key = (Arc::as_ptr(set) as usize, z.to_bits(), shape_key(s));
    let stale = state.cache.get(&id).is_none_or(|c| c.key != key);
    if stale {
        let built = copal_core::supports::build_mesh(set, Vec3::new(0.0, 0.0, z), s);
        state.cache.insert(
            id,
            CachedSupports {
                key,
                mesh: Arc::new(built.mesh),
                ranges: built.ranges,
                selected: None,
            },
        );
    }
    let sel: Vec<u32> = state
        .selection
        .iter()
        .filter(|(o, _)| *o == id)
        .map(|(_, s)| *s)
        .collect();
    let c = state.cache.get_mut(&id).expect("just inserted");
    let need = !sel.is_empty() && c.selected.as_ref().is_none_or(|(ids, _)| *ids != sel);
    if sel.is_empty() {
        c.selected = None;
    } else if need {
        let mut m = Mesh::default();
        for (sid, range) in &c.ranges {
            if sel.contains(sid) {
                for t in &c.mesh.triangles[range.clone()] {
                    let base = m.positions.len() as u32;
                    for i in t {
                        m.positions.push(c.mesh.positions[*i as usize]);
                    }
                    m.triangles.push([base, base + 1, base + 2]);
                }
            }
        }
        c.selected = Some((sel, Arc::new(m)));
    }
    state.cache.get(&id).expect("present")
}

/// A number for the settings that shape the support mesh, so a changed setting rebuilds it.
fn shape_key(s: &copal_core::presets::SupportSettings) -> u64 {
    use std::hash::{Hash, Hasher};
    let mut h = std::collections::hash_map::DefaultHasher::new();
    (
        s.tip_shape,
        s.tip_diameter_mm.to_bits(),
        s.tip_embed_mm.to_bits(),
        s.tip_break_mm.to_bits(),
        s.diameter_mm.to_bits(),
        s.body_base_diameter_mm.to_bits(),
    )
        .hash(&mut h);
    h.finish()
}

/// Distance from a ray to a segment, and the ray parameter at the closest point.
fn ray_segment(ray: &Ray, a: Vec3, b: Vec3) -> (f32, f32) {
    let u = ray.dir;
    let v = b - a;
    let w = ray.origin - a;
    let (aa, bb, cc, dd, ee) = (u.dot(u), u.dot(v), v.dot(v), u.dot(w), v.dot(w));
    let den = aa * cc - bb * bb;
    let (mut sc, mut tc) = if den.abs() < 1e-9 {
        (0.0, if bb > cc { dd / bb } else { ee / cc })
    } else {
        ((bb * ee - cc * dd) / den, (aa * ee - bb * dd) / den)
    };
    tc = tc.clamp(0.0, 1.0);
    sc = sc.max(0.0);
    if den.abs() >= 1e-9 {
        // Recompute sc for the clamped tc.
        sc = ((a + v * tc - ray.origin).dot(u) / aa).max(0.0);
    }
    let p = ray.origin + u * sc;
    let q = a + v * tc;
    (p.distance(q), sc)
}

/// The support under a ray: (object, support id, distance along the ray).
pub(crate) fn pick_support(
    doc: &Document,
    ray: &Ray,
    tolerance: f32,
) -> Option<(ObjectId, u32, f32)> {
    let mut best: Option<(ObjectId, u32, f32)> = None;
    for o in doc.objects() {
        let Some(set) = &o.prep.supports else {
            continue;
        };
        let pos = o.transform.translation;
        for s in &set.supports {
            let mut pts = vec![s.tip + pos, s.joint + pos];
            if let Some(k) = s.knee {
                pts.push(k + pos);
            }
            let top = *pts.last().unwrap_or(&pos);
            let bottom = match s.foot {
                copal_core::supports::Foot::Plate => Vec3::new(top.x, top.y, set.base_top()),
                copal_core::supports::Foot::Model { point } => point + pos,
            };
            pts.push(bottom);
            for w in pts.windows(2) {
                let (d, t) = ray_segment(ray, w[0], w[1]);
                if d < s.diameter / 2.0 + tolerance && best.is_none_or(|(_, _, bt)| t < bt) {
                    best = Some((o.id, s.id, t));
                }
            }
        }
    }
    best
}

impl Workspace {
    pub(crate) fn job_running(&self) -> bool {
        self.prep.job.is_some()
    }

    fn start_job(
        &mut self,
        label: &str,
        steps: [bool; 4],
        after_supports: bool,
        f: impl FnOnce() -> JobResult + Send + 'static,
    ) {
        if self.prep.job.is_some() {
            self.log(LineKind::Error, "wait for the running task to finish");
            return;
        }
        self.log(LineKind::Info, format!("{label}…"));
        self.prep.job = Some(PrepJob {
            label: label.to_string(),
            steps,
            after_supports,
            started: std::time::Instant::now(),
            handle: Some(std::thread::spawn(f)),
        });
    }

    /// Marks a step as finished: a tick when it worked, a cross when it did not.
    fn mark_step(&mut self, step: PrepStep, ok: bool) {
        self.prep.status[step.index()] = Some((ok, std::time::Instant::now()));
    }

    /// Objects to work on: the selected one, or all.
    fn prep_targets(&self, all: bool) -> Vec<ObjectId> {
        match (all, self.selected) {
            (false, Some(id)) => vec![id],
            _ => self.doc().objects().iter().map(|o| o.id).collect(),
        }
    }

    pub fn auto_supports(&mut self, all: bool) {
        let ids = self.prep_targets(all);
        if ids.is_empty() {
            return;
        }
        let doc = self.doc().clone();
        let mode = self.prep.mode;
        self.prep.islands = None;
        self.start_job(
            "Adding supports",
            [false, false, false, true],
            false,
            move || {
                JobResult::Supports(
                    ids.into_iter()
                        .map(|id| {
                            let r = copal_core::prepare::auto_supports(&doc, id, mode)
                                .map_err(|e| e.to_string());
                            (id, mode, r)
                        })
                        .collect(),
                )
            },
        );
    }

    /// Turns the selected model (or all) the best way up for printing.
    pub fn auto_orient(&mut self, all: bool) {
        let ids = self.prep_targets(all);
        if ids.is_empty() {
            return;
        }
        let doc = self.doc().clone();
        let goal = self.prep.goal;
        self.prep.islands = None;
        self.start_job(
            "Looking for the best orientation",
            [true, false, false, false],
            false,
            move || {
                JobResult::Orient(
                    ids.into_iter()
                        .map(|id| {
                            let r = copal_core::prepare::orient_object(&doc, id, goal)
                                .map_err(|e| e.to_string());
                            (id, goal, r)
                        })
                        .collect(),
                )
            },
        );
    }

    /// What "Prepare for printing" will do: the steps checked in the panel, in order.
    pub fn prepare_options(&self) -> PrepareOptions {
        PrepareOptions {
            orient: self.prep.steps[0].then_some(self.prep.goal),
            hollow: self.doc().settings.hollow.enabled,
            holes: self.prep.steps[1],
            supports: self.prep.steps[2].then_some(self.prep.mode),
        }
    }

    /// The checked steps of "Prepare for printing" as the panel marks them.
    fn prepare_steps(&self) -> [bool; 4] {
        let o = self.prepare_options();
        [o.orient.is_some(), o.hollow, o.holes, o.supports.is_some()]
    }

    /// Orientation, hollow, drain holes and supports for the selected model (or all), in one go.
    pub fn prepare_for_printing(&mut self, all: bool) {
        let ids = self.prep_targets(all);
        if ids.is_empty() {
            return;
        }
        let doc = self.doc().clone();
        let opts = self.prepare_options();
        let steps = self.prepare_steps();
        self.prep.islands = None;
        self.start_job("Preparing for printing", steps, false, move || {
            JobResult::Prepare(
                ids.into_iter()
                    .map(|id| {
                        let r = copal_core::prepare::prepare_object(&doc, id, opts)
                            .map_err(|e| e.to_string());
                        (id, opts, r)
                    })
                    .collect(),
            )
        });
    }

    pub fn hollow_selected(&mut self, all: bool) {
        let ids = self.prep_targets(all);
        if ids.is_empty() {
            return;
        }
        let doc = self.doc().clone();
        let h = doc.settings.hollow;
        self.start_job("Hollowing", [false, true, false, false], false, move || {
            JobResult::Hollow(
                ids.into_iter()
                    .map(|id| {
                        let r = copal_core::prepare::hollow_object_detailed(
                            &doc,
                            id,
                            h.wall_thickness_mm,
                            h.voxel_mm,
                        )
                        .map_err(|e| e.to_string());
                        (id, h.wall_thickness_mm, h.voxel_mm, r)
                    })
                    .collect(),
            )
        });
    }

    /// Drain holes for the hollow of the selected model (or of every hollow one): every pool of
    /// resin gets a hole at its lowest point, big pools a second one for air.
    pub fn auto_holes(&mut self) {
        let ids: Vec<ObjectId> = self
            .prep_targets(self.selected.is_none())
            .into_iter()
            .filter(|id| {
                self.doc()
                    .object(*id)
                    .is_some_and(|o| o.prep.cavity.is_some())
            })
            .collect();
        if ids.is_empty() {
            self.log(
                LineKind::Error,
                "drain holes need a hollow model: hollow it first",
            );
            self.mark_step(PrepStep::Holes, false);
            return;
        }
        let doc = self.doc().clone();
        self.start_job(
            "Adding drain holes",
            [false, false, true, false],
            false,
            move || {
                JobResult::Holes(
                    ids.into_iter()
                        .map(|id| {
                            let r = copal_core::prepare::auto_holes(&doc, id, 0, None)
                                .map_err(|e| e.to_string());
                            (id, r)
                        })
                        .collect(),
                )
            },
        );
    }

    /// Looks for islands that would print in mid-air. `after_supports`: this is the check that
    /// follows automatic supports, so its result is how the supports are marked.
    pub fn check_islands(&mut self) {
        self.check_islands_after(false);
    }

    fn check_islands_after(&mut self, after_supports: bool) {
        let doc = self.doc().clone();
        let ids: Vec<ObjectId> = doc.objects().iter().map(|o| o.id).collect();
        self.start_job(
            "Looking for islands",
            [false, false, false, true],
            after_supports,
            move || {
                JobResult::Islands(
                    ids.into_iter()
                        .map(|id| {
                            (
                                id,
                                copal_core::prepare::unsupported_islands(&doc, id)
                                    .map_err(|e| e.to_string()),
                            )
                        })
                        .collect(),
                )
            },
        );
    }

    /// Applies a finished background task. Call every frame.
    pub fn poll_prep_job(&mut self, ctx: &egui::Context) {
        let Some(job) = &mut self.prep.job else {
            return;
        };
        if !job.handle.as_ref().is_some_and(|h| h.is_finished()) {
            ctx.request_repaint_after(std::time::Duration::from_millis(100));
            return;
        }
        // The model changes only after the step has shown its loading sign for a moment.
        let elapsed = job.started.elapsed();
        if elapsed < STEP_TIME {
            ctx.request_repaint_after(STEP_TIME - elapsed);
            return;
        }
        let secs = elapsed.as_secs_f32();
        let label = job.label.clone();
        let steps = job.steps;
        let after_supports = job.after_supports;
        let result = job.handle.take().map(|h| h.join());
        self.prep.job = None;
        let Some(Ok(result)) = result else {
            self.log(LineKind::Error, format!("{label} stopped unexpectedly"));
            for step in PrepStep::ALL {
                if steps[step.index()] {
                    self.mark_step(step, false);
                }
            }
            return;
        };
        let mut cmds: Vec<Box<dyn Command>> = Vec::new();
        let mut texts = Vec::new();
        // How each step of the task went: `None` when it was not part of it.
        let mut outcome: [Option<bool>; 4] = [None; 4];
        // Supports are checked for islands right after they are made.
        let mut check_after = false;
        match result {
            JobResult::Orient(list) => {
                let mut ok = !list.is_empty();
                for (id, goal, r) in list {
                    match r {
                        Ok(found) => {
                            let (b, a) = (found.before, found.after);
                            self.log(
                                LineKind::Info,
                                format!(
                                    "[{id}] biggest layer {:.0} → {:.0} mm², overhangs {:.0} → {:.0} mm², height {:.0} → {:.0} mm",
                                    b.peak_area,
                                    a.peak_area,
                                    b.overhang_area,
                                    a.overhang_area,
                                    b.height,
                                    a.height
                                ),
                            );
                            let c = Orient {
                                id,
                                goal,
                                precomputed: Some(found.transform),
                            };
                            texts.push(c.to_text().unwrap_or_default());
                            cmds.push(Box::new(c));
                        }
                        Err(e) => {
                            ok = false;
                            self.log(LineKind::Error, format!("[{id}] {e}"));
                        }
                    }
                }
                outcome[PrepStep::Orient.index()] = Some(ok);
            }
            JobResult::Prepare(list) => {
                for (id, opts, r) in list {
                    match r {
                        Ok(done) => {
                            for n in &done.notes {
                                self.log(LineKind::Info, format!("[{id}] {n}"));
                            }
                            for w in &done.warnings {
                                self.log(LineKind::Error, format!("[{id}] check: {w}"));
                            }
                            for step in PrepStep::ALL {
                                if let Some(ok) = done.steps[step.index()] {
                                    outcome[step.index()] =
                                        Some(outcome[step.index()].is_none_or(|o| o && ok));
                                }
                            }
                            let c = AutoPrepare {
                                id,
                                opts,
                                precomputed: Some(Arc::new(done)),
                            };
                            texts.push(c.to_text().unwrap_or_default());
                            cmds.push(Box::new(c));
                        }
                        Err(e) => {
                            self.log(LineKind::Error, format!("[{id}] {e}"));
                            for step in PrepStep::ALL {
                                if steps[step.index()] {
                                    outcome[step.index()] = Some(false);
                                }
                            }
                        }
                    }
                }
            }
            JobResult::Supports(list) => {
                check_after = true;
                let mut ok = !list.is_empty();
                for (id, mode, r) in list {
                    match r {
                        Ok((set, pos)) => {
                            self.log(
                                LineKind::Info,
                                format!(
                                    "[{id}] {} supports, {} braces",
                                    set.supports.len(),
                                    set.braces.len()
                                ),
                            );
                            if set.is_empty() {
                                ok = false;
                                self.log(
                                    LineKind::Error,
                                    format!("[{id}] nothing to support was found"),
                                );
                            }
                            let c = AutoSupports {
                                id,
                                mode,
                                precomputed: Some((Arc::new(set), pos)),
                            };
                            texts.push(c.to_text().unwrap_or_default());
                            cmds.push(Box::new(c));
                        }
                        Err(e) => {
                            ok = false;
                            self.log(LineKind::Error, format!("[{id}] {e}"));
                        }
                    }
                }
                outcome[PrepStep::Supports.index()] = Some(ok);
            }
            JobResult::Hollow(list) => {
                let mut ok = !list.is_empty();
                for (id, thickness, voxel, r) in list {
                    match r {
                        Ok(done) => {
                            let mut note =
                                format!("[{id}] hollow: {:.1} ml of resin saved", done.volume_ml);
                            if done.cavities > 1 {
                                note.push_str(&format!(", {} separate hollows", done.cavities));
                            }
                            if done.pockets_filled > 0 {
                                note.push_str(&format!(
                                    ", {} small pockets filled",
                                    done.pockets_filled
                                ));
                            }
                            if done.voxel > voxel + 1e-4 {
                                note.push_str(&format!(
                                    ", {:.2} mm voxels (big model)",
                                    done.voxel
                                ));
                            }
                            self.log(LineKind::Info, note);
                            let c = Hollow {
                                id,
                                thickness,
                                voxel,
                                precomputed: Some(Arc::new(done.cavity)),
                            };
                            texts.push(c.to_text().unwrap_or_default());
                            cmds.push(Box::new(c));
                        }
                        Err(e) => {
                            ok = false;
                            self.log(LineKind::Error, e);
                        }
                    }
                }
                outcome[PrepStep::Hollow.index()] = Some(ok);
            }
            JobResult::Holes(list) => {
                let mut ok = !list.is_empty();
                for (id, r) in list {
                    match r {
                        Ok(done) => {
                            self.log(
                                LineKind::Info,
                                format!(
                                    "[{id}] {} drain holes: {} at the lowest points of the hollow, {} for air",
                                    done.holes.len(),
                                    done.drains,
                                    done.air
                                ),
                            );
                            if done.missed > 0 {
                                ok = false;
                                self.log(
                                    LineKind::Error,
                                    format!(
                                        "[{id}] {} pools of resin got no hole: the model is too thin or too small there",
                                        done.missed
                                    ),
                                );
                            }
                            let c = EditHoles {
                                id,
                                op: HoleOp::Auto {
                                    max: 0,
                                    diameter: None,
                                },
                                text: format!("holes.auto id={id}"),
                                precomputed: Some(Arc::new(done)),
                            };
                            texts.push(c.to_text().unwrap_or_default());
                            cmds.push(Box::new(c));
                        }
                        Err(e) => {
                            ok = false;
                            self.log(LineKind::Error, format!("[{id}] {e}"));
                        }
                    }
                }
                outcome[PrepStep::Holes.index()] = Some(ok);
            }
            JobResult::Islands(list) => {
                let mut total = 0;
                let mut found = Vec::new();
                for (id, r) in list {
                    match r {
                        Ok(v) => {
                            total += v.len();
                            found.push((id, v));
                        }
                        Err(e) => self.log(LineKind::Error, e),
                    }
                }
                if total == 0 {
                    self.log(
                        LineKind::Info,
                        format!("Every island is supported ({secs:.1} s)"),
                    );
                } else {
                    self.log(
                        LineKind::Error,
                        format!("{total} islands without support — red dots in the 3D view"),
                    );
                }
                self.prep.islands = Some(found);
                if after_supports {
                    outcome[PrepStep::Supports.index()] = Some(total == 0);
                }
                for (i, ok) in outcome.iter().enumerate() {
                    if let Some(ok) = ok {
                        self.prep.status[i] = Some((*ok, std::time::Instant::now()));
                    }
                }
                return;
            }
        }
        if cmds.is_empty() {
            for (i, ok) in outcome.iter().enumerate() {
                if let Some(ok) = ok {
                    self.prep.status[i] = Some((*ok, std::time::Instant::now()));
                }
            }
            return;
        }
        let prompt = self.prompt_place();
        for t in &texts {
            self.log(
                LineKind::Input {
                    prompt: prompt.clone(),
                },
                t.clone(),
            );
        }
        let cmd: Box<dyn Command> = if cmds.len() == 1 {
            cmds.pop().expect("one")
        } else {
            Box::new(Batch::new(texts.join(" ; "), cmds))
        };
        let applied = match self.shell.session.execute(cmd) {
            Ok(()) => {
                self.log(LineKind::Info, format!("{label} took {secs:.1} s"));
                true
            }
            Err(e) => {
                self.log(LineKind::Error, e.to_string());
                false
            }
        };
        self.prep.selection.retain(|(o, s)| {
            self.shell
                .session
                .doc
                .object(*o)
                .and_then(|x| x.prep.supports.as_ref())
                .is_some_and(|set| set.get(*s).is_some())
        });
        // A step is only a success when its result is in the model and the check is happy.
        if applied && outcome[PrepStep::Holes.index()].is_some() {
            let ids: Vec<ObjectId> = self.doc().objects().iter().map(|o| o.id).collect();
            let opened = ids.iter().all(|id| {
                copal_core::prepare::hole_check(self.doc(), *id)
                    .is_ok_and(|c| c.ok() || c.cavities == 0)
            });
            if !opened {
                outcome[PrepStep::Holes.index()] = Some(false);
            }
        }
        for (i, ok) in outcome.iter().enumerate() {
            if let Some(ok) = ok {
                self.prep.status[i] = Some((*ok && applied, std::time::Instant::now()));
            }
        }
        if check_after && self.settings.check_islands_after_supports {
            self.check_islands_after(true);
        }
    }

    /// Removes the supports of the selected model, or of all models when none is selected.
    pub fn remove_supports(&mut self) {
        for id in self.prep_targets(self.selected.is_none()) {
            if self
                .doc()
                .object(id)
                .is_some_and(|o| o.prep.supports.is_some())
            {
                self.run(&format!("supports.clear id={id}"));
            }
        }
        self.prep.selection.clear();
    }

    /// Sets the support level of the project. Models that already have supports get new ones.
    pub fn set_support_level(&mut self, level: SupportLevel) {
        self.run(&format!("supports.set level={}", level.name()));
        self.regenerate_supports();
    }

    /// Sets how far support bodies stay from the model. Models that already have supports get
    /// new ones, so the change shows at once.
    pub fn set_support_distance(&mut self, mm: f32) {
        self.run(&format!("supports.set safe_distance_mm={mm}"));
        self.regenerate_supports();
    }

    /// Makes the automatic supports of the models that have supports again, with the settings
    /// as they are now.
    pub(crate) fn regenerate_supports(&mut self) {
        let ids: Vec<ObjectId> = self
            .prep_targets(self.selected.is_none())
            .into_iter()
            .filter(|id| {
                self.doc()
                    .object(*id)
                    .is_some_and(|o| o.prep.has_supports())
            })
            .collect();
        if ids.is_empty() || self.prep.job.is_some() {
            return;
        }
        let doc = self.doc().clone();
        let mode = self.prep.mode;
        self.prep.islands = None;
        self.start_job(
            "Adding supports",
            [false, false, false, true],
            false,
            move || {
                JobResult::Supports(
                    ids.into_iter()
                        .map(|id| {
                            let r = copal_core::prepare::auto_supports(&doc, id, mode)
                                .map_err(|e| e.to_string());
                            (id, mode, r)
                        })
                        .collect(),
                )
            },
        );
    }

    /// Adds to the selection every support tied to a selected one: by a brace, or by standing
    /// on the same trunk.
    pub fn select_linked_supports(&mut self) {
        use copal_core::supports::Foot;
        let mut add: Vec<(ObjectId, u32)> = Vec::new();
        for (oid, sid) in self.prep.selection.clone() {
            let Some(set) = self.doc().object(oid).and_then(|o| o.prep.supports.clone()) else {
                continue;
            };
            let place = |id: u32| {
                set.get(id).map(|s| {
                    let c = s.column_top().truncate();
                    ((c.x * 20.0).round() as i32, (c.y * 20.0).round() as i32)
                })
            };
            let mut seen = std::collections::HashSet::from([sid]);
            let mut stack = vec![sid];
            while let Some(id) = stack.pop() {
                let mine = place(id);
                let mut next: Vec<u32> = set.braces.iter().flat_map(|b| [b.a, b.b]).collect();
                for s in set.plate_feet() {
                    if mine.is_some() && place(s.id) == mine {
                        next.push(s.id);
                    }
                }
                for o in next {
                    if seen.insert(o) {
                        stack.push(o);
                        add.push((oid, o));
                    }
                }
            }
            let _ = Foot::Plate;
        }
        for k in add {
            if !self.prep.selection.contains(&k) {
                self.prep.selection.push(k);
            }
        }
    }

    pub fn delete_selected_supports(&mut self) {
        let mut by_object: HashMap<ObjectId, Vec<u32>> = HashMap::new();
        for (o, s) in self.prep.selection.drain(..) {
            by_object.entry(o).or_default().push(s);
        }
        for (o, ids) in by_object {
            let list: Vec<String> = ids.iter().map(|i| i.to_string()).collect();
            self.run(&format!("supports.remove id={o} sid={}", list.join(",")));
        }
    }

    /// The drain hole check of an object as one line in the language of the windows, and whether
    /// all is well. The check is remembered until the hollow or the holes change; the line is
    /// made again every time, so it follows the language.
    fn hole_status(&mut self, id: ObjectId) -> Option<(String, bool)> {
        let o = self.doc().object(id)?;
        let holes = o.prep.holes.len();
        let depth: f32 = o.prep.holes.iter().map(|h| h.depth + h.diameter).sum();
        let key: HoleKey = (
            id,
            o.prep
                .cavity
                .as_ref()
                .map_or(0, |c| Arc::as_ptr(c) as usize),
            holes,
            depth.to_bits(),
        );
        if !self
            .prep
            .hole_status
            .as_ref()
            .is_some_and(|(k, _, _)| *k == key)
        {
            let check = copal_core::prepare::hole_check(self.doc(), id).ok()?;
            self.prep.hole_status = Some((key, check, holes));
        }
        let (_, check, holes) = self.prep.hole_status.as_ref()?;
        Some((hole_line(check, *holes), check.ok()))
    }

    pub(crate) fn prepare_tools(&mut self, ui: &mut Ui, look: &Look, w: Option<f32>) {
        let faint = |ui: &mut Ui, t: &str| {
            ui.label(RichText::new(t).small().color(look.pal.text_faint));
        };
        let busy = self.job_running();
        let any = !self.doc().objects().is_empty();
        let target = if self.selected.is_some() {
            t!("prep-selected")
        } else {
            t!("prep-all")
        };
        let scope = self.prep_targets(self.selected.is_none());
        let is_hollow = scope.iter().any(|id| {
            self.doc()
                .object(*id)
                .is_some_and(|o| o.prep.cavity.is_some())
        });
        let has_holes = scope.iter().any(|id| {
            self.doc()
                .object(*id)
                .is_some_and(|o| !o.prep.holes.is_empty())
        });
        let supported = scope.iter().any(|id| {
            self.doc()
                .object(*id)
                .is_some_and(|o| o.prep.supports.is_some())
        });

        // The mark of a step: how its last run went and how long ago it ended.
        let now = std::time::Instant::now();
        let marks: [Option<(bool, f32)>; 4] = std::array::from_fn(|i| {
            self.prep.status[i].map(|(ok, at)| (ok, now.duration_since(at).as_secs_f32()))
        });
        let working: [bool; 4] =
            std::array::from_fn(|i| self.prep.job.as_ref().is_some_and(|j| j.steps[i]));
        let steps = self.prepare_steps();

        // ---- Everything in one click. The steps below do the same one by one.
        widgets::section(ui, look, &t!("prep-ready-in-one-click"));
        ui.add_enabled_ui(!busy && any && steps.iter().any(|s| *s), |ui| {
            if widgets::button_sized(
                ui,
                look,
                ButtonKind::Primary,
                t!("prep-prepare-for-printing", "target" => target),
                w,
            )
            .on_hover_text(t!(
                "prep-prepare-for-printing-hint",
                "key" => self.key_text("prepare")
            ))
            .clicked()
            {
                self.prepare_for_printing(false);
            }
        });
        faint(ui, &t!("prep-runs-the-steps-checked-below"));

        // ---- 1. Orientation.
        let mut on = self.prep.steps[0];
        if widgets::section_step(
            ui,
            look,
            &t!("prep-step-orient"),
            &mut on,
            &t!("prep-step-orient-hint"),
            working[PrepStep::Orient.index()],
            marks[PrepStep::Orient.index()],
        ) {
            self.prep.steps[0] = on;
        }
        let goals = [
            (t!("prep-goal-balanced"), t!("prep-goal-balanced-hint")),
            (t!("prep-goal-strong"), t!("prep-goal-strong-hint")),
            (t!("prep-goal-clean"), t!("prep-goal-clean-hint")),
            (t!("prep-goal-low"), t!("prep-goal-low-hint")),
        ];
        let current = Goal::ALL.iter().position(|g| *g == self.prep.goal);
        if let Some(i) = widgets::choice_row(ui, look, &goals, current) {
            self.prep.goal = Goal::ALL[i];
        }
        ui.add_enabled_ui(!busy && any, |ui| {
            if widgets::button_sized(
                ui,
                look,
                ButtonKind::Normal,
                t!("prep-auto-orient", "target" => target),
                w,
            )
            .on_hover_text(t!(
                "prep-auto-orient-hint",
                "key" => self.key_text("orient")
            ))
            .clicked()
            {
                self.auto_orient(false);
            }
        });

        // ---- 2. Hollow: wall, then hollow / make solid.
        let mut on = self.doc().settings.hollow.enabled;
        if widgets::section_step(
            ui,
            look,
            &t!("prep-step-hollow"),
            &mut on,
            &t!("prep-step-hollow-hint"),
            working[PrepStep::Hollow.index()],
            marks[PrepStep::Hollow.index()],
        ) {
            self.run(&format!("hollow.set enabled={on}"));
        }
        let h = self.doc().settings.hollow;
        ui.horizontal(|ui| {
            ui.label(RichText::new(t!("prep-wall")).color(look.pal.text_weak));
            let mut t = h.wall_thickness_mm;
            let r = ui.add(
                DragValue::new(&mut t)
                    .speed(0.05)
                    .range(0.5..=20.0)
                    .suffix(" mm"),
            );
            if r.drag_stopped() || (r.changed() && !r.dragged()) {
                self.run(&format!("hollow.set wall_thickness_mm={t}"));
            }
        });
        match widgets::button_row(
            ui,
            look,
            &[
                (t!("prep-hollow"), t!("prep-hollow-hint"), !busy && any),
                (
                    t!("prep-make-solid"),
                    t!("prep-make-solid-hint"),
                    !busy && is_hollow,
                ),
            ],
        ) {
            Some(0) => self.hollow_selected(false),
            Some(_) => {
                for id in scope.clone() {
                    if self
                        .doc()
                        .object(id)
                        .is_some_and(|o| o.prep.cavity.is_some())
                    {
                        self.run(&format!("object.unhollow id={id}"));
                    }
                }
            }
            None => {}
        }

        // ---- 3. Drain holes: automatic, by hand, remove.
        let mut on = self.prep.steps[1];
        if widgets::section_step(
            ui,
            look,
            &t!("prep-step-holes"),
            &mut on,
            &t!("prep-step-holes-hint"),
            working[PrepStep::Holes.index()],
            marks[PrepStep::Holes.index()],
        ) {
            self.prep.steps[1] = on;
        }
        match widgets::button_row(
            ui,
            look,
            &[
                (
                    t!("prep-auto-holes"),
                    t!("prep-auto-holes-hint"),
                    !busy && is_hollow,
                ),
                (t!("remove"), t!("prep-remove-holes-hint"), has_holes),
            ],
        ) {
            Some(0) => self.auto_holes(),
            Some(_) => {
                for id in scope.clone() {
                    if self
                        .doc()
                        .object(id)
                        .is_some_and(|o| !o.prep.holes.is_empty())
                    {
                        self.run(&format!("holes.clear id={id}"));
                    }
                }
            }
            None => {}
        }
        ui.horizontal_wrapped(|ui| {
            if tab_button(
                ui,
                look,
                self.prep.tool == PrepTool::AddHole,
                &t!("prep-add-by-click"),
                false,
            )
            .on_hover_text(t!("prep-add-by-click-hint"))
            .clicked()
            {
                self.prep.tool = if self.prep.tool == PrepTool::AddHole {
                    PrepTool::Look
                } else {
                    PrepTool::AddHole
                };
            }
            ui.label(RichText::new("Ø").color(look.pal.text_weak));
            let mut d = h.drain_hole_diameter_mm;
            let r = ui.add(
                DragValue::new(&mut d)
                    .speed(0.05)
                    .range(0.5..=20.0)
                    .suffix(" mm"),
            );
            if r.drag_stopped() || (r.changed() && !r.dragged()) {
                self.run(&format!("hollow.set drain_hole_diameter_mm={d}"));
            }
        });
        if let Some(id) = self.selected.or_else(|| scope.first().copied())
            && let Some((text, ok)) = self.hole_status(id)
        {
            let name = self
                .doc()
                .object(id)
                .map(|o| o.name.clone())
                .unwrap_or_default();
            let color = if ok {
                look.pal.text_faint
            } else {
                look.pal.error
            };
            ui.label(
                RichText::new(format!("{name}: {text}"))
                    .small()
                    .color(color),
            );
        }

        // ---- 4. Supports: level, base and mode, the big button, then the tools for single supports.
        let mut on = self.prep.steps[2];
        if widgets::section_step(
            ui,
            look,
            &t!("prep-step-supports"),
            &mut on,
            &t!("prep-step-supports-hint"),
            working[PrepStep::Supports.index()],
            marks[PrepStep::Supports.index()],
        ) {
            self.prep.steps[2] = on;
        }
        let level = SupportLevel::ALL
            .iter()
            .position(|l| *l == self.doc().settings.supports.level);
        if let Some(i) = widgets::choice_row(ui, look, &levels(), level)
            && SupportLevel::ALL[i] != self.doc().settings.supports.level
        {
            self.set_support_level(SupportLevel::ALL[i]);
        }
        ui.label(
            RichText::new(t!("prep-base-on-the-plate"))
                .small()
                .color(look.pal.text_weak),
        );
        let base = self.base_choice();
        if let Some(i) = widgets::choice_row(ui, look, &bases(), Some(base))
            && i != base
        {
            self.set_base(i);
        }
        ui.horizontal_wrapped(|ui| {
            ui.label(RichText::new(t!("prep-where")).color(look.pal.text_weak));
            if tab_button(
                ui,
                look,
                self.prep.mode == Mode::Auto,
                &t!("prep-everywhere"),
                false,
            )
            .on_hover_text(t!("prep-everywhere-hint"))
            .clicked()
            {
                self.prep.mode = Mode::Auto;
            }
            if tab_button(
                ui,
                look,
                self.prep.mode == Mode::Islands,
                &t!("prep-islands-only"),
                false,
            )
            .on_hover_text(t!("prep-islands-only-hint"))
            .clicked()
            {
                self.prep.mode = Mode::Islands;
            }
        });
        // How far the supports stay from the model, and how deep their tips sit in it.
        let sup = self.doc().settings.supports;
        ui.label(
            RichText::new(t!("prep-distance-from-model"))
                .small()
                .color(look.pal.text_weak),
        )
        .on_hover_text(t!("prep-distance-from-model-hint"));
        let mut v = sup.safe_distance_mm;
        let r = ui.add(egui::Slider::new(&mut v, 0.1..=3.0).suffix(" mm"));
        if r.drag_stopped() || (r.changed() && !r.dragged()) {
            self.set_support_distance(v);
        }
        ui.label(
            RichText::new(t!("prep-tip-depth-in-the-model"))
                .small()
                .color(look.pal.text_weak),
        )
        .on_hover_text(t!("prep-tip-depth-in-the-model-hint"));
        let mut v = sup.tip_embed_mm;
        let r = ui.add(egui::Slider::new(&mut v, 0.0..=0.5).suffix(" mm"));
        if r.drag_stopped() || (r.changed() && !r.dragged()) {
            self.run(&format!("supports.set tip_embed_mm={v}"));
        }
        ui.add_enabled_ui(!busy && any, |ui| {
            if widgets::button_sized(
                ui,
                look,
                ButtonKind::Normal,
                t!("prep-auto-supports", "target" => target),
                w,
            )
            .on_hover_text(t!(
                "prep-auto-supports-hint",
                "key" => self.key_text("auto_supports")
            ))
            .clicked()
            {
                self.auto_supports(false);
            }
            if self.selected.is_some()
                && self.doc().objects().len() > 1
                && widgets::button_sized(
                    ui,
                    look,
                    ButtonKind::Normal,
                    t!("prep-auto-supports-for-all-models"),
                    w,
                )
                .clicked()
            {
                self.auto_supports(true);
            }
        });
        ui.horizontal_wrapped(|ui| {
            ui.label(RichText::new(t!("prep-click")).color(look.pal.text_weak));
            for (tool, name, hint) in [
                (
                    PrepTool::Look,
                    t!("prep-tool-view"),
                    t!("prep-tool-view-hint"),
                ),
                (
                    PrepTool::Select,
                    t!("prep-tool-select"),
                    t!("prep-tool-select-hint"),
                ),
                (PrepTool::AddSupport, t!("add"), t!("prep-tool-add-hint")),
                (
                    PrepTool::Erase,
                    t!("prep-tool-erase"),
                    t!("prep-tool-erase-hint"),
                ),
            ] {
                if tab_button(ui, look, self.prep.tool == tool, &name, false)
                    .on_hover_text(hint)
                    .clicked()
                {
                    self.prep.tool = tool;
                }
            }
        });
        if self.prep.tool == PrepTool::AddSupport {
            let mut s = self.doc().settings.supports;
            if ui
                .checkbox(&mut s.auto_parent, t!("prep-join-the-nearest-support"))
                .on_hover_text(t!("prep-join-the-nearest-support-hint"))
                .changed()
            {
                self.run(&format!("supports.set auto_parent={}", s.auto_parent));
            }
            if ui
                .checkbox(
                    &mut s.manual_bracing,
                    t!("prep-tie-to-neighbours-with-braces"),
                )
                .on_hover_text(t!("prep-tie-to-neighbours-with-braces-hint"))
                .changed()
            {
                self.run(&format!("supports.set manual_bracing={}", s.manual_bracing));
            }
        }
        let n = self.prep.selection.len();
        if n > 0 {
            ui.label(t!("prep-supports-selected", "n" => n));
            if self.prep.resize_diameter <= 0.0 {
                self.prep.resize_diameter = self.doc().settings.supports.diameter_mm;
                self.prep.resize_tip = self.doc().settings.supports.tip_diameter_mm;
            }
            ui.horizontal(|ui| {
                ui.label(t!("prep-body"));
                ui.add(
                    DragValue::new(&mut self.prep.resize_diameter)
                        .speed(0.02)
                        .range(0.3..=5.0)
                        .suffix(" mm"),
                );
                ui.label(t!("prep-tip"));
                ui.add(
                    DragValue::new(&mut self.prep.resize_tip)
                        .speed(0.01)
                        .range(0.1..=2.0)
                        .suffix(" mm"),
                );
            });
            match widgets::button_row(
                ui,
                look,
                &[
                    (t!("prep-apply-size"), t!("prep-apply-size-hint"), true),
                    (t!("delete"), t!("prep-delete-selected-supports-hint"), true),
                    (t!("prep-linked"), t!("prep-linked-hint"), true),
                    (t!("prep-deselect"), t!("prep-deselect-hint"), true),
                ],
            ) {
                Some(0) => {
                    let mut by_object: HashMap<ObjectId, Vec<String>> = HashMap::new();
                    for (o, s) in &self.prep.selection {
                        by_object.entry(*o).or_default().push(s.to_string());
                    }
                    let (d, t) = (self.prep.resize_diameter, self.prep.resize_tip);
                    for (o, ids) in by_object {
                        self.run(&format!(
                            "supports.resize id={o} sid={} diameter={d} tip={t}",
                            ids.join(",")
                        ));
                    }
                }
                Some(1) => self.delete_selected_supports(),
                Some(2) => self.select_linked_supports(),
                Some(_) => self.prep.selection.clear(),
                None => {}
            }
        }
        match widgets::button_row(
            ui,
            look,
            &[
                (
                    t!("prep-check-islands"),
                    t!("prep-check-islands-hint"),
                    !busy && any,
                ),
                (t!("prep-overhangs"), t!("prep-overhangs-hint"), any),
                (
                    t!("remove"),
                    t!("prep-remove-supports-hint"),
                    !busy && supported,
                ),
            ],
        ) {
            Some(0) => self.check_islands(),
            Some(1) => {
                let who = self
                    .selected
                    .map(|id| id.to_string())
                    .unwrap_or_else(|| "all".into());
                self.run(&format!("overhangs {who}"));
            }
            Some(_) => self.remove_supports(),
            None => {}
        }
        if let Some(found) = &self.prep.islands {
            let total: usize = found.iter().map(|(_, v)| v.len()).sum();
            let (text, color) = if total == 0 {
                (t!("prep-all-islands-are-supported"), look.pal.text_weak)
            } else {
                (
                    t!("prep-islands-without-support", "n" => total),
                    look.pal.error,
                )
            };
            ui.label(RichText::new(text).color(color));
        }
        let counts: Vec<String> = self
            .doc()
            .objects()
            .iter()
            .filter_map(|o| {
                o.prep.supports.as_ref().map(|s| {
                    t!(
                        "prep-support-counts",
                        "name" => o.name.clone(),
                        "supports" => s.supports.len(),
                        "braces" => s.braces.len(),
                    )
                })
            })
            .collect();
        if !counts.is_empty() {
            faint(ui, &counts.join(" · "));
        }

        widgets::section(ui, look, &t!("prep-objects"));
        self.scene_list(ui, look);
    }
}
