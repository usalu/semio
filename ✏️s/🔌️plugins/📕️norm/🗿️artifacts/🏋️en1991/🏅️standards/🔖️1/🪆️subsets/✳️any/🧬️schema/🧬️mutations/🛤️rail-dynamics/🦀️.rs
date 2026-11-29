//! 🛤 EN 1991 rail dynamics mutation leaves: rail dynamic, rail dynamic determinant length, rail dynamic maintenance and more.

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

//#region 🪢️Mounts
#[path = "../🛤️change-rail-dynamic-determinant-length/🦀️.rs"]
pub mod change_rail_dynamic_determinant_length;
#[path = "../🛤️change-rail-dynamic-maintenance/🦀️.rs"]
pub mod change_rail_dynamic_maintenance;
#[path = "../🛤️insert-rail-dynamic/🦀️.rs"]
pub mod insert_rail_dynamic;
#[path = "../🛤️remove-rail-dynamic/🦀️.rs"]
pub mod remove_rail_dynamic;
//#endregion 🪢️Mounts

extern crate semio_os_kernel as semio_os_command;
use semio_s_artifact_norm_en1991_diff::En1991Diff;
use semio_s_artifact_norm_en1991_model::En1991Snapshot;

/// 🧩️ Dispatch for the rail dynamics mutation leaves.
#[derive(Clone, Debug, PartialEq, dsl::Mutations, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(feature = "test-support", derive(serde::Serialize, serde::Deserialize))]
#[mutations(snapshot = En1991Snapshot, diff = En1991Diff, schema = "s.norm-eurocode.en1991", reference = En1991Snapshot, reference_diff = En1991Diff, group)]
#[value(wire_variants)]
pub enum RailDynamicsMutation {
    ChangeRailDynamicDeterminantLength(change_rail_dynamic_determinant_length::ChangeRailDynamicDeterminantLength),
    ChangeRailDynamicMaintenance(change_rail_dynamic_maintenance::ChangeRailDynamicMaintenance),
    InsertRailDynamic(insert_rail_dynamic::InsertRailDynamic),
    RemoveRailDynamic(remove_rail_dynamic::RemoveRailDynamic),
}
