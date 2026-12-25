//! 🔺️ Triangulation and refinement: the constrained Bowyer-Watson triangulation with its edge recovery and geometric predicates and the adaptive interior refinement. See [`super`].

use super::*;

// #region ▲Triangulate
/// 📐 A CCW-oriented triangle referencing indices into a shared UV/position point array.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Tri {
    pub(super) a: usize,
    pub(super) b: usize,
    pub(super) c: usize,
}

/// 📐 Builds the outer/hole boundary rings into an unconstrained Bowyer–Watson Delaunay
/// triangulation of the whole point set, recovers every boundary/hole ring edge as an exact
/// triangulation edge via edge flips, then trims to the region inside the outer ring and outside
/// every hole ring — replacing the old ear-clip+fan-fallback+hole-bridging pipeline.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub(super) fn build_constrained_triangulation(uvs: &[(f64, f64)], outer: (usize, usize), holes: &[(usize, usize)]) -> Result<Vec<Tri>, KernelError> {
    if outer.1 - outer.0 < 3 {
        return Err(KernelError::Operation("degenerate outer loop".to_string()));
    }
    let mut tris = bowyer_watson(uvs);
    let mut constraints: Vec<(usize, usize)> = Vec::new();
    push_ring_constraints(&mut constraints, outer.0, outer.1);
    for &(s, e) in holes {
        push_ring_constraints(&mut constraints, s, e);
    }
    for &(i, j) in &constraints {
        recover_edge(uvs, &mut tris, i, j);
    }
    let outer_poly: Vec<(f64, f64)> = uvs[outer.0..outer.1].to_vec();
    let hole_polys: Vec<Vec<(f64, f64)>> = holes.iter().map(|&(s, e)| uvs[s..e].to_vec()).collect();
    tris.retain(|t| {
        let c = centroid3(uvs[t.a], uvs[t.b], uvs[t.c]);
        point_in_polygon(&outer_poly, c) && hole_polys.iter().all(|h| !point_in_polygon(h, c))
    });
    Ok(tris)
}

// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn push_ring_constraints(out: &mut Vec<(usize, usize)>, start: usize, end: usize) {
    let count = end - start;
    for i in 0..count {
        out.push((start + i, start + (i + 1) % count));
    }
}

/// 📐 Incremental Bowyer–Watson: a super-triangle enclosing every point, then one-by-one point
/// insertion (remove circumcircle-violating triangles, re-fan the cavity boundary around the new
/// point), finally discarding any triangle still touching a super-triangle vertex.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn bowyer_watson(pts: &[(f64, f64)]) -> Vec<Tri> {
    let n = pts.len();
    if n < 3 {
        return Vec::new();
    }
    let (mut min_x, mut min_y, mut max_x, mut max_y) = (f64::INFINITY, f64::INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY);
    for &(x, y) in pts {
        min_x = min_x.min(x);
        min_y = min_y.min(y);
        max_x = max_x.max(x);
        max_y = max_y.max(y);
    }
    let dx = (max_x - min_x).max(1e-6);
    let dy = (max_y - min_y).max(1e-6);
    let cx = (min_x + max_x) * 0.5;
    let cy = (min_y + max_y) * 0.5;
    let r = dx.max(dy) * 20.0 + 10.0;
    let mut all: Vec<(f64, f64)> = pts.to_vec();
    let s0 = all.len();
    all.push((cx - 2.0 * r, cy - r));
    let s1 = all.len();
    all.push((cx + 2.0 * r, cy - r));
    let s2 = all.len();
    all.push((cx, cy + 2.0 * r));
    let mut tris = vec![ensure_ccw(&all, Tri { a: s0, b: s1, c: s2 })];
    for i in 0..n {
        insert_point_into(&all, &mut tris, i);
    }
    tris.retain(|t| t.a < n && t.b < n && t.c < n);
    tris
}

