//! ⚙️ ⚙️ Remodeling play app commands command — `set-feature-params`.

use semio_plugin::{NoConfig, NoConfigMutation};
use semio_s_artifact_remodel_remodeling_mut_params::standards::v1::subsets::any::schema::mutations::update_feature_params::update_feature_params;
use semio_s_artifact_remodel_remodeling_mutations::standards::v1::subsets::any::schema::mutations::RemodelingMutation;
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::FeatureDetector;
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::FeatureParams;
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::RemodelingSnapshot;
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault};
use semio_framework_value_derive::{FromValue, ToValue};

#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "feature-params")]
pub struct SetFeatureParams {
    #[value(default)]
    pub detector: Option<String>,
    #[value(default)]
    pub target_count: Option<u32>,
    #[value(default)]
    pub octaves: Option<u32>,
    #[value(default)]
    pub edge_threshold: Option<f32>,
}

/// 🎚️ Changes exactly the settings the payload names; every other setting of the group keeps its value.
pub fn handle(payload: &SetFeatureParams, doc: &ArtifactView<'_, RemodelingSnapshot>, _cfg: &ConfigView<'_, NoConfig>) -> Result<Emit<RemodelingMutation, NoConfigMutation>, Fault> {
    let current = &doc.snapshot.params.feature;
    Ok(Emit::mutations(vec![update_feature_params(FeatureParams {
        detector: match payload.detector.as_deref() {
            Some("akaze") => FeatureDetector::Akaze,
            Some("harris") => FeatureDetector::Harris,
            _ => current.detector,
        },
        target_count: payload.target_count.unwrap_or(current.target_count),
        octaves: payload.octaves.unwrap_or(current.octaves),
        edge_threshold: payload.edge_threshold.unwrap_or(current.edge_threshold),
    })]))
}
