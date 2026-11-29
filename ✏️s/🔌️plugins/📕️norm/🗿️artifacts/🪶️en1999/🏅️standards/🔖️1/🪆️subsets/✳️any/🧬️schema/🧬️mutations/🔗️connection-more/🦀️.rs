//! more mutation leaves

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

//#region 🪢️Mounts
#[path = "../🔗️change-conn-bolts-material/🦀️.rs"]
pub mod change_conn_bolts_material;
#[path = "../🔗️change-conn-bolts-diameter/🦀️.rs"]
pub mod change_conn_bolts_diameter;
#[path = "../🔗️change-conn-bolts-edge-distance/🦀️.rs"]
pub mod change_conn_bolts_edge_distance;
#[path = "../🔗️change-conn-bolts-pitch/🦀️.rs"]
pub mod change_conn_bolts_pitch;
//#endregion 🪢️Mounts

extern crate semio_os_kernel as semio_os_command;
use semio_s_artifact_norm_en1999_diff::En1999Diff;
use semio_s_artifact_norm_en1999_model::En1999Snapshot;

/// 🧩️ Dispatch for the connection more mutation leaves.
#[derive(Clone, Debug, PartialEq, dsl::Mutations, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(feature = "test-support", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "test-support", serde(tag = "mutation", rename_all = "camelCase"))]
#[mutations(snapshot = En1999Snapshot, diff = En1999Diff, schema = "norm.en1999", reference = En1999Snapshot, reference_diff = En1999Diff, group)]
#[value(wire_variants, tag = "mutation", rename_all = "camelCase")]
pub enum ConnectionMoreMutation {
    ChangeConnBoltsMaterial(change_conn_bolts_material::ChangeConnBoltsMaterial),
    ChangeConnBoltsDiameter(change_conn_bolts_diameter::ChangeConnBoltsDiameter),
    ChangeConnBoltsEdgeDistance(change_conn_bolts_edge_distance::ChangeConnBoltsEdgeDistance),
    ChangeConnBoltsPitch(change_conn_bolts_pitch::ChangeConnBoltsPitch),
}
