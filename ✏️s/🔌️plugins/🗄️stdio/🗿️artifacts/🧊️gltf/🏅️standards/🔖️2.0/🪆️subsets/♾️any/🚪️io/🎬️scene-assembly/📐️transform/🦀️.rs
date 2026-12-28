//! 📐️ Column-major matrix arithmetic and the one conversion between the Y-up glTF frame and the Z-up scene frame.

use super::{GltfFinding, GltfSeverity, GltfTransform};
use crate::standards::v2_0::subsets::any::schema::snapshot::GltfNode;
use crate::standards::v2_0::subsets::any::schema::snapshot_root::GltfSnapshot;

pub(super) type Matrix4 = [f64; 16];

pub(super) const IDENTITY: Matrix4 = [1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0];
/// 🧭️ Rx(+90°): scene = frame · glTF.
pub(super) const FRAME: Matrix4 = [1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, -1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0];
const FRAME_INVERSE: Matrix4 = [1.0, 0.0, 0.0, 0.0, 0.0, 0.0, -1.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0];

pub(super) fn product(left: &Matrix4, right: &Matrix4) -> Matrix4 {
    std::array::from_fn(|index| (0..4).map(|k| left[k * 4 + index % 4] * right[(index / 4) * 4 + k]).sum())
}

/// 🚚️ A glTF-frame matrix expressed in the scene frame.
pub fn to_scene(matrix: [f64; 16]) -> [f64; 16] {
    product(&FRAME, &matrix)
}

/// 🚛️ A scene-frame matrix expressed in the glTF frame.
pub fn from_scene(matrix: [f64; 16]) -> [f64; 16] {
    product(&FRAME_INVERSE, &matrix)
}

pub(super) fn compose(translation: [f64; 3], rotation: [f64; 4], scale: [f64; 3]) -> Matrix4 {
    let [qx, qy, qz, qw] = rotation;
    let [sx, sy, sz] = scale;
    let [tx, ty, tz] = translation;
    [
        (1.0 - 2.0 * (qy * qy + qz * qz)) * sx, 2.0 * (qx * qy + qz * qw) * sx, 2.0 * (qx * qz - qy * qw) * sx, 0.0,
        2.0 * (qx * qy - qz * qw) * sy, (1.0 - 2.0 * (qx * qx + qz * qz)) * sy, 2.0 * (qy * qz + qx * qw) * sy, 0.0,
        2.0 * (qx * qz + qy * qw) * sz, 2.0 * (qy * qz - qx * qw) * sz, (1.0 - 2.0 * (qx * qx + qy * qy)) * sz, 0.0,
        tx, ty, tz, 1.0,
    ]
}

pub(super) fn node_matrix(node: &GltfNode) -> Matrix4 {
    let matrix = node.matrix.unwrap_or_else(|| compose(node.translation.unwrap_or([0.0; 3]), node.rotation.unwrap_or([0.0, 0.0, 0.0, 1.0]), node.scale.unwrap_or([1.0; 3])));
    if matrix.iter().all(|value| value.is_finite()) { matrix } else { IDENTITY }
}

