//! 🚁 EN 1991 helicopter landings mutation leaves: helicopter, helicopter assumed force, helicopter height and more.

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

//#region 🪢️Mounts
#[path = "../🚁️change-helicopter-mass/🦀️.rs"]
pub mod change_helicopter_mass;
#[path = "../🚁️change-helicopter-x/🦀️.rs"]
pub mod change_helicopter_x;
#[path = "../🚁️change-helicopter-y/🦀️.rs"]
pub mod change_helicopter_y;
#[path = "../🚁️change-helicopter-height/🦀️.rs"]
pub mod change_helicopter_height;
#[path = "../🚁️change-helicopter-assumed-force/🦀️.rs"]
pub mod change_helicopter_assumed_force;
#[path = "../🚁️insert-helicopter/🦀️.rs"]
pub mod insert_helicopter;
#[path = "../🚁️remove-helicopter/🦀️.rs"]
pub mod remove_helicopter;
//#endregion 🪢️Mounts

extern crate semio_os_kernel as semio_os_command;
use semio_s_artifact_norm_en1991_diff::En1991Diff;
use semio_s_artifact_norm_en1991_model::En1991Snapshot;

/// 🧩️ Dispatch for the helicopter landings mutation leaves.
#[derive(Clone, Debug, PartialEq, dsl::Mutations, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(feature = "test-support", derive(serde::Serialize, serde::Deserialize))]
#[mutations(snapshot = En1991Snapshot, diff = En1991Diff, schema = "s.norm-eurocode.en1991", reference = En1991Snapshot, reference_diff = En1991Diff, group)]
#[value(wire_variants)]
pub enum HelicopterLandingsMutation {
    ChangeHelicopterMass(change_helicopter_mass::ChangeHelicopterMass),
    ChangeHelicopterX(change_helicopter_x::ChangeHelicopterX),
    ChangeHelicopterY(change_helicopter_y::ChangeHelicopterY),
    ChangeHelicopterHeight(change_helicopter_height::ChangeHelicopterHeight),
    ChangeHelicopterAssumedForce(change_helicopter_assumed_force::ChangeHelicopterAssumedForce),
    InsertHelicopter(insert_helicopter::InsertHelicopter),
    RemoveHelicopter(remove_helicopter::RemoveHelicopter),
}
