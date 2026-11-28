//! 🌉️ EN 1993 bridge fatigue mutation leaves: observed traffic, design life, second lane traffic and more.

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

//#region 🪢️Mounts
#[path = "../🌉️change-bridge-observed-traffic/🦀️.rs"]
pub mod change_bridge_observed_traffic;
#[path = "../🌉️change-bridge-design-life/🦀️.rs"]
pub mod change_bridge_design_life;
#[path = "../🌉️change-bridge-second-lane-traffic/🦀️.rs"]
pub mod change_bridge_second_lane_traffic;
#[path = "../🌉️change-bridge-second-lane-weight/🦀️.rs"]
pub mod change_bridge_second_lane_weight;
//#endregion 🪢️Mounts

pub use semio_s_artifact_norm_en1993_mut_bridge_observed_more::{change_bridge_lambda_1, change_bridge_lambda_max, change_bridge_detail_id, change_bridge_plate_thickness};

//#region 🔖️Group
extern crate semio_os_kernel as semio_os_command;
use semio_s_artifact_norm_en1993_diff::En1993Diff;
use semio_s_artifact_norm_en1993_model::En1993Snapshot;

/// 🧩️ Dispatch group of the `🌉️bridge-observed` mutation leaves; its root aggregate forwards to it by wire tag.
#[derive(Clone, Debug, PartialEq, dsl::Mutations, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[mutations(snapshot = En1993Snapshot, diff = En1993Diff, schema = "s.norm-eurocode-structural.en1993", reference = En1993Snapshot, reference_diff = En1993Diff, group)]
#[value(wire_variants)]
pub enum BridgeObservedMutation {
    ChangeBridgeObservedTraffic(change_bridge_observed_traffic::ChangeBridgeObservedTraffic),
    ChangeBridgeDesignLife(change_bridge_design_life::ChangeBridgeDesignLife),
    ChangeBridgeSecondLaneTraffic(change_bridge_second_lane_traffic::ChangeBridgeSecondLaneTraffic),
    ChangeBridgeSecondLaneWeight(change_bridge_second_lane_weight::ChangeBridgeSecondLaneWeight),
}
//#endregion 🔖️Group
