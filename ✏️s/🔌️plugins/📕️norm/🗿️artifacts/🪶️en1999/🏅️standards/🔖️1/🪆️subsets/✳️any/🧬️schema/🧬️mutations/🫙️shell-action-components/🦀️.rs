//! 🫙 EN 1999 shell action mutation leaves: v z k, m y k, m z k and more.

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

//#region 🪢️Mounts
#[path = "../🫙️change-shell-action-vzk/🦀️.rs"]
pub mod change_shell_action_v_z_k;
#[path = "../🫙️change-shell-action-myk/🦀️.rs"]
pub mod change_shell_action_m_y_k;
#[path = "../🫙️change-shell-action-mzk/🦀️.rs"]
pub mod change_shell_action_m_z_k;
#[path = "../🫙️change-shell-action-torsion-k/🦀️.rs"]
pub mod change_shell_action_torsion_k;
#[path = "../🫙️change-shell-action-local-load-k/🦀️.rs"]
pub mod change_shell_action_local_load_k;
//#endregion 🪢️Mounts

extern crate semio_os_kernel as semio_os_command;
use semio_s_artifact_norm_en1999_diff::En1999Diff;
use semio_s_artifact_norm_en1999_model::En1999Snapshot;

/// 🧩️ Dispatch for the shell action components mutation leaves.
#[derive(Clone, Debug, PartialEq, dsl::Mutations, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(feature = "test-support", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "test-support", serde(tag = "mutation", rename_all = "camelCase"))]
#[mutations(snapshot = En1999Snapshot, diff = En1999Diff, schema = "norm.en1999", reference = En1999Snapshot, reference_diff = En1999Diff, group)]
#[value(wire_variants, tag = "mutation", rename_all = "camelCase")]
pub enum ShellActionComponentsMutation {
    ChangeShellActionVZK(change_shell_action_v_z_k::ChangeShellActionVZK),
    ChangeShellActionMYK(change_shell_action_m_y_k::ChangeShellActionMYK),
    ChangeShellActionMZK(change_shell_action_m_z_k::ChangeShellActionMZK),
    ChangeShellActionTorsionK(change_shell_action_torsion_k::ChangeShellActionTorsionK),
    ChangeShellActionLocalLoadK(change_shell_action_local_load_k::ChangeShellActionLocalLoadK),
}
