//! more mutation leaves

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

//#region 🪢️Mounts
#[path = "../➕️insert-anchor-test/🦀️.rs"]
pub mod insert_anchor_test;
#[path = "../➖️remove-anchor-test/🦀️.rs"]
pub mod remove_anchor_test;
#[path = "../➕️insert-lab-point/🦀️.rs"]
pub mod insert_lab_point;
#[path = "../➖️remove-lab-point/🦀️.rs"]
pub mod remove_lab_point;
#[path = "../➕️insert-ground-investigation-reading/🦀️.rs"]
pub mod insert_ground_investigation_reading;
#[path = "../➖️remove-ground-investigation-reading/🦀️.rs"]
pub mod remove_ground_investigation_reading;
//#endregion 🪢️Mounts

//#region 🔖️Group
extern crate semio_os_kernel as semio_os_command;
use semio_s_artifact_norm_en1997_diff::En1997Diff;
use semio_s_artifact_norm_en1997_model::En1997Snapshot;

/// 🧩️ Dispatch group of the `🪆️nested-rows-more` mutation leaves; its root aggregate forwards to it by wire tag.
#[derive(Clone, Debug, PartialEq, dsl::Mutations, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(any(test, feature = "test-support"), serde(tag = "mutation", rename_all = "camelCase"))]
#[mutations(snapshot = En1997Snapshot, diff = En1997Diff, schema = "norm.en1997", reference = En1997Snapshot, reference_diff = En1997Diff, group)]
#[value(wire_variants, tag = "mutation", rename_all = "camelCase")]
pub enum NestedRowsMoreMutation {
    InsertAnchorTest(insert_anchor_test::InsertAnchorTest),
    RemoveAnchorTest(remove_anchor_test::RemoveAnchorTest),
    InsertLabPoint(insert_lab_point::InsertLabPoint),
    RemoveLabPoint(remove_lab_point::RemoveLabPoint),
    InsertGroundInvestigationReading(insert_ground_investigation_reading::InsertGroundInvestigationReading),
    RemoveGroundInvestigationReading(remove_ground_investigation_reading::RemoveGroundInvestigationReading),
}
//#endregion 🔖️Group
