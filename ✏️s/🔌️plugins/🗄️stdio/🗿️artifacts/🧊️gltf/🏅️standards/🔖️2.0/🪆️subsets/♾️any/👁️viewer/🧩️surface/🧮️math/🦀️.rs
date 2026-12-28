//! 🧮️ Node transforms in glTF space: column-major 4×4 matrices, TRS composition and decomposition, XYZ Euler angles in degrees.

use semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::schema::snapshot::{GltfDocument, GltfNode};

/// 🧱️ A column-major 4×4 matrix.
pub type Matrix = [f64; 16];

pub const IDENTITY: Matrix = [1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0];

/// ✖️ `left · right`.
pub fn multiply(left: &Matrix, right: &Matrix) -> Matrix {
    std::array::from_fn(|at| (0..4).map(|k| left[k * 4 + at % 4] * right[(at / 4) * 4 + k]).sum())
}

/// 🔁️ The inverse of an affine matrix, `None` when its linear part is singular.
pub fn invert_affine(m: &Matrix) -> Option<Matrix> {
    let (a, b, c, d, e, f, g, h, i) = (m[0], m[4], m[8], m[1], m[5], m[9], m[2], m[6], m[10]);
    let determinant = a * (e * i - f * h) - b * (d * i - f * g) + c * (d * h - e * g);
    if !determinant.is_finite() || determinant.abs() < 1e-18 {
        return None;
    }
    let s = 1.0 / determinant;
    let linear = [(e * i - f * h) * s, (f * g - d * i) * s, (d * h - e * g) * s, (c * h - b * i) * s, (a * i - c * g) * s, (b * g - a * h) * s, (b * f - c * e) * s, (c * d - a * f) * s, (a * e - b * d) * s];
    let t = [m[12], m[13], m[14]];
    let moved: [f64; 3] = std::array::from_fn(|row| -(linear[row] * t[0] + linear[3 + row] * t[1] + linear[6 + row] * t[2]));
    Some([linear[0], linear[1], linear[2], 0.0, linear[3], linear[4], linear[5], 0.0, linear[6], linear[7], linear[8], 0.0, moved[0], moved[1], moved[2], 1.0])
}

/// 🧩️ `T(translation) · R(rotation) · S(scale)` with `rotation` a unit quaternion `[x, y, z, w]`.
pub fn compose(translation: [f64; 3], rotation: [f64; 4], scale: [f64; 3]) -> Matrix {
    let [x, y, z, w] = rotation;
    let (xx, yy, zz, xy, xz, yz, wx, wy, wz) = (x * x, y * y, z * z, x * y, x * z, y * z, w * x, w * y, w * z);
    let [sx, sy, sz] = scale;
    [
        (1.0 - 2.0 * (yy + zz)) * sx, 2.0 * (xy + wz) * sx, 2.0 * (xz - wy) * sx, 0.0,
        2.0 * (xy - wz) * sy, (1.0 - 2.0 * (xx + zz)) * sy, 2.0 * (yz + wx) * sy, 0.0,
        2.0 * (xz + wy) * sz, 2.0 * (yz - wx) * sz, (1.0 - 2.0 * (xx + yy)) * sz, 0.0,
        translation[0], translation[1], translation[2], 1.0,
    ]
}

