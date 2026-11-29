//! 🚛 EN 1991 special vehicles mutation leaves: special vehicle, special vehicle designation, special vehicle x and more.

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

//#region 🪢️Mounts
#[path = "../🚛️change-special-vehicle-designation/🦀️.rs"]
pub mod change_special_vehicle_designation;
#[path = "../🚛️change-special-vehicle-x/🦀️.rs"]
pub mod change_special_vehicle_x;
#[path = "../🚛️change-special-vehicle-y/🦀️.rs"]
pub mod change_special_vehicle_y;
#[path = "../🚛️insert-special-vehicle/🦀️.rs"]
pub mod insert_special_vehicle;
#[path = "../🚛️remove-special-vehicle/🦀️.rs"]
pub mod remove_special_vehicle;
//#endregion 🪢️Mounts

extern crate semio_os_kernel as semio_os_command;
use semio_s_artifact_norm_en1991_diff::En1991Diff;
use semio_s_artifact_norm_en1991_model::En1991Snapshot;

/// 🧩️ Dispatch for the special vehicles mutation leaves.
#[derive(Clone, Debug, PartialEq, dsl::Mutations, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(feature = "test-support", derive(serde::Serialize, serde::Deserialize))]
#[mutations(snapshot = En1991Snapshot, diff = En1991Diff, schema = "s.norm-eurocode.en1991", reference = En1991Snapshot, reference_diff = En1991Diff, group)]
#[value(wire_variants)]
pub enum SpecialVehiclesMutation {
    ChangeSpecialVehicleDesignation(change_special_vehicle_designation::ChangeSpecialVehicleDesignation),
    ChangeSpecialVehicleX(change_special_vehicle_x::ChangeSpecialVehicleX),
    ChangeSpecialVehicleY(change_special_vehicle_y::ChangeSpecialVehicleY),
    InsertSpecialVehicle(insert_special_vehicle::InsertSpecialVehicle),
    RemoveSpecialVehicle(remove_special_vehicle::RemoveSpecialVehicle),
}
