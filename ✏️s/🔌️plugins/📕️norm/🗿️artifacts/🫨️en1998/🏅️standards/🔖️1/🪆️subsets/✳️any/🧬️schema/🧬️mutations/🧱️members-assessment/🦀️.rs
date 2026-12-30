//! 🧱️ EN 1998 members mutation leaves: assessment.

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

//#region 🪢️Mounts
#[path = "../🏋️change-assessment-rkn/🦀️.rs"]
pub mod change_assessment_rkn;
#[path = "../🔧insert-assessment/🦀️.rs"]
pub mod insert_assessment;
#[path = "../➖️remove-assessment/🦀️.rs"]
pub mod remove_assessment;
#[path = "../✏️change-assessment-knowledge-level/🦀️.rs"]
pub mod change_assessment_knowledge_level;
#[path = "../✏️change-assessment-limit-state/🦀️.rs"]
pub mod change_assessment_limit_state;
#[path = "../✏️change-assessment-analysis-method/🦀️.rs"]
pub mod change_assessment_analysis_method;
#[path = "../✏️change-assessment-supported-building-id/🦀️.rs"]
pub mod change_assessment_supported_building_id;
#[path = "../✏️change-assessment-retrofit-source/🦀️.rs"]
pub mod change_assessment_retrofit_source;
#[path = "../✏️change-assessment-gamma-el/🦀️.rs"]
pub mod change_assessment_gamma_el;
//#endregion 🪢️Mounts

extern crate semio_os_kernel as semio_os_command;
use semio_s_artifact_norm_en1998_diff::En1998Diff;
use semio_s_artifact_norm_en1998_model::En1998Snapshot;

/// 🧩️ Dispatch for the members assessment mutation leaves.
#[derive(Clone, Debug, PartialEq, dsl::Mutations, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(feature = "test-support", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "test-support", serde(tag = "mutation", rename_all = "camelCase"))]
#[mutations(snapshot = En1998Snapshot, diff = En1998Diff, schema = "s.norm-eurocode-ground.en1998", reference = En1998Snapshot, reference_diff = En1998Diff, group)]
#[value(wire_variants, tag = "mutation", rename_all = "camelCase")]
pub enum MembersAssessmentMutation {
    InsertAssessment(insert_assessment::InsertAssessment),
    ChangeAssessmentRKN(change_assessment_rkn::ChangeAssessmentRKN),
    RemoveAssessment(remove_assessment::RemoveAssessment),
    ChangeAssessmentKnowledgeLevel(change_assessment_knowledge_level::ChangeAssessmentKnowledgeLevel),
    ChangeAssessmentLimitState(change_assessment_limit_state::ChangeAssessmentLimitState),
    ChangeAssessmentAnalysisMethod(change_assessment_analysis_method::ChangeAssessmentAnalysisMethod),
    ChangeAssessmentSupportedBuildingId(change_assessment_supported_building_id::ChangeAssessmentSupportedBuildingId),
    ChangeAssessmentRetrofitSource(change_assessment_retrofit_source::ChangeAssessmentRetrofitSource),
    ChangeAssessmentGammaEl(change_assessment_gamma_el::ChangeAssessmentGammaEl),
}
