//! 🧾️ Report Table NA.4 temperature differences, surface temperature and radiant asymmetry.

use semio_s_artifact_norm_din16798_model::ZoneDocument;
use semio_s_plugin_norm_compliance::{AnnexChoice, CheckResult, CheckStatus, ClauseId, record_ndp_reads};

use super::local_comfort::{LocalComfortOutcome, german_local_comfort_design};
use super::{ComfortCategory, ComfortModel, german_category_ii_room, loc, zone_subject};

/// 🌡️ Assess each local criterion independently from evidence from the occupied zone.
pub(super) fn extend(zone: &ZoneDocument, out: &mut Vec<CheckResult>) {
    let (limits, reads) = record_ndp_reads(|| german_local_comfort_design(ComfortCategory::II));
    let limits = limits.expect("Table NA.4 Category II");
    let cited = |criterion: &str| reads.iter().copied().filter(|id| id.contains(criterion) && !id.ends_with("-discomfort")).collect::<Vec<_>>();
    let suitable = german_category_ii_room(zone)
        && ComfortModel::parse(&zone.comfort_model).is_fixed_hvac();
    let evidence = zone.local_thermal_comfort.as_ref().filter(|e| suitable && !e.occupied_zone_basis.trim().is_empty());
    let head = evidence.and_then(|e| e.head_air_temperature_c);
    let ankle = evidence.and_then(|e| e.ankle_air_temperature_c);
    let floor = evidence.and_then(|e| e.floor_surface_temperature_c);
    let radiant = evidence.map_or([None; 4], |e| [
        e.warm_ceiling_asymmetry_k, e.cool_wall_asymmetry_k, e.cool_ceiling_asymmetry_k, e.warm_wall_asymmetry_k,
    ]);
    let design = |id, field, en, de| CheckResult::assess(
        format!("din16798-1.local-comfort.{id}.{}", zone.id), "DIN EN 16798-1",
        ClauseId::new("DIN EN 16798-1:2022-03", "Table NA.4", "Category II"),
        zone_subject(zone, format!("zones[id={}].localThermalComfort.{field}", zone.id)),
        loc(en, de),
    ).annex(AnnexChoice::De);
    let explanations = |outcome, en: String, de: String| match outcome {
        LocalComfortOutcome::Within => (CheckStatus::Pass, loc(en, de)),
        LocalComfortOutcome::Outside => (CheckStatus::Fail, loc(en, de)),
        LocalComfortOutcome::Unverified if !suitable => (CheckStatus::UnverifiedBasis, loc(
            "Confirm a covered Category II room use, mechanical heating or cooling and low activity at 1.2 met.",
            "Erfasste Raumnutzung der Kategorie II, maschinelle Heizung oder Kühlung und geringe Aktivität von 1,2 met bestätigen.",
        )),
        LocalComfortOutcome::Unverified => (CheckStatus::UnverifiedBasis, loc(
            "Document the basis and a valid value for this criterion in the occupied zone.",
            "Grundlage und gültigen Wert für dieses Kriterium in der Aufenthaltszone dokumentieren.",
        )),
    };
    let vertical = head.zip(ankle).map_or(0.0, |(head, ankle)| head - ankle);
    let vertical_limit = limits.vertical_difference_limit_k;
    let (status, explanation) = explanations(
        limits.vertical(head, ankle),
        format!("Head-to-ankle increase at 1.1 and 0.1 m is {vertical} K. Maximum {vertical_limit} K."),
        format!("Temperaturzunahme zwischen 0,1 m und 1,1 m Höhe beträgt {} K. Höchstens {} K.", semio_s_plugin_norm_compliance::german_number(vertical), semio_s_plugin_norm_compliance::german_number(vertical_limit)),
    );
    out.push(design("vertical", "headAirTemperatureC", "Head–ankle air-temperature difference", "Lufttemperaturdifferenz Kopf–Fußgelenk").status(status).explanation(explanation).build().citing(&cited(".vertical-")));

    let [minimum, maximum] = limits.floor_range_c;
    let temperature = floor.unwrap_or_default();
    let (status, explanation) = explanations(
        limits.floor(floor),
        format!("Floor surface is {temperature} °C. Range {minimum}–{maximum} °C."),
        format!("Fußbodenoberfläche hat {} °C. Bereich {}–{} °C.", semio_s_plugin_norm_compliance::german_number(temperature), semio_s_plugin_norm_compliance::german_number(minimum), semio_s_plugin_norm_compliance::german_number(maximum)),
    );
    out.push(design("floor", "floorSurfaceTemperatureC", "Floor surface temperature", "Fußbodenoberflächentemperatur").status(status).explanation(explanation).build().citing(&cited(".floor-")));

    let names = [
        ("warm-ceiling", "warmCeilingAsymmetryK", "Warm ceiling radiant asymmetry", "Strahlungsasymmetrie bei warmer Decke"),
        ("cool-wall", "coolWallAsymmetryK", "Cool wall radiant asymmetry", "Strahlungsasymmetrie bei kühler Wand"),
        ("cool-ceiling", "coolCeilingAsymmetryK", "Cool ceiling radiant asymmetry", "Strahlungsasymmetrie bei kühler Decke"),
        ("warm-wall", "warmWallAsymmetryK", "Warm wall radiant asymmetry", "Strahlungsasymmetrie bei warmer Wand"),
    ];
    for (((id, field, en, de), value), (outcome, limit)) in names.into_iter()
        .zip(radiant).zip(limits.radiant(radiant).into_iter().zip(limits.radiant_limits_k))
    {
        let value = value.unwrap_or_default();
        let (status, explanation) = explanations(
            outcome,
            format!("Radiant temperature asymmetry {value} K. Required below {limit} K."),
            format!("Asymmetrie der Strahlungstemperatur {} K. Muss unter {} K liegen.", semio_s_plugin_norm_compliance::german_number(value), semio_s_plugin_norm_compliance::german_number(limit)),
        );
        out.push(design(id, field, en, de).status(status).explanation(explanation).build().citing(&cited(&format!(".radiant-{id}-"))));
    }
}
