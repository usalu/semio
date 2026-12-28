//! ✏️ Change members of the text or shape a layer holds; absent members keep their value.

use semio_framework_value_derive::{FromValue, ToValue};
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault};
use semio_s_artifact_raster_raster_editor_session::config::{RasterConfig, RasterConfigMutation};
use semio_s_artifact_raster_raster_model::snapshot::RasterSnapshot;
use semio_s_artifact_raster_raster_mutations::RasterMutation;

/// ✏️ The `edit-layer-content` payload.
#[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "edit-layer-content")]
#[value(rename_all = "camelCase")]
pub struct EditLayerContent {
    pub layer_id: String,
    pub text: Option<String>,
    pub font_family: Option<String>,
    pub size: Option<f64>,
    pub italic: Option<bool>,
    pub alignment: Option<String>,
    pub color: Option<String>,
    pub line_height: Option<f64>,
    pub box_width: Option<f64>,
    pub x: Option<f64>,
    pub y: Option<f64>,
    pub width: Option<f64>,
    pub height: Option<f64>,
    pub radius: Option<f64>,
    pub x2: Option<f64>,
    pub y2: Option<f64>,
    pub fill: Option<String>,
    pub stroke: Option<String>,
    pub stroke_width: Option<f64>,
    pub stroke_position: Option<String>,
    pub weight: Option<u32>,
    pub shape: Option<String>,
    pub sides: Option<u32>,
}

/// 🧵️ Rendering is admitted only through the resumable content work.
pub fn handle(_payload: &EditLayerContent, _doc: &ArtifactView<'_, RasterSnapshot>, _cfg: &ConfigView<'_, RasterConfig>) -> Result<Emit<RasterMutation, RasterConfigMutation>, Fault> {
    Err(Fault::from("raster.edit-layer-content-requires-retained-work"))
}
