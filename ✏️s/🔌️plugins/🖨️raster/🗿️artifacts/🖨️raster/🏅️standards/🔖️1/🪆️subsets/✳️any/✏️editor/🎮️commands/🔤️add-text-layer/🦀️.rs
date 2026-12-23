//! 🔤️ Add one text layer anchored at a canvas point.

use semio_framework_value_derive::{FromValue, ToValue};
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault};
use semio_s_artifact_raster_raster_editor_session::config::{RasterConfig, RasterConfigMutation};
use semio_s_artifact_raster_raster_model::snapshot::RasterSnapshot;
use semio_s_artifact_raster_raster_mutations::RasterMutation;

/// 🔤️ The `add-text-layer` payload.
#[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "add-text-layer")]
#[value(rename_all = "camelCase")]
pub struct AddTextLayer {
    pub x: f64,
    pub y: f64,
    pub text: String,
    pub font_family: Option<String>,
    pub size: Option<f64>,
    pub color: Option<String>,
    pub italic: Option<bool>,
    pub alignment: Option<String>,
    pub line_height: Option<f64>,
    pub box_width: Option<f64>,
    pub weight: Option<u32>,
}

/// 🧵️ Rendering is admitted only through the resumable content work.
pub fn handle(_payload: &AddTextLayer, _doc: &ArtifactView<'_, RasterSnapshot>, _cfg: &ConfigView<'_, RasterConfig>) -> Result<Emit<RasterMutation, RasterConfigMutation>, Fault> {
    Err(Fault::from("raster.add-text-layer-requires-retained-work"))
}
