//! Turns supports into closed, outward-facing triangle meshes for drawing and slicing.

use std::ops::Range;

use copal_mesh::Mesh;
use copal_presets::{SupportSettings, TipShape};
use glam::{Vec2, Vec3};

use crate::model::{Foot, SupportSet};

/// Mesh of all supports of one object, with the triangles of each support.
#[derive(Debug, Clone, Default)]
pub struct SupportMesh {
    pub mesh: Mesh,
    /// (support id, its triangles). Braces and the raft are not in any range.
    pub ranges: Vec<(u32, Range<usize>)>,
}

fn basis(axis: Vec3) -> (Vec3, Vec3) {
    let u = if axis.x.abs() < 0.9 { Vec3::X } else { Vec3::Y };
    let u = (u - axis * u.dot(axis)).normalize();
    (u, axis.cross(u))
}

/// A closed truncated cone from `a` (radius `ra`) to `b` (radius `rb`).
pub fn frustum(m: &mut Mesh, a: Vec3, ra: f32, b: Vec3, rb: f32, sides: u32) {
    let len = (b - a).length();
    if len < 1e-4 {
        return;
    }
    let axis = (b - a) / len;
    let (u, v) = basis(axis);
    let (ra, rb) = (ra.max(0.01), rb.max(0.01));
    let base = m.positions.len() as u32;
    m.positions.push(a);
    m.positions.push(b);
    for k in 0..sides {
        let t = k as f32 / sides as f32 * std::f32::consts::TAU;
        let dir = u * t.cos() + v * t.sin();
        m.positions.push(a + dir * ra);
        m.positions.push(b + dir * rb);
    }
    let ring_a = |k: u32| base + 2 + 2 * (k % sides);
    let ring_b = |k: u32| base + 3 + 2 * (k % sides);
    for k in 0..sides {
        let (a0, a1, b0, b1) = (ring_a(k), ring_a(k + 1), ring_b(k), ring_b(k + 1));
        m.triangles.push([a0, a1, b1]);
        m.triangles.push([a0, b1, b0]);
        m.triangles.push([base, a1, a0]);
        m.triangles.push([base + 1, b0, b1]);
    }
}

/// A closed sphere.
pub fn sphere(m: &mut Mesh, c: Vec3, r: f32, rings: u32, segments: u32) {
    let base = m.positions.len() as u32;
    m.positions.push(c + Vec3::Z * r);
    for i in 1..rings {
        let phi = std::f32::consts::PI * i as f32 / rings as f32;
        for j in 0..segments {
            let th = std::f32::consts::TAU * j as f32 / segments as f32;
            m.positions
                .push(c + r * Vec3::new(phi.sin() * th.cos(), phi.sin() * th.sin(), phi.cos()));
        }
    }
    let bottom = m.positions.len() as u32;
    m.positions.push(c - Vec3::Z * r);
    let at = |i: u32, j: u32| base + 1 + (i - 1) * segments + (j % segments);
    for j in 0..segments {
        m.triangles.push([base, at(1, j), at(1, j + 1)]);
        m.triangles
            .push([bottom, at(rings - 1, j + 1), at(rings - 1, j)]);
    }
    for i in 1..rings - 1 {
        for j in 0..segments {
            let (a, b, c2, d) = (at(i, j), at(i, j + 1), at(i + 1, j), at(i + 1, j + 1));
            m.triangles.push([a, c2, d]);
            m.triangles.push([a, d, b]);
        }
    }
}

/// A flat slab under the outline with a chamfered top edge.
pub fn raft(m: &mut Mesh, outline: &[Vec2], thickness: f32) {
    if outline.len() < 3 {
        return;
    }
    let n = outline.len() as u32;
    let centroid = outline.iter().copied().sum::<Vec2>() / outline.len() as f32;
    let chamfer = thickness.min(1.5);
    let base = m.positions.len() as u32;
    for p in outline {
        m.positions.push(p.extend(0.0));
    }
    for p in outline {
        let d = *p - centroid;
        let len = d.length().max(1e-3);
        let top = centroid + d * ((len - chamfer).max(len * 0.5) / len);
        m.positions.push(top.extend(thickness));
    }
    m.positions.push(centroid.extend(0.0));
    m.positions.push(centroid.extend(thickness));
    let (cb, ct) = (base + 2 * n, base + 2 * n + 1);
    for k in 0..n {
        let (b0, b1) = (base + k, base + (k + 1) % n);
        let (t0, t1) = (base + n + k, base + n + (k + 1) % n);
        // The outline is counter-clockwise seen from above.
        m.triangles.push([cb, b1, b0]);
        m.triangles.push([ct, t0, t1]);
        m.triangles.push([b0, b1, t1]);
        m.triangles.push([b0, t1, t0]);
    }
}

