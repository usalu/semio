//! 🚛 SupportCollision mutation leaves: insert, remove and one set-field kind per settable field.

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

//#region 🪢️Mounts
#[path = "../⚙️change-support-collision-position-x/🦀️.rs"]
pub mod change_support_collision_position_x;
#[path = "../⚙️change-support-collision-height/🦀️.rs"]
pub mod change_support_collision_height;
#[path = "../⚙️change-support-collision-assumed-force-y/🦀️.rs"]
pub mod change_support_collision_assumed_force_y;
#[path = "../⚙️change-support-collision-assumed-force-x/🦀️.rs"]
pub mod change_support_collision_assumed_force_x;
#[path = "../⚙️insert-support-collision/🦀️.rs"]
pub mod insert_support_collision;
#[path = "../⚙️remove-support-collision/🦀️.rs"]
pub mod remove_support_collision;
#[path = "../🛤️change-support-collision-location/🦀️.rs"]
pub mod change_support_collision_location;
//#endregion 🪢️Mounts

extern crate semio_os_kernel as semio_os_command;
use semio_s_artifact_norm_en1991_diff::En1991Diff;
use semio_s_artifact_norm_en1991_model::En1991Snapshot;

/// 🧩️ Dispatch for the support collisions mutation leaves.
#[derive(Clone, Debug, PartialEq, dsl::Mutations, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(feature = "test-support", derive(serde::Serialize, serde::Deserialize))]
#[mutations(snapshot = En1991Snapshot, diff = En1991Diff, schema = "s.norm-eurocode.en1991", reference = En1991Snapshot, reference_diff = En1991Diff, group)]
#[value(wire_variants)]
pub enum SupportCollisionsMutation {
    ChangeSupportCollisionLocation(change_support_collision_location::ChangeSupportCollisionLocation),
    ChangeSupportCollisionPositionX(change_support_collision_position_x::ChangeSupportCollisionPositionX),
    ChangeSupportCollisionHeight(change_support_collision_height::ChangeSupportCollisionHeight),
    ChangeSupportCollisionAssumedForceY(change_support_collision_assumed_force_y::ChangeSupportCollisionAssumedForceY),
    ChangeSupportCollisionAssumedForceX(change_support_collision_assumed_force_x::ChangeSupportCollisionAssumedForceX),
    InsertSupportCollision(insert_support_collision::InsertSupportCollision),
    RemoveSupportCollision(remove_support_collision::RemoveSupportCollision),
}
