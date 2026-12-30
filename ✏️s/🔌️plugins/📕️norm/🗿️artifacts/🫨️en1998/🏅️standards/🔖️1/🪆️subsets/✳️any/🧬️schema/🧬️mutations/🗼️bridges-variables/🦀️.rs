//! 🗼️ EN 1998 bridges variables mutation leaves: category, qk n, insert.

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

//#region 🪢️Mounts
#[path = "../✏️change-bridge-variable-category/🦀️.rs"]
pub mod change_bridge_variable_category;
#[path = "../✏️change-bridge-variable-qk-n/🦀️.rs"]
pub mod change_bridge_variable_qk_n;
#[path = "../➕️insert-bridge-variable/🦀️.rs"]
pub mod insert_bridge_variable;
#[path = "../➖️remove-bridge-variable/🦀️.rs"]
pub mod remove_bridge_variable;
//#endregion 🪢️Mounts

extern crate semio_os_kernel as semio_os_command;
use semio_s_artifact_norm_en1998_diff::En1998Diff;
use semio_s_artifact_norm_en1998_model::En1998Snapshot;

/// 🧩️ Dispatch for the bridges variables mutation leaves.
#[derive(Clone, Debug, PartialEq, dsl::Mutations, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(feature = "test-support", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "test-support", serde(tag = "mutation", rename_all = "camelCase"))]
#[mutations(snapshot = En1998Snapshot, diff = En1998Diff, schema = "s.norm-eurocode-ground.en1998", reference = En1998Snapshot, reference_diff = En1998Diff, group)]
#[value(wire_variants, tag = "mutation", rename_all = "camelCase")]
pub enum BridgesVariablesMutation {
    ChangeBridgeVariableCategory(change_bridge_variable_category::ChangeBridgeVariableCategory),
    ChangeBridgeVariableQkN(change_bridge_variable_qk_n::ChangeBridgeVariableQkN),
    InsertBridgeVariable(insert_bridge_variable::InsertBridgeVariable),
    RemoveBridgeVariable(remove_bridge_variable::RemoveBridgeVariable),
}
