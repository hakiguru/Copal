//! Automatic orientation: which way up a model prints best.
//!
//! A resin print fails when a layer pulls harder on the film than the supports and the plate
//! can hold. So a good orientation needs few supports, keeps every layer small, is not too
//! tall and does not stand on a narrow base. We try many directions for "down" and score each
//! one with numbers that are cheap to get:
//!
//! - the model as a coarse voxel grid gives the area of every layer for any direction and the
//!   shadow on the plate,
//! - the faces, grouped by direction, give the area that hangs over.
//!
//! The directions tried are spread evenly over the sphere and the model's own: its largest
//! faces, the edges between them and the corners. A boxy model then lands on a clean angle
//! instead of a hair off it. The best few are refined step by step.

use copal_slice::{Raster, Slicer};
use glam::{Quat, Vec2, Vec3};
use rayon::prelude::*;

/// What matters most when choosing an orientation.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Goal {
    /// Few supports, small layers, not too tall.
    #[default]
    Balanced,
    /// The smallest layers: the least pull on the film and the plate.
    Strong,
    /// The least area that hangs over.
    FewSupports,
    /// The lowest print.
    Fast,
}

impl Goal {
    pub const ALL: [Goal; 4] = [Goal::Balanced, Goal::Strong, Goal::FewSupports, Goal::Fast];

    pub fn parse(s: &str) -> Option<Goal> {
        match s {
            "balanced" | "auto" => Some(Goal::Balanced),
            "strong" | "safe" => Some(Goal::Strong),
            "supports" | "few-supports" => Some(Goal::FewSupports),
            "fast" | "low" => Some(Goal::Fast),
            _ => None,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Goal::Balanced => "balanced",
            Goal::Strong => "strong",
            Goal::FewSupports => "supports",
            Goal::Fast => "fast",
        }
    }

    /// Weights of (supports, layer area, height, narrow base).
    fn weights(self) -> [f32; 4] {
        match self {
            Goal::Balanced => [25.0, 4.0, 0.6, 0.8],
            Goal::Strong => [8.0, 10.0, 0.2, 0.6],
            Goal::FewSupports => [40.0, 2.0, 0.3, 0.6],
            Goal::Fast => [8.0, 2.0, 6.0, 0.6],
        }
    }
}

/// Numbers that describe one orientation.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct OrientStats {
    /// Height of the print, mm.
    pub height: f32,
    /// Area of the biggest layer, mm².
    pub peak_area: f32,
    /// The most a layer grows over one millimetre of height, mm². A flat face that looks down
    /// shows up here.
    pub growth: f32,
    /// Area of all faces that point down more steeply than the overhang angle, mm².
    pub overhang_area: f32,
    /// The overhang area with flatter faces counted more: they need the most supports and show
    /// the most marks. Level faces count in full, faces at the overhang angle a quarter.
    pub support_load: f32,
    /// Area the model covers on the plate seen from above, mm². The supports stand on it.
    pub footprint: f32,
    /// Area of faces that stand straight up, mm².
    pub upright_area: f32,
}

impl OrientStats {
    /// How tall the model is for how wide it stands: a tall model on a narrow base sways on its
    /// supports with every peel and breaks off. 1 is a cube.
    pub fn slenderness(&self) -> f32 {
        self.height / self.footprint.max(1e-6).sqrt()
    }
}

/// Up to this angle from straight up a face counts as upright.
const UPRIGHT: f32 = 0.208;

/// Voxels along the longest side of the model.
const GRID: f32 = 44.0;

/// Plate area used when no printer is given, mm².
const TYPICAL_PLATE: f32 = 218.88 * 122.88;

/// A way to turn the model.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Oriented {
    /// Turns the model as given into the print orientation.
    pub rotation: Quat,
    pub stats: OrientStats,
    /// Lower is better. Only comparable for the same model and goal.
    pub score: f32,
}

