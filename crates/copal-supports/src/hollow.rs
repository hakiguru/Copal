//! Hollowing and drain holes.
//!
//! The model is turned into voxels (test layers from the slicer), a distance transform gives each
//! inside voxel its distance to the outside, and the surface at `wall thickness` is extracted
//! with surface nets. That surface is stored inside out, so the slicer cuts it away. Drain holes
//! are inside-out cylinders too.
//!
//! Small closed pockets are filled again: they would only trap resin. When a model is too big
//! for the voxel size asked for, bigger voxels are used instead of giving up.

use copal_mesh::Mesh;
use copal_mesh::bvh::Bvh;
use copal_slice::{Raster, Slicer};
use glam::{Vec2, Vec3};
use rayon::prelude::*;

use crate::geometry::frustum;

const FAR: f32 = 1e20;

/// 1D squared Euclidean distance transform (Felzenszwalb & Huttenlocher).
fn edt_1d(f: &mut [f32], v: &mut Vec<usize>, z: &mut Vec<f32>, out: &mut Vec<f32>) {
    let n = f.len();
    v.clear();
    v.resize(n, 0);
    z.clear();
    z.resize(n + 1, 0.0);
    out.clear();
    out.resize(n, 0.0);
    let mut k = 0usize;
    v[0] = 0;
    z[0] = -FAR;
    z[1] = FAR;
    for q in 1..n {
        loop {
            let p = v[k];
            let s = ((f[q] + (q * q) as f32) - (f[p] + (p * p) as f32))
                / (2.0 * q as f32 - 2.0 * p as f32);
            if s <= z[k] && k > 0 {
                k -= 1;
                continue;
            }
            if s <= z[k] {
                // k == 0: replace the first parabola.
                v[0] = q;
                z[0] = -FAR;
                z[1] = FAR;
                break;
            }
            k += 1;
            v[k] = q;
            z[k] = s;
            z[k + 1] = FAR;
            break;
        }
    }
    k = 0;
    for (q, o) in out.iter_mut().enumerate() {
        while z[k + 1] < q as f32 {
            k += 1;
        }
        let p = v[k];
        let d = q as f32 - p as f32;
        *o = d * d + f[p];
    }
    f.copy_from_slice(out);
}

/// The biggest voxel grid hollowing works on (about 200 MB of memory).
pub const MAX_VOXELS: usize = 48_000_000;

/// Empty voxels around the model.
const PAD: usize = 2;

fn grid_cells(size: Vec3, v: f32) -> (usize, usize, usize) {
    (
        (size.x / v).ceil() as usize + 2 * PAD,
        (size.y / v).ceil() as usize + 2 * PAD,
        (size.z / v).ceil() as usize + 2 * PAD,
    )
}

/// The voxel size hollowing uses for a model of this size: `voxel`, or bigger when the grid
/// would not fit in memory.
pub fn fit_voxel(size: Vec3, voxel: f32) -> f32 {
    let mut v = voxel.max(0.05);
    for _ in 0..60 {
        let (x, y, z) = grid_cells(size, v);
        if x.saturating_mul(y).saturating_mul(z) <= MAX_VOXELS {
            break;
        }
        v *= 1.1;
    }
    v
}

/// Why a model could not be hollowed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HollowError {
    /// There are no triangles.
    Empty,
    /// No part of the model is thicker than two walls.
    TooThin,
}

impl std::fmt::Display for HollowError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            HollowError::Empty => "the model is empty",
            HollowError::TooThin => "the model is too thin for walls this thick",
        })
    }
}

/// The result of hollowing.
#[derive(Debug, Clone, PartialEq)]
pub struct Hollowed {
    /// The inner surface, inside out, in the same space as the triangles given.
    pub mesh: Mesh,
    /// The voxel size that was used (bigger than asked for on very big models).
    pub voxel: f32,
    /// Volume of the hollow in mm³.
    pub volume: f32,
    /// Separate hollows that were kept.
    pub cavities: usize,
    /// Small closed pockets that were filled again.
    pub pockets_filled: usize,
}

/// The inner surface of a hollowed model, inside out, in the same space as `tris`.
/// `None` when the model is too thin to hollow. Pockets are kept; see [`hollow_detailed`].
pub fn hollow(tris: &[[Vec3; 3]], thickness: f32, voxel: f32) -> Option<Mesh> {
    hollow_detailed(tris, thickness, voxel, 0.0)
        .ok()
        .map(|h| h.mesh)
}

