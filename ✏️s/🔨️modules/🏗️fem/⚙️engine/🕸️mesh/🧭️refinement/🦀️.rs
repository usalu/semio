//! 🧭️ Adjacency-based constrained Delaunay triangulation (split and flip insertion over robust predicates) and Ruppert/Chew refinement driven by a size field.

use super::*;
use std::collections::{BinaryHeap, HashSet};

const NONE: u32 = u32::MAX;
const SIZE_FACTOR: f64 = 1.0;

#[derive(Clone, Copy, Debug)]
struct Tri {
    v: [u32; 3],
    nb: [u32; 3],
    con: [bool; 3],
    inside: bool,
    generation: u32,
}

#[derive(Clone, Copy, Debug)]
pub(super) enum Located {
    Face(u32),
    Edge(u32, usize),
    Vertex(u32, usize),
    Blocked(u32, usize),
}

fn distance2(a: [f64; 2], b: [f64; 2]) -> f64 {
    (a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2)
}

fn encroaches(p: [f64; 2], a: [f64; 2], b: [f64; 2]) -> bool {
    (a[0] - p[0]) * (b[0] - p[0]) + (a[1] - p[1]) * (b[1] - p[1]) < 0.0
}

fn pair(a: u32, b: u32) -> (u32, u32) {
    if a < b { (a, b) } else { (b, a) }
}

/// 🧭️ Triangles with neighbour links and per-edge constraint flags; edge `i` of a triangle is the one opposite its vertex `i`. Vertices 0 to 2 are the enclosing super triangle.
pub(super) struct Cdt {
    pub(super) points: Vec<[f64; 2]>,
    tris: Vec<Tri>,
    vertex_tri: Vec<u32>,
    pub(super) last: u32,
    pub(super) inside_count: usize,
    touched: Vec<u32>,
}

impl Cdt {
    pub(super) fn new(center: [f64; 2], span: f64) -> Self {
        let s = span.max(f64::MIN_POSITIVE) * 1e4;
        let points = vec![[center[0] - 4.0 * s, center[1] - 2.0 * s], [center[0] + 4.0 * s, center[1] - 2.0 * s], [center[0], center[1] + 4.0 * s]];
        let tri = Tri { v: [0, 1, 2], nb: [NONE; 3], con: [false; 3], inside: false, generation: 0 };
        Self { points, tris: vec![tri], vertex_tri: vec![0; 3], last: 0, inside_count: 0, touched: Vec::new() }
    }

    fn orient(&self, a: u32, b: u32, c: u32) -> f64 {
        orient2d(self.points[a as usize], self.points[b as usize], self.points[c as usize])
    }

    fn corners(&self, t: u32) -> [[f64; 2]; 3] {
        self.tris[t as usize].v.map(|v| self.points[v as usize])
    }

    fn alloc(&mut self, tri: Tri) -> u32 {
        self.tris.push(tri);
        (self.tris.len() - 1) as u32
    }

    fn put(&mut self, t: u32, tri: Tri) {
        let generation = self.tris[t as usize].generation.wrapping_add(1);
        self.tris[t as usize] = Tri { generation, ..tri };
        self.touch(t);
    }

    fn touch(&mut self, t: u32) {
        for v in self.tris[t as usize].v {
            self.vertex_tri[v as usize] = t;
        }
        self.touched.push(t);
        self.last = t;
    }

    fn relink(&mut self, n: u32, p: u32, q: u32, new: u32) {
        if n == NONE {
            return;
        }
        let tri = &mut self.tris[n as usize];
        for j in 0..3 {
            let (x, y) = (tri.v[(j + 1) % 3], tri.v[(j + 2) % 3]);
            if (x == p && y == q) || (x == q && y == p) {
                tri.nb[j] = new;
                return;
            }
        }
    }

    fn slot_of(&self, u: u32, t: u32) -> usize {
        self.tris[u as usize].nb.iter().position(|&n| n == t).expect("neighbour links are symmetric")
    }

