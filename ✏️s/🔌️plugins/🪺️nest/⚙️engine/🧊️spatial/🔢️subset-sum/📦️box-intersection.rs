//! 📦️ Intersections of oriented primitive boxes.

use crate::math;

/// 🧊️ Volume inside the target for a primitive box in target-local coordinates.
///
/// The quaternion is [x, y, z, w]. Both boxes extend from zero to their sizes;
/// the part is rotated about its origin and translated. Rotations use the spatial
/// engine's matrix snapping. Invalid inputs and overflow return None.
pub fn box_inside_box_volume(part_size: [f64; 3], translation: [f64; 3], rotation: [f64; 4], target_size: [f64; 3]) -> Option<f64> {
    if part_size.iter().chain(&target_size).any(|v| !v.is_finite() || *v <= 0.0)
        || translation.iter().chain(&rotation).any(|v| !v.is_finite())
    {
        return None;
    }
    let norm = rotation.iter().map(|v| v * v).sum::<f64>().sqrt();
    if !norm.is_finite() || norm < 1e-12 {
        return None;
    }
    let [x, y, z, w] = rotation;
    let matrix = math::matrix([w, x, y, z]);
    let mut used = [false; 3];
    let mut lengths = [0.0; 3];
    for axis in 0..3 {
        let mut source = None;
        for column in 0..3 {
            match matrix[axis][column] {
                0.0 => {}
                1.0 | -1.0 if source.is_none() && !used[column] => source = Some(column),
                _ => return clipped_volume(part_size, translation, matrix, target_size),
            }
        }
        let Some(column) = source else { return clipped_volume(part_size, translation, matrix, target_size) };
        used[column] = true;
        let end = translation[axis] + matrix[axis][column] * part_size[column];
        if !end.is_finite() {
            return None;
        }
        let lo = translation[axis].min(end).max(0.0);
        let hi = translation[axis].max(end).min(target_size[axis]);
        lengths[axis] = (hi - lo).max(0.0);
    }
    if lengths.contains(&0.0) {
        return Some(0.0);
    }
    let volume = lengths.into_iter().product::<f64>();
    volume.is_finite().then_some(volume)
}

/// 🛢️ Volume of an orthogonally oriented primitive box inside an analytic cylinder.
///
/// The cylinder is centered at [radius, radius] and spans z = 0 to height.
/// Oblique boxes that are strictly contained or separated are handled conservatively.
/// Partial overlaps, invalid inputs and unrepresentable computations return None.
pub fn box_inside_cylinder_volume(part_size: [f64; 3], translation: [f64; 3], rotation: [f64; 4], radius: f64, height: f64) -> Option<f64> {
    if part_size.iter().any(|v| !v.is_finite() || *v <= 0.0)
        || translation.iter().chain(&rotation).any(|v| !v.is_finite())
        || !radius.is_finite() || radius <= 0.0 || !height.is_finite() || height <= 0.0
    { return None; }
    let norm = rotation.iter().map(|v| v * v).sum::<f64>().sqrt();
    if !norm.is_finite() || norm < 1e-12 { return None; }
    let [x, y, z, w] = rotation;
    let matrix = math::matrix([w, x, y, z]);
    let mut used = [false; 3];
    let mut lo = [0.0; 3];
    let mut hi = [0.0; 3];
    for axis in 0..3 {
        let mut source = None;
        for column in 0..3 {
            match matrix[axis][column] {
                0.0 => {}
                1.0 | -1.0 if source.is_none() && !used[column] => source = Some(column),
                _ => return oblique_cylinder_bounds(part_size, translation, matrix, radius, height),
            }
        }
        let Some(column) = source else { return oblique_cylinder_bounds(part_size, translation, matrix, radius, height) };
        used[column] = true;
        let end = translation[axis] + matrix[axis][column] * part_size[column];
        if !end.is_finite() || end == translation[axis] { return None; }
        lo[axis] = translation[axis].min(end);
        hi[axis] = translation[axis].max(end);
    }
    let depth = (hi[2].min(height) - lo[2].max(0.0)).max(0.0);
    if depth == 0.0 { return Some(0.0); }
    let bounds = [lo[0] / radius - 1.0, hi[0] / radius - 1.0, lo[1] / radius - 1.0, hi[1] / radius - 1.0];
    if bounds.iter().any(|v| !v.is_finite()) { return None; }
    let [x0, x1, y0, y1] = bounds.map(|v| v.clamp(-1.0, 1.0));
    if x0 >= x1 { return if x0.abs() == 1.0 { Some(0.0) } else { None }; }
    if y0 >= y1 { return if y0.abs() == 1.0 { Some(0.0) } else { None }; }
    let nearest = |a: f64, b: f64| if a > 0.0 { a } else if b < 0.0 { b } else { 0.0 };
    if nearest(x0, x1).hypot(nearest(y0, y1)) >= 1.0 { return Some(0.0); }
    let area = if x0.abs().max(x1.abs()).hypot(y0.abs().max(y1.abs())) <= 1.0 {
        (x1 - x0) * (y1 - y0)
    } else {
        let primitive = |x: f64, y: f64| {
            let (a, b) = (x.abs(), y.abs());
            let split = (1.0 - b * b).max(0.0).sqrt().min(a);
            let integral = |u: f64| 0.5 * (u * (1.0 - u * u).max(0.0).sqrt() + u.asin());
            x.signum() * y.signum() * (b * split + integral(a) - integral(split))
        };
        primitive(x1, y1) - primitive(x0, y1) - primitive(x1, y0) + primitive(x0, y0)
    };
    let limit = ((x1 - x0) * (y1 - y0)).min(std::f64::consts::PI);
    if !area.is_finite() || area <= 0.0 || area > limit * (1.0 + 1e-10) { return None; }
    let volume = area.min(limit) * radius * radius * depth;
    volume.is_finite().then_some(volume)
}

