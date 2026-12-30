//! 🏗️ EN 1998 foundations liq mutation leaves: liq n160, liq fines percent, liq depth m.

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

//#region 🪢️Mounts
#[path = "../✏️change-foundation-liq-n160/🦀️.rs"]
pub mod change_foundation_liq_n160;
#[path = "../✏️change-foundation-liq-fines-percent/🦀️.rs"]
pub mod change_foundation_liq_fines_percent;
#[path = "../✏️change-foundation-liq-depth-m/🦀️.rs"]
pub mod change_foundation_liq_depth_m;
#[path = "../✏️change-foundation-liq-water-depth-m/🦀️.rs"]
pub mod change_foundation_liq_water_depth_m;
#[path = "../✏️change-foundation-liq-unit-wt-nm3/🦀️.rs"]
pub mod change_foundation_liq_unit_wt_n_m3;
#[path = "../✏️change-foundation-liq-magnitude/🦀️.rs"]
pub mod change_foundation_liq_magnitude;
//#endregion 🪢️Mounts

extern crate semio_os_kernel as semio_os_command;
use semio_s_artifact_norm_en1998_diff::En1998Diff;
use semio_s_artifact_norm_en1998_model::En1998Snapshot;

/// 🧩️ Dispatch for the foundations liq mutation leaves.
#[derive(Clone, Debug, PartialEq, dsl::Mutations, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(feature = "test-support", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "test-support", serde(tag = "mutation", rename_all = "camelCase"))]
#[mutations(snapshot = En1998Snapshot, diff = En1998Diff, schema = "s.norm-eurocode-ground.en1998", reference = En1998Snapshot, reference_diff = En1998Diff, group)]
#[value(wire_variants, tag = "mutation", rename_all = "camelCase")]
pub enum FoundationsLiqMutation {
    ChangeFoundationLiqN160(change_foundation_liq_n160::ChangeFoundationLiqN160),
    ChangeFoundationLiqFinesPercent(change_foundation_liq_fines_percent::ChangeFoundationLiqFinesPercent),
    ChangeFoundationLiqDepthM(change_foundation_liq_depth_m::ChangeFoundationLiqDepthM),
    ChangeFoundationLiqWaterDepthM(change_foundation_liq_water_depth_m::ChangeFoundationLiqWaterDepthM),
    ChangeFoundationLiqUnitWtNM3(change_foundation_liq_unit_wt_n_m3::ChangeFoundationLiqUnitWtNM3),
    ChangeFoundationLiqMagnitude(change_foundation_liq_magnitude::ChangeFoundationLiqMagnitude),
}
