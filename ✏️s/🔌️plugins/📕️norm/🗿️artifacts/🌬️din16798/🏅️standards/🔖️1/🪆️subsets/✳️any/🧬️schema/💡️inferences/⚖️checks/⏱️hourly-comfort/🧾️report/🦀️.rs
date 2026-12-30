//! 🧾️ Report the cold and warm occupied-hour excursions under NA.4.1.

use semio_s_artifact_norm_din16798_model::ZoneDocument;
use semio_s_plugin_norm_compliance::{AnnexChoice, CheckResult, CheckStatus, ClauseId, record_ndp_reads};

use super::hourly_comfort::{CategoryIiTemperatureLimits, HourlyRule, OccupiedHour, hourly_comfort};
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
    let (rule, reads) = record_ndp_reads(HourlyRule::read);
    let Some(outcome) = hourly_comfort(&rule, samples) else {
        return builder.status(CheckStatus::UnverifiedBasis).explanation(loc(
            "Provide valid hourly values and at least some occupied time.",
            "Gültige Stundenwerte und eine Nutzungsdauer größer null angeben.",
        )).build();
    };
    let (status, note_en, note_de) = match outcome.category_ii_temperature_limits(&rule) {
        CategoryIiTemperatureLimits::Within => (CheckStatus::Pass, String::new(), String::new()),
        CategoryIiTemperatureLimits::Outside => (CheckStatus::Fail, String::new(), String::new()),
        CategoryIiTemperatureLimits::DurationBoundary => (
            CheckStatus::UnverifiedBasis,
            format!(" Confirm the interpretation at exactly {}% occupied time.", rule.exceedance_share_percent),
            format!(" Die Auslegung bei genau {} % der Nutzungszeit bestätigen.", semio_s_plugin_norm_compliance::german_number(rule.exceedance_share_percent)),
        ),
    };
    let occupied = outcome.occupied_hours;
    let hours = rule.allowed_hours(occupied);
    let allowance = rule.allowed_degree_hours(occupied);
    let departure = rule.departure_max_k;
    let cold = outcome.colder;
    let warm = outcome.warmer;
    builder.status(status).explanation(loc(
        format!("Occupied {occupied:.2} h. Cold: {:.2} h, {:.2} K·h, max {:.2} K. Warm: {:.2} h, {:.2} K·h, max {:.2} K. Each limit: {hours:.2} h and {allowance:.2} K·h, max {departure} K.{note_en}", cold.hours, cold.degree_hours, cold.greatest_k, warm.hours, warm.degree_hours, warm.greatest_k),
        format!("Nutzung {} h. Zu kalt: {} h, {} K·h, max. {} K. Zu warm: {} h, {} K·h, max. {} K. Jeweilige Grenze: {} h und {} K·h, max. {} K.{note_de}", semio_s_plugin_norm_compliance::german_number(format_args!("{occupied:.2}")), semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", cold.hours)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", cold.degree_hours)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", cold.greatest_k)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", warm.hours)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", warm.degree_hours)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", warm.greatest_k)), semio_s_plugin_norm_compliance::german_number(format_args!("{hours:.2}")), semio_s_plugin_norm_compliance::german_number(format_args!("{allowance:.2}")), semio_s_plugin_norm_compliance::german_number(departure)),
    )).build().citing(&reads)
}