fn oblique_cylinder_bounds(size: [f64; 3], translation: [f64; 3], matrix: [[f64; 3]; 3], radius: f64, height: f64) -> Option<f64> {
    fn step(v: f64, up: bool) -> f64 {
        if v == 0.0 { return if up { f64::from_bits(1) } else { -f64::from_bits(1) }; }
        f64::from_bits(if (v > 0.0) == up { v.to_bits() + 1 } else { v.to_bits() - 1 })
    }
    let mut lo = translation;
    let mut hi = translation;
    for axis in 0..3 {
        for column in 0..3 {
            let d = matrix[axis][column] * size[column];
            if !d.is_finite() { return None; }
            lo[axis] = step(lo[axis] + step(d, false).min(0.0), false);
            hi[axis] = step(hi[axis] + step(d, true).max(0.0), true);
            if !lo[axis].is_finite() || !hi[axis].is_finite() { return None; }
        }
    }
    if hi[2] < 0.0 || lo[2] > height { return Some(0.0); }
    let mut near = [0.0; 2];
    let mut far = [0.0; 2];
    for axis in 0..2 {
        let a = step(lo[axis] - radius, false);
        let b = step(hi[axis] - radius, true);
        if !a.is_finite() || !b.is_finite() { return None; }
        near[axis] = if a > 0.0 { a } else if b < 0.0 { -b } else { 0.0 };
        far[axis] = a.abs().max(b.abs());
    }
    let r2 = radius * radius;
    let near2 = step(step(near[0] * near[0], false) + step(near[1] * near[1], false), false);
    let far2 = step(step(far[0] * far[0], true) + step(far[1] * far[1], true), true);
    if !r2.is_finite() || !near2.is_finite() || !far2.is_finite() { return None; }
    if near2 > step(r2, true) { return Some(0.0); }
    if lo[2] > 0.0 && hi[2] < height && far2 < step(r2, false) {
        let volume = size.into_iter().product::<f64>();
        return (volume.is_finite() && volume > 0.0).then_some(volume);
    }
    None
}