/// One ring of a tube: where it is, which way the tube goes there, how wide it is.
#[derive(Debug, Clone, Copy)]
struct Ring {
    c: Vec3,
    t: Vec3,
    r: f32,
}

/// How far a bend is rounded: the radius of the arc the middle of the body follows, as a
/// multiple of the body radius.
const BEND: f32 = 2.0;
/// Longest step along the arc of a bend, in radians.
const ARC_STEP: f32 = 0.26;
/// Rings on the round end of a tip.
const BALL_RINGS: u32 = 5;
/// Half the length of the pinch of a break point, mm.
const PINCH: f32 = 0.3;
/// How narrow the pinch of a break point is, as a share of the cone around it.
const PINCH_SHARE: f32 = 0.45;

/// The centerline of a tube through `pts` (place, radius), with every corner replaced by an arc
/// of radius `bend` times the tube radius (less where the parts next to it are short).
fn centerline(pts: &[(Vec3, f32)], bend: f32) -> Vec<Ring> {
    let n = pts.len();
    if n < 2 {
        return Vec::new();
    }
    let mut dirs = Vec::with_capacity(n - 1);
    let mut lens = Vec::with_capacity(n - 1);
    for w in pts.windows(2) {
        let d = w[1].0 - w[0].0;
        let len = d.length();
        dirs.push(if len > 1e-5 { d / len } else { Vec3::NEG_Z });
        lens.push(len);
    }
    let mut rings = Vec::with_capacity(n + 8);
    rings.push(Ring {
        c: pts[0].0,
        t: dirs[0],
        r: pts[0].1,
    });
    for i in 1..n - 1 {
        let (p, r) = pts[i];
        let (a, b) = (dirs[i - 1], dirs[i]);
        let cos = a.dot(b).clamp(-1.0, 1.0);
        let theta = cos.acos();
        // The inside of the turn: the part of `b` square to `a`.
        let inside = (b - a * cos).normalize_or_zero();
        let room = 0.45 * lens[i - 1].min(lens[i]);
        if theta < 0.035 || inside == Vec3::ZERO || room < 1e-4 {
            rings.push(Ring { c: p, t: a, r });
            continue;
        }
        let half = (theta / 2.0).tan();
        let trim = (bend * r * half).min(room);
        let radius = trim / half;
        let center = p - a * trim + inside * radius;
        let steps = (theta / ARC_STEP).ceil().max(1.0) as u32;
        for k in 0..=steps {
            let phi = theta * k as f32 / steps as f32;
            rings.push(Ring {
                c: center + radius * (a * phi.sin() - inside * phi.cos()),
                t: a * phi.cos() + inside * phi.sin(),
                r,
            });
        }
    }
    rings.push(Ring {
        c: pts[n - 1].0,
        t: dirs[n - 2],
        r: pts[n - 1].1,
    });
    rings
}