/// ✂️ Splits a matrix into translation, rotation and scale; `false` marks shear or a degenerate axis.
pub(super) fn decompose(matrix: &Matrix4) -> ([f64; 3], [f64; 4], [f64; 3], bool) {
    let translation = [matrix[12], matrix[13], matrix[14]];
    let mut axes: [[f64; 3]; 3] = std::array::from_fn(|column| std::array::from_fn(|row| matrix[column * 4 + row]));
    let mut scale: [f64; 3] = std::array::from_fn(|column| axes[column].iter().map(|value| value * value).sum::<f64>().sqrt());
    let determinant = axes[0][0] * (axes[1][1] * axes[2][2] - axes[2][1] * axes[1][2]) - axes[1][0] * (axes[0][1] * axes[2][2] - axes[2][1] * axes[0][2]) + axes[2][0] * (axes[0][1] * axes[1][2] - axes[1][1] * axes[0][2]);
    if determinant < 0.0 {
        scale[0] = -scale[0];
    }
    if scale.iter().any(|value| value.abs() < 1e-12) {
        return (translation, [0.0, 0.0, 0.0, 1.0], scale, false);
    }
    for (axis, length) in axes.iter_mut().zip(scale) {
        axis.iter_mut().for_each(|value| *value /= length);
    }
    let dot = |a: [f64; 3], b: [f64; 3]| a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
    let orthogonal = dot(axes[0], axes[1]).abs() < 1e-6 && dot(axes[0], axes[2]).abs() < 1e-6 && dot(axes[1], axes[2]).abs() < 1e-6;
    let [[m00, m10, m20], [m01, m11, m21], [m02, m12, m22]] = axes;
    let trace = m00 + m11 + m22;
    let quaternion = if trace > 0.0 {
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
    (translation, quaternion, scale, orthogonal)
}

fn invert_affine(m: &Matrix4) -> Option<Matrix4> {
    let cofactor = |a: usize, b: usize, c: usize, d: usize| m[a] * m[b] - m[c] * m[d];
    let c00 = cofactor(5, 10, 9, 6);
    let c01 = cofactor(9, 2, 1, 10);
    let c02 = cofactor(1, 6, 5, 2);
    let determinant = m[0] * c00 + m[4] * c01 + m[8] * c02;
    if !determinant.is_finite() || determinant.abs() < 1e-20 {
        return None;
    }
    let d = 1.0 / determinant;
    let mut out = IDENTITY;
    out[0] = c00 * d;
    out[1] = c01 * d;
    out[2] = c02 * d;
    out[4] = cofactor(8, 6, 4, 10) * d;
    out[5] = cofactor(0, 10, 8, 2) * d;
    out[6] = cofactor(4, 2, 0, 6) * d;
    out[8] = cofactor(4, 9, 8, 5) * d;
    out[9] = cofactor(8, 1, 0, 9) * d;
    out[10] = cofactor(0, 5, 4, 1) * d;
    for row in 0..3 {
        out[12 + row] = -(out[row] * m[12] + out[4 + row] * m[13] + out[8 + row] * m[14]);
    }
    Some(out)
}

/// 👪️ The first parent of every node; a node that closes a cycle gets none.
pub(super) fn parents(snapshot: &GltfSnapshot) -> Vec<Option<usize>> {
    let nodes = &snapshot.document.nodes;
    let mut parents = vec![None; nodes.len()];
    for (index, node) in nodes.iter().enumerate() {
        for child in &node.children {
            if *child < nodes.len() && *child != index && parents[*child].is_none() {
                parents[*child] = Some(index);
            }
        }
    }
    let mut state = vec![0u8; nodes.len()];
    for start in 0..nodes.len() {
        let mut path = Vec::new();
        let mut at = Some(start);
        while let Some(index) = at.filter(|index| state[*index] == 0) {
            state[index] = 1;
            path.push(index);
            at = parents[index];
        }
        if let (Some(index), Some(last)) = (at, path.last()) {
            if state[index] == 1 {
                parents[*last] = None;
            }
        }
        path.iter().for_each(|index| state[*index] = 2);
    }
    parents
}

/// 🧮️ The local transform that places `node` at the scene-frame matrix `world`.
pub fn local_from_world(snapshot: &GltfSnapshot, node: usize, world: [f64; 16]) -> Result<GltfTransform, GltfFinding> {
    let pointer = format!("/nodes/{node}");
    let fail = |code, en, de| GltfFinding::new(GltfSeverity::Error, code, pointer.clone(), en, de);
    if node >= snapshot.document.nodes.len() {
        return Err(fail("missing-reference", "The node does not exist.", "Der Knoten existiert nicht."));
    }
    if !world.iter().all(|value| value.is_finite()) {
        return Err(fail("invalid-transform", "The transform is not finite.", "Die Transformation ist nicht endlich."));
    }
    let parents = parents(snapshot);
    let mut parent_world = IDENTITY;
    let mut at = parents[node];
    while let Some(index) = at {
        parent_world = product(&node_matrix(&snapshot.document.nodes[index]), &parent_world);
        at = parents[index];
    }
    let inverse = invert_affine(&parent_world).ok_or_else(|| fail("singular-parent", "A parent transform cannot be inverted (zero scale).", "Eine Elterntransformation ist nicht umkehrbar (Skalierung null)."))?;
    let local = product(&inverse, &from_scene(world));
    let (translation, rotation, scale, exact) = decompose(&local);
    let snap = |value: f64| if value.abs() < 1e-12 { 0.0 } else { value };
    Ok(if exact { GltfTransform::Trs { translation: translation.map(snap), rotation: rotation.map(snap), scale: scale.map(snap) } } else { GltfTransform::Matrix { matrix: local.map(snap) } })
}
