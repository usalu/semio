//! 🧭️ The one axis convention of the lowpoly artifact: documents are y-up (primitives, glTF and OBJ), every 3D view and
//! picture is z-up. A document point `(x, y, z)` is shown at `(x, -z, y)`; these functions are the only conversion.

const HALF: f64 = std::f64::consts::FRAC_1_SQRT_2;

/// 👁️ A document point or direction in view space.
pub fn to_view<T: Copy + std::ops::Neg<Output = T>>([x, y, z]: [T; 3]) -> [T; 3] {
    [x, -z, y]
}

/// 📄️ A view point or direction in document space, the inverse of [`to_view`].
pub fn from_view<T: Copy + std::ops::Neg<Output = T>>([x, y, z]: [T; 3]) -> [T; 3] {
    [x, z, -y]
}

/// 📏️ Per-axis view scale factors as document factors (a sign never flips a factor).
pub fn scale_from_view<T: Copy>([x, y, z]: [T; 3]) -> [T; 3] {
    [x, z, y]
}

/// 🌀️ The instance rotation that stands a document-space mesh up in the view: the object rotation `q` (x, y, z, w)
/// followed by a quarter turn about x.
pub fn view_rotation(q: [f64; 4]) -> [f64; 4] {
    [HALF * (q[0] + q[3]), HALF * (q[1] - q[2]), HALF * (q[2] + q[1]), HALF * (q[3] - q[0])]
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
