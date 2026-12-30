//! 🔗️ EN 1998 isolation system mutation leaves.

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

//#region 🪢️Mounts
#[path = "../➕️insert-isolation-system/🦀️.rs"]
pub mod insert_isolation_system;
#[path = "../➖️remove-isolation-system/🦀️.rs"]
pub mod remove_isolation_system;
#[path = "../✏️change-isolation-system-bridge-id/🦀️.rs"]
pub mod change_isolation_system_bridge_id;
#[path = "../✏️change-isolation-system-building-id/🦀️.rs"]
pub mod change_isolation_system_building_id;
#[path = "../📍️change-isolation-system-strength-n/🦀️.rs"]
pub mod change_isolation_system_strength_n;
#[path = "../📍️change-isolation-system-stiffness/🦀️.rs"]
pub mod change_isolation_system_stiffness;
#[path = "../📍️change-isolation-system-yield-disp-m/🦀️.rs"]
pub mod change_isolation_system_yield_disp_m;
#[path = "../📍️change-isolation-system-capacity-m/🦀️.rs"]
pub mod change_isolation_system_capacity_m;
#[path = "../📍️change-isolation-system-offset-m/🦀️.rs"]
pub mod change_isolation_system_offset_m;
//#endregion 🪢️Mounts

extern crate semio_os_kernel as semio_os_command;
use semio_s_artifact_norm_en1998_diff::En1998Diff;
use semio_s_artifact_norm_en1998_model::En1998Snapshot;

/// 🧩️ Dispatch for the isolation systems mutation leaves.
#[derive(Clone, Debug, PartialEq, dsl::Mutations, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(feature = "test-support", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "test-support", serde(tag = "mutation", rename_all = "camelCase"))]
#[mutations(snapshot = En1998Snapshot, diff = En1998Diff, schema = "s.norm-eurocode-ground.en1998", reference = En1998Snapshot, reference_diff = En1998Diff, group)]
#[value(wire_variants, tag = "mutation", rename_all = "camelCase")]
pub enum IsolationSystemsMutation {
    InsertIsolationSystem(insert_isolation_system::InsertIsolationSystem),
    RemoveIsolationSystem(remove_isolation_system::RemoveIsolationSystem),
    ChangeIsolationSystemBridgeId(change_isolation_system_bridge_id::ChangeIsolationSystemBridgeId),
    ChangeIsolationSystemBuildingId(change_isolation_system_building_id::ChangeIsolationSystemBuildingId),
    ChangeIsolationSystemStrengthN(change_isolation_system_strength_n::ChangeIsolationSystemStrengthN),
    ChangeIsolationSystemStiffnessNPerM(change_isolation_system_stiffness::ChangeIsolationSystemStiffnessNPerM),
    ChangeIsolationSystemYieldDisplacementM(change_isolation_system_yield_disp_m::ChangeIsolationSystemYieldDisplacementM),
    ChangeIsolationSystemCapacityM(change_isolation_system_capacity_m::ChangeIsolationSystemCapacityM),
    ChangeIsolationSystemOffsetM(change_isolation_system_offset_m::ChangeIsolationSystemOffsetM),
}
