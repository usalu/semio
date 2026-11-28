//! (part 2) 🪛 FastenedJoint mutation leaves: insert, remove and one set-field kind per settable field.

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

//#region 🪢️Mounts
#[path = "../🧱️change-fastened-joint-shear-resistance/🦀️.rs"]
pub mod change_fastened_joint_shear_resistance;
#[path = "../🧱️change-fastened-joint-tension-force/🦀️.rs"]
pub mod change_fastened_joint_tension_force;
#[path = "../🧱️change-fastened-joint-shear-force/🦀️.rs"]
pub mod change_fastened_joint_shear_force;
#[path = "../🧱️change-fastened-joint-sheet-width/🦀️.rs"]
pub mod change_fastened_joint_sheet_width;
#[path = "../🧱️change-fastened-joint-gauge/🦀️.rs"]
pub mod change_fastened_joint_gauge;
#[path = "../🧱️change-fastened-joint-pitch/🦀️.rs"]
pub mod change_fastened_joint_pitch;
#[path = "../🧱️change-fastened-joint-edge-distance/🦀️.rs"]
pub mod change_fastened_joint_edge_distance;
#[path = "../🧱️change-fastened-joint-end-distance/🦀️.rs"]
pub mod change_fastened_joint_end_distance;
//#endregion 🪢️Mounts

//#region 🔖️Group
extern crate semio_os_kernel as semio_os_command;
use semio_s_artifact_norm_en1993_diff::En1993Diff;
use semio_s_artifact_norm_en1993_model::En1993Snapshot;

/// 🧩️ Dispatch group of the `🪛fastened-joints-2` mutation leaves; its root aggregate forwards to it by wire tag.
#[derive(Clone, Debug, PartialEq, dsl::Mutations, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[mutations(snapshot = En1993Snapshot, diff = En1993Diff, schema = "s.norm-eurocode-structural.en1993", reference = En1993Snapshot, reference_diff = En1993Diff, group)]
#[value(wire_variants)]
pub enum FastenedJoints2Mutation {
    ChangeFastenedJointShearResistance(change_fastened_joint_shear_resistance::ChangeFastenedJointShearResistance),
    ChangeFastenedJointTensionForce(change_fastened_joint_tension_force::ChangeFastenedJointTensionForce),
    ChangeFastenedJointShearForce(change_fastened_joint_shear_force::ChangeFastenedJointShearForce),
    ChangeFastenedJointSheetWidth(change_fastened_joint_sheet_width::ChangeFastenedJointSheetWidth),
    ChangeFastenedJointGauge(change_fastened_joint_gauge::ChangeFastenedJointGauge),
    ChangeFastenedJointPitch(change_fastened_joint_pitch::ChangeFastenedJointPitch),
    ChangeFastenedJointEdgeDistance(change_fastened_joint_edge_distance::ChangeFastenedJointEdgeDistance),
    ChangeFastenedJointEndDistance(change_fastened_joint_end_distance::ChangeFastenedJointEndDistance),
}
//#endregion 🔖️Group
