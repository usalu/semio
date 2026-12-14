//! 🔗️ The shared pre-pass of a conforming mesh: every region boundary is cut at every vertex that lies on it (T-junctions, anchors, crossings), then deduplicated, so an edge two regions share is ONE piece that is discretised and recovered once and both regions mesh against the same vertices.

use super::*;
use std::collections::{HashMap, HashSet};

/// 🧩️ One maximal boundary piece between two shared vertices, `a` before `b` in lexicographic order: the regions whose loops carry it (`boundary`, a region twice when both its sides do) and the regions whose closure contains it (`closure`, the ones whose size fields bound its discretisation).
#[derive(Clone, Debug)]
pub(super) struct Piece {
    pub(super) a: [f64; 2],
    pub(super) b: [f64; 2],
    pub(super) boundary: Vec<u32>,
    pub(super) closure: Vec<u32>,
}

/// 🧲️ Vertices merged within a tolerance: a point within `tol` of a registered one is that one.
struct Registry {
    tol: f64,
    points: Vec<[f64; 2]>,
    cells: HashMap<(i64, i64), Vec<u32>>,
}

impl Registry {
    fn new(tol: f64) -> Self {
        Self { tol, points: Vec::new(), cells: HashMap::new() }
    }

    fn cell(&self, p: [f64; 2]) -> (i64, i64) {
        ((p[0] / self.tol).floor() as i64, (p[1] / self.tol).floor() as i64)
    }

    fn register(&mut self, p: [f64; 2]) -> u32 {
        let (cx, cy) = self.cell(p);
        for dx in -1..=1 {
            for dy in -1..=1 {
                if let Some(found) = self.cells.get(&(cx + dx, cy + dy)).and_then(|ids| ids.iter().copied().find(|&id| distance(self.points[id as usize], p) <= self.tol)) {
                    return found;
                }
            }
        }
        self.points.push(p);
        let id = (self.points.len() - 1) as u32;
        self.cells.entry((cx, cy)).or_default().push(id);
        id
    }
}

#[derive(Clone, Copy)]
struct Edge {
    a: u32,
    b: u32,
    region: u32,
}

fn lexicographic(a: [f64; 2], b: [f64; 2]) -> bool {
    a[0].total_cmp(&b[0]).then(a[1].total_cmp(&b[1])).is_le()
}

/// ✂️ The proper crossings (both segments cut strictly inside) between edges of different regions: collinear overlaps and touching ends are the vertex cuts' business.
fn crossings(edges: &[Edge], points: &[[f64; 2]], bounds: ([f64; 2], [f64; 2])) -> Vec<[f64; 2]> {
    let side = ((edges.len() as f64).sqrt().ceil() as usize).clamp(1, 256);
    let (low, span) = (bounds.0, (bounds.1[0] - bounds.0[0]).max(bounds.1[1] - bounds.0[1]).max(f64::MIN_POSITIVE));
    let cell = |value: f64, axis: usize| (((value - low[axis]) / span * side as f64).floor() as isize).clamp(0, side as isize - 1) as usize;
    let mut grid: HashMap<(usize, usize), Vec<u32>> = HashMap::new();
    for (index, edge) in edges.iter().enumerate() {
        let (p, q) = (points[edge.a as usize], points[edge.b as usize]);
        for x in cell(p[0].min(q[0]), 0)..=cell(p[0].max(q[0]), 0) {
            for y in cell(p[1].min(q[1]), 1)..=cell(p[1].max(q[1]), 1) {
                grid.entry((x, y)).or_default().push(index as u32);
            }
        }
    }
    let mut tested = HashSet::new();
    let mut found = Vec::new();
    for members in grid.values() {
        for (position, &i) in members.iter().enumerate() {
            for &j in &members[position + 1..] {
                let (low_index, high_index) = (i.min(j), i.max(j));
                let (e, f) = (edges[low_index as usize], edges[high_index as usize]);
                if e.region == f.region || !tested.insert((low_index, high_index)) {
                    continue;
                }
                let (p, q, r, s) = (points[e.a as usize], points[e.b as usize], points[f.a as usize], points[f.b as usize]);
                let (o1, o2, o3, o4) = (orient2d(p, q, r), orient2d(p, q, s), orient2d(r, s, p), orient2d(r, s, q));
                if o1 * o2 < 0.0 && o3 * o4 < 0.0 {
                    let (d1, d2) = ([q[0] - p[0], q[1] - p[1]], [s[0] - r[0], s[1] - r[1]]);
                    let t = ((r[0] - p[0]) * d2[1] - (r[1] - p[1]) * d2[0]) / (d1[0] * d2[1] - d1[1] * d2[0]);
                    found.push([p[0] + d1[0] * t, p[1] + d1[1] * t]);
                }
            }
        }
    }
    found.sort_by(|a, b| a[0].total_cmp(&b[0]).then(a[1].total_cmp(&b[1])));
    found
}

