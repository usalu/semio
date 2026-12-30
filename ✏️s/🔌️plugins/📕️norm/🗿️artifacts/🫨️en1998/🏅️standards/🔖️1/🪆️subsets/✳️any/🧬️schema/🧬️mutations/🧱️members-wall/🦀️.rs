//! 🧱️ EN 1998 members wall mutation leaves: fastener diameter mm, timber thickness mm, wall thickness m.

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

//#region 🪢️Mounts
#[path = "../✏️change-member-fastener-diameter-mm/🦀️.rs"]
pub mod change_member_fastener_diameter_mm;
#[path = "../✏️change-member-timber-thickness-mm/🦀️.rs"]
pub mod change_member_timber_thickness_mm;
#[path = "../✏️change-member-wall-thickness-m/🦀️.rs"]
pub mod change_member_wall_thickness_m;
#[path = "../✏️change-member-wall-eff-height-m/🦀️.rs"]
pub mod change_member_wall_eff_height_m;
#[path = "../✏️change-assessment-chord-demand-rad/🦀️.rs"]
pub mod change_assessment_chord_demand_rad;
#[path = "../✏️change-assessment-chord-yield-rad/🦀️.rs"]
pub mod change_assessment_chord_yield_rad;
#[path = "../✏️change-assessment-retrofit-yield-rad/🦀️.rs"]
pub mod change_assessment_retrofit_yield_rad;
#[path = "../✏️change-assessment-chord-ult-rad/🦀️.rs"]
pub mod change_assessment_chord_ult_rad;
#[path = "../✏️change-assessment-retrofit-ult-rad/🦀️.rs"]
pub mod change_assessment_retrofit_ult_rad;
//#endregion 🪢️Mounts

extern crate semio_os_kernel as semio_os_command;
use semio_s_artifact_norm_en1998_diff::En1998Diff;
use semio_s_artifact_norm_en1998_model::En1998Snapshot;

/// 🧩️ Dispatch for the members wall mutation leaves.
#[derive(Clone, Debug, PartialEq, dsl::Mutations, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(feature = "test-support", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "test-support", serde(tag = "mutation", rename_all = "camelCase"))]
#[mutations(snapshot = En1998Snapshot, diff = En1998Diff, schema = "s.norm-eurocode-ground.en1998", reference = En1998Snapshot, reference_diff = En1998Diff, group)]
#[value(wire_variants, tag = "mutation", rename_all = "camelCase")]
pub enum MembersWallMutation {
    ChangeMemberFastenerDiameterMm(change_member_fastener_diameter_mm::ChangeMemberFastenerDiameterMm),
    ChangeMemberTimberThicknessMm(change_member_timber_thickness_mm::ChangeMemberTimberThicknessMm),
    ChangeMemberWallThicknessM(change_member_wall_thickness_m::ChangeMemberWallThicknessM),
    ChangeMemberWallEffHeightM(change_member_wall_eff_height_m::ChangeMemberWallEffHeightM),
    ChangeAssessmentChordDemandRad(change_assessment_chord_demand_rad::ChangeAssessmentChordDemandRad),
    ChangeAssessmentChordYieldRad(change_assessment_chord_yield_rad::ChangeAssessmentChordYieldRad),
    ChangeAssessmentRetrofitYieldRad(change_assessment_retrofit_yield_rad::ChangeAssessmentRetrofitYieldRad),
    ChangeAssessmentChordUltRad(change_assessment_chord_ult_rad::ChangeAssessmentChordUltRad),
    ChangeAssessmentRetrofitUltRad(change_assessment_retrofit_ult_rad::ChangeAssessmentRetrofitUltRad),
}
