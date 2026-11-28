//! more mutation leaves

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

//#region 🪢️Mounts
#[path = "../🔩️change-joint-xform-parameter/🦀️.rs"]
pub mod change_joint_xform_parameter;
#[path = "../🔩️change-joint-assumed-class/🦀️.rs"]
pub mod change_joint_assumed_class;
#[path = "../🔩️change-joint-base-plate-length/🦀️.rs"]
pub mod change_joint_base_plate_length;
#[path = "../🔩️change-joint-concrete-fcd/🦀️.rs"]
pub mod change_joint_concrete_fcd;
#[path = "../🔩️change-joint-concrete-modulus/🦀️.rs"]
pub mod change_joint_concrete_modulus;
//#endregion 🪢️Mounts

//#region 🔖️Group
extern crate semio_os_kernel as semio_os_command;
use semio_s_artifact_norm_en1993_diff::En1993Diff;
use semio_s_artifact_norm_en1993_model::En1993Snapshot;

/// 🧩️ Dispatch group of the `🔩️joint-beam-more` mutation leaves; its root aggregate forwards to it by wire tag.
#[derive(Clone, Debug, PartialEq, dsl::Mutations, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[mutations(snapshot = En1993Snapshot, diff = En1993Diff, schema = "s.norm-eurocode-structural.en1993", reference = En1993Snapshot, reference_diff = En1993Diff, group)]
#[value(wire_variants)]
pub enum JointBeamMoreMutation {
    ChangeJointXformParameter(change_joint_xform_parameter::ChangeJointXformParameter),
    ChangeJointAssumedClass(change_joint_assumed_class::ChangeJointAssumedClass),
    ChangeJointBasePlateLength(change_joint_base_plate_length::ChangeJointBasePlateLength),
    ChangeJointConcreteFcd(change_joint_concrete_fcd::ChangeJointConcreteFcd),
    ChangeJointConcreteModulus(change_joint_concrete_modulus::ChangeJointConcreteModulus),
}
//#endregion 🔖️Group