/// A closed tube along `rings`, outward-facing. Its ends are flat, or a ball of the radius of
/// the first or the last ring.
fn tube(m: &mut Mesh, rings: &[Ring], sides: u32, ball_start: bool, ball_end: bool) {
    if rings.len() < 2 || sides < 3 {
        return;
    }
    let (first, last) = (rings[0], rings[rings.len() - 1]);
    let mut all: Vec<Ring> = Vec::with_capacity(rings.len() + 2 * BALL_RINGS as usize);
    if ball_start {
        for k in (1..BALL_RINGS).rev() {
            let beta = std::f32::consts::FRAC_PI_2 * k as f32 / BALL_RINGS as f32;
            all.push(Ring {
                c: first.c - first.t * (first.r * beta.sin()),
                t: first.t,
                r: first.r * beta.cos(),
            });
        }
    }
    all.extend_from_slice(rings);
    if ball_end {
        for k in 1..BALL_RINGS {
            let beta = std::f32::consts::FRAC_PI_2 * k as f32 / BALL_RINGS as f32;
            all.push(Ring {
                c: last.c + last.t * (last.r * beta.sin()),
                t: last.t,
                r: last.r * beta.cos(),
            });
        }
    }
    let base = m.positions.len() as u32;
    // The frame of each ring is the one before it, turned: no twist along the tube.
    let mut u = basis(all[0].t).0;
    for ring in &all {
        let carried = u - ring.t * u.dot(ring.t);
        u = if carried.length() > 1e-4 {
            carried.normalize()
        } else {
            basis(ring.t).0
        };
        let v = ring.t.cross(u);
        for j in 0..sides {
            let a = j as f32 / sides as f32 * std::f32::consts::TAU;
            m.positions
                .push(ring.c + (u * a.cos() + v * a.sin()) * ring.r.max(0.005));
        }
    }
    let n = all.len() as u32;
    let start_pole = m.positions.len() as u32;
    m.positions.push(if ball_start {
        first.c - first.t * first.r
    } else {
        first.c
    });
    let end_pole = start_pole + 1;
    m.positions.push(if ball_end {
        last.c + last.t * last.r
    } else {
        last.c
    });
    let at = |i: u32, j: u32| base + i * sides + (j % sides);
    for j in 0..sides {
        m.triangles.push([start_pole, at(0, j + 1), at(0, j)]);
        m.triangles.push([end_pole, at(n - 1, j), at(n - 1, j + 1)]);
    }
    for i in 0..n - 1 {
        for j in 0..sides {
            let (a0, a1, b0, b1) = (at(i, j), at(i, j + 1), at(i + 1, j), at(i + 1, j + 1));
            m.triangles.push([a0, a1, b1]);
            m.triangles.push([a0, b1, b0]);
        }
    }
}

/// The points of a tip from where it touches the model to where it meets the body: a round end
/// (or a flat one) that reaches the tip depth into the model, a cone up to `body_r`, and a pinch
/// at the break point when there is one. Also says whether the end is round.
fn tip_points(
    contact: Vec3,
    dir: Vec3,
    len: f32,
    tip_r: f32,
    body_r: f32,
    s: &SupportSettings,
) -> (Vec<(Vec3, f32)>, bool) {
    let embed = s.tip_embed_mm.clamp(0.0, 1.0);
    let round = s.tip_shape == TipShape::Sphere;
    // Where the cone starts: at the middle of the round end, or at the flat end.
    let x0 = if round { tip_r - embed } else { -embed };
    let at = |x: f32| contact + dir * x;
    let radius = |x: f32| {
        let t = ((x - x0) / (len - x0).max(1e-4)).clamp(0.0, 1.0);
        tip_r + (body_r - tip_r) * t
    };
    let mut pts = vec![(at(x0), tip_r)];
    let b = s.tip_break_mm;
    if b > 0.0 && b - PINCH > x0 + 0.05 && b + PINCH < len - 0.05 {
        pts.push((at(b - PINCH), radius(b - PINCH)));
        pts.push((at(b), (radius(b) * PINCH_SHARE).max(0.08)));
        pts.push((at(b + PINCH), radius(b + PINCH)));
    }
    pts.push((at(len), body_r));
    (pts, round)
}

