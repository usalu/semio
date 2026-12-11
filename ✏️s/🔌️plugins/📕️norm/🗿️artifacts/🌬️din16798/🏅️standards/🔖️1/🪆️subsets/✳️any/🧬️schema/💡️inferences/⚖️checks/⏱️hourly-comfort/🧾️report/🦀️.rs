//! 🧾️ Report the cold and warm occupied-hour excursions under NA.4.1.

use semio_s_artifact_norm_din16798_model::ZoneDocument;
use semio_s_plugin_norm_compliance::{AnnexChoice, CheckResult, CheckStatus, ClauseId};

use super::hourly_comfort::{CategoryIiTemperatureLimits, OccupiedHour, hourly_comfort};
use super::{german_category_ii_room, loc, zone_subject};

/// 🌡️ Assess the German Category II temperature limits for a documented reference year.
pub(super) fn check(zone: &ZoneDocument) -> CheckResult {
    let builder = CheckResult::assess(
        format!("din16798-1.temperature.hourly.{}", zone.id),
        "DIN EN 16798-1",
        ClauseId::new("DIN EN 16798-1:2022-03", "NA.4.1.1–3", "θRa"),
        zone_subject(zone, format!("zones[id={}].hourlyComfort", zone.id)),
        loc("Hourly room temperature", "Stündliche Raumtemperatur"),
    ).annex(AnnexChoice::De);
    let Some(evidence) = zone.hourly_comfort.as_ref() else {
        return builder.status(CheckStatus::UnverifiedBasis).explanation(loc(
            "Provide hourly indoor and outdoor temperatures and the documented occupied hours for a DWD test reference year.",
            "Stündliche Innen- und Außentemperaturen und dokumentierte Nutzungsstunden eines DWD-Testreferenzjahrs angeben.",
        )).build();
    };
    if !german_category_ii_room(zone) {
        return builder.status(CheckStatus::UnverifiedBasis).explanation(loc(
            "Confirm a covered Category II room use and activity of 1.2 met. Dwellings require documentation of the area of the entire dwelling unit.",
            "Erfasste Raumnutzung der Kategorie II und Aktivität von 1,2 met bestätigen. Bei Wohnungen ist die Fläche der gesamten Wohneinheit zu dokumentieren.",
        )).build();
    }
    if !evidence.adjustable_clothing || !(0.3..=1.0).contains(&zone.clothing_clo) {
        return builder.status(CheckStatus::UnverifiedBasis).explanation(loc(
            "The implemented limits apply to rooms with adaptable clothing at 0.3–1.0 clo.",
            "Die erfassten Grenzwerte gelten für Räume mit anpassbarer Bekleidung bei 0,3–1,0 clo.",
        )).build();
    }
    let height = evidence.reference_height_m;
    if evidence.simulation_validation.trim().is_empty()
        || evidence.test_reference_year.trim().is_empty()
        || evidence.reference_point.trim().is_empty()
        || !height.is_finite()
        || height <= 0.0
        || (evidence.temperature_stratified && (height - 0.60).abs() > 1e-12 && evidence.reference_height_justification.trim().is_empty())
        || evidence.samples.len() != 8760
    {
        return builder.status(CheckStatus::UnverifiedBasis).explanation(loc(
            "Document the validated simulation, DWD reference year, reference point and all 8,760 hours. Justify any height other than 0.60 m where the air is stratified.",
            "Validierte Simulation, DWD-Testreferenzjahr, Referenzpunkt und alle 8.760 Stunden dokumentieren. Bei Temperaturschichtung eine von 0,60 m abweichende Höhe begründen.",
        )).build();
    }
    let samples = evidence.samples.iter().map(|sample| OccupiedHour {
        outdoor_mean_c: sample.outdoor_mean_c,
        operative_c: sample.operative_c,
        occupied_fraction: sample.occupied_fraction,
    });
    let Some(outcome) = hourly_comfort(samples) else {
        return builder.status(CheckStatus::UnverifiedBasis).explanation(loc(
            "Provide valid hourly values and at least some occupied time.",
            "Gültige Stundenwerte und eine Nutzungsdauer größer null angeben.",
        )).build();
    };
    let (status, note_en, note_de) = match outcome.category_ii_temperature_limits() {
        CategoryIiTemperatureLimits::Within => (CheckStatus::Pass, "", ""),
        CategoryIiTemperatureLimits::Outside => (CheckStatus::Fail, "", ""),
        CategoryIiTemperatureLimits::DurationBoundary => (
            CheckStatus::UnverifiedBasis,
            " Confirm the interpretation at exactly 1% occupied time.",
            " Die Auslegung bei genau 1 % der Nutzungszeit bestätigen.",
        ),
    };
    let occupied = outcome.occupied_hours;
    let hours = occupied / 100.0;
    let allowance = outcome.category_ii_degree_hour_allowance();
    let cold = outcome.colder;
    let warm = outcome.warmer;
    builder.status(status).explanation(loc(
        format!("Occupied {occupied:.2} h. Cold: {:.2} h, {:.2} K·h, max {:.2} K. Warm: {:.2} h, {:.2} K·h, max {:.2} K. Each limit: {hours:.2} h and {allowance:.2} K·h, max 2 K.{note_en}", cold.hours, cold.degree_hours, cold.greatest_k, warm.hours, warm.degree_hours, warm.greatest_k),
        format!("Nutzung {occupied:.2} h. Zu kalt: {:.2} h, {:.2} K·h, max. {:.2} K. Zu warm: {:.2} h, {:.2} K·h, max. {:.2} K. Jeweilige Grenze: {hours:.2} h und {allowance:.2} K·h, max. 2 K.{note_de}", cold.hours, cold.degree_hours, cold.greatest_k, warm.hours, warm.degree_hours, warm.greatest_k),
    )).build()
}
