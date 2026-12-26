//! What a set of supports is made of.

use copal_presets::BaseKind;
use glam::{Vec2, Vec3};
use serde::{Deserialize, Serialize};

/// Where a support ends at the bottom.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(tag = "on", rename_all = "lowercase")]
pub enum Foot {
    /// On the plate (or the raft).
    Plate,
    /// On a lower part of the model. `point` is relative to the object position.
    Model { point: Vec3 },
}

/// One support. Points are relative to the object position (world orientation).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Support {
    pub id: u32,
    /// Where the tip touches the model.
    pub tip: Vec3,
    /// Surface normal at the tip (points out of the model).
    pub normal: Vec3,
    /// End of the thin tip cone, where the body starts.
    pub joint: Vec3,
    /// A bend that leads the body around a part of the model below.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub knee: Option<Vec3>,
    pub foot: Foot,
    pub tip_diameter: f32,
    pub diameter: f32,
    /// Placed by hand (kept apart from automatic ones when regenerating).
    #[serde(default)]
    pub manual: bool,
}

impl Support {
    /// The top of the straight vertical part.
    pub fn column_top(&self) -> Vec3 {
        self.knee.unwrap_or(self.joint)
    }
}

/// A cross brace between the vertical parts of two supports. Heights are relative to the
/// object position.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Brace {
    pub a: u32,
    pub b: u32,
    /// Height on support `a`.
    pub za: f32,
    /// Height on support `b`.
    pub zb: f32,
    pub diameter: f32,
}

/// All supports of one object, plus its base on the plate.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SupportSet {
    pub supports: Vec<Support>,
    #[serde(default)]
    pub braces: Vec<Brace>,
    /// Raft outline (relative XY, counter-clockwise). Empty = no raft.
    #[serde(default)]
    pub raft: Vec<Vec2>,
    /// What kind of base the supports stand on (see [`SupportSet::rebuild_base`]).
    #[serde(default)]
    pub base: BaseKind,
    /// Round pads on the plate (relative XY of their centers). Only projects saved before
    /// the lattice base have them.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub pads: Vec<Vec2>,
    #[serde(default)]
    pub pad_diameter: f32,
    /// Bars that lie on the plate between the feet: the lattice that ties the supports into
    /// one piece (relative XY of their ends).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub bars: Vec<[Vec2; 2]>,
    /// Height of the bars of the lattice. 0 in old projects (they use the raft thickness).
    #[serde(default)]
    pub bar_height: f32,
    pub raft_thickness: f32,
    pub base_diameter: f32,
    /// Height of the cone foot on the plate or raft.
    pub base_height: f32,
    pub next_id: u32,
}

impl Default for SupportSet {
    fn default() -> Self {
        Self {
            supports: Vec::new(),
            braces: Vec::new(),
            raft: Vec::new(),
            base: BaseKind::Raft,
            pads: Vec::new(),
            pad_diameter: 0.0,
            bars: Vec::new(),
            bar_height: 0.0,
            raft_thickness: 1.0,
            base_diameter: 2.5,
            base_height: 0.8,
            next_id: 1,
        }
    }
}

impl SupportSet {
    pub fn is_empty(&self) -> bool {
        self.supports.is_empty()
    }

    pub fn get(&self, id: u32) -> Option<&Support> {
        self.supports.iter().find(|s| s.id == id)
    }

    /// Is there a base (raft, pads or lattice) under the supports?
    pub fn has_base(&self) -> bool {
        !self.raft.is_empty() || !self.pads.is_empty() || !self.bars.is_empty()
    }

    /// Height of the raft or pad top (0 without one). The feet of a lattice base stand on
    /// the plate itself.
    pub fn raft_top(&self) -> f32 {
        if !self.raft.is_empty() || !self.pads.is_empty() {
            self.raft_thickness
        } else {
            0.0
        }
    }

    /// Absolute height where a plate support's vertical body ends and its cone foot begins.
    pub fn base_top(&self) -> f32 {
        self.raft_top() + self.base_height
    }

    pub fn push(&mut self, mut s: Support) -> u32 {
        s.id = self.next_id;
        self.next_id += 1;
        self.supports.push(s);
        s.id
    }

    /// Removes supports and their braces. Returns how many were removed.
    pub fn remove(&mut self, ids: &[u32]) -> usize {
        let before = self.supports.len();
        self.supports.retain(|s| !ids.contains(&s.id));
        self.braces
            .retain(|b| !ids.contains(&b.a) && !ids.contains(&b.b));
        before - self.supports.len()
    }