/// A model prepared for trying orientations.
pub struct Analyzer {
    /// Centers of the voxels inside the model.
    voxels: Vec<Vec3>,
    /// The voxels that print: all of them, or only the walls of a hollow.
    walls: Vec<Vec3>,
    voxel: f32,
    /// The middle of the model.
    center: Vec3,
    /// Faces grouped by direction: (unit normal, area).
    normals: Vec<(Vec3, f32)>,
    surface: f32,
    cos_limit: f32,
}

/// For every voxel of `layers`: whether it lies within `wall` mm of the outside.
fn shell_depth(layers: &[Vec<bool>], nx: usize, ny: usize, wall: f32, v: f32) -> Vec<Vec<bool>> {
    let nz = layers.len();
    let steps = (wall / v).ceil().max(1.0) as u16;
    let mut dist = vec![u16::MAX; nx * ny * nz];
    let mut queue = std::collections::VecDeque::new();
    let id = |c: usize, r: usize, k: usize| (k * ny + r) * nx + c;
    for k in 0..nz {
        for r in 0..ny {
            for c in 0..nx {
                let inside = layers[k][r * nx + c];
                let border =
                    c == 0 || r == 0 || c + 1 == nx || r + 1 == ny || k == 0 || k + 1 == nz;
                if !inside {
                    dist[id(c, r, k)] = 0;
                    queue.push_back((c, r, k));
                } else if border {
                    dist[id(c, r, k)] = 1;
                    queue.push_back((c, r, k));
                }
            }
        }
    }
    while let Some((c, r, k)) = queue.pop_front() {
        let d = dist[id(c, r, k)];
        if d >= steps {
            continue;
        }
        let mut go = |c: usize, r: usize, k: usize| {
            let i = id(c, r, k);
            if dist[i] == u16::MAX {
                dist[i] = d + 1;
                queue.push_back((c, r, k));
            }
        };
        if c > 0 {
            go(c - 1, r, k)
        }
        if r > 0 {
            go(c, r - 1, k)
        }
        if k > 0 {
            go(c, r, k - 1)
        }
        if c + 1 < nx {
            go(c + 1, r, k)
        }
        if r + 1 < ny {
            go(c, r + 1, k)
        }
        if k + 1 < nz {
            go(c, r, k + 1)
        }
    }
    (0..nz)
        .map(|k| {
            (0..nx * ny)
                .map(|i| dist[k * nx * ny + i] <= steps)
                .collect()
        })
        .collect()
}

/// Two directions perpendicular to `d` and to each other.
fn basis(d: Vec3) -> (Vec3, Vec3) {
    let u = if d.x.abs() < 0.9 { Vec3::X } else { Vec3::Y };
    let u = (u - d * u.dot(d)).normalize_or_zero();
    (u, d.cross(u).normalize_or_zero())
}

impl Analyzer {
    /// `tris` is the model at its real size. `cos_limit` is the cosine of the overhang angle.
    pub fn new(tris: &[[Vec3; 3]], cos_limit: f32) -> Option<Analyzer> {
        Self::with_wall(tris, cos_limit, None)
    }

