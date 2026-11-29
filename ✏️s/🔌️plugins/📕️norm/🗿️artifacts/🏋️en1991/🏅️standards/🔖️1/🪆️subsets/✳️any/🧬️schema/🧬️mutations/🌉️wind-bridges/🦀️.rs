//! 🌉 EN 1991 wind bridges mutation leaves: wind bridge, wind bridge deck depth, wind bridge deck width and more.

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

//#region 🪢️Mounts
#[path = "../🌉️change-wind-bridge-deck-width/🦀️.rs"]
pub mod change_wind_bridge_deck_width;
#[path = "../🌉️change-wind-bridge-deck-depth/🦀️.rs"]
pub mod change_wind_bridge_deck_depth;
#[path = "../🌉️change-wind-bridge-parapet-kind/🦀️.rs"]
pub mod change_wind_bridge_parapet_kind;
#[path = "../🌉️change-wind-bridge-parapet-height/🦀️.rs"]
pub mod change_wind_bridge_parapet_height;
#[path = "../🌉️insert-wind-bridge/🦀️.rs"]
pub mod insert_wind_bridge;
#[path = "../🌉️remove-wind-bridge/🦀️.rs"]
pub mod remove_wind_bridge;
//#endregion 🪢️Mounts

extern crate semio_os_kernel as semio_os_command;
use semio_s_artifact_norm_en1991_diff::En1991Diff;
use semio_s_artifact_norm_en1991_model::En1991Snapshot;

/// 🧩️ Dispatch for the wind bridges mutation leaves.
#[derive(Clone, Debug, PartialEq, dsl::Mutations, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(feature = "test-support", derive(serde::Serialize, serde::Deserialize))]
#[mutations(snapshot = En1991Snapshot, diff = En1991Diff, schema = "s.norm-eurocode.en1991", reference = En1991Snapshot, reference_diff = En1991Diff, group)]
#[value(wire_variants)]
pub enum WindBridgesMutation {
    ChangeWindBridgeDeckWidth(change_wind_bridge_deck_width::ChangeWindBridgeDeckWidth),
    ChangeWindBridgeDeckDepth(change_wind_bridge_deck_depth::ChangeWindBridgeDeckDepth),
    ChangeWindBridgeParapetKind(change_wind_bridge_parapet_kind::ChangeWindBridgeParapetKind),
    ChangeWindBridgeParapetHeight(change_wind_bridge_parapet_height::ChangeWindBridgeParapetHeight),
    InsertWindBridge(insert_wind_bridge::InsertWindBridge),
    RemoveWindBridge(remove_wind_bridge::RemoveWindBridge),
}
