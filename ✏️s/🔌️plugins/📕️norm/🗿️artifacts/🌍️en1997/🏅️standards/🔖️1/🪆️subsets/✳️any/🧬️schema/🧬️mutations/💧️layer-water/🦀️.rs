//! 💧 EN 1997 layer water mutation leaves: layer id, piezometric depth, permeability and more.

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

//#region 🪢️Mounts
#[path = "../💧️change-water-layer-id/🦀️.rs"]
pub mod change_water_layer_id;
#[path = "../💧️change-water-piezometric-depth/🦀️.rs"]
pub mod change_water_piezometric_depth;
#[path = "../💧️change-water-permeability/🦀️.rs"]
pub mod change_water_permeability;
#[path = "../💧️change-water-head-difference/🦀️.rs"]
pub mod change_water_head_difference;
//#endregion 🪢️Mounts

pub use semio_s_artifact_norm_en1997_mut_layer_water_more::{change_water_flow_length, change_water_well_radius, change_water_well_water_depth, change_water_influence_radius, change_water_well_capacity};

//#region 🔖️Group
extern crate semio_os_kernel as semio_os_command;
use semio_s_artifact_norm_en1997_diff::En1997Diff;
use semio_s_artifact_norm_en1997_model::En1997Snapshot;

/// 🧩️ Dispatch group of the `💧️layer-water` mutation leaves; its root aggregate forwards to it by wire tag.
#[derive(Clone, Debug, PartialEq, dsl::Mutations, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(any(test, feature = "test-support"), serde(tag = "mutation", rename_all = "camelCase"))]
#[mutations(snapshot = En1997Snapshot, diff = En1997Diff, schema = "norm.en1997", reference = En1997Snapshot, reference_diff = En1997Diff, group)]
#[value(wire_variants, tag = "mutation", rename_all = "camelCase")]
pub enum LayerWaterMutation {
    ChangeWaterLayerId(change_water_layer_id::ChangeWaterLayerId),
    ChangeWaterPiezometricDepth(change_water_piezometric_depth::ChangeWaterPiezometricDepth),
    ChangeWaterPermeability(change_water_permeability::ChangeWaterPermeability),
    ChangeWaterHeadDifference(change_water_head_difference::ChangeWaterHeadDifference),
}
//#endregion 🔖️Group
