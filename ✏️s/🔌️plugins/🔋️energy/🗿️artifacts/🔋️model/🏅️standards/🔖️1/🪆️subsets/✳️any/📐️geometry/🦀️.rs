//! 📐️ Plain `f64` geometry of the direct-editing gestures: vectors, plane frames, planar polygons, rectangles.
//! Right-handed, z up, polygons counter-clockwise seen from outside; lengths in metres.

/// 📍️ A point or vector in model space.
pub type P3 = [f64; 3];
/// 📌️ A point or vector inside a plane frame.
pub type P2 = [f64; 2];

/// 📏️ Two points closer than this are one point.
pub const COINCIDENCE_M: f64 = 0.01;
/// 🧇️ How far a vertex may leave its polygon's plane.
pub const PLANARITY_M: f64 = 0.001;
/// 🔳️ Smallest admissible polygon area.
pub const MINIMUM_AREA_M2: f64 = 0.01;

/// ➕️ Vector sum.
pub fn add(a: P3, b: P3) -> P3 { [a[0] + b[0], a[1] + b[1], a[2] + b[2]] }
/// ➖️ Vector difference.
pub fn sub(a: P3, b: P3) -> P3 { [a[0] - b[0], a[1] - b[1], a[2] - b[2]] }
/// ✖️ Scalar product with one factor.
pub fn scale(a: P3, factor: f64) -> P3 { [a[0] * factor, a[1] * factor, a[2] * factor] }
/// ⚫️ Dot product.
pub fn dot(a: P3, b: P3) -> f64 { a[0] * b[0] + a[1] * b[1] + a[2] * b[2] }
/// ❌️ Cross product.
pub fn cross(a: P3, b: P3) -> P3 { [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]] }
/// 📐️ Euclidean length.
pub fn length(a: P3) -> f64 { dot(a, a).sqrt() }
/// ↔️ Distance of two points.
pub fn distance(a: P3, b: P3) -> f64 { length(sub(a, b)) }
/// 🧭️ Unit vector, `None` for a vanishing one.
pub fn unit(a: P3) -> Option<P3> { let size = length(a); (size > 1e-12).then(|| scale(a, 1.0 / size)) }
/// 🔢️ Every coordinate is finite.
pub fn finite(points: &[P3]) -> bool { points.iter().flatten().all(|value| value.is_finite()) }

/// 🗻️ Newell's area vector: its direction is the outward normal, its length the polygon area.
pub fn area_vector(ring: &[P3]) -> P3 {
    let mut sum = [0.0; 3];
    for index in 0..ring.len() {
        sum = add(sum, cross(ring[index], ring[(index + 1) % ring.len()]));
    }
    scale(sum, 0.5)
}
/// 🧲️ Outward unit normal of a ring.
pub fn normal(ring: &[P3]) -> Option<P3> { unit(area_vector(ring)) }
/// 🟦️ Area of a planar ring.
pub fn area(ring: &[P3]) -> f64 { length(area_vector(ring)) }
/// 🎯️ Mean of the corners.
pub fn centre(ring: &[P3]) -> P3 { if ring.is_empty() { return [0.0; 3]; } scale(ring.iter().fold([0.0; 3], |sum, point| add(sum, *point)), 1.0 / ring.len() as f64) }
/// 🧊️ Volume enclosed by outward-wound faces (divergence theorem); meaningless for an open shell.
pub fn enclosed_volume<'a>(faces: impl Iterator<Item = &'a [P3]>) -> f64 { faces.map(|ring| dot(centre(ring), area_vector(ring))).sum::<f64>().abs() / 3.0 }

/// 🖼️ An orthonormal frame on a plane: `u` runs horizontally left to right seen from outside, `v` up the face.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Frame {
    pub origin: P3,
    pub u: P3,
    pub v: P3,
    pub n: P3,
}