/// 📐 Single-point Bowyer–Watson insertion into an existing triangulation. Safe to reuse for
/// interior Steiner refinement on an already-trimmed/constrained mesh: a constrained ring edge is
/// (after trimming) owned by exactly one triangle, so it can never be a *shared* cavity edge that
/// insertion removes — it always survives as a cavity-boundary edge, reattached to the new point.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn insert_point_into(pts: &[(f64, f64)], tris: &mut Vec<Tri>, p_idx: usize) {
    let p = pts[p_idx];
    let mut bad = Vec::new();
    let mut good = Vec::new();
    for &t in tris.iter() {
        if in_circumcircle(pts, t, p) {
            bad.push(t);
        } else {
            good.push(t);
        }
    }
    if bad.is_empty() {
        return;
    }
    let (bad, rejected) = connected_cavity(pts, bad, p);
    good.extend(rejected);
    let mut directed: Vec<(usize, usize)> = Vec::new();
    for t in &bad {
        directed.push((t.a, t.b));
        directed.push((t.b, t.c));
        directed.push((t.c, t.a));
    }
    let present: std::collections::HashSet<(usize, usize)> = directed.iter().copied().collect();
    let boundary: Vec<(usize, usize)> = directed.iter().copied().filter(|&(u, v)| !present.contains(&(v, u))).collect();
    let mut new_tris = good;
    for (u, v) in boundary {
        new_tris.push(ensure_ccw(pts, Tri { a: u, b: v, c: p_idx }));
    }
    *tris = new_tris;
}

/// 📐 The part of `bad` that is the cavity of `p`: the triangles reachable from the one containing `p` through shared edges. On a
/// trimmed (constrained) mesh a circumcircle can reach a triangle on the far side of a notch of the boundary; such a triangle is no
/// part of `p`'s star-shaped cavity and re-fanning it overlaps the mesh, which doubled the triangle count on every insertion.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn connected_cavity(pts: &[(f64, f64)], bad: Vec<Tri>, p: (f64, f64)) -> (Vec<Tri>, Vec<Tri>) {
    let contains = |t: &Tri| orient(pts[t.a], pts[t.b], p) >= -1e-12 && orient(pts[t.b], pts[t.c], p) >= -1e-12 && orient(pts[t.c], pts[t.a], p) >= -1e-12;
    let Some(start) = bad.iter().position(contains) else { return (bad, Vec::new()) };
    let mut edges: HashMap<(usize, usize), Vec<usize>> = HashMap::new();
    for (i, t) in bad.iter().enumerate() {
        for (u, v) in [(t.a, t.b), (t.b, t.c), (t.c, t.a)] {
            edges.entry((u.min(v), u.max(v))).or_default().push(i);
        }
    }
    let mut reached = vec![false; bad.len()];
    let mut stack = vec![start];
    reached[start] = true;
    while let Some(i) = stack.pop() {
        let t = bad[i];
        for (u, v) in [(t.a, t.b), (t.b, t.c), (t.c, t.a)] {
            for &j in &edges[&(u.min(v), u.max(v))] {
                if !reached[j] {
                    reached[j] = true;
                    stack.push(j);
                }
            }
        }
    }
    let (mut cavity, mut rejected) = (Vec::new(), Vec::new());
    for (t, reached) in bad.into_iter().zip(reached) {
        if reached { cavity.push(t) } else { rejected.push(t) }
    }
    (cavity, rejected)
}

// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn ensure_ccw(pts: &[(f64, f64)], t: Tri) -> Tri {
    if orient(pts[t.a], pts[t.b], pts[t.c]) < 0.0 {
        Tri { a: t.a, b: t.c, c: t.b }
    } else {
        t
    }
}

// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn orient(a: (f64, f64), b: (f64, f64), c: (f64, f64)) -> f64 {
    (b.0 - a.0) * (c.1 - a.1) - (b.1 - a.1) * (c.0 - a.0)
}

// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn orient_sign(a: (f64, f64), b: (f64, f64), c: (f64, f64)) -> i32 {
    let v = orient(a, b, c);
    if v > 1e-12 {
        1
    } else if v < -1e-12 {
        -1
    } else {
        0
    }
}

/// 📐 Standard incircle determinant test (assumes `t` is CCW, guaranteed by [`ensure_ccw`]).
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn in_circumcircle(pts: &[(f64, f64)], t: Tri, p: (f64, f64)) -> bool {
    let a = pts[t.a];
    let b = pts[t.b];
    let c = pts[t.c];
    let adx = a.0 - p.0;
    let ady = a.1 - p.1;
    let bdx = b.0 - p.0;
    let bdy = b.1 - p.1;
    let cdx = c.0 - p.0;
    let cdy = c.1 - p.1;
    let al = adx * adx + ady * ady;
    let bl = bdx * bdx + bdy * bdy;
    let cl = cdx * cdx + cdy * cdy;
    let det = adx * (bdy * cl - bl * cdy) - ady * (bdx * cl - bl * cdx) + al * (bdx * cdy - bdy * cdx);
    let scale = al.max(bl).max(cl).max(1.0);
    det > 1e-9 * scale
}

// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn edge_in_triangulation(tris: &[Tri], i: usize, j: usize) -> bool {
    tris.iter().any(|t| {
        let e = [(t.a, t.b), (t.b, t.c), (t.c, t.a)];
        e.iter().any(|&(u, v)| (u == i && v == j) || (u == j && v == i))
    })
}

/// 📐 Sloan-style constraint recovery: repeatedly flip a triangulation edge that properly crosses
/// segment `(i, j)` (and whose quad is convex, so the flip is valid) until `(i, j)` itself is an
/// edge, or no more flips are found (best-effort — leaves whatever partial recovery it achieved
/// rather than failing the whole tessellation over one pathological edge).
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn recover_edge(pts: &[(f64, f64)], tris: &mut [Tri], i: usize, j: usize) {
    if i == j {
        return;
    }
    let cap = tris.len() * 8 + 40;
    let mut guard = 0;
    while !edge_in_triangulation(tris, i, j) && guard < cap {
        guard += 1;
        if !try_flip_towards(pts, tris, i, j) {
            break;
        }
    }
}

// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn try_flip_towards(pts: &[(f64, f64)], tris: &mut [Tri], i: usize, j: usize) -> bool {
    let pi = pts[i];
    let pj = pts[j];
    for a in 0..tris.len() {
        let ta = tris[a];
        let edges = [(ta.a, ta.b, ta.c), (ta.b, ta.c, ta.a), (ta.c, ta.a, ta.b)];
        for &(u, v, opp1) in &edges {
            if u == i || u == j || v == i || v == j {
                continue;
            }
            if !segments_properly_intersect(pts[u], pts[v], pi, pj) {
                continue;
            }
            if let Some((b, opp2)) = find_opposite(tris, a, u, v) {
                if is_convex_quad(&[pts[u], pts[opp2], pts[v], pts[opp1]]) {
                    let t1 = ensure_ccw(pts, Tri { a: u, b: opp2, c: opp1 });
                    let t2 = ensure_ccw(pts, Tri { a: opp2, b: v, c: opp1 });
                    tris[a] = t1;
                    tris[b] = t2;
                    return true;
                }
            }
        }
    }
    false
}

/// 📐 The triangle (besides `skip`) sharing directed edge `(v, u)` — i.e. the neighbor across
/// `skip`'s `(u, v)` edge — plus that neighbor's opposite (non-shared) vertex.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn find_opposite(tris: &[Tri], skip: usize, u: usize, v: usize) -> Option<(usize, usize)> {
    for (b, t) in tris.iter().enumerate() {
        if b == skip {
            continue;
        }
        if t.a == v && t.b == u {
            return Some((b, t.c));
        }
        if t.b == v && t.c == u {
            return Some((b, t.a));
        }
        if t.c == v && t.a == u {
            return Some((b, t.b));
        }
    }
    None
}

// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn is_convex_quad(q: &[(f64, f64); 4]) -> bool {
    let mut sign = 0.0_f64;
    for i in 0..4 {
        let a = q[i];
        let b = q[(i + 1) % 4];
        let c = q[(i + 2) % 4];
        let cross = (b.0 - a.0) * (c.1 - b.1) - (b.1 - a.1) * (c.0 - b.0);
        if cross.abs() < 1e-14 {
            return false;
        }
        if sign == 0.0 {
            sign = cross.signum();
        } else if cross.signum() != sign {
            return false;
        }
    }
    true
}

// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn segments_properly_intersect(p1: (f64, f64), p2: (f64, f64), p3: (f64, f64), p4: (f64, f64)) -> bool {
    let d1 = orient_sign(p3, p4, p1);
    let d2 = orient_sign(p3, p4, p2);
    let d3 = orient_sign(p1, p2, p3);
    let d4 = orient_sign(p1, p2, p4);
    d1 != 0 && d2 != 0 && d3 != 0 && d4 != 0 && d1 != d2 && d3 != d4
}

// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub(super) fn centroid3(a: (f64, f64), b: (f64, f64), c: (f64, f64)) -> (f64, f64) {
    ((a.0 + b.0 + c.0) / 3.0, (a.1 + b.1 + c.1) / 3.0)
}

// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn point_in_polygon(ring: &[(f64, f64)], p: (f64, f64)) -> bool {
    if ring.len() < 3 {
        return false;
    }
    let mut inside = false;
    let mut j = ring.len() - 1;
    for i in 0..ring.len() {
        let (ui, vi) = ring[i];
        let (uj, vj) = ring[j];
        if ((vi > p.1) != (vj > p.1)) && (p.0 < (uj - ui) * (p.1 - vi) / (vj - vi) + ui) {
            inside = !inside;
        }
        j = i;
    }
    inside
}

// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub(super) fn flatten_tris(tris: &[Tri]) -> Vec<u32> {
    let mut out = Vec::with_capacity(tris.len() * 3);
    for t in tris {
        out.push(t.a as u32);
        out.push(t.b as u32);
        out.push(t.c as u32);
    }
    out
}

/// 🔢 How many equal steps of the parameter `along` keep every chord midpoint of three isolines within `deflection` of the
/// surface, measured along the normal.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn isoline_steps(surface: &Surface, along: (f64, f64), across: (f64, f64), deflection: f64, at: impl Fn(f64, f64) -> (f64, f64)) -> usize {
    let flat = |steps: usize| {
        [0.25, 0.5, 0.75].iter().all(|&share| {
            let other = across.0 + (across.1 - across.0) * share;
            (0..steps).all(|step| {
                let parameter = |shift: f64| along.0 + (along.1 - along.0) * (step as f64 + shift) / steps as f64;
                let (from, to, mid) = (at(parameter(0.0), other), at(parameter(1.0), other), at(parameter(0.5), other));
                let offset = surface.eval(mid.0, mid.1) - surface.eval(from.0, from.1).lerp(surface.eval(to.0, to.1), 0.5);
                surface.normal(mid.0, mid.1).map_or(offset.norm(), |normal| offset.dot(normal).abs()) <= deflection
            })
        })
    };
    let mut steps = 1;
    while steps < MAX_SEED_STEPS && !flat(steps) {
        steps += (steps / 4).max(1);
    }
    steps
}

/// 🌾 Lays a parameter grid as fine as the surface curves inside the boundary triangulation, so that refinement starts from
/// points spread over the whole face; a direction the surface is straight in adds none, and a grid point outside the face is
/// left out.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub(super) fn seed_interior(surface: &Surface, positions: &mut Vec<Pnt3>, uvs: &mut Vec<(f64, f64)>, poles: &mut Vec<bool>, tris: &mut Vec<Tri>, deflection: f64) {
    let span = |part: fn(&(f64, f64)) -> f64| uvs.iter().map(part).fold((f64::INFINITY, f64::NEG_INFINITY), |(low, high), value| (low.min(value), high.max(value)));
    let (u, v) = (span(|uv| uv.0), span(|uv| uv.1));
    let columns = isoline_steps(surface, u, v, deflection, |along, across| (along, across));
    let rows = isoline_steps(surface, v, u, deflection, |along, across| (across, along));
    let mut mesh = UvMesh::new(std::mem::take(tris));
    for column in 1..columns {
        for row in 1..rows {
            let uv = (u.0 + (u.1 - u.0) * column as f64 / columns as f64, v.0 + (v.1 - v.0) * row as f64 / rows as f64);
            uvs.push(uv);
            let from = mesh.tris.len().saturating_sub(1);
            if mesh.insert(uvs, uvs.len() - 1, from) {
                positions.push(surface.eval(uv.0, uv.1));
                poles.push(surface.is_degenerate_uv(uv.0, uv.1));
            } else {
                uvs.pop();
            }
        }
    }
    *tris = mesh.tris;
}

