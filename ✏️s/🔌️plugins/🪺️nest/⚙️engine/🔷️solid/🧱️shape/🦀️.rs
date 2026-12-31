//! 🧱️ Rotated triangle solids with a bounding volume hierarchy, and the exact f64 tests every
//! layout is checked with: penetration, clearance, containment.

use crate::math::{add, cross, dot, length, rotate, scale, sub, Aabb, Quat, V3};
use crate::problem::SpatialShape;

/// 📏️ Lengths closer than this count as equal.
pub const EPS: f64 = 1e-6;

const LEAF: usize = 4;
const INWARD: f64 = 1e-4;
const SAMPLES: usize = 512;
const RAY: V3 = [0.577_215_664_901_532_9, 0.618_033_988_749_894_9, 0.533_761_093_018_471_3];

/// 🔺️ Three corners.
pub type Triangle = [V3; 3];

#[derive(Clone, Copy, Debug)]
struct Node {
    bounds: Aabb,
    first: u32,
    count: u32,
}

/// 🧊️ A closed solid in a fixed orientation, placed in the world by translation alone.
#[derive(Clone, Debug)]
pub struct Solid {
    pub triangles: Vec<Triangle>,
    nodes: Vec<Node>,
    pub bounds: Aabb,
    /// 📦️ Whether the solid is exactly its bounding box.
    pub boxy: bool,
    pub volume: f64,
    pub centroid: V3,
    samples: Vec<V3>,
}

fn box_triangles(size: V3) -> Vec<Triangle> {
    let h = scale(size, 0.5);
    let corner = |i: usize| [if i & 1 == 0 { -h[0] } else { h[0] }, if i & 2 == 0 { -h[1] } else { h[1] }, if i & 4 == 0 { -h[2] } else { h[2] }];
    [[0, 2, 1], [1, 2, 3], [4, 5, 6], [5, 7, 6], [0, 1, 4], [1, 5, 4], [2, 6, 3], [3, 6, 7], [0, 4, 2], [2, 4, 6], [1, 3, 5], [3, 7, 5]].map(|f: [usize; 3]| f.map(corner)).to_vec()
}

fn axis_aligned(m: &[V3; 3]) -> bool {
    m.iter().flatten().all(|&v| v == 0.0 || v == 1.0 || v == -1.0)
}

/// 🌀️ Rotation matrix applied to a shape's triangles.
#[inline]
pub fn turned(shape: &SpatialShape, m: &[V3; 3]) -> Vec<Triangle> {
    match shape {
        SpatialShape::Box { size } => box_triangles(*size).into_iter().map(|t| t.map(|v| rotate(m, v))).collect(),
        SpatialShape::Mesh { vertices, triangles } => turned_mesh(vertices, triangles, m),
    }
}

fn turned_mesh(vertices: &[V3], indices: &[[u32; 3]], m: &[V3; 3]) -> Vec<Triangle> {
    indices.iter().map(|t| t.map(|i| rotate(m, vertices[i as usize]))).collect()
}

impl Solid {
    /// 🆕️ The solid of a shape rotated by `q`.
    #[inline]
    pub fn new(shape: &SpatialShape, q: Quat) -> Self {
        let m = crate::math::matrix(q);
        let boxy = matches!(shape, SpatialShape::Box { .. }) && axis_aligned(&m);
        Self::from_triangles(turned(shape, &m), boxy)
    }

    pub(crate) fn from_mesh(vertices: &[V3], indices: &[[u32; 3]], q: Quat) -> Self {
        let m = crate::math::matrix(q);
        Self::from_triangles(turned_mesh(vertices, indices, &m), false)
    }

