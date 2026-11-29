//! 🌉 EN 1991 wind bridges loading mutation leaves: wind bridge assumed force, wind bridge ground height, wind bridge span and more.

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

//#region 🪢️Mounts
#[path = "../🌉️change-wind-bridge-traffic-kind/🦀️.rs"]
pub mod change_wind_bridge_traffic_kind;
#[path = "../🌉️change-wind-bridge-ground-height/🦀️.rs"]
pub mod change_wind_bridge_ground_height;
#[path = "../🌉️change-wind-bridge-span/🦀️.rs"]
pub mod change_wind_bridge_span;
#[path = "../🌉️change-wind-bridge-assumed-force/🦀️.rs"]
pub mod change_wind_bridge_assumed_force;
//#endregion 🪢️Mounts

extern crate semio_os_kernel as semio_os_command;
use semio_s_artifact_norm_en1991_diff::En1991Diff;
use semio_s_artifact_norm_en1991_model::En1991Snapshot;

/// 🧩️ Dispatch for the wind bridges loading mutation leaves.
#[derive(Clone, Debug, PartialEq, dsl::Mutations, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(feature = "test-support", derive(serde::Serialize, serde::Deserialize))]
#[mutations(snapshot = En1991Snapshot, diff = En1991Diff, schema = "s.norm-eurocode.en1991", reference = En1991Snapshot, reference_diff = En1991Diff, group)]
#[value(wire_variants)]
pub enum WindBridgesLoadingMutation {
    ChangeWindBridgeTrafficKind(change_wind_bridge_traffic_kind::ChangeWindBridgeTrafficKind),
    ChangeWindBridgeGroundHeight(change_wind_bridge_ground_height::ChangeWindBridgeGroundHeight),
    ChangeWindBridgeSpan(change_wind_bridge_span::ChangeWindBridgeSpan),
    ChangeWindBridgeAssumedForce(change_wind_bridge_assumed_force::ChangeWindBridgeAssumedForce),
}
