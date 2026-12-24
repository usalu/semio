//! 💰️ Utility tariffs and life-cycle costing (non-physics post-pass).

extern crate semio_s_plugin_energy_engine_meters as meters;

use crate::meters::FuelType;
use semio_framework_value_derive::{FromValue as FromValueDerive, ToValue as ToValueDerive};
use serde::{Deserialize, Serialize};

// #region 🔖️Tariff
/// 💰️ Time-of-use period.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, ToValueDerive, FromValueDerive, semio_framework_value::RetireOwned)]
pub struct TouPeriod {
    pub name: String,
    pub start_hour: u8,
    pub end_hour: u8,
    pub months: Vec<u8>,
    pub energy_rate_per_kwh: f64,
    pub demand_rate_per_kw: f64,
}

/// 💰️ Utility tariff definition.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, ToValueDerive, FromValueDerive, semio_framework_value::RetireOwned)]
pub struct UtilityTariff {
    pub name: String,
    pub fuel: FuelType,
    pub periods: Vec<TouPeriod>,
    pub fixed_monthly_charge: f64,
    pub ratchet_percent: f64,
}

// #endregion 🔖️Tariff

// #region 🔖️Bill
/// 🧾️ One fuel's annual bill under a tariff.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct TariffBill {
    pub energy: f64,
    pub demand: f64,
    pub fixed: f64,
}

impl TariffBill {
    pub fn total(&self) -> f64 {
        self.energy + self.demand + self.fixed
    }
}

impl TouPeriod {
    /// 🕰️ Whether an hour falls in this period: `months` empty means every month, a start after the end wraps midnight and equal bounds cover the day.
    pub fn covers(&self, month: u8, hour: u8) -> bool {
        let in_day = if self.start_hour == self.end_hour {
            true
        } else if self.start_hour < self.end_hour {
            hour >= self.start_hour && hour < self.end_hour
        } else {
            hour >= self.start_hour || hour < self.end_hour
        };
        in_day && (self.months.is_empty() || self.months.contains(&month))
    }
}

impl UtilityTariff {
    /// 💰️ The bill of hourly `(calendar month, hour of day, kWh)` consumption in run order. Each hour is priced
    /// by the first period covering it; each month is billed its fixed charge and, per period, the demand rate
    /// on its highest hourly mean power, raised to the ratchet share of the highest earlier month.
    pub fn bill(&self, hours: impl IntoIterator<Item = (u8, u8, f64)>) -> TariffBill {
        let mut bill = TariffBill::default();
        let mut month = 0;
        let mut peaks = vec![0.0_f64; self.periods.len()];
        let mut ratchets = vec![0.0_f64; self.periods.len()];
        let close = |bill: &mut TariffBill, peaks: &mut [f64], ratchets: &mut [f64]| {
            bill.fixed += self.fixed_monthly_charge;
            for ((period, peak), ratchet) in self.periods.iter().zip(peaks).zip(ratchets) {
                bill.demand += period.demand_rate_per_kw * peak.max(*ratchet * self.ratchet_percent / 100.0);
                *ratchet = ratchet.max(*peak);
                *peak = 0.0;
            }
        };
        for (next, hour, kwh) in hours {
            if next != month {
                if month != 0 {
                    close(&mut bill, &mut peaks, &mut ratchets);
                }
                month = next;
            }
            if let Some(index) = self.periods.iter().position(|period| period.covers(next, hour)) {
                bill.energy += kwh * self.periods[index].energy_rate_per_kwh;
                peaks[index] = peaks[index].max(kwh);
            }
        }
        if month != 0 {
            close(&mut bill, &mut peaks, &mut ratchets);
        }
        bill
    }
}
// #endregion 🔖️Bill

// #region 🔖️Lcca
/// 💰️ Life-cycle cost parameters.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, ToValueDerive, FromValueDerive, semio_framework_value::RetireOwned)]
pub struct LccaParameters {
    pub study_period_years: u32,
    pub discount_rate: f64,
    pub inflation_rate: f64,
    pub initial_cost: f64,
    pub annual_maintenance: f64,
    pub replacement_cost: f64,
    pub replacement_interval_years: u32,
}

/// 💰️ Life-cycle cost result.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, ToValueDerive, FromValueDerive, semio_framework_value::RetireOwned)]
pub struct LccaResult {
    pub present_value_energy: f64,
    pub present_value_maintenance: f64,
    pub present_value_total: f64,
    pub simple_payback_years: f64,
}

/// 💰️ Compute present value of annual cost over study period.
#[cfg(test)]
pub(crate) fn present_value(annual_cost: f64, discount_rate: f64, years: u32) -> f64 {
    let mut pv = 0.0;
    for y in 1..=years {
        pv += annual_cost / (1.0 + discount_rate).powi(y as i32);
    }
    pv
}

/// 💰️ Run LCCA from annual energy cost and parameters.
#[cfg(test)]
pub(crate) fn compute_lcca(annual_energy_cost: f64, params: &LccaParameters) -> LccaResult {
    let pv_energy = present_value(annual_energy_cost, params.discount_rate, params.study_period_years);
    let pv_maint = present_value(params.annual_maintenance, params.discount_rate, params.study_period_years);
    let pv_total = params.initial_cost + pv_energy + pv_maint;
    let simple_payback = if annual_energy_cost > 0.0 { params.initial_cost / annual_energy_cost } else { f64::INFINITY };
    LccaResult { present_value_energy: pv_energy, present_value_maintenance: pv_maint, present_value_total: pv_total, simple_payback_years: simple_payback }
}
// #endregion 🔖️Lcca

// #region 🔖️Economics
/// 💰️ Economics post-pass over meter results.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, ToValueDerive, FromValueDerive, semio_framework_value::RetireOwned)]
pub struct EconomicsResult {
    pub annual_energy_cost: f64,
    pub annual_demand_cost: f64,
    pub lcca: Option<LccaResult>,
}

// #endregion 🔖️Economics

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
