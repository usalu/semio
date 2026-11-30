//! 🧱 EN 1997 investigation mutation leaves (pile groups, laboratory tests, layer water).

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

//#region 🪢️Mounts
#[path = "../➖remove-lab-test/🦀️.rs"]
pub mod remove_lab_test;
#[path = "../➕insert-lab-test/🦀️.rs"]
pub mod insert_lab_test;
#[path = "../➖remove-layer-water/🦀️.rs"]
pub mod remove_layer_water;
#[path = "../➕insert-layer-water/🦀️.rs"]
pub mod insert_layer_water;
//#endregion 🪢️Mounts

pub use semio_s_artifact_norm_en1997_mut_investigation_more::{remove_characteristic_basis, remove_ground_investigation, remove_pile_group, insert_characteristic_basis, insert_ground_investigation, insert_pile_group};

//#region 🔖️Group
extern crate semio_os_kernel as semio_os_command;
use semio_s_artifact_norm_en1997_diff::En1997Diff;
use semio_s_artifact_norm_en1997_model::En1997Snapshot;

/// 🧩️ Dispatch group of the `🔬️investigation` mutation leaves; its root aggregate forwards to it by wire tag.
#[derive(Clone, Debug, PartialEq, dsl::Mutations, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(any(test, feature = "test-support"), serde(tag = "mutation", rename_all = "camelCase"))]
#[mutations(snapshot = En1997Snapshot, diff = En1997Diff, schema = "norm.en1997", reference = En1997Snapshot, reference_diff = En1997Diff, group)]
#[value(wire_variants, tag = "mutation", rename_all = "camelCase")]
pub enum InvestigationMutation {
    InsertLabTest(insert_lab_test::InsertLabTest),
    RemoveLabTest(remove_lab_test::RemoveLabTest),
    InsertLayerWater(insert_layer_water::InsertLayerWater),
    RemoveLayerWater(remove_layer_water::RemoveLayerWater),
}
//#endregion 🔖️Group
