//! 📐️ Plane chart mathematics of texture unwrapping: the budgeted least squares conformal solve, smallest rectangles and the skyline packer.
//!
//! 🔗️ [Least squares conformal maps](https://doi.org/10.1145/566654.566590) · [Skyline packing](https://github.com/juj/RectangleBinPack)

use semio_framework_3d_mesh_contract::Vec3;

/// 📦️ The most elements one unit of surface work visits.
pub const CHUNK: usize = 256;

/// 🔢️ A complex number or a point of the texture plane.
pub type Complex = [f64; 2];

fn product(a: Complex, b: Complex) -> Complex {
    [a[0] * b[0] - a[1] * b[1], a[0] * b[1] + a[1] * b[0]]
}

fn conjugate_product(a: Complex, b: Complex) -> Complex {
    [a[0] * b[0] + a[1] * b[1], a[0] * b[1] - a[1] * b[0]]
}

fn combine(a: Complex, scale: f64, b: Complex) -> Complex {
    [a[0] + scale * b[0], a[1] + scale * b[1]]
}

/// 🔺️ One triangle of an island with its conformal weights.
#[derive(semio_framework_value::RetireOwned)]
pub struct Triangle {
    pub corners: [usize; 3],
    pub weights: [Complex; 3],
    pub points: [usize; 3],
}

/// 🧮️ The budgeted conjugate gradient solve of one island.
#[derive(semio_framework_value::RetireOwned)]
pub struct Solve {
    pub triangles: Vec<Triangle>,
    pins: [usize; 2],
    scale: f64,
    diagonal: Vec<f64>,
    pub x: Vec<Complex>,
    r: Vec<Complex>,
    p: Vec<Complex>,
    z: Vec<Complex>,
    ap: Vec<Complex>,
    stage: u8,
    cursor: usize,
    accumulator: f64,
    rz: f64,
    next: (f64, f64),
    alpha: f64,
    rr_target: f64,
    pub iterations: usize,
    pub limit: usize,
}

/// 📐️ Twice-halved signed area of a triangle in the plane.
pub fn area([a, b, c]: [Complex; 3]) -> f64 {
    ((b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0])) * 0.5
}

pub fn bounds(points: &[Complex]) -> (Complex, Complex) {
    let mut low = [f64::INFINITY; 2];
    let mut high = [f64::NEG_INFINITY; 2];
    for point in points {
        for axis in 0..2 {
            low[axis] = low[axis].min(point[axis]);
            high[axis] = high[axis].max(point[axis]);
        }
    }
    if points.is_empty() {
        return ([0.0; 2], [0.0; 2]);
    }
    (low, high)
}

pub fn centre(points: &[Complex]) -> Complex {
    let (low, high) = bounds(points);
    [(low[0] + high[0]) * 0.5, (low[1] + high[1]) * 0.5]
}

/// 🪟️ The turn (cosine, sine) under which the points have their smallest axis-aligned rectangle, wider than tall.
pub fn smallest_rectangle(points: &[Complex]) -> (f64, f64) {
    let mut sorted = points.to_vec();
    sorted.sort_by(|a, b| a[0].total_cmp(&b[0]).then(a[1].total_cmp(&b[1])));
    sorted.dedup();
    if sorted.len() < 3 {
        return (1.0, 0.0);
    }
    let turns = |a: Complex, b: Complex, c: Complex| (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0]);
    let mut hull: Vec<Complex> = Vec::new();
    for pass in 0..2 {
        let start = hull.len();
        for index in 0..sorted.len() {
            let point = sorted[if pass == 0 { index } else { sorted.len() - 1 - index }];
            while hull.len() >= start + 2 && turns(hull[hull.len() - 2], hull[hull.len() - 1], point) <= 0.0 {
                hull.pop();
            }
            hull.push(point);
        }
        hull.pop();
    }
    let mut best = (f64::INFINITY, 1.0, 0.0);
    let stride = hull.len().div_ceil(180);
    for index in (0..hull.len()).step_by(stride.max(1)) {
        let (a, b) = (hull[index], hull[(index + 1) % hull.len()]);
        let length = (b[0] - a[0]).hypot(b[1] - a[1]);
        if length <= 0.0 {
            continue;
        }
        let (cos, sin) = ((b[0] - a[0]) / length, (b[1] - a[1]) / length);
        let turned: Vec<Complex> = hull.iter().map(|point| [point[0] * cos + point[1] * sin, point[1] * cos - point[0] * sin]).collect();
        let (low, high) = bounds(&turned);
        let (width, height) = (high[0] - low[0], high[1] - low[1]);
        if width * height < best.0 {
            best = if width >= height { (width * height, cos, sin) } else { (width * height, sin, -cos) };
        }
    }
    (best.1, best.2)
}

