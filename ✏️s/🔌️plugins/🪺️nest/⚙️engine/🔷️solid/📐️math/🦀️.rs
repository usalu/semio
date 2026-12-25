//! 📐️ Vectors, unit quaternions and axis aligned boxes of the spatial engine. Only the four basic
//! operations and square roots are used, so results are bit identical on every platform.

/// 🧮️ A point or direction, z up.
pub type V3 = [f64; 3];

/// ➕️ Sum.
#[inline]
pub fn add(a: V3, b: V3) -> V3 {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}

/// ➖️ Difference.
#[inline]
pub fn sub(a: V3, b: V3) -> V3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

/// ✖️ Scaled vector.
#[inline]
pub fn scale(a: V3, s: f64) -> V3 {
    [a[0] * s, a[1] * s, a[2] * s]
}

/// ⚫️ Dot product.
#[inline]
pub fn dot(a: V3, b: V3) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

/// ❎️ Cross product.
#[inline]
pub fn cross(a: V3, b: V3) -> V3 {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}

/// 📏️ Euclidean length.
#[inline]
pub fn length(a: V3) -> f64 {
    dot(a, a).sqrt()
}

/// 🔄️ A unit quaternion `[w, x, y, z]`.
pub type Quat = [f64; 4];

/// 🆔️ No rotation.
pub const IDENTITY: Quat = [1.0, 0.0, 0.0, 0.0];

/// 🧵️ Composition: first `b`, then `a`.
#[inline]
pub fn compose(a: Quat, b: Quat) -> Quat {
    [
        a[0] * b[0] - a[1] * b[1] - a[2] * b[2] - a[3] * b[3],
        a[0] * b[1] + a[1] * b[0] + a[2] * b[3] - a[3] * b[2],
        a[0] * b[2] - a[1] * b[3] + a[2] * b[0] + a[3] * b[1],
        a[0] * b[3] + a[1] * b[2] - a[2] * b[1] + a[3] * b[0],
    ]
}

/// 📐️ Unit length copy; the identity for a degenerate input.
#[inline]
pub fn normalized(q: Quat) -> Quat {
    let n = (q[0] * q[0] + q[1] * q[1] + q[2] * q[2] + q[3] * q[3]).sqrt();
    if !n.is_finite() || n < 1e-12 {
        return IDENTITY;
    }
    [q[0] / n, q[1] / n, q[2] / n, q[3] / n]
}

/// 🔢️ Row major rotation matrix; entries within 1e-12 of -1, 0 or 1 are snapped so that quarter
/// turns map boxes exactly.
pub fn matrix(q: Quat) -> [V3; 3] {
    let [w, x, y, z] = normalized(q);
    let mut m = [
        [1.0 - 2.0 * (y * y + z * z), 2.0 * (x * y - w * z), 2.0 * (x * z + w * y)],
        [2.0 * (x * y + w * z), 1.0 - 2.0 * (x * x + z * z), 2.0 * (y * z - w * x)],
        [2.0 * (x * z - w * y), 2.0 * (y * z + w * x), 1.0 - 2.0 * (x * x + y * y)],
    ];
    for row in &mut m {
        for v in row {
            for exact in [-1.0, 0.0, 1.0] {
                if (*v - exact).abs() < 1e-12 {
                    *v = exact;
                }
            }
        }
    }
    m
}

/// 🌀️ Rotates `v` by the matrix `m`.
#[inline]
pub fn rotate(m: &[V3; 3], v: V3) -> V3 {
    [dot(m[0], v), dot(m[1], v), dot(m[2], v)]
}

/// 📦️ An axis aligned box.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Aabb {
    pub min: V3,
    pub max: V3,
}

impl Aabb {
    /// 🫙️ The empty box, neutral under `include`.
    pub const EMPTY: Self = Self { min: [f64::INFINITY; 3], max: [f64::NEG_INFINITY; 3] };

    /// ➕️ Grows to contain `p`.
    #[inline]
    pub fn include(&mut self, p: V3) {
        for i in 0..3 {
            self.min[i] = self.min[i].min(p[i]);
            self.max[i] = self.max[i].max(p[i]);
        }
    }

    /// 🔗️ Smallest box holding both.
    #[inline]
    pub fn union(mut self, other: Self) -> Self {
        self.include(other.min);
        self.include(other.max);
        self
    }

    /// 🚚️ Translated copy.
    #[inline]
    pub fn shifted(&self, t: V3) -> Self {
        Self { min: add(self.min, t), max: add(self.max, t) }
    }

    /// 📏️ Edge lengths.
    #[inline]
    pub fn size(&self) -> V3 {
        sub(self.max, self.min)
    }

    /// 🎯️ Centre point.
    #[inline]
    pub fn centre(&self) -> V3 {
        scale(add(self.min, self.max), 0.5)
    }

    /// 🧊️ Volume.
    #[inline]
    pub fn volume(&self) -> f64 {
        let s = self.size();
        s[0] * s[1] * s[2]
    }

    /// ↔️ Euclidean distance between two boxes, zero when they touch or overlap.
    #[inline]
    pub fn distance(&self, other: &Self) -> f64 {
        let mut sum = 0.0;
        for i in 0..3 {
            let gap = (other.min[i] - self.max[i]).max(self.min[i] - other.max[i]).max(0.0);
            sum += gap * gap;
        }
        sum.sqrt()
    }

    /// 💥️ Whether the interiors intersect by more than `tolerance` on every axis.
    #[inline]
    pub fn overlaps(&self, other: &Self, tolerance: f64) -> bool {
        (0..3).all(|i| self.max[i].min(other.max[i]) - self.min[i].max(other.min[i]) > tolerance)
    }

    /// 🧮️ Volume of the intersection.
    #[inline]
    pub fn intersection_volume(&self, other: &Self) -> f64 {
        (0..3).map(|i| (self.max[i].min(other.max[i]) - self.min[i].max(other.min[i])).max(0.0)).product()
    }
}
