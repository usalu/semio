//! 🧪️ EN 1997 laboratory test mutation leaves: layer id, kind, void ratio and more.

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

//#region 🪢️Mounts
#[path = "../🧪️change-lab-test-layer-id/🦀️.rs"]
pub mod change_lab_test_layer_id;
#[path = "../🧪️change-lab-test-kind/🦀️.rs"]
pub mod change_lab_test_kind;
#[path = "../🧪️change-lab-test-void-ratio/🦀️.rs"]
pub mod change_lab_test_void_ratio;
#[path = "../🧪️change-lab-test-preload-stress/🦀️.rs"]
pub mod change_lab_test_preload_stress;
#[path = "../🧪️change-lab-test-drainage-height/🦀️.rs"]
pub mod change_lab_test_drainage_height;
#[path = "../🧪️change-lab-test-consol-time/🦀️.rs"]
pub mod change_lab_test_consol_time;
//#endregion 🪢️Mounts

pub use semio_s_artifact_norm_en1997_mut_lab_test_consolidation::{change_lab_test_compression_index, change_lab_test_swelling_index, change_lab_test_stress_increment, change_lab_test_sec_compr_index, change_lab_test_design_life};

//#region 🔖️Group
extern crate semio_os_kernel as semio_os_command;
use semio_s_artifact_norm_en1997_diff::En1997Diff;
use semio_s_artifact_norm_en1997_model::En1997Snapshot;

/// 🧩️ Dispatch group of the `🧪️lab-test` mutation leaves; its root aggregate forwards to it by wire tag.
#[derive(Clone, Debug, PartialEq, dsl::Mutations, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(any(test, feature = "test-support"), serde(tag = "mutation", rename_all = "camelCase"))]
#[mutations(snapshot = En1997Snapshot, diff = En1997Diff, schema = "norm.en1997", reference = En1997Snapshot, reference_diff = En1997Diff, group)]
#[value(wire_variants, tag = "mutation", rename_all = "camelCase")]
pub enum LabTestMutation {
    ChangeLabTestLayerId(change_lab_test_layer_id::ChangeLabTestLayerId),
    ChangeLabTestKind(change_lab_test_kind::ChangeLabTestKind),
    ChangeLabTestVoidRatio(change_lab_test_void_ratio::ChangeLabTestVoidRatio),
    ChangeLabTestPreloadStress(change_lab_test_preload_stress::ChangeLabTestPreloadStress),
    ChangeLabTestDrainageHeight(change_lab_test_drainage_height::ChangeLabTestDrainageHeight),
    ChangeLabTestConsolTime(change_lab_test_consol_time::ChangeLabTestConsolTime),
}
//#endregion 🔖️Group