impl Frame {
    /// 🪟️ The frame of a ring's plane, anchored at its first corner; a horizontal plane uses `+x` as `u`.
    pub fn of(ring: &[P3]) -> Option<Self> {
        let n = normal(ring)?;
        let u = unit(cross([0.0, 0.0, 1.0], n)).unwrap_or([1.0, 0.0, 0.0]);
        Some(Self { origin: *ring.first()?, u, v: cross(n, u), n })
    }
    /// 🔽️ A model point in plane coordinates (its offset from the plane is dropped).
    pub fn flat(&self, point: P3) -> P2 { let offset = sub(point, self.origin); [dot(offset, self.u), dot(offset, self.v)] }
    /// 🔼️ A plane point in model coordinates.
    pub fn lift(&self, point: P2) -> P3 { add(self.origin, add(scale(self.u, point[0]), scale(self.v, point[1]))) }
    /// 🗺️ A whole ring in plane coordinates.
    pub fn flatten(&self, ring: &[P3]) -> Vec<P2> { ring.iter().map(|point| self.flat(*point)).collect() }
    /// 📏️ Signed distance of a point from the plane.
    pub fn height(&self, point: P3) -> f64 { dot(sub(point, self.origin), self.n) }
}

/// 🧮️ Signed area of a plane ring, positive counter-clockwise.
pub fn signed_area(ring: &[P2]) -> f64 {
    (0..ring.len()).map(|index| { let (a, b) = (ring[index], ring[(index + 1) % ring.len()]); a[0] * b[1] - b[0] * a[1] }).sum::<f64>() / 2.0
}
/// 🧷️ The point of segment `a`–`b` nearest to `point`.
pub fn nearest_on_segment(point: P2, a: P2, b: P2) -> P2 {
    let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
    let size = dx * dx + dy * dy;
    let t = if size > 0.0 { (((point[0] - a[0]) * dx + (point[1] - a[1]) * dy) / size).clamp(0.0, 1.0) } else { 0.0 };
    [a[0] + dx * t, a[1] + dy * t]
}
/// 📎️ Plane distance.
pub fn apart(a: P2, b: P2) -> f64 { (a[0] - b[0]).hypot(a[1] - b[1]) }
/// 🔲️ Whether a point lies on a ring's boundary.
pub fn on_boundary(point: P2, ring: &[P2]) -> bool { (0..ring.len()).any(|index| apart(point, nearest_on_segment(point, ring[index], ring[(index + 1) % ring.len()])) <= PLANARITY_M) }
/// 🎯️ Whether a point lies strictly inside a ring.
pub fn inside(point: P2, ring: &[P2]) -> bool {
    if on_boundary(point, ring) { return false; }
    let mut within = false;
    for index in 0..ring.len() {
        let (a, b) = (ring[index], ring[(index + 1) % ring.len()]);
        if (a[1] > point[1]) != (b[1] > point[1]) && point[0] < a[0] + (point[1] - a[1]) / (b[1] - a[1]) * (b[0] - a[0]) { within = !within; }
    }
    within
}
/// ⚔️ Whether two segments cross in one interior point of both.
pub fn crosses(a: P2, b: P2, c: P2, d: P2) -> bool {
    let side = |p: P2, q: P2, r: P2| { let value = (q[0] - p[0]) * (r[1] - p[1]) - (q[1] - p[1]) * (r[0] - p[0]); let limit = PLANARITY_M * apart(p, q); if value > limit { 1 } else if value < -limit { -1 } else { 0 } };
    side(a, b, c) * side(a, b, d) < 0 && side(c, d, a) * side(c, d, b) < 0
}
/// 🪢️ Whether a ring is simple: no repeated corner, no crossing or touching edges, a real area.
pub fn simple(ring: &[P2]) -> bool {
    ring.len() >= 3 && signed_area(ring).abs() >= MINIMUM_AREA_M2 && untangled(ring)
}

