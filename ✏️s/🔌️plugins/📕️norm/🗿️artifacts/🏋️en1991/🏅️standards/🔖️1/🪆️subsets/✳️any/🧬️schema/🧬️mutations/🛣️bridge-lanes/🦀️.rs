//! 🛣️ EN 1991 bridge lanes mutation leaves: bridge lanes, lane lm1 lane, lane offset and more.

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

//#region 🪢️Mounts
#[path = "../🛣️change-lane-width/🦀️.rs"]
pub mod change_lane_width;
#[path = "../🛣️change-lane-offset/🦀️.rs"]
pub mod change_lane_offset;
#[path = "../🛣️change-lane-lm1-lane/🦀️.rs"]
pub mod change_lane_lm1_lane;
#[path = "../🛣️insert-bridge-lane/🦀️.rs"]
pub mod insert_bridge_lane;
#[path = "../🛣️remove-bridge-lane/🦀️.rs"]
pub mod remove_bridge_lane;
//#endregion 🪢️Mounts

extern crate semio_os_kernel as semio_os_command;
use semio_s_artifact_norm_en1991_diff::En1991Diff;
use semio_s_artifact_norm_en1991_model::En1991Snapshot;

/// 🧩️ Dispatch for the bridge lanes mutation leaves.
#[derive(Clone, Debug, PartialEq, dsl::Mutations, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(feature = "test-support", derive(serde::Serialize, serde::Deserialize))]
#[mutations(snapshot = En1991Snapshot, diff = En1991Diff, schema = "s.norm-eurocode.en1991", reference = En1991Snapshot, reference_diff = En1991Diff, group)]
#[value(wire_variants)]
pub enum BridgeLanesMutation {
    ChangeLaneWidth(change_lane_width::ChangeLaneWidth),
    ChangeLaneOffset(change_lane_offset::ChangeLaneOffset),
    ChangeLaneLm1Lane(change_lane_lm1_lane::ChangeLaneLm1Lane),
    InsertBridgeLane(insert_bridge_lane::InsertBridgeLane),
    RemoveBridgeLane(remove_bridge_lane::RemoveBridgeLane),
}
