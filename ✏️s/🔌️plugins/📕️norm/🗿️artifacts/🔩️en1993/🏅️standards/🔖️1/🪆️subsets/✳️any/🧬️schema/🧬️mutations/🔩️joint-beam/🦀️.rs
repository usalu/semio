//! 🔩️ EN 1993 joint mutation leaves: beam inertia, beam span, braced frame and more.

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

//#region 🪢️Mounts
#[path = "../🔩️change-joint-beam-inertia/🦀️.rs"]
pub mod change_joint_beam_inertia;
#[path = "../🔩️change-joint-beam-span/🦀️.rs"]
pub mod change_joint_beam_span;
#[path = "../🔩️change-joint-braced-frame/🦀️.rs"]
pub mod change_joint_braced_frame;
#[path = "../🔩️change-joint-stiffness-ratio/🦀️.rs"]
pub mod change_joint_stiffness_ratio;
//#endregion 🪢️Mounts

pub use semio_s_artifact_norm_en1993_mut_joint_beam_more::{change_joint_xform_parameter, change_joint_assumed_class, change_joint_base_plate_length, change_joint_concrete_fcd, change_joint_concrete_modulus};

//#region 🔖️Group
extern crate semio_os_kernel as semio_os_command;
use semio_s_artifact_norm_en1993_diff::En1993Diff;
use semio_s_artifact_norm_en1993_model::En1993Snapshot;

/// 🧩️ Dispatch group of the `🔩️joint-beam` mutation leaves; its root aggregate forwards to it by wire tag.
#[derive(Clone, Debug, PartialEq, dsl::Mutations, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[mutations(snapshot = En1993Snapshot, diff = En1993Diff, schema = "s.norm-eurocode-structural.en1993", reference = En1993Snapshot, reference_diff = En1993Diff, group)]
#[value(wire_variants)]
pub enum JointBeamMutation {
    ChangeJointBeamInertia(change_joint_beam_inertia::ChangeJointBeamInertia),
    ChangeJointBeamSpan(change_joint_beam_span::ChangeJointBeamSpan),
    ChangeJointBracedFrame(change_joint_braced_frame::ChangeJointBracedFrame),
    ChangeJointStiffnessRatio(change_joint_stiffness_ratio::ChangeJointStiffnessRatio),
}
//#endregion 🔖️Group
