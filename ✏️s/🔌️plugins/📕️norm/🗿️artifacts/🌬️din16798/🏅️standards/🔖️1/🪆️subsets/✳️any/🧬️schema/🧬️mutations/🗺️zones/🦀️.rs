//! 🗺️ DIN EN 16798 zones mutation leaves.

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

//#region 🪢️Mounts
#[path = "../🛋️change-zone-comfort-category/🦀️.rs"]
pub mod change_zone_comfort_category;
#[path = "../📐️change-zone-floor-area/🦀️.rs"]
pub mod change_zone_floor_area;
#[path = "../👥️change-zone-occupants/🦀️.rs"]
pub mod change_zone_occupants;
#[path = "../🏭️change-zone-pollution-class/🦀️.rs"]
pub mod change_zone_pollution_class;
#[path = "../📅️change-vent-monthly-fan-evidence/🦀️.rs"]
pub mod change_vent_monthly_fan_evidence;
#[path = "../🧹️clear-vent-monthly-fan-evidence/🦀️.rs"]
pub mod clear_vent_monthly_fan_evidence;
#[path = "../🗂️change-vent-inspection-evidence/🦀️.rs"]
pub mod change_vent_inspection_evidence;
#[path = "../🧽️clear-vent-inspection-evidence/🦀️.rs"]
pub mod clear_vent_inspection_evidence;
//#endregion 🪢️Mounts

pub use semio_s_artifact_norm_din16798_mut_zones_more::{change_zone_id, change_zone_name, change_zone_unoccupied_ventilation, change_zone_usage_type, change_zone_vent_method, change_zone_vent_system_id, clear_zone_unoccupied_ventilation, insert_zone, remove_zone};

pub use semio_s_artifact_norm_din16798_mut_thermal::{change_zone_hourly_comfort, clear_zone_hourly_comfort, change_zone_local_thermal_comfort, clear_zone_local_thermal_comfort};

pub use semio_s_artifact_norm_din16798_mut_zones_evidence::{change_vent_inspection_evidence, change_vent_monthly_fan_evidence, change_zone_local_air_temperature_c, change_zone_ventilation_effectiveness, change_zone_ventilation_effectiveness_reference, clear_vent_inspection_evidence, clear_vent_monthly_fan_evidence, clear_zone_local_air_temperature_c, clear_zone_ventilation_effectiveness, clear_zone_ventilation_effectiveness_reference};
