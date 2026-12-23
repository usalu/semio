//! 🔷️ Add one shape layer from a drag rectangle, a line or polygon points in canvas coordinates.

use semio_framework_value_derive::{FromValue, ToValue};
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault};
use semio_s_artifact_raster_raster_editor_session::config::{RasterConfig, RasterConfigMutation};
use semio_s_artifact_raster_raster_model::snapshot::RasterSnapshot;
use semio_s_artifact_raster_raster_mutations::RasterMutation;

/// 🔷️ The `add-shape-layer` payload.
#[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "add-shape-layer")]
#[value(rename_all = "camelCase")]
pub struct AddShapeLayer {
    pub shape: String,
    pub x1: f64,
    pub y1: f64,
    pub x2: f64,
    pub y2: f64,
    pub xs: Vec<f64>,
    pub ys: Vec<f64>,
    pub fill: Option<String>,
    pub stroke: Option<String>,
    pub stroke_width: Option<f64>,
    pub radius: Option<f64>,
    pub sides: Option<u32>,
}

/// 🧵️ Rendering is admitted only through the resumable content work.
pub fn handle(_payload: &AddShapeLayer, _doc: &ArtifactView<'_, RasterSnapshot>, _cfg: &ConfigView<'_, RasterConfig>) -> Result<Emit<RasterMutation, RasterConfigMutation>, Fault> {
    Err(Fault::from("raster.add-shape-layer-requires-retained-work"))
}
