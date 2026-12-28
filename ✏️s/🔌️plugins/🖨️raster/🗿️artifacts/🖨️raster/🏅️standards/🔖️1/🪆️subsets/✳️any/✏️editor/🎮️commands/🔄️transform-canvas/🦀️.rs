//! 🔄️ Quarter turns, half turns and mirrorings of the whole canvas. Pixels are not resampled: every top-level placement,
//! every unlinked top-level mask, the guides and the canvas rectangle change together, as one undoable edit. The new canvas
//! keeps the old top-left corner.
use crate::{fault, RasterConfig, RasterConfigMutation, RasterMutation, RasterSnapshot};
use semio_framework_value_derive::{FromValue, ToValue};
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault};
use semio_s_artifact_raster_raster_model::{flatten_raster_layers, layer_node_id, require_layer_edit, RasterCanvas, RasterGuide, RasterGuideAxis, RasterLayerMask, RasterLayerNode, RasterTransform};
use semio_s_artifact_raster_raster_mutations_layer_props::change_canvas::ChangeCanvas;
use semio_s_artifact_raster_raster_mutations_layer_props::change_guides::ChangeGuides;
use semio_s_artifact_raster_raster_mutations_layer_props::change_layer_transform::ChangeLayerTransform;
use semio_s_artifact_raster_raster_mutations_pixels::change_layer_mask::ChangeLayerMask;

/// 🗂️ Every operation the command names.
pub const RASTER_CANVAS_OPERATIONS: [&str; 5] = ["rotateClockwise", "rotateCounterclockwise", "rotate180", "flipHorizontal", "flipVertical"];

#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[value(rename_all = "camelCase")]
#[dsl(keyword = "transform-canvas")]
pub struct TransformCanvas {
    pub operation: String,
}

/// 📐️ The document-space affine `[a, b, c, d, x, y]` of `operation` on `canvas` and the canvas it leaves.
pub fn canvas_affine(operation: &str, canvas: RasterCanvas) -> Result<([f64; 6], RasterCanvas), &'static str> {
    let (x, y, width, height) = (canvas.x, canvas.y, f64::from(canvas.width), f64::from(canvas.height));
    let turned = RasterCanvas { x, y, width: canvas.height, height: canvas.width };
    Ok(match operation {
        "rotateClockwise" => ([0.0, 1.0, -1.0, 0.0, x + height + y, y - x], turned),
        "rotateCounterclockwise" => ([0.0, -1.0, 1.0, 0.0, x - y, y + width + x], turned),
        "rotate180" => ([-1.0, 0.0, 0.0, -1.0, 2.0 * x + width, 2.0 * y + height], canvas),
        "flipHorizontal" => ([-1.0, 0.0, 0.0, 1.0, 2.0 * x + width, 0.0], canvas),
        "flipVertical" => ([1.0, 0.0, 0.0, -1.0, 0.0, 2.0 * y + height], canvas),
        _ => return Err("raster.transform.invalid"),
    })
}

/// 🧭️ `placement` followed by the canvas affine.
pub fn placed(matrix: [f64; 6], placement: &RasterTransform) -> RasterTransform {
    let [a, b, c, d, x, y] = matrix;
    let [e, f, g, h, i, j] = placement.as_affine();
    RasterTransform::from_affine([a * e + c * f, b * e + d * f, a * g + c * h, b * g + d * h, a * i + c * j + x, b * i + d * j + y])
}

/// 📏️ The guide lines where `matrix` puts them; a quarter turn exchanges their direction.
pub fn placed_guides(matrix: [f64; 6], guides: &[RasterGuide]) -> Vec<RasterGuide> {
    let [a, b, c, d, x, y] = matrix;
    guides.iter().map(|guide| {
        let vertical = guide.axis == RasterGuideAxis::Vertical;
        let (keeps, along_x, along_y) = if vertical { (a != 0.0, a * guide.position + x, b * guide.position + y) } else { (d != 0.0, c * guide.position + x, d * guide.position + y) };
        let vertical = vertical == keeps;
        RasterGuide { axis: if vertical { RasterGuideAxis::Vertical } else { RasterGuideAxis::Horizontal }, position: if vertical { along_x } else { along_y } }
    }).collect()
}

/// 🧱️ The mutations of one canvas operation, refused (zero trace) when a layer is locked.
pub fn mutations(payload: &TransformCanvas, snapshot: &RasterSnapshot) -> Result<Vec<RasterMutation>, &'static str> {
    let (matrix, canvas) = canvas_affine(&payload.operation, snapshot.canvas)?;
    canvas.validate().map_err(|_| "raster.transform.invalid")?;
    for layer in flatten_raster_layers(&snapshot.layers) {
        require_layer_edit(&snapshot.layers, layer_node_id(layer), false)?;
    }
    let mut mutations = Vec::new();
    for layer in &snapshot.layers {
        let (RasterLayerNode::Pixel { transform, mask, .. } | RasterLayerNode::Group { transform, mask, .. }) = layer else { continue };
        let layer_id = layer_node_id(layer).to_string();
        let next = placed(matrix, transform);
        if next != *transform {
            mutations.push(RasterMutation::ChangeLayerTransform(ChangeLayerTransform { layer_id: layer_id.clone(), expected: transform.clone(), transform: next }));
        }
        if let Some(mask) = mask.as_ref().filter(|mask| !mask.linked) {
            let next = RasterLayerMask { transform: placed(matrix, &mask.transform), ..mask.clone() };
            mutations.push(RasterMutation::ChangeLayerMask(ChangeLayerMask { layer_id, expected: Some(mask.clone()), mask: Some(next) }));
        }
    }
    let guides = placed_guides(matrix, &snapshot.guides);
    if guides != snapshot.guides {
        mutations.push(RasterMutation::ChangeGuides(ChangeGuides { expected: snapshot.guides.clone(), guides }));
    }
    if canvas != snapshot.canvas {
        mutations.push(RasterMutation::ChangeCanvas(ChangeCanvas { expected: snapshot.canvas, canvas }));
    }
    Ok(mutations)
}

pub fn handle(payload: &TransformCanvas, doc: &ArtifactView<'_, RasterSnapshot>, _cfg: &ConfigView<'_, RasterConfig>) -> Result<Emit<RasterMutation, RasterConfigMutation>, Fault> {
    Ok(Emit::mutations(mutations(payload, doc.snapshot).map_err(fault)?))
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
