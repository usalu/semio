//! more mutation leaves

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

//#region 🪢️Mounts
#[path = "../🔩️change-joint-friction-surfaces/🦀️.rs"]
pub mod change_joint_friction_surfaces;
#[path = "../🔩️change-joint-plate-fy/🦀️.rs"]
pub mod change_joint_plate_fy;
#[path = "../🔩️change-joint-plate-width/🦀️.rs"]
pub mod change_joint_plate_width;
#[path = "../🔩️change-joint-bolt-to-web/🦀️.rs"]
pub mod change_joint_bolt_to_web;
//#endregion 🪢️Mounts

//#region 🔖️Group
extern crate semio_os_kernel as semio_os_command;
use semio_s_artifact_norm_en1993_diff::En1993Diff;
use semio_s_artifact_norm_en1993_model::En1993Snapshot;

/// 🧩️ Dispatch group of the `🔩️joint-category-more` mutation leaves; its root aggregate forwards to it by wire tag.
#[derive(Clone, Debug, PartialEq, dsl::Mutations, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[mutations(snapshot = En1993Snapshot, diff = En1993Diff, schema = "s.norm-eurocode-structural.en1993", reference = En1993Snapshot, reference_diff = En1993Diff, group)]
#[value(wire_variants)]
pub enum JointCategoryMoreMutation {
    ChangeJointFrictionSurfaces(change_joint_friction_surfaces::ChangeJointFrictionSurfaces),
    ChangeJointPlateFy(change_joint_plate_fy::ChangeJointPlateFy),
    ChangeJointPlateWidth(change_joint_plate_width::ChangeJointPlateWidth),
    ChangeJointBoltToWeb(change_joint_bolt_to_web::ChangeJointBoltToWeb),
}
//#endregion 🔖️Group
