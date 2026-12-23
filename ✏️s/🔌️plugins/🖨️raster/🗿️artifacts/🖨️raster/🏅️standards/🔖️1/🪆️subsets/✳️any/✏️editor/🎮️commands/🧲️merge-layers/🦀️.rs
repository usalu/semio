//! 🧲️ Merging the selected layers into one pixel layer: the command payload; the pixels are baked by the retained merge work.

use crate::config::{RasterConfig, RasterConfigMutation};
use semio_framework_value_derive::{FromValue, ToValue};
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault};
use semio_s_artifact_raster_raster_model::snapshot::RasterSnapshot;
use semio_s_artifact_raster_raster_mutations::RasterMutation;

#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "merge-layers")]
#[value(rename_all = "camelCase")]
pub struct MergeLayers {
    #[value(default)]
    pub layer_ids: Vec<String>,
}

pub fn handle(_payload: &MergeLayers, _doc: &ArtifactView<'_, RasterSnapshot>, _cfg: &ConfigView<'_, RasterConfig>) -> Result<Emit<RasterMutation, RasterConfigMutation>, Fault> {
    Err(Fault::from("raster.merge-requires-retained-work"))
}
