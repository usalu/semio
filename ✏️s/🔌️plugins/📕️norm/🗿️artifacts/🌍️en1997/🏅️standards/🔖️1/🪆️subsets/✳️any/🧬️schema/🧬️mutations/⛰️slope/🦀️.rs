//! ⛰️ EN 1997 slope mutation leaves: height, length, governing layer id and more.

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

//#region 🪢️Mounts
#[path = "../⛰️change-slope-height/🦀️.rs"]
pub mod change_slope_height;
#[path = "../⛰️change-slope-length/🦀️.rs"]
pub mod change_slope_length;
#[path = "../⛰️change-slope-governing-layer-id/🦀️.rs"]
pub mod change_slope_governing_layer_id;
#[path = "../⛰️change-slope-circle-centre-x/🦀️.rs"]
pub mod change_slope_circle_centre_x;
#[path = "../⛰️change-slope-circle-centre-z/🦀️.rs"]
pub mod change_slope_circle_centre_z;
#[path = "../⛰️change-slope-circle-radius/🦀️.rs"]
pub mod change_slope_circle_radius;
#[path = "../⛰️change-slope-width/🦀️.rs"]
pub mod change_slope_width;
#[path = "../⛰️change-slope-crest-load/🦀️.rs"]
pub mod change_slope_crest_load;
//#endregion 🪢️Mounts

//#region 🔖️Group
extern crate semio_os_kernel as semio_os_command;
use semio_s_artifact_norm_en1997_diff::En1997Diff;
use semio_s_artifact_norm_en1997_model::En1997Snapshot;

/// 🧩️ Dispatch group of the `⛰️slope` mutation leaves; its root aggregate forwards to it by wire tag.
#[derive(Clone, Debug, PartialEq, dsl::Mutations, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(any(test, feature = "test-support"), serde(tag = "mutation", rename_all = "camelCase"))]
#[mutations(snapshot = En1997Snapshot, diff = En1997Diff, schema = "norm.en1997", reference = En1997Snapshot, reference_diff = En1997Diff, group)]
#[value(wire_variants, tag = "mutation", rename_all = "camelCase")]
pub enum SlopeMutation {
    ChangeSlopeHeight(change_slope_height::ChangeSlopeHeight),
    ChangeSlopeLength(change_slope_length::ChangeSlopeLength),
    ChangeSlopeGoverningLayerId(change_slope_governing_layer_id::ChangeSlopeGoverningLayerId),
    ChangeSlopeCircleCentreX(change_slope_circle_centre_x::ChangeSlopeCircleCentreX),
    ChangeSlopeCircleCentreZ(change_slope_circle_centre_z::ChangeSlopeCircleCentreZ),
    ChangeSlopeCircleRadius(change_slope_circle_radius::ChangeSlopeCircleRadius),
    ChangeSlopeWidth(change_slope_width::ChangeSlopeWidth),
    ChangeSlopeCrestLoad(change_slope_crest_load::ChangeSlopeCrestLoad),
}
//#endregion 🔖️Group
