//! ❄️ EN 1999 cold-formed sheet action mutation leaves: kind, category, source and more.

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

//#region 🪢️Mounts
#[path = "../❄️change-sheet-action-kind/🦀️.rs"]
pub mod change_sheet_action_kind;
#[path = "../❄️change-sheet-action-category/🦀️.rs"]
pub mod change_sheet_action_category;
#[path = "../❄️change-sheet-action-source/🦀️.rs"]
pub mod change_sheet_action_source;
#[path = "../❄️change-sheet-action-gk-line/🦀️.rs"]
pub mod change_sheet_action_g_k_line;
#[path = "../❄️change-sheet-action-qk-line/🦀️.rs"]
pub mod change_sheet_action_q_k_line;
#[path = "../❄️change-sheet-action-nk/🦀️.rs"]
pub mod change_sheet_action_n_k;
#[path = "../❄️change-sheet-action-vyk/🦀️.rs"]
pub mod change_sheet_action_v_y_k;
//#endregion 🪢️Mounts

extern crate semio_os_kernel as semio_os_command;
use semio_s_artifact_norm_en1999_diff::En1999Diff;
use semio_s_artifact_norm_en1999_model::En1999Snapshot;

/// 🧩️ Dispatch for the cold formed action mutation leaves.
#[derive(Clone, Debug, PartialEq, dsl::Mutations, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(feature = "test-support", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "test-support", serde(tag = "mutation", rename_all = "camelCase"))]
#[mutations(snapshot = En1999Snapshot, diff = En1999Diff, schema = "norm.en1999", reference = En1999Snapshot, reference_diff = En1999Diff, group)]
#[value(wire_variants, tag = "mutation", rename_all = "camelCase")]
pub enum ColdFormedActionMutation {
    ChangeSheetActionKind(change_sheet_action_kind::ChangeSheetActionKind),
    ChangeSheetActionCategory(change_sheet_action_category::ChangeSheetActionCategory),
    ChangeSheetActionSource(change_sheet_action_source::ChangeSheetActionSource),
    ChangeSheetActionGKLine(change_sheet_action_g_k_line::ChangeSheetActionGKLine),
    ChangeSheetActionQKLine(change_sheet_action_q_k_line::ChangeSheetActionQKLine),
    ChangeSheetActionNK(change_sheet_action_n_k::ChangeSheetActionNK),
    ChangeSheetActionVYK(change_sheet_action_v_y_k::ChangeSheetActionVYK),
}