    /// 🔺️ A solid from a closed triangle soup; inward wound input is flipped.
    pub fn from_triangles(mut triangles: Vec<Triangle>, boxy: bool) -> Self {
        let mut bounds = Aabb::EMPTY;
        triangles.iter().flatten().for_each(|&v| bounds.include(v));
        let origin = bounds.centre();
        let (mut six_volume, mut moment) = (0.0, [0.0; 3]);
        for t in &triangles {
            let [a, b, c] = t.map(|v| sub(v, origin));
            let v = dot(a, cross(b, c));
            six_volume += v;
            moment = add(moment, scale(add(add(a, b), c), v));
        }
        if six_volume < 0.0 {
            triangles.iter_mut().for_each(|t| t.swap(1, 2));
        }
        let centroid = if six_volume.abs() < 1e-12 { origin } else { add(origin, scale(moment, 0.25 / six_volume)) };
        let mut nodes = Vec::with_capacity(triangles.len() / 2 + 1);
        nodes.push(Node { bounds: Aabb::EMPTY, first: 0, count: 0 });
        build(&mut nodes, &mut triangles, 0, 0);
        let stride = triangles.len().div_ceil(SAMPLES).max(1);
        let samples = triangles
            .iter()
            .step_by(stride)
            .filter_map(|t| {
                let n = cross(sub(t[1], t[0]), sub(t[2], t[0]));
                let l = length(n);
                (l > 1e-12).then(|| sub(scale(add(add(t[0], t[1]), t[2]), 1.0 / 3.0), scale(n, INWARD / l)))
            })
            .collect();
        Self { triangles, nodes, bounds, boxy, volume: six_volume.abs() / 6.0, centroid, samples }
    }

    /// 🎯️ Whether a local point lies inside, by parity of ray crossings.
    pub fn contains(&self, p: V3) -> bool {
        if (0..3).any(|i| p[i] < self.bounds.min[i] || p[i] > self.bounds.max[i]) {
            return false;
        }
        if self.boxy {
            return true;
        }
        let mut crossings = 0u32;
        let mut stack = vec![0usize];
        while let Some(index) = stack.pop() {
            let node = &self.nodes[index];
            if !ray_hits(&node.bounds, p) {
                continue;
            }
            if node.count == 0 {
                stack.extend([node.first as usize, node.first as usize + 1]);
            } else {
                crossings += self.triangles[node.first as usize..(node.first + node.count) as usize].iter().filter(|t| ray_crosses(t, p)).count() as u32;
            }
        }
        crossings % 2 == 1
    }

    /// 🔎️ Calls `test` on triangle pairs whose boxes come within `reach`, until it answers `true`.
    fn any_pair(&self, other: &Self, offset: V3, reach: f64, test: &mut dyn FnMut(&Triangle, &Triangle) -> bool) -> bool {
        let mut stack = vec![(0usize, 0usize)];
        while let Some((i, j)) = stack.pop() {
            let (a, b) = (&self.nodes[i], &other.nodes[j]);
            if a.bounds.distance(&b.bounds.shifted(offset)) > reach {
                continue;
            }
            match (a.count, b.count) {
                (0, 0) if a.bounds.volume() >= b.bounds.volume() => stack.extend([(a.first as usize, j), (a.first as usize + 1, j)]),
                (0, 0) => stack.extend([(i, b.first as usize), (i, b.first as usize + 1)]),
                (0, _) => stack.extend([(a.first as usize, j), (a.first as usize + 1, j)]),
                (_, 0) => stack.extend([(i, b.first as usize), (i, b.first as usize + 1)]),
                _ => {
                    for s in &self.triangles[a.first as usize..(a.first + a.count) as usize] {
                        for t in &other.triangles[b.first as usize..(b.first + b.count) as usize] {
                            if test(s, &t.map(|v| add(v, offset))) {
                                return true;
                            }
                        }
                    }
                }
            }
        }
        false
    }

    /// ✂️ Whether the surfaces cross, ignoring which side each solid is on.
    #[inline]
    pub fn crosses(&self, other: &Self, offset: V3) -> bool {
        self.any_pair(other, offset, 0.0, &mut |s, t| penetrates(s, t))
    }

    fn holds_any_sample_of(&self, other: &Self, offset: V3) -> bool {
        other.samples.iter().any(|&s| self.contains(add(s, offset)))
    }
}

