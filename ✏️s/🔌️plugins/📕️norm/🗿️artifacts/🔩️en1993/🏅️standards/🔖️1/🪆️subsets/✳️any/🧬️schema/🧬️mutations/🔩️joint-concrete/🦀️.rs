//! 🔩️ EN 1993 joint mutation leaves: concrete area a0, concrete area a1, joint coefficient and more.

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

//#region 🪢️Mounts
#[path = "../🔩️change-joint-concrete-area-a0/🦀️.rs"]
pub mod change_joint_concrete_area_a0;
#[path = "../🔩️change-joint-concrete-area-a1/🦀️.rs"]
pub mod change_joint_concrete_area_a1;
#[path = "../🔩️change-joint-joint-coefficient/🦀️.rs"]
pub mod change_joint_joint_coefficient;
#[path = "../🔩️change-joint-anchor-area/🦀️.rs"]
pub mod change_joint_anchor_area;
//#endregion 🪢️Mounts

pub use semio_s_artifact_norm_en1993_mut_joint_concrete_more::{change_joint_anchor_length, change_joint_base_normal_force, change_joint_base_moment, change_joint_base_lever_left, change_joint_base_lever_right};

//#region 🔖️Group
extern crate semio_os_kernel as semio_os_command;
use semio_s_artifact_norm_en1993_diff::En1993Diff;
use semio_s_artifact_norm_en1993_model::En1993Snapshot;

/// 🧩️ Dispatch group of the `🔩️joint-concrete` mutation leaves; its root aggregate forwards to it by wire tag.
#[derive(Clone, Debug, PartialEq, dsl::Mutations, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[mutations(snapshot = En1993Snapshot, diff = En1993Diff, schema = "s.norm-eurocode-structural.en1993", reference = En1993Snapshot, reference_diff = En1993Diff, group)]
#[value(wire_variants)]
pub enum JointConcreteMutation {
    ChangeJointConcreteAreaA0(change_joint_concrete_area_a0::ChangeJointConcreteAreaA0),
    ChangeJointConcreteAreaA1(change_joint_concrete_area_a1::ChangeJointConcreteAreaA1),
    ChangeJointJointCoefficient(change_joint_joint_coefficient::ChangeJointJointCoefficient),
    ChangeJointAnchorArea(change_joint_anchor_area::ChangeJointAnchorArea),
}
//#endregion 🔖️Group