    /// Recomputes the base under all plate feet. Keeps no base when `enabled` is false. See
    /// [`SupportSet::rebuild_base`].
    pub fn rebuild_raft(&mut self, enabled: bool, margin: f32) {
        let kind = self.base;
        self.rebuild_base(enabled.then_some(kind), margin);
    }

    /// Recomputes the base under all plate feet:
    ///
    /// - a raft: the convex hull of the feet, grown by the base radius and `margin`;
    /// - pads: small cone feet on the plate, tied by a lattice of thin bars into one piece.
    ///   It holds the supports together with little resin.
    pub fn rebuild_base(&mut self, kind: Option<BaseKind>, margin: f32) {
        self.raft.clear();
        self.pads.clear();
        self.bars.clear();
        let Some(kind) = kind else {
            return;
        };
        self.base = kind;
        // One place per foot: supports that joined a trunk stand on the same spot.
        let mut feet: Vec<Vec2> = Vec::new();
        for s in self.plate_feet() {
            let c = s.column_top().truncate();
            if !feet.iter().any(|f| f.distance(c) < 0.05) {
                feet.push(c);
            }
        }
        match kind {
            BaseKind::Raft => {
                let r = self.base_diameter / 2.0 + margin;
                let mut pts = Vec::new();
                for c in &feet {
                    for k in 0..12 {
                        let a = k as f32 / 12.0 * std::f32::consts::TAU;
                        pts.push(*c + Vec2::new(a.cos(), a.sin()) * r);
                    }
                }
                self.raft = convex_hull(pts);
            }
            BaseKind::Pads | BaseKind::Grid => {
                self.bar_height = self.bar_width();
                self.bars = lattice_bars(&feet, LATTICE_REACH);
            }
        }
    }

    /// Width of the bars of the lattice.
    pub fn bar_width(&self) -> f32 {
        (self.base_diameter * 0.32).max(0.6)
    }

    /// Height of the bars of the lattice.
    pub fn bar_thickness(&self) -> f32 {
        if self.bar_height > 0.0 {
            self.bar_height
        } else {
            self.raft_thickness
        }
    }

    /// The outline of the base on the plate as line segments (relative XY): the raft, the
    /// pads, the bars of the lattice and, without a base, the feet. For the view from below
    /// the plate, where nothing else of the supports shows.
    pub fn base_outline(&self) -> Vec<[Vec2; 2]> {
        let mut out: Vec<[Vec2; 2]> = Vec::new();
        let mut closed = |pts: &[Vec2]| {
            for i in 0..pts.len() {
                out.push([pts[i], pts[(i + 1) % pts.len()]]);
            }
        };
        let circle = |c: Vec2, r: f32| -> Vec<Vec2> {
            (0..16)
                .map(|k| {
                    let a = k as f32 / 16.0 * std::f32::consts::TAU;
                    c + Vec2::new(a.cos(), a.sin()) * r
                })
                .collect()
        };
        if !self.raft.is_empty() {
            closed(&self.raft);
        }
        for c in &self.pads {
            closed(&circle(*c, self.pad_diameter / 2.0));
        }
        let w = self.bar_width() / 2.0;
        for [a, b] in &self.bars {
            let d = (*b - *a).normalize_or_zero();
            if d == Vec2::ZERO {
                continue;
            }
            let side = d.perp() * w;
            let (a, b) = (*a - d * w, *b + d * w);
            closed(&[a - side, b - side, b + side, a + side]);
        }
        if !self.has_base() {
            let mut feet: Vec<Vec2> = Vec::new();
            for s in self.plate_feet() {
                let c = s.column_top().truncate();
                if !feet.iter().any(|f| f.distance(c) < 0.05) {
                    feet.push(c);
                }
            }
            for c in feet {
                closed(&circle(c, self.base_diameter / 2.0));
            }
        }
        out
    }

    /// Lowest point of the supports relative to the object, for checks.
    pub fn plate_feet(&self) -> impl Iterator<Item = &Support> {
        self.supports.iter().filter(|s| s.foot == Foot::Plate)
    }
}

/// A drain hole in a hollow model. Point and direction are in the object's own coordinates
/// (before its transform), so the hole moves and turns with the object.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct DrainHole {
    /// Where the hole starts on the surface.
    pub point: Vec3,
    /// Into the model.
    pub dir: Vec3,
    pub diameter: f32,
    pub depth: f32,
    /// Placed by "Auto holes" (replaced the next time it runs; holes placed by hand stay).
    #[serde(default)]
    pub auto: bool,
}

