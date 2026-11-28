//! 🧷️ EN 1993 restraint mutation leaves: lateral spring position, lateral spring stiffness, load height and more.

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

//#region 🪢️Mounts
#[path = "../🧷️change-rest-lat-spring-position/🦀️.rs"]
pub mod change_rest_lat_spring_position;
#[path = "../🧷️change-rest-lateral-spring-stiff/🦀️.rs"]
pub mod change_rest_lateral_spring_stiff;
#[path = "../🧷️change-restraint-load-height/🦀️.rs"]
pub mod change_restraint_load_height;
#[path = "../🧷️change-restraint-load-distribution/🦀️.rs"]
pub mod change_restraint_load_distribution;
//#endregion 🪢️Mounts

pub use semio_s_artifact_norm_en1993_mut_restraint_lateral_more::{change_restraint_design_moment, change_restraint_design_axial, change_restraint_general_method, change_rest_hinge_to_rest};

//#region 🔖️Group
extern crate semio_os_kernel as semio_os_command;
use semio_s_artifact_norm_en1993_diff::En1993Diff;
use semio_s_artifact_norm_en1993_model::En1993Snapshot;

/// 🧩️ Dispatch group of the `🧷️restraint-lateral` mutation leaves; its root aggregate forwards to it by wire tag.
#[derive(Clone, Debug, PartialEq, dsl::Mutations, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[mutations(snapshot = En1993Snapshot, diff = En1993Diff, schema = "s.norm-eurocode-structural.en1993", reference = En1993Snapshot, reference_diff = En1993Diff, group)]
#[value(wire_variants)]
pub enum RestraintLateralMutation {
    ChangeRestLatSpringPosition(change_rest_lat_spring_position::ChangeRestLatSpringPosition),
    ChangeRestLateralSpringStiff(change_rest_lateral_spring_stiff::ChangeRestLateralSpringStiff),
    ChangeRestraintLoadHeight(change_restraint_load_height::ChangeRestraintLoadHeight),
    ChangeRestraintLoadDistribution(change_restraint_load_distribution::ChangeRestraintLoadDistribution),
}
//#endregion 🔖️Group