/// ⬇️ The lowest, then leftmost, position of a `size` rectangle on the skyline of a square of side `side`.
pub fn lowest_place(skyline: &[[f64; 3]], size: Complex, side: f64) -> Option<Complex> {
    let slack = 1e-12;
    let mut best: Option<Complex> = None;
    for (index, segment) in skyline.iter().enumerate() {
        let x = segment[0];
        if x + size[0] > side + slack {
            break;
        }
        let y = skyline[index..].iter().take_while(|covered| covered[0] < x + size[0] - slack).fold(0.0_f64, |high, covered| high.max(covered[1]));
        if y + size[1] <= side + slack && best.is_none_or(|held| y < held[1] - slack) {
            best = Some([x, y]);
        }
    }
    best
}

/// ⬆️ Raises the skyline under a rectangle placed at `place`.
pub fn raise(skyline: &mut Vec<[f64; 3]>, place: Complex, size: Complex) {
    let (left, right) = (place[0], place[0] + size[0]);
    let mut next: Vec<[f64; 3]> = Vec::with_capacity(skyline.len() + 2);
    let mut placed = false;
    for &[x, y, width] in skyline.iter() {
        let end = x + width;
        if end <= left + 1e-12 || x >= right - 1e-12 {
            if x >= right - 1e-12 && !placed {
                next.push([left, place[1] + size[1], size[0]]);
                placed = true;
            }
            next.push([x, y, width]);
            continue;
        }
        if x < left - 1e-12 {
            next.push([x, y, left - x]);
        }
        if !placed {
            next.push([left, place[1] + size[1], size[0]]);
            placed = true;
        }
        if end > right + 1e-12 {
            next.push([right, y, end - right]);
        }
    }
    if !placed {
        next.push([left, place[1] + size[1], size[0]]);
    }
    *skyline = next;
}

/// 🧮️ The complex conformal weights of one triangle: the energy of its image `z` is `|w0 z0 + w1 z1 + w2 z2|²`; `None` for a degenerate triangle.
pub fn conformal_weights(corners: [Vec3; 3]) -> Option<[Complex; 3]> {
    let point = |vertex: Vec3| vertex.0.map(f64::from);
    let (p0, p1, p2) = (point(corners[0]), point(corners[1]), point(corners[2]));
    let e1 = [p1[0] - p0[0], p1[1] - p0[1], p1[2] - p0[2]];
    let v = [p2[0] - p0[0], p2[1] - p0[1], p2[2] - p0[2]];
    let length = (e1[0] * e1[0] + e1[1] * e1[1] + e1[2] * e1[2]).sqrt();
    let normal = [e1[1] * v[2] - e1[2] * v[1], e1[2] * v[0] - e1[0] * v[2], e1[0] * v[1] - e1[1] * v[0]];
    let normal_length = (normal[0] * normal[0] + normal[1] * normal[1] + normal[2] * normal[2]).sqrt();
    if length < 1e-12 || normal_length < 1e-12 * length * length {
        return None;
    }
    let x_axis = [e1[0] / length, e1[1] / length, e1[2] / length];
    let x3 = v[0] * x_axis[0] + v[1] * x_axis[1] + v[2] * x_axis[2];
    let y3 = normal_length / length;
    let root = (length * y3).sqrt();
    Some([[(x3 - length) / root, y3 / root], [-x3 / root, -y3 / root], [length / root, 0.0]])
}

impl Solve {
    pub fn new(positions: &[[f32; 3]], triangles: Vec<Triangle>) -> Self {
        let count = positions.len();
        let position = |local: usize| positions[local].map(f64::from);
        let distance = |a: usize, b: usize| (0..3).map(|axis| (position(a)[axis] - position(b)[axis]).powi(2)).sum::<f64>();
        let farthest = |from: usize| (0..count).fold(from, |best, local| if distance(from, local) > distance(from, best) { local } else { best });
        let first = if count > 0 { farthest(0) } else { 0 };
        let second = if count > 0 { farthest(first) } else { 0 };
        let pins = [first, second];
        let scale = if count > 0 { distance(first, second).sqrt() } else { 0.0 };
        let mut diagonal = vec![0.0f64; count];
        for triangle in &triangles {
            for (corner, weight) in triangle.corners.iter().zip(&triangle.weights) {
                diagonal[*corner] += weight[0] * weight[0] + weight[1] * weight[1];
            }
        }
        let zero = || vec![[0.0; 2]; count];
        let mut solve = Self { triangles, pins, scale, diagonal, x: zero(), r: zero(), p: zero(), z: zero(), ap: zero(), stage: 0, cursor: 0, accumulator: 0.0, rz: 0.0, next: (0.0, 0.0), alpha: 0.0, rr_target: 0.0, iterations: 0, limit: (4 * count).clamp(100, 20_000) };
        solve.initialise();
        solve
    }

    fn free(&self, local: usize) -> bool {
        local != self.pins[0] && local != self.pins[1] && self.diagonal[local] > 0.0
    }

