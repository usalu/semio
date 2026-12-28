//! 📐️ Column-major local and world matrices of nodes, and the transform that keeps a node in place under another parent.

use super::{kinds, refuse, GltfCompositeError, GltfMutation, GltfNodeTransform};
use semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::schema::snapshot::*;

pub(super) type Matrix = [f64; 16];

pub(super) const IDENTITY: Matrix = [1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0];

pub(super) fn multiply(left: &Matrix, right: &Matrix) -> Matrix {
    std::array::from_fn(|index| (0..4).map(|k| left[k * 4 + index % 4] * right[(index / 4) * 4 + k]).sum())
}

fn compose(translation: [f64; 3], rotation: [f64; 4], scale: [f64; 3]) -> Matrix {
    let [x, y, z, w] = rotation;
    let [sx, sy, sz] = scale;
    let [tx, ty, tz] = translation;
    [
        (1.0 - 2.0 * (y * y + z * z)) * sx, 2.0 * (x * y + z * w) * sx, 2.0 * (x * z - y * w) * sx, 0.0,
        2.0 * (x * y - z * w) * sy, (1.0 - 2.0 * (x * x + z * z)) * sy, 2.0 * (y * z + x * w) * sy, 0.0,
        2.0 * (x * z + y * w) * sz, 2.0 * (y * z - x * w) * sz, (1.0 - 2.0 * (x * x + y * y)) * sz, 0.0,
        tx, ty, tz, 1.0,
    ]
}

pub(super) fn local(node: &GltfNode) -> Matrix {
    node.matrix.unwrap_or_else(|| compose(node.translation.unwrap_or([0.0; 3]), node.rotation.unwrap_or([0.0, 0.0, 0.0, 1.0]), node.scale.unwrap_or([1.0; 3])))
}

/// 🌍️ The world matrix of `node` in a forest described by `parents`.
pub(super) fn world(document: &GltfDocument, parents: &[Option<usize>], node: usize) -> Matrix {
    let mut matrix = local(&document.nodes[node]);
    let mut at = parents[node];
    while let Some(index) = at {
        matrix = multiply(&local(&document.nodes[index]), &matrix);
        at = parents[index];
    }
    matrix
}

/// 🔁️ The inverse of an affine matrix, `None` when an axis has no extent.
pub(super) fn invert(m: &Matrix) -> Option<Matrix> {
    let cofactor = |a: usize, b: usize, c: usize, d: usize| m[a] * m[b] - m[c] * m[d];
    let (c0, c1, c2) = (cofactor(5, 10, 9, 6), cofactor(9, 2, 1, 10), cofactor(1, 6, 5, 2));
    let determinant = m[0] * c0 + m[4] * c1 + m[8] * c2;
    if !determinant.is_finite() || determinant.abs() < 1e-20 {
        return None;
    }
    let d = 1.0 / determinant;
    let mut out = IDENTITY;
    (out[0], out[1], out[2]) = (c0 * d, c1 * d, c2 * d);
    (out[4], out[5], out[6]) = (cofactor(8, 6, 4, 10) * d, cofactor(0, 10, 8, 2) * d, cofactor(4, 2, 0, 6) * d);
    (out[8], out[9], out[10]) = (cofactor(4, 9, 8, 5) * d, cofactor(8, 1, 0, 9) * d, cofactor(0, 5, 4, 1) * d);
    for row in 0..3 {
        out[12 + row] = -(out[row] * m[12] + out[4 + row] * m[13] + out[8 + row] * m[14]);
    }
    Some(out)
}

fn close(a: &Matrix, b: &Matrix) -> bool {
    let size = a.iter().chain(b).fold(1.0_f64, |size, value| size.max(value.abs()));
    a.iter().zip(b).all(|(a, b)| (a - b).abs() <= 1e-9 * size)
}

/// ✂️ `matrix` as translation, rotation and scale; `None` when it shears or has a flat axis.
pub(super) fn decompose(matrix: &Matrix) -> Option<([f64; 3], [f64; 4], [f64; 3])> {
    let translation = [matrix[12], matrix[13], matrix[14]];
    let mut axes: [[f64; 3]; 3] = std::array::from_fn(|column| std::array::from_fn(|row| matrix[column * 4 + row]));
    let mut scale: [f64; 3] = std::array::from_fn(|column| axes[column].iter().map(|value| value * value).sum::<f64>().sqrt());
    let determinant = axes[0][0] * (axes[1][1] * axes[2][2] - axes[2][1] * axes[1][2]) - axes[1][0] * (axes[0][1] * axes[2][2] - axes[2][1] * axes[0][2]) + axes[2][0] * (axes[0][1] * axes[1][2] - axes[1][1] * axes[0][2]);
    if determinant < 0.0 {
        scale[0] = -scale[0];
    }
    if scale.iter().any(|value| value.abs() < 1e-12) {
        return None;
    }
    for (axis, length) in axes.iter_mut().zip(scale) {
        axis.iter_mut().for_each(|value| *value /= length);
    }
    let [[m00, m10, m20], [m01, m11, m21], [m02, m12, m22]] = axes;
    let trace = m00 + m11 + m22;
    let rotation = if trace > 0.0 {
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
    close(&compose(translation, rotation, scale), matrix).then_some((translation, rotation, scale))
}

fn snap(value: f64) -> f64 {
    if value.abs() < 1e-12 { 0.0 } else { value }
}

/// 🧭️ The node transform of `matrix`: translation, rotation and scale without identity parts, else the matrix itself.
pub(super) fn transform(matrix: &Matrix) -> GltfNodeTransform {
    match decompose(matrix) {
        Some((translation, rotation, scale)) => {
            let (translation, rotation) = (translation.map(snap), rotation.map(snap));
            let unit = scale.iter().all(|value| (value - 1.0).abs() < 1e-12);
            GltfNodeTransform::Trs {
                translation: (translation != [0.0; 3]).then_some(translation),
                rotation: (rotation != [0.0, 0.0, 0.0, 1.0]).then_some(rotation),
                scale: (!unit).then_some(scale),
            }
        }
        None => GltfNodeTransform::Matrix { matrix: matrix.map(snap) },
    }
}

pub(super) fn set(mutations: &mut Vec<GltfMutation>, node: usize, transform: GltfNodeTransform) {
    mutations.push(kinds::change_node_transform::mutation(kinds::change_node_transform::GltfTransformNodePayload { node, transform }));
}

pub(super) fn animated(document: &GltfDocument, node: usize) -> bool {
    document.animations.iter().flat_map(|animation| &animation.channels).any(|channel| channel.target.node == Some(node) && channel.target.path != GltfAnimationPath::Weights)
}

/// 📌️ Gives `node` the local matrix `next`, unless it already has it; an animated node never receives a matrix.
pub(super) fn keep(mutations: &mut Vec<GltfMutation>, document: &GltfDocument, node: usize, next: &Matrix) -> Result<(), GltfCompositeError> {
    if close(&local(&document.nodes[node]), next) {
        return Ok(());
    }
    let next = transform(next);
    if matches!(next, GltfNodeTransform::Matrix { .. }) && animated(document, node) {
        return Err(refuse("gltf.composite.animated-shear", format!("/nodes/{node}"), "Keeping the place in space would shear this animated node.", "Um die Lage zu erhalten, müsste dieser animierte Knoten geschert werden."));
    }
    set(mutations, node, next);
    Ok(())
}