/// Hollows a model: keeps walls of `thickness` and returns the inner surface, inside out.
///
/// `voxel` is the size of the test voxels; it grows by itself when the model is too big for it.
/// Closed hollows smaller than `min_pocket` mm³ are filled again (0 keeps them all).
pub fn hollow_detailed(
    tris: &[[Vec3; 3]],
    thickness: f32,
    voxel: f32,
    min_pocket: f32,
) -> Result<Hollowed, HollowError> {
    let (mut lo, mut hi) = (Vec3::splat(f32::INFINITY), Vec3::splat(f32::NEG_INFINITY));
    for t in tris {
        for p in t {
            lo = lo.min(*p);
            hi = hi.max(*p);
        }
    }
    if !lo.is_finite() {
        return Err(HollowError::Empty);
    }
    let pad = PAD;
    let size = hi - lo;
    let v = fit_voxel(size, voxel);
    let (nx, ny, nz) = grid_cells(size, v);
    let center = (lo + hi) / 2.0;
    let z0 = lo.z - pad as f32 * v;
    let shift = Vec3::new(-center.x, -center.y, -z0);
    let moved: Vec<[Vec3; 3]> = tris.iter().map(|t| t.map(|p| p + shift)).collect();
    let raster = Raster::new([nx as u32, ny as u32], [nx as f32 * v, ny as f32 * v]);
    let slicer = Slicer::new(moved, raster, v, 1);
    let plane = nx * ny;
    let idx = |c: usize, r: usize, k: usize| k * plane + r * nx + c;

    // Squared distance (in voxels) from each inside voxel to the outside.
    let mut d: Vec<f32> = vec![0.0; plane * nz];
    d.par_chunks_mut(plane).enumerate().for_each(|(k, layer)| {
        let (img, _) = slicer.layer_image(k as u32);
        for (o, px) in layer.iter_mut().zip(img) {
            *o = if px >= 128 { FAR } else { 0.0 };
        }
    });
    // Along X (rows), then Y (columns of each layer), then Z.
    d.par_chunks_mut(nx).for_each(|row| {
        let (mut a, mut b, mut c) = (Vec::new(), Vec::new(), Vec::new());
        edt_1d(row, &mut a, &mut b, &mut c);
    });
    d.par_chunks_mut(plane).for_each(|layer| {
        let (mut a, mut b, mut c) = (Vec::new(), Vec::new(), Vec::new());
        let mut col = vec![0.0; ny];
        for x in 0..nx {
            for y in 0..ny {
                col[y] = layer[y * nx + x];
            }
            edt_1d(&mut col, &mut a, &mut b, &mut c);
            for y in 0..ny {
                layer[y * nx + x] = col[y];
            }
        }
    });
    {
        // Along Z, one column at a time with shared buffers (no extra copy of the grid).
        let (mut a, mut b, mut c) = (Vec::new(), Vec::new(), Vec::new());
        let mut col = vec![0.0f32; nz];
        for i in 0..plane {
            for (k, slot) in col.iter_mut().enumerate() {
                *slot = d[k * plane + i];
            }
            edt_1d(&mut col, &mut a, &mut b, &mut c);
            for (k, val) in col.iter().enumerate() {
                d[k * plane + i] = *val;
            }
        }
    }
    // Field: > 0 deeper than the wall. Written over the distances to save memory.
    d.par_iter_mut().for_each(|s| {
        *s = if *s <= 0.0 {
            -v
        } else {
            s.sqrt() * v - 0.5 * v - thickness
        };
    });
    let mut g = d;
    if !g.par_iter().any(|x| *x > 0.0) {
        return Err(HollowError::TooThin);
    }
    // Separate hollows: fill the small ones again, they would only trap resin.
    let voxel_volume = v * v * v;
    let mut seen = vec![false; g.len()];
    let mut stack: Vec<usize> = Vec::new();
    let mut members: Vec<usize> = Vec::new();
    let (mut cavities, mut pockets_filled, mut volume) = (0usize, 0usize, 0f32);
    for seed in 0..g.len() {
        if seen[seed] || g[seed] <= 0.0 {
            continue;
        }
        seen[seed] = true;
        stack.push(seed);
        members.clear();
        while let Some(p) = stack.pop() {
            members.push(p);
            let (c, r, k) = (p % nx, (p / nx) % ny, p / plane);
            let mut visit = |q: usize| {
                if !seen[q] && g[q] > 0.0 {
                    seen[q] = true;
                    stack.push(q);
                }
            };
            if c > 0 {
                visit(p - 1);
            }
            if c + 1 < nx {
                visit(p + 1);
            }
            if r > 0 {
                visit(p - nx);
            }
            if r + 1 < ny {
                visit(p + nx);
            }
            if k > 0 {
                visit(p - plane);
            }
            if k + 1 < nz {
                visit(p + plane);
            }
        }
        let size = members.len() as f32 * voxel_volume;
        if size < min_pocket {
            pockets_filled += 1;
            for m in &members {
                g[*m] = -v;
            }
        } else {
            cavities += 1;
            volume += size;
        }
    }
    drop(seen);
    if cavities == 0 {
        return Err(HollowError::TooThin);
    }
    let world = |c: f32, r: f32, k: f32| {
        Vec3::new(
            (c + 0.5 - nx as f32 / 2.0) * v,
            (ny as f32 / 2.0 - r - 0.5) * v,
            (k + 0.5) * v,
        ) - shift
    };

    // Surface nets: one vertex per cell with a sign change.
    let cells = |n: usize| n.saturating_sub(1);
    let (cx, cy, cz) = (cells(nx), cells(ny), cells(nz));
    let cidx = |c: usize, r: usize, k: usize| (k * cy + r) * cx + c;
    let mut vert_of = vec![u32::MAX; cx * cy * cz];
    let mut mesh = Mesh::default();
    const EDGES: [(usize, usize); 12] = [
        (0, 1),
        (2, 3),
        (4, 5),
        (6, 7),
        (0, 2),
        (1, 3),
        (4, 6),
        (5, 7),
        (0, 4),
        (1, 5),
        (2, 6),
        (3, 7),
    ];
    for k in 0..cz {
        for r in 0..cy {
            for c in 0..cx {
                let corner = |i: usize| (c + (i & 1), r + ((i >> 1) & 1), k + ((i >> 2) & 1));
                let vals: [f32; 8] = std::array::from_fn(|i| {
                    let (a, b, e) = corner(i);
                    g[idx(a, b, e)]
                });
                let pos = vals.iter().filter(|x| **x > 0.0).count();
                if pos == 0 || pos == 8 {
                    continue;
                }
                let mut sum = Vec3::ZERO;
                let mut n = 0.0;
                for (a, b) in EDGES {
                    let (va, vb) = (vals[a], vals[b]);
                    if (va > 0.0) != (vb > 0.0) {
                        let t = va / (va - vb);
                        let (pa, pb) = (corner(a), corner(b));
                        let p = Vec3::new(pa.0 as f32, pa.1 as f32, pa.2 as f32)
                            + (Vec3::new(pb.0 as f32, pb.1 as f32, pb.2 as f32)
                                - Vec3::new(pa.0 as f32, pa.1 as f32, pa.2 as f32))
                                * t;
                        sum += p;
                        n += 1.0;
                    }
                }
                let p = sum / n;
                vert_of[cidx(c, r, k)] = mesh.positions.len() as u32;
                mesh.positions.push(world(p.x, p.y, p.z));
            }
        }
    }
    // One quad per voxel edge with a sign change.
    let dims = [nx, ny, nz];
    for k in 0..nz {
        for r in 0..ny {
            for c in 0..nx {
                let p = [c, r, k];
                for axis in 0..3 {
                    let mut q = p;
                    q[axis] += 1;
                    if q[axis] >= dims[axis] {
                        continue;
                    }
                    let (g0, g1) = (g[idx(p[0], p[1], p[2])], g[idx(q[0], q[1], q[2])]);
                    if (g0 > 0.0) == (g1 > 0.0) {
                        continue;
                    }
                    let (b, e) = ((axis + 1) % 3, (axis + 2) % 3);
                    let mut quad = [u32::MAX; 4];
                    let mut ok = true;
                    for (slot, (db, de)) in [(0, 0), (1, 0), (1, 1), (0, 1)].into_iter().enumerate()
                    {
                        let mut cell = p;
                        if cell[b] < db || cell[e] < de {
                            ok = false;
                            break;
                        }
                        cell[b] -= db;
                        cell[e] -= de;
                        if cell[0] >= cx || cell[1] >= cy || cell[2] >= cz {
                            ok = false;
                            break;
                        }
                        let vi = vert_of[cidx(cell[0], cell[1], cell[2])];
                        if vi == u32::MAX {
                            ok = false;
                            break;
                        }
                        quad[slot] = vi;
                    }
                    if !ok {
                        continue;
                    }
                    // Normals point into the hollow (toward g > 0).
                    let wp = world(p[0] as f32, p[1] as f32, p[2] as f32);
                    let wq = world(q[0] as f32, q[1] as f32, q[2] as f32);
                    let want = if g1 > 0.0 { wq - wp } else { wp - wq };
                    let [a, b2, c2, d2] = quad.map(|i| mesh.positions[i as usize]);
                    let n = (b2 - a).cross(c2 - a) + (c2 - a).cross(d2 - a);
                    if n.dot(want) >= 0.0 {
                        mesh.triangles.push([quad[0], quad[1], quad[2]]);
                        mesh.triangles.push([quad[0], quad[2], quad[3]]);
                    } else {
                        mesh.triangles.push([quad[0], quad[2], quad[1]]);
                        mesh.triangles.push([quad[0], quad[3], quad[2]]);
                    }
                }
            }
        }
    }
    smooth(&mut mesh, 2);
    Ok(Hollowed {
        mesh,
        voxel: v,
        volume,
        cavities,
        pockets_filled,
    })
}

