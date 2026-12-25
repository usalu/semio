//! 🚿️ Coverage of domestic hot water: every stated field is used; a heat pump keeps one constant COP.

use super::*;

pub const ROW: CollectionCoverage = row("shw_systems", Honoured, &["storage_volume_m3", "ua_w_per_k", "source", "efficiency", "heater_capacity_w", "setpoint_c", "mains_temperature_c", "ambient_temperature_c", "peak_draw_l_s", "schedule_id"], &[], &[]);

pub const HEAT_PUMP_CODE: &str = "service-hot-water-heat-pump";

pub const HEAT_PUMP_TEXT: (&str, &str, &str) = (HEAT_PUMP_CODE, "The hot water heat pump uses one constant coefficient of performance and takes no heat from the tank surroundings.", "Die Warmwasser-Wärmepumpe rechnet mit einer konstanten Leistungszahl und entzieht der Speicherumgebung keine Wärme.");
