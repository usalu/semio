//! 🧮️ Plane vectors, boxes and the spatial affine map that carries entity coordinates into the displayed space.

use semio_s_artifact_stdio_dwg_geometry::standards::v_ac1024::subsets::any::schema::geometry::object_axes;

pub type P = [f64; 2];
pub type P3 = [f64; 3];

pub fn add(a: P, b: P) -> P {
    [a[0] + b[0], a[1] + b[1]]
}
pub fn sub(a: P, b: P) -> P {
    [a[0] - b[0], a[1] - b[1]]
}
pub fn mul(a: P, factor: f64) -> P {
    [a[0] * factor, a[1] * factor]
}
pub fn dot(a: P, b: P) -> f64 {
    a[0] * b[0] + a[1] * b[1]
}
pub fn cross(a: P, b: P) -> f64 {
    a[0] * b[1] - a[1] * b[0]
}
pub fn length(a: P) -> f64 {
    a[0].hypot(a[1])
}
pub fn distance(a: P, b: P) -> f64 {
    length(sub(a, b))
}
pub fn unit(a: P) -> P {
    let l = length(a);
    if l > 0.0 { mul(a, 1.0 / l) } else { [1.0, 0.0] }
}
pub fn left(a: P) -> P {
    [-a[1], a[0]]
}
pub fn lerp(a: P, b: P, t: f64) -> P {
    add(a, mul(sub(b, a), t))
}
pub fn polar(angle: f64, radius: f64) -> P {
    [angle.cos() * radius, angle.sin() * radius]
}

/// 📍️ The first three finite values of a stored coordinate list, missing ones zero.
pub fn p3(values: &[f64]) -> P3 {
    std::array::from_fn(|axis| values.get(axis).copied().filter(|value| value.is_finite()).unwrap_or_default())
}

/// 📦️ An axis-aligned box `[min_x, min_y, max_x, max_y]`.
pub type Rect = [f64; 4];

pub const EMPTY: Rect = [f64::INFINITY, f64::INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY];

pub fn include(rect: &mut Rect, point: P) {
    if point[0].is_finite() && point[1].is_finite() {
        *rect = [rect[0].min(point[0]), rect[1].min(point[1]), rect[2].max(point[0]), rect[3].max(point[1])];
    }
}
pub fn union(a: Rect, b: Rect) -> Rect {
    [a[0].min(b[0]), a[1].min(b[1]), a[2].max(b[2]), a[3].max(b[3])]
}
pub fn is_empty(rect: Rect) -> bool {
    rect[0] > rect[2] || rect[1] > rect[3]
}
pub fn overlaps(a: Rect, b: Rect) -> bool {
    a[0] <= b[2] && b[0] <= a[2] && a[1] <= b[3] && b[1] <= a[3]
}
pub fn contains(outer: Rect, inner: Rect) -> bool {
    inner[0] >= outer[0] && inner[1] >= outer[1] && inner[2] <= outer[2] && inner[3] <= outer[3]
}
pub fn inside(rect: Rect, point: P) -> bool {
    point[0] >= rect[0] && point[1] >= rect[1] && point[0] <= rect[2] && point[1] <= rect[3]
}
pub fn grow(rect: Rect, by: f64) -> Rect {
    [rect[0] - by, rect[1] - by, rect[2] + by, rect[3] + by]
}

/// 🔄️ `x ↦ columns · x + translation`; the displayed plane is the XY of the result.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Affine {
    pub columns: [P3; 3],
    pub translation: P3,
}

impl Default for Affine {
    fn default() -> Self {
        Self { columns: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]], translation: [0.0; 3] }
    }
}

impl Affine {
    pub fn linear(&self, v: P3) -> P3 {
        std::array::from_fn(|row| self.columns[0][row] * v[0] + self.columns[1][row] * v[1] + self.columns[2][row] * v[2])
    }
    pub fn apply(&self, p: P3) -> P3 {
        let v = self.linear(p);
        std::array::from_fn(|row| v[row] + self.translation[row])
    }
    pub fn point(&self, p: P3) -> P {
        let v = self.apply(p);
        [v[0], v[1]]
    }
    pub fn vector(&self, p: P3) -> P {
        let v = self.linear(p);
        [v[0], v[1]]
    }
    pub fn then(&self, inner: &Affine) -> Affine {
        Affine { columns: inner.columns.map(|column| self.linear(column)), translation: self.apply(inner.translation) }
    }
    pub fn translate(by: P3) -> Self {
        Self { translation: by, ..Self::default() }
    }
    pub fn scale(by: P3) -> Self {
        Self { columns: [[by[0], 0.0, 0.0], [0.0, by[1], 0.0], [0.0, 0.0, by[2]]], translation: [0.0; 3] }
    }
    pub fn rotate_z(angle: f64) -> Self {
        let (s, c) = angle.sin_cos();
        Self { columns: [[c, s, 0.0], [-s, c, 0.0], [0.0, 0.0, 1.0]], translation: [0.0; 3] }
    }
    /// 🧭️ Object coordinate system of an extrusion direction (arbitrary axis algorithm).
    pub fn object(extrusion: &[f64]) -> Self {
        let normal = p3(extrusion);
        if normal[0] == 0.0 && normal[1] == 0.0 && normal[2] >= 0.0 {
            return Self::default();
        }
        Self { columns: object_axes(normal), translation: [0.0; 3] }
    }
    /// 📏️ Mean in-plane scale factor, for dash lengths, widths and text.
    pub fn magnification(&self) -> f64 {
        (cross(self.vector([1.0, 0.0, 0.0]), self.vector([0.0, 1.0, 0.0])).abs()).sqrt()
    }
}
