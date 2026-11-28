//! 🕸️ EN 1993 frame node mutation leaves: label, x, z and more.

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

//#region 🪢️Mounts
#[path = "../🕸️change-frame-node-label/🦀️.rs"]
pub mod change_frame_node_label;
#[path = "../🕸️change-frame-node-x/🦀️.rs"]
pub mod change_frame_node_x;
#[path = "../🕸️change-frame-node-z/🦀️.rs"]
pub mod change_frame_node_z;
#[path = "../🕸️change-frame-node-support/🦀️.rs"]
pub mod change_frame_node_support;
#[path = "../🕸️change-frame-node-load-x/🦀️.rs"]
pub mod change_frame_node_load_x;
#[path = "../🕸️change-frame-node-load-z/🦀️.rs"]
pub mod change_frame_node_load_z;
//#endregion 🪢️Mounts

//#region 🔖️Group
extern crate semio_os_kernel as semio_os_command;
use semio_s_artifact_norm_en1993_diff::En1993Diff;
use semio_s_artifact_norm_en1993_model::En1993Snapshot;

/// 🧩️ Dispatch group of the `🕸️frame-node` mutation leaves; its root aggregate forwards to it by wire tag.
#[derive(Clone, Debug, PartialEq, dsl::Mutations, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[mutations(snapshot = En1993Snapshot, diff = En1993Diff, schema = "s.norm-eurocode-structural.en1993", reference = En1993Snapshot, reference_diff = En1993Diff, group)]
#[value(wire_variants)]
pub enum FrameNodeMutation {
    ChangeFrameNodeLabel(change_frame_node_label::ChangeFrameNodeLabel),
    ChangeFrameNodeX(change_frame_node_x::ChangeFrameNodeX),
    ChangeFrameNodeZ(change_frame_node_z::ChangeFrameNodeZ),
    ChangeFrameNodeSupport(change_frame_node_support::ChangeFrameNodeSupport),
    ChangeFrameNodeLoadX(change_frame_node_load_x::ChangeFrameNodeLoadX),
    ChangeFrameNodeLoadZ(change_frame_node_load_z::ChangeFrameNodeLoadZ),
}
//#endregion 🔖️Group
