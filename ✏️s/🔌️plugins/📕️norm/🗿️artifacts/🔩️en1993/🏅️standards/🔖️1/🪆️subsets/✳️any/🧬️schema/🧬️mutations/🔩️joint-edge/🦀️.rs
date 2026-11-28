//! 🔩️ EN 1993 joint mutation leaves: edge distance, shear planes, plate thickness and more.

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

//#region 🪢️Mounts
#[path = "../🔩️change-joint-edge-distance/🦀️.rs"]
pub mod change_joint_edge_distance;
#[path = "../🔩️change-joint-shear-planes/🦀️.rs"]
pub mod change_joint_shear_planes;
#[path = "../🔩️change-joint-plate-thickness/🦀️.rs"]
pub mod change_joint_plate_thickness;
#[path = "../🔩️change-joint-plate-fu/🦀️.rs"]
pub mod change_joint_plate_fu;
//#endregion 🪢️Mounts

pub use semio_s_artifact_norm_en1993_mut_joint_edge_more::{change_joint_weld_throat, change_joint_weld_length, change_joint_weld_fu, change_joint_weld_grade};

//#region 🔖️Group
extern crate semio_os_kernel as semio_os_command;
use semio_s_artifact_norm_en1993_diff::En1993Diff;
use semio_s_artifact_norm_en1993_model::En1993Snapshot;

/// 🧩️ Dispatch group of the `🔩️joint-edge` mutation leaves; its root aggregate forwards to it by wire tag.
#[derive(Clone, Debug, PartialEq, dsl::Mutations, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[mutations(snapshot = En1993Snapshot, diff = En1993Diff, schema = "s.norm-eurocode-structural.en1993", reference = En1993Snapshot, reference_diff = En1993Diff, group)]
#[value(wire_variants)]
pub enum JointEdgeMutation {
    ChangeJointEdgeDistance(change_joint_edge_distance::ChangeJointEdgeDistance),
    ChangeJointShearPlanes(change_joint_shear_planes::ChangeJointShearPlanes),
    ChangeJointPlateThickness(change_joint_plate_thickness::ChangeJointPlateThickness),
    ChangeJointPlateFu(change_joint_plate_fu::ChangeJointPlateFu),
}
//#endregion 🔖️Group