    pub(super) fn add_vertex(&mut self, p: [f64; 2]) -> u32 {
        self.points.push(p);
        self.vertex_tri.push(NONE);
        (self.points.len() - 1) as u32
    }

    pub(super) fn begin_operation(&mut self) {
        self.touched.clear();
    }

    pub(super) fn touched(&mut self) -> Vec<u32> {
        let mut list: Vec<u32> = self.touched.clone();
        list.sort_unstable();
        list.dedup();
        list
    }

    fn split_face(&mut self, t: u32, p: u32) -> Vec<(u32, usize)> {
        let tri = self.tris[t as usize];
        let [a, b, c] = tri.v;
        let (t1, t2) = (self.alloc(tri), self.alloc(tri));
        self.put(t, Tri { v: [a, b, p], nb: [t1, t2, tri.nb[2]], con: [false, false, tri.con[2]], ..tri });
        self.put(t1, Tri { v: [b, c, p], nb: [t2, t, tri.nb[0]], con: [false, false, tri.con[0]], ..tri });
        self.put(t2, Tri { v: [c, a, p], nb: [t, t1, tri.nb[1]], con: [false, false, tri.con[1]], ..tri });
        self.relink(tri.nb[0], b, c, t1);
        self.relink(tri.nb[1], c, a, t2);
        self.inside_count += 2 * usize::from(tri.inside);
        vec![(t, 2), (t1, 2), (t2, 2)]
    }

    fn split_edge(&mut self, t: u32, i: usize, p: u32, constrained: bool) -> Vec<(u32, usize)> {
        let tt = self.tris[t as usize];
        let u = tt.nb[i];
        let k = self.slot_of(u, t);
        let ut = self.tris[u as usize];
        let (c, a, b, d) = (tt.v[i], tt.v[(i + 1) % 3], tt.v[(i + 2) % 3], ut.v[k]);
        let (n_ca, con_ca, n_bc, con_bc) = (tt.nb[(i + 2) % 3], tt.con[(i + 2) % 3], tt.nb[(i + 1) % 3], tt.con[(i + 1) % 3]);
        let (n_ad, con_ad, n_db, con_db) = (ut.nb[(k + 1) % 3], ut.con[(k + 1) % 3], ut.nb[(k + 2) % 3], ut.con[(k + 2) % 3]);
        let (id_b, id_c) = (self.alloc(tt), self.alloc(ut));
        self.put(t, Tri { v: [c, a, p], nb: [id_c, id_b, n_ca], con: [constrained, false, con_ca], ..tt });
        self.put(id_b, Tri { v: [b, c, p], nb: [t, u, n_bc], con: [false, constrained, con_bc], ..tt });
        self.put(id_c, Tri { v: [a, d, p], nb: [u, t, n_ad], con: [false, constrained, con_ad], ..ut });
        self.put(u, Tri { v: [d, b, p], nb: [id_b, id_c, n_db], con: [constrained, false, con_db], ..ut });
        self.relink(n_bc, b, c, id_b);
        self.relink(n_ad, a, d, id_c);
        self.inside_count += usize::from(tt.inside) + usize::from(ut.inside);
        vec![(t, 2), (id_b, 2), (id_c, 2), (u, 2)]
    }

    fn flip(&mut self, t: u32, i: usize) {
        let u = self.tris[t as usize].nb[i];
        let k = self.slot_of(u, t);
        let (tt, ut) = (self.tris[t as usize], self.tris[u as usize]);
        let (c, a, b, d) = (tt.v[i], tt.v[(i + 1) % 3], tt.v[(i + 2) % 3], ut.v[k]);
        let (n_ca, con_ca, n_bc, con_bc) = (tt.nb[(i + 2) % 3], tt.con[(i + 2) % 3], tt.nb[(i + 1) % 3], tt.con[(i + 1) % 3]);
        let (n_ad, con_ad, n_db, con_db) = (ut.nb[(k + 1) % 3], ut.con[(k + 1) % 3], ut.nb[(k + 2) % 3], ut.con[(k + 2) % 3]);
        self.put(t, Tri { v: [c, a, d], nb: [n_ad, u, n_ca], con: [con_ad, false, con_ca], ..tt });
        self.put(u, Tri { v: [d, b, c], nb: [n_bc, t, n_db], con: [con_bc, false, con_db], ..ut });
        self.relink(n_ad, a, d, t);
        self.relink(n_bc, b, c, u);
    }

