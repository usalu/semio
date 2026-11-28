//! more mutation leaves

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

//#region 🪢️Mounts
#[path = "../🔩️change-joint-bolt-grip-length/🦀️.rs"]
pub mod change_joint_bolt_grip_length;
#[path = "../🔩️change-joint-column-flange-thk/🦀️.rs"]
pub mod change_joint_column_flange_thk;
#[path = "../🔩️change-joint-column-web-thickness/🦀️.rs"]
pub mod change_joint_column_web_thickness;
#[path = "../🔩️change-joint-column-web-depth/🦀️.rs"]
pub mod change_joint_column_web_depth;
#[path = "../🔩️change-joint-column-web-shear-area/🦀️.rs"]
pub mod change_joint_column_web_shear_area;
//#endregion 🪢️Mounts

//#region 🔖️Group
extern crate semio_os_kernel as semio_os_command;
use semio_s_artifact_norm_en1993_diff::En1993Diff;
use semio_s_artifact_norm_en1993_model::En1993Snapshot;

/// 🧩️ Dispatch group of the `🔩️joint-extension-more` mutation leaves; its root aggregate forwards to it by wire tag.
#[derive(Clone, Debug, PartialEq, dsl::Mutations, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[mutations(snapshot = En1993Snapshot, diff = En1993Diff, schema = "s.norm-eurocode-structural.en1993", reference = En1993Snapshot, reference_diff = En1993Diff, group)]
#[value(wire_variants)]
pub enum JointExtensionMoreMutation {
    ChangeJointBoltGripLength(change_joint_bolt_grip_length::ChangeJointBoltGripLength),
    ChangeJointColumnFlangeThk(change_joint_column_flange_thk::ChangeJointColumnFlangeThk),
    ChangeJointColumnWebThickness(change_joint_column_web_thickness::ChangeJointColumnWebThickness),
    ChangeJointColumnWebDepth(change_joint_column_web_depth::ChangeJointColumnWebDepth),
    ChangeJointColumnWebShearArea(change_joint_column_web_shear_area::ChangeJointColumnWebShearArea),
}
//#endregion 🔖️Group
