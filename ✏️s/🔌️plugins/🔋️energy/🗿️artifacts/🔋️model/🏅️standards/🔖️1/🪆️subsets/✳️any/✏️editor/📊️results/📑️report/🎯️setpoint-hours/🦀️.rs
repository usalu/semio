//! 🛋️ Comfort hours per zone, with the hours outside the setpoint band beside the hours of load that was not
//! delivered, and the sentences that tell the two apart.

use super::{say, table, Measure, Table};
use crate::editor_config::display_units::Dimension;
use crate::results::ledger::{LedgerFigures, SETPOINT_TEXTS, SETPOINT_TOLERANCE_K};
use semio_ui_locale::Locale;

fn setpoint_text(key: &str, locale: Locale) -> &'static str {
    SETPOINT_TEXTS.iter().find(|(candidate, _, _)| *candidate == key).map_or("", |(_, en, de)| say(locale, en, de))
}

fn heating_undelivered(locale: Locale) -> &'static str {
    say(locale, "Heating load not delivered [h]", "Heizlast nicht geliefert [h]")
}

fn cooling_undelivered(locale: Locale) -> &'static str {
    say(locale, "Cooling load not delivered [h]", "Kühllast nicht geliefert [h]")
}

/// 😌️ Comfort, setpoint and undelivered-load hours per zone. Comfort is a PMV within ±0.5 for a winter or a
/// summer occupant.
pub fn comfort_table(figures: &LedgerFigures, measure: Measure) -> Table {
    let locale = measure.locale;
    let columns = [
        say(locale, "Zone", "Zone"),
        say(locale, "Comfortable [h]", "Behaglich [h]"),
        say(locale, "Too warm [h]", "Zu warm [h]"),
        say(locale, "Too cold [h]", "Zu kalt [h]"),
        setpoint_text("setpoint-below-heating", locale),
        heating_undelivered(locale),
        setpoint_text("setpoint-above-cooling", locale),
        cooling_undelivered(locale),
        &measure.requote(say(locale, "Above 32 °C [h]", "Über 32 °C [h]"), Dimension::Temperature, 32.0),
        &measure.requote(say(locale, "Below 10 °C [h]", "Unter 10 °C [h]"), Dimension::Temperature, 10.0),
        &measure.relabel(say(locale, "Minimum [°C]", "Minimum [°C]"), Some(Dimension::Temperature)),
        &measure.relabel(say(locale, "Maximum [°C]", "Maximum [°C]"), Some(Dimension::Temperature)),
    ];
    let mut out = table(say(locale, "Comfort, setpoint and undelivered-load hours (all run hours)", "Behaglichkeit, Sollwertstunden und nicht gelieferte Last (alle Laufstunden)"), columns.map(str::to_string).to_vec());
    for zone in &figures.zones {
        let hours = [zone.comfort_hours, zone.warm_hours, zone.cold_hours, zone.below_heating_setpoint_hours, zone.unmet_heating_hours, zone.above_cooling_setpoint_hours, zone.unmet_cooling_hours, zone.hours_above_32c, zone.hours_below_10c];
        let mut row = vec![zone.spec.name.clone()];
        row.extend(hours.map(|hours| hours.to_string()));
        row.extend([zone.minimum_temperature_c, zone.maximum_temperature_c].map(|value| measure.number(Some(Dimension::Temperature), value, 1)));
        out.rows.push(row);
    }
    out
}

/// 💬️ The difference between a missed setpoint and an undelivered load.
pub fn comfort_notes(measure: Measure) -> Vec<String> {
    let locale = measure.locale;
    vec![
        format!("{} / {}: {}", setpoint_text("setpoint-below-heating", locale), setpoint_text("setpoint-above-cooling", locale), measure.requote(setpoint_text("setpoint-rule", locale), Dimension::TemperatureDifference, SETPOINT_TOLERANCE_K)),
        format!("{} / {}: {}", heating_undelivered(locale), cooling_undelivered(locale), measure.requote(say(locale, "Hours in which the system could not deliver more than 1 W of the load asked of it, for example at its capacity limit.", "Stunden, in denen das System mehr als 1 W der angeforderten Last nicht liefern konnte, etwa an seiner Leistungsgrenze."), Dimension::Capacity, 1.0)),
        say(locale, "The two differ: a room can miss its setpoint although all load asked for was delivered, and load can stay undelivered while the temperature is still within the band.", "Beides ist verschieden: Ein Raum kann den Sollwert verfehlen, obwohl die angeforderte Last vollständig geliefert wurde, und Last kann ungeliefert bleiben, während die Temperatur noch im Band liegt.").to_string(),
    ]
}

/// 🧷️ [`comfort_notes`] as the written exports carry them.
pub fn comfort_notes_table(measure: Measure) -> Table {
    let locale = measure.locale;
    let mut out = table(say(locale, "Notes on setpoint and undelivered-load hours", "Hinweise zu Sollwertstunden und nicht gelieferter Last"), vec![say(locale, "Note", "Hinweis").to_string()]);
    out.rows = comfort_notes(measure).into_iter().map(|note| vec![note]).collect();
    out
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
