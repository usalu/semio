//! 🧾️ DIN V 18599 balance table: the monthly net heating and cooling demand of each zone and the primary energy factor of a carrier as plain numbers, the one source the handcrafted balance and system windows of the editor and the viewer read; the monthly bars and the table twin of the diagrams are the same numbers.

use super::checks::{automation_factor, primary_energy_factor, zone_heating_months};
use super::model::Din18599Snapshot;

//#region 🔖️Table
/// 📅️ Net heating demand Q_h,b and net cooling demand Q_c,b of one month in kWh (DIN V 18599-2).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MonthlyDemand {
    pub q_h_kwh: f64,
    pub q_c_kwh: f64,
}

/// 🗺️ The twelve monthly demands of one thermal zone, January first.
#[derive(Clone, Debug, PartialEq)]
pub struct ZoneBalance {
    pub zone_id: String,
    pub months: Vec<MonthlyDemand>,
}

impl ZoneBalance {
    /// 🔥️ Annual net heating demand in kWh.
    pub fn annual_heating_kwh(&self) -> f64 {
        self.months.iter().map(|m| m.q_h_kwh).sum()
    }

    /// ❄️ Annual net cooling demand in kWh.
    pub fn annual_cooling_kwh(&self) -> f64 {
        self.months.iter().map(|m| m.q_c_kwh).sum()
    }
}

/// 🧾️ The monthly balance of every zone, in document order.
pub fn zone_balances(document: &Din18599Snapshot) -> Vec<ZoneBalance> {
    zone_heating_months(document)
        .into_iter()
        .map(|(zone_id, months)| ZoneBalance { zone_id, months: months.iter().map(|m| MonthlyDemand { q_h_kwh: m.q_h_kwh, q_c_kwh: m.q_c_kwh }).collect() })
        .collect()
}

/// ⚡️ Non-renewable primary energy factor f_P of an energy carrier (GEG Annex 4).
pub fn primary_factor(carrier: &str) -> f64 {
    primary_energy_factor(carrier)
}

/// 🤖️ The factor of the building automation class on the final energy of the building (DIN V 18599-11).
pub fn automation_share(document: &Din18599Snapshot) -> f64 {
    automation_factor(document.automation_class)
}
//#endregion 🔖️Table

//#region 🧪️Tests
#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
//#endregion 🧪️Tests
