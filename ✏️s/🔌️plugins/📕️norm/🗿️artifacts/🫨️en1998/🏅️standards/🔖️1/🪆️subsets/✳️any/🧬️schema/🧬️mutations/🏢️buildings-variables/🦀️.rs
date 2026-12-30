//! 🏢️ EN 1998 buildings variables mutation leaves: category, qk n, insert.

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

//#region 🪢️Mounts
#[path = "../✏️change-storey-variable-category/🦀️.rs"]
pub mod change_storey_variable_category;
#[path = "../✏️change-storey-variable-qk-n/🦀️.rs"]
pub mod change_storey_variable_qk_n;
#[path = "../➕️insert-storey-variable/🦀️.rs"]
pub mod insert_storey_variable;
#[path = "../➖️remove-storey-variable/🦀️.rs"]
pub mod remove_storey_variable;
//#endregion 🪢️Mounts

extern crate semio_os_kernel as semio_os_command;
use semio_s_artifact_norm_en1998_diff::En1998Diff;
use semio_s_artifact_norm_en1998_model::En1998Snapshot;

/// 🧩️ Dispatch for the buildings variables mutation leaves.
#[derive(Clone, Debug, PartialEq, dsl::Mutations, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(feature = "test-support", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "test-support", serde(tag = "mutation", rename_all = "camelCase"))]
#[mutations(snapshot = En1998Snapshot, diff = En1998Diff, schema = "s.norm-eurocode-ground.en1998", reference = En1998Snapshot, reference_diff = En1998Diff, group)]
#[value(wire_variants, tag = "mutation", rename_all = "camelCase")]
pub enum BuildingsVariablesMutation {
    ChangeStoreyVariableCategory(change_storey_variable_category::ChangeStoreyVariableCategory),
    ChangeStoreyVariableQkN(change_storey_variable_qk_n::ChangeStoreyVariableQkN),
    InsertStoreyVariable(insert_storey_variable::InsertStoreyVariable),
    RemoveStoreyVariable(remove_storey_variable::RemoveStoreyVariable),
}
