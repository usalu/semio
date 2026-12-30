//! 🌡️ DIN EN 16798 thermal mutation leaves.

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

//#region 🪢️Mounts
#[path = "../💨change-zone-air-speed/🦀️.rs"]
pub mod change_zone_air_speed;
#[path = "../👔change-zone-clothing/🦀️.rs"]
pub mod change_zone_clothing;
#[path = "../🧭️change-zone-comfort-model/🦀️.rs"]
pub mod change_zone_comfort_model;
#[path = "../🆒️change-zone-mechanical-cooling/🦀️.rs"]
pub mod change_zone_mechanical_cooling;
#[path = "../🏃️change-zone-metabolic-rate/🦀️.rs"]
pub mod change_zone_metabolic_rate;
#[path = "../🗓️change-zone-hourly-comfort/🦀️.rs"]
pub mod change_zone_hourly_comfort;
#[path = "../🧹️clear-zone-hourly-comfort/🦀️.rs"]
pub mod clear_zone_hourly_comfort;
#[path = "../🌡️change-zone-local-thermal-comfort/🦀️.rs"]
pub mod change_zone_local_thermal_comfort;
#[path = "../🧊️clear-zone-local-thermal-comfort/🦀️.rs"]
pub mod clear_zone_local_thermal_comfort;
//#endregion 🪢️Mounts

pub use semio_s_artifact_norm_din16798_mut_thermal_more::{change_zone_rh, change_zone_t_op_summer, change_zone_t_op_winter, change_zone_turbulence};
