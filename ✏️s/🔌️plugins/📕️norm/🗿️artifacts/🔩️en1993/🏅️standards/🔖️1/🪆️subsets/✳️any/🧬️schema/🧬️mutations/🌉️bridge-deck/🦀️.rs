//! 🌉️ EN 1993 bridge fatigue mutation leaves: deck thickness, trough spacing, trough width and more.

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

//#region 🪢️Mounts
#[path = "../🌉️change-bridge-deck-thickness/🦀️.rs"]
pub mod change_bridge_deck_thickness;
#[path = "../🌉️change-bridge-trough-spacing/🦀️.rs"]
pub mod change_bridge_trough_spacing;
#[path = "../🌉️change-bridge-trough-width/🦀️.rs"]
pub mod change_bridge_trough_width;
#[path = "../🌉️change-bridge-trough-thickness/🦀️.rs"]
pub mod change_bridge_trough_thickness;
//#endregion 🪢️Mounts

pub use semio_s_artifact_norm_en1993_mut_bridge_deck_more::{change_bridge_crossbeam_spacing, change_bridge_surfacing_thickness, change_bridge_wheel_load, change_bridge_wheel_patch};

//#region 🔖️Group
extern crate semio_os_kernel as semio_os_command;
use semio_s_artifact_norm_en1993_diff::En1993Diff;
use semio_s_artifact_norm_en1993_model::En1993Snapshot;

/// 🧩️ Dispatch group of the `🌉️bridge-deck` mutation leaves; its root aggregate forwards to it by wire tag.
#[derive(Clone, Debug, PartialEq, dsl::Mutations, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[mutations(snapshot = En1993Snapshot, diff = En1993Diff, schema = "s.norm-eurocode-structural.en1993", reference = En1993Snapshot, reference_diff = En1993Diff, group)]
#[value(wire_variants)]
pub enum BridgeDeckMutation {
    ChangeBridgeDeckThickness(change_bridge_deck_thickness::ChangeBridgeDeckThickness),
    ChangeBridgeTroughSpacing(change_bridge_trough_spacing::ChangeBridgeTroughSpacing),
    ChangeBridgeTroughWidth(change_bridge_trough_width::ChangeBridgeTroughWidth),
    ChangeBridgeTroughThickness(change_bridge_trough_thickness::ChangeBridgeTroughThickness),
}
//#endregion 🔖️Group
