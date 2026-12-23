//! 📑️ Duplicates the selected layer without the caller naming it.
use crate::config::{RasterConfig, RasterConfigMutation};
use semio_s_artifact_raster_raster_mutations::RasterMutation;
use semio_s_artifact_raster_raster_model::snapshot::RasterSnapshot;
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault};
use semio_framework_value_derive::{FromValue, ToValue};

#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "duplicate-selection")]
pub struct DuplicateSelection {}

/// 🕹️ Without the framework's layer selection there is no layer to act on; the retained route calls [`on_layer`].
pub fn handle(_: &DuplicateSelection, _doc: &ArtifactView<'_, RasterSnapshot>, _cfg: &ConfigView<'_, RasterConfig>) -> Result<Emit<RasterMutation, RasterConfigMutation>, Fault> {
    Err(Fault::from("raster.selection.one-layer-required"))
}

/// 🧱️ The same edit as `duplicateLayer` on `layer_id`.
pub fn on_layer(layer_id: &str, doc: &ArtifactView<'_, RasterSnapshot>, cfg: &ConfigView<'_, RasterConfig>) -> Result<Emit<RasterMutation, RasterConfigMutation>, Fault> {
    crate::commands::duplicate_layer::handle(&crate::commands::duplicate_layer::DuplicateLayer { layer_id: layer_id.into() }, doc, cfg)
}
