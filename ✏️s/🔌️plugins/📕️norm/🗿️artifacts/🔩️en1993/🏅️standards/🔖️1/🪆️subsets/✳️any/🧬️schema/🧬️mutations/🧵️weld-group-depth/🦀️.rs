//! 🧵️ EN 1993 weld group mutation leaves: depth, shear force, eccentricity and more.

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

//#region 🪢️Mounts
#[path = "../🧵️change-weld-depth/🦀️.rs"]
pub mod change_weld_depth;
#[path = "../🧵️change-weld-shear-force/🦀️.rs"]
pub mod change_weld_shear_force;
#[path = "../🧵️change-weld-eccentricity/🦀️.rs"]
pub mod change_weld_eccentricity;
#[path = "../🧵️change-weld-steel-fu/🦀️.rs"]
pub mod change_weld_steel_fu;
#[path = "../🧵️change-weld-beta-w/🦀️.rs"]
pub mod change_weld_beta_w;
//#endregion 🪢️Mounts

//#region 🔖️Group
extern crate semio_os_kernel as semio_os_command;
use semio_s_artifact_norm_en1993_diff::En1993Diff;
use semio_s_artifact_norm_en1993_model::En1993Snapshot;

/// 🧩️ Dispatch group of the `🧵️weld-group-depth` mutation leaves; its root aggregate forwards to it by wire tag.
#[derive(Clone, Debug, PartialEq, dsl::Mutations, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[mutations(snapshot = En1993Snapshot, diff = En1993Diff, schema = "s.norm-eurocode-structural.en1993", reference = En1993Snapshot, reference_diff = En1993Diff, group)]
#[value(wire_variants)]
pub enum WeldGroupDepthMutation {
    ChangeWeldDepth(change_weld_depth::ChangeWeldDepth),
    ChangeWeldShearForce(change_weld_shear_force::ChangeWeldShearForce),
    ChangeWeldEccentricity(change_weld_eccentricity::ChangeWeldEccentricity),
    ChangeWeldSteelFu(change_weld_steel_fu::ChangeWeldSteelFu),
    ChangeWeldBetaW(change_weld_beta_w::ChangeWeldBetaW),
}
//#endregion 🔖️Group