/// A few rounds of Laplacian smoothing.
fn smooth(mesh: &mut Mesh, rounds: usize) {
    let n = mesh.positions.len();
    let mut neigh: Vec<Vec<u32>> = vec![Vec::new(); n];
    for t in &mesh.triangles {
        for (a, b) in [(t[0], t[1]), (t[1], t[2]), (t[2], t[0])] {
            if !neigh[a as usize].contains(&b) {
                neigh[a as usize].push(b);
            }
            if !neigh[b as usize].contains(&a) {
                neigh[b as usize].push(a);
            }
        }
    }
    for _ in 0..rounds {
        let old = mesh.positions.clone();
        for (i, p) in mesh.positions.iter_mut().enumerate() {
            let nb = &neigh[i];
            if nb.is_empty() {
                continue;
            }
            let avg = nb.iter().map(|j| old[*j as usize]).sum::<Vec3>() / nb.len() as f32;
            *p = old[i] * 0.5 + avg * 0.5;
        }
    }
}

/// A drain hole: an inside-out cylinder from just outside the surface `depth` mm into the model.
/// `dir` points into the model.
pub fn drain_hole(point: Vec3, dir: Vec3, diameter: f32, depth: f32) -> Mesh {
    let mut m = Mesh::default();
    let d = dir.normalize_or(Vec3::NEG_Z);
    frustum(
        &mut m,
        point - d * 1.0,
        diameter / 2.0,
        point + d * depth,
        diameter / 2.0,
        20,
    );
    for t in &mut m.triangles {
        t.swap(1, 2);
    }
    m
}

/// The separate hollows of a hollowed model: for each one the numbers of its vertices, the
/// biggest hollow first. Each hollow needs its own drain holes.
pub fn cavity_parts(mesh: &Mesh) -> Vec<Vec<u32>> {
    let n = mesh.positions.len();
    let mut parent: Vec<u32> = (0..n as u32).collect();
    fn find(p: &mut [u32], x: u32) -> u32 {
        let mut r = x;
        while p[r as usize] != r {
            p[r as usize] = p[p[r as usize] as usize];
            r = p[r as usize];
        }
        r
    }
    let mut used = vec![false; n];
    for t in &mesh.triangles {
        for v in t {
            used[*v as usize] = true;
        }
        let a = find(&mut parent, t[0]);
        for v in &t[1..] {
            let b = find(&mut parent, *v);
            parent[b as usize] = a;
        }
    }
    let mut groups: std::collections::BTreeMap<u32, Vec<u32>> = Default::default();
    for v in 0..n as u32 {
        if used[v as usize] {
            groups.entry(find(&mut parent, v)).or_default().push(v);
        }
    }
    let mut parts: Vec<Vec<u32>> = groups.into_values().collect();
    parts.sort_by(|a, b| b.len().cmp(&a.len()).then(a[0].cmp(&b[0])));
    parts
}

/// What an automatic drain hole is for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HoleKind {
    /// At the lowest point of a pool of resin: the resin runs out here.
    Drain,
    /// Somewhere else in the same pool: air comes in while the resin runs out.
    Air,
}

/// A drain hole placed automatically, in the space of the model given.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AutoHole {
    /// On the outside surface.
    pub point: Vec3,
    /// Into the model.
    pub dir: Vec3,
    /// Deep enough to reach the hollow over its whole width.
    pub depth: f32,
    pub kind: HoleKind,
}

/// What [`place_drain_holes`] found.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct HolePlan {
    /// Drain holes of every hollow, drains first.
    pub holes: Vec<AutoHole>,
    /// Pools of resin that got no hole: no spot on the model was good enough.
    pub missed: usize,
    /// Pools of resin found (each one needs a hole of its own).
    pub pools: usize,
}

/// A dip in the floor of a hollow shallower than this is noise of the inner wall, mm.
const MIN_POOL_DEPTH: f32 = 0.4;
/// A pool smaller than this holds so little resin that a hole is not worth it, mm³.
const MIN_POOL_VOLUME: f32 = 30.0;
/// Pools bigger than this get a second hole for air, mm³.
const AIR_POOL_VOLUME: f32 = 100.0;
/// A hole never goes further than this from the hollow to the outside, mm.
const MAX_TUNNEL: f32 = 14.0;
/// How many spots are tried for one hole.
const SPOTS_TRIED: usize = 400;
/// How many spots are tried when the first round found nothing.
const SPOTS_TRIED_WIDE: usize = 1200;

/// Places drain holes for a hollowed model, in one go.
///
/// `outer` is the model and `cavity` the wall of its hollow (inside out), both in the same space.
/// The holes are chosen from the shape of the hollow:
///
/// - the floor of a hollow is not flat. Every place where resin would stay when the part is
///   turned over is a *pool*: a dip with no way down. Each pool of any size gets a hole at its
///   lowest point, and pools that hold a lot get a second hole a little higher, so air comes in
///   while the resin runs out. A simple hollow gets two holes, a complicated one as many as it
///   has pools.
/// - a hole goes straight up through the bottom where it can (a vertical hole prints best), and
///   out through the nearest side wall where it cannot. It is only placed where it opens the
///   hollow over its whole width and stays inside the model, so it never cuts an edge or a thin
///   wall, and holes keep their distance from each other.
///
/// `max_holes` limits the holes of one hollow (0: as many as the hollow needs, at most 8).
/// `existing` are holes the model already has (placed by hand): the new holes keep their
/// distance from them.
pub fn place_drain_holes(
    outer: &Bvh,
    cavity: &Bvh,
    diameter: f32,
    max_holes: usize,
    existing: &[AutoHole],
) -> HolePlan {
    let mut plan = HolePlan::default();
    if cavity.is_empty() || diameter <= 0.0 {
        return plan;
    }
    let limit = if max_holes == 0 { 8 } else { max_holes };
    let graph = Graph::new(cavity.triangles());
    let mut scratch = Scratch::new(graph.verts.len());
    for part in graph.parts() {
        let (main, closed) = graph.pools(&part, &mut scratch);
        let mut pools = Vec::with_capacity(closed.len() + 1);
        pools.push(main);
        pools.extend(closed);
        // Small hollows get smaller holes: a 3 mm hole in a 5 mm pocket would cut it to pieces.
        let (lo, hi) = part_bounds(&graph, &part);
        let extent = hi - lo;
        let mut size = diameter;
        let mut done = HolePlan::default();
        for round in 0..3 {
            done = plan_part(outer, cavity, &graph, &pools, extent, size, limit, existing);
            if done.missed == 0 || round == 2 {
                break;
            }
            size = (size * 0.65).max(1.0);
            if size >= diameter {
                break;
            }
        }
        plan.holes.extend(done.holes);
        plan.missed += done.missed;
        plan.pools += done.pools;
    }
    plan
}

