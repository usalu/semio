//! 🕸️ EN 1993 frame bar mutation leaves: member id, label, start node id and more.

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

//#region 🪢️Mounts
#[path = "../🕸️change-frame-bar-member-id/🦀️.rs"]
pub mod change_frame_bar_member_id;
#[path = "../🕸️change-frame-bar-label/🦀️.rs"]
pub mod change_frame_bar_label;
#[path = "../🕸️change-frame-bar-start-node-id/🦀️.rs"]
pub mod change_frame_bar_start_node_id;
#[path = "../🕸️change-frame-bar-end-node-id/🦀️.rs"]
pub mod change_frame_bar_end_node_id;
#[path = "../🕸️change-frame-bar-release-start/🦀️.rs"]
pub mod change_frame_bar_release_start;
#[path = "../🕸️change-frame-bar-release-end/🦀️.rs"]
pub mod change_frame_bar_release_end;
//#endregion 🪢️Mounts

//#region 🔖️Group
extern crate semio_os_kernel as semio_os_command;
use semio_s_artifact_norm_en1993_diff::En1993Diff;
use semio_s_artifact_norm_en1993_model::En1993Snapshot;

/// 🧩️ Dispatch group of the `🕸️frame-bar` mutation leaves; its root aggregate forwards to it by wire tag.
#[derive(Clone, Debug, PartialEq, dsl::Mutations, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[mutations(snapshot = En1993Snapshot, diff = En1993Diff, schema = "s.norm-eurocode-structural.en1993", reference = En1993Snapshot, reference_diff = En1993Diff, group)]
#[value(wire_variants)]
pub enum FrameBarMutation {
    ChangeFrameBarMemberId(change_frame_bar_member_id::ChangeFrameBarMemberId),
    ChangeFrameBarLabel(change_frame_bar_label::ChangeFrameBarLabel),
    ChangeFrameBarStartNodeId(change_frame_bar_start_node_id::ChangeFrameBarStartNodeId),
    ChangeFrameBarEndNodeId(change_frame_bar_end_node_id::ChangeFrameBarEndNodeId),
    ChangeFrameBarReleaseStart(change_frame_bar_release_start::ChangeFrameBarReleaseStart),
    ChangeFrameBarReleaseEnd(change_frame_bar_release_end::ChangeFrameBarReleaseEnd),
}
//#endregion 🔖️Group
