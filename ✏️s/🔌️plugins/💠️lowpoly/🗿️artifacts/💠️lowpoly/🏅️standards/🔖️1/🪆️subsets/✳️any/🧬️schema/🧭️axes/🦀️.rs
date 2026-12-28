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

/// 🔄️ Authored intrinsic XYZ Euler degrees as a document-space quaternion.
pub fn euler_degrees_to_quaternion(rotation: [f32; 3]) -> [f64; 4] {
    let [(sx, cx), (sy, cy), (sz, cz)] = rotation.map(|degrees| (f64::from(degrees).to_radians() * 0.5).sin_cos());
    [sx * cy * cz + cx * sy * sz, cx * sy * cz - sx * cy * sz, cx * cy * sz + sx * sy * cz, cx * cy * cz - sx * sy * sz]
}

/// 🧮️ Row-major basis of a unit document-space quaternion.
pub fn quaternion_rotation_rows([x, y, z, w]: [f64; 4]) -> [[f64; 3]; 3] {
    [
        [1.0 - 2.0 * (y * y + z * z), 2.0 * (x * y - z * w), 2.0 * (x * z + y * w)],
        [2.0 * (x * y + z * w), 1.0 - 2.0 * (x * x + z * z), 2.0 * (y * z - x * w)],
        [2.0 * (x * z - y * w), 2.0 * (y * z + x * w), 1.0 - 2.0 * (x * x + y * y)],
    ]
}

/// 📄️ A rotation basis as intrinsic XYZ degrees for the authored transform.
pub fn intrinsic_xyz_degrees(rows: [[f64; 3]; 3]) -> [f32; 3] {
    let cosine = rows[0][0].hypot(rows[0][1]);
    let y = rows[0][2].atan2(cosine);
    let (x, z) = if cosine > 1e-12 {
        ((-rows[1][2]).atan2(rows[2][2]), (-rows[0][1]).atan2(rows[0][0]))
    } else {
        (rows[2][1].atan2(rows[1][1]), 0.0)
    };
    [x, y, z].map(|angle| angle.to_degrees() as f32)
}

/// 🧱️ The kernel’s fixed-axis XYZ degrees for an authored intrinsic XYZ rotation.
pub(crate) fn placement_euler_degrees(rotation: [f32; 3]) -> [f32; 3] {
    let rows = quaternion_rotation_rows(euler_degrees_to_quaternion(rotation));
    let cosine = rows[0][0].hypot(rows[1][0]);
    let y = (-rows[2][0]).atan2(cosine);
    let (x, z) = if cosine > 1e-12 {
        (rows[2][1].atan2(rows[2][2]), rows[1][0].atan2(rows[0][0]))
    } else {
        ((-rows[1][2]).atan2(rows[1][1]), 0.0)
    };
    [x, y, z].map(|angle| angle.to_degrees() as f32)
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
