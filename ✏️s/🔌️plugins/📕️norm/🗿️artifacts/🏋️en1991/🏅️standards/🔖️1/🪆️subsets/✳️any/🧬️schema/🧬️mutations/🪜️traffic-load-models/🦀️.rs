//! 🪜️ EN 1991 traffic load-model mutation leaves.

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

//#region 🪢️Mounts
#[path = "../🚛change-assumed-bridge-lm2/🦀️.rs"]
pub mod change_assumed_bridge_lm2;
#[path = "../👥change-assumed-bridge-lm4/🦀️.rs"]
pub mod change_assumed_bridge_lm4;
#[path = "../🛣️change-assumed-bridge-udl/🦀️.rs"]
pub mod change_assumed_bridge_udl;
#[path = "../↔️change-bridge-lane-width/🦀️.rs"]
pub mod change_bridge_lane_width;
#[path = "../🏗️change-bridge-span/🦀️.rs"]
pub mod change_bridge_span;
#[path = "../📍change-bridge-tandem-x/🦀️.rs"]
pub mod change_bridge_tandem_x;
#[path = "../🌀change-bridge-curve-radius/🦀️.rs"]
pub mod change_bridge_curve_radius;
//#endregion 🪢️Mounts

extern crate semio_os_kernel as semio_os_command;
use semio_s_artifact_norm_en1991_diff::En1991Diff;
use semio_s_artifact_norm_en1991_model::En1991Snapshot;

/// 🧩️ Dispatch for the traffic load models mutation leaves.
#[derive(Clone, Debug, PartialEq, dsl::Mutations, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(feature = "test-support", derive(serde::Serialize, serde::Deserialize))]
#[mutations(snapshot = En1991Snapshot, diff = En1991Diff, schema = "s.norm-eurocode.en1991", reference = En1991Snapshot, reference_diff = En1991Diff, group)]
#[value(wire_variants)]
pub enum TrafficLoadModelsMutation {
    ChangeBridgeSpan(change_bridge_span::ChangeBridgeSpan),
    ChangeBridgeTandemX(change_bridge_tandem_x::ChangeBridgeTandemX),
    ChangeBridgeCurveRadius(change_bridge_curve_radius::ChangeBridgeCurveRadius),
    ChangeBridgeLaneWidth(change_bridge_lane_width::ChangeBridgeLaneWidth),
    ChangeAssumedBridgeUdl(change_assumed_bridge_udl::ChangeAssumedBridgeUdl),
    ChangeAssumedBridgeLm2(change_assumed_bridge_lm2::ChangeAssumedBridgeLm2),
    ChangeAssumedBridgeLm4(change_assumed_bridge_lm4::ChangeAssumedBridgeLm4),
}
