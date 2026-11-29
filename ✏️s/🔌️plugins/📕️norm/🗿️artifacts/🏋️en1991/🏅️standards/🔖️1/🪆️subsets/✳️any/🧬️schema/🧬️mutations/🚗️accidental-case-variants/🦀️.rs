//! 🚗 EN 1991 accidental case variants mutation leaves: accidental assumed pressure, accidental explosion mass, accidental standoff and more.

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

//#region 🪢️Mounts
#[path = "../🚗️change-accidental-vehicle-mass/🦀️.rs"]
pub mod change_accidental_vehicle_mass;
#[path = "../🚗️change-accidental-vehicle-speed/🦀️.rs"]
pub mod change_accidental_vehicle_speed;
#[path = "../🚗️change-accidental-explosion-mass/🦀️.rs"]
pub mod change_accidental_explosion_mass;
#[path = "../🚗️change-accidental-standoff/🦀️.rs"]
pub mod change_accidental_standoff;
#[path = "../🚗️change-accidental-assumed-pressure/🦀️.rs"]
pub mod change_accidental_assumed_pressure;
//#endregion 🪢️Mounts

extern crate semio_os_kernel as semio_os_command;
use semio_s_artifact_norm_en1991_diff::En1991Diff;
use semio_s_artifact_norm_en1991_model::En1991Snapshot;

/// 🧩️ Dispatch for the case variants mutation leaves.
#[derive(Clone, Debug, PartialEq, dsl::Mutations, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(feature = "test-support", derive(serde::Serialize, serde::Deserialize))]
#[mutations(snapshot = En1991Snapshot, diff = En1991Diff, schema = "s.norm-eurocode.en1991", reference = En1991Snapshot, reference_diff = En1991Diff, group)]
#[value(wire_variants)]
pub enum CaseVariantsMutation {
    ChangeAccidentalVehicleMass(change_accidental_vehicle_mass::ChangeAccidentalVehicleMass),
    ChangeAccidentalVehicleSpeed(change_accidental_vehicle_speed::ChangeAccidentalVehicleSpeed),
    ChangeAccidentalExplosionMass(change_accidental_explosion_mass::ChangeAccidentalExplosionMass),
    ChangeAccidentalStandoff(change_accidental_standoff::ChangeAccidentalStandoff),
    ChangeAccidentalAssumedPressure(change_accidental_assumed_pressure::ChangeAccidentalAssumedPressure),
}
