//! 🗂️ EN 1999 weld run mutation leaves: insert weld run, remove weld run, insert outline vertex and more.

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

//#region 🪢️Mounts
#[path = "../➕insert-weld-run/🦀️.rs"]
pub mod insert_weld_run;
#[path = "../➖remove-weld-run/🦀️.rs"]
pub mod remove_weld_run;
#[path = "../➕insert-outline-vertex/🦀️.rs"]
pub mod insert_outline_vertex;
#[path = "../➖remove-outline-vertex/🦀️.rs"]
pub mod remove_outline_vertex;
#[path = "../➕insert-placement/🦀️.rs"]
pub mod insert_placement;
#[path = "../➖remove-placement/🦀️.rs"]
pub mod remove_placement;
//#endregion 🪢️Mounts

extern crate semio_os_kernel as semio_os_command;
use semio_s_artifact_norm_en1999_diff::En1999Diff;
use semio_s_artifact_norm_en1999_model::En1999Snapshot;

/// 🧩️ Dispatch for the detail rows mutation leaves.
#[derive(Clone, Debug, PartialEq, dsl::Mutations, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(feature = "test-support", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "test-support", serde(tag = "mutation", rename_all = "camelCase"))]
#[mutations(snapshot = En1999Snapshot, diff = En1999Diff, schema = "norm.en1999", reference = En1999Snapshot, reference_diff = En1999Diff, group)]
#[value(wire_variants, tag = "mutation", rename_all = "camelCase")]
pub enum DetailRowsMutation {
    InsertWeldRun(insert_weld_run::InsertWeldRun),
    RemoveWeldRun(remove_weld_run::RemoveWeldRun),
    InsertOutlineVertex(insert_outline_vertex::InsertOutlineVertex),
    RemoveOutlineVertex(remove_outline_vertex::RemoveOutlineVertex),
    InsertPlacement(insert_placement::InsertPlacement),
    RemovePlacement(remove_placement::RemovePlacement),
}