fn clipped_volume(size: [f64; 3], translation: [f64; 3], matrix: [[f64; 3]; 3], target: [f64; 3]) -> Option<f64> {
    let mut vertices = [[0.0; 3]; 8];
    for (i, vertex) in vertices.iter_mut().enumerate() {
        for axis in 0..3 {
            vertex[axis] = translation[axis] + (0..3).map(|j| if i & (1 << j) != 0 { matrix[axis][j] * size[j] } else { 0.0 }).sum::<f64>();
            if !vertex[axis].is_finite() { return None; }
        }
    }
    for i in 0..3 { if vertices[0] == vertices[1 << i] { return None; } }
    let mut lower = vertices[0];
    let mut upper = vertices[0];
    for point in &vertices[1..] {
        for axis in 0..3 {
            lower[axis] = lower[axis].min(point[axis]);
            upper[axis] = upper[axis].max(point[axis]);
        }
    }
    if (0..3).any(|axis| upper[axis] <= 0.0 || lower[axis] >= target[axis]) {
        return Some(0.0);
    }
    if (0..3).all(|axis| lower[axis] >= 0.0 && upper[axis] <= target[axis]) {
        let volume = size.into_iter().product::<f64>();
        return volume.is_finite().then_some(volume);
    }
    let mut faces: Vec<Vec<[f64; 3]>> = [[0, 2, 6, 4], [1, 5, 7, 3], [0, 4, 5, 1], [2, 3, 7, 6], [0, 1, 3, 2], [4, 6, 7, 5]]
        .into_iter().map(|indices| indices.into_iter().map(|i| vertices[i]).collect()).collect();
    for axis in 0..3 {
        for (bound, sign) in [(0.0, -1.0), (target[axis], 1.0)] {
            let mut clipped = Vec::new();
            let mut cap: Vec<[f64; 3]> = Vec::new();
            for face in &faces {
                let mut polygon = Vec::new();
                for i in 0..face.len() {
                    let a = face[i];
                    let b = face[(i + 1) % face.len()];
                    let da = sign * (a[axis] - bound);
                    let db = sign * (b[axis] - bound);
                    if !da.is_finite() || !db.is_finite() { return None; }
                    if da <= 0.0 { polygon.push(a); }
                    if (da < 0.0 && db > 0.0) || (da > 0.0 && db < 0.0) {
                        let (inside, outside, di, dout) = if da < 0.0 { (a, b, -da, db) } else { (b, a, -db, da) };
                        let ratio = if di <= dout { (di / dout) / (1.0 + di / dout) } else { 1.0 / (1.0 + dout / di) };
                        let mut p = [0.0; 3];
                        for j in 0..3 { p[j] = (1.0 - ratio) * inside[j] + ratio * outside[j]; }
                        p[axis] = bound;
                        if p.iter().any(|v| !v.is_finite()) { return None; }
                        polygon.push(p);
                        cap.push(p);
                    } else if da == 0.0 && db > 0.0 { cap.push(a); }
                    else if da > 0.0 && db == 0.0 { cap.push(b); }
                }
                if polygon.len() >= 3 { clipped.push(polygon); }
            }
            if cap.len() >= 3 {
                let u = (axis + 1) % 3;
                let v = (axis + 2) % 3;
                let center = cap.iter().fold([0.0; 2], |c, p| [c[0] + p[u] / cap.len() as f64, c[1] + p[v] / cap.len() as f64]);
                cap.sort_by(|a, b| (a[v] - center[1]).atan2(a[u] - center[0]).total_cmp(&(b[v] - center[1]).atan2(b[u] - center[0])));
                cap.dedup();
                if cap.len() >= 3 { clipped.push(cap); }
            }
            faces = clipped;
            if faces.is_empty() { return Some(0.0); }
        }
    }
    let count = faces.iter().map(Vec::len).sum::<usize>();
    let mut center = [0.0; 3];
    for p in faces.iter().flatten() { for i in 0..3 { center[i] += p[i] / count as f64; } }
    let mut volume = 0.0;
    for face in &faces {
        let a = math::sub(face[0], center);
        for i in 1..face.len() - 1 {
            let b = math::sub(face[i], center);
            let c = math::sub(face[i + 1], center);
            volume += math::dot(a, math::cross(b, c)).abs() / 6.0;
        }
    }
    let limit = size.into_iter().product::<f64>().min(target.into_iter().product::<f64>());
    if !volume.is_finite() || (limit.is_finite() && volume > limit * (1.0 + 1e-10)) { return None; }
    Some(volume.min(limit))
}

/// 📏️ Inclusive volume enclosure for the snapped box transform.
/// `visited` counts classified cells; `cancelled` indicates the callback stopped refinement.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CylinderIntersectionBounds {
    pub lower: f64,
    pub upper: f64,
    pub visited: u32,
    pub cancelled: bool,
}

/// 🧮️ Largest number of cells classified by a single bounded preview.
pub const CYLINDER_INTERSECTION_MAX_CELLS: u32 = 16_384;

#[derive(Clone, Copy)]
struct Interval { lo: f64, hi: f64 }

fn next_float(v: f64, up: bool) -> f64 {
    if v == 0.0 { return if up { f64::from_bits(1) } else { -f64::from_bits(1) }; }
    f64::from_bits(if (v > 0.0) == up { v.to_bits() + 1 } else { v.to_bits() - 1 })
}

