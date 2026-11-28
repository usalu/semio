//! 🔩️ EN 1993 connections mutation leaves.

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

//#region 🪢️Mounts
#[path = "../➕️insert-joint/🦀️.rs"]
pub mod insert_joint;
#[path = "../➕️insert-load-case/🦀️.rs"]
pub mod insert_load_case;
#[path = "../➕️insert-member-action/🦀️.rs"]
pub mod insert_member_action;
#[path = "../➖️remove-joint/🦀️.rs"]
pub mod remove_joint;
#[path = "../➖️remove-load-case/🦀️.rs"]
pub mod remove_load_case;
#[path = "../➖️remove-member-action/🦀️.rs"]
pub mod remove_member_action;
//#endregion 🪢️Mounts

//#region 🔖️Group
extern crate semio_os_kernel as semio_os_command;
use semio_s_artifact_norm_en1993_diff::En1993Diff;
use semio_s_artifact_norm_en1993_model::En1993Snapshot;

/// 🧩️ Dispatch group of the `🔩️connections` mutation leaves; its root aggregate forwards to it by wire tag.
#[derive(Clone, Debug, PartialEq, dsl::Mutations, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[mutations(snapshot = En1993Snapshot, diff = En1993Diff, schema = "s.norm-eurocode-structural.en1993", reference = En1993Snapshot, reference_diff = En1993Diff, group)]
#[value(wire_variants)]
pub enum ConnectionsMutation {
    InsertLoadCase(insert_load_case::InsertLoadCase),
    RemoveLoadCase(remove_load_case::RemoveLoadCase),
    InsertMemberAction(insert_member_action::InsertMemberAction),
    RemoveMemberAction(remove_member_action::RemoveMemberAction),
    InsertJoint(insert_joint::InsertJoint),
    RemoveJoint(remove_joint::RemoveJoint),
}
//#endregion 🔖️Group
