//! more mutation leaves

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

//#region 🪢️Mounts
#[path = "../🔩️change-row-bolt-to-web/🦀️.rs"]
pub mod change_row_bolt_to_web;
#[path = "../🔩️change-row-edge-distance/🦀️.rs"]
pub mod change_row_edge_distance;
#[path = "../🔩️change-row-extension-to-flange/🦀️.rs"]
pub mod change_row_extension_to_flange;
#[path = "../🔩️change-row-extension-edge/🦀️.rs"]
pub mod change_row_extension_edge;
//#endregion 🪢️Mounts

//#region 🔖️Group
extern crate semio_os_kernel as semio_os_command;
use semio_s_artifact_norm_en1993_diff::En1993Diff;
use semio_s_artifact_norm_en1993_model::En1993Snapshot;

/// 🧩️ Dispatch group of the `🔩️joint-row-more` mutation leaves; its root aggregate forwards to it by wire tag.
#[derive(Clone, Debug, PartialEq, dsl::Mutations, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[mutations(snapshot = En1993Snapshot, diff = En1993Diff, schema = "s.norm-eurocode-structural.en1993", reference = En1993Snapshot, reference_diff = En1993Diff, group)]
#[value(wire_variants)]
pub enum JointRowMoreMutation {
    ChangeRowBoltToWeb(change_row_bolt_to_web::ChangeRowBoltToWeb),
    ChangeRowEdgeDistance(change_row_edge_distance::ChangeRowEdgeDistance),
    ChangeRowExtensionToFlange(change_row_extension_to_flange::ChangeRowExtensionToFlange),
    ChangeRowExtensionEdge(change_row_extension_edge::ChangeRowExtensionEdge),
}
//#endregion 🔖️Group
