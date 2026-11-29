//! 🏋️ EN 1999 member action mutation leaves: kind, category, source and more.

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

//#region 🪢️Mounts
#[path = "../🏋️change-action-kind/🦀️.rs"]
pub mod change_action_kind;
#[path = "../🏋️change-action-category/🦀️.rs"]
pub mod change_action_category;
#[path = "../🏋️change-action-source/🦀️.rs"]
pub mod change_action_source;
#[path = "../🏋️change-action-gk-line/🦀️.rs"]
pub mod change_action_g_k_line;
#[path = "../🏋️change-action-qk-line/🦀️.rs"]
pub mod change_action_q_k_line;
#[path = "../🏋️change-action-vyk/🦀️.rs"]
pub mod change_action_v_y_k;
#[path = "../🏋️change-action-vzk/🦀️.rs"]
pub mod change_action_v_z_k;
//#endregion 🪢️Mounts

extern crate semio_os_kernel as semio_os_command;
use semio_s_artifact_norm_en1999_diff::En1999Diff;
use semio_s_artifact_norm_en1999_model::En1999Snapshot;

/// 🧩️ Dispatch for the member action mutation leaves.
#[derive(Clone, Debug, PartialEq, dsl::Mutations, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(feature = "test-support", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "test-support", serde(tag = "mutation", rename_all = "camelCase"))]
#[mutations(snapshot = En1999Snapshot, diff = En1999Diff, schema = "norm.en1999", reference = En1999Snapshot, reference_diff = En1999Diff, group)]
#[value(wire_variants, tag = "mutation", rename_all = "camelCase")]
pub enum MemberActionMutation {
    ChangeActionKind(change_action_kind::ChangeActionKind),
    ChangeActionCategory(change_action_category::ChangeActionCategory),
    ChangeActionSource(change_action_source::ChangeActionSource),
    ChangeActionGKLine(change_action_g_k_line::ChangeActionGKLine),
    ChangeActionQKLine(change_action_q_k_line::ChangeActionQKLine),
    ChangeActionVYK(change_action_v_y_k::ChangeActionVYK),
    ChangeActionVZK(change_action_v_z_k::ChangeActionVZK),
}
