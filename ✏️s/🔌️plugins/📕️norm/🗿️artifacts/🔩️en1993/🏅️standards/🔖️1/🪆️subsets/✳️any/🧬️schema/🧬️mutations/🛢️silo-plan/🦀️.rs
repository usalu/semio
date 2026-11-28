//! 🛢️ EN 1993 silo shell mutation leaves: plan area, plan perimeter, liquid density and more.

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

//#region 🪢️Mounts
#[path = "../🛢️change-silo-plan-area/🦀️.rs"]
pub mod change_silo_plan_area;
#[path = "../🛢️change-silo-plan-perimeter/🦀️.rs"]
pub mod change_silo_plan_perimeter;
#[path = "../🛢️change-silo-liquid-density/🦀️.rs"]
pub mod change_silo_liquid_density;
#[path = "../🛢️change-silo-liquid-height/🦀️.rs"]
pub mod change_silo_liquid_height;
//#endregion 🪢️Mounts

pub use semio_s_artifact_norm_en1993_mut_silo_plan_more::{change_silo_course_elevation, change_silo_internal_pressure, change_silo_external_pressure, change_silo_temperature_change};

//#region 🔖️Group
extern crate semio_os_kernel as semio_os_command;
use semio_s_artifact_norm_en1993_diff::En1993Diff;
use semio_s_artifact_norm_en1993_model::En1993Snapshot;

/// 🧩️ Dispatch group of the `🛢️silo-plan` mutation leaves; its root aggregate forwards to it by wire tag.
#[derive(Clone, Debug, PartialEq, dsl::Mutations, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[mutations(snapshot = En1993Snapshot, diff = En1993Diff, schema = "s.norm-eurocode-structural.en1993", reference = En1993Snapshot, reference_diff = En1993Diff, group)]
#[value(wire_variants)]
pub enum SiloPlanMutation {
    ChangeSiloPlanArea(change_silo_plan_area::ChangeSiloPlanArea),
    ChangeSiloPlanPerimeter(change_silo_plan_perimeter::ChangeSiloPlanPerimeter),
    ChangeSiloLiquidDensity(change_silo_liquid_density::ChangeSiloLiquidDensity),
    ChangeSiloLiquidHeight(change_silo_liquid_height::ChangeSiloLiquidHeight),
}
//#endregion 🔖️Group