/// The holes of one hollow of the given size.
#[allow(clippy::too_many_arguments)]
fn plan_part(
    outer: &Bvh,
    cavity: &Bvh,
    graph: &Graph,
    pools: &[Pool],
    extent: Vec3,
    diameter: f32,
    limit: usize,
    existing: &[AutoHole],
) -> HolePlan {
    let mut plan = HolePlan::default();
    let gap = (diameter * 4.0)
        .max(8.0)
        .min((0.3 * extent.x.min(extent.y)).max(1.5 * diameter));
    let mut placed: Vec<AutoHole> = existing.to_vec();
    let mut own = 0usize;
    // The lowest pool first, then the others by size.
    let mut order: Vec<usize> = (0..pools.len()).collect();
    order.sort_by(|a, b| {
        let (pa, pb) = (&pools[*a], &pools[*b]);
        pb.volume
            .total_cmp(&pa.volume)
            .then(pa.bottom.cmp(&pb.bottom))
    });
    let mut drained: Vec<(usize, AutoHole)> = Vec::new();
    for &i in &order {
        if own >= limit {
            break;
        }
        plan.pools += 1;
        let pool = &pools[i];
        let low = pool_low(graph, pool);
        let ideal = pair_ideal(graph, &low, gap);
        match best_spot(
            outer,
            cavity,
            graph,
            &low,
            diameter,
            gap,
            &placed,
            HoleKind::Drain,
            ideal.0,
        ) {
            Some(hole) => {
                placed.push(hole);
                own += 1;
                drained.push((i, hole));
            }
            None => plan.missed += 1,
        }
    }
    for (i, _) in drained {
        if own >= limit {
            break;
        }
        let pool = &pools[i];
        // The lowest pool always gets its air hole; the others only when they hold a lot.
        if !pool.depth.is_infinite() && pool.volume < AIR_POOL_VOLUME {
            continue;
        }
        let low = pool_low(graph, pool);
        if let Some(hole) = best_spot(
            outer,
            cavity,
            graph,
            &low,
            diameter,
            gap,
            &placed,
            HoleKind::Air,
            pair_ideal(graph, &low, gap).1,
        ) {
            placed.push(hole);
            own += 1;
        }
    }
    plan.holes = placed.split_off(existing.len());
    plan
}

/// The spots of a pool that lie within 9 mm of its lowest point, lowest first.
fn pool_low(graph: &Graph, pool: &Pool) -> Vec<u32> {
    let mut low: Vec<u32> = pool
        .members
        .iter()
        .copied()
        .filter(|v| graph.verts[*v as usize].z <= pool.z + 9.0)
        .collect();
    low.sort_by(|a, b| {
        let (p, q) = (graph.verts[*a as usize], graph.verts[*b as usize]);
        p.z.total_cmp(&q.z)
            .then(p.x.total_cmp(&q.x))
            .then(p.y.total_cmp(&q.y))
    });
    low
}

/// Where the two holes of a pool would look best: one on each side of the middle of its low
/// part, along its long direction. Returns the places for the drain and for the air hole.
fn pair_ideal(graph: &Graph, low: &[u32], gap: f32) -> (Vec2, Vec2) {
    let n = low.len().max(1) as f32;
    let pts: Vec<Vec2> = low
        .iter()
        .map(|v| graph.verts[*v as usize].truncate())
        .collect();
    let mean = pts.iter().copied().sum::<Vec2>() / n;
    let (mut sxx, mut syy, mut sxy) = (0.0f32, 0.0f32, 0.0f32);
    for p in &pts {
        let d = *p - mean;
        sxx += d.x * d.x;
        syy += d.y * d.y;
        sxy += d.x * d.y;
    }
    let angle = 0.5 * (2.0 * sxy).atan2(sxx - syy);
    let axis = Vec2::new(angle.cos(), angle.sin());
    let (mut lo, mut hi) = (f32::INFINITY, f32::NEG_INFINITY);
    for p in &pts {
        let t = (*p - mean).dot(axis);
        lo = lo.min(t);
        hi = hi.max(t);
    }
    let long = hi - lo;
    if long < 2.0 * gap {
        return (mean, mean);
    }
    let a = (long / 4.0).clamp(gap, 2.5 * gap);
    (mean - axis * a, mean + axis * a)
}

/// The best hole for the given spots: `None` when no spot is good enough.
#[allow(clippy::too_many_arguments)]
fn best_spot(
    outer: &Bvh,
    cavity: &Bvh,
    graph: &Graph,
    spots: &[u32],
    diameter: f32,
    gap: f32,
    placed: &[AutoHole],
    kind: HoleKind,
    ideal: Vec2,
) -> Option<AutoHole> {
    if spots.is_empty() {
        return None;
    }
    let z0 = graph.verts[spots[0] as usize].z;
    // First the spots right at the bottom; only when none of them works, higher ones.
    for (tried, band) in [(SPOTS_TRIED, 3.0), (SPOTS_TRIED_WIDE, 9.0)] {
        let in_band: Vec<u32> = spots
            .iter()
            .copied()
            .filter(|v| graph.verts[*v as usize].z <= z0 + band + 1e-4)
            .collect();
        // Every n-th spot, so a big floor is tried all over and not only in one corner.
        let step = in_band.len().div_ceil(tried).max(1);
        let mut best: Option<(f32, AutoHole)> = None;
        for &v in in_band.iter().skip(step / 2).step_by(step) {
            let c = graph.verts[v as usize];
            let Some(hole) = hole_at(outer, cavity, c, diameter, kind, placed, gap) else {
                continue;
            };
            let reach = c.truncate().distance(ideal);
            let cost = match kind {
                HoleKind::Drain => 1.2 * (c.z - z0) + 0.04 * reach,
                HoleKind::Air => -0.4 * (c.z - z0).min(4.0) + 0.04 * reach,
            } - hole_quality(outer, &hole, diameter, kind);
            if best.is_none_or(|(b, _)| cost < b) {
                best = Some((cost, hole));
            }
        }
        if best.is_some() {
            return best.map(|(_, h)| h);
        }
    }
    None
}