/// Longest bar of the lattice between neighbours, mm. Longer bars only join groups of feet
/// that stand further apart.
pub const LATTICE_REACH: f32 = 12.0;

/// Bars of the lattice base: every foot to its nearest neighbours, so the feet become one
/// piece. Bars are at most `reach` long, except the few that join groups standing further
/// apart.
pub fn lattice_bars(feet: &[Vec2], reach: f32) -> Vec<[Vec2; 2]> {
    let n = feet.len();
    if n < 2 {
        return Vec::new();
    }
    // Pairs within reach, found through a grid so big sets stay quick.
    let cell = reach.max(1e-3);
    let mut cells: std::collections::HashMap<(i32, i32), Vec<usize>> = Default::default();
    let mut pairs: Vec<(f32, usize, usize)> = Vec::new();
    for (i, p) in feet.iter().enumerate() {
        let (cx, cy) = ((p.x / cell).floor() as i32, (p.y / cell).floor() as i32);
        for dx in -1..=1 {
            for dy in -1..=1 {
                for &j in cells.get(&(cx + dx, cy + dy)).into_iter().flatten() {
                    let d = p.distance(feet[j]);
                    if d <= reach {
                        pairs.push((d, j, i));
                    }
                }
            }
        }
        cells.entry((cx, cy)).or_default().push(i);
    }
    // Shortest first; a fixed order, so the same feet always give the same lattice.
    pairs.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)).then(a.2.cmp(&b.2)));
    let mut parent: Vec<usize> = (0..n).collect();
    fn find(p: &mut [usize], mut x: usize) -> usize {
        while p[x] != x {
            p[x] = p[p[x]];
            x = p[x];
        }
        x
    }
    let mut degree = vec![0u8; n];
    let mut chosen: std::collections::BTreeSet<(usize, usize)> = Default::default();
    let tie = |parent: &mut [usize],
               degree: &mut [u8],
               chosen: &mut std::collections::BTreeSet<(usize, usize)>,
               i: usize,
               j: usize| {
        let (a, b) = (find(parent, i), find(parent, j));
        if a != b {
            parent[a] = b;
        }
        chosen.insert((i.min(j), i.max(j)));
        degree[i] += 1;
        degree[j] += 1;
    };
    // 1. The spanning tree: the base must be one piece.
    for &(_, i, j) in &pairs {
        if find(&mut parent, i) != find(&mut parent, j) {
            tie(&mut parent, &mut degree, &mut chosen, i, j);
        }
    }
    // 2. Groups further apart than `reach`: join each pair of groups by its closest feet.
    if (1..n).any(|i| find(&mut parent, i) != find(&mut parent, 0)) {
        let group: Vec<usize> = (0..n).map(|i| find(&mut parent, i)).collect();
        let mut closest: std::collections::BTreeMap<(usize, usize), (f32, usize, usize)> =
            Default::default();
        for i in 0..n {
            for j in i + 1..n {
                let (a, b) = (group[i].min(group[j]), group[i].max(group[j]));
                if a == b {
                    continue;
                }
                let d = feet[i].distance(feet[j]);
                if closest.get(&(a, b)).is_none_or(|(best, _, _)| d < *best) {
                    closest.insert((a, b), (d, i, j));
                }
            }
        }
        let mut links: Vec<(f32, usize, usize)> = closest.into_values().collect();
        links.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)).then(a.2.cmp(&b.2)));
        for (_, i, j) in links {
            if find(&mut parent, i) != find(&mut parent, j) {
                tie(&mut parent, &mut degree, &mut chosen, i, j);
            }
        }
    }
    // 3. Short bars that close the net, so it does not bend.
    for &(_, i, j) in &pairs {
        if (degree[i] < 3 || degree[j] < 3) && chosen.insert((i.min(j), i.max(j))) {
            degree[i] += 1;
            degree[j] += 1;
        }
    }
    chosen
        .into_iter()
        .map(|(i, j)| [feet[i], feet[j]])
        .collect()
}