fn build(nodes: &mut Vec<Node>, triangles: &mut [Triangle], node: usize, first: usize) {
    let mut bounds = Aabb::EMPTY;
    triangles.iter().flatten().for_each(|&v| bounds.include(v));
    if triangles.len() <= LEAF {
        nodes[node] = Node { bounds, first: first as u32, count: triangles.len() as u32 };
        return;
    }
    let size = bounds.size();
    let axis = if size[0] >= size[1] && size[0] >= size[2] { 0 } else if size[1] >= size[2] { 1 } else { 2 };
    let middle = triangles.len() / 2;
    triangles.select_nth_unstable_by(middle, |a, b| (a[0][axis] + a[1][axis] + a[2][axis]).total_cmp(&(b[0][axis] + b[1][axis] + b[2][axis])));
    let children = nodes.len();
    nodes.extend([Node { bounds, first: 0, count: 0 }; 2]);
    nodes[node] = Node { bounds, first: children as u32, count: 0 };
    let (low, high) = triangles.split_at_mut(middle);
    build(nodes, low, children, first);
    build(nodes, high, children + 1, first + middle);
}

fn ray_hits(bounds: &Aabb, origin: V3) -> bool {
    let (mut near, mut far) = (0.0f64, f64::INFINITY);
    for i in 0..3 {
        let (a, b) = ((bounds.min[i] - origin[i]) / RAY[i], (bounds.max[i] - origin[i]) / RAY[i]);
        near = near.max(a.min(b));
        far = far.min(a.max(b));
    }
    near <= far + EPS
}

fn ray_crosses(t: &Triangle, origin: V3) -> bool {
    let (e1, e2) = (sub(t[1], t[0]), sub(t[2], t[0]));
    let p = cross(RAY, e2);
    let det = dot(e1, p);
    if det.abs() < 1e-14 {
        return false;
    }
    let from = sub(origin, t[0]);
    let u = dot(from, p) / det;
    let q = cross(from, e1);
    let v = dot(RAY, q) / det;
    u >= 0.0 && v >= 0.0 && u + v <= 1.0 && dot(e2, q) / det > 0.0
}

fn separated_on(axis: V3, a: &Triangle, b: &Triangle) -> bool {
    let l = length(axis);
    if l < 1e-9 {
        return false;
    }
    let span = |t: &Triangle| t.iter().map(|&v| dot(axis, v)).fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), x| (lo.min(x), hi.max(x)));
    let ((a0, a1), (b0, b1)) = (span(a), span(b));
    a1 - b0 <= EPS * l || b1 - a0 <= EPS * l
}

/// 💥️ Whether two triangles cross each other; touching and coplanar contact do not count.
pub fn penetrates(a: &Triangle, b: &Triangle) -> bool {
    let ea = [sub(a[1], a[0]), sub(a[2], a[1]), sub(a[0], a[2])];
    let eb = [sub(b[1], b[0]), sub(b[2], b[1]), sub(b[0], b[2])];
    let (na, nb) = (cross(ea[0], ea[1]), cross(eb[0], eb[1]));
    if separated_on(na, a, b) || separated_on(nb, a, b) {
        return false;
    }
    for x in ea {
        for y in eb {
            if separated_on(cross(x, y), a, b) {
                return false;
            }
        }
    }
    !(ea.iter().any(|&x| separated_on(cross(na, x), a, b)) || eb.iter().any(|&y| separated_on(cross(nb, y), a, b)))
}

fn point_triangle(p: V3, t: &Triangle) -> f64 {
    let (ab, ac, ap) = (sub(t[1], t[0]), sub(t[2], t[0]), sub(p, t[0]));
    let (d1, d2) = (dot(ab, ap), dot(ac, ap));
    if d1 <= 0.0 && d2 <= 0.0 {
        return length(ap);
    }
    let bp = sub(p, t[1]);
    let (d3, d4) = (dot(ab, bp), dot(ac, bp));
    if d3 >= 0.0 && d4 <= d3 {
        return length(bp);
    }
    let vc = d1 * d4 - d3 * d2;
    if vc <= 0.0 && d1 >= 0.0 && d3 <= 0.0 {
        return length(sub(ap, scale(ab, d1 / (d1 - d3))));
    }
    let cp = sub(p, t[2]);
    let (d5, d6) = (dot(ab, cp), dot(ac, cp));
    if d6 >= 0.0 && d5 <= d6 {
        return length(cp);
    }
    let vb = d5 * d2 - d1 * d6;
    if vb <= 0.0 && d2 >= 0.0 && d6 <= 0.0 {
        return length(sub(ap, scale(ac, d2 / (d2 - d6))));
    }
    let va = d3 * d6 - d5 * d4;
    if va <= 0.0 && d4 - d3 >= 0.0 && d5 - d6 >= 0.0 {
        return length(sub(bp, scale(sub(t[2], t[1]), (d4 - d3) / ((d4 - d3) + (d5 - d6)))));
    }
    let denom = 1.0 / (va + vb + vc);
    length(sub(ap, add(scale(ab, vb * denom), scale(ac, vc * denom))))
}

