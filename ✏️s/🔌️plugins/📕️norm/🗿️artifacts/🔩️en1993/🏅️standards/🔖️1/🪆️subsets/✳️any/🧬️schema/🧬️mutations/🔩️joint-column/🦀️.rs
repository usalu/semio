//! 🔩️ EN 1993 joint mutation leaves: column root radius, column fy, column web stress and more.

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

//#region 🪢️Mounts
#[path = "../🔩️change-joint-column-root-radius/🦀️.rs"]
pub mod change_joint_column_root_radius;
#[path = "../🔩️change-joint-column-fy/🦀️.rs"]
pub mod change_joint_column_fy;
#[path = "../🔩️change-joint-column-web-stress/🦀️.rs"]
pub mod change_joint_column_web_stress;
#[path = "../🔩️change-joint-beam-flange-thickness/🦀️.rs"]
pub mod change_joint_beam_flange_thickness;
//#endregion 🪢️Mounts

pub use semio_s_artifact_norm_en1993_mut_joint_column_more::{change_joint_compression_lever, change_joint_moment_demand, change_joint_beam_moment_res, change_joint_column_moment_res};

//#region 🔖️Group
extern crate semio_os_kernel as semio_os_command;
use semio_s_artifact_norm_en1993_diff::En1993Diff;
use semio_s_artifact_norm_en1993_model::En1993Snapshot;

/// 🧩️ Dispatch group of the `🔩️joint-column` mutation leaves; its root aggregate forwards to it by wire tag.
#[derive(Clone, Debug, PartialEq, dsl::Mutations, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[mutations(snapshot = En1993Snapshot, diff = En1993Diff, schema = "s.norm-eurocode-structural.en1993", reference = En1993Snapshot, reference_diff = En1993Diff, group)]
#[value(wire_variants)]
pub enum JointColumnMutation {
    ChangeJointColumnRootRadius(change_joint_column_root_radius::ChangeJointColumnRootRadius),
    ChangeJointColumnFy(change_joint_column_fy::ChangeJointColumnFy),
    ChangeJointColumnWebStress(change_joint_column_web_stress::ChangeJointColumnWebStress),
    ChangeJointBeamFlangeThickness(change_joint_beam_flange_thickness::ChangeJointBeamFlangeThickness),
}
//#endregion 🔖️Group