    /// Like [`Analyzer::new`] for a model that will be hollowed with walls `wall` mm thick: only
    /// the walls pull on the film, so only they count for the area of a layer.
    pub fn with_wall(tris: &[[Vec3; 3]], cos_limit: f32, wall: Option<f32>) -> Option<Analyzer> {
        let (mut lo, mut hi) = (Vec3::splat(f32::INFINITY), Vec3::splat(f32::NEG_INFINITY));
        for t in tris {
            for p in t {
                lo = lo.min(*p);
                hi = hi.max(*p);
            }
        }
        if !lo.is_finite() {
            return None;
        }
        let size = hi - lo;
        let v = (size.max_element() / GRID).max(1e-3);
        let center = (lo + hi) / 2.0;
        let shift = Vec3::new(-center.x, -center.y, -lo.z);
        let moved: Vec<[Vec3; 3]> = tris.iter().map(|t| t.map(|p| p + shift)).collect();
        let nx = (size.x / v).ceil() as usize + 2;
        let ny = (size.y / v).ceil() as usize + 2;
        let raster = Raster::new([nx as u32, ny as u32], [nx as f32 * v, ny as f32 * v]);
        let slicer = Slicer::new(moved, raster, v, 1);
        let nz = slicer.layer_count();
        let layers: Vec<Vec<bool>> = (0..nz)
            .into_par_iter()
            .map(|k| {
                let (img, _) = slicer.layer_image(k);
                img.into_iter().map(|px| px >= 128).collect()
            })
            .collect();
        let at = |c: usize, r: usize, k: usize| {
            Vec3::new(
                (c as f32 + 0.5 - nx as f32 / 2.0) * v,
                (ny as f32 / 2.0 - r as f32 - 0.5) * v,
                (k as f32 + 0.5) * v,
            ) - shift
        };
        let mut voxels = Vec::new();
        let mut walls = Vec::new();
        // Steps in from the outside, for the walls of a hollow.
        let depth = wall.map(|w| shell_depth(&layers, nx, ny, w, v));
        for (k, layer) in layers.iter().enumerate() {
            for (i, inside) in layer.iter().enumerate() {
                if *inside {
                    let p = at(i % nx, i / nx, k);
                    voxels.push(p);
                    if depth.as_ref().is_none_or(|d| d[k][i]) {
                        walls.push(p);
                    }
                }
            }
        }
        if voxels.is_empty() {
            return None;
        }
        // Faces by direction, so a model with millions of triangles costs the same per try.
        let mut bins: std::collections::HashMap<[i8; 3], (Vec3, f32)> = Default::default();
        let mut surface = 0.0;
        for t in tris {
            let e = (t[1] - t[0]).cross(t[2] - t[0]);
            let len = e.length();
            if len < 1e-9 {
                continue;
            }
            let n = e / len;
            let key = [
                (n.x * 20.0).round() as i8,
                (n.y * 20.0).round() as i8,
                (n.z * 20.0).round() as i8,
            ];
            let slot = bins.entry(key).or_insert((Vec3::ZERO, 0.0));
            slot.0 += e / 2.0;
            slot.1 += len / 2.0;
            surface += len / 2.0;
        }
        let mut normals: Vec<(Vec3, f32)> = bins
            .into_values()
            .filter_map(|(sum, area)| sum.try_normalize().map(|n| (n, area)))
            .collect();
        // A fixed order, so the same model always gets the same answer.
        normals.sort_by(|a, b| {
            a.0.x
                .total_cmp(&b.0.x)
                .then(a.0.y.total_cmp(&b.0.y))
                .then(a.0.z.total_cmp(&b.0.z))
        });
        Some(Analyzer {
            voxels,
            walls,
            voxel: v,
            center,
            normals,
            surface,
            cos_limit,
        })
    }

    /// The numbers for printing with the model direction `down` toward the plate.
    pub fn stats(&self, down: Vec3) -> OrientStats {
        let down = down.normalize_or(Vec3::NEG_Z);
        let v = self.voxel;
        let (mut lo, mut hi) = (f32::INFINITY, f32::NEG_INFINITY);
        for p in &self.voxels {
            let h = -down.dot(*p);
            lo = lo.min(h);
            hi = hi.max(h);
        }
        let bins = ((hi - lo) / v).floor() as usize + 1;
        let mut count = vec![0f32; bins + 2];
        for p in &self.walls {
            let h = (-down.dot(*p) - lo) / v;
            // Shared between two neighbouring layers, so tilted cuts come out smooth.
            let k = h.floor();
            let f = h - k;
            count[k as usize] += 1.0 - f;
            count[k as usize + 1] += f;
        }
        let area: Vec<f32> = count.iter().map(|c| c * v * v).collect();
        let peak_area = area.iter().copied().fold(0.0, f32::max);
        // Growth over one millimetre (at least two layers of voxels).
        let step = ((1.0 / v).ceil() as usize).max(2);
        let mut growth = 0f32;
        for k in 0..area.len() {
            let before = if k >= step { area[k - step] } else { 0.0 };
            growth = growth.max((area[k] - before) * (1.0 / (step as f32 * v)).min(1.0));
        }
        let (mut overhang_area, mut support_load) = (0.0, 0.0);
        // Faces a little steeper than the overhang angle (up to 10°) still count a bit: they
        // print without supports only just, and a model balanced on them is not held well.
        let soft = (self.cos_limit.clamp(-1.0, 1.0).acos() + 10f32.to_radians())
            .min(std::f32::consts::FRAC_PI_2)
            .cos();
        let mut upright_area = 0.0;
        for (n, a) in &self.normals {
            let c = n.dot(down);
            if c.abs() < UPRIGHT {
                upright_area += a * (1.0 - c.abs() / UPRIGHT);
            }
            if c > self.cos_limit {
                overhang_area += a;
                let flat = (c - self.cos_limit) / (1.0 - self.cos_limit).max(1e-6);
                support_load += a * (0.25 + 0.75 * flat * flat);
            } else if c > soft {
                support_load += a * 0.25 * (c - soft) / (self.cos_limit - soft).max(1e-6);
            }
        }
        OrientStats {
            height: hi - lo + v,
            peak_area,
            growth,
            overhang_area,
            support_load,
            footprint: self.footprint(down),
            upright_area,
        }
    }

