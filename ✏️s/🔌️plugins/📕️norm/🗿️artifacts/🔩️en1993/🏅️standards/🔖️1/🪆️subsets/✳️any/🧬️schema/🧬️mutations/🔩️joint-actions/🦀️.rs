//! 🔩️ EN 1993 joint action element mutation kinds.

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

//#region 🪢️Mounts
#[path = "../➕️insert-joint-action/🦀️.rs"]
pub mod insert_joint_action;
#[path = "../➖️remove-joint-action/🦀️.rs"]
pub mod remove_joint_action;
#[path = "../🔩️change-joint-action-load-case-id/🦀️.rs"]
pub mod change_joint_action_load_case_id;
#[path = "../🔩️change-joint-action-shear/🦀️.rs"]
pub mod change_joint_action_shear;
#[path = "../🔩️change-joint-action-tension/🦀️.rs"]
pub mod change_joint_action_tension;
//#endregion 🪢️Mounts

//#region 🔖️Group
extern crate semio_os_kernel as semio_os_command;
use semio_s_artifact_norm_en1993_diff::En1993Diff;
use semio_s_artifact_norm_en1993_model::En1993Snapshot;

/// 🧩️ Dispatch group of the `🔩️joint-actions` mutation leaves; its root aggregate forwards to it by wire tag.
#[derive(Clone, Debug, PartialEq, dsl::Mutations, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[mutations(snapshot = En1993Snapshot, diff = En1993Diff, schema = "s.norm-eurocode-structural.en1993", reference = En1993Snapshot, reference_diff = En1993Diff, group)]
#[value(wire_variants)]
pub enum JointActionsMutation {
    InsertJointAction(insert_joint_action::InsertJointAction),
    RemoveJointAction(remove_joint_action::RemoveJointAction),
    ChangeJointActionLoadCaseId(change_joint_action_load_case_id::ChangeJointActionLoadCaseId),
    ChangeJointActionShear(change_joint_action_shear::ChangeJointActionShear),
    ChangeJointActionTension(change_joint_action_tension::ChangeJointActionTension),
}
//#endregion 🔖️Group