/// 🪢️ Whether the outline neither crosses nor touches itself, whatever its area: a bow tie has none because its halves cancel.
pub fn untangled(ring: &[P2]) -> bool {
    let count = ring.len();
    for first in 0..count {
        for second in first + 1..count {
            if apart(ring[first], ring[second]) < COINCIDENCE_M { return false; }
            let (a, b, c, d) = (ring[first], ring[(first + 1) % count], ring[second], ring[(second + 1) % count]);
            if crosses(a, b, c, d) { return false; }
        }
        for other in 0..count {
            if other == first || (other + 1) % count == first { continue; }
            if apart(ring[first], nearest_on_segment(ring[first], ring[other], ring[(other + 1) % count])) <= PLANARITY_M { return false; }
        }
    }
    true
}
/// 📦️ Whether `inner` lies within `outer`, boundary contact allowed.
pub fn contains(outer: &[P2], inner: &[P2]) -> bool {
    let held = |point: P2| inside(point, outer) || on_boundary(point, outer);
    let probes = (0..inner.len()).flat_map(|index| { let (a, b) = (inner[index], inner[(index + 1) % inner.len()]); [a, [(a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0]] });
    probes.into_iter().all(held) && !(0..inner.len()).any(|i| (0..outer.len()).any(|j| crosses(inner[i], inner[(i + 1) % inner.len()], outer[j], outer[(j + 1) % outer.len()])))
}
/// 🧩️ A point strictly inside a simple ring.
pub fn interior_point(ring: &[P2]) -> Option<P2> {
    for index in 0..ring.len() {
        let (a, b, c) = (ring[index], ring[(index + 1) % ring.len()], ring[(index + 2) % ring.len()]);
        let probe = [(a[0] + b[0] + c[0]) / 3.0, (a[1] + b[1] + c[1]) / 3.0];
        if inside(probe, ring) { return Some(probe); }
    }
    None
}
/// 🚧️ Whether two simple rings share interior area; edge or corner contact is not overlap.
pub fn overlaps(a: &[P2], b: &[P2]) -> bool {
    (0..a.len()).any(|i| (0..b.len()).any(|j| crosses(a[i], a[(i + 1) % a.len()], b[j], b[(j + 1) % b.len()])))
        || a.iter().any(|point| inside(*point, b)) || b.iter().any(|point| inside(*point, a))
        || interior_point(a).is_some_and(|point| inside(point, b)) || interior_point(b).is_some_and(|point| inside(point, a))
}

/// ▭️ An axis-aligned rectangle in plane coordinates.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rect {
    pub min: P2,
    pub max: P2,
}

impl Rect {
    /// ↘️ The rectangle spanned by two opposite corners.
    pub fn spanning(a: P2, b: P2) -> Self { Self { min: [a[0].min(b[0]), a[1].min(b[1])], max: [a[0].max(b[0]), a[1].max(b[1])] } }
    /// 🗃️ The bounding rectangle of a ring.
    pub fn around(ring: &[P2]) -> Self {
        ring.iter().fold(Self { min: [f64::INFINITY; 2], max: [f64::NEG_INFINITY; 2] }, |rect, point| Self { min: [rect.min[0].min(point[0]), rect.min[1].min(point[1])], max: [rect.max[0].max(point[0]), rect.max[1].max(point[1])] })
    }
    /// ↔️ Extent along `u`.
    pub fn width(&self) -> f64 { self.max[0] - self.min[0] }
    /// ↕️ Extent along `v`.
    pub fn height(&self) -> f64 { self.max[1] - self.min[1] }
    /// 🔁️ The corners counter-clockwise from the lower left.
    pub fn ring(&self) -> Vec<P2> { vec![self.min, [self.max[0], self.min[1]], self.max, [self.min[0], self.max[1]]] }
    /// ✂️ The common rectangle, when it has a real area.
    pub fn common(&self, other: &Self) -> Option<Self> {
        let rect = Self { min: [self.min[0].max(other.min[0]), self.min[1].max(other.min[1])], max: [self.max[0].min(other.max[0]), self.max[1].min(other.max[1])] };
        (rect.width() > COINCIDENCE_M && rect.height() > COINCIDENCE_M && rect.width() * rect.height() >= MINIMUM_AREA_M2).then_some(rect)
    }
    /// 🧱️ `self` without `hole` (which lies inside it) as at most four rectangles.
    pub fn without(&self, hole: &Self) -> Vec<Self> {
        [
            Self { min: self.min, max: [hole.min[0], self.max[1]] },
            Self { min: [hole.max[0], self.min[1]], max: self.max },
            Self { min: [hole.min[0], self.min[1]], max: [hole.max[0], hole.min[1]] },
            Self { min: [hole.min[0], hole.max[1]], max: [hole.max[0], self.max[1]] },
        ]
        .into_iter()
        .filter(|part| part.width() > COINCIDENCE_M && part.height() > COINCIDENCE_M)
        .collect()
    }
}
/// 🟥️ The rectangle a ring spells, when its four corners are exactly its bounding rectangle's.
pub fn rectangle(ring: &[P2]) -> Option<Rect> {
    let rect = Rect::around(ring);
    (ring.len() == 4 && rect.ring().iter().all(|corner| ring.iter().any(|point| apart(*point, *corner) < COINCIDENCE_M))).then_some(rect)
}

