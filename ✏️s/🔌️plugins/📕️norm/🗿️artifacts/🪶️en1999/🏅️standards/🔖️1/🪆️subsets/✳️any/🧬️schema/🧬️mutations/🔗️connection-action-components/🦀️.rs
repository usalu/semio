//! 🔗️ EN 1999 connection action mutation leaves: v z k, m y k, m z k and more.

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

//#region 🪢️Mounts
#[path = "../🔗️change-conn-action-vzk/🦀️.rs"]
pub mod change_conn_action_v_z_k;
#[path = "../🔗️change-conn-action-myk/🦀️.rs"]
pub mod change_conn_action_m_y_k;
#[path = "../🔗️change-conn-action-mzk/🦀️.rs"]
pub mod change_conn_action_m_z_k;
#[path = "../🔗️change-conn-action-torsion-k/🦀️.rs"]
pub mod change_conn_action_torsion_k;
#[path = "../🔗️change-conn-action-local-load-k/🦀️.rs"]
pub mod change_conn_action_local_load_k;
//#endregion 🪢️Mounts

extern crate semio_os_kernel as semio_os_command;
use semio_s_artifact_norm_en1999_diff::En1999Diff;
use semio_s_artifact_norm_en1999_model::En1999Snapshot;

/// 🧩️ Dispatch for the connection components mutation leaves.
#[derive(Clone, Debug, PartialEq, dsl::Mutations, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(feature = "test-support", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "test-support", serde(tag = "mutation", rename_all = "camelCase"))]
#[mutations(snapshot = En1999Snapshot, diff = En1999Diff, schema = "norm.en1999", reference = En1999Snapshot, reference_diff = En1999Diff, group)]
#[value(wire_variants, tag = "mutation", rename_all = "camelCase")]
pub enum ConnectionComponentsMutation {
    ChangeConnActionVZK(change_conn_action_v_z_k::ChangeConnActionVZK),
    ChangeConnActionMYK(change_conn_action_m_y_k::ChangeConnActionMYK),
    ChangeConnActionMZK(change_conn_action_m_z_k::ChangeConnActionMZK),
    ChangeConnActionTorsionK(change_conn_action_torsion_k::ChangeConnActionTorsionK),
    ChangeConnActionLocalLoadK(change_conn_action_local_load_k::ChangeConnActionLocalLoadK),
}
