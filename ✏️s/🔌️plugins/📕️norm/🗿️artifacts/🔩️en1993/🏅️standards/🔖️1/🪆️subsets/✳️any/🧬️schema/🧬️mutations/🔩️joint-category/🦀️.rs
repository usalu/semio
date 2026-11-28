//! 🔩️ EN 1993 joint mutation leaves: category, friction mu, preload force and more.

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

//#region 🪢️Mounts
#[path = "../🔩️change-joint-category/🦀️.rs"]
pub mod change_joint_category;
#[path = "../🔩️change-joint-friction-mu/🦀️.rs"]
pub mod change_joint_friction_mu;
#[path = "../🔩️change-joint-preload-force/🦀️.rs"]
pub mod change_joint_preload_force;
#[path = "../🔩️change-joint-slip-factor-ks/🦀️.rs"]
pub mod change_joint_slip_factor_ks;
//#endregion 🪢️Mounts

pub use semio_s_artifact_norm_en1993_mut_joint_category_more::{change_joint_friction_surfaces, change_joint_plate_fy, change_joint_plate_width, change_joint_bolt_to_web};

//#region 🔖️Group
extern crate semio_os_kernel as semio_os_command;
use semio_s_artifact_norm_en1993_diff::En1993Diff;
use semio_s_artifact_norm_en1993_model::En1993Snapshot;

/// 🧩️ Dispatch group of the `🔩️joint-category` mutation leaves; its root aggregate forwards to it by wire tag.
#[derive(Clone, Debug, PartialEq, dsl::Mutations, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[mutations(snapshot = En1993Snapshot, diff = En1993Diff, schema = "s.norm-eurocode-structural.en1993", reference = En1993Snapshot, reference_diff = En1993Diff, group)]
#[value(wire_variants)]
pub enum JointCategoryMutation {
    ChangeJointCategory(change_joint_category::ChangeJointCategory),
    ChangeJointFrictionMu(change_joint_friction_mu::ChangeJointFrictionMu),
    ChangeJointPreloadForce(change_joint_preload_force::ChangeJointPreloadForce),
    ChangeJointSlipFactorKs(change_joint_slip_factor_ks::ChangeJointSlipFactorKs),
}
//#endregion 🔖️Group