/// 🪟️ Rectangle of a window on its host polygon: `count` windows share the host's horizontal
/// extent in equal bays, this one (`position`) centred in its bay, `sill_m` above the host's lowest
/// point, `area_m2 / height_m` wide. Vertices wind counter-clockwise seen from outside.
pub fn place_window(host: &[[f64; 3]], normal: [f64; 3], count: usize, position: usize, area_m2: f64, height_m: f64, sill_m: f64) -> Vec<[f64; 3]> {
    let height = height_m.max(1e-3);
    let width = area_m2 / height;
    let horizontal = if normal[2].abs() > 0.99 {
        [1.0, 0.0, 0.0]
    } else {
        let h = [-normal[1], normal[0], 0.0];
        let length = (h[0] * h[0] + h[1] * h[1]).sqrt();
        [h[0] / length, h[1] / length, 0.0]
    };
    let upward = [normal[1] * horizontal[2] - normal[2] * horizontal[1], normal[2] * horizontal[0] - normal[0] * horizontal[2], normal[0] * horizontal[1] - normal[1] * horizontal[0]];
    let origin = host[0];
    let coordinate = |point: [f64; 3], axis: [f64; 3]| dot([point[0] - origin[0], point[1] - origin[1], point[2] - origin[2]], axis);
    let (mut u_min, mut u_max, mut v_min) = (f64::INFINITY, f64::NEG_INFINITY, f64::INFINITY);
    for vertex in host {
        u_min = u_min.min(coordinate(*vertex, horizontal));
        u_max = u_max.max(coordinate(*vertex, horizontal));
        v_min = v_min.min(coordinate(*vertex, upward));
    }
    let bay = (u_max - u_min) / count.max(1) as f64;
    let centre = u_min + (position as f64 + 0.5) * bay;
    let point = |u: f64, v: f64| [origin[0] + horizontal[0] * u + upward[0] * v, origin[1] + horizontal[1] * u + upward[1] * v, origin[2] + horizontal[2] * u + upward[2] * v];
    let (u0, u1) = (centre - 0.5 * width, centre + 0.5 * width);
    let (v0, v1) = (v_min + sill_m, v_min + sill_m + height);
    vec![point(u0, v0), point(u1, v0), point(u1, v1), point(u0, v1)]
}

/// 🔶️ THE aperture polygon — the single source of truth every placement of a window goes through
/// (the engine's [`Precompute::step_window`] and the epJSON exporter's `aperture_rectangle` both
/// call it, so the two can never drift again).
///
/// `own_vertices` is [`crate::model::Fenestration::vertices_m`] expressed in the SAME frame as
/// `host`: non-empty and the polygon IS the aperture, returned verbatim; empty and the rectangle is
/// derived from `area_m2`/`height_m`/`sill_m` in bay `index` of `count` exactly as before.
/// Callers that own scalar fallbacks (the exporter's `APERTURE_ASPECT`/`APERTURE_SILL_M`) resolve
/// them before calling, so this function never invents a dimension.
pub fn place_aperture(host: &[[f64; 3]], own_vertices: &[[f64; 3]], area_m2: f64, height_m: f64, sill_m: f64, index: usize, count: usize) -> Vec<[f64; 3]> {
    if !own_vertices.is_empty() {
        return own_vertices.to_vec();
    }
    place_window(host, normal(host).unwrap_or([0.0, 0.0, 0.0]), count, index, area_m2, height_m, sill_m)
}


#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
