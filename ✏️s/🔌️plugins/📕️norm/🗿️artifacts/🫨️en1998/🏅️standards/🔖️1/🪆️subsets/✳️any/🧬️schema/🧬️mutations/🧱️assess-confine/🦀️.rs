//! 🧱️ EN 1998 assess confine mutation leaves: stirrup leg area m2, stirrup spacing m, stirrup yield mpa.

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

//#region 🪢️Mounts
#[path = "../✏️change-assessment-strp-leg-area-m2/🦀️.rs"]
pub mod change_assessment_strp_leg_area_m2;
#[path = "../✏️change-assessment-strp-spacing-m/🦀️.rs"]
pub mod change_assessment_strp_spacing_m;
#[path = "../✏️change-assessment-strp-yield-mpa/🦀️.rs"]
pub mod change_assessment_strp_yield_mpa;
#[path = "../✏️change-assessment-core-width-m/🦀️.rs"]
pub mod change_assessment_core_width_m;
#[path = "../✏️change-assessment-core-depth-m/🦀️.rs"]
pub mod change_assessment_core_depth_m;
#[path = "../✏️change-assessment-mid-steel-area-m2/🦀️.rs"]
pub mod change_assessment_mid_steel_area_m2;
#[path = "../✏️change-assessment-rbar-count/🦀️.rs"]
pub mod change_assessment_rbar_count;
#[path = "../✏️change-assessment-rbar-spacing-m/🦀️.rs"]
pub mod change_assessment_rbar_spacing_m;
//#endregion 🪢️Mounts

extern crate semio_os_kernel as semio_os_command;
use semio_s_artifact_norm_en1998_diff::En1998Diff;
use semio_s_artifact_norm_en1998_model::En1998Snapshot;

/// 🧩️ Dispatch for the assess confine mutation leaves.
#[derive(Clone, Debug, PartialEq, dsl::Mutations, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(feature = "test-support", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "test-support", serde(tag = "mutation", rename_all = "camelCase"))]
#[mutations(snapshot = En1998Snapshot, diff = En1998Diff, schema = "s.norm-eurocode-ground.en1998", reference = En1998Snapshot, reference_diff = En1998Diff, group)]
#[value(wire_variants, tag = "mutation", rename_all = "camelCase")]
pub enum AssessConfineMutation {
    ChangeAssessmentStrpLegAreaM2(change_assessment_strp_leg_area_m2::ChangeAssessmentStrpLegAreaM2),
    ChangeAssessmentStrpSpacingM(change_assessment_strp_spacing_m::ChangeAssessmentStrpSpacingM),
    ChangeAssessmentStrpYieldMpa(change_assessment_strp_yield_mpa::ChangeAssessmentStrpYieldMpa),
    ChangeAssessmentCoreWidthM(change_assessment_core_width_m::ChangeAssessmentCoreWidthM),
    ChangeAssessmentCoreDepthM(change_assessment_core_depth_m::ChangeAssessmentCoreDepthM),
    ChangeAssessmentMidSteelAreaM2(change_assessment_mid_steel_area_m2::ChangeAssessmentMidSteelAreaM2),
    ChangeAssessmentRbarCount(change_assessment_rbar_count::ChangeAssessmentRbarCount),
    ChangeAssessmentRbarSpacingM(change_assessment_rbar_spacing_m::ChangeAssessmentRbarSpacingM),
}
