//! 🔗️ EN 1999 connection mutation leaves: bolts bolts per row.

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

//#region 🪢️Mounts
#[path = "../🔗️change-conn-bolts-bolts-per-row/🦀️.rs"]
pub mod change_conn_bolts_bolts_per_row;
#[path = "../🔗️change-conn-member-id/🦀️.rs"]
pub mod change_conn_member_id;
#[path = "../🔗️change-conn-material-id/🦀️.rs"]
pub mod change_conn_material_id;
#[path = "../🔗️change-conn-kind/🦀️.rs"]
pub mod change_conn_kind;
#[path = "../🔗️change-conn-force-method/🦀️.rs"]
pub mod change_conn_force_method;
//#endregion 🪢️Mounts

pub use semio_s_artifact_norm_en1999_mut_connection_more::{change_conn_bolts_material, change_conn_bolts_diameter, change_conn_bolts_edge_distance, change_conn_bolts_pitch};

extern crate semio_os_kernel as semio_os_command;
use semio_s_artifact_norm_en1999_diff::En1999Diff;
use semio_s_artifact_norm_en1999_model::En1999Snapshot;

/// 🧩️ Dispatch for the connection mutation leaves.
#[derive(Clone, Debug, PartialEq, dsl::Mutations, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(feature = "test-support", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "test-support", serde(tag = "mutation", rename_all = "camelCase"))]
#[mutations(snapshot = En1999Snapshot, diff = En1999Diff, schema = "norm.en1999", reference = En1999Snapshot, reference_diff = En1999Diff, group)]
#[value(wire_variants, tag = "mutation", rename_all = "camelCase")]
pub enum ConnectionMutation {
    ChangeConnMemberId(change_conn_member_id::ChangeConnMemberId),
    ChangeConnMaterialId(change_conn_material_id::ChangeConnMaterialId),
    ChangeConnKind(change_conn_kind::ChangeConnKind),
    ChangeConnForceMethod(change_conn_force_method::ChangeConnForceMethod),
    ChangeConnBoltsBoltsPerRow(change_conn_bolts_bolts_per_row::ChangeConnBoltsBoltsPerRow),
}