/// 🪴 Adaptive interior refinement: while a triangle deviates from the surface by more than the tolerances, a Steiner point is
/// inserted at its UV centroid. It always terminates: at most [`MAX_REFINE_ITERS`] passes and [`interior_point_budget`] points,
/// each point adding exactly two triangles. Returns whether every triangle meets the tolerances.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub(super) fn refine_adaptive(surface: &Surface, positions: &mut Vec<Pnt3>, uvs: &mut Vec<(f64, f64)>, poles: &mut Vec<bool>, tris: &mut Vec<Tri>, deflection: f64, angular_tol: f64) -> bool {
    let mut budget = interior_point_budget(positions, tris, deflection);
    let mut mesh = UvMesh::new(std::mem::take(tris));
    let mut converged = false;
    for _ in 0..MAX_REFINE_ITERS {
        let candidates: Vec<(usize, (f64, f64))> =
            mesh.tris.iter().enumerate().filter_map(|(slot, &t)| triangle_needs_refine(surface, positions, uvs, t, deflection, angular_tol).map(|uv| (slot, uv))).collect();
        converged = candidates.is_empty();
        let mut inserted = false;
        for (slot, uv) in candidates {
            if budget == 0 {
                break;
            }
            uvs.push(uv);
            if mesh.insert(uvs, uvs.len() - 1, slot) {
                positions.push(surface.eval(uv.0, uv.1));
                poles.push(surface.is_degenerate_uv(uv.0, uv.1));
                budget -= 1;
                inserted = true;
            } else {
                uvs.pop();
            }
        }
        if !inserted {
            break;
        }
    }
    *tris = mesh.tris;
    converged || tris.iter().all(|&t| triangle_needs_refine(surface, positions, uvs, t, deflection, angular_tol).is_none())
}

/// 🧮 The most interior points a face can need: cells no finer than the chordal tolerance over its area, plus a floor that
/// grows with the boundary, never more than [`MAX_INTERIOR_POINTS`] in all.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub(super) fn interior_point_budget(positions: &[Pnt3], tris: &[Tri], deflection: f64) -> usize {
    let area: f64 = tris.iter().map(|t| (positions[t.b] - positions[t.a]).cross(positions[t.c] - positions[t.a]).norm() * 0.5).sum();
    let cells = (area / (deflection * deflection).max(f64::MIN_POSITIVE)).ceil();
    let floor = positions.len().saturating_mul(4).saturating_add(64);
    floor.saturating_add(cells as usize).min(MAX_INTERIOR_POINTS.saturating_sub(positions.len()))
}

/// 🕸️ A UV triangulation with its directed-edge adjacency, so that one insertion costs its cavity and not the whole mesh.
struct UvMesh {
    tris: Vec<Tri>,
    across: HashMap<(usize, usize), usize>,
}

fn sides(t: Tri) -> [(usize, usize); 3] {
    [(t.a, t.b), (t.b, t.c), (t.c, t.a)]
}

/// 🧿 Whether `p` lies strictly left of `u → v`, relative to the edge length.
fn sees(pts: &[(f64, f64)], (u, v): (usize, usize), p: (f64, f64)) -> bool {
    let (a, b) = (pts[u], pts[v]);
    orient(a, b, p) > 1e-12 * ((b.0 - a.0).powi(2) + (b.1 - a.1).powi(2))
}

impl UvMesh {
    fn new(tris: Vec<Tri>) -> Self {
        let across = tris.iter().enumerate().flat_map(|(slot, &t)| sides(t).map(|side| (side, slot))).collect();
        Self { tris, across }
    }

    fn neighbour(&self, (u, v): (usize, usize)) -> Option<usize> {
        self.across.get(&(v, u)).copied()
    }

    /// 🧭 The triangle holding `p`, walked to from `from`.
    fn locate(&self, pts: &[(f64, f64)], p: (f64, f64), from: usize) -> Option<usize> {
        let outside = |t: Tri| sides(t).into_iter().find(|&(u, v)| orient(pts[u], pts[v], p) < 0.0);
        let mut slot = from;
        for _ in 0..self.tris.len() {
            let Some(side) = outside(self.tris[slot]) else { return Some(slot) };
            let Some(next) = self.neighbour(side) else { break };
            slot = next;
        }
        self.tris.iter().position(|&t| outside(t).is_none())
    }