    fn initialise(&mut self) {
        let count = self.x.len();
        let mut pinned = vec![[0.0f64; 2]; count];
        if self.pins[1] != self.pins[0] {
            pinned[self.pins[1]] = [1.0, 0.0];
        }
        let mut right = vec![[0.0f64; 2]; count];
        for triangle in &self.triangles {
            let sum = (0..3).fold([0.0; 2], |sum, k| combine(sum, 1.0, product(triangle.weights[k], pinned[triangle.corners[k]])));
            for k in 0..3 {
                right[triangle.corners[k]] = combine(right[triangle.corners[k]], -1.0, conjugate_product(triangle.weights[k], sum));
            }
        }
        let mut rz = 0.0;
        let mut rr = 0.0;
        for local in 0..count {
            if !self.free(local) {
                continue;
            }
            self.r[local] = right[local];
            self.z[local] = [right[local][0] / self.diagonal[local], right[local][1] / self.diagonal[local]];
            self.p[local] = self.z[local];
            rz += right[local][0] * self.z[local][0] + right[local][1] * self.z[local][1];
            rr += right[local][0] * right[local][0] + right[local][1] * right[local][1];
        }
        self.rz = rz;
        self.rr_target = rr * 1e-18;
        self.stage = if rr == 0.0 { 4 } else { 0 };
    }

    /// 🔁️ One unit of the conjugate gradient solve; true once the island is solved.
    pub fn advance(&mut self) -> bool {
        let count = self.x.len();
        match self.stage {
            0 => {
                let end = (self.cursor + CHUNK).min(self.triangles.len());
                for triangle in &self.triangles[self.cursor..end] {
                    let masked = |k: usize| {
                        let local = triangle.corners[k];
                        if local != self.pins[0] && local != self.pins[1] && self.diagonal[local] > 0.0 { self.p[local] } else { [0.0; 2] }
                    };
                    let sum = (0..3).fold([0.0; 2], |sum, k| combine(sum, 1.0, product(triangle.weights[k], masked(k))));
                    for k in 0..3 {
                        let local = triangle.corners[k];
                        self.ap[local] = combine(self.ap[local], 1.0, conjugate_product(triangle.weights[k], sum));
                    }
                }
                self.cursor = end;
                if self.cursor == self.triangles.len() {
                    self.stage = 1;
                    self.cursor = 0;
                    self.accumulator = 0.0;
                }
            }
            1 => {
                let end = (self.cursor + CHUNK).min(count);
                for local in self.cursor..end {
                    if self.free(local) {
                        self.accumulator += self.p[local][0] * self.ap[local][0] + self.p[local][1] * self.ap[local][1];
                    }
                }
                self.cursor = end;
                if self.cursor == count {
                    if self.accumulator <= 0.0 || !self.accumulator.is_finite() {
                        return true;
                    }
                    self.alpha = self.rz / self.accumulator;
                    self.stage = 2;
                    self.cursor = 0;
                    self.accumulator = 0.0;
                    self.next = (0.0, 0.0);
                }
            }
            2 => {
                let end = (self.cursor + CHUNK).min(count);
                let (mut rz, mut rr) = (self.next.0, self.next.1);
                for local in self.cursor..end {
                    if !self.free(local) {
                        continue;
                    }
                    self.x[local] = combine(self.x[local], self.alpha, self.p[local]);
                    self.r[local] = combine(self.r[local], -self.alpha, self.ap[local]);
                    self.z[local] = [self.r[local][0] / self.diagonal[local], self.r[local][1] / self.diagonal[local]];
                    rz += self.r[local][0] * self.z[local][0] + self.r[local][1] * self.z[local][1];
                    rr += self.r[local][0] * self.r[local][0] + self.r[local][1] * self.r[local][1];
                }
                self.next = (rz, rr);
                self.cursor = end;
                if self.cursor == count {
                    self.iterations += 1;
                    if rr <= self.rr_target || self.iterations >= self.limit || !rz.is_finite() {
                        return true;
                    }
                    self.alpha = rz / self.rz;
                    self.rz = rz;
                    self.stage = 3;
                    self.cursor = 0;
                }
            }
            3 => {
                let end = (self.cursor + CHUNK).min(count);
                for local in self.cursor..end {
                    self.p[local] = if self.free(local) { combine(self.z[local], self.alpha, self.p[local]) } else { [0.0; 2] };
                    self.ap[local] = [0.0; 2];
                }
                self.cursor = end;
                if self.cursor == count {
                    self.stage = 0;
                    self.cursor = 0;
                }
            }
            _ => return true,
        }
        false
    }

    pub fn coordinates(&self) -> Vec<Complex> {
        let scale = if self.scale > 0.0 { self.scale } else { 1.0 };
        (0..self.x.len())
            .map(|local| {
                let value = if local == self.pins[1] && self.pins[1] != self.pins[0] { [1.0, 0.0] } else { self.x[local] };
                [value[0] * scale, value[1] * scale]
            })
            .collect()
    }
}
