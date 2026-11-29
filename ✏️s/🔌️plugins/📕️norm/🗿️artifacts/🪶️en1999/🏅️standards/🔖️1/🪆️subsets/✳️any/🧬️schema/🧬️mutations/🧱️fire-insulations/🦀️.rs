//! 🧱️ FireInsulation mutation leaves: insert, remove and one set-field kind per settable field.

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

//#region 🪢️Mounts
#[path = "../➕insert-fire-insulation/🦀️.rs"]
pub mod insert_fire_insulation;
#[path = "../➖remove-fire-insulation/🦀️.rs"]
pub mod remove_fire_insulation;
#[path = "../🦴️change-fire-insulation-fire-id/🦀️.rs"]
pub mod change_fire_insulation_fire_id;
#[path = "../🦴️change-fire-insulation-density/🦀️.rs"]
pub mod change_fire_insulation_density;
#[path = "../🦴️change-fire-insulation-specific-heat/🦀️.rs"]
pub mod change_fire_insulation_specific_heat;
#[path = "../🦴️change-fire-insulation-conductivity/🦀️.rs"]
pub mod change_fire_insulation_conductivity;
#[path = "../🦴️change-fire-insulation-thickness/🦀️.rs"]
pub mod change_fire_insulation_thickness;
//#endregion 🪢️Mounts

extern crate semio_os_kernel as semio_os_command;
use semio_s_artifact_norm_en1999_diff::En1999Diff;
use semio_s_artifact_norm_en1999_model::En1999Snapshot;

/// 🧩️ Dispatch for the fire insulations mutation leaves.
#[derive(Clone, Debug, PartialEq, dsl::Mutations, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(feature = "test-support", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "test-support", serde(tag = "mutation", rename_all = "camelCase"))]
#[mutations(snapshot = En1999Snapshot, diff = En1999Diff, schema = "norm.en1999", reference = En1999Snapshot, reference_diff = En1999Diff, group)]
#[value(wire_variants, tag = "mutation", rename_all = "camelCase")]
pub enum FireInsulationsMutation {
    InsertFireInsulation(insert_fire_insulation::InsertFireInsulation),
    RemoveFireInsulation(remove_fire_insulation::RemoveFireInsulation),
    ChangeFireInsulationFireId(change_fire_insulation_fire_id::ChangeFireInsulationFireId),
    ChangeFireInsulationDensity(change_fire_insulation_density::ChangeFireInsulationDensity),
    ChangeFireInsulationSpecificHeat(change_fire_insulation_specific_heat::ChangeFireInsulationSpecificHeat),
    ChangeFireInsulationConductivity(change_fire_insulation_conductivity::ChangeFireInsulationConductivity),
    ChangeFireInsulationThickness(change_fire_insulation_thickness::ChangeFireInsulationThickness),
}
