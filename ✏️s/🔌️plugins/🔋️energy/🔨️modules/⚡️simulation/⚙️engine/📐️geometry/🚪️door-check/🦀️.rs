//! 🚪️ Resumable authored opening plane, area and host containment checks.

use super::{ContainmentCheck, normalize_polygon_normal, triangle_area_m2, triangle_area_vector};

/// 🪟️ Canonical host frame for placing implicit openings in equal horizontal bays.
pub struct ApertureBayFrame {
    origin: [f64; 3],
    horizontal: [f64; 3],
    upward: [f64; 3],
    min_u: f64,
    max_u: f64,
    min_v: f64,
}

impl ApertureBayFrame {
    /// 🧭️ Starts the canonical frame from a host origin and its existing unit normal.
    pub fn new(origin: [f64; 3], normal: [f64; 3]) -> Self {
        let horizontal = if normal[2].abs() > 0.99 { [1.0, 0.0, 0.0] } else {
            let h = [-normal[1], normal[0], 0.0];
            let length = (h[0] * h[0] + h[1] * h[1]).sqrt();
            [h[0] / length, h[1] / length, 0.0]
        };
        let upward = [normal[1] * horizontal[2] - normal[2] * horizontal[1], normal[2] * horizontal[0] - normal[0] * horizontal[2], normal[0] * horizontal[1] - normal[1] * horizontal[0]];
        Self { origin, horizontal, upward, min_u: f64::INFINITY, max_u: f64::NEG_INFINITY, min_v: f64::INFINITY }
    }

    /// 📍️ Includes one original host vertex.
    pub fn include(&mut self, vertex: [f64; 3]) {
        let delta = [vertex[0] - self.origin[0], vertex[1] - self.origin[1], vertex[2] - self.origin[2]];
        let dot = |axis: [f64; 3]| delta[0] * axis[0] + delta[1] * axis[1] + delta[2] * axis[2];
        let (u, v) = (dot(self.horizontal), dot(self.upward));
        self.min_u = self.min_u.min(u); self.max_u = self.max_u.max(u); self.min_v = self.min_v.min(v);
    }

    /// 🔲️ Returns the four canonical aperture corners without allocating.
    pub fn rectangle(&self, count: usize, position: usize, area_m2: f64, height_m: f64, sill_m: f64) -> [[f64; 3]; 4] {
        let height = height_m.max(1e-3);
        let width = area_m2 / height;
        let bay = (self.max_u - self.min_u) / count.max(1) as f64;
        let centre = self.min_u + (position as f64 + 0.5) * bay;
        let point = |u: f64, v: f64| [self.origin[0] + self.horizontal[0] * u + self.upward[0] * v, self.origin[1] + self.horizontal[1] * u + self.upward[1] * v, self.origin[2] + self.horizontal[2] * u + self.upward[2] * v];
        let (u0, u1) = (centre - 0.5 * width, centre + 0.5 * width);
        let (v0, v1) = (self.min_v + sill_m, self.min_v + sill_m + height);
        [point(u0, v0), point(u1, v0), point(u1, v1), point(u0, v1)]
    }
}

/// 🧭️ Accumulates a polygon normal one original fan triangle per turn.
#[derive(Default)]
pub struct PolygonNormal { index: usize, vector: [f64; 3] }

impl PolygonNormal {
    /// ➡️ Advances without copying the original polygon.
    pub fn step(&mut self, ring: &[[f64; 3]]) -> Option<[f64; 3]> {
        if ring.len() < 3 { return Some([0.0, 0.0, 1.0]); }
        if self.index == 0 { self.index = 1; }
        if self.index + 1 >= ring.len() { return Some(normalize_polygon_normal(self.vector)); }
        for (sum, component) in self.vector.iter_mut().zip(triangle_area_vector(ring[0], ring[self.index], ring[self.index + 1])) { *sum += component; }
        self.index += 1;
        None
    }
}

/// 📏️ Accumulates the original unsigned fan area one triangle per turn.
#[derive(Default)]
pub struct PolygonFanArea { index: usize, area: f64 }

impl PolygonFanArea {
    /// ➡️ Advances without copying the original polygon.
    pub fn step(&mut self, ring: &[[f64; 3]]) -> Option<f64> {
        if ring.len() < 3 { return Some(0.0); }
        if self.index == 0 { self.index = 1; }
        if self.index + 1 >= ring.len() { return Some(self.area); }
        self.area += triangle_area_m2(ring[0], ring[self.index], ring[self.index + 1]);
        self.index += 1;
        None
    }
}

