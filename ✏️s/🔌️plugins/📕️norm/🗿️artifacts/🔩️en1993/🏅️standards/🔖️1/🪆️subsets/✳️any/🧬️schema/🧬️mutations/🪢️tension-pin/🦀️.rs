//! 🪢️ EN 1993 tension component mutation leaves: pin diameter, pin plate thickness, pin gap and more.

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

//#region 🪢️Mounts
#[path = "../🪢️change-tension-pin-diameter/🦀️.rs"]
pub mod change_tension_pin_diameter;
#[path = "../🪢️change-tension-pin-plate-thickness/🦀️.rs"]
pub mod change_tension_pin_plate_thickness;
#[path = "../🪢️change-tension-pin-gap/🦀️.rs"]
pub mod change_tension_pin_gap;
#[path = "../🪢️change-tension-pin-outer-thickness/🦀️.rs"]
pub mod change_tension_pin_outer_thickness;
//#endregion 🪢️Mounts

pub use semio_s_artifact_norm_en1993_mut_tension_pin_more::{change_tension_pin_inner_thickness, change_tension_pin_fup, change_tension_pin_fyp, change_tension_pin_plate_fy};

//#region 🔖️Group
extern crate semio_os_kernel as semio_os_command;
use semio_s_artifact_norm_en1993_diff::En1993Diff;
use semio_s_artifact_norm_en1993_model::En1993Snapshot;

/// 🧩️ Dispatch group of the `🪢️tension-pin` mutation leaves; its root aggregate forwards to it by wire tag.
#[derive(Clone, Debug, PartialEq, dsl::Mutations, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[mutations(snapshot = En1993Snapshot, diff = En1993Diff, schema = "s.norm-eurocode-structural.en1993", reference = En1993Snapshot, reference_diff = En1993Diff, group)]
#[value(wire_variants)]
pub enum TensionPinMutation {
    ChangeTensionPinDiameter(change_tension_pin_diameter::ChangeTensionPinDiameter),
    ChangeTensionPinPlateThickness(change_tension_pin_plate_thickness::ChangeTensionPinPlateThickness),
    ChangeTensionPinGap(change_tension_pin_gap::ChangeTensionPinGap),
    ChangeTensionPinOuterThickness(change_tension_pin_outer_thickness::ChangeTensionPinOuterThickness),
}
//#endregion 🔖️Group