    fn legalize(&mut self, mut stack: Vec<(u32, usize)>, p: u32) {
        while let Some((t, i)) = stack.pop() {
            let tri = self.tris[t as usize];
            if tri.v[i] != p || tri.con[i] || tri.nb[i] == NONE {
                continue;
            }
            let u = tri.nb[i];
            let d = self.tris[u as usize].v[self.slot_of(u, t)];
            let [a, b, c] = self.corners(t);
            if incircle(a, b, c, self.points[d as usize]) > 0.0 && self.flip_is_convex(t, i) {
                self.flip(t, i);
                stack.push((t, 0));
                stack.push((u, 2));
            }
        }
    }

    fn flip_is_convex(&self, t: u32, i: usize) -> bool {
        let tt = self.tris[t as usize];
        let u = tt.nb[i];
        let d = self.tris[u as usize].v[self.slot_of(u, t)];
        let (c, a, b) = (tt.v[i], tt.v[(i + 1) % 3], tt.v[(i + 2) % 3]);
        self.orient(c, a, d) > 0.0 && self.orient(d, b, c) > 0.0
    }

    pub(super) fn locate(&self, p: [f64; 2], start: u32, stop_at_constraint: bool) -> Located {
        let mut t = if (start as usize) < self.tris.len() { start } else { self.last };
        let limit = 8 * self.tris.len() + 64;
        for step in 0..limit {
            let tri = &self.tris[t as usize];
            let mut zeros = [usize::MAX; 3];
            let mut zero_count = 0;
            let mut next = None;
            for k in 0..3 {
                let e = (k + step) % 3;
                let o = orient2d(self.points[tri.v[(e + 1) % 3] as usize], self.points[tri.v[(e + 2) % 3] as usize], p);
                if o < 0.0 {
                    if stop_at_constraint && tri.con[e] {
                        return Located::Blocked(t, e);
                    }
                    next = Some(tri.nb[e]);
                    break;
                }
                if o == 0.0 {
                    zeros[zero_count] = e;
                    zero_count += 1;
                }
            }
            match next {
                Some(NONE) => break,
                Some(n) => t = n,
                None => {
                    return match zero_count {
                        0 => Located::Face(t),
                        1 => Located::Edge(t, zeros[0]),
                        _ => Located::Vertex(t, 3 - zeros[0] - zeros[1]),
                    }
                }
            }
        }
        self.locate_exhaustive(p)
    }

    fn locate_exhaustive(&self, p: [f64; 2]) -> Located {
        for (index, tri) in self.tris.iter().enumerate() {
            let o: [f64; 3] = std::array::from_fn(|e| orient2d(self.points[tri.v[(e + 1) % 3] as usize], self.points[tri.v[(e + 2) % 3] as usize], p));
            if o.iter().all(|&x| x >= 0.0) {
                let zeros: Vec<usize> = (0..3).filter(|&e| o[e] == 0.0).collect();
                return match zeros.len() {
                    0 => Located::Face(index as u32),
                    1 => Located::Edge(index as u32, zeros[0]),
                    _ => Located::Vertex(index as u32, 3 - zeros[0] - zeros[1]),
                };
            }
        }
        Located::Face(self.last)
    }