/// 🚪️ Checks one original fan triangle, vertex, or containment edge per step.
#[derive(Default)]
pub struct DoorGeometryCheck {
    phase: u8,
    index: usize,
    area: f64,
    vector: [f64; 3],
    normal: [f64; 3],
    host_normal: [f64; 3],
    axis: usize,
    edge: usize,
    other: usize,
    containment: ContainmentCheck,
}

impl DoorGeometryCheck {
    /// 🧭️ Dominant host projection axis after the ring has been admitted.
    pub fn projection_axis(&self) -> usize { self.axis }

    /// 🧭️ Host normal after the ring has been admitted.
    pub fn host_normal(&self) -> [f64; 3] { self.host_normal }

    /// ➡️ Advances against the original host and authored ring without copying either.
    pub fn step(&mut self, host: &[[f64; 3]], ring: &[[f64; 3]], tolerance: f64) -> Option<bool> {
        if ring.is_empty() { return Some(true); }
        if ring.len() < 3 || host.len() < 3 || !tolerance.is_finite() || tolerance < 0.0 { return Some(false); }
        match self.phase {
            0 => { self.index = 1; self.phase = 1; }
            1 => {
                if self.index + 1 < ring.len() {
                    let a = ring[self.index]; let b = ring[self.index + 1];
                    self.area += triangle_area_m2(ring[0], a, b);
                    for (sum, component) in self.vector.iter_mut().zip(triangle_area_vector(ring[0], a, b)) { *sum += component; }
                    self.index += 1;
                } else {
                    if self.area < 1e-9 { return Some(false); }
                    self.normal = normalize_polygon_normal(self.vector);
                    self.vector = [0.0; 3]; self.index = 1; self.phase = 2;
                }
            }
            2 => {
                if self.index + 1 < host.len() {
                    for (sum, component) in self.vector.iter_mut().zip(triangle_area_vector(host[0], host[self.index], host[self.index + 1])) { *sum += component; }
                    self.index += 1;
                } else {
                    self.host_normal = normalize_polygon_normal(self.vector);
                    if !self.host_normal.into_iter().all(f64::is_finite) || self.host_normal == [0.0; 3] { return Some(false); }
                    self.axis = (0..3).max_by(|a, b| self.host_normal[*a].abs().total_cmp(&self.host_normal[*b].abs())).unwrap_or(0);
                    self.index = 0; self.phase = 3;
                }
            }
            3 => {
                if self.index < ring.len() {
                    let point = ring[self.index];
                    let own = (0..3).map(|i| (point[i] - ring[0][i]) * self.normal[i]).sum::<f64>();
                    let on_host = (0..3).map(|i| (point[i] - host[0][i]) * self.host_normal[i]).sum::<f64>();
                    if own.abs() > tolerance || !(on_host.abs() <= tolerance) { return Some(false); }
                    self.index += 1;
                } else { self.phase = 4; }
            }
            4 => {
                if let Some(contained) = self.containment.step(host, ring, self.axis) {
                    if !contained { return Some(false); }
                    self.edge = 0; self.other = 1; self.phase = 5;
                }
            }
            5 => {
                let count = ring.len();
                if self.edge + 1 >= count { return Some(true); }
                if self.other >= count { self.edge += 1; self.other = self.edge + 1; return None; }
                let project = |point: [f64; 3]| [point[(self.axis + 1) % 3] - host[0][(self.axis + 1) % 3], point[(self.axis + 2) % 3] - host[0][(self.axis + 2) % 3]];
                let a = project(ring[self.edge]);
                let b = project(ring[(self.edge + 1) % count]);
                let c = project(ring[self.other]);
                let d = project(ring[(self.other + 1) % count]);
                let adjacent = self.other == self.edge + 1 || (self.edge == 0 && self.other + 1 == count);
                let safe = if adjacent {
                    if self.other == self.edge + 1 { adjacent_edges(a, b, d) } else { adjacent_edges(c, d, b) }
                } else { disjoint_edges(a, b, c, d) };
                if !safe { return Some(false); }
                self.other += 1;
            }
            _ => return Some(false),
        }
        None
    }
}


/// 🧱️ Applies the same resumable rule at a synchronous model boundary.
pub fn door_polygon_fits(host: &[[f64; 3]], ring: &[[f64; 3]], tolerance: f64) -> bool {
    let mut check = DoorGeometryCheck::default();
    loop { if let Some(valid) = check.step(host, ring, tolerance) { return valid; } }
}