/// Convex hull, counter-clockwise (Andrew's monotone chain).
pub fn convex_hull(mut pts: Vec<Vec2>) -> Vec<Vec2> {
    pts.sort_by(|a, b| a.x.total_cmp(&b.x).then(a.y.total_cmp(&b.y)));
    pts.dedup();
    if pts.len() < 3 {
        return pts;
    }
    let cross = |o: Vec2, a: Vec2, b: Vec2| (a - o).perp_dot(b - o);
    let mut lower: Vec<Vec2> = Vec::new();
    for &p in &pts {
        while lower.len() >= 2 && cross(lower[lower.len() - 2], lower[lower.len() - 1], p) <= 0.0 {
            lower.pop();
        }
        lower.push(p);
    }
    let mut upper: Vec<Vec2> = Vec::new();
    for &p in pts.iter().rev() {
        while upper.len() >= 2 && cross(upper[upper.len() - 2], upper[upper.len() - 1], p) <= 0.0 {
            upper.pop();
        }
        upper.push(p);
    }
    lower.pop();
    upper.pop();
    lower.extend(upper);
    lower
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_lattice_base_is_one_piece() {
        // Two groups of feet far apart and a stray one.
        let mut feet = Vec::new();
        for i in 0..4 {
            for j in 0..3 {
                feet.push(Vec2::new(i as f32 * 3.0, j as f32 * 3.0));
                feet.push(Vec2::new(60.0 + i as f32 * 3.0, j as f32 * 3.0));
            }
        }
        feet.push(Vec2::new(30.0, 40.0));
        let bars = lattice_bars(&feet, LATTICE_REACH);
        // Joined: walk the bars from the first foot and reach every foot.
        let mut seen = vec![false; feet.len()];
        let mut stack = vec![0];
        while let Some(i) = stack.pop() {
            if std::mem::replace(&mut seen[i], true) {
                continue;
            }
            for [a, b] in &bars {
                for (x, y) in [(a, b), (b, a)] {
                    if *x == feet[i] {
                        stack.push(feet.iter().position(|f| f == y).unwrap());
                    }
                }
            }
        }
        assert!(seen.iter().all(|s| *s));
        // A net, not just a chain: more bars than a tree.
        assert!(bars.len() > feet.len());
        // Bars between neighbours are short; only the ones that join the groups are long.
        let long = bars
            .iter()
            .filter(|[a, b]| a.distance(*b) > LATTICE_REACH + 1e-3)
            .count();
        assert!(long <= 2, "{long} long bars");
        // The same feet, the same lattice.
        assert_eq!(lattice_bars(&feet, LATTICE_REACH), bars);
    }

    #[test]
    fn hull_is_ccw_and_round_trips_as_json() {
        let h = convex_hull(vec![
            Vec2::new(0.0, 0.0),
            Vec2::new(2.0, 0.0),
            Vec2::new(1.0, 1.0),
            Vec2::new(2.0, 2.0),
            Vec2::new(0.0, 2.0),
        ]);
        assert_eq!(h.len(), 4);
        let area: f32 = (0..h.len())
            .map(|i| h[i].perp_dot(h[(i + 1) % h.len()]))
            .sum::<f32>()
            / 2.0;
        assert!((area - 4.0).abs() < 1e-5);
        let mut set = SupportSet::default();
        let id = set.push(Support {
            id: 0,
            tip: Vec3::new(0.0, 0.0, 5.0),
            normal: -Vec3::Z,
            joint: Vec3::new(0.0, 0.0, 3.0),
            knee: None,
            foot: Foot::Plate,
            tip_diameter: 0.3,
            diameter: 1.0,
            manual: false,
        });
        let other = set.push(Support {
            id: 0,
            tip: Vec3::new(6.0, 0.0, 5.0),
            normal: -Vec3::Z,
            joint: Vec3::new(6.0, 0.0, 3.0),
            knee: None,
            foot: Foot::Plate,
            tip_diameter: 0.3,
            diameter: 1.0,
            manual: false,
        });
        set.rebuild_raft(true, 2.0);
        assert!(set.raft.len() >= 8);
        // The outline of the base seen from below: the raft, the bars of the lattice.
        assert_eq!(set.base_outline().len(), set.raft.len());
        set.rebuild_base(Some(BaseKind::Pads), 2.0);
        assert_eq!(set.base_outline().len(), 4, "one bar, four sides");
        // Small feet on the plate and a bar between them.
        assert!(set.raft.is_empty() && set.pads.is_empty() && set.bars.len() == 1);
        assert!(set.has_base() && set.raft_top() == 0.0);
        set.rebuild_raft(true, 2.0);
        assert_eq!(set.bars.len(), 1, "the kind of base stays");
        // Without a base the outline is the feet themselves.
        set.raft.clear();
        set.bars.clear();
        assert_eq!(set.base_outline().len(), 32, "two feet, sixteen sides each");
        let json = serde_json::to_string(&set).unwrap();
        let back: SupportSet = serde_json::from_str(&json).unwrap();
        assert_eq!(back, set);
        assert_eq!(set.remove(&[id, other]), 2);
    }
}