    pub(super) fn insert(&mut self, p: [f64; 2], hint: u32) -> u32 {
        match self.locate(p, hint, false) {
            Located::Vertex(t, i) => self.tris[t as usize].v[i],
            Located::Face(t) | Located::Blocked(t, _) => {
                let id = self.add_vertex(p);
                let stack = self.split_face(t, id);
                self.legalize(stack, id);
                id
            }
            Located::Edge(t, i) => {
                let id = self.add_vertex(p);
                let constrained = self.tris[t as usize].con[i];
                let stack = self.split_edge(t, i, id, constrained);
                self.legalize(stack, id);
                id
            }
        }
    }

    pub(super) fn split_constrained(&mut self, t: u32, i: usize, p: [f64; 2]) -> u32 {
        let id = self.add_vertex(p);
        let stack = self.split_edge(t, i, id, true);
        self.legalize(stack, id);
        id
    }

    pub(super) fn find_edge(&self, a: u32, b: u32) -> Option<(u32, usize)> {
        let start = self.vertex_tri[a as usize];
        if start == NONE {
            return None;
        }
        let mut t = start;
        for _ in 0..self.tris.len() + 1 {
            let tri = &self.tris[t as usize];
            let ia = tri.v.iter().position(|&v| v == a)?;
            if tri.v[(ia + 1) % 3] == b {
                return Some((t, (ia + 2) % 3));
            }
            if tri.v[(ia + 2) % 3] == b {
                return Some((t, (ia + 1) % 3));
            }
            t = tri.nb[(ia + 1) % 3];
            if t == NONE || t == start {
                return None;
            }
        }
        None
    }

    pub(super) fn set_constrained(&mut self, t: u32, i: usize) {
        self.tris[t as usize].con[i] = true;
        let u = self.tris[t as usize].nb[i];
        if u != NONE {
            let slot = self.slot_of(u, t);
            self.tris[u as usize].con[slot] = true;
        }
    }

    fn edge_ends(&self, t: u32, i: usize) -> (u32, u32) {
        let v = self.tris[t as usize].v;
        (v[(i + 1) % 3], v[(i + 2) % 3])
    }

    pub(super) fn classify(&mut self) {
        let mut seen = vec![false; self.tris.len()];
        let mut stack = vec![self.vertex_tri[0]];
        seen[self.vertex_tri[0] as usize] = true;
        self.tris[self.vertex_tri[0] as usize].inside = false;
        while let Some(t) = stack.pop() {
            let tri = self.tris[t as usize];
            for e in 0..3 {
                let n = tri.nb[e];
                if n != NONE && !seen[n as usize] {
                    seen[n as usize] = true;
                    self.tris[n as usize].inside = tri.inside != tri.con[e];
                    stack.push(n);
                }
            }
        }
        self.inside_count = self.tris.iter().filter(|tri| tri.inside).count();
    }

    pub(super) fn constrained_edges(&self) -> Vec<(u32, u32)> {
        let mut edges = Vec::new();
        for (index, tri) in self.tris.iter().enumerate().filter(|(_, tri)| tri.inside) {
            for e in 0..3 {
                if tri.con[e] {
                    edges.push(self.edge_ends(index as u32, e));
                }
            }
        }
        edges
    }

    pub(super) fn inside_triangles(&self) -> Vec<[u32; 3]> {
        self.tris.iter().filter(|tri| tri.inside).map(|tri| tri.v).collect()
    }
}

/// 🎯️ The Ruppert refinement plan: sizes, the quality target as a squared circumradius-to-shortest-edge bound, budgets.
pub(super) struct RefinementPlan<'a> {
    pub(super) field: &'a SizeField,
    pub(super) target_angle_deg: f64,
    pub(super) min_size: f64,
    pub(super) max_elements: usize,
}

pub(super) struct Refinement<'a> {
    pub(super) cdt: Cdt,
    plan: RefinementPlan<'a>,
    bound2: f64,
    queue: Vec<(u32, u32)>,
    pending: HashSet<(u32, u32)>,
    heap: BinaryHeap<(u64, u32, u32)>,
    pub(super) truncated: bool,
}