fn orientation(a: [f64; 2], b: [f64; 2], c: [f64; 2]) -> Option<bool> {
    let left = (b[0] - a[0]) * (c[1] - a[1]);
    let right = (b[1] - a[1]) * (c[0] - a[0]);
    let determinant = left - right;
    let magnitude = left.abs() + right.abs();
    (determinant.is_finite() && magnitude.is_finite() && magnitude >= f64::MIN_POSITIVE
        && determinant.abs() > (3.0 + 16.0 * f64::EPSILON) * f64::EPSILON * magnitude).then_some(determinant > 0.0)
}

fn adjacent_edges(a: [f64; 2], b: [f64; 2], c: [f64; 2]) -> bool {
    if !a.into_iter().chain(b).chain(c).all(f64::is_finite) || a == b || b == c { return false; }
    if orientation(a, b, c).is_some() { return true; }
    let x = (a[0] - b[0]) * (c[0] - b[0]);
    let y = (a[1] - b[1]) * (c[1] - b[1]);
    let dot = x + y;
    let magnitude = x.abs() + y.abs();
    dot.is_finite() && magnitude.is_finite() && dot < -(3.0 + 16.0 * f64::EPSILON) * f64::EPSILON * magnitude
}

fn disjoint_edges(a: [f64; 2], b: [f64; 2], c: [f64; 2], d: [f64; 2]) -> bool {
    if !a.into_iter().chain(b).chain(c).chain(d).all(f64::is_finite) || a == b || c == d { return false; }
    if (0..2).any(|axis| a[axis].max(b[axis]) < c[axis].min(d[axis]) || c[axis].max(d[axis]) < a[axis].min(b[axis])) { return true; }
    match (orientation(a,b,c), orientation(a,b,d), orientation(c,d,a), orientation(c,d,b)) {
        (Some(ac), Some(ad), Some(ca), Some(cb)) => ac == ad || ca == cb,
        _ => false,
    }
}


/// 🕳️ Conservatively compares two authored openings one vertex or edge pair per step.
pub struct AuthoredOpeningOverlap {
    phase: u8,
    index: usize,
    edge: usize,
    other: usize,
    min_a: [f64; 2],
    max_a: [f64; 2],
    min_b: [f64; 2],
    max_b: [f64; 2],
    inside: bool,
}

impl Default for AuthoredOpeningOverlap {
    fn default() -> Self {
        Self { phase: 0, index: 0, edge: 0, other: 0, min_a: [f64::INFINITY; 2], max_a: [f64::NEG_INFINITY; 2], min_b: [f64::INFINITY; 2], max_b: [f64::NEG_INFINITY; 2], inside: false }
    }
}

impl AuthoredOpeningOverlap {
    /// ➡️ Returns true for overlap or an edge relation that cannot be safely distinguished.
    pub fn step(&mut self, a: &[[f64; 3]], b: &[[f64; 3]], axis: usize) -> Option<bool> {
        if a.len() < 3 || b.len() < 3 || axis > 2 { return Some(true); }
        let project = |point: [f64; 3]| [point[(axis + 1) % 3], point[(axis + 2) % 3]];
        match self.phase {
            0 | 1 => {
                let ring = if self.phase == 0 { a } else { b };
                if self.index < ring.len() {
                    let p = project(ring[self.index]);
                    if !p.into_iter().all(f64::is_finite) { return Some(true); }
                    let (min, max) = if self.phase == 0 { (&mut self.min_a, &mut self.max_a) } else { (&mut self.min_b, &mut self.max_b) };
                    for i in 0..2 { min[i] = min[i].min(p[i]); max[i] = max[i].max(p[i]); }
                    self.index += 1;
                } else if self.phase == 0 { self.index = 0; self.phase = 1; }
                else if (0..2).any(|i| self.max_a[i] < self.min_b[i] || self.max_b[i] < self.min_a[i]) { return Some(false); }
                else { self.edge = 0; self.other = 0; self.phase = 2; }
            }
            2 => {
                if self.edge == a.len() { self.index = 0; self.inside = false; self.phase = 3; }
                else if self.other == b.len() { self.edge += 1; self.other = 0; }
                else {
                    if !disjoint_edges(project(a[self.edge]), project(a[(self.edge + 1) % a.len()]), project(b[self.other]), project(b[(self.other + 1) % b.len()])) { return Some(true); }
                    self.other += 1;
                }
            }
            3 | 4 => {
                let (point, ring) = if self.phase == 3 { (project(a[0]), b) } else { (project(b[0]), a) };
                if self.index == ring.len() {
                    if self.inside { return Some(true); }
                    if self.phase == 4 { return Some(false); }
                    self.phase = 4; self.index = 0; self.inside = false;
                } else {
                    let start = project(ring[self.index]);
                    let end = project(ring[(self.index + 1) % ring.len()]);
                    if orientation(start, end, point).is_none() && (0..2).all(|i| point[i] >= start[i].min(end[i]) && point[i] <= start[i].max(end[i])) { return Some(true); }
                    if (start[1] > point[1]) != (end[1] > point[1]) {
                        let cross = (end[0] - start[0]) * (point[1] - start[1]) / (end[1] - start[1]) + start[0];
                        if !cross.is_finite() { return Some(true); }
                        if point[0] < cross { self.inside = !self.inside; }
                    }
                    self.index += 1;
                }
            }
            _ => return Some(true),
        }
        None
    }
}

