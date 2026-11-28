//! 🔩️ EN 1993 joint mutation leaves: extension to flange, extension edge, alpha factor and more.

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

//#region 🪢️Mounts
#[path = "../🔩️change-joint-extension-to-flange/🦀️.rs"]
pub mod change_joint_extension_to_flange;
#[path = "../🔩️change-joint-extension-edge/🦀️.rs"]
pub mod change_joint_extension_edge;
#[path = "../🔩️change-joint-alpha-factor/🦀️.rs"]
pub mod change_joint_alpha_factor;
#[path = "../🔩️change-joint-bolt-stress-area/🦀️.rs"]
pub mod change_joint_bolt_stress_area;
//#endregion 🪢️Mounts

pub use semio_s_artifact_norm_en1993_mut_joint_extension_more::{change_joint_bolt_grip_length, change_joint_column_flange_thk, change_joint_column_web_thickness, change_joint_column_web_depth, change_joint_column_web_shear_area};

//#region 🔖️Group
extern crate semio_os_kernel as semio_os_command;
use semio_s_artifact_norm_en1993_diff::En1993Diff;
use semio_s_artifact_norm_en1993_model::En1993Snapshot;

/// 🧩️ Dispatch group of the `🔩️joint-extension` mutation leaves; its root aggregate forwards to it by wire tag.
#[derive(Clone, Debug, PartialEq, dsl::Mutations, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[mutations(snapshot = En1993Snapshot, diff = En1993Diff, schema = "s.norm-eurocode-structural.en1993", reference = En1993Snapshot, reference_diff = En1993Diff, group)]
#[value(wire_variants)]
pub enum JointExtensionMutation {
    ChangeJointExtensionToFlange(change_joint_extension_to_flange::ChangeJointExtensionToFlange),
    ChangeJointExtensionEdge(change_joint_extension_edge::ChangeJointExtensionEdge),
    ChangeJointAlphaFactor(change_joint_alpha_factor::ChangeJointAlphaFactor),
    ChangeJointBoltStressArea(change_joint_bolt_stress_area::ChangeJointBoltStressArea),
}
//#endregion 🔖️Group
