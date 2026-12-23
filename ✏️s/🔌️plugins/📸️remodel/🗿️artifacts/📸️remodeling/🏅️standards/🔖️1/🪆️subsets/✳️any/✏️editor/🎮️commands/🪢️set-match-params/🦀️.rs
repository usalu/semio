//! ⚙️ ⚙️ Remodeling play app commands command — `set-match-params`.

use semio_plugin::{NoConfig, NoConfigMutation};
use semio_s_artifact_remodel_remodeling_mut_params::standards::v1::subsets::any::schema::mutations::update_match_params::update_match_params;
use semio_s_artifact_remodel_remodeling_mutations::standards::v1::subsets::any::schema::mutations::RemodelingMutation;
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::MatchParams;
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::MatcherKind;
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::RemodelingSnapshot;
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault};
use semio_framework_value_derive::{FromValue, ToValue};

#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "match-params")]
pub struct SetMatchParams {
    #[value(default)]
    pub matcher: Option<String>,
    #[value(default)]
    pub ratio_test: Option<f32>,
    #[value(default)]
    pub cross_check: Option<bool>,
    #[value(default)]
    pub sequential_window: Option<u32>,
    #[value(default)]
    pub max_pairs_per_frame: Option<u32>,
    #[value(default)]
    pub loop_closure: Option<bool>,
}

/// 🎚️ Changes exactly the settings the payload names; every other setting of the group keeps its value.
pub fn handle(payload: &SetMatchParams, doc: &ArtifactView<'_, RemodelingSnapshot>, _cfg: &ConfigView<'_, NoConfig>) -> Result<Emit<RemodelingMutation, NoConfigMutation>, Fault> {
    let current = &doc.snapshot.params.matching;
    Ok(Emit::mutations(vec![update_match_params(MatchParams {
        matcher: match payload.matcher.as_deref() {
            Some("kd-tree") => MatcherKind::KdTree,
            Some("brute-force") => MatcherKind::BruteForce,
            _ => current.matcher,
        },
        ratio_test: payload.ratio_test.unwrap_or(current.ratio_test),
        cross_check: payload.cross_check.unwrap_or(current.cross_check),
        sequential_window: payload.sequential_window.unwrap_or(current.sequential_window),
        max_pairs_per_frame: payload.max_pairs_per_frame.unwrap_or(current.max_pairs_per_frame),
        loop_closure: payload.loop_closure.unwrap_or(current.loop_closure),
    })]))
}
