//! more mutation leaves

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

//#region 🪢️Mounts
#[path = "../💧️change-water-flow-length/🦀️.rs"]
pub mod change_water_flow_length;
#[path = "../💧️change-water-well-radius/🦀️.rs"]
pub mod change_water_well_radius;
#[path = "../💧️change-water-well-water-depth/🦀️.rs"]
pub mod change_water_well_water_depth;
#[path = "../💧️change-water-influence-radius/🦀️.rs"]
pub mod change_water_influence_radius;
#[path = "../💧️change-water-well-capacity/🦀️.rs"]
pub mod change_water_well_capacity;
//#endregion 🪢️Mounts

//#region 🔖️Group
extern crate semio_os_kernel as semio_os_command;
use semio_s_artifact_norm_en1997_diff::En1997Diff;
use semio_s_artifact_norm_en1997_model::En1997Snapshot;

/// 🧩️ Dispatch group of the `💧️layer-water-more` mutation leaves; its root aggregate forwards to it by wire tag.
#[derive(Clone, Debug, PartialEq, dsl::Mutations, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(any(test, feature = "test-support"), serde(tag = "mutation", rename_all = "camelCase"))]
#[mutations(snapshot = En1997Snapshot, diff = En1997Diff, schema = "norm.en1997", reference = En1997Snapshot, reference_diff = En1997Diff, group)]
#[value(wire_variants, tag = "mutation", rename_all = "camelCase")]
pub enum LayerWaterMoreMutation {
    ChangeWaterFlowLength(change_water_flow_length::ChangeWaterFlowLength),
    ChangeWaterWellRadius(change_water_well_radius::ChangeWaterWellRadius),
    ChangeWaterWellWaterDepth(change_water_well_water_depth::ChangeWaterWellWaterDepth),
    ChangeWaterInfluenceRadius(change_water_influence_radius::ChangeWaterInfluenceRadius),
    ChangeWaterWellCapacity(change_water_well_capacity::ChangeWaterWellCapacity),
}
//#endregion 🔖️Group