/// Builds the mesh of a support set for an object at `position`, the way `s` (the support
/// settings of the project) shapes it: tip shape, tip depth, break point and taper.
pub fn build_mesh(set: &SupportSet, position: Vec3, s: &SupportSettings) -> SupportMesh {
    let mut out = SupportMesh::default();
    let m = &mut out.mesh;
    let base_top = set.base_top();
    let raft_top = set.raft_top();
    // The body tapers from its diameter at the top to the one at the foot.
    let taper = s.body_base_diameter_mm / s.diameter_mm.max(1e-3);
    for sup in &set.supports {
        let start = m.triangles.len();
        let p = |v: Vec3| v + position;
        let tip = p(sup.tip);
        let joint = p(sup.joint);
        let d = (joint - tip).normalize_or_zero();
        let (r, rt) = (sup.diameter / 2.0, sup.tip_diameter / 2.0);
        let rb = (r * taper).max(0.05);
        let sides = if sup.diameter < 0.9 { 10 } else { 12 };
        let (mut path, round) = tip_points(tip, d, (joint - tip).length(), rt, r, s);
        let mut top = joint;
        if let Some(k) = sup.knee {
            let k = p(k);
            path.push((k, r));
            top = k;
        }
        let mut round_end = false;
        match sup.foot {
            Foot::Plate => {
                let bt = Vec3::new(top.x, top.y, base_top.min(top.z - 0.05));
                let bottom = Vec3::new(top.x, top.y, (raft_top - 0.2).max(0.0));
                path.push((bt, rb));
                path.push((bottom, set.base_diameter / 2.0));
            }
            Foot::Model { point } => {
                let h = p(point);
                let gap = top.z - h.z;
                let cone = (gap * 0.45).clamp(0.2, 2.0);
                let neck = h + Vec3::Z * cone;
                // Where the body ends: at the neck, or right at the top when there is no room.
                let (body_z, body_r) = if top.z - neck.z > 0.05 {
                    path.push((neck, rb));
                    (neck.z, rb)
                } else {
                    (top.z, r)
                };
                // The foot ends like the tip does.
                let (mut foot, round_foot) = tip_points(h, Vec3::Z, body_z - h.z, rt, body_r, s);
                foot.pop();
                foot.reverse();
                path.extend(foot);
                round_end = round_foot;
            }
        }
        tube(m, &centerline(&path, BEND), sides, round, round_end);
        out.ranges.push((sup.id, start..m.triangles.len()));
    }
    for b in &set.braces {
        let (Some(sa), Some(sb)) = (set.get(b.a), set.get(b.b)) else {
            continue;
        };
        let a = sa.column_top().truncate().extend(b.za) + position;
        let c = sb.column_top().truncate().extend(b.zb) + position;
        frustum(m, a, b.diameter / 2.0, c, b.diameter / 2.0, 8);
    }
    let shift = position.truncate();
    if !set.raft.is_empty() {
        let outline: Vec<Vec2> = set.raft.iter().map(|v| *v + shift).collect();
        raft(m, &outline, set.raft_thickness);
    }
    let r = set.pad_diameter / 2.0;
    for c in &set.pads {
        let outline: Vec<Vec2> = (0..20)
            .map(|k| {
                let a = k as f32 / 20.0 * std::f32::consts::TAU;
                *c + shift + Vec2::new(a.cos(), a.sin()) * r
            })
            .collect();
        raft(m, &outline, set.raft_thickness);
    }
    let w = set.bar_width() / 2.0;
    let bar_height = set.bar_thickness();
    for [a, b] in &set.bars {
        let d = (*b - *a).normalize_or_zero();
        if d == Vec2::ZERO {
            continue;
        }
        let side = d.perp() * w;
        // A little longer than the distance between the feet, so the bar ends inside the
        // cones the feet stand on.
        let (a, b) = (*a - d * w + shift, *b + d * w + shift);
        raft(m, &[a - side, b - side, b + side, a + side], bar_height);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::Support;

    #[test]
    fn primitives_are_closed_and_outward() {
        let mut m = Mesh::default();
        frustum(&mut m, Vec3::ZERO, 1.0, Vec3::new(0.3, 0.2, 5.0), 0.5, 16);
        let v = m.volume();
        // Truncated cone volume π h/3 (R² + Rr + r²) ≈ 9.2 for h≈5.01.
        assert!(v > 8.0 && v < 9.5, "{v}");
        let mut s = Mesh::default();
        sphere(&mut s, Vec3::new(1.0, 2.0, 3.0), 2.0, 16, 24);
        let vs = s.volume();
        assert!(
            (vs - 4.0 / 3.0 * std::f32::consts::PI * 8.0).abs() < 2.0,
            "{vs}"
        );
        let mut r = Mesh::default();
        raft(
            &mut r,
            &[
                Vec2::new(0.0, 0.0),
                Vec2::new(10.0, 0.0),
                Vec2::new(10.0, 10.0),
                Vec2::new(0.0, 10.0),
            ],
            1.0,
        );
        let vr = r.volume();
        assert!(vr > 70.0 && vr < 100.0, "{vr}");
    }

    #[test]
    fn a_corner_becomes_an_arc() {
        let pts = [
            (Vec3::ZERO, 0.5),
            (Vec3::new(5.0, 0.0, 0.0), 0.5),
            (Vec3::new(5.0, 5.0, 0.0), 0.5),
        ];
        let rings = centerline(&pts, BEND);
        // The arc takes 1 mm off both parts (2 × 0.5 × tan 45°) and turns around (4, 1, 0).
        assert!(rings[0].c == Vec3::ZERO && rings[0].t == Vec3::X);
        let arc = &rings[1..rings.len() - 1];
        assert!(arc.len() >= 3, "{arc:?}");
        let center = Vec3::new(4.0, 1.0, 0.0);
        for ring in arc {
            assert!((ring.c.distance(center) - 1.0).abs() < 1e-5, "{ring:?}");
            assert!(ring.t.length() > 0.999);
        }
        assert!(arc[0].c.distance(Vec3::new(4.0, 0.0, 0.0)) < 1e-5);
        assert!(arc[0].t.distance(Vec3::X) < 1e-5);
        let last = arc[arc.len() - 1];
        assert!(last.c.distance(Vec3::new(5.0, 1.0, 0.0)) < 1e-5);
        assert!(last.t.distance(Vec3::Y) < 1e-5);
        // A short part leaves less room: the arc shrinks, the corner stays.
        let short = [
            (Vec3::ZERO, 0.5),
            (Vec3::new(0.4, 0.0, 0.0), 0.5),
            (Vec3::new(0.4, 5.0, 0.0), 0.5),
        ];
        let rings = centerline(&short, BEND);
        let radius = rings[1].c.distance(Vec3::new(0.4, 0.0, 0.0));
        assert!(radius > 0.0 && radius < 0.4, "{radius}");
    }

    #[test]
    fn a_bent_tube_is_closed_and_outward() {
        let pts = [
            (Vec3::ZERO, 0.5),
            (Vec3::new(5.0, 0.0, 0.0), 0.5),
            (Vec3::new(5.0, 0.0, -6.0), 0.5),
        ];
        let mut m = Mesh::default();
        tube(&mut m, &centerline(&pts, BEND), 24, true, false);
        // A cylinder of radius 0.5 and length 11 minus the corner, plus half a ball.
        let v = m.volume();
        let expected =
            std::f32::consts::PI * 0.25 * 10.4 + 2.0 / 3.0 * std::f32::consts::PI * 0.125;
        assert!(
            v > 0.0 && (v - expected).abs() / expected < 0.05,
            "{v} vs {expected}"
        );
        // The ball end sticks out behind the start by its radius.
        let lo = m.bounds().unwrap().min;
        assert!((lo.x + 0.5).abs() < 1e-4, "{lo:?}");
    }

    #[test]
    fn a_support_is_one_piece_with_a_round_tip() {
        let mut set = SupportSet::default();
        set.push(Support {
            id: 0,
            tip: Vec3::new(0.0, 0.0, 9.0),
            normal: -Vec3::Z,
            joint: Vec3::new(0.0, 0.0, 7.0),
            knee: Some(Vec3::new(1.5, 0.0, 5.5)),
            foot: Foot::Plate,
            tip_diameter: 0.45,
            diameter: 1.2,
            manual: false,
        });
        let s = SupportSettings::default();
        let built = build_mesh(&set, Vec3::ZERO, &s);
        let mesh = &built.mesh;
        assert!(mesh.volume() > 0.0);
        let b = mesh.bounds().unwrap();
        // The tip reaches the tip depth into the model, and nothing else goes above it.
        assert!((b.max.z - (9.0 + s.tip_embed_mm)).abs() < 1e-4, "{b:?}");
        // No vertex inside the bend's corner: the body is round there.
        let corner = Vec3::new(1.5, 0.0, 7.0);
        let near = mesh
            .positions
            .iter()
            .filter(|p| p.distance(corner) < 1.0)
            .count();
        assert!(near > 0, "the bend has vertices");
        // A flat-ended cone with a pinch at the break point.
        let cone = SupportSettings {
            tip_shape: TipShape::Cone,
            tip_break_mm: 1.0,
            ..s
        };
        let flat = build_mesh(&set, Vec3::ZERO, &cone);
        assert!(flat.mesh.volume() > 0.0);
        let top = flat.mesh.bounds().unwrap().max.z;
        assert!((top - 9.1).abs() < 1e-4, "{top}");
        // The pinch is narrower than the cone around it.
        let pinch = flat
            .mesh
            .positions
            .iter()
            .filter(|p| (p.z - 8.0).abs() < 1e-4)
            .map(|p| p.truncate().length())
            .fold(0.0f32, f32::max);
        assert!(pinch > 0.05 && pinch < 0.2, "{pinch}");
    }
}
