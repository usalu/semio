//! 🔥️ EN 1991 fire mutation leaves.

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

//#region 🪢️Mounts
#[path = "../♨️change-assumed-gas-temperature/🦀️.rs"]
pub mod change_assumed_gas_temperature;
#[path = "../🔆change-assumed-h-net/🦀️.rs"]
pub mod change_assumed_h_net;
#[path = "../🔋change-assumed-qf-d/🦀️.rs"]
pub mod change_assumed_qf_d;
#[path = "../📉change-fire-curve/🦀️.rs"]
pub mod change_fire_curve;
//#endregion 🪢️Mounts

pub use semio_s_artifact_norm_en1991_mut_fire_more::{change_fire_duration, change_fire_load_density_qf, change_fire_mode, change_fire_occupancy, change_fire_load_basis};

extern crate semio_os_kernel as semio_os_command;
use semio_s_artifact_norm_en1991_diff::En1991Diff;
use semio_s_artifact_norm_en1991_model::En1991Snapshot;

/// 🧩️ Dispatch for the fire mutation leaves.
#[derive(Clone, Debug, PartialEq, dsl::Mutations, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(feature = "test-support", derive(serde::Serialize, serde::Deserialize))]
#[mutations(snapshot = En1991Snapshot, diff = En1991Diff, schema = "s.norm-eurocode.en1991", reference = En1991Snapshot, reference_diff = En1991Diff, group)]
#[value(wire_variants)]
pub enum FireMutation {
    ChangeFireCurve(change_fire_curve::ChangeFireCurve),
    ChangeAssumedGasTemperature(change_assumed_gas_temperature::ChangeAssumedGasTemperature),
    ChangeAssumedHNet(change_assumed_h_net::ChangeAssumedHNet),
    ChangeAssumedQfD(change_assumed_qf_d::ChangeAssumedQfD),
}
