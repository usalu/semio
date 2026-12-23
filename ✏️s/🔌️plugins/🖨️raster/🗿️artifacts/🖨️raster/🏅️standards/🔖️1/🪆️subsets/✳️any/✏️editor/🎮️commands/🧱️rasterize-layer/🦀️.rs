//! 🧱️ Turn a text or shape layer into a pixel layer that keeps its pixels.

use semio_framework_value_derive::{FromValue, ToValue};
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault};
use semio_s_artifact_raster_raster_editor_session::config::{RasterConfig, RasterConfigMutation};
use semio_s_artifact_raster_raster_model::snapshot::RasterSnapshot;
use semio_s_artifact_raster_raster_mutations::RasterMutation;

/// 🧱️ The `rasterize-layer` payload.
#[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "rasterize-layer")]
#[value(rename_all = "camelCase")]
pub struct RasterizeLayer {
    pub layer_id: String,
}

/// 🧵️ Rendering is admitted only through the resumable content work.
pub fn handle(_payload: &RasterizeLayer, _doc: &ArtifactView<'_, RasterSnapshot>, _cfg: &ConfigView<'_, RasterConfig>) -> Result<Emit<RasterMutation, RasterConfigMutation>, Fault> {
    Err(Fault::from("raster.rasterize-layer-requires-retained-work"))
}
