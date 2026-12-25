//! 🌑️ Ground shadows: prisms and triangle meshes are cast along the sun onto a horizontal plane and united into disjoint trapezoids.
//!
//! Every cast face is a polygon wound counter-clockwise (holes clockwise), so the union is the region of positive winding number. It is found by cutting the
//! plane into vertical slabs at every vertex and crossing; dropping the job cancels it.

use super::{sky_vector, SunPosition};

/// 📐️ Below this apparent altitude the sun casts no ground shadow: it would be longer than 57 times the height.
pub const MIN_ALTITUDE: f64 = 1.0;
/// 📏️ Lengths below this, in metres, are no length.
const EPS: f64 = 1e-9;

//#region 🔖️Values
/// 🧱️ An extruded footprint: the first ring is the outline, further rings are holes; `base` and `top` are world heights.
#[derive(Clone, Debug, PartialEq)]
pub struct Prism {
    pub rings: Vec<Vec<[f64; 2]>>,
    pub base: f64,
    pub top: f64,
}

/// 🔷️ A shadow piece with two vertical sides, counter-clockwise from the lower left corner.
pub type Trapezoid = [[f64; 2]; 4];

#[derive(Clone, Copy, Debug)]
struct Edge {
    from: [f64; 2],
    to: [f64; 2],
    winding: i32,
}

impl Edge {
    fn at(&self, x: f64) -> f64 {
        self.from[1] + (self.to[1] - self.from[1]) * (x - self.from[0]) / (self.to[0] - self.from[0])
    }
}

#[derive(Clone, Copy, Debug)]
struct Open {
    lower: usize,
    upper: usize,
    start: f64,
    end: f64,
}
//#endregion 🔖️Values

//#region 🔖️Casting
/// ☀️ Collects the faces cast onto the plane `z = ground` for one sun.
#[derive(Clone, Debug)]
pub struct Casting {
    sun: [f64; 3],
    ground: f64,
    edges: Vec<Edge>,
}

impl Casting {
    /// 🆕️ None while the sun is too low to cast.
    pub fn new(sun: &SunPosition, true_north: f64, ground: f64) -> Option<Self> {
        (sun.apparent_altitude >= MIN_ALTITUDE && ground.is_finite()).then(|| Self { sun: sky_vector(sun.azimuth, sun.apparent_altitude, true_north), ground, edges: Vec::new() })
    }

    /// 📍️ Where the shadow of a world point falls.
    pub fn cast(&self, point: [f64; 3]) -> [f64; 2] {
        let height = (point[2] - self.ground) / self.sun[2];
        [point[0] - height * self.sun[0], point[1] - height * self.sun[1]]
    }

    /// 🧱️ Adds the shadow of a prism: both caps and every side.
    pub fn add_prism(&mut self, prism: &Prism) {
        let (base, top) = (prism.base.max(self.ground), prism.top);
        if top <= base {
            return;
        }
        for (index, ring) in prism.rings.iter().enumerate().filter(|(_, ring)| ring.len() > 2) {
            let mut ring = ring.clone();
            if (signed_area(&ring) < 0.0) == (index == 0) {
                ring.reverse();
            }
            for z in [base, top] {
                let cap: Vec<[f64; 2]> = ring.iter().map(|p| self.cast([p[0], p[1], z])).collect();
                self.add_ring(&cap);
            }
            for (from, to) in ring.iter().zip(ring.iter().cycle().skip(1)) {
                let side = [self.cast([from[0], from[1], base]), self.cast([to[0], to[1], base]), self.cast([to[0], to[1], top]), self.cast([from[0], from[1], top])];
                self.add_face(side.to_vec());
            }
        }
    }

