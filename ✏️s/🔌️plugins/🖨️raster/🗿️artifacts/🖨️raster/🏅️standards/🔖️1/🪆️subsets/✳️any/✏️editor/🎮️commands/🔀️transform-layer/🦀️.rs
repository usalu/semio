//! 🔀️ Free transform of one pixel or group layer: the controls compose over its placement in parent coordinates.
use crate::controls::{identity, placed, RasterTransformControls};
use crate::{fault, RasterConfig, RasterConfigMutation, RasterMutation, RasterSnapshot};
use semio_framework_value_derive::{FromValue, ToValue};
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault};
use semio_s_artifact_raster_raster_model::{find_layer, layer_transform, require_layer_edit, RasterLayerNode};
use semio_s_artifact_raster_raster_mutations_layer_props::change_layer_transform::ChangeLayerTransform;

#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[value(rename_all = "camelCase")]
#[dsl(keyword = "transform-layer")]
pub struct TransformLayer {
    pub layer_id: String,
    #[dsl(block)]
    pub controls: RasterTransformControls,
}

/// 🎯️ The placement change `payload` means on `snapshot`; `None` when nothing moves.
pub fn change(payload: &TransformLayer, snapshot: &RasterSnapshot) -> Result<Option<ChangeLayerTransform>, &'static str> {
    let layer = find_layer(&snapshot.layers, &payload.layer_id).filter(|layer| matches!(layer, RasterLayerNode::Pixel { .. } | RasterLayerNode::Group { .. })).ok_or("raster.transform.invalid")?;
    require_layer_edit(&snapshot.layers, &payload.layer_id, false)?;
    let matrix = payload.controls.matrix()?;
    let expected = layer_transform(layer).clone();
    let transform = placed(matrix, &expected);
    Ok((!identity(matrix) && transform != expected).then(|| ChangeLayerTransform { layer_id: payload.layer_id.clone(), expected, transform }))
}

pub fn handle(payload: &TransformLayer, doc: &ArtifactView<'_, RasterSnapshot>, _cfg: &ConfigView<'_, RasterConfig>) -> Result<Emit<RasterMutation, RasterConfigMutation>, Fault> {
    Ok(match change(payload, doc.snapshot).map_err(fault)? {
        Some(change) => Emit::mutations(vec![RasterMutation::ChangeLayerTransform(change)]),
        None => Emit::default(),
    })
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
