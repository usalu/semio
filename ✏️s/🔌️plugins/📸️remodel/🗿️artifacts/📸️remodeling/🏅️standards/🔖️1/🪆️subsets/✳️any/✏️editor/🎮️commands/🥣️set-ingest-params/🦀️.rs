//! ⚙️ ⚙️ Remodeling play app commands command — `set-ingest-params`.

use semio_plugin::{NoConfig, NoConfigMutation};
use semio_s_artifact_remodel_remodeling_mut_params::standards::v1::subsets::any::schema::mutations::update_ingest_params::update_ingest_params;
use semio_s_artifact_remodel_remodeling_mutations::standards::v1::subsets::any::schema::mutations::RemodelingMutation;
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::IngestParams;
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::RemodelingSnapshot;
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault};
use semio_framework_value_derive::{FromValue, ToValue};

#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "ingest-params")]
pub struct SetIngestParams {
    #[value(default)]
    pub frame_sample_stride: Option<u32>,
    #[value(default)]
    pub max_frames: Option<u32>,
    #[value(default)]
    pub downscale_long_edge_px: Option<u32>,
    #[value(default)]
    pub min_sharpness: Option<f32>,
}

/// 🎚️ Changes exactly the settings the payload names; every other setting of the group keeps its value.
pub fn handle(payload: &SetIngestParams, doc: &ArtifactView<'_, RemodelingSnapshot>, _cfg: &ConfigView<'_, NoConfig>) -> Result<Emit<RemodelingMutation, NoConfigMutation>, Fault> {
    let current = &doc.snapshot.params.ingest;
    Ok(Emit::mutations(vec![update_ingest_params(IngestParams { frame_sample_stride: payload.frame_sample_stride.unwrap_or(current.frame_sample_stride), max_frames: payload.max_frames.unwrap_or(current.max_frames), downscale_long_edge_px: payload.downscale_long_edge_px.unwrap_or(current.downscale_long_edge_px), min_sharpness: payload.min_sharpness.unwrap_or(current.min_sharpness) })]))
}

//#region 🧪️Tests
//#endregion 🧪️Tests
