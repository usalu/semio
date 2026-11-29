//! 🌡️ EN 1991 thermal mutation leaves.

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

//#region 🪢️Mounts
#[path = "../🌡️change-assumed-delta-t/🦀️.rs"]
pub mod change_assumed_delta_t;
#[path = "../🕰️change-initial-temperature/🦀️.rs"]
pub mod change_initial_temperature;
#[path = "../📏change-linear-temperature-gradient/🦀️.rs"]
pub mod change_linear_temperature_gradient;
#[path = "../🌡️change-t-max/🦀️.rs"]
pub mod change_t_max;
#[path = "../🧊change-t-min/🦀️.rs"]
pub mod change_t_min;
#[path = "../🌉change-thermal-bridge-type/🦀️.rs"]
pub mod change_thermal_bridge_type;
#[path = "../🏗️change-thermal-element-type/🦀️.rs"]
pub mod change_thermal_element_type;
//#endregion 🪢️Mounts

extern crate semio_os_kernel as semio_os_command;
use semio_s_artifact_norm_en1991_diff::En1991Diff;
use semio_s_artifact_norm_en1991_model::En1991Snapshot;

/// 🧩️ Dispatch for the thermal mutation leaves.
#[derive(Clone, Debug, PartialEq, dsl::Mutations, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(feature = "test-support", derive(serde::Serialize, serde::Deserialize))]
#[mutations(snapshot = En1991Snapshot, diff = En1991Diff, schema = "s.norm-eurocode.en1991", reference = En1991Snapshot, reference_diff = En1991Diff, group)]
#[value(wire_variants)]
pub enum ThermalMutation {
    ChangeAssumedDeltaT(change_assumed_delta_t::ChangeAssumedDeltaT),
    ChangeTMax(change_t_max::ChangeTMax),
    ChangeTMin(change_t_min::ChangeTMin),
    ChangeInitialTemperature(change_initial_temperature::ChangeInitialTemperature),
    ChangeThermalElementType(change_thermal_element_type::ChangeThermalElementType),
    ChangeThermalBridgeType(change_thermal_bridge_type::ChangeThermalBridgeType),
    ChangeLinearTemperatureGradient(change_linear_temperature_gradient::ChangeLinearTemperatureGradient),
}
