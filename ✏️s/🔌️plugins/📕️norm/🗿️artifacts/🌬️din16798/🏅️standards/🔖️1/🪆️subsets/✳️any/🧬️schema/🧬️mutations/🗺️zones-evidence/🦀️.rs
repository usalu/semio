//! 🗂️ DIN EN 16798 zones mutation leaves (ventilation evidence and effectiveness).

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

//#region 🪢️Mounts
#[path = "../📅️change-vent-monthly-fan-evidence/🦀️.rs"]
pub mod change_vent_monthly_fan_evidence;
#[path = "../🧹️clear-vent-monthly-fan-evidence/🦀️.rs"]
pub mod clear_vent_monthly_fan_evidence;
#[path = "../🗂️change-vent-inspection-evidence/🦀️.rs"]
pub mod change_vent_inspection_evidence;
#[path = "../🧽️clear-vent-inspection-evidence/🦀️.rs"]
pub mod clear_vent_inspection_evidence;
#[path = "../🌡️change-zone-ventilation-effectiveness/🦀️.rs"]
pub mod change_zone_ventilation_effectiveness;
#[path = "../🌡️clear-zone-ventilation-effectiveness/🦀️.rs"]
pub mod clear_zone_ventilation_effectiveness;
#[path = "../📎️change-zone-ventilation-effectiveness-reference/🦀️.rs"]
pub mod change_zone_ventilation_effectiveness_reference;
#[path = "../📎️clear-zone-ventilation-effectiveness-reference/🦀️.rs"]
pub mod clear_zone_ventilation_effectiveness_reference;
#[path = "../🌡️change-zone-local-air-temperature-c/🦀️.rs"]
pub mod change_zone_local_air_temperature_c;
#[path = "../🌡️clear-zone-local-air-temperature-c/🦀️.rs"]
pub mod clear_zone_local_air_temperature_c;
//#endregion 🪢️Mounts
