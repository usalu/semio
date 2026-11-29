//! 🔗️ EN 1999 connection action mutation leaves: kind, category, source and more.

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

//#region 🪢️Mounts
#[path = "../🔗️change-conn-action-kind/🦀️.rs"]
pub mod change_conn_action_kind;
#[path = "../🔗️change-conn-action-category/🦀️.rs"]
pub mod change_conn_action_category;
#[path = "../🔗️change-conn-action-source/🦀️.rs"]
pub mod change_conn_action_source;
#[path = "../🔗️change-conn-action-gk-line/🦀️.rs"]
pub mod change_conn_action_g_k_line;
#[path = "../🔗️change-conn-action-qk-line/🦀️.rs"]
pub mod change_conn_action_q_k_line;
#[path = "../🔗️change-conn-action-nk/🦀️.rs"]
pub mod change_conn_action_n_k;
#[path = "../🔗️change-conn-action-vyk/🦀️.rs"]
pub mod change_conn_action_v_y_k;
//#endregion 🪢️Mounts

extern crate semio_os_kernel as semio_os_command;
use semio_s_artifact_norm_en1999_diff::En1999Diff;
use semio_s_artifact_norm_en1999_model::En1999Snapshot;

/// 🧩️ Dispatch for the connection action mutation leaves.
#[derive(Clone, Debug, PartialEq, dsl::Mutations, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(feature = "test-support", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "test-support", serde(tag = "mutation", rename_all = "camelCase"))]
#[mutations(snapshot = En1999Snapshot, diff = En1999Diff, schema = "norm.en1999", reference = En1999Snapshot, reference_diff = En1999Diff, group)]
#[value(wire_variants, tag = "mutation", rename_all = "camelCase")]
pub enum ConnectionActionMutation {
    ChangeConnActionKind(change_conn_action_kind::ChangeConnActionKind),
    ChangeConnActionCategory(change_conn_action_category::ChangeConnActionCategory),
    ChangeConnActionSource(change_conn_action_source::ChangeConnActionSource),
    ChangeConnActionGKLine(change_conn_action_g_k_line::ChangeConnActionGKLine),
    ChangeConnActionQKLine(change_conn_action_q_k_line::ChangeConnActionQKLine),
    ChangeConnActionNK(change_conn_action_n_k::ChangeConnActionNK),
    ChangeConnActionVYK(change_conn_action_v_y_k::ChangeConnActionVYK),
}