/// 🧱️ The loops of every region cut into shared pieces. `forced` points (anchors, loads, supports) that lie on a boundary cut it too, and a vertex of one region that lies on the edge of another (a T-junction) cuts that edge, so the two meet in a vertex both can use. `tol` merges vertices; `inside` tells whether a point lies in or on region `r` (the closure test).
pub(super) fn arrange(loops: &[Vec<Vec<[f64; 2]>>], forced: &[[f64; 2]], tol: f64, inside: impl Fn(usize, [f64; 2]) -> bool) -> Vec<Piece> {
    let mut registry = Registry::new(tol);
    let mut edges = Vec::new();
    for (region, region_loops) in loops.iter().enumerate() {
        for polygon in region_loops {
            let ids: Vec<u32> = polygon.iter().map(|&p| registry.register(p)).collect();
            for i in 0..ids.len() {
                let (a, b) = (ids[i], ids[(i + 1) % ids.len()]);
                if a != b {
                    edges.push(Edge { a, b, region: region as u32 });
                }
            }
        }
    }
    for &p in forced {
        registry.register(p);
    }
    let bounds = registry.points.iter().fold(([f64::INFINITY; 2], [f64::NEG_INFINITY; 2]), |(low, high), p| ([low[0].min(p[0]), low[1].min(p[1])], [high[0].max(p[0]), high[1].max(p[1])]));
    for point in crossings(&edges, &registry.points, bounds) {
        registry.register(point);
    }
    let mut by_x: Vec<u32> = (0..registry.points.len() as u32).collect();
    by_x.sort_by(|&a, &b| registry.points[a as usize][0].total_cmp(&registry.points[b as usize][0]));
    let mut cut = Vec::with_capacity(edges.len());
    for edge in &edges {
        let (p, q) = (registry.points[edge.a as usize], registry.points[edge.b as usize]);
        let (low, high) = (p[0].min(q[0]) - tol, p[0].max(q[0]) + tol);
        let from = by_x.partition_point(|&id| registry.points[id as usize][0] < low);
        let length2 = (q[0] - p[0]).powi(2) + (q[1] - p[1]).powi(2);
        let mut on: Vec<(f64, u32)> = by_x[from..]
            .iter()
            .take_while(|&&id| registry.points[id as usize][0] <= high)
            .filter(|&&id| id != edge.a && id != edge.b && segment_distance(registry.points[id as usize], p, q) <= tol)
            .map(|&id| {
                let v = registry.points[id as usize];
                ((((v[0] - p[0]) * (q[0] - p[0]) + (v[1] - p[1]) * (q[1] - p[1])) / length2), id)
            })
            .collect();
        on.sort_by(|x, y| x.0.total_cmp(&y.0));
        let mut previous = edge.a;
        for next in on.into_iter().map(|(_, id)| id).chain(std::iter::once(edge.b)) {
            if next != previous {
                cut.push(Edge { a: previous, b: next, region: edge.region });
                previous = next;
            }
        }
    }
    let mut index: HashMap<(u32, u32), usize> = HashMap::new();
    let mut pieces: Vec<Piece> = Vec::new();
    for edge in cut {
        let key = (edge.a.min(edge.b), edge.a.max(edge.b));
        let slot = *index.entry(key).or_insert_with(|| {
            let (p, q) = (registry.points[edge.a as usize], registry.points[edge.b as usize]);
            let (a, b) = if lexicographic(p, q) { (p, q) } else { (q, p) };
            pieces.push(Piece { a, b, boundary: Vec::new(), closure: Vec::new() });
            pieces.len() - 1
        });
        pieces[slot].boundary.push(edge.region);
    }
    for piece in &mut pieces {
        piece.boundary.sort_unstable();
        let middle = [(piece.a[0] + piece.b[0]) * 0.5, (piece.a[1] + piece.b[1]) * 0.5];
        piece.closure = (0..loops.len() as u32).filter(|&region| piece.boundary.contains(&region) || inside(region as usize, middle)).collect();
    }
    pieces
}
