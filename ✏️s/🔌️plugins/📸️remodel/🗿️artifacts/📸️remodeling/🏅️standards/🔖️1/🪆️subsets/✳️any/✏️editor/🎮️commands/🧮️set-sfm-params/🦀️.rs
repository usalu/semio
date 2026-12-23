//! ⚙️ ⚙️ Remodeling play app commands command — `set-sfm-params`.

use semio_plugin::{NoConfig, NoConfigMutation};
use semio_s_artifact_remodel_remodeling_mut_params::standards::v1::subsets::any::schema::mutations::update_sfm_params::update_sfm_params;
use semio_s_artifact_remodel_remodeling_mutations::standards::v1::subsets::any::schema::mutations::RemodelingMutation;
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::RemodelingSnapshot;
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::RobustLossKind;
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::SfmParams;
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault};
use semio_framework_value_derive::{FromValue, ToValue};

#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "sfm-params")]
pub struct SetSfmParams {
    #[value(default)]
    pub ransac_iterations: Option<u32>,
    #[value(default)]
    pub ransac_threshold_px: Option<f32>,
    #[value(default)]
    pub min_track_length: Option<u32>,
    #[value(default)]
    pub ba_max_iterations: Option<u32>,
    #[value(default)]
    pub robust_loss: Option<String>,
    #[value(default)]
    pub huber_delta_px: Option<f32>,
}

/// 🎚️ Changes exactly the settings the payload names; every other setting of the group keeps its value.
pub fn handle(payload: &SetSfmParams, doc: &ArtifactView<'_, RemodelingSnapshot>, _cfg: &ConfigView<'_, NoConfig>) -> Result<Emit<RemodelingMutation, NoConfigMutation>, Fault> {
    let current = &doc.snapshot.params.sfm;
    Ok(Emit::mutations(vec![update_sfm_params(SfmParams {
        ransac_iterations: payload.ransac_iterations.unwrap_or(current.ransac_iterations),
        ransac_threshold_px: payload.ransac_threshold_px.unwrap_or(current.ransac_threshold_px),
        min_track_length: payload.min_track_length.unwrap_or(current.min_track_length),
        ba_max_iterations: payload.ba_max_iterations.unwrap_or(current.ba_max_iterations),
        robust_loss: match payload.robust_loss.as_deref() {
            Some("l2") => RobustLossKind::L2,
            Some("cauchy") => RobustLossKind::Cauchy,
            _ => current.robust_loss,
        },
        huber_delta_px: payload.huber_delta_px.unwrap_or(current.huber_delta_px),
    })]))
}
