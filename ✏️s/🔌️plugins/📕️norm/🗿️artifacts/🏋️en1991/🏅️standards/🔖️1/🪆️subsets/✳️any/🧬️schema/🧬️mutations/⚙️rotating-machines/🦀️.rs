//! ⚙ EN 1991 rotating machines mutation leaves: rotating machine, rotating machine eccentricity, rotating machine frequency and more.

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

//#region 🪢️Mounts
#[path = "../⚙️change-rotating-machine-mass/🦀️.rs"]
pub mod change_rotating_machine_mass;
#[path = "../⚙️change-rotating-machine-eccentricity/🦀️.rs"]
pub mod change_rotating_machine_eccentricity;
#[path = "../⚙️change-rotating-machine-frequency/🦀️.rs"]
pub mod change_rotating_machine_frequency;
#[path = "../⚙️insert-rotating-machine/🦀️.rs"]
pub mod insert_rotating_machine;
#[path = "../⚙️remove-rotating-machine/🦀️.rs"]
pub mod remove_rotating_machine;
//#endregion 🪢️Mounts

extern crate semio_os_kernel as semio_os_command;
use semio_s_artifact_norm_en1991_diff::En1991Diff;
use semio_s_artifact_norm_en1991_model::En1991Snapshot;

/// 🧩️ Dispatch for the rotating machines mutation leaves.
#[derive(Clone, Debug, PartialEq, dsl::Mutations, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(feature = "test-support", derive(serde::Serialize, serde::Deserialize))]
#[mutations(snapshot = En1991Snapshot, diff = En1991Diff, schema = "s.norm-eurocode.en1991", reference = En1991Snapshot, reference_diff = En1991Diff, group)]
#[value(wire_variants)]
pub enum RotatingMachinesMutation {
    ChangeRotatingMachineMass(change_rotating_machine_mass::ChangeRotatingMachineMass),
    ChangeRotatingMachineEccentricity(change_rotating_machine_eccentricity::ChangeRotatingMachineEccentricity),
    ChangeRotatingMachineFrequency(change_rotating_machine_frequency::ChangeRotatingMachineFrequency),
    InsertRotatingMachine(insert_rotating_machine::InsertRotatingMachine),
    RemoveRotatingMachine(remove_rotating_machine::RemoveRotatingMachine),
}