/// The hole that goes from the hollow at `c` to the outside, if there is a good one that keeps
/// `gap` mm away from the holes already placed.
fn hole_at(
    outer: &Bvh,
    cavity: &Bvh,
    c: Vec3,
    diameter: f32,
    kind: HoleKind,
    placed: &[AutoHole],
    gap: f32,
) -> Option<AutoHole> {
    let try_hole = |point: Vec3, dir: Vec3, normal: Vec3| -> Option<AutoHole> {
        // The mouth must be on the outside of the model, not on a face buried in another part.
        if outer.winding(point + normal * 0.05) != 0 {
            return None;
        }
        let depth = hole_depth(outer, cavity, point, dir, diameter)?;
        let hole = AutoHole {
            point,
            dir,
            depth,
            kind,
        };
        placed
            .iter()
            .all(|h| h.point.distance(hole.point) >= gap)
            .then_some(hole)
    };
    // The way out: straight down to the bottom (the hole then goes straight up, and a vertical
    // hole prints best), or, where the bottom is too steep, along the normal of the surface
    // below it.
    if let Some(hit) = outer.raycast(c, Vec3::NEG_Z, 1e-3, MAX_TUNNEL) {
        if -hit.normal.z >= 0.35 {
            if let Some(hole) = try_hole(hit.point, Vec3::Z, hit.normal) {
                return Some(hole);
            }
        } else if -hit.normal.z > 0.1
            && let Some(hole) = try_hole(hit.point, -hit.normal, hit.normal)
        {
            return Some(hole);
        }
    }
    // Otherwise out through the side, through the nearest wall that faces the hollow.
    let mut sides: Vec<(f32, Vec3, Vec3, Vec3)> = Vec::new();
    for k in 0..16 {
        let a = k as f32 / 16.0 * std::f32::consts::TAU;
        let out = Vec3::new(a.cos(), a.sin(), 0.0);
        if let Some(hit) = outer.raycast(c, out, 1e-3, MAX_TUNNEL)
            && hit.normal.dot(out) >= 0.5
        {
            sides.push((hit.t, hit.point, -out, hit.normal));
        }
    }
    sides.sort_by(|a, b| a.0.total_cmp(&b.0));
    for (_, point, dir, normal) in sides.into_iter().take(4) {
        if let Some(hole) = try_hole(point, dir, normal) {
            return Some(hole);
        }
    }
    None
}

/// How deep a hole from `point` along `dir` must go to open the hollow over its whole width.
/// `None` when it does not get there, or when its tube would leave the model on the way.
fn hole_depth(outer: &Bvh, cavity: &Bvh, point: Vec3, dir: Vec3, diameter: f32) -> Option<f32> {
    let dir = dir.normalize_or(Vec3::Z);
    let u = if dir.x.abs() < 0.9 { Vec3::X } else { Vec3::Y };
    let u = (u - dir * u.dot(dir)).normalize();
    let v = dir.cross(u);
    let ring = |r: f32| {
        (0..8).map(move |k| {
            let a = k as f32 / 8.0 * std::f32::consts::TAU;
            (u * a.cos() + v * a.sin()) * r
        })
    };
    let start = point + dir * 0.05;
    let reach = MAX_TUNNEL + 1.0;
    let centre = cavity.raycast(start, dir, 0.0, reach)?;
    let mut deepest = centre.t;
    for off in ring(diameter * 0.42) {
        let hit = cavity.raycast(start + off, dir, 0.0, reach)?;
        deepest = deepest.max(hit.t);
    }
    // Between the mouth and the hollow the tube has to stay inside the model: a hole that
    // breaks out through an edge or a thin wall is no good.
    let mut inside = 0;
    for s in [0.45 * centre.t, 0.8 * centre.t] {
        for off in ring(diameter / 2.0 + 0.15) {
            if outer.winding(point + dir * s + off) >= 1 {
                inside += 1;
            }
        }
    }
    (inside >= 14).then_some(deepest + 0.4)
}

/// How good a hole is: vertical, cut square into a flat surface, far from the edges of the model
/// and through a thin wall.
fn hole_quality(outer: &Bvh, hole: &AutoHole, diameter: f32, kind: HoleKind) -> f32 {
    let dir = hole.dir;
    let u = if dir.x.abs() < 0.9 { Vec3::X } else { Vec3::Y };
    let u = (u - dir * u.dot(dir)).normalize();
    let v = dir.cross(u);
    let flat = outer
        .closest_point(hole.point, 1.0)
        .map(|(q, n)| (-n.dot(dir)).max(0.0) * (1.0 - q.distance(hole.point)).max(0.0))
        .unwrap_or(0.0);
    // Room around the tube: how much of a wider ring around it is still inside the model.
    let mut room = 0;
    let mid = hole.point + dir * (hole.depth * 0.4);
    for k in 0..8 {
        let a = k as f32 / 8.0 * std::f32::consts::TAU;
        let p = mid + (u * a.cos() + v * a.sin()) * (diameter / 2.0 + 2.0);
        if outer.winding(p) >= 1 {
            room += 1;
        }
    }
    let upright = match kind {
        HoleKind::Drain => 3.0,
        HoleKind::Air => 1.5,
    };
    upright * dir.z.max(0.0) + 2.0 * flat + 1.5 * room as f32 / 8.0 - 0.2 * hole.depth
}

fn part_bounds(graph: &Graph, part: &[u32]) -> (Vec3, Vec3) {
    let (mut lo, mut hi) = (Vec3::splat(f32::INFINITY), Vec3::splat(f32::NEG_INFINITY));
    for v in part {
        let p = graph.verts[*v as usize];
        lo = lo.min(p);
        hi = hi.max(p);
    }
    (lo, hi)
}

/// A pool of resin in a hollow: a dip of its floor with no way down.
struct Pool {
    /// The lowest vertex of the dip.
    bottom: u32,
    /// Its height.
    z: f32,
    /// Height of the rim where the resin flows over into a lower pool (`INFINITY` for the
    /// lowest pool of the hollow).
    depth: f32,
    /// Resin that stays in it, mm³.
    volume: f32,
    /// Its vertices, lowest first.
    members: Vec<u32>,
}

/// The inner wall of a hollow as a graph: welded vertices, their neighbours, and for every
/// vertex the part of the volume below it that its triangles stand for.
struct Graph {
    verts: Vec<Vec3>,
    adj: Vec<Vec<u32>>,
    /// Sum over the triangles that end in a vertex of (normal.z × area): the area of the floor
    /// or ceiling they belong to, seen from above.
    area: Vec<f32>,
    /// The same, times the height of the triangle.
    area_z: Vec<f32>,
    parent: Vec<u32>,
}