    /// Area of the shadow of the model on the plate, with light coming from `-down`.
    fn footprint(&self, down: Vec3) -> f32 {
        let tilt = Quat::from_rotation_arc(down, Vec3::NEG_Z);
        let v = self.voxel;
        let (mut lo, mut hi) = (Vec2::splat(f32::INFINITY), Vec2::splat(f32::NEG_INFINITY));
        for p in &self.voxels {
            let q = (tilt * (*p - self.center)).truncate();
            lo = lo.min(q);
            hi = hi.max(q);
        }
        let w = ((hi.x - lo.x) / v) as usize + 1;
        let h = ((hi.y - lo.y) / v) as usize + 1;
        let mut cells = vec![false; w * h];
        for p in &self.voxels {
            let q = (tilt * (*p - self.center)).truncate();
            let (c, r) = (((q.x - lo.x) / v) as usize, ((q.y - lo.y) / v) as usize);
            cells[r.min(h - 1) * w + c.min(w - 1)] = true;
        }
        cells.iter().filter(|c| **c).count() as f32 * v * v
    }

    /// The model's own directions: its largest faces, the edges between them and the corners
    /// (both ways round). A boxy model prints best on one of these.
    fn own_directions(&self) -> Vec<Vec3> {
        let mut top: Vec<(Vec3, f32)> = self.normals.to_vec();
        top.sort_by(|a, b| {
            b.1.total_cmp(&a.1)
                .then(a.0.x.total_cmp(&b.0.x))
                .then(a.0.y.total_cmp(&b.0.y))
                .then(a.0.z.total_cmp(&b.0.z))
        });
        top.retain(|(_, a)| *a >= 0.01 * self.surface);
        top.truncate(8);
        let mut own = Vec::new();
        let mut add = |d: Vec3| {
            if d != Vec3::ZERO {
                own.push(d);
                own.push(-d);
            }
        };
        for (n, _) in &top {
            add(*n);
        }
        for i in 0..top.len() {
            for j in i + 1..top.len() {
                add((top[i].0 + top[j].0).normalize_or_zero());
                for k in j + 1..top.len() {
                    add((top[i].0 + top[j].0 + top[k].0).normalize_or_zero());
                }
            }
        }
        own
    }