/// 🧱️ Applies the conservative authored overlap comparison at a synchronous model boundary.
pub fn authored_openings_may_overlap(host: &[[f64; 3]], a: &[[f64; 3]], b: &[[f64; 3]]) -> bool {
    if a.is_empty() || b.is_empty() { return false; }
    let normal = super::polygon_normal(host);
    if !normal.into_iter().all(f64::is_finite) || normal == [0.0; 3] { return true; }
    let axis = (0..3).max_by(|i, j| normal[*i].abs().total_cmp(&normal[*j].abs())).unwrap_or(0);
    let mut check = AuthoredOpeningOverlap::default();
    loop { if let Some(overlap) = check.step(a, b, axis) { return overlap; } }
}

#[cfg(test)]
#[test]
fn authored_rings_match_the_synchronous_geometry_authority() {
    let host = [[0.0,0.0,0.0],[1.0,0.0,0.0],[1.0,0.0,1.0]];
    let rings = [
        vec![],
        vec![[0.0,0.0,0.0],[1.0,0.0,0.0],[1.0,0.0,1.0]],
        vec![[0.0,0.2,0.0],[1.0,0.2,0.0],[1.0,0.2,1.0]],
        vec![[0.0,0.0,0.0],[2.0,0.0,0.0],[2.0,0.0,1.0]],
        vec![[0.0,0.0,0.0],[0.5,0.0,0.0],[1.0,0.0,0.0]],
    ];
    for ring in rings {
        let expected = ring.is_empty() || (
            matches!(super::validate_polygon_planar(&ring, 1e-3), super::PlanarValidation::Ok)
            && super::polygon_lies_on_plane(&ring, &host, 1e-3)
            && super::ContainmentCheck::contains(&host, &ring)
        );
        let mut check = DoorGeometryCheck::default();
        let actual = (0..100_000).find_map(|_| check.step(&host, &ring, 1e-3)).expect("bounded geometry must finish");
        assert_eq!(actual, expected);
    }
}

#[cfg(test)]
#[test]
fn authored_overlap_detects_crossing_and_containment_in_steps() {
    let host = [[0.0,0.0,0.0],[4.0,0.0,0.0],[4.0,0.0,4.0]];
    let a = [[1.0,0.0,0.0],[2.0,0.0,0.0],[2.0,0.0,0.8],[1.0,0.0,0.8]];
    let crossing = [[1.5,0.0,0.2],[2.2,0.0,0.2],[2.2,0.0,0.7],[1.5,0.0,0.7]];
    let apart = [[2.4,0.0,0.2],[3.0,0.0,0.2],[3.0,0.0,0.7],[2.4,0.0,0.7]];
    let inside = [[1.2,0.0,0.2],[1.8,0.0,0.2],[1.8,0.0,0.7],[1.2,0.0,0.7]];
    for (ring, expected) in [(crossing, true), (apart, false), (inside, true)] {
        let mut check = AuthoredOpeningOverlap::default();
        let actual = (0..100_000).find_map(|_| check.step(&a, &ring, 1)).expect("overlap check must finish");
        assert_eq!(actual, expected);
        assert_eq!(authored_openings_may_overlap(&host, &a, &ring), expected);
    }
}

#[cfg(test)]
#[test]
fn bay_frame_matches_the_canonical_equal_bay_fixture() {
    let host = [[0.0,0.0,0.0],[12.0,0.0,0.0],[12.0,0.0,3.0],[0.0,0.0,3.0]];
    let mut frame = ApertureBayFrame::new(host[0], [0.0,-1.0,0.0]);
    for vertex in host { frame.include(vertex); }
    assert_eq!(frame.rectangle(3, 0, 4.0, 2.0, 0.0), [[1.0,0.0,0.0],[3.0,0.0,0.0],[3.0,0.0,2.0],[1.0,0.0,2.0]]);
    assert_eq!(frame.rectangle(3, 2, 4.0, 2.0, 0.0), [[9.0,0.0,0.0],[11.0,0.0,0.0],[11.0,0.0,2.0],[9.0,0.0,2.0]]);
}