impl Graph {
    fn new(tris: &[[Vec3; 3]]) -> Self {
        let mut index: std::collections::HashMap<[i64; 3], u32> = Default::default();
        let mut verts: Vec<Vec3> = Vec::new();
        let mut adj: Vec<Vec<u32>> = Vec::new();
        let mut area: Vec<f32> = Vec::new();
        let mut area_z: Vec<f32> = Vec::new();
        let mut parent: Vec<u32> = Vec::new();
        let mut ids: Vec<[u32; 3]> = Vec::with_capacity(tris.len());
        for t in tris {
            let mut id = [0u32; 3];
            for k in 0..3 {
                let p = t[k];
                // Half a micrometre: vertices of one inner wall are either the same point or
                // much further apart.
                let key = [
                    (p.x * 2000.0).round() as i64,
                    (p.y * 2000.0).round() as i64,
                    (p.z * 2000.0).round() as i64,
                ];
                let next = verts.len() as u32;
                id[k] = *index.entry(key).or_insert_with(|| {
                    verts.push(p);
                    adj.push(Vec::new());
                    area.push(0.0);
                    area_z.push(0.0);
                    parent.push(next);
                    next
                });
            }
            for k in 0..3 {
                for j in 0..3 {
                    if j != k && !adj[id[k] as usize].contains(&id[j]) {
                        adj[id[k] as usize].push(id[j]);
                    }
                }
            }
            // The triangle belongs to the highest of its corners: it is whole below that height.
            let top = (0..3)
                .max_by(|a, b| t[*a].z.total_cmp(&t[*b].z))
                .unwrap_or(0);
            let n = (t[1] - t[0]).cross(t[2] - t[0]);
            let len = n.length();
            if len > 1e-12 {
                // The wall is stored inside out, so its normal looks into the hollow: up on the
                // floor, down on the ceiling.
                let a = n.z / len * (len / 2.0);
                let z = (t[0].z + t[1].z + t[2].z) / 3.0;
                area[id[top] as usize] += a;
                area_z[id[top] as usize] += a * z;
            }
            ids.push(id);
        }
        for [a, b, c] in ids {
            for (x, y) in [(a, b), (b, c), (c, a)] {
                let (rx, ry) = (Self::find(&mut parent, x), Self::find(&mut parent, y));
                if rx != ry {
                    parent[ry as usize] = rx;
                }
            }
        }
        Graph {
            verts,
            adj,
            area,
            area_z,
            parent,
        }
    }

    fn find(parent: &mut [u32], mut x: u32) -> u32 {
        while parent[x as usize] != x {
            parent[x as usize] = parent[parent[x as usize] as usize];
            x = parent[x as usize];
        }
        x
    }

    /// The separate hollows: the vertices of each, the biggest first.
    fn parts(&self) -> Vec<Vec<u32>> {
        let mut parent = self.parent.clone();
        let mut groups: std::collections::BTreeMap<u32, Vec<u32>> = Default::default();
        for v in 0..self.verts.len() as u32 {
            groups
                .entry(Self::find(&mut parent, v))
                .or_default()
                .push(v);
        }
        let mut parts: Vec<Vec<u32>> = groups.into_values().collect();
        parts.sort_by(|a, b| b.len().cmp(&a.len()).then(a[0].cmp(&b[0])));
        parts
    }

    /// The pools of one hollow: the lowest one, and the dips that spill over into a lower pool.
    fn pools(&self, part: &[u32], scratch: &mut Scratch) -> (Pool, Vec<Pool>) {
        let mut order: Vec<u32> = part.to_vec();
        order.sort_by(|a, b| {
            let (p, q) = (self.verts[*a as usize], self.verts[*b as usize]);
            p.z.total_cmp(&q.z)
                .then(p.x.total_cmp(&q.x))
                .then(p.y.total_cmp(&q.y))
        });
        for (i, v) in order.iter().enumerate() {
            scratch.rank[*v as usize] = i as u32;
            scratch.parent[*v as usize] = *v;
            scratch.min_z[*v as usize] = self.verts[*v as usize].z;
            scratch.min_v[*v as usize] = *v;
            scratch.area[*v as usize] = 0.0;
            scratch.area_z[*v as usize] = 0.0;
            scratch.head[*v as usize] = *v;
            scratch.tail[*v as usize] = *v;
            scratch.next[*v as usize] = u32::MAX;
        }
        let mut closed: Vec<Pool> = Vec::new();
        for &v in &order {
            let z = self.verts[v as usize].z;
            // The pools this vertex joins: those of its lower neighbours.
            let mut sets: Vec<u32> = Vec::new();
            for &u in &self.adj[v as usize] {
                if scratch.rank[u as usize] < scratch.rank[v as usize] {
                    let r = Scratch::find(&mut scratch.parent, u);
                    if !sets.contains(&r) {
                        sets.push(r);
                    }
                }
            }
            if sets.is_empty() {
                scratch.area[v as usize] = self.area[v as usize];
                scratch.area_z[v as usize] = self.area_z[v as usize];
                continue;
            }
            sets.sort_by(|a, b| {
                scratch.min_z[*a as usize]
                    .total_cmp(&scratch.min_z[*b as usize])
                    .then(a.cmp(b))
            });
            let lowest = sets[0];
            for &s in &sets[1..] {
                // The resin of this pool rises to the rim and flows over into a lower one: what
                // is below the rim stays for good, unless it gets a hole of its own.
                let depth = z - scratch.min_z[s as usize];
                if depth >= MIN_POOL_DEPTH {
                    let volume = (z * scratch.area[s as usize] - scratch.area_z[s as usize]) / 3.0;
                    if volume >= MIN_POOL_VOLUME {
                        closed.push(self.pool(scratch, s, depth, volume));
                    }
                }
                scratch.parent[s as usize] = lowest;
                scratch.area[lowest as usize] += scratch.area[s as usize];
                scratch.area_z[lowest as usize] += scratch.area_z[s as usize];
                let tail = scratch.tail[lowest as usize];
                scratch.next[tail as usize] = scratch.head[s as usize];
                scratch.tail[lowest as usize] = scratch.tail[s as usize];
            }
            scratch.parent[v as usize] = lowest;
            scratch.area[lowest as usize] += self.area[v as usize];
            scratch.area_z[lowest as usize] += self.area_z[v as usize];
            let tail = scratch.tail[lowest as usize];
            scratch.next[tail as usize] = v;
            scratch.tail[lowest as usize] = v;
        }
        let top = self.verts[order[order.len() - 1] as usize].z;
        let mut volume = 0.0;
        for v in part {
            volume += top * self.area[*v as usize] - self.area_z[*v as usize];
        }
        let mut main = self.pool(scratch, order[0], f32::INFINITY, volume / 3.0);
        main.members = order;
        (main, closed)
    }

    /// The pool of the set `root` as it is now.
    fn pool(&self, scratch: &Scratch, root: u32, depth: f32, volume: f32) -> Pool {
        let bottom = scratch.min_v[root as usize];
        let mut members = Vec::new();
        let mut v = scratch.head[root as usize];
        while v != u32::MAX {
            members.push(v);
            v = scratch.next[v as usize];
        }
        members.sort_by(|a, b| {
            let (p, q) = (self.verts[*a as usize], self.verts[*b as usize]);
            p.z.total_cmp(&q.z)
                .then(p.x.total_cmp(&q.x))
                .then(p.y.total_cmp(&q.y))
        });
        Pool {
            bottom,
            z: self.verts[bottom as usize].z,
            depth,
            volume,
            members,
        }
    }
}

