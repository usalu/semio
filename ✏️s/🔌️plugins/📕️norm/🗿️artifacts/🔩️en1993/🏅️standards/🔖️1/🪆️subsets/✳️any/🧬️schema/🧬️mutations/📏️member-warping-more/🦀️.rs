//! more mutation leaves

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

//#region 🪢️Mounts
#[path = "../🧱️change-frame-member-basis-member-id/🦀️.rs"]
pub mod change_frame_member_basis_member_id;
#[path = "../🧱️change-frame-action-end-ratio/🦀️.rs"]
pub mod change_frame_action_end_ratio;
#[path = "../🧱️change-frame-action-start-ratio/🦀️.rs"]
pub mod change_frame_action_start_ratio;
#[path = "../🧱️change-frame-action-fz/🦀️.rs"]
pub mod change_frame_action_fz;
#[path = "../🧱️change-frame-action-fx/🦀️.rs"]
pub mod change_frame_action_fx;
//#endregion 🪢️Mounts

//#region 🔖️Group
extern crate semio_os_kernel as semio_os_command;
use semio_s_artifact_norm_en1993_diff::En1993Diff;
use semio_s_artifact_norm_en1993_model::En1993Snapshot;

/// 🧩️ Dispatch group of the `📏️member-warping-more` mutation leaves; its root aggregate forwards to it by wire tag.
#[derive(Clone, Debug, PartialEq, dsl::Mutations, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[mutations(snapshot = En1993Snapshot, diff = En1993Diff, schema = "s.norm-eurocode-structural.en1993", reference = En1993Snapshot, reference_diff = En1993Diff, group)]
#[value(wire_variants)]
pub enum MemberWarpingMoreMutation {
    ChangeFrameMemberBasisMemberId(change_frame_member_basis_member_id::ChangeFrameMemberBasisMemberId),
    ChangeFrameActionEndRatio(change_frame_action_end_ratio::ChangeFrameActionEndRatio),
    ChangeFrameActionStartRatio(change_frame_action_start_ratio::ChangeFrameActionStartRatio),
    ChangeFrameActionFz(change_frame_action_fz::ChangeFrameActionFz),
    ChangeFrameActionFx(change_frame_action_fx::ChangeFrameActionFx),
}
//#endregion 🔖️Group
