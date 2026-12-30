//! 🏢️ EN 1998 buildings envelope mutation leaves: v s30 m s, setback ratio, plan envelope gap ratio.

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

//#region 🪢️Mounts
#[path = "../✏️change-site-vs30-ms/🦀️.rs"]
pub mod change_site_v_s30_m_s;
#[path = "../✏️change-building-setback-ratio/🦀️.rs"]
pub mod change_building_setback_ratio;
#[path = "../✏️change-building-plan-env-gap-ratio/🦀️.rs"]
pub mod change_building_plan_env_gap_ratio;
#[path = "../✏️change-building-joint-gap-m/🦀️.rs"]
pub mod change_building_joint_gap_m;
//#endregion 🪢️Mounts

pub use semio_s_artifact_norm_en1998_mut_buildings_envelope_more::{change_building_col_moment_sum_nm, change_building_beam_moment_sum_nm, change_building_storey_stiffness_ratio, change_building_storey_stiffness_basis, change_building_analysis_method, change_building_structural_model};

extern crate semio_os_kernel as semio_os_command;
use semio_s_artifact_norm_en1998_diff::En1998Diff;
use semio_s_artifact_norm_en1998_model::En1998Snapshot;

/// 🧩️ Dispatch for the buildings envelope mutation leaves.
#[derive(Clone, Debug, PartialEq, dsl::Mutations, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(feature = "test-support", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "test-support", serde(tag = "mutation", rename_all = "camelCase"))]
#[mutations(snapshot = En1998Snapshot, diff = En1998Diff, schema = "s.norm-eurocode-ground.en1998", reference = En1998Snapshot, reference_diff = En1998Diff, group)]
#[value(wire_variants, tag = "mutation", rename_all = "camelCase")]
pub enum BuildingsEnvelopeMutation {
    ChangeSiteVS30MS(change_site_v_s30_m_s::ChangeSiteVS30MS),
    ChangeBuildingSetbackRatio(change_building_setback_ratio::ChangeBuildingSetbackRatio),
    ChangeBuildingPlanEnvGapRatio(change_building_plan_env_gap_ratio::ChangeBuildingPlanEnvGapRatio),
    ChangeBuildingJointGapM(change_building_joint_gap_m::ChangeBuildingJointGapM),
}
