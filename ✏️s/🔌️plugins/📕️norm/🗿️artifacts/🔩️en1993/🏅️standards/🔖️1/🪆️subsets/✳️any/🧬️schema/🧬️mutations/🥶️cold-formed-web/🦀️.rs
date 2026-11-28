//! 🥶️ EN 1993 cold-formed member mutation leaves: web height, web slope, opposite flange width and more.

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

//#region 🪢️Mounts
#[path = "../🥶️change-cf-web-height/🦀️.rs"]
pub mod change_cf_web_height;
#[path = "../🥶️change-cf-web-slope/🦀️.rs"]
pub mod change_cf_web_slope;
#[path = "../🥶️change-cf-opposite-flange-width/🦀️.rs"]
pub mod change_cf_opposite_flange_width;
#[path = "../🥶️change-cf-spring-factor/🦀️.rs"]
pub mod change_cf_spring_factor;
#[path = "../🥶️change-cf-corner-radius/🦀️.rs"]
pub mod change_cf_corner_radius;
#[path = "../🥶️change-cf-flange-stress/🦀️.rs"]
pub mod change_cf_flange_stress;
#[path = "../🥶️change-cf-shear-force/🦀️.rs"]
pub mod change_cf_shear_force;
//#endregion 🪢️Mounts

//#region 🔖️Group
extern crate semio_os_kernel as semio_os_command;
use semio_s_artifact_norm_en1993_diff::En1993Diff;
use semio_s_artifact_norm_en1993_model::En1993Snapshot;

/// 🧩️ Dispatch group of the `🥶️cold-formed-web` mutation leaves; its root aggregate forwards to it by wire tag.
#[derive(Clone, Debug, PartialEq, dsl::Mutations, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[mutations(snapshot = En1993Snapshot, diff = En1993Diff, schema = "s.norm-eurocode-structural.en1993", reference = En1993Snapshot, reference_diff = En1993Diff, group)]
#[value(wire_variants)]
pub enum ColdFormedWebMutation {
    ChangeCfWebHeight(change_cf_web_height::ChangeCfWebHeight),
    ChangeCfWebSlope(change_cf_web_slope::ChangeCfWebSlope),
    ChangeCfOppositeFlangeWidth(change_cf_opposite_flange_width::ChangeCfOppositeFlangeWidth),
    ChangeCfSpringFactor(change_cf_spring_factor::ChangeCfSpringFactor),
    ChangeCfCornerRadius(change_cf_corner_radius::ChangeCfCornerRadius),
    ChangeCfFlangeStress(change_cf_flange_stress::ChangeCfFlangeStress),
    ChangeCfShearForce(change_cf_shear_force::ChangeCfShearForce),
}
//#endregion 🔖️Group