    /// 🌱 Bowyer–Watson insertion whose cavity is connected to the triangle holding the point and star-shaped around it, so the
    /// mesh stays a triangulation of the same region and grows by exactly two triangles. A point that cannot be inserted that
    /// way (on the boundary, or on an existing vertex) is refused.
    fn insert(&mut self, pts: &[(f64, f64)], point: usize, from: usize) -> bool {
        let p = pts[point];
        let Some(home) = self.locate(pts, p, from) else { return false };
        let mut cavity = std::collections::HashSet::from([home]);
        let mut stack = vec![home];
        while let Some(slot) = stack.pop() {
            for side in sides(self.tris[slot]) {
                let Some(next) = self.neighbour(side) else { continue };
                if !cavity.contains(&next) && (in_circumcircle(pts, self.tris[next], p) || (slot == home && !sees(pts, side, p))) {
                    cavity.insert(next);
                    stack.push(next);
                }
            }
        }
        let rim = loop {
            let mut reached = vec![home];
            let mut seen = std::collections::HashSet::from([home]);
            let mut rim = Vec::new();
            let mut hidden = None;
            let mut next_index = 0;
            while let Some(&slot) = reached.get(next_index) {
                next_index += 1;
                for side in sides(self.tris[slot]) {
                    match self.neighbour(side).filter(|next| cavity.contains(next)) {
                        Some(next) => {
                            if seen.insert(next) {
                                reached.push(next);
                            }
                        }
                        None if sees(pts, side, p) => rim.push(side),
                        None => hidden = Some(slot),
                    }
                }
            }
            match hidden {
                Some(slot) if slot != home => {
                    cavity = seen;
                    cavity.remove(&slot);
                }
                Some(_) => return false,
                None => {
                    cavity = seen;
                    break rim;
                }
            }
        };
        if rim.len() != cavity.len() + 2 {
            return false;
        }
        let mut slots: Vec<usize> = cavity.into_iter().collect();
        slots.sort_unstable();
        for &slot in &slots {
            for side in sides(self.tris[slot]) {
                self.across.remove(&side);
            }
        }
        slots.extend([self.tris.len(), self.tris.len() + 1]);
        for (&slot, (u, v)) in slots.iter().zip(rim) {
            let t = Tri { a: u, b: v, c: point };
            if slot < self.tris.len() {
                self.tris[slot] = t;
            } else {
                self.tris.push(t);
            }
            self.across.extend(sides(t).map(|side| (side, slot)));
        }
        true
    }
}

/// 📏 The largest distance of an edge midpoint from the surface, measured along the surface normal, and the largest angle
/// between the corner normals. Only the normal part counts: a flat bilinear patch is flat however unevenly it is
/// parametrized. Corner normals are taken just inside the triangle, so that a corner on a crease has the normal of this side.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub(super) fn triangle_deviation(surface: &Surface, pts3: [Pnt3; 3], uv3: [(f64, f64); 3]) -> (f64, f64) {
    let mut chordal = 0.0_f64;
    for e in 0..3 {
        let next = (e + 1) % 3;
        let mid = (0.5 * (uv3[e].0 + uv3[next].0), 0.5 * (uv3[e].1 + uv3[next].1));
        let offset = surface.eval(mid.0, mid.1) - pts3[e].lerp(pts3[next], 0.5);
        chordal = chordal.max(surface.normal(mid.0, mid.1).map_or(offset.norm(), |normal| offset.dot(normal).abs()));
    }
    let centre = centroid3(uv3[0], uv3[1], uv3[2]);
    let normals: Vec<Vec3> = uv3.iter().filter_map(|&(u, v)| surface.normal(u + (centre.0 - u) * 1e-6, v + (centre.1 - v) * 1e-6)).collect();
    let mut angular = 0.0_f64;
    for i in 0..normals.len() {
        for j in (i + 1)..normals.len() {
            angular = angular.max(normals[i].angle_to(normals[j]));
        }
    }
    (chordal, angular)
}

// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn triangle_needs_refine(surface: &Surface, positions: &[Pnt3], uvs: &[(f64, f64)], t: Tri, deflection: f64, angular_tol: f64) -> Option<(f64, f64)> {
    let uv3 = [uvs[t.a], uvs[t.b], uvs[t.c]];
    let (chordal, angular) = triangle_deviation(surface, [positions[t.a], positions[t.b], positions[t.c]], uv3);
    (chordal > deflection || angular > angular_tol).then(|| centroid3(uv3[0], uv3[1], uv3[2]))
}
// #endregion ▲Triangulate
