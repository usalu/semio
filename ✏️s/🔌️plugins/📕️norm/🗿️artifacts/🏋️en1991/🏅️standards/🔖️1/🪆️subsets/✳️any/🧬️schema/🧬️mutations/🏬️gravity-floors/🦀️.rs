//! 🏬️ EN 1991 gravity floor mutation leaves.

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

//#region 🪢️Mounts
#[path = "../🏢change-floor-assumed-qk/🦀️.rs"]
pub mod change_floor_assumed_qk;
#[path = "../➕️insert-floor/🦀️.rs"]
pub mod insert_floor;
#[path = "../➖️remove-floor/🦀️.rs"]
pub mod remove_floor;
#[path = "../🗺️change-floor-area/🦀️.rs"]
pub mod change_floor_area;
//#endregion 🪢️Mounts

extern crate semio_os_kernel as semio_os_command;
use semio_s_artifact_norm_en1991_diff::En1991Diff;
use semio_s_artifact_norm_en1991_model::En1991Snapshot;

/// 🧩️ Dispatch for the gravity floors mutation leaves.
#[derive(Clone, Debug, PartialEq, dsl::Mutations, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(feature = "test-support", derive(serde::Serialize, serde::Deserialize))]
#[mutations(snapshot = En1991Snapshot, diff = En1991Diff, schema = "s.norm-eurocode.en1991", reference = En1991Snapshot, reference_diff = En1991Diff, group)]
#[value(wire_variants)]
pub enum GravityFloorsMutation {
    ChangeFloorAssumedQk(change_floor_assumed_qk::ChangeFloorAssumedQk),
    InsertFloor(insert_floor::InsertFloor),
    RemoveFloor(remove_floor::RemoveFloor),
    ChangeFloorArea(change_floor_area::ChangeFloorArea),
}