fn segment_segment(p1: V3, q1: V3, p2: V3, q2: V3) -> f64 {
    let (d1, d2, r) = (sub(q1, p1), sub(q2, p2), sub(p1, p2));
    let (a, e, f) = (dot(d1, d1), dot(d2, d2), dot(d2, r));
    let (mut s, mut t);
    if a <= 1e-18 {
        s = 0.0;
        t = if e <= 1e-18 { 0.0 } else { (f / e).clamp(0.0, 1.0) };
    } else {
        let c = dot(d1, r);
        if e <= 1e-18 {
            t = 0.0;
            s = (-c / a).clamp(0.0, 1.0);
        } else {
            let b = dot(d1, d2);
            let denom = a * e - b * b;
            s = if denom > 1e-18 { ((b * f - c * e) / denom).clamp(0.0, 1.0) } else { 0.0 };
            t = (b * s + f) / e;
            if t < 0.0 {
                t = 0.0;
                s = (-c / a).clamp(0.0, 1.0);
            } else if t > 1.0 {
                t = 1.0;
                s = ((b - c) / a).clamp(0.0, 1.0);
            }
        }
    }
    length(sub(add(p1, scale(d1, s)), add(p2, scale(d2, t))))
}

/// ↔️ Distance between two triangles, zero when they cross.
pub fn triangle_distance(a: &Triangle, b: &Triangle) -> f64 {
    if penetrates(a, b) {
        return 0.0;
    }
    let mut best = f64::INFINITY;
    for i in 0..3 {
        best = best.min(point_triangle(a[i], b)).min(point_triangle(b[i], a));
        for j in 0..3 {
            best = best.min(segment_segment(a[i], a[(i + 1) % 3], b[j], b[(j + 1) % 3]));
        }
    }
    best
}

#[cfg(feature = "blind")]
thread_local! {
    /// 🧨️ Makes the solver's clash test blind, so tests can show the judge does not rely on it.
    pub static BLIND: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// 💥️ Whether two placed solids overlap or come closer than `clearance`.
pub fn clash(a: &Solid, at: V3, b: &Solid, bt: V3, clearance: f64) -> bool {
    let (ab, bb) = (a.bounds.shifted(at), b.bounds.shifted(bt));
    #[cfg(feature = "blind")]
    if BLIND.get() {
        return false;
    }
    let spaced = clearance > EPS;
    if spaced {
        if ab.distance(&bb) >= clearance - EPS {
            return false;
        }
    } else if !ab.overlaps(&bb, EPS) {
        return false;
    }
    if a.boxy && b.boxy {
        return true;
    }
    let offset = sub(bt, at);
    let reach = if spaced { clearance } else { 0.0 };
    a.any_pair(b, offset, reach, &mut |s, t| if spaced { triangle_distance(s, t) < clearance - EPS } else { penetrates(s, t) })
        || a.holds_any_sample_of(b, offset)
        || b.holds_any_sample_of(a, scale(offset, -1.0))
}

/// 🫙️ Whether a placed solid lies inside a closed hull, `wall` away from its surface.
#[inline]
pub fn confined(part: &Solid, at: V3, hull: &Solid, wall: f64) -> bool {
    let b = part.bounds.shifted(at);
    if (0..3).any(|i| b.min[i] < hull.bounds.min[i] + wall - EPS || b.max[i] > hull.bounds.max[i] - wall + EPS) {
        return false;
    }
    if !part.samples.iter().all(|&s| hull.contains(add(s, at))) {
        return false;
    }
    let spaced = wall > EPS;
    !part.any_pair(hull, scale(at, -1.0), if spaced { wall } else { 0.0 }, &mut |s, t| if spaced { triangle_distance(s, t) < wall - EPS } else { penetrates(s, t) })
}
