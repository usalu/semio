//! 🧩️ EN 1993 row mutation leaves: joint-plate, foundation-block.

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

//#region 🪢️Mounts
#[path = "../➕️insert-joint-plate/🦀️.rs"]
pub mod insert_joint_plate;
#[path = "../➖️remove-joint-plate/🦀️.rs"]
pub mod remove_joint_plate;
#[path = "../➕️insert-foundation-block/🦀️.rs"]
pub mod insert_foundation_block;
#[path = "../➖️remove-foundation-block/🦀️.rs"]
pub mod remove_foundation_block;
#[path = "../➕️insert-frame-member-basis/🦀️.rs"]
pub mod insert_frame_member_basis;
#[path = "../➖️remove-frame-member-basis/🦀️.rs"]
pub mod remove_frame_member_basis;
#[path = "../➕️insert-frame-action/🦀️.rs"]
pub mod insert_frame_action;
#[path = "../➖️remove-frame-action/🦀️.rs"]
pub mod remove_frame_action;
//#endregion 🪢️Mounts

//#region 🔖️Group
extern crate semio_os_kernel as semio_os_command;
use semio_s_artifact_norm_en1993_diff::En1993Diff;
use semio_s_artifact_norm_en1993_model::En1993Snapshot;

/// 🧩️ Dispatch group of the `🧩️plate-rows` mutation leaves; its root aggregate forwards to it by wire tag.
#[derive(Clone, Debug, PartialEq, dsl::Mutations, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[mutations(snapshot = En1993Snapshot, diff = En1993Diff, schema = "s.norm-eurocode-structural.en1993", reference = En1993Snapshot, reference_diff = En1993Diff, group)]
#[value(wire_variants)]
pub enum PlateRowsMutation {
    InsertJointPlate(insert_joint_plate::InsertJointPlate),
    RemoveJointPlate(remove_joint_plate::RemoveJointPlate),
    InsertFoundationBlock(insert_foundation_block::InsertFoundationBlock),
    RemoveFoundationBlock(remove_foundation_block::RemoveFoundationBlock),
    InsertFrameMemberBasis(insert_frame_member_basis::InsertFrameMemberBasis),
    RemoveFrameMemberBasis(remove_frame_member_basis::RemoveFrameMemberBasis),
    InsertFrameAction(insert_frame_action::InsertFrameAction),
    RemoveFrameAction(remove_frame_action::RemoveFrameAction),
}
//#endregion 🔖️Group
