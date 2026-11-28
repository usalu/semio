//! 📏️ EN 1993 member mutation leaves: warping support.

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

//#region 🪢️Mounts
#[path = "../📏️change-member-warping-support/🦀️.rs"]
pub mod change_member_warping_support;
#[path = "../📏️change-frame-member-basis-basis/🦀️.rs"]
pub mod change_frame_member_basis_basis;
#[path = "../📏️change-frame-action-kind/🦀️.rs"]
pub mod change_frame_action_kind;
#[path = "../📏️change-joint-plate-group-method/🦀️.rs"]
pub mod change_joint_plate_group_method;
#[path = "../🧱️change-frame-action-target-id/🦀️.rs"]
pub mod change_frame_action_target_id;
#[path = "../🧱️change-frame-action-load-case-id/🦀️.rs"]
pub mod change_frame_action_load_case_id;
//#endregion 🪢️Mounts

pub use semio_s_artifact_norm_en1993_mut_member_warping_more::{change_frame_member_basis_member_id, change_frame_action_end_ratio, change_frame_action_start_ratio, change_frame_action_fz, change_frame_action_fx};

//#region 🔖️Group
extern crate semio_os_kernel as semio_os_command;
use semio_s_artifact_norm_en1993_diff::En1993Diff;
use semio_s_artifact_norm_en1993_model::En1993Snapshot;

/// 🧩️ Dispatch group of the `📏️member-warping` mutation leaves; its root aggregate forwards to it by wire tag.
#[derive(Clone, Debug, PartialEq, dsl::Mutations, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[mutations(snapshot = En1993Snapshot, diff = En1993Diff, schema = "s.norm-eurocode-structural.en1993", reference = En1993Snapshot, reference_diff = En1993Diff, group)]
#[value(wire_variants)]
pub enum MemberWarpingMutation {
    ChangeMemberWarpingSupport(change_member_warping_support::ChangeMemberWarpingSupport),
    ChangeFrameMemberBasisBasis(change_frame_member_basis_basis::ChangeFrameMemberBasisBasis),
    ChangeFrameActionKind(change_frame_action_kind::ChangeFrameActionKind),
    ChangeJointPlateGroupMethod(change_joint_plate_group_method::ChangeJointPlateGroupMethod),
    ChangeFrameActionTargetId(change_frame_action_target_id::ChangeFrameActionTargetId),
    ChangeFrameActionLoadCaseId(change_frame_action_load_case_id::ChangeFrameActionLoadCaseId),
}
//#endregion 🔖️Group
