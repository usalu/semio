//! 👣️ Moves the selected layer, or the selected pixels of it, by whole steps.
use crate::{fault, RasterConfig, RasterConfigMutation, RasterMutation, RasterSnapshot};
use semio_framework_value_derive::{FromValue, ToValue};
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault};
use semio_s_artifact_raster_raster_model::{find_layer, layer_transform, require_layer_edit, RasterLayerNode, RasterTransform};
use semio_s_artifact_raster_raster_mutations_layer_props::change_layer_transform::ChangeLayerTransform;

#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[value(rename_all = "camelCase")]
#[dsl(keyword = "nudge-layer")]
pub struct NudgeLayer {
    pub layer_id: String,
    pub dx: f64,
    pub dy: f64,
}

/// 🎯️ The actor must still select exactly the layer that originated the move.
pub fn selected_owner(target: &str, selected: &[String]) -> Result<(), &'static str> {
    match selected { [id] if id == target => Ok(()), _ => Err("raster.selection.layer-changed") }
}

/// 🧱️ Whether the pixel selection of `config` is the one of `layer_id`'s paint target, so the pixels move instead of the layer.
pub fn moves_pixels(config: &RasterConfig, layer_id: &str) -> bool {
    config.pixel_selection.as_ref().is_some_and(|selection| selection.layer_id == layer_id && selection.target == config.paint_target && !selection.spans.is_empty())
}

/// 🎯️ The placement change that moves `layer_id` itself; `None` when nothing moves.
pub fn move_layer(payload: &NudgeLayer, layer_id: &str, snapshot: &RasterSnapshot) -> Result<Option<ChangeLayerTransform>, &'static str> {
    if !payload.dx.is_finite() || !payload.dy.is_finite() || payload.dx.abs() > 1e6 || payload.dy.abs() > 1e6 {
        return Err("raster.transform.invalid");
    }
    let layer = find_layer(&snapshot.layers, layer_id).filter(|layer| matches!(layer, RasterLayerNode::Pixel { .. } | RasterLayerNode::Group { .. })).ok_or("raster.transform.invalid")?;
    require_layer_edit(&snapshot.layers, layer_id, true)?;
    let expected = layer_transform(layer).clone();
    let transform = RasterTransform { x: expected.x + payload.dx, y: expected.y + payload.dy, ..expected.clone() };
    Ok((transform != expected).then(|| ChangeLayerTransform { layer_id: layer_id.to_string(), expected, transform }))
}

/// 🕹️ The layer to move comes from the framework's layer selection, which only the retained route sees.
pub fn handle(_: &NudgeLayer, _doc: &ArtifactView<'_, RasterSnapshot>, _cfg: &ConfigView<'_, RasterConfig>) -> Result<Emit<RasterMutation, RasterConfigMutation>, Fault> {
    Err(fault("raster.selection.one-layer-required"))
}