    /// The best way to turn the model for `goal`.
    ///
    /// With `volume` (the printer's build volume), orientations that do not fit are left out and
    /// the model is turned so its long side lies along the long side of the plate.
    pub fn best(&self, goal: Goal, volume: Option<Vec3>) -> Option<Oriented> {
        // Directions spread evenly over the sphere, the six axes, and the model's own.
        const N: usize = 500;
        let mut dirs: Vec<Vec3> = (0..N)
            .map(|i| {
                let z = 1.0 - 2.0 * (i as f32 + 0.5) / N as f32;
                let r = (1.0 - z * z).max(0.0).sqrt();
                let a = i as f32 * 2.399_963_2;
                Vec3::new(r * a.cos(), r * a.sin(), z)
            })
            .collect();
        dirs.extend([
            Vec3::X,
            Vec3::Y,
            Vec3::Z,
            Vec3::NEG_X,
            Vec3::NEG_Y,
            Vec3::NEG_Z,
        ]);
        let own = self.own_directions();
        dirs.extend(own.iter().copied());
        let all: Vec<(Vec3, OrientStats)> = dirs.par_iter().map(|d| (*d, self.stats(*d))).collect();
        let max_height = all
            .iter()
            .map(|(_, s)| s.height)
            .fold(0.0, f32::max)
            .max(1e-6);
        let scorer = Scorer {
            w: goal.weights(),
            surface: self.surface,
            // Without a printer, a typical 8K plate (the same the document falls back to).
            plate: volume.map(|v| v.x * v.y).unwrap_or(TYPICAL_PLATE).max(1e-6),
            max_height,
        };
        let by_dir = |a: &Vec3, b: &Vec3| {
            a.x.total_cmp(&b.x)
                .then(a.y.total_cmp(&b.y))
                .then(a.z.total_cmp(&b.z))
        };
        let mut ranked: Vec<(f32, Vec3, OrientStats)> = all
            .into_iter()
            .map(|(d, s)| (scorer.score(&s), d, s))
            .collect();
        ranked.sort_by(|a, b| a.0.total_cmp(&b.0).then(by_dir(&a.1, &b.1)));

        // The best few, far apart from each other, are refined step by step.
        let mut seeds: Vec<(f32, Vec3, OrientStats)> = Vec::new();
        for r in &ranked {
            if seeds.len() >= 6 {
                break;
            }
            if seeds.iter().all(|s| s.1.dot(r.1) < 0.99) {
                seeds.push(*r);
            }
        }
        let mut order: Vec<(f32, Vec3, OrientStats)> = seeds
            .into_par_iter()
            .map(|s| self.refine(&scorer, s))
            .collect();
        order.extend(ranked.iter().copied());
        order.sort_by(|a, b| a.0.total_cmp(&b.0).then(by_dir(&a.1, &b.1)));
        // A direction of the model itself wins when it is as good as the refined one: the
        // model then stands on a face, an edge or a corner, at clean angles.
        let best_score = order[0].0;
        if let Some(clean) = own
            .iter()
            .map(|d| (scorer.score(&self.stats(*d)), *d))
            .filter(|(s, _)| *s <= best_score * 1.01 + 1e-4)
            .min_by(|a, b| a.0.total_cmp(&b.0).then(by_dir(&a.1, &b.1)))
        {
            order.insert(0, (clean.0, clean.1, self.stats(clean.1)));
        }
        for (score, down, stats) in order {
            let tilt = Quat::from_rotation_arc(down, Vec3::NEG_Z);
            if let Some(v) = volume
                && stats.height > v.z
            {
                continue;
            }
            let Some(yaw) = self.yaw_for(tilt, volume) else {
                continue;
            };
            return Some(Oriented {
                rotation: Quat::from_rotation_z(yaw) * tilt,
                stats,
                score,
            });
        }
        None
    }

    /// Looks for a better direction next to `start`, in steps that get smaller.
    fn refine(&self, scorer: &Scorer, start: (f32, Vec3, OrientStats)) -> (f32, Vec3, OrientStats) {
        let (mut best, mut d, mut stats) = start;
        for step in [4.0f32, 2.0, 1.0, 0.5] {
            let step = step.to_radians();
            for _ in 0..8 {
                let (u, v) = basis(d);
                let mut moved = false;
                for (du, dv) in [(1.0, 0.0), (-1.0, 0.0), (0.0, 1.0), (0.0, -1.0)] {
                    let c = (d + (u * du + v * dv) * step).normalize_or_zero();
                    if c == Vec3::ZERO {
                        continue;
                    }
                    let s = self.stats(c);
                    let score = scorer.score(&s);
                    if score < best - 1e-6 {
                        (best, d, stats) = (score, c, s);
                        moved = true;
                    }
                }
                if !moved {
                    break;
                }
            }
        }
        (best, d, stats)
    }

