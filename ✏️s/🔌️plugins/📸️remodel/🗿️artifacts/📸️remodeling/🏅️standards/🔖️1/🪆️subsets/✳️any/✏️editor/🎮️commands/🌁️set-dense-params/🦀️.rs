//! ⚙️ ⚙️ Remodeling play app commands command — `set-dense-params`.

use semio_plugin::{NoConfig, NoConfigMutation};
use semio_s_artifact_remodel_remodeling_mut_params::standards::v1::subsets::any::schema::mutations::update_dense_params::update_dense_params;
use semio_s_artifact_remodel_remodeling_mutations::standards::v1::subsets::any::schema::mutations::RemodelingMutation;
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::DenseParams;
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::DenseResolution;
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::RemodelingSnapshot;
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault};
use semio_framework_value_derive::{FromValue, ToValue};

#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "dense-params")]
pub struct SetDenseParams {
    #[value(default)]
    pub resolution: Option<String>,
    #[value(default)]
    pub window_radius_px: Option<u32>,
    #[value(default)]
    pub min_view_consistency: Option<u32>,
    #[value(default)]
    pub confidence_threshold: Option<f32>,
    #[value(default)]
    pub max_points: Option<u32>,
}

/// 🎚️ Changes exactly the settings the payload names; every other setting of the group keeps its value.
pub fn handle(payload: &SetDenseParams, doc: &ArtifactView<'_, RemodelingSnapshot>, _cfg: &ConfigView<'_, NoConfig>) -> Result<Emit<RemodelingMutation, NoConfigMutation>, Fault> {
    let current = &doc.snapshot.params.dense;
    Ok(Emit::mutations(vec![update_dense_params(DenseParams {
        resolution: match payload.resolution.as_deref() {
            Some("low") => DenseResolution::Low,
            Some("high") => DenseResolution::High,
            _ => current.resolution,
        },
        window_radius_px: payload.window_radius_px.unwrap_or(current.window_radius_px),
        min_view_consistency: payload.min_view_consistency.unwrap_or(current.min_view_consistency),
        confidence_threshold: payload.confidence_threshold.unwrap_or(current.confidence_threshold),
        max_points: payload.max_points.unwrap_or(current.max_points),
    })]))
}
