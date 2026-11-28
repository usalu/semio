//! 🧩️ EN 1993 joint plate mutation leaves: joint id, label, role and more.

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

//#region 🪢️Mounts
#[path = "../🧩️change-joint-plate-joint-id/🦀️.rs"]
pub mod change_joint_plate_joint_id;
#[path = "../🧩️change-joint-plate-label/🦀️.rs"]
pub mod change_joint_plate_label;
#[path = "../🧩️change-joint-plate-role/🦀️.rs"]
pub mod change_joint_plate_role;
#[path = "../🧩️change-joint-plate-plate-height/🦀️.rs"]
pub mod change_joint_plate_plate_height;
#[path = "../🧩️change-joint-plate-plate-width/🦀️.rs"]
pub mod change_joint_plate_plate_width;
#[path = "../🧩️change-joint-plate-plate-thickness/🦀️.rs"]
pub mod change_joint_plate_plate_thickness;
#[path = "../🧩️change-joint-plate-plate-count/🦀️.rs"]
pub mod change_joint_plate_plate_count;
#[path = "../🧩️change-joint-plate-plate-fy/🦀️.rs"]
pub mod change_joint_plate_plate_fy;
#[path = "../🧩️change-joint-plate-plate-fu/🦀️.rs"]
pub mod change_joint_plate_plate_fu;
//#endregion 🪢️Mounts

//#region 🔖️Group
extern crate semio_os_kernel as semio_os_command;
use semio_s_artifact_norm_en1993_diff::En1993Diff;
use semio_s_artifact_norm_en1993_model::En1993Snapshot;

/// 🧩️ Dispatch group of the `🧩️joint-plate` mutation leaves; its root aggregate forwards to it by wire tag.
#[derive(Clone, Debug, PartialEq, dsl::Mutations, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[mutations(snapshot = En1993Snapshot, diff = En1993Diff, schema = "s.norm-eurocode-structural.en1993", reference = En1993Snapshot, reference_diff = En1993Diff, group)]
#[value(wire_variants)]
pub enum JointPlateMutation {
    ChangeJointPlateJointId(change_joint_plate_joint_id::ChangeJointPlateJointId),
    ChangeJointPlateLabel(change_joint_plate_label::ChangeJointPlateLabel),
    ChangeJointPlateRole(change_joint_plate_role::ChangeJointPlateRole),
    ChangeJointPlatePlateHeight(change_joint_plate_plate_height::ChangeJointPlatePlateHeight),
    ChangeJointPlatePlateWidth(change_joint_plate_plate_width::ChangeJointPlatePlateWidth),
    ChangeJointPlatePlateThickness(change_joint_plate_plate_thickness::ChangeJointPlatePlateThickness),
    ChangeJointPlatePlateCount(change_joint_plate_plate_count::ChangeJointPlatePlateCount),
    ChangeJointPlatePlateFy(change_joint_plate_plate_fy::ChangeJointPlatePlateFy),
    ChangeJointPlatePlateFu(change_joint_plate_plate_fu::ChangeJointPlatePlateFu),
}
//#endregion 🔖️Group
