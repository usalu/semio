//! 🏋️ EN 1999 member action mutation leaves: m z k, torsion k, local load k.

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

//#region 🪢️Mounts
#[path = "../🏋️change-action-mzk/🦀️.rs"]
pub mod change_action_m_z_k;
#[path = "../🏋️change-action-torsion-k/🦀️.rs"]
pub mod change_action_torsion_k;
#[path = "../🏋️change-action-local-load-k/🦀️.rs"]
pub mod change_action_local_load_k;
//#endregion 🪢️Mounts

extern crate semio_os_kernel as semio_os_command;
use semio_s_artifact_norm_en1999_diff::En1999Diff;
use semio_s_artifact_norm_en1999_model::En1999Snapshot;

/// 🧩️ Dispatch for the member components mutation leaves.
#[derive(Clone, Debug, PartialEq, dsl::Mutations, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(feature = "test-support", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "test-support", serde(tag = "mutation", rename_all = "camelCase"))]
#[mutations(snapshot = En1999Snapshot, diff = En1999Diff, schema = "norm.en1999", reference = En1999Snapshot, reference_diff = En1999Diff, group)]
#[value(wire_variants, tag = "mutation", rename_all = "camelCase")]
pub enum MemberComponentsMutation {
    ChangeActionMZK(change_action_m_z_k::ChangeActionMZK),
    ChangeActionTorsionK(change_action_torsion_k::ChangeActionTorsionK),
    ChangeActionLocalLoadK(change_action_local_load_k::ChangeActionLocalLoadK),
}
