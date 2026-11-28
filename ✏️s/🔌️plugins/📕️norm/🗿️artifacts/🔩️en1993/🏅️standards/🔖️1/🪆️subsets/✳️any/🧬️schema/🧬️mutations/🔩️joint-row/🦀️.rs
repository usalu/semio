//! 🔩️ EN 1993 joint row mutation leaves: joint id, label, row type and more.

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

//#region 🪢️Mounts
#[path = "../🔩️change-row-joint-id/🦀️.rs"]
pub mod change_row_joint_id;
#[path = "../🔩️change-row-label/🦀️.rs"]
pub mod change_row_label;
#[path = "../🔩️change-row-row-type/🦀️.rs"]
pub mod change_row_row_type;
#[path = "../🔩️change-row-lever/🦀️.rs"]
pub mod change_row_lever;
//#endregion 🪢️Mounts

pub use semio_s_artifact_norm_en1993_mut_joint_row_more::{change_row_bolt_to_web, change_row_edge_distance, change_row_extension_to_flange, change_row_extension_edge};

//#region 🔖️Group
extern crate semio_os_kernel as semio_os_command;
use semio_s_artifact_norm_en1993_diff::En1993Diff;
use semio_s_artifact_norm_en1993_model::En1993Snapshot;

/// 🧩️ Dispatch group of the `🔩️joint-row` mutation leaves; its root aggregate forwards to it by wire tag.
#[derive(Clone, Debug, PartialEq, dsl::Mutations, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[mutations(snapshot = En1993Snapshot, diff = En1993Diff, schema = "s.norm-eurocode-structural.en1993", reference = En1993Snapshot, reference_diff = En1993Diff, group)]
#[value(wire_variants)]
pub enum JointRowMutation {
    ChangeRowJointId(change_row_joint_id::ChangeRowJointId),
    ChangeRowLabel(change_row_label::ChangeRowLabel),
    ChangeRowRowType(change_row_row_type::ChangeRowRowType),
    ChangeRowLever(change_row_lever::ChangeRowLever),
}
//#endregion 🔖️Group
