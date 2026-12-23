//! 🔄️ Mirrors and quarter turns of a selection about the centre of its common world bounds.
use semio_s_artifact_draw_drawing_geometry::{inverse, multiply};
use semio_s_artifact_draw_drawing_model::affine::{drawing_matrix_to_transform, drawing_transform_to_matrix};
use semio_s_artifact_draw_drawing_model::DrawingTransform;

/// 🧭️ The world matrix of `operation` about the centre of `[x, y, width, height]`; y grows downwards, so right is clockwise on screen.
pub fn orientation(operation: &str, [x, y, width, height]: [f64; 4]) -> Option<[f64; 6]> {
    let (cx, cy) = (x + width / 2.0, y + height / 2.0);
    match operation {
        "flipHorizontal" => Some([-1.0, 0.0, 0.0, 1.0, 2.0 * cx, 0.0]),
        "flipVertical" => Some([1.0, 0.0, 0.0, -1.0, 0.0, 2.0 * cy]),
        "rotateRight90" => Some([0.0, 1.0, -1.0, 0.0, cx + cy, cy - cx]),
        "rotateLeft90" => Some([0.0, -1.0, 1.0, 0.0, cx - cy, cx + cy]),
        _ => None,
    }
}

/// ↗️ The local transform that shows `local`, under the ancestor matrix `parent`, moved by the world matrix `world`.
pub fn reorient(local: &DrawingTransform, parent: [f64; 6], world: [f64; 6]) -> Option<DrawingTransform> {
    let matrix = multiply(inverse(parent)?, multiply(world, multiply(parent, drawing_transform_to_matrix(local))));
    matrix.iter().all(|value| value.is_finite()).then(|| drawing_matrix_to_transform(matrix))
}
