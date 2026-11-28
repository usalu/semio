//! (part 3) 🪛 FastenedJoint mutation leaves: insert, remove and one set-field kind per settable field.

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

//#region 🪢️Mounts
#[path = "../🧱️change-fastened-joint-base-strength/🦀️.rs"]
pub mod change_fastened_joint_base_strength;
#[path = "../🧱️change-fastened-joint-head-strength/🦀️.rs"]
pub mod change_fastened_joint_head_strength;
#[path = "../🧱️change-fastened-joint-base-thickness/🦀️.rs"]
pub mod change_fastened_joint_base_thickness;
#[path = "../🧱️change-fastened-joint-head-thickness/🦀️.rs"]
pub mod change_fastened_joint_head_thickness;
#[path = "../🧱️change-fastened-joint-washer-diameter/🦀️.rs"]
pub mod change_fastened_joint_washer_diameter;
#[path = "../🧱️change-fastened-joint-diameter/🦀️.rs"]
pub mod change_fastened_joint_diameter;
//#endregion 🪢️Mounts

//#region 🔖️Group
extern crate semio_os_kernel as semio_os_command;
use semio_s_artifact_norm_en1993_diff::En1993Diff;
use semio_s_artifact_norm_en1993_model::En1993Snapshot;

/// 🧩️ Dispatch group of the `🪛fastened-joints-3` mutation leaves; its root aggregate forwards to it by wire tag.
#[derive(Clone, Debug, PartialEq, dsl::Mutations, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[mutations(snapshot = En1993Snapshot, diff = En1993Diff, schema = "s.norm-eurocode-structural.en1993", reference = En1993Snapshot, reference_diff = En1993Diff, group)]
#[value(wire_variants)]
pub enum FastenedJoints3Mutation {
    ChangeFastenedJointBaseStrength(change_fastened_joint_base_strength::ChangeFastenedJointBaseStrength),
    ChangeFastenedJointHeadStrength(change_fastened_joint_head_strength::ChangeFastenedJointHeadStrength),
    ChangeFastenedJointBaseThickness(change_fastened_joint_base_thickness::ChangeFastenedJointBaseThickness),
    ChangeFastenedJointHeadThickness(change_fastened_joint_head_thickness::ChangeFastenedJointHeadThickness),
    ChangeFastenedJointWasherDiameter(change_fastened_joint_washer_diameter::ChangeFastenedJointWasherDiameter),
    ChangeFastenedJointDiameter(change_fastened_joint_diameter::ChangeFastenedJointDiameter),
}
//#endregion 🔖️Group
