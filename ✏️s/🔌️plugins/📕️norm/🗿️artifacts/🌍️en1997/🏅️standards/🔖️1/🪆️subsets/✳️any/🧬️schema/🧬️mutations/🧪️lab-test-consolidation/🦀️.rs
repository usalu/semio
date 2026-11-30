//! 🧪️ EN 1997 laboratory test mutation leaves: oedometer indices, stress increment and design life.

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

//#region 🪢️Mounts
#[path = "../🧪️change-lab-test-compression-index/🦀️.rs"]
pub mod change_lab_test_compression_index;
#[path = "../🧪️change-lab-test-swelling-index/🦀️.rs"]
pub mod change_lab_test_swelling_index;
#[path = "../🧪️change-lab-test-stress-increment/🦀️.rs"]
pub mod change_lab_test_stress_increment;
#[path = "../🧪️change-lab-test-sec-compr-index/🦀️.rs"]
pub mod change_lab_test_sec_compr_index;
#[path = "../🧪️change-lab-test-design-life/🦀️.rs"]
pub mod change_lab_test_design_life;
//#endregion 🪢️Mounts

//#region 🔖️Group
extern crate semio_os_kernel as semio_os_command;
use semio_s_artifact_norm_en1997_diff::En1997Diff;
use semio_s_artifact_norm_en1997_model::En1997Snapshot;

/// 🧩️ Dispatch group of the `🧪️lab-test-consolidation` mutation leaves; its root aggregate forwards to it by wire tag.
#[derive(Clone, Debug, PartialEq, dsl::Mutations, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(any(test, feature = "test-support"), serde(tag = "mutation", rename_all = "camelCase"))]
#[mutations(snapshot = En1997Snapshot, diff = En1997Diff, schema = "norm.en1997", reference = En1997Snapshot, reference_diff = En1997Diff, group)]
#[value(wire_variants, tag = "mutation", rename_all = "camelCase")]
pub enum LabTestConsolidationMutation {
    ChangeLabTestCompressionIndex(change_lab_test_compression_index::ChangeLabTestCompressionIndex),
    ChangeLabTestSwellingIndex(change_lab_test_swelling_index::ChangeLabTestSwellingIndex),
    ChangeLabTestStressIncrement(change_lab_test_stress_increment::ChangeLabTestStressIncrement),
    ChangeLabTestSecComprIndex(change_lab_test_sec_compr_index::ChangeLabTestSecComprIndex),
    ChangeLabTestDesignLife(change_lab_test_design_life::ChangeLabTestDesignLife),
}
//#endregion 🔖️Group