/// Working memory for [`Graph::pools`], as large as the graph and reset for every hollow.
struct Scratch {
    /// Place of a vertex in the order of height.
    rank: Vec<u32>,
    parent: Vec<u32>,
    /// The lowest vertex of a set and its height.
    min_v: Vec<u32>,
    min_z: Vec<f32>,
    area: Vec<f32>,
    area_z: Vec<f32>,
    /// The vertices of a set as a linked list.
    head: Vec<u32>,
    tail: Vec<u32>,
    next: Vec<u32>,
}

impl Scratch {
    fn new(n: usize) -> Self {
        Self {
            rank: vec![0; n],
            parent: (0..n as u32).collect(),
            min_v: vec![0; n],
            min_z: vec![0.0; n],
            area: vec![0.0; n],
            area_z: vec![0.0; n],
            head: vec![0; n],
            tail: vec![0; n],
            next: vec![u32::MAX; n],
        }
    }

    fn find(parent: &mut [u32], mut x: u32) -> u32 {
        while parent[x as usize] != x {
            parent[x as usize] = parent[parent[x as usize] as usize];
            x = parent[x as usize];
        }
        x
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tris(m: &Mesh) -> Vec<[Vec3; 3]> {
        m.triangles
            .iter()
            .map(|t| t.map(|i| m.positions[i as usize]))
            .collect()
    }

    #[test]
    fn hollow_cube_has_walls_and_a_drain_hole_opens_it() {
        let mut cube = Mesh::cuboid(Vec3::splat(20.0));
        for p in &mut cube.positions {
            p.z += 1.0;
        }
        let cavity = hollow(&tris(&cube), 2.0, 0.5).unwrap();
        // Inside out: negative volume of about 16³ (smoothing rounds the corners a bit).
        let vol = -cavity.volume();
        assert!(
            vol > 16f32.powi(3) * 0.85 && vol < 16f32.powi(3) * 1.05,
            "{vol}"
        );

        let mut all = tris(&cube);
        all.extend(tris(&cavity));
        let r = Raster::new([300, 300], [30.0, 30.0]);
        let s = Slicer::new(all.clone(), r, 0.1, 1);
        let (img, _) = s.layer_image(110); // z = 11.05, middle of the cube
        let px = |x: f32, y: f32| {
            let p = r.to_pixels(glam::Vec2::new(x, y));
            img[p.y as usize * 300 + p.x as usize]
        };
        assert_eq!(px(0.0, 0.0), 0, "hollow inside");
        assert_eq!(px(9.0, 0.0), 255, "wall");
        assert_eq!(px(12.0, 0.0), 0, "outside");

        // A hole through the side wall at x = +10.
        all.extend(tris(&drain_hole(
            Vec3::new(10.0, 0.0, 11.0),
            Vec3::NEG_X,
            3.0,
            4.0,
        )));
        let s = Slicer::new(all, r, 0.1, 1);
        let (img2, _) = s.layer_image(110);
        let p = r.to_pixels(glam::Vec2::new(9.0, 0.0));
        assert_eq!(
            img2[p.y as usize * 300 + p.x as usize],
            0,
            "hole through the wall"
        );
        let p = r.to_pixels(glam::Vec2::new(0.0, 0.0));
        assert_eq!(
            img2[p.y as usize * 300 + p.x as usize],
            0,
            "still hollow, not filled"
        );
    }

    #[test]
    fn small_pockets_are_filled_and_big_models_get_bigger_voxels() {
        // A big cube and a small one next to it: the small hollow is a pocket.
        let mut both = Mesh::cuboid(Vec3::splat(20.0));
        let mut small = Mesh::cuboid(Vec3::splat(7.0));
        for p in &mut small.positions {
            p.x += 30.0;
        }
        both.append(&small);
        for p in &mut both.positions {
            p.z += 1.0;
        }
        let all = hollow_detailed(&tris(&both), 2.0, 0.5, 0.0).unwrap();
        assert_eq!((all.cavities, all.pockets_filled), (2, 0));
        let big_only = hollow_detailed(&tris(&both), 2.0, 0.5, 60.0).unwrap();
        assert_eq!((big_only.cavities, big_only.pockets_filled), (1, 1));
        assert!(
            big_only.volume > 16f32.powi(3) * 0.8 && big_only.volume < 16f32.powi(3) * 1.1,
            "{}",
            big_only.volume
        );
        assert!(-big_only.mesh.volume() < -all.mesh.volume());
        assert_eq!(all.voxel, 0.5);
        // Walls thicker than the model: nothing to hollow.
        assert_eq!(
            hollow_detailed(&tris(&both), 12.0, 0.5, 0.0),
            Err(HollowError::TooThin)
        );
        assert_eq!(hollow_detailed(&[], 2.0, 0.5, 0.0), Err(HollowError::Empty));
        // A voxel far too small for the model is made bigger instead of failing.
        assert_eq!(fit_voxel(Vec3::splat(20.0), 0.5), 0.5);
        let big = Vec3::splat(200.0);
        let v = fit_voxel(big, 0.1);
        let (x, y, z) = grid_cells(big, v);
        assert!(v > 0.1 && v < 1.0, "{v}");
        assert!(x * y * z <= MAX_VOXELS);
    }

    /// The model and its hollow as the hole planner sees them.
    fn hollowed(m: &Mesh, wall: f32) -> (Bvh, Bvh) {
        let cavity = hollow(&tris(m), wall, 0.5).unwrap();
        (
            Bvh::from_mesh(m, &glam::Mat4::IDENTITY),
            Bvh::from_mesh(&cavity, &glam::Mat4::IDENTITY),
        )
    }

    /// Every hole opens the hollow over its whole width, and its tube stays inside the model.
    fn check_holes(outer: &Bvh, cavity: &Bvh, holes: &[AutoHole], diameter: f32) {
        for h in holes {
            let dir = h.dir.normalize();
            let u = if dir.x.abs() < 0.9 { Vec3::X } else { Vec3::Y };
            let u = (u - dir * u.dot(dir)).normalize();
            let v = dir.cross(u);
            for k in 0..8 {
                let a = k as f32 / 8.0 * std::f32::consts::TAU;
                let off = (u * a.cos() + v * a.sin()) * diameter * 0.42;
                let hit = cavity
                    .raycast(h.point + dir * 0.05 + off, dir, 0.0, h.depth)
                    .unwrap_or_else(|| panic!("{h:?} does not open the hollow"));
                assert!(hit.t < h.depth, "{h:?}");
                // Half way in, the tube is inside the model.
                let side = h.point + dir * (hit.t * 0.5) + off * 1.2;
                assert!(outer.winding(side) >= 1, "{h:?} breaks out at {side}");
            }
        }
    }

    #[test]
    fn two_holes_through_the_bottom_of_a_cube_wherever_it_stands() {
        for lift in [6.0, 0.0] {
            // A cube, lifted off the plate or standing on it: the holes go through the bottom.
            let mut cube = Mesh::cuboid(Vec3::splat(20.0));
            for p in &mut cube.positions {
                p.z += lift;
            }
            let (outer, cavity) = hollowed(&cube, 2.0);
            let plan = place_drain_holes(&outer, &cavity, 3.0, 0, &[]);
            assert_eq!((plan.pools, plan.missed), (1, 0));
            assert_eq!(plan.holes.len(), 2, "{plan:?}");
            for h in &plan.holes {
                assert!((h.point.z - lift).abs() < 1e-3, "{h:?}");
                assert!(h.dir.z > 0.9, "{h:?}");
                assert!(h.depth > 2.0 && h.depth < 4.0, "{h:?}");
                // Away from the edges of the bottom, not in a corner.
                assert!(h.point.x.abs() < 7.0 && h.point.y.abs() < 7.0, "{h:?}");
            }
            assert!(plan.holes[0].kind == HoleKind::Drain);
            assert!(plan.holes[1].kind == HoleKind::Air);
            assert!(
                plan.holes[0]
                    .point
                    .truncate()
                    .distance(plan.holes[1].point.truncate())
                    >= 7.0
            );
            check_holes(&outer, &cavity, &plan.holes, 3.0);
            // One hole only, when that is all that is asked for.
            let one = place_drain_holes(&outer, &cavity, 3.0, 1, &[]);
            assert_eq!(one.holes.len(), 1);
            assert_eq!(one.holes[0], plan.holes[0]);
        }
    }

    #[test]
    fn every_leg_of_a_comb_gets_its_own_hole() {
        // A bar on top with three legs hanging down: resin stays in the bottom of each leg.
        let mut m = Mesh::default();
        let mut add = |lo: Vec3, hi: Vec3| {
            let mut c = Mesh::cuboid(hi - lo);
            for p in &mut c.positions {
                *p += Vec3::new((lo.x + hi.x) / 2.0, (lo.y + hi.y) / 2.0, lo.z);
            }
            m.append(&c);
        };
        add(Vec3::new(-16.0, -5.0, 20.0), Vec3::new(16.0, 5.0, 30.0));
        for x in [-16.0, -4.0, 8.0] {
            add(Vec3::new(x, -5.0, 0.0), Vec3::new(x + 8.0, 5.0, 21.0));
        }
        let (outer, cavity) = hollowed(&m, 1.5);
        let plan = place_drain_holes(&outer, &cavity, 2.5, 0, &[]);
        assert_eq!(plan.pools, 3, "{plan:?}");
        assert_eq!(plan.missed, 0, "{plan:?}");
        let drains: Vec<&AutoHole> = plan
            .holes
            .iter()
            .filter(|h| h.kind == HoleKind::Drain)
            .collect();
        assert_eq!(drains.len(), 3, "{plan:?}");
        // One through the bottom of each leg, at the lowest point of its hollow.
        for (x, h) in drains.iter().enumerate() {
            let leg = -16.0 + 12.0 * x as f32;
            assert!(h.point.z < 0.3, "{h:?}");
            assert!(h.point.x > leg + 2.0 && h.point.x < leg + 6.0, "{h:?}");
            assert!(h.dir.z > 0.9, "{h:?}");
        }
        // The big pools have a second hole for air.
        assert!(plan.holes.len() >= 5, "{plan:?}");
        check_holes(&outer, &cavity, &plan.holes, 2.5);
    }

    #[test]
    fn a_bowl_gets_a_hole_at_its_lowest_point_and_one_higher_up() {
        // A ball: the hollow is a bowl. Resin runs to the bottom of the bowl.
        let mut ball = Mesh::default();
        crate::geometry::sphere(&mut ball, Vec3::new(0.0, 0.0, 16.0), 12.0, 24, 32);
        let (outer, cavity) = hollowed(&ball, 2.0);
        let plan = place_drain_holes(&outer, &cavity, 3.0, 0, &[]);
        assert_eq!((plan.pools, plan.missed), (1, 0), "{plan:?}");
        assert_eq!(plan.holes.len(), 2, "{plan:?}");
        let (drain, air) = (plan.holes[0], plan.holes[1]);
        assert!(drain.kind == HoleKind::Drain && air.kind == HoleKind::Air);
        // The drain sits under the lowest point of the hollow, the air hole higher up.
        assert!(drain.point.truncate().length() < 1.5, "{drain:?}");
        assert!(drain.point.z < 4.6, "{drain:?}");
        assert!(air.point.z > drain.point.z + 1.0, "{drain:?} {air:?}");
        assert!(drain.point.distance(air.point) >= 6.0, "{drain:?} {air:?}");
        check_holes(&outer, &cavity, &plan.holes, 3.0);
    }

    #[test]
    fn holes_stay_away_from_the_edges_of_a_sloped_bottom() {
        // A wedge lying on its side: the bottom is a slope that ends in a sharp edge.
        let mut m = Mesh::default();
        let pts = [
            Vec3::new(-15.0, -8.0, 0.0),
            Vec3::new(15.0, -8.0, 12.0),
            Vec3::new(15.0, 8.0, 12.0),
            Vec3::new(-15.0, 8.0, 0.0),
            Vec3::new(-15.0, -8.0, 20.0),
            Vec3::new(15.0, -8.0, 20.0),
            Vec3::new(15.0, 8.0, 20.0),
            Vec3::new(-15.0, 8.0, 20.0),
        ];
        for p in pts {
            m.positions.push(p);
        }
        for t in [
            [0, 2, 1],
            [0, 3, 2],
            [4, 5, 6],
            [4, 6, 7],
            [0, 1, 5],
            [0, 5, 4],
            [1, 2, 6],
            [1, 6, 5],
            [2, 3, 7],
            [2, 7, 6],
            [3, 0, 4],
            [3, 4, 7],
        ] {
            m.triangles.push(t);
        }
        assert!(m.volume() > 0.0);
        let (outer, cavity) = hollowed(&m, 2.0);
        let plan = place_drain_holes(&outer, &cavity, 3.0, 0, &[]);
        assert_eq!(plan.missed, 0, "{plan:?}");
        assert!(plan.holes.len() >= 2, "{plan:?}");
        check_holes(&outer, &cavity, &plan.holes, 3.0);
        // The lowest part of the hollow is right above the sharp edge: nothing is cut there.
        for h in &plan.holes {
            assert!(h.point.x > -15.0 + 2.0, "{h:?}");
        }
    }

    #[test]
    fn small_hollows_get_small_holes_and_solid_models_none() {
        // A 7 mm pocket with 1.2 mm walls: a 3 mm hole would leave nothing of it.
        let cube = Mesh::cuboid(Vec3::splat(7.0));
        let (outer, cavity) = hollowed(&cube, 1.2);
        let plan = place_drain_holes(&outer, &cavity, 3.0, 0, &[]);
        assert!(!plan.holes.is_empty(), "{plan:?}");
        check_holes(&outer, &cavity, &plan.holes, 3.0);
        // No hollow, no holes.
        let empty = place_drain_holes(&outer, &Bvh::default(), 3.0, 0, &[]);
        assert_eq!(empty, HolePlan::default());
    }
}
