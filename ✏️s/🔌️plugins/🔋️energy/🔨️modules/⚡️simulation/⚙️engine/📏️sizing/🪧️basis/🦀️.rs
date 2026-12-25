//! 🌉️ From a sizing pass to what the result ledger publishes about it.

use crate::results::ledger::{DesignCondition, DesignHumidity, SizedLoad, SizingBasis, ZoneSizing};
use crate::results::{SizingResult, SizingTables};
use crate::site::{DesignDay, DesignDayHumidity};
use crate::SizingConfig;

fn design_condition(day: &DesignDay) -> DesignCondition {
    let humidity = match day.humidity_condition {
        DesignDayHumidity::Wetbulb { wetbulb_at_max_c } => DesignHumidity::Wetbulb(wetbulb_at_max_c),
        DesignDayHumidity::Dewpoint { dewpoint_c } => DesignHumidity::Dewpoint(dewpoint_c),
        DesignDayHumidity::RelativeHumidity { rh } => DesignHumidity::Relative(rh),
    };
    DesignCondition { name: day.name.clone(), month: day.month, day: day.day, dry_bulb_max_c: day.dry_bulb_max_c, daily_range_k: day.daily_range_k, humidity, wind_speed_m_s: day.wind_speed_m_s, solar_model: day.solar_model }
}

/// 🪪️ The basis a run publishes for its sizing configuration.
pub fn sizing_basis(config: &SizingConfig) -> SizingBasis {
    SizingBasis { heating: design_condition(&config.heating_design_day), cooling: design_condition(&config.cooling_design_day), sizing_factor: config.sizing_factor, safety_factor: config.safety_factor, default_conditions: *config == SizingConfig::default() }
}

/// 🫙️ The design loads of the zone at `zone` in model order, from its heating and cooling rows.
pub fn zone_sizing(tables: &SizingTables, zone: usize) -> Option<ZoneSizing> {
    let load = |row: &SizingResult| SizedLoad { load_w: row.design_load_w, flow_m3_s: row.design_flow_m3_s };
    tables.zone_loads.chunks_exact(2).nth(zone).map(|rows| ZoneSizing { heating: load(&rows[0]), cooling: load(&rows[1]) })
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
