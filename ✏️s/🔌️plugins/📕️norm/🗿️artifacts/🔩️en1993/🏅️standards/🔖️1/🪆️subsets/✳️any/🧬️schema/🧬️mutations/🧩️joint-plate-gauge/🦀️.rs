//! 🧩️ EN 1993 joint plate mutation leaves: gauge, end distance, edge distance and more.

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

//#region 🪢️Mounts
#[path = "../🧩️change-joint-plate-gauge/🦀️.rs"]
pub mod change_joint_plate_gauge;
#[path = "../🧩️change-joint-plate-end-distance/🦀️.rs"]
pub mod change_joint_plate_end_distance;
#[path = "../🧩️change-joint-plate-edge-distance/🦀️.rs"]
pub mod change_joint_plate_edge_distance;
#[path = "../🧩️change-joint-plate-shear-planes/🦀️.rs"]
pub mod change_joint_plate_shear_planes;
#[path = "../🧩️change-joint-plate-eccentricity/🦀️.rs"]
pub mod change_joint_plate_eccentricity;
#[path = "../🧩️change-joint-plate-weld-throat/🦀️.rs"]
pub mod change_joint_plate_weld_throat;
#[path = "../🧩️change-joint-plate-weld-fu/🦀️.rs"]
pub mod change_joint_plate_weld_fu;
#[path = "../🧩️change-joint-plate-weld-beta-w/🦀️.rs"]
pub mod change_joint_plate_weld_beta_w;
//#endregion 🪢️Mounts

//#region 🔖️Group
extern crate semio_os_kernel as semio_os_command;
use semio_s_artifact_norm_en1993_diff::En1993Diff;
use semio_s_artifact_norm_en1993_model::En1993Snapshot;

/// 🧩️ Dispatch group of the `🧩️joint-plate-gauge` mutation leaves; its root aggregate forwards to it by wire tag.
#[derive(Clone, Debug, PartialEq, dsl::Mutations, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[mutations(snapshot = En1993Snapshot, diff = En1993Diff, schema = "s.norm-eurocode-structural.en1993", reference = En1993Snapshot, reference_diff = En1993Diff, group)]
#[value(wire_variants)]
pub enum JointPlateGaugeMutation {
    ChangeJointPlateGauge(change_joint_plate_gauge::ChangeJointPlateGauge),
    ChangeJointPlateEndDistance(change_joint_plate_end_distance::ChangeJointPlateEndDistance),
    ChangeJointPlateEdgeDistance(change_joint_plate_edge_distance::ChangeJointPlateEdgeDistance),
    ChangeJointPlateShearPlanes(change_joint_plate_shear_planes::ChangeJointPlateShearPlanes),
    ChangeJointPlateEccentricity(change_joint_plate_eccentricity::ChangeJointPlateEccentricity),
    ChangeJointPlateWeldThroat(change_joint_plate_weld_throat::ChangeJointPlateWeldThroat),
    ChangeJointPlateWeldFu(change_joint_plate_weld_fu::ChangeJointPlateWeldFu),
    ChangeJointPlateWeldBetaW(change_joint_plate_weld_beta_w::ChangeJointPlateWeldBetaW),
}
//#endregion 🔖️Group
