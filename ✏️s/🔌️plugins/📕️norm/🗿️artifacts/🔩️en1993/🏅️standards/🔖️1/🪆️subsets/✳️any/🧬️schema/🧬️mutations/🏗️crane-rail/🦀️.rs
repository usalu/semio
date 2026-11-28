//! 🏗️ EN 1993 crane runway mutation leaves: rail inertia, rail fixed, flange effective width and more.

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

//#region 🪢️Mounts
#[path = "../🏗️change-crane-rail-inertia/🦀️.rs"]
pub mod change_crane_rail_inertia;
#[path = "../🏗️change-crane-rail-fixed/🦀️.rs"]
pub mod change_crane_rail_fixed;
#[path = "../🏗️change-crane-flange-eff-width/🦀️.rs"]
pub mod change_crane_flange_eff_width;
#[path = "../🏗️change-crane-flange-thickness/🦀️.rs"]
pub mod change_crane_flange_thickness;
#[path = "../🏗️change-crane-wheel-eccentricity/🦀️.rs"]
pub mod change_crane_wheel_eccentricity;
#[path = "../🏗️change-crane-torsion-constant/🦀️.rs"]
pub mod change_crane_torsion_constant;
#[path = "../🏗️change-crane-longitudinal-stress/🦀️.rs"]
pub mod change_crane_longitudinal_stress;
//#endregion 🪢️Mounts

//#region 🔖️Group
extern crate semio_os_kernel as semio_os_command;
use semio_s_artifact_norm_en1993_diff::En1993Diff;
use semio_s_artifact_norm_en1993_model::En1993Snapshot;

/// 🧩️ Dispatch group of the `🏗️crane-rail` mutation leaves; its root aggregate forwards to it by wire tag.
#[derive(Clone, Debug, PartialEq, dsl::Mutations, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[mutations(snapshot = En1993Snapshot, diff = En1993Diff, schema = "s.norm-eurocode-structural.en1993", reference = En1993Snapshot, reference_diff = En1993Diff, group)]
#[value(wire_variants)]
pub enum CraneRailMutation {
    ChangeCraneRailInertia(change_crane_rail_inertia::ChangeCraneRailInertia),
    ChangeCraneRailFixed(change_crane_rail_fixed::ChangeCraneRailFixed),
    ChangeCraneFlangeEffWidth(change_crane_flange_eff_width::ChangeCraneFlangeEffWidth),
    ChangeCraneFlangeThickness(change_crane_flange_thickness::ChangeCraneFlangeThickness),
    ChangeCraneWheelEccentricity(change_crane_wheel_eccentricity::ChangeCraneWheelEccentricity),
    ChangeCraneTorsionConstant(change_crane_torsion_constant::ChangeCraneTorsionConstant),
    ChangeCraneLongitudinalStress(change_crane_longitudinal_stress::ChangeCraneLongitudinalStress),
}
//#endregion 🔖️Group
