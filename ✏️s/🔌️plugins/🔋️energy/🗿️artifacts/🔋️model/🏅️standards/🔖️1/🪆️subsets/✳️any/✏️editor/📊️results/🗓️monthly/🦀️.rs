//! 🗓️ One month of the run on the 3D surfaces: linear bands on the scale all closed months share, so
//! stepping through the months compares them.

use super::indexed::field_label;
use super::{hex_to_rgb01, ResultField, SURFACE_ENERGY_BANDS};
use crate::editor_config::display_units::{Dimension, UnitSystem};
use semio_ui_locale::Locale;

/// 🧱️ The monthly figures of one publication; `periods` are the closed months as `(year, month)`.
pub trait FaceMonthSource {
    fn periods(&self) -> &[(u16, u8)];
    fn bounds(&self, column: usize) -> [f64; 2];
    fn row_of(&self, id: u32) -> Option<usize>;
    fn kwh(&self, row: usize, month: usize) -> Option<[f64; 4]>;
}

/// 🔒️ `0` is the whole run; a period past the closed months shows the last one.
pub fn clamp_period(period: u32, closed: usize) -> u32 {
    period.min(closed as u32)
}

/// 🎚️ The linear band of a value on a `[low, high]` scale.
pub fn month_band(value: f64, [low, high]: [f64; 2]) -> usize {
    let last = SURFACE_ENERGY_BANDS.len() - 1;
    if high <= low { 0 } else { (((value - low) / (high - low) * SURFACE_ENERGY_BANDS.len() as f64) as usize).min(last) }
}

fn column(field: ResultField) -> usize {
    match field {
        ResultField::ConductionLoss => 0,
        ResultField::ConductionGain => 1,
        ResultField::SolarTransmitted => 2,
        ResultField::SolarAbsorbed => 3,
    }
}

fn month_name(month: u8, locale: Locale) -> &'static str {
    let names = match locale {
        Locale::En => ["January", "February", "March", "April", "May", "June", "July", "August", "September", "October", "November", "December"],
        Locale::De => ["Januar", "Februar", "März", "April", "Mai", "Juni", "Juli", "August", "September", "Oktober", "November", "Dezember"],
    };
    names[usize::from(month.clamp(1, 12)) - 1]
}

/// 🏷️ The name of a period; the year is added only when the run covers the same month twice.
pub fn period_label(periods: &[(u16, u8)], period: u32, locale: Locale) -> String {
    let Some(&(year, month)) = (clamp_period(period, periods.len()) as usize).checked_sub(1).and_then(|index| periods.get(index)) else {
        return match locale { Locale::En => "Whole run", Locale::De => "Gesamter Lauf" }.to_string();
    };
    if periods.iter().filter(|(_, other)| *other == month).count() > 1 { format!("{} {year}", month_name(month, locale)) } else { month_name(month, locale).to_string() }
}

/// 🎨️ The colouring of one closed month.
pub struct MonthView<'a, S: FaceMonthSource> {
    source: &'a S,
    field: ResultField,
    period: u32,
}

impl<'a, S: FaceMonthSource> MonthView<'a, S> {
    /// 🔍️ `None` for the whole run and while no month is closed.
    pub fn new(source: &'a S, period: u32, field: ResultField) -> Option<Self> {
        let period = clamp_period(period, source.periods().len());
        (period > 0).then_some(Self { source, field, period })
    }

    pub fn bounds(&self) -> (f64, f64) {
        let [low, high] = self.source.bounds(column(self.field));
        (low, high)
    }

    /// 📏️ The shared scale in the chosen unit system.
    pub fn bounds_in(&self, system: UnitSystem) -> (f64, f64) {
        let (low, high) = self.bounds();
        (system.convert(Dimension::Energy, low), system.convert(Dimension::Energy, high))
    }

    pub fn color(&self, id: u32) -> Option<[f64; 3]> {
        let value = self.source.kwh(self.source.row_of(id)?, self.period as usize - 1)?[column(self.field)];
        Some(hex_to_rgb01(SURFACE_ENERGY_BANDS[month_band(value, self.source.bounds(column(self.field)))]))
    }

    pub fn caption(&self, system: UnitSystem, locale: Locale) -> String {
        let (low, high) = self.bounds_in(system);
        let number = |value: f64| {
            let text = format!("{value:.1}");
            match locale { Locale::En => text, Locale::De => text.replace('.', ",") }
        };
        format!("{} · {} · {} – {} {}", field_label(self.field, locale), period_label(self.source.periods(), self.period, locale), number(low), number(high), system.symbol(Dimension::Energy))
    }
}

#[path = "📡️published/🦀️.rs"]
pub mod published;

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
