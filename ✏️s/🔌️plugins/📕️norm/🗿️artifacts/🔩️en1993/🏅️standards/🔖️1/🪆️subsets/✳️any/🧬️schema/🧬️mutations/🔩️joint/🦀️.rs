//! 🔩️ EN 1993 joint mutation leaves: kind, member id, bolt class and more.

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

//#region 🪢️Mounts
#[path = "../🔩️change-joint-kind/🦀️.rs"]
pub mod change_joint_kind;
#[path = "../🔩️change-joint-member-id/🦀️.rs"]
pub mod change_joint_member_id;
#[path = "../🔩️change-joint-bolt-class/🦀️.rs"]
pub mod change_joint_bolt_class;
#[path = "../🔩️change-joint-bolt-diameter/🦀️.rs"]
pub mod change_joint_bolt_diameter;
//#endregion 🪢️Mounts

pub use semio_s_artifact_norm_en1993_mut_joint_more::{change_joint_bolt_rows, change_joint_bolts_per_row, change_joint_pitch, change_joint_gauge, change_joint_end_distance};

//#region 🔖️Group
extern crate semio_os_kernel as semio_os_command;
use semio_s_artifact_norm_en1993_diff::En1993Diff;
use semio_s_artifact_norm_en1993_model::En1993Snapshot;

/// 🧩️ Dispatch group of the `🔩️joint` mutation leaves; its root aggregate forwards to it by wire tag.
#[derive(Clone, Debug, PartialEq, dsl::Mutations, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[mutations(snapshot = En1993Snapshot, diff = En1993Diff, schema = "s.norm-eurocode-structural.en1993", reference = En1993Snapshot, reference_diff = En1993Diff, group)]
#[value(wire_variants)]
pub enum JointMutation {
    ChangeJointKind(change_joint_kind::ChangeJointKind),
    ChangeJointMemberId(change_joint_member_id::ChangeJointMemberId),
    ChangeJointBoltClass(change_joint_bolt_class::ChangeJointBoltClass),
    ChangeJointBoltDiameter(change_joint_bolt_diameter::ChangeJointBoltDiameter),
}
//#endregion 🔖️Group
