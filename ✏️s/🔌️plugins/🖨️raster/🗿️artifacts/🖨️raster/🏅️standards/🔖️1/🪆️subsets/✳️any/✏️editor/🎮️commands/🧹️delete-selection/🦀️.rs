//! 🧹️ The Delete key on the selected layer: clears the selected pixels, or removes the layer when none are selected.
use crate::config::{RasterConfig, RasterConfigMutation};
use semio_s_artifact_raster_raster_mutations::RasterMutation;
use semio_s_artifact_raster_raster_model::snapshot::RasterSnapshot;
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault};
use semio_framework_value_derive::{FromValue, ToValue};
use semio_s_artifact_raster_raster_mutations_pixels::apply_filter::ApplyFilter;

#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "delete-selection")]
pub struct DeleteSelection {}

/// 🕹️ Without the framework's layer selection there is no layer to act on; the retained route calls [`on_layer`].
pub fn handle(_: &DeleteSelection, _doc: &ArtifactView<'_, RasterSnapshot>, _cfg: &ConfigView<'_, RasterConfig>) -> Result<Emit<RasterMutation, RasterConfigMutation>, Fault> {
    Err(Fault::from("raster.selection.one-layer-required"))
}

/// 🧱️ One edit on `layer_id`: a pixel selection of that layer clears exactly its coverage, otherwise the layer is deleted.
pub fn on_layer(layer_id: &str, doc: &ArtifactView<'_, RasterSnapshot>, cfg: &ConfigView<'_, RasterConfig>) -> Result<Emit<RasterMutation, RasterConfigMutation>, Fault> {
    let selected = cfg.snapshot.pixel_selection.as_ref().filter(|selection| selection.layer_id == layer_id);
    let Some(selection) = selected else {
        return crate::commands::delete_layer::handle(&crate::commands::delete_layer::DeleteLayer { layer_id: layer_id.into() }, doc, cfg);
    };
    if selection.target != "pixels" || cfg.snapshot.paint_target != "pixels" {
        return Err(Fault::from("raster.filter.pixels-only"));
    }
    semio_s_artifact_raster_raster_model::require_layer_edit(&doc.snapshot.layers, layer_id, false).map_err(Fault::from)?;
    if matches!(semio_s_artifact_raster_raster_model::find_layer(&doc.snapshot.layers, layer_id), Some(semio_s_artifact_raster_raster_model::RasterLayerNode::Pixel { alpha_locked: true, .. })) {
        return Err(Fault::from("raster.paint.alpha-locked"));
    }
    selection.validate()?;
    Ok(Emit::mutations(vec![RasterMutation::ApplyFilter(ApplyFilter { layer_id: layer_id.into(), filter: "clear".into(), params: semio_s_artifact_raster_raster_mutations_pixels::apply_filter::no_params(), selection: Some(selection.spans.clone()) })]))
}