    /// Turn around the vertical axis so the long side lies along X; `None` when the model does
    /// not fit on the plate any way round.
    fn yaw_for(&self, tilt: Quat, volume: Option<Vec3>) -> Option<f32> {
        let pts: Vec<Vec2> = self
            .voxels
            .iter()
            .step_by((self.voxels.len() / 4000).max(1))
            .map(|p| (tilt * (*p - self.center)).truncate())
            .collect();
        let mut best: Option<(f32, f32)> = None;
        for k in 0..36 {
            let yaw = (k as f32 * 5.0).to_radians();
            let rot = Vec2::from_angle(yaw);
            let (mut lo, mut hi) = (Vec2::splat(f32::INFINITY), Vec2::splat(f32::NEG_INFINITY));
            for p in &pts {
                let q = rot.rotate(*p);
                lo = lo.min(q);
                hi = hi.max(q);
            }
            let size = hi - lo + Vec2::splat(self.voxel);
            if let Some(v) = volume
                && (size.x > v.x || size.y > v.y)
            {
                continue;
            }
            // The narrowest way across Y; among equals, the smallest turn.
            if best.is_none_or(|(y, _)| size.y < y - 1e-3) {
                best = Some((size.y, yaw));
            }
        }
        best.map(|(_, yaw)| yaw)
    }
}

/// Turns the numbers of an orientation into one number: lower is better.
struct Scorer {
    w: [f32; 4],
    surface: f32,
    /// Area of the printer's plate, mm².
    plate: f32,
    max_height: f32,
}

