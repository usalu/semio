//! 🪧️ The sizing results: per zone the estimated design loads and supply flows beside the peaks the run
//! reached and when, with the design conditions and the limits of the estimate as notes.
//!
//! 🔗️ A design load has no time of its own: the design days are not simulated.

use super::{month_name, number, say, table, time_label, Table};
use crate::results::ledger::{DesignCondition, LedgerFigures, Peak, SizedLoad, SIZING_TEXTS};
use semio_ui_locale::Locale;

fn sizing_text(key: &str, locale: Locale) -> &'static str {
    SIZING_TEXTS.iter().find(|(candidate, _, _)| *candidate == key).map_or("", |(_, en, de)| say(locale, en, de))
}

fn condition_text(condition: &DesignCondition, locale: Locale) -> String {
    format!("{}, {} {}, {} °C", condition.name, condition.day, month_name(condition.month, locale), number(condition.dry_bulb_max_c, 1, locale))
}

fn cells(figures: &LedgerFigures, sized: Option<SizedLoad>, peak: Peak, locale: Locale) -> [String; 4] {
    let dash = || "–".to_string();
    let reached = peak.watts > 0.0;
    [
        sized.map_or_else(dash, |sized| number(sized.load_w, 0, locale)),
        sized.map_or_else(dash, |sized| number(sized.flow_m3_s, 3, locale)),
        if reached { number(peak.watts, 0, locale) } else { dash() },
        if reached { time_label(figures, peak.hour, locale) } else { dash() },
    ]
}

/// 📐️ One row per zone: heating then cooling, each as design load, supply flow, simulated peak and its time.
pub fn sizing_table(figures: &LedgerFigures, locale: Locale) -> Table {
    let columns = [
        say(locale, "Zone", "Zone"),
        sizing_text("sizing-heating-load", locale),
        sizing_text("sizing-heating-flow", locale),
        say(locale, "Simulated heating peak [W]", "Simulierte Heizlastspitze [W]"),
        say(locale, "Time of heating peak", "Zeitpunkt der Heizlastspitze"),
        sizing_text("sizing-cooling-load", locale),
        sizing_text("sizing-cooling-flow", locale),
        say(locale, "Simulated cooling peak [W]", "Simulierte Kühllastspitze [W]"),
        say(locale, "Time of cooling peak", "Zeitpunkt der Kühllastspitze"),
    ];
    let mut out = table(sizing_text("sizing-title", locale), columns.map(str::to_string).to_vec());
    for zone in &figures.zones {
        let mut row = vec![zone.spec.name.clone()];
        row.extend(cells(figures, zone.sizing.map(|sizing| sizing.heating), zone.heating_peak, locale));
        row.extend(cells(figures, zone.sizing.map(|sizing| sizing.cooling), zone.cooling_peak, locale));
        out.rows.push(row);
    }
    out
}

/// 🗒️ What a reader must know about [`sizing_table`]; only the reason when the run published no sizing.
pub fn sizing_notes(figures: &LedgerFigures, locale: Locale) -> Vec<String> {
    let Some(basis) = &figures.sizing_basis else {
        return vec![say(locale, "This run published no sizing.", "Dieser Lauf hat keine Auslegung veröffentlicht.").to_string()];
    };
    let mut notes = vec![sizing_text("sizing-estimate", locale).to_string()];
    if basis.default_conditions {
        notes.push(format!("{} {}", sizing_text("sizing-default-conditions", locale), say(locale, "Default sizing settings were used.", "Es wurden die Standard-Auslegungseinstellungen verwendet.")));
    }
    notes.push(format!("{}: {}", say(locale, "Heating design condition", "Auslegungsbedingung Heizen"), condition_text(&basis.heating, locale)));
    notes.push(format!("{}: {}", say(locale, "Cooling design condition", "Auslegungsbedingung Kühlen"), condition_text(&basis.cooling, locale)));
    notes.push(format!("{}: {} · {}: {}", say(locale, "Sizing factor", "Auslegungsfaktor"), number(basis.sizing_factor, 2, locale), say(locale, "Safety factor", "Sicherheitsfaktor"), number(basis.safety_factor, 2, locale)));
    notes.push(say(locale, "A design load has no time. The times belong to the peaks the simulation reached (hourly means).", "Eine Auslegungslast hat keinen Zeitpunkt. Die Zeitpunkte gehören zu den in der Simulation erreichten Spitzen (Stundenmittel).").to_string());
    notes.push(say(locale, "All values are for one zone, its multiplier not applied.", "Alle Werte gelten für eine Zone, ohne ihren Multiplikator.").to_string());
    notes
}

/// 📚️ The sizing table and its notes as the written exports carry them; nothing without published sizing.
pub fn sizing_tables(figures: &LedgerFigures, locale: Locale) -> Vec<Table> {
    if figures.sizing_basis.is_none() {
        return Vec::new();
    }
    let mut notes = table(say(locale, "Notes on zone sizing", "Hinweise zur Zonenauslegung"), vec![say(locale, "Note", "Hinweis").to_string()]);
    notes.rows = sizing_notes(figures, locale).into_iter().map(|note| vec![note]).collect();
    vec![sizing_table(figures, locale), notes]
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
