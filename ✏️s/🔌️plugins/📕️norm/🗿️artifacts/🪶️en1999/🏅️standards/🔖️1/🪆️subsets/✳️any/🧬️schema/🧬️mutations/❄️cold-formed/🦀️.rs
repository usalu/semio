//! ❄️ EN 1999 cold-formed sheet mutation leaves: material id, thickness, width and more.

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

//#region 🪢️Mounts
#[path = "../❄️change-sheet-material-id/🦀️.rs"]
pub mod change_sheet_material_id;
#[path = "../❄️change-sheet-thickness/🦀️.rs"]
pub mod change_sheet_thickness;
#[path = "../❄️change-sheet-width/🦀️.rs"]
pub mod change_sheet_width;
#[path = "../❄️change-sheet-span/🦀️.rs"]
pub mod change_sheet_span;
#[path = "../❄️change-sheet-welded/🦀️.rs"]
pub mod change_sheet_welded;
//#endregion 🪢️Mounts

extern crate semio_os_kernel as semio_os_command;
use semio_s_artifact_norm_en1999_diff::En1999Diff;
use semio_s_artifact_norm_en1999_model::En1999Snapshot;

/// 🧩️ Dispatch for the cold formed mutation leaves.
#[derive(Clone, Debug, PartialEq, dsl::Mutations, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(feature = "test-support", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "test-support", serde(tag = "mutation", rename_all = "camelCase"))]
#[mutations(snapshot = En1999Snapshot, diff = En1999Diff, schema = "norm.en1999", reference = En1999Snapshot, reference_diff = En1999Diff, group)]
#[value(wire_variants, tag = "mutation", rename_all = "camelCase")]
pub enum ColdFormedMutation {
    ChangeSheetMaterialId(change_sheet_material_id::ChangeSheetMaterialId),
    ChangeSheetThickness(change_sheet_thickness::ChangeSheetThickness),
    ChangeSheetWidth(change_sheet_width::ChangeSheetWidth),
    ChangeSheetSpan(change_sheet_span::ChangeSheetSpan),
    ChangeSheetWelded(change_sheet_welded::ChangeSheetWelded),
}
