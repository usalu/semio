//! 🔗️ EN 1998 critical region mutation leaves (part 3).

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

//#region 🪢️Mounts
#[path = "../📍️change-critical-region-long-bar-max/🦀️.rs"]
pub mod change_critical_region_long_bar_max;
#[path = "../📍️change-critical-region-hoop-diameter-m/🦀️.rs"]
pub mod change_critical_region_hoop_diameter_m;
#[path = "../📍️change-critical-region-hoop-spacing-m/🦀️.rs"]
pub mod change_critical_region_hoop_spacing_m;
#[path = "../📍️change-critical-region-hoop-legs-x/🦀️.rs"]
pub mod change_critical_region_hoop_legs_x;
#[path = "../📍️change-critical-region-hoop-legs-y/🦀️.rs"]
pub mod change_critical_region_hoop_legs_y;
#[path = "../📍️change-critical-region-restr-bar-count/🦀️.rs"]
pub mod change_critical_region_restr_bar_count;
#[path = "../📍️change-critical-region-restr-bar-space/🦀️.rs"]
pub mod change_critical_region_restr_bar_space;
//#endregion 🪢️Mounts

extern crate semio_os_kernel as semio_os_command;
use semio_s_artifact_norm_en1998_diff::En1998Diff;
use semio_s_artifact_norm_en1998_model::En1998Snapshot;

/// 🧩️ Dispatch for the critical regions rest mutation leaves.
#[derive(Clone, Debug, PartialEq, dsl::Mutations, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(feature = "test-support", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "test-support", serde(tag = "mutation", rename_all = "camelCase"))]
#[mutations(snapshot = En1998Snapshot, diff = En1998Diff, schema = "s.norm-eurocode-ground.en1998", reference = En1998Snapshot, reference_diff = En1998Diff, group)]
#[value(wire_variants, tag = "mutation", rename_all = "camelCase")]
pub enum CriticalRegionsRestMutation {
    ChangeCriticalRegionLongitudinalBarMaxDiameterM(change_critical_region_long_bar_max::ChangeCriticalRegionLongitudinalBarMaxDiameterM),
    ChangeCriticalRegionHoopDiameterM(change_critical_region_hoop_diameter_m::ChangeCriticalRegionHoopDiameterM),
    ChangeCriticalRegionHoopSpacingM(change_critical_region_hoop_spacing_m::ChangeCriticalRegionHoopSpacingM),
    ChangeCriticalRegionHoopLegsX(change_critical_region_hoop_legs_x::ChangeCriticalRegionHoopLegsX),
    ChangeCriticalRegionHoopLegsY(change_critical_region_hoop_legs_y::ChangeCriticalRegionHoopLegsY),
    ChangeCriticalRegionRestrainedBarCount(change_critical_region_restr_bar_count::ChangeCriticalRegionRestrainedBarCount),
    ChangeCriticalRegionRestrainedBarSpacingM(change_critical_region_restr_bar_space::ChangeCriticalRegionRestrainedBarSpacingM),
}
