//! 🧱️ EN 1991 compartment mutation leaves.

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_framework_value_derive as value_derive;

//#region 🪢️Mounts
#[path = "../🗺️change-fire-compartment-area/🦀️.rs"]
pub mod change_fire_compartment_area;
#[path = "../📐change-fire-compartment-height/🦀️.rs"]
pub mod change_fire_compartment_height;
#[path = "../🧮change-fire-enclosing-area/🦀️.rs"]
pub mod change_fire_enclosing_area;
#[path = "../🪟change-fire-opening-factor/🦀️.rs"]
pub mod change_fire_opening_factor;
#[path = "../🧱change-fire-thermal-inertia/🦀️.rs"]
pub mod change_fire_thermal_inertia;
//#endregion 🪢️Mounts

extern crate semio_os_kernel as semio_os_command;
use semio_s_artifact_norm_en1991_diff::En1991Diff;
use semio_s_artifact_norm_en1991_model::En1991Snapshot;

/// 🧩️ Dispatch for the compartment mutation leaves.
#[derive(Clone, Debug, PartialEq, dsl::Mutations, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(feature = "test-support", derive(serde::Serialize, serde::Deserialize))]
#[mutations(snapshot = En1991Snapshot, diff = En1991Diff, schema = "s.norm-eurocode.en1991", reference = En1991Snapshot, reference_diff = En1991Diff, group)]
#[value(wire_variants)]
pub enum CompartmentMutation {
    ChangeFireCompartmentArea(change_fire_compartment_area::ChangeFireCompartmentArea),
    ChangeFireCompartmentHeight(change_fire_compartment_height::ChangeFireCompartmentHeight),
    ChangeFireEnclosingArea(change_fire_enclosing_area::ChangeFireEnclosingArea),
    ChangeFireOpeningFactor(change_fire_opening_factor::ChangeFireOpeningFactor),
    ChangeFireThermalInertia(change_fire_thermal_inertia::ChangeFireThermalInertia),
}