    /// 🔺️ Adds the shadow of a closed triangle mesh (world coordinates, outward counter-clockwise): the triangles that face the sun, cut at the ground.
    pub fn add_mesh(&mut self, positions: &[f64], indices: &[u32]) {
        for triangle in indices.chunks_exact(3) {
            let corner = |index: u32| positions.get(index as usize * 3..index as usize * 3 + 3).map(|p| [p[0], p[1], p[2]]);
            let (Some(a), Some(b), Some(c)) = (corner(triangle[0]), corner(triangle[1]), corner(triangle[2])) else { continue };
            let (u, v) = ([b[0] - a[0], b[1] - a[1], b[2] - a[2]], [c[0] - a[0], c[1] - a[1], c[2] - a[2]]);
            let normal = [u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2], u[0] * v[1] - u[1] * v[0]];
            if normal[0] * self.sun[0] + normal[1] * self.sun[1] + normal[2] * self.sun[2] <= 0.0 {
                continue;
            }
            let corners = [a, b, c];
            let mut face = Vec::with_capacity(4);
            for (from, to) in corners.iter().zip(corners.iter().cycle().skip(1)) {
                let (above, next) = (from[2] - self.ground, to[2] - self.ground);
                if above >= 0.0 {
                    face.push(self.cast(*from));
                }
                if (above >= 0.0) != (next >= 0.0) {
                    let share = above / (above - next);
                    face.push(self.cast([from[0] + share * (to[0] - from[0]), from[1] + share * (to[1] - from[1]), self.ground]));
                }
            }
            self.add_face(face);
        }
    }

    fn add_face(&mut self, mut face: Vec<[f64; 2]>) {
        let area = signed_area(&face);
        if area.abs() > EPS {
            if area < 0.0 {
                face.reverse();
            }
            self.add_ring(&face);
        }
    }

    fn add_ring(&mut self, ring: &[[f64; 2]]) {
        for (from, to) in ring.iter().zip(ring.iter().cycle().skip(1)) {
            if (to[0] - from[0]).abs() > EPS {
                let (from, to, winding) = if to[0] > from[0] { (*from, *to, 1) } else { (*to, *from, -1) };
                self.edges.push(Edge { from, to, winding });
            }
        }
    }

    /// 🧮️ The job that unites everything added.
    pub fn union(mut self) -> UnionJob {
        self.edges.sort_by(|a, b| a.from[0].total_cmp(&b.from[0]));
        let cuts = self.edges.iter().flat_map(|edge| [edge.from[0], edge.to[0]]).collect();
        UnionJob { edges: self.edges, cuts, phase: Phase::Cross { first: 0, second: 1 }, next: 0, active: Vec::new(), open: Vec::new() }
    }
}

fn signed_area(ring: &[[f64; 2]]) -> f64 {
    ring.iter().zip(ring.iter().cycle().skip(1)).map(|(a, b)| a[0] * b[1] - b[0] * a[1]).sum::<f64>() / 2.0
}

/// 📏️ The area of a shadow piece.
pub fn area(piece: &Trapezoid) -> f64 {
    signed_area(piece)
}
//#endregion 🔖️Casting

//#region 🔖️Union
#[derive(Clone, Copy, Debug)]
enum Phase {
    Cross { first: usize, second: usize },
    Sweep { slab: usize },
    Done,
}

/// 🚶️ Unites the cast faces in small steps: first the crossings, then slab after slab from left to right.
#[derive(Clone, Debug)]
pub struct UnionJob {
    edges: Vec<Edge>,
    cuts: Vec<f64>,
    phase: Phase,
    next: usize,
    active: Vec<usize>,
    open: Vec<Open>,
}

impl UnionJob {
    /// 📊️ The share of work finished, from 0 to 1; crossings and slabs count half each.
    pub fn progress(&self) -> f64 {
        let share = |done: usize, total: usize| done as f64 / total.max(1) as f64;
        match self.phase {
            Phase::Cross { first, .. } => 0.5 * share(first, self.edges.len()),
            Phase::Sweep { slab } => 0.5 + 0.5 * share(slab, self.cuts.len()),
            Phase::Done => 1.0,
        }
    }

