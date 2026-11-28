//! 🧩️ EN 1993 joint plate mutation leaves: bolt class, bolt diameter, hole diameter and more.

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

//#region 🪢️Mounts
#[path = "../🧩️change-joint-plate-bolt-class/🦀️.rs"]
pub mod change_joint_plate_bolt_class;
#[path = "../🧩️change-joint-plate-bolt-diameter/🦀️.rs"]
pub mod change_joint_plate_bolt_diameter;
#[path = "../🧩️change-joint-plate-hole-diameter/🦀️.rs"]
pub mod change_joint_plate_hole_diameter;
#[path = "../🧩️change-joint-plate-bolt-rows/🦀️.rs"]
pub mod change_joint_plate_bolt_rows;
#[path = "../🧩️change-joint-plate-bolts-per-row/🦀️.rs"]
pub mod change_joint_plate_bolts_per_row;
#[path = "../🧩️change-joint-plate-pitch/🦀️.rs"]
pub mod change_joint_plate_pitch;
//#endregion 🪢️Mounts

//#region 🔖️Group
extern crate semio_os_kernel as semio_os_command;
use semio_s_artifact_norm_en1993_diff::En1993Diff;
use semio_s_artifact_norm_en1993_model::En1993Snapshot;

/// 🧩️ Dispatch group of the `🧩️joint-plate-bolt` mutation leaves; its root aggregate forwards to it by wire tag.
#[derive(Clone, Debug, PartialEq, dsl::Mutations, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[mutations(snapshot = En1993Snapshot, diff = En1993Diff, schema = "s.norm-eurocode-structural.en1993", reference = En1993Snapshot, reference_diff = En1993Diff, group)]
#[value(wire_variants)]
pub enum JointPlateBoltMutation {
    ChangeJointPlateBoltClass(change_joint_plate_bolt_class::ChangeJointPlateBoltClass),
    ChangeJointPlateBoltDiameter(change_joint_plate_bolt_diameter::ChangeJointPlateBoltDiameter),
    ChangeJointPlateHoleDiameter(change_joint_plate_hole_diameter::ChangeJointPlateHoleDiameter),
    ChangeJointPlateBoltRows(change_joint_plate_bolt_rows::ChangeJointPlateBoltRows),
    ChangeJointPlateBoltsPerRow(change_joint_plate_bolts_per_row::ChangeJointPlateBoltsPerRow),
    ChangeJointPlatePitch(change_joint_plate_pitch::ChangeJointPlatePitch),
}
//#endregion 🔖️Group
