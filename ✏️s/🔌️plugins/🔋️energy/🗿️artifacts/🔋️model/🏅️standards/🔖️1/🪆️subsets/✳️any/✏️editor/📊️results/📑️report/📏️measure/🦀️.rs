//! 📏️ The results' figures in the chosen unit system. The ledger, the kept runs and the energy prices stay SI;
//! tables, charts and exports convert through here. Electric figures (grid, on-site generation, batteries and
//! their prices) stay in kW and kWh in IP too, as US practice does.

use super::{number, Trace};
use crate::editor_config::display_units::{Dimension, UnitSystem};
use crate::results::ledger::{Carrier, LedgerFigures, Quantity};
use semio_ui_locale::Locale;

/// 🧭️ The unit system and language one rendering of the results is written in.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Measure {
    pub system: UnitSystem,
    pub locale: Locale,
}

impl Measure {
    /// 🔢️ `si` as a number of this system; `None` is a figure without an IP counterpart.
    pub fn value(self, dimension: Option<Dimension>, si: f64) -> f64 {
        dimension.map_or(si, |dimension| self.system.convert(dimension, si))
    }

    pub fn number(self, dimension: Option<Dimension>, si: f64, decimals: usize) -> String {
        number(self.value(dimension, si), decimals, self.locale)
    }

    /// 🏷️ `name [symbol]` with the symbol of this system.
    pub fn heading(self, name: &str, dimension: Dimension) -> String {
        format!("{name} [{}]", self.system.symbol(dimension))
    }

    /// ✒️ A label that names its SI unit in brackets, renamed to this system's unit.
    pub fn relabel(self, label: &str, dimension: Option<Dimension>) -> String {
        dimension.map_or_else(|| label.to_string(), |dimension| label.replace(&format!("[{}]", dimension.unit().si), &format!("[{}]", self.system.symbol(dimension))))
    }

    /// 🔬️ The decimals of a column: cubic feet per minute need none where cubic metres per second need three.
    pub fn decimals(self, dimension: Dimension, si_decimals: usize) -> usize {
        match (self.system, dimension) {
            (UnitSystem::Ip, Dimension::AirFlow) => 0,
            _ => si_decimals,
        }
    }

    /// 💬️ A fixed figure a header or sentence quotes, such as `32 °C` or `0,2 K`, restated in this system to three
    /// significant digits.
    pub fn requote(self, text: &str, dimension: Dimension, si: f64) -> String {
        let stated = |system: UnitSystem| {
            let value = format!("{:.2e}", system.convert(dimension, si)).parse::<f64>().map_or_else(|_| si.to_string(), |value| value.to_string());
            let value = if self.locale == Locale::De { value.replace('.', ",") } else { value };
            format!("{value} {}", system.symbol(dimension))
        };
        text.replace(&stated(UnitSystem::Si), &stated(self.system))
    }

    /// 📉️ The values of a chart series.
    pub fn values(self, dimension: Option<Dimension>, si: Vec<f64>) -> Vec<f64> {
        si.into_iter().map(|value| self.value(dimension, value)).collect()
    }

    /// 📐️ Energy per floor area, `None` without floor area.
    pub fn intensity(self, energy_kwh: f64, area_m2: f64) -> Option<f64> {
        (area_m2 > 0.0).then(|| self.system.convert(Dimension::EnergyPerArea, energy_kwh / area_m2))
    }

    /// 💶️ An amount per floor area: per m² in SI, per ft² in IP.
    pub fn per_area(self, amount: f64, area_m2: f64) -> Option<f64> {
        (area_m2 > 0.0).then(|| amount / self.system.convert(Dimension::Area, area_m2))
    }
}

/// 🔥️ The quantity of a carrier's hourly power: heat and fuels convert, electricity does not.
pub fn carrier_dimension(carrier: Carrier, kilowatts: bool) -> Option<Dimension> {
    (!matches!(carrier, Carrier::Electricity | Carrier::OnSiteGeneration)).then_some(if kilowatts { Dimension::Load } else { Dimension::Capacity })
}

pub fn series_dimension(quantity: Quantity) -> Option<Dimension> {
    match quantity {
        Quantity::AirTemperature | Quantity::OperativeTemperature | Quantity::OutdoorTemperature => Some(Dimension::Temperature),
        Quantity::Heating | Quantity::Cooling | Quantity::InternalGains => Some(Dimension::Load),
        Quantity::Pmv => None,
    }
}

/// 📈️ The quantity of a trace's samples, which are in the units its SI label names.
pub fn trace_dimension(figures: &LedgerFigures, trace: Trace) -> Option<Dimension> {
    match trace {
        Trace::Carrier(carrier) => carrier_dimension(carrier, true),
        Trace::Load(_) => Some(Dimension::Load),
        Trace::Flow(_) => None,
        Trace::Series(index) => figures.series.get(index).and_then(|series| series_dimension(series.spec.quantity)),
    }
}

/// 🆚️ The quantity of each compared figure, in [`super::Comparable`] order.
pub fn compared_dimension(index: usize) -> Option<Dimension> {
    match index {
        0..=3 => Some(Dimension::Energy),
        4 => Some(Dimension::Emissions),
        5 => Some(Dimension::EnergyPerArea),
        6 | 7 => Some(Dimension::Load),
        _ => None,
    }
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
