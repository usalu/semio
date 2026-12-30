//! 🧱️ EN 1998 assess steel mutation leaves: tension steel area m2, compression steel area m2, bar diameter mm.

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

//#region 🪢️Mounts
#[path = "../✏️change-assessment-as1-area-m2/🦀️.rs"]
pub mod change_assessment_as1_area_m2;
#[path = "../✏️change-assessment-as2-area-m2/🦀️.rs"]
pub mod change_assessment_as2_area_m2;
#[path = "../✏️change-assessment-bar-diameter-mm/🦀️.rs"]
pub mod change_assessment_bar_diameter_mm;
#[path = "../✏️change-assessment-steel-yield-mpa/🦀️.rs"]
pub mod change_assessment_steel_yield_mpa;
#[path = "../✏️change-assessment-fc-mpa/🦀️.rs"]
pub mod change_assessment_fc_mpa;
//#endregion 🪢️Mounts

extern crate semio_os_kernel as semio_os_command;
use semio_s_artifact_norm_en1998_diff::En1998Diff;
use semio_s_artifact_norm_en1998_model::En1998Snapshot;

/// 🧩️ Dispatch for the assess steel mutation leaves.
#[derive(Clone, Debug, PartialEq, dsl::Mutations, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(feature = "test-support", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "test-support", serde(tag = "mutation", rename_all = "camelCase"))]
#[mutations(snapshot = En1998Snapshot, diff = En1998Diff, schema = "s.norm-eurocode-ground.en1998", reference = En1998Snapshot, reference_diff = En1998Diff, group)]
#[value(wire_variants, tag = "mutation", rename_all = "camelCase")]
pub enum AssessSteelMutation {
    ChangeAssessmentAs1AreaM2(change_assessment_as1_area_m2::ChangeAssessmentAs1AreaM2),
    ChangeAssessmentAs2AreaM2(change_assessment_as2_area_m2::ChangeAssessmentAs2AreaM2),
    ChangeAssessmentBarDiameterMm(change_assessment_bar_diameter_mm::ChangeAssessmentBarDiameterMm),
    ChangeAssessmentSteelYieldMpa(change_assessment_steel_yield_mpa::ChangeAssessmentSteelYieldMpa),
    ChangeAssessmentFcMpa(change_assessment_fc_mpa::ChangeAssessmentFcMpa),
}
