//! 🔗️ EN 1998 critical region mutation leaves (part 2).

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

//#region 🪢️Mounts
#[path = "../📍️change-critical-region-core-width-m/🦀️.rs"]
pub mod change_critical_region_core_width_m;
#[path = "../📍️change-critical-region-core-depth-m/🦀️.rs"]
pub mod change_critical_region_core_depth_m;
#[path = "../📍️change-critical-region-axial-force-n/🦀️.rs"]
pub mod change_critical_region_axial_force_n;
#[path = "../📍️change-critical-region-concrete-fcd/🦀️.rs"]
pub mod change_critical_region_concrete_fcd;
#[path = "../📍️change-critical-region-steel-fyd/🦀️.rs"]
pub mod change_critical_region_steel_fyd;
#[path = "../📍️change-critical-region-hoop-fywd/🦀️.rs"]
pub mod change_critical_region_hoop_fywd;
#[path = "../📍️change-critical-region-long-steel-area/🦀️.rs"]
pub mod change_critical_region_long_steel_area;
#[path = "../📍️change-critical-region-long-bar-dia/🦀️.rs"]
pub mod change_critical_region_long_bar_dia;
//#endregion 🪢️Mounts

extern crate semio_os_kernel as semio_os_command;
use semio_s_artifact_norm_en1998_diff::En1998Diff;
use semio_s_artifact_norm_en1998_model::En1998Snapshot;

/// 🧩️ Dispatch for the critical regions more mutation leaves.
#[derive(Clone, Debug, PartialEq, dsl::Mutations, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(feature = "test-support", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "test-support", serde(tag = "mutation", rename_all = "camelCase"))]
#[mutations(snapshot = En1998Snapshot, diff = En1998Diff, schema = "s.norm-eurocode-ground.en1998", reference = En1998Snapshot, reference_diff = En1998Diff, group)]
#[value(wire_variants, tag = "mutation", rename_all = "camelCase")]
pub enum CriticalRegionsMoreMutation {
    ChangeCriticalRegionCoreWidthM(change_critical_region_core_width_m::ChangeCriticalRegionCoreWidthM),
    ChangeCriticalRegionCoreDepthM(change_critical_region_core_depth_m::ChangeCriticalRegionCoreDepthM),
    ChangeCriticalRegionAxialForceN(change_critical_region_axial_force_n::ChangeCriticalRegionAxialForceN),
    ChangeCriticalRegionConcreteDesignStrengthMpa(change_critical_region_concrete_fcd::ChangeCriticalRegionConcreteDesignStrengthMpa),
    ChangeCriticalRegionSteelDesignYieldMpa(change_critical_region_steel_fyd::ChangeCriticalRegionSteelDesignYieldMpa),
    ChangeCriticalRegionHoopDesignYieldMpa(change_critical_region_hoop_fywd::ChangeCriticalRegionHoopDesignYieldMpa),
    ChangeCriticalRegionLongitudinalSteelAreaM2(change_critical_region_long_steel_area::ChangeCriticalRegionLongitudinalSteelAreaM2),
    ChangeCriticalRegionLongitudinalBarDiameterM(change_critical_region_long_bar_dia::ChangeCriticalRegionLongitudinalBarDiameterM),
}
