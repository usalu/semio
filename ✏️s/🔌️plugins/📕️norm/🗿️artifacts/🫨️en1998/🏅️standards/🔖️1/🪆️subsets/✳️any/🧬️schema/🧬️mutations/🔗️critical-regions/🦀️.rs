//! 🔗️ EN 1998 critical region mutation leaves (part 1).

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

//#region 🪢️Mounts
#[path = "../➕️insert-critical-region/🦀️.rs"]
pub mod insert_critical_region;
#[path = "../➖️remove-critical-region/🦀️.rs"]
pub mod remove_critical_region;
#[path = "../✏️change-critical-region-building-id/🦀️.rs"]
pub mod change_critical_region_building_id;
#[path = "../✏️change-critical-region-member-id/🦀️.rs"]
pub mod change_critical_region_member_id;
#[path = "../📍️change-critical-region-section-width-m/🦀️.rs"]
pub mod change_critical_region_section_width_m;
#[path = "../📍️change-critical-region-section-depth-m/🦀️.rs"]
pub mod change_critical_region_section_depth_m;
#[path = "../📍️change-critical-region-clear-length-m/🦀️.rs"]
pub mod change_critical_region_clear_length_m;
#[path = "../📍️change-critical-region-hooped-length-m/🦀️.rs"]
pub mod change_critical_region_hooped_length_m;
//#endregion 🪢️Mounts

extern crate semio_os_kernel as semio_os_command;
use semio_s_artifact_norm_en1998_diff::En1998Diff;
use semio_s_artifact_norm_en1998_model::En1998Snapshot;

/// 🧩️ Dispatch for the critical regions mutation leaves.
#[derive(Clone, Debug, PartialEq, dsl::Mutations, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(feature = "test-support", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "test-support", serde(tag = "mutation", rename_all = "camelCase"))]
#[mutations(snapshot = En1998Snapshot, diff = En1998Diff, schema = "s.norm-eurocode-ground.en1998", reference = En1998Snapshot, reference_diff = En1998Diff, group)]
#[value(wire_variants, tag = "mutation", rename_all = "camelCase")]
pub enum CriticalRegionsMutation {
    InsertCriticalRegion(insert_critical_region::InsertCriticalRegion),
    RemoveCriticalRegion(remove_critical_region::RemoveCriticalRegion),
    ChangeCriticalRegionBuildingId(change_critical_region_building_id::ChangeCriticalRegionBuildingId),
    ChangeCriticalRegionMemberId(change_critical_region_member_id::ChangeCriticalRegionMemberId),
    ChangeCriticalRegionSectionWidthM(change_critical_region_section_width_m::ChangeCriticalRegionSectionWidthM),
    ChangeCriticalRegionSectionDepthM(change_critical_region_section_depth_m::ChangeCriticalRegionSectionDepthM),
    ChangeCriticalRegionClearLengthM(change_critical_region_clear_length_m::ChangeCriticalRegionClearLengthM),
    ChangeCriticalRegionHoopedLengthM(change_critical_region_hooped_length_m::ChangeCriticalRegionHoopedLengthM),
}
