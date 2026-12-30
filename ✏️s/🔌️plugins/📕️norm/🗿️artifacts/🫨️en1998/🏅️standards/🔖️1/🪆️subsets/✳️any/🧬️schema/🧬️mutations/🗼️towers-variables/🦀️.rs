//! 🗼️ EN 1998 towers variables mutation leaves: category, qk n, insert.

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

//#region 🪢️Mounts
#[path = "../✏️change-tower-variable-category/🦀️.rs"]
pub mod change_tower_variable_category;
#[path = "../✏️change-tower-variable-qk-n/🦀️.rs"]
pub mod change_tower_variable_qk_n;
#[path = "../➕️insert-tower-variable/🦀️.rs"]
pub mod insert_tower_variable;
#[path = "../➖️remove-tower-variable/🦀️.rs"]
pub mod remove_tower_variable;
//#endregion 🪢️Mounts

extern crate semio_os_kernel as semio_os_command;
use semio_s_artifact_norm_en1998_diff::En1998Diff;
use semio_s_artifact_norm_en1998_model::En1998Snapshot;

/// 🧩️ Dispatch for the towers variables mutation leaves.
#[derive(Clone, Debug, PartialEq, dsl::Mutations, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(feature = "test-support", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "test-support", serde(tag = "mutation", rename_all = "camelCase"))]
#[mutations(snapshot = En1998Snapshot, diff = En1998Diff, schema = "s.norm-eurocode-ground.en1998", reference = En1998Snapshot, reference_diff = En1998Diff, group)]
#[value(wire_variants, tag = "mutation", rename_all = "camelCase")]
pub enum TowersVariablesMutation {
    ChangeTowerVariableCategory(change_tower_variable_category::ChangeTowerVariableCategory),
    ChangeTowerVariableQkN(change_tower_variable_qk_n::ChangeTowerVariableQkN),
    InsertTowerVariable(insert_tower_variable::InsertTowerVariable),
    RemoveTowerVariable(remove_tower_variable::RemoveTowerVariable),
}
