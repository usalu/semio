//! 🔩️ EN 1993 joint mutation leaves: column flange thickness, beam moment resistance, column moment resistance and more.

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

//#region 🪢️Mounts
#[path = "../🔩️change-joint-column-flange-thickness/🦀️.rs"]
pub mod change_joint_column_flange_thickness;
#[path = "../🔩️change-joint-beam-moment-resistance/🦀️.rs"]
pub mod change_joint_beam_moment_resistance;
#[path = "../🔩️change-joint-column-moment-resistance/🦀️.rs"]
pub mod change_joint_column_moment_resistance;
#[path = "../🔩️change-joint-transformation-parameter/🦀️.rs"]
pub mod change_joint_transformation_parameter;
#[path = "../🔩️change-joint-beam-web-thickness/🦀️.rs"]
pub mod change_joint_beam_web_thickness;
#[path = "../🔩️change-joint-beam-web-fy/🦀️.rs"]
pub mod change_joint_beam_web_fy;
#[path = "../🔩️change-joint-weld-force-longitudinal/🦀️.rs"]
pub mod change_joint_weld_force_longitudinal;
#[path = "../🔩️change-joint-weld-force-transverse/🦀️.rs"]
pub mod change_joint_weld_force_transverse;
//#endregion 🪢️Mounts

//#region 🔖️Group
extern crate semio_os_kernel as semio_os_command;
use semio_s_artifact_norm_en1993_diff::En1993Diff;
use semio_s_artifact_norm_en1993_model::En1993Snapshot;

/// 🧩️ Dispatch group of the `🔩️joint-column-flange` mutation leaves; its root aggregate forwards to it by wire tag.
#[derive(Clone, Debug, PartialEq, dsl::Mutations, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[mutations(snapshot = En1993Snapshot, diff = En1993Diff, schema = "s.norm-eurocode-structural.en1993", reference = En1993Snapshot, reference_diff = En1993Diff, group)]
#[value(wire_variants)]
pub enum JointColumnFlangeMutation {
    ChangeJointColumnFlangeThickness(change_joint_column_flange_thickness::ChangeJointColumnFlangeThickness),
    ChangeJointBeamMomentResistance(change_joint_beam_moment_resistance::ChangeJointBeamMomentResistance),
    ChangeJointColumnMomentResistance(change_joint_column_moment_resistance::ChangeJointColumnMomentResistance),
    ChangeJointTransformationParameter(change_joint_transformation_parameter::ChangeJointTransformationParameter),
    ChangeJointBeamWebThickness(change_joint_beam_web_thickness::ChangeJointBeamWebThickness),
    ChangeJointBeamWebFy(change_joint_beam_web_fy::ChangeJointBeamWebFy),
    ChangeJointWeldForceLongitudinal(change_joint_weld_force_longitudinal::ChangeJointWeldForceLongitudinal),
    ChangeJointWeldForceTransverse(change_joint_weld_force_transverse::ChangeJointWeldForceTransverse),
}
//#endregion 🔖️Group
