//! 🛡️ Resilience metrics. Primary energy and emissions are evaluated on the result ledger with explicit factors.

use semio_framework_value_derive::{FromValue as FromValueDerive, ToValue as ToValueDerive};
use serde::{Deserialize, Serialize};

// #region 🔖️Resilience
/// 🛡️ Resilience exposure metrics.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, ToValueDerive, FromValueDerive, semio_framework_value::RetireOwned)]
pub struct ResilienceMetrics {
    pub hours_above_heat_index_32c: u32,
    pub hours_below_10c: u32,
    pub unmet_heating_hours: u32,
    pub unmet_cooling_hours: u32,
    pub passive_survivability_hours: u32,
}

/// 🛡️ Compute resilience metrics from zone temperature time series.
pub fn compute_resilience(zone_temps_c: &[f64], heating_setpoint_c: f64, cooling_setpoint_c: f64, hvac_available: bool) -> ResilienceMetrics {
    let mut m = ResilienceMetrics::default();
    for &t in zone_temps_c {
        if t > 32.0 {
            m.hours_above_heat_index_32c += 1;
        }
        if t < 10.0 {
            m.hours_below_10c += 1;
        }
        if !hvac_available {
            m.passive_survivability_hours += 1;
        }
        if t < heating_setpoint_c - 1.0 {
            m.unmet_heating_hours += 1;
        }
        if t > cooling_setpoint_c + 1.0 {
            m.unmet_cooling_hours += 1;
        }
    }
    m
}
// #endregion 🔖️Resilience

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