impl<'a> Refinement<'a> {
    pub(super) fn new(cdt: Cdt, plan: RefinementPlan<'a>) -> Self {
        let sine = plan.target_angle_deg.to_radians().sin();
        let bound2 = if sine > 0.0 { 1.0 / (4.0 * sine * sine) } else { f64::INFINITY };
        Self { cdt, plan, bound2, queue: Vec::new(), pending: HashSet::new(), heap: BinaryHeap::new(), truncated: false }
    }

    fn floor(&self) -> f64 {
        self.plan.min_size * 0.5
    }

    fn enqueue(&mut self, a: u32, b: u32) -> bool {
        let key = pair(a, b);
        if self.pending.contains(&key) {
            return true;
        }
        if distance2(self.cdt.points[a as usize], self.cdt.points[b as usize]) < (2.0 * self.floor()).powi(2) {
            return false;
        }
        self.pending.insert(key);
        self.queue.push(key);
        true
    }

    fn check_edge(&mut self, t: u32, e: usize) {
        let (a, b) = self.cdt.edge_ends(t, e);
        let (pa, pb) = (self.cdt.points[a as usize], self.cdt.points[b as usize]);
        let tri = self.cdt.tris[t as usize];
        let sides = [(t, e), (tri.nb[e], if tri.nb[e] == NONE { 0 } else { self.cdt.slot_of(tri.nb[e], t) })];
        for (side, slot) in sides {
            if side != NONE && self.cdt.tris[side as usize].inside && encroaches(self.cdt.points[self.cdt.tris[side as usize].v[slot] as usize], pa, pb) {
                self.enqueue(a, b);
            }
        }
    }

    pub(super) fn scan_all(&mut self) {
        for t in 0..self.cdt.tris.len() as u32 {
            let tri = self.cdt.tris[t as usize];
            if tri.inside {
                for e in 0..3 {
                    if tri.con[e] {
                        self.check_edge(t, e);
                    }
                }
                self.push_if_bad(t);
            }
        }
    }

    fn badness(&self, t: u32) -> Option<f64> {
        let tri = self.cdt.tris[t as usize];
        if !tri.inside {
            return None;
        }
        let p = self.cdt.corners(t);
        let l2 = [distance2(p[1], p[2]), distance2(p[2], p[0]), distance2(p[0], p[1])];
        let shortest = (0..3).min_by(|&i, &j| l2[i].total_cmp(&l2[j]))?;
        let longest = (0..3).max_by(|&i, &j| l2[i].total_cmp(&l2[j]))?;
        let cross = (p[1][0] - p[0][0]) * (p[2][1] - p[0][1]) - (p[2][0] - p[0][0]) * (p[1][1] - p[0][1]);
        if l2[shortest].sqrt() < self.floor() || cross == 0.0 {
            return None;
        }
        let mut key: f64 = 0.0;
        let ratio2 = l2[0] * l2[1] * l2[2] / (4.0 * cross * cross * l2[shortest]);
        let at_corner = (0..3).filter(|&e| e != shortest).all(|e| tri.con[e]);
        if ratio2 > self.bound2 && !at_corner {
            key = key.max((ratio2 / self.bound2).sqrt());
        }
        let h = self.plan.field.at([(p[0][0] + p[1][0] + p[2][0]) / 3.0, (p[0][1] + p[1][1] + p[2][1]) / 3.0]) * SIZE_FACTOR;
        if l2[longest] > h * h {
            key = key.max(l2[longest].sqrt() / h);
        }
        (key > 0.0).then_some(key)
    }

    fn push_if_bad(&mut self, t: u32) {
        if let Some(key) = self.badness(t) {
            self.heap.push((key.to_bits(), t, self.cdt.tris[t as usize].generation));
        }
    }

    fn settle(&mut self) {
        for t in self.cdt.touched() {
            for e in 0..3 {
                if self.cdt.tris[t as usize].con[e] {
                    self.check_edge(t, e);
                }
            }
            self.push_if_bad(t);
        }
    }