impl Interval {
    fn point(value: f64) -> Self { Self { lo: value, hi: value } }
    fn checked(lo: f64, hi: f64) -> Option<Self> { (lo.is_finite() && hi.is_finite() && lo <= hi).then_some(Self { lo, hi }) }
    fn add(self, other: Self) -> Option<Self> {
        if self.lo == 0.0 && self.hi == 0.0 { return Some(other); }
        if other.lo == 0.0 && other.hi == 0.0 { return Some(self); }
        Self::checked(next_float(self.lo + other.lo, false), next_float(self.hi + other.hi, true))
    }
    fn sub(self, other: Self) -> Option<Self> {
        if self.lo == self.hi && other.lo == other.hi && self.lo == other.lo { return Some(Self::point(0.0)); }
        self.add(Self { lo: -other.hi, hi: -other.lo })
    }
    fn mul(self, other: Self) -> Option<Self> {
        if (self.lo == 0.0 && self.hi == 0.0) || (other.lo == 0.0 && other.hi == 0.0) { return Some(Self::point(0.0)); }
        if self.lo == 1.0 && self.hi == 1.0 { return Some(other); }
        if other.lo == 1.0 && other.hi == 1.0 { return Some(self); }
        if self.lo == -1.0 && self.hi == -1.0 { return Self::checked(-other.hi, -other.lo); }
        if other.lo == -1.0 && other.hi == -1.0 { return Self::checked(-self.hi, -self.lo); }
        let values = [self.lo * other.lo, self.lo * other.hi, self.hi * other.lo, self.hi * other.hi];
        if values.iter().any(|v| !v.is_finite()) { return None; }
        let lo = values.into_iter().fold(f64::INFINITY, f64::min);
        let hi = values.into_iter().fold(f64::NEG_INFINITY, f64::max);
        Self::checked(next_float(lo, false), next_float(hi, true))
    }
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
struct CylinderCell { index: [u32; 3], depth: [u8; 3] }

fn determinant_interval(m: [[f64; 3]; 3]) -> Option<Interval> {
    let p = |i: usize, j: usize| Interval::point(m[i][j]);
    let a = p(1,1).mul(p(2,2))?.sub(p(1,2).mul(p(2,1))?)?;
    let b = p(1,0).mul(p(2,2))?.sub(p(1,2).mul(p(2,0))?)?;
    let c = p(1,0).mul(p(2,1))?.sub(p(1,1).mul(p(2,0))?)?;
    let det = p(0,0).mul(a)?.sub(p(0,1).mul(b)?)?.add(p(0,2).mul(c)?)?;
    if det.lo > 0.0 { Some(det) } else if det.hi < 0.0 { Interval::checked(-det.hi, -det.lo) } else { None }
}

fn cell_axes(cell: CylinderCell, size: [f64; 3], translation: [f64; 3], matrix: [[f64; 3]; 3]) -> Option<[Interval; 3]> {
    let mut local = [Interval::point(0.0); 3];
    for i in 0..3 {
        let unit = 2.0_f64.powi(-(cell.depth[i] as i32));
        let lo = cell.index[i] as f64 * unit;
        let hi = (cell.index[i] + 1) as f64 * unit;
        local[i] = Interval::point(size[i]).mul(Interval { lo, hi })?;
    }
    let mut axes = [Interval::point(0.0); 3];
    for i in 0..3 {
        axes[i] = Interval::point(translation[i]);
        for j in 0..3 { axes[i] = axes[i].add(Interval::point(matrix[i][j]).mul(local[j])?)?; }
    }
    Some(axes)
}

fn cell_class(axes: [Interval; 3], radius: f64, height: f64) -> Option<(bool, bool, bool, bool)> {
    let z_inside = axes[2].lo >= 0.0 && axes[2].hi <= height;
    let z_outside = axes[2].hi < 0.0 || axes[2].lo > height;
    let radius2 = Interval::point(radius).mul(Interval::point(radius))?;
    let mut near2 = Interval::point(0.0);
    let mut far2 = Interval::point(0.0);
    for axis in axes.into_iter().take(2) {
        let shifted = axis.sub(Interval::point(radius))?;
        let near = if shifted.lo > 0.0 { shifted.lo } else if shifted.hi < 0.0 { -shifted.hi } else { 0.0 };
        let far = shifted.lo.abs().max(shifted.hi.abs());
        near2 = near2.add(Interval::point(near).mul(Interval::point(near))?)?;
        far2 = far2.add(Interval::point(far).mul(Interval::point(far))?)?;
    }
    Some((z_inside, z_outside, far2.hi <= radius2.lo, near2.lo > radius2.hi))
}

/// 🛢️ Encloses a box/cylinder intersection without treating a partial estimate as exact.
/// The result bounds the exact geometric volume under the engine snapped f64 matrix.
/// `budget` is capped by `CYLINDER_INTERSECTION_MAX_CELLS`; zero returns a coarse enclosure.
/// Invalid inputs, overflow and transforms whose determinant cannot be bounded return `None`.
pub fn box_inside_cylinder_bounds(part_size: [f64; 3], translation: [f64; 3], rotation: [f64; 4], radius: f64, height: f64, budget: u32) -> Option<CylinderIntersectionBounds> {
    box_inside_cylinder_bounds_controlled(part_size, translation, rotation, radius, height, budget, &mut || false)
}

/// 🛑️ Computes a bounded enclosure and leaves unvisited cells in the upper bound when cancelled.
pub fn box_inside_cylinder_bounds_controlled(part_size: [f64; 3], translation: [f64; 3], rotation: [f64; 4], radius: f64, height: f64, budget: u32, should_cancel: &mut dyn FnMut() -> bool) -> Option<CylinderIntersectionBounds> {
    if part_size.iter().any(|v| !v.is_finite() || *v <= 0.0) || translation.iter().chain(&rotation).any(|v| !v.is_finite()) || !radius.is_finite() || radius <= 0.0 || !height.is_finite() || height <= 0.0 { return None; }
    let norm = rotation.iter().map(|v| v * v).sum::<f64>().sqrt();
    if !norm.is_finite() || norm < 1e-12 { return None; }
    let [x, y, z, w] = rotation;
    let matrix = math::matrix([w, x, y, z]);
    if matrix.iter().flatten().any(|v| !v.is_finite()) { return None; }
    let mut root = determinant_interval(matrix)?;
    for size in part_size { root = root.mul(Interval::point(size))?; }
    if root.hi <= 0.0 { return None; }
    root.lo = root.lo.max(0.0);
    let mut result = CylinderIntersectionBounds { lower: 0.0, upper: 0.0, visited: 0, cancelled: false };
    let mut queue = std::collections::BinaryHeap::new();
    queue.push((std::cmp::Reverse(0_u16), 0_u64, CylinderCell { index: [0; 3], depth: [0; 3] }));
    let mut sequence = 0_u64;
    let limit = budget.min(CYLINDER_INTERSECTION_MAX_CELLS);
    while let Some((_, _, cell)) = queue.pop() {
        let depth: i32 = cell.depth.iter().map(|&d| d as i32).sum();
        let volume = root.mul(Interval::point(2.0_f64.powi(-depth)))?;
        if result.visited >= limit || result.cancelled || should_cancel() {
            if result.visited < limit { result.cancelled = true; }
            result.upper = Interval::point(result.upper).add(Interval::point(volume.hi))?.hi;
            continue;
        }
        result.visited += 1;
        let axes = cell_axes(cell, part_size, translation, matrix)?;
        let (z_inside, z_outside, radial_inside, radial_outside) = cell_class(axes, radius, height)?;
        if z_outside || radial_outside { continue; }
        if z_inside && radial_inside {
            result.lower = Interval::point(result.lower).add(Interval::point(volume.lo.max(0.0)))?.lo.max(0.0);
            result.upper = Interval::point(result.upper).add(Interval::point(volume.hi))?.hi;
            continue;
        }
        let mut choice = None;
        for i in 0..3 {
            if cell.depth[i] >= 30 { continue; }
            let radial = if radial_inside { 0.0 } else { matrix[0][i].abs() + matrix[1][i].abs() };
            let vertical = if z_inside { 0.0 } else { matrix[2][i].abs() };
            let score = part_size[i] * 2.0_f64.powi(-(cell.depth[i] as i32)) * (radial + vertical);
            if !score.is_finite() { return None; }
            if score > 0.0 && choice.is_none_or(|(_, best)| score > best) { choice = Some((i, score)); }
        }
        if let Some((axis, _)) = choice {
            let mut first = cell; let mut second = cell;
            first.depth[axis] += 1; second.depth[axis] += 1;
            first.index[axis] *= 2; second.index[axis] = first.index[axis] + 1;
            sequence += 1; queue.push((std::cmp::Reverse((depth + 1) as u16), sequence, first));
            sequence += 1; queue.push((std::cmp::Reverse((depth + 1) as u16), sequence, second));
        } else {
            result.upper = Interval::point(result.upper).add(Interval::point(volume.hi))?.hi;
        }
    }
    result.upper = result.upper.min(root.hi);
    if let Some(cap) = Interval::point(next_float(22.0 / 7.0, true)).mul(Interval::point(radius)).and_then(|v| v.mul(Interval::point(radius))).and_then(|v| v.mul(Interval::point(height))) {
        result.upper = result.upper.min(cap.hi);
    }
    (result.lower.is_finite() && result.upper.is_finite() && result.lower <= result.upper).then_some(result)
}
