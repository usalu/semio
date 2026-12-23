//! ⚙️ ⚙️ Remodeling play app commands command — `set-motion-params`.

use semio_plugin::{NoConfig, NoConfigMutation};
use semio_s_artifact_remodel_remodeling_mut_params::standards::v1::subsets::any::schema::mutations::update_motion_params::update_motion_params;
use semio_s_artifact_remodel_remodeling_mutations::standards::v1::subsets::any::schema::mutations::RemodelingMutation;
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::MotionParams;
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::RemodelingSnapshot;
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault};
use semio_framework_value_derive::{FromValue, ToValue};

#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "motion-params")]
pub struct SetMotionParams {
    #[value(default)]
    pub enabled: Option<bool>,
    #[value(default)]
    pub max_tracks: Option<u32>,
    #[value(default)]
    pub track_window_px: Option<u32>,
    #[value(default)]
    pub min_track_quality: Option<f32>,
    #[value(default)]
    pub min_track_length_frames: Option<u32>,
}

/// 🎚️ Changes exactly the settings the payload names; every other setting of the group keeps its value.
pub fn handle(payload: &SetMotionParams, doc: &ArtifactView<'_, RemodelingSnapshot>, _cfg: &ConfigView<'_, NoConfig>) -> Result<Emit<RemodelingMutation, NoConfigMutation>, Fault> {
    let current = &doc.snapshot.params.motion;
    Ok(Emit::mutations(vec![update_motion_params(MotionParams {
        enabled: payload.enabled.unwrap_or(current.enabled),
        max_tracks: payload.max_tracks.unwrap_or(current.max_tracks),
        track_window_px: payload.track_window_px.unwrap_or(current.track_window_px),
        min_track_quality: payload.min_track_quality.unwrap_or(current.min_track_quality),
        min_track_length_frames: payload.min_track_length_frames.unwrap_or(current.min_track_length_frames),
    })]))
}