/// ✂️ Translation, rotation and scale of an affine matrix; a mirrored matrix carries the sign on X.
pub fn decompose(m: &Matrix) -> ([f64; 3], [f64; 4], [f64; 3]) {
    let column = |at: usize| [m[at * 4], m[at * 4 + 1], m[at * 4 + 2]];
    let length = |v: [f64; 3]| (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
    let determinant = m[0] * (m[5] * m[10] - m[6] * m[9]) - m[4] * (m[1] * m[10] - m[2] * m[9]) + m[8] * (m[1] * m[6] - m[2] * m[5]);
    let mut scale = [length(column(0)), length(column(1)), length(column(2))];
    if determinant < 0.0 {
        scale[0] = -scale[0];
    }
    let axis: [[f64; 3]; 3] = std::array::from_fn(|at| if scale[at] == 0.0 { std::array::from_fn(|row| f64::from(u8::from(row == at))) } else { column(at).map(|v| v / scale[at]) });
    ([m[12], m[13], m[14]], quaternion_of_basis(axis), scale)
}

fn quaternion_of_basis(c: [[f64; 3]; 3]) -> [f64; 4] {
    let (m00, m10, m20, m01, m11, m21, m02, m12, m22) = (c[0][0], c[0][1], c[0][2], c[1][0], c[1][1], c[1][2], c[2][0], c[2][1], c[2][2]);
    let trace = m00 + m11 + m22;
    let q = if trace > 0.0 {
        let s = 0.5 / (trace + 1.0).sqrt();
        [(m21 - m12) * s, (m02 - m20) * s, (m10 - m01) * s, 0.25 / s]
    } else if m00 > m11 && m00 > m22 {
        let s = 2.0 * (1.0 + m00 - m11 - m22).sqrt();
        [0.25 * s, (m01 + m10) / s, (m02 + m20) / s, (m21 - m12) / s]
    } else if m11 > m22 {
        let s = 2.0 * (1.0 + m11 - m00 - m22).sqrt();
        [(m01 + m10) / s, 0.25 * s, (m12 + m21) / s, (m02 - m20) / s]
    } else {
        let s = 2.0 * (1.0 + m22 - m00 - m11).sqrt();
        [(m02 + m20) / s, (m12 + m21) / s, 0.25 * s, (m10 - m01) / s]
    };
    normalize(q)
}

/// 📐️ A unit quaternion; a degenerate one becomes the identity.
pub fn normalize(q: [f64; 4]) -> [f64; 4] {
    let length = q.iter().map(|v| v * v).sum::<f64>().sqrt();
    if length.is_finite() && length > 1e-12 { q.map(|v| v / length) } else { [0.0, 0.0, 0.0, 1.0] }
}

/// 🌀️ The quaternion of `angle` radians about `axis`.
pub fn axis_angle(axis: [f64; 3], angle: f64) -> [f64; 4] {
    let length = axis.iter().map(|v| v * v).sum::<f64>().sqrt();
    if length < 1e-12 {
        return [0.0, 0.0, 0.0, 1.0];
    }
    let (sine, cosine) = (angle / 2.0).sin_cos();
    normalize([axis[0] / length * sine, axis[1] / length * sine, axis[2] / length * sine, cosine])
}

/// 🧭️ XYZ-order Euler angles in degrees of a quaternion (three.js `Euler` order `XYZ`).
pub fn euler_of(q: [f64; 4]) -> [f64; 3] {
    let m = compose([0.0; 3], normalize(q), [1.0; 3]);
    let sine = m[8].clamp(-1.0, 1.0);
    let y = sine.asin();
    let (x, z) = if sine.abs() < 0.999_999_9 { ((-m[9]).atan2(m[10]), (-m[4]).atan2(m[0])) } else { (m[6].atan2(m[5]), 0.0) };
    [x, y, z].map(f64::to_degrees)
}

/// 🧭️ The quaternion of XYZ-order Euler angles in degrees.
pub fn quaternion_of_euler(degrees: [f64; 3]) -> [f64; 4] {
    let [(s1, c1), (s2, c2), (s3, c3)] = degrees.map(|v| (v.to_radians() / 2.0).sin_cos());
    [s1 * c2 * c3 + c1 * s2 * s3, c1 * s2 * c3 - s1 * c2 * s3, c1 * c2 * s3 + s1 * s2 * c3, c1 * c2 * c3 - s1 * s2 * s3]
}

/// 📍️ A node's local matrix.
pub fn local_matrix(node: &GltfNode) -> Matrix {
    node.matrix.unwrap_or_else(|| compose(node.translation.unwrap_or([0.0; 3]), node.rotation.unwrap_or([0.0, 0.0, 0.0, 1.0]), node.scale.unwrap_or([1.0; 3])))
}

/// 👪️ The parent of every node; the first parent wins in a malformed file.
pub fn parents(document: &GltfDocument) -> Vec<Option<usize>> {
    let mut parents = vec![None; document.nodes.len()];
    for (parent, node) in document.nodes.iter().enumerate() {
        for child in &node.children {
            if let Some(slot) = parents.get_mut(*child).filter(|slot| slot.is_none()) {
                *slot = Some(parent);
            }
        }
    }
    parents
}

/// 🌍️ The node's matrix in glTF world space; a parent cycle stops the walk.
pub fn world_matrix(document: &GltfDocument, parents: &[Option<usize>], node: usize) -> Matrix {
    let mut matrix = document.nodes.get(node).map_or(IDENTITY, local_matrix);
    let mut at = node;
    for _ in 0..parents.len() {
        let Some(parent) = parents.get(at).copied().flatten() else { break };
        matrix = multiply(&local_matrix(&document.nodes[parent]), &matrix);
        at = parent;
    }
    matrix
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
