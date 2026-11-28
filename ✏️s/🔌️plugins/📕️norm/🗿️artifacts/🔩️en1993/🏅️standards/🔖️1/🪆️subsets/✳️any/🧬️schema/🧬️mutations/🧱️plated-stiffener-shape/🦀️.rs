//! 🧱️ EN 1993 plated panel mutation leaves: stiffener shape, stiffener depth, stiffener thickness and more.

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

//#region 🪢️Mounts
#[path = "../🧱️change-plated-stiffener-shape/🦀️.rs"]
pub mod change_plated_stiffener_shape;
#[path = "../🧱️change-plated-stiffener-depth/🦀️.rs"]
pub mod change_plated_stiffener_depth;
#[path = "../🧱️change-plated-stiffener-thickness/🦀️.rs"]
pub mod change_plated_stiffener_thickness;
#[path = "../🧱️change-plated-stiff-flange-width/🦀️.rs"]
pub mod change_plated_stiff_flange_width;
#[path = "../🧱️change-plated-stiffener-flange-thk/🦀️.rs"]
pub mod change_plated_stiffener_flange_thk;
#[path = "../🧱️change-plated-lateral-pressure/🦀️.rs"]
pub mod change_plated_lateral_pressure;
#[path = "../🧱️change-plated-lat-pressure-coef/🦀️.rs"]
pub mod change_plated_lat_pressure_coef;
//#endregion 🪢️Mounts

//#region 🔖️Group
extern crate semio_os_kernel as semio_os_command;
use semio_s_artifact_norm_en1993_diff::En1993Diff;
use semio_s_artifact_norm_en1993_model::En1993Snapshot;

/// 🧩️ Dispatch group of the `🧱️plated-stiffener-shape` mutation leaves; its root aggregate forwards to it by wire tag.
#[derive(Clone, Debug, PartialEq, dsl::Mutations, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[mutations(snapshot = En1993Snapshot, diff = En1993Diff, schema = "s.norm-eurocode-structural.en1993", reference = En1993Snapshot, reference_diff = En1993Diff, group)]
#[value(wire_variants)]
pub enum PlatedStiffenerShapeMutation {
    ChangePlatedStiffenerShape(change_plated_stiffener_shape::ChangePlatedStiffenerShape),
    ChangePlatedStiffenerDepth(change_plated_stiffener_depth::ChangePlatedStiffenerDepth),
    ChangePlatedStiffenerThickness(change_plated_stiffener_thickness::ChangePlatedStiffenerThickness),
    ChangePlatedStiffFlangeWidth(change_plated_stiff_flange_width::ChangePlatedStiffFlangeWidth),
    ChangePlatedStiffenerFlangeThk(change_plated_stiffener_flange_thk::ChangePlatedStiffenerFlangeThk),
    ChangePlatedLateralPressure(change_plated_lateral_pressure::ChangePlatedLateralPressure),
    ChangePlatedLatPressureCoef(change_plated_lat_pressure_coef::ChangePlatedLatPressureCoef),
}
//#endregion 🔖️Group
