//! 🫥️ Selects the opaque pixels of the selected layer, its mask included, through the retained `selectPixels` route.
use crate::config::{RasterConfig, RasterConfigMutation};
use semio_s_artifact_raster_raster_mutations::RasterMutation;
use semio_s_artifact_raster_raster_model::snapshot::RasterSnapshot;
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault};
use semio_framework_value_derive::{FromValue, ToValue};

#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "select-opaque-pixels")]
pub struct SelectOpaquePixels {}

/// 🕹️ Without the framework's layer selection there is no layer to act on; the retained route calls [`on_layer`].
pub fn handle(_: &SelectOpaquePixels, _doc: &ArtifactView<'_, RasterSnapshot>, _cfg: &ConfigView<'_, RasterConfig>) -> Result<Emit<RasterMutation, RasterConfigMutation>, Fault> {
    Err(Fault::from("raster.selection.one-layer-required"))
}

/// 🧱️ Asks for the `opaque` selection method on `layer_id` in the current paint target.
pub fn on_layer(layer_id: &str, cfg: &ConfigView<'_, RasterConfig>) -> Result<Emit<RasterMutation, RasterConfigMutation>, Fault> {
    Ok(Emit::effect(crate::selection_method_effect(layer_id, &cfg.snapshot.paint_target, "opaque")))
}
