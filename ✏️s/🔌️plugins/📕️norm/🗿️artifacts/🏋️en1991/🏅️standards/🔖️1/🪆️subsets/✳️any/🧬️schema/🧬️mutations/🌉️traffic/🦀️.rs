//! 🌉️ EN 1991 traffic mutation leaves.

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

//#region 🪢️Mounts
#[path = "../🚶change-assumed-bridge-footway/🦀️.rs"]
pub mod change_assumed_bridge_footway;
#[path = "../🚛change-assumed-bridge-lm3/🦀️.rs"]
pub mod change_assumed_bridge_lm3;
#[path = "../🌾change-assumed-bridge-tandem/🦀️.rs"]
pub mod change_assumed_bridge_tandem;
#[path = "../🌉change-bridge-lane/🦀️.rs"]
pub mod change_bridge_lane;
#[path = "../📦change-bridge-load-group/🦀️.rs"]
pub mod change_bridge_load_group;
//#endregion 🪢️Mounts

pub use semio_s_artifact_norm_en1991_mut_rail_load_models::{change_rail_alpha, change_assumed_rail_lm71, change_assumed_rail_lm71_udl, change_assumed_rail_sw0, change_assumed_rail_sw2};
pub use semio_s_artifact_norm_en1991_mut_traffic_load_models::{change_assumed_bridge_lm2, change_assumed_bridge_lm4, change_assumed_bridge_udl, change_bridge_lane_width, change_bridge_span, change_bridge_tandem_x, change_bridge_curve_radius};

extern crate semio_os_kernel as semio_os_command;
use semio_s_artifact_norm_en1991_diff::En1991Diff;
use semio_s_artifact_norm_en1991_model::En1991Snapshot;

/// 🧩️ Dispatch for the traffic mutation leaves.
#[derive(Clone, Debug, PartialEq, dsl::Mutations, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(feature = "test-support", derive(serde::Serialize, serde::Deserialize))]
#[mutations(snapshot = En1991Snapshot, diff = En1991Diff, schema = "s.norm-eurocode.en1991", reference = En1991Snapshot, reference_diff = En1991Diff, group)]
#[value(wire_variants)]
pub enum TrafficMutation {
    ChangeBridgeLane(change_bridge_lane::ChangeBridgeLane),
    ChangeAssumedBridgeTandem(change_assumed_bridge_tandem::ChangeAssumedBridgeTandem),
    ChangeAssumedBridgeFootway(change_assumed_bridge_footway::ChangeAssumedBridgeFootway),
    ChangeAssumedBridgeLm3(change_assumed_bridge_lm3::ChangeAssumedBridgeLm3),
    ChangeBridgeLoadGroup(change_bridge_load_group::ChangeBridgeLoadGroup),
}