    fn split_segment(&mut self, a: u32, b: u32) {
        self.pending.remove(&pair(a, b));
        let Some((t, i)) = self.cdt.find_edge(a, b) else { return };
        if !self.cdt.tris[t as usize].con[i] {
            return;
        }
        let (pa, pb) = (self.cdt.points[a as usize], self.cdt.points[b as usize]);
        self.cdt.begin_operation();
        self.cdt.split_constrained(t, i, [(pa[0] + pb[0]) * 0.5, (pa[1] + pb[1]) * 0.5]);
        self.settle();
    }

    fn cavity_encroachments(&self, p: [f64; 2], start: &[u32]) -> Vec<(u32, u32)> {
        let mut cavity: Vec<u32> = start.to_vec();
        let mut found = Vec::new();
        let mut cursor = 0;
        while cursor < cavity.len() {
            let t = cavity[cursor];
            cursor += 1;
            let tri = self.cdt.tris[t as usize];
            for e in 0..3 {
                let (a, b) = self.cdt.edge_ends(t, e);
                if tri.con[e] {
                    if encroaches(p, self.cdt.points[a as usize], self.cdt.points[b as usize]) {
                        found.push((a, b));
                    }
                } else if tri.nb[e] != NONE && !cavity.contains(&tri.nb[e]) {
                    let [qa, qb, qc] = self.cdt.corners(tri.nb[e]);
                    if incircle(qa, qb, qc, p) > 0.0 {
                        cavity.push(tri.nb[e]);
                    }
                }
            }
        }
        found
    }

    fn circumcenter(&self, t: u32) -> Option<[f64; 2]> {
        let [a, b, c] = self.cdt.corners(t);
        let (bx, by, cx, cy) = (b[0] - a[0], b[1] - a[1], c[0] - a[0], c[1] - a[1]);
        let d = 2.0 * (bx * cy - by * cx);
        let (b2, c2) = (bx * bx + by * by, cx * cx + cy * cy);
        let center = [a[0] + (cy * b2 - by * c2) / d, a[1] + (bx * c2 - cx * b2) / d];
        (center[0].is_finite() && center[1].is_finite()).then_some(center)
    }

    fn refine_triangle(&mut self, t: u32, key: u64) {
        let Some(center) = self.circumcenter(t) else { return };
        let generation = self.cdt.tris[t as usize].generation;
        let (anchor, start, blocked) = match self.cdt.locate(center, t, true) {
            Located::Blocked(at, e) => (at, Vec::new(), vec![self.cdt.edge_ends(at, e)]),
            Located::Vertex(..) => return,
            Located::Edge(at, e) if self.cdt.tris[at as usize].con[e] => (at, Vec::new(), vec![self.cdt.edge_ends(at, e)]),
            Located::Edge(at, e) => (at, vec![at, self.cdt.tris[at as usize].nb[e]], Vec::new()),
            Located::Face(at) => (at, vec![at], Vec::new()),
        };
        let encroached = if blocked.is_empty() { self.cavity_encroachments(center, &start) } else { blocked };
        if encroached.is_empty() {
            self.cdt.begin_operation();
            self.cdt.insert(center, anchor);
            self.settle();
            return;
        }
        let mut splittable = false;
        for (a, b) in encroached {
            splittable |= self.enqueue(a, b);
        }
        if splittable {
            self.heap.push((key, t, generation));
        }
    }

    pub(super) fn run(&mut self) {
        let cap = 64 * self.plan.max_elements + 100_000;
        for _ in 0..cap {
            if let Some((a, b)) = self.queue.pop() {
                if self.cdt.inside_count >= self.plan.max_elements {
                    self.truncated = true;
                    return;
                }
                self.split_segment(a, b);
                continue;
            }
            let Some((key, t, generation)) = self.heap.pop() else { return };
            let tri = self.cdt.tris[t as usize];
            if tri.generation != generation {
                continue;
            }
            if self.cdt.inside_count >= self.plan.max_elements {
                self.truncated = true;
                return;
            }
            self.refine_triangle(t, key);
        }
        self.truncated = true;
    }
}
