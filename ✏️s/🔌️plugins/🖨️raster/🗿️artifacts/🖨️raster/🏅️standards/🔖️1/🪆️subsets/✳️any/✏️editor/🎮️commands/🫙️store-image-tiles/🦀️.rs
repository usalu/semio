//! 🫙️ The store intent of the document's image tiles. It runs only as retained work (`✏️editor/🫙️image-tiles`), so its handler
//! refuses.
use crate::config::{RasterConfig, RasterConfigMutation};
use semio_framework_value_derive::{FromValue, ToValue};
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault};
use semio_s_artifact_raster_raster_model::snapshot::RasterSnapshot;
use semio_s_artifact_raster_raster_mutations::RasterMutation;

#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "store-image-tiles")]
pub struct StoreImageTiles {}

pub fn handle(_: &StoreImageTiles, _doc: &ArtifactView<'_, RasterSnapshot>, _cfg: &ConfigView<'_, RasterConfig>) -> Result<Emit<RasterMutation, RasterConfigMutation>, Fault> {
    Err(Fault::from("raster-image-tiles-require-retained-work"))
}