    /// 👣️ Spends about `budget` edge visits, appends the pieces that are complete and returns whether work remains. Pieces never overlap.
    pub fn step(&mut self, budget: usize, out: &mut Vec<Trapezoid>) -> bool {
        let mut work = 0;
        while work < budget.max(1) {
            match self.phase {
                Phase::Cross { first, second } => {
                    work += 1;
                    self.cross(first, second);
                }
                Phase::Sweep { slab } => work += self.sweep(slab, out),
                Phase::Done => return false,
            }
        }
        !matches!(self.phase, Phase::Done)
    }

    fn cross(&mut self, first: usize, second: usize) {
        if first >= self.edges.len() {
            self.cuts.sort_by(f64::total_cmp);
            self.cuts.dedup_by(|a, b| (*a - *b).abs() <= EPS);
            self.phase = Phase::Sweep { slab: 0 };
            return;
        }
        let a = self.edges[first];
        let Some(b) = self.edges.get(second).copied().filter(|b| b.from[0] < a.to[0]) else {
            self.phase = Phase::Cross { first: first + 1, second: first + 2 };
            return;
        };
        let (start, end) = (b.from[0], a.to[0].min(b.to[0]));
        let (left, right) = (a.at(start) - b.at(start), a.at(end) - b.at(end));
        if (left > EPS && right < -EPS) || (left < -EPS && right > EPS) {
            self.cuts.push(start + (end - start) * left / (left - right));
        }
        self.phase = Phase::Cross { first, second: second + 1 };
    }

    fn sweep(&mut self, slab: usize, out: &mut Vec<Trapezoid>) -> usize {
        let Some((&start, &end)) = self.cuts.get(slab).zip(self.cuts.get(slab + 1)) else {
            for piece in std::mem::take(&mut self.open) {
                out.push(self.piece(piece));
            }
            self.phase = Phase::Done;
            return 1;
        };
        let middle = (start + end) / 2.0;
        while self.edges.get(self.next).is_some_and(|edge| edge.from[0] < middle) {
            self.active.push(self.next);
            self.next += 1;
        }
        self.active.retain(|&index| self.edges[index].to[0] > middle);
        self.active.sort_by(|&a, &b| self.edges[a].at(middle).total_cmp(&self.edges[b].at(middle)).then(self.edges[b].winding.cmp(&self.edges[a].winding)));
        let mut spans: Vec<(usize, usize)> = Vec::new();
        let (mut winding, mut lower) = (0, 0);
        for &index in &self.active {
            let before = winding;
            winding += self.edges[index].winding;
            if before <= 0 && winding > 0 {
                lower = index;
            } else if before > 0 && winding <= 0 && self.edges[index].at(middle) - self.edges[lower].at(middle) > EPS {
                match spans.last_mut() {
                    Some(last) if self.edges[lower].at(middle) - self.edges[last.1].at(middle) <= EPS => last.1 = index,
                    _ => spans.push((lower, index)),
                }
            }
        }
        let mut kept = Vec::with_capacity(spans.len());
        for piece in std::mem::take(&mut self.open) {
            match spans.iter().position(|&(low, high)| low == piece.lower && high == piece.upper) {
                Some(found) => {
                    spans.swap_remove(found);
                    kept.push(Open { end, ..piece });
                }
                None => out.push(self.piece(piece)),
            }
        }
        kept.extend(spans.into_iter().map(|(lower, upper)| Open { lower, upper, start, end }));
        self.open = kept;
        self.phase = Phase::Sweep { slab: slab + 1 };
        1 + self.active.len()
    }

    fn piece(&self, open: Open) -> Trapezoid {
        let (low, high) = (&self.edges[open.lower], &self.edges[open.upper]);
        [[open.start, low.at(open.start)], [open.end, low.at(open.end)], [open.end, high.at(open.end)], [open.start, high.at(open.start)]]
    }
}
//#endregion 🔖️Union
