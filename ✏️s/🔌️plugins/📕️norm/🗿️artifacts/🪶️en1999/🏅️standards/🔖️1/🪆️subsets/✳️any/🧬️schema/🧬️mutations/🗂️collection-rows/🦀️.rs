//! 🗂️ EN 1999 collection mutation leaves: insert and remove material, section, connection and shell.

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

//#region 🪢️Mounts
#[path = "../➕insert-material/🦀️.rs"]
pub mod insert_material;
#[path = "../➖remove-material/🦀️.rs"]
pub mod remove_material;
#[path = "../➕insert-section/🦀️.rs"]
pub mod insert_section;
#[path = "../➖remove-section/🦀️.rs"]
pub mod remove_section;
//#endregion 🪢️Mounts

pub use semio_s_artifact_norm_en1999_mut_rows_connection_shell::{insert_connection, remove_connection, insert_shell, remove_shell};

extern crate semio_os_kernel as semio_os_command;
use semio_s_artifact_norm_en1999_diff::En1999Diff;
use semio_s_artifact_norm_en1999_model::En1999Snapshot;

/// 🧩️ Dispatch for the collection rows mutation leaves.
#[derive(Clone, Debug, PartialEq, dsl::Mutations, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(feature = "test-support", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "test-support", serde(tag = "mutation", rename_all = "camelCase"))]
#[mutations(snapshot = En1999Snapshot, diff = En1999Diff, schema = "norm.en1999", reference = En1999Snapshot, reference_diff = En1999Diff, group)]
#[value(wire_variants, tag = "mutation", rename_all = "camelCase")]
pub enum CollectionRowsMutation {
    InsertMaterial(insert_material::InsertMaterial),
    RemoveMaterial(remove_material::RemoveMaterial),
    InsertSection(insert_section::InsertSection),
    RemoveSection(remove_section::RemoveSection),
}
