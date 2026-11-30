//! more mutation leaves

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

//#region 🪢️Mounts
#[path = "../🧱change-wall-base-width/🦀️.rs"]
pub mod change_wall_base_width;
#[path = "../➕insert-footing/🦀️.rs"]
pub mod insert_footing;
#[path = "../📥insert-pile/🦀️.rs"]
pub mod insert_pile;
#[path = "../➖remove-footing/🦀️.rs"]
pub mod remove_footing;
#[path = "../📤remove-pile/🦀️.rs"]
pub mod remove_pile;
//#endregion 🪢️Mounts

//#region 🔖️Group
extern crate semio_os_kernel as semio_os_command;
use semio_s_artifact_norm_en1997_diff::En1997Diff;
use semio_s_artifact_norm_en1997_model::En1997Snapshot;

/// 🧩️ Dispatch group of the `🏗️foundations-more` mutation leaves; its root aggregate forwards to it by wire tag.
#[derive(Clone, Debug, PartialEq, dsl::Mutations, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(any(test, feature = "test-support"), serde(tag = "mutation", rename_all = "camelCase"))]
#[mutations(snapshot = En1997Snapshot, diff = En1997Diff, schema = "norm.en1997", reference = En1997Snapshot, reference_diff = En1997Diff, group)]
#[value(wire_variants, tag = "mutation", rename_all = "camelCase")]
pub enum FoundationsMoreMutation {
    ChangeWallBaseWidth(change_wall_base_width::ChangeWallBaseWidth),
    InsertFooting(insert_footing::InsertFooting),
    RemoveFooting(remove_footing::RemoveFooting),
    InsertPile(insert_pile::InsertPile),
    RemovePile(remove_pile::RemovePile),
}
//#endregion 🔖️Group