impl Scorer {
    fn score(&self, s: &OrientStats) -> f32 {
        // The share of the surface that needs supports.
        let support = s.support_load / self.surface.max(1e-6);
        // The pull on the film grows with the layer; a layer as big as the plate is the worst.
        let peel = (s.peak_area / self.plate).min(1.0);
        self.w[0] * support
            + self.w[1] * peel
            + self.w[2] * s.height / self.max_height
            + self.w[3] * (s.slenderness() - 1.0).max(0.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use copal_mesh::Mesh;
    use copal_mesh::bvh::Bvh;
    use glam::Mat4;

    fn slab() -> Vec<[Vec3; 3]> {
        // A flat brick, 60 × 40 × 10 mm.
        let m = Mesh::cuboid(Vec3::new(60.0, 40.0, 10.0));
        Bvh::from_mesh(&m, &Mat4::IDENTITY).triangles().to_vec()
    }

    fn cube(size: Vec3) -> Vec<[Vec3; 3]> {
        let m = Mesh::cuboid(size);
        Bvh::from_mesh(&m, &Mat4::IDENTITY).triangles().to_vec()
    }

    /// How far each axis of the model is from straight up or down, in degrees.
    fn lean(rotation: Quat) -> Vec<f32> {
        [Vec3::X, Vec3::Y, Vec3::Z]
            .iter()
            .map(|a| {
                let n = rotation * *a;
                n.z.abs().clamp(0.0, 1.0).asin().to_degrees()
            })
            .collect()
    }

    #[test]
    fn numbers_of_a_brick_lying_flat_and_standing() {
        let a = Analyzer::new(&slab(), 45f32.to_radians().cos()).unwrap();
        let flat = a.stats(Vec3::NEG_Z);
        assert!((flat.height - 10.0).abs() < 2.0, "{flat:?}");
        assert!((flat.peak_area - 2400.0).abs() < 250.0, "{flat:?}");
        assert!((flat.overhang_area - 2400.0).abs() < 1.0, "{flat:?}");
        // The whole face appears at once.
        assert!(flat.growth > 700.0, "{flat:?}");
        let up = a.stats(Vec3::NEG_X);
        assert!((up.height - 60.0).abs() < 3.0, "{up:?}");
        assert!((up.peak_area - 400.0).abs() < 60.0, "{up:?}");
        assert!((up.overhang_area - 400.0).abs() < 1.0, "{up:?}");
    }

    #[test]
    fn a_brick_prints_on_its_corner_without_overhangs() {
        let a = Analyzer::new(&slab(), 45f32.to_radians().cos()).unwrap();
        let flat = a.stats(Vec3::NEG_Z);
        let best = a.best(Goal::Balanced, None).unwrap();
        // The whole face lying on the plate needs a grid of supports; on a corner nothing
        // hangs over.
        assert!(
            best.stats.support_load < flat.support_load * 0.05,
            "{best:?}"
        );
        assert!(best.stats.overhang_area < 1.0, "{best:?}");
        // No face is level with the plate, and it does not stand on a small end.
        for axis in [Vec3::X, Vec3::Y, Vec3::Z] {
            let n = best.rotation * axis;
            assert!(n.z.abs() < 0.97, "{axis} is level: {n}");
        }
        assert!(best.stats.slenderness() < 2.0, "{best:?}");
        // The same model, the same answer.
        assert_eq!(a.best(Goal::Balanced, None), Some(best));
    }

    #[test]
    fn a_cube_stands_on_a_corner_at_clean_angles() {
        let a = Analyzer::new(&cube(Vec3::splat(20.0)), 45f32.to_radians().cos()).unwrap();
        let best = a.best(Goal::Balanced, None).unwrap();
        assert!(best.stats.overhang_area < 1.0, "{best:?}");
        // The body diagonal points down: every face leans the same, 35.26° from upright.
        for angle in lean(best.rotation) {
            assert!((angle - 35.26).abs() < 0.5, "{angle}");
        }
    }

    #[test]
    fn a_suitcase_does_not_stand_on_its_end() {
        // A suitcase-like box: long, thin and tall.
        let tris = cube(Vec3::new(90.0, 28.0, 62.0));
        for wall in [None, Some(2.5)] {
            let a = Analyzer::with_wall(&tris, 45f32.to_radians().cos(), wall).unwrap();
            let best = a.best(Goal::Balanced, None).unwrap();
            // Not a tall tower on a small end.
            assert!(best.stats.slenderness() < 1.8, "{wall:?} {best:?}");
            // Much less hangs over than with the big side down.
            let flat = a.stats(Vec3::NEG_Z);
            assert!(
                best.stats.support_load < flat.support_load * 0.2,
                "{wall:?} {best:?}"
            );
        }
    }

    #[test]
    fn the_low_goal_keeps_the_print_low() {
        let a = Analyzer::new(&slab(), 45f32.to_radians().cos()).unwrap();
        let balanced = a.best(Goal::Balanced, None).unwrap();
        let fast = a.best(Goal::Fast, None).unwrap();
        assert!(
            fast.stats.height < balanced.stats.height,
            "{fast:?} {balanced:?}"
        );
    }

    #[test]
    fn walls_of_a_hollow_make_smaller_layers() {
        let solid = Analyzer::new(&slab(), 0.7).unwrap();
        let hollow = Analyzer::with_wall(&slab(), 0.7, Some(2.0)).unwrap();
        // Tilted, so no wall lies in one layer.
        let down = Vec3::new(-1.0, -1.0, -1.0);
        let (s, h) = (solid.stats(down), hollow.stats(down));
        assert!(h.peak_area < s.peak_area * 0.8, "{s:?} {h:?}");
        assert_eq!(s.footprint, h.footprint);
    }

    #[test]
    fn orientations_that_do_not_fit_are_left_out() {
        let a = Analyzer::new(&slab(), 45f32.to_radians().cos()).unwrap();
        let v = Vec3::new(70.0, 45.0, 30.0);
        let best = a.best(Goal::Strong, Some(v)).unwrap();
        assert!(best.stats.height <= 30.0, "{best:?}");
        assert!(a.best(Goal::Strong, Some(Vec3::splat(20.0))).is_none());
    }
}
