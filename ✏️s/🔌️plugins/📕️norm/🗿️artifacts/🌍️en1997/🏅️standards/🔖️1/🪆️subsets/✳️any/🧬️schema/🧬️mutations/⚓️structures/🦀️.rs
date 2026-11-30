//! 🧱 EN 1997 structure mutation leaves (uplift cases, ground anchors, embedded walls).

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

//#region 🪢️Mounts
#[path = "../➕insert-anchor/🦀️.rs"]
pub mod insert_anchor;
#[path = "../➕insert-embedded-wall/🦀️.rs"]
pub mod insert_embedded_wall;
#[path = "../➕insert-uplift-case/🦀️.rs"]
pub mod insert_uplift_case;
#[path = "../➖remove-anchor/🦀️.rs"]
pub mod remove_anchor;
#[path = "../➖remove-embedded-wall/🦀️.rs"]
pub mod remove_embedded_wall;
#[path = "../➖remove-uplift-case/🦀️.rs"]
pub mod remove_uplift_case;
//#endregion 🪢️Mounts

//#region 🔖️Group
extern crate semio_os_kernel as semio_os_command;
use semio_s_artifact_norm_en1997_diff::En1997Diff;
use semio_s_artifact_norm_en1997_model::En1997Snapshot;

/// 🧩️ Dispatch group of the `⚓️structures` mutation leaves; its root aggregate forwards to it by wire tag.
#[derive(Clone, Debug, PartialEq, dsl::Mutations, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(any(test, feature = "test-support"), serde(tag = "mutation", rename_all = "camelCase"))]
#[mutations(snapshot = En1997Snapshot, diff = En1997Diff, schema = "norm.en1997", reference = En1997Snapshot, reference_diff = En1997Diff, group)]
#[value(wire_variants, tag = "mutation", rename_all = "camelCase")]
pub enum StructuresMutation {
    InsertUpliftCase(insert_uplift_case::InsertUpliftCase),
    RemoveUpliftCase(remove_uplift_case::RemoveUpliftCase),
    InsertAnchor(insert_anchor::InsertAnchor),
    RemoveAnchor(remove_anchor::RemoveAnchor),
    InsertEmbeddedWall(insert_embedded_wall::InsertEmbeddedWall),
    RemoveEmbeddedWall(remove_embedded_wall::RemoveEmbeddedWall),
}
//#endregion 🔖️Group
