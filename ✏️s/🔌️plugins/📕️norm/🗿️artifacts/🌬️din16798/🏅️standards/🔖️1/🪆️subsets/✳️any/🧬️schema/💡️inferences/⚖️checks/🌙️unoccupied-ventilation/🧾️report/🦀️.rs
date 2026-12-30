//! 🧾️ Report the documented unoccupied ventilation regime without substituting the occupied airflow.

use semio_s_artifact_norm_din16798_model::{UnoccupiedVentilationOperation as Operation, ZoneDocument};
use semio_s_plugin_norm_compliance::{AnnexChoice, CheckResult, CheckStatus, ClauseId, OccupancyType, Quantity, QuantityKind, Remedy, ndp_is_verified_for, ndp_number_opt, record_ndp_reads};
use super::unoccupied_ventilation::{AirflowAssessment, AirflowEvidence, assess_unoccupied_airflow, purge_window_h};
use super::{hourly, loc, zone_subject};

/// 🔖️ Registry rows bounding the design rate of an unoccupied dwelling, EN 16798-1 Annex B.
const DWELLING_RATE_NDPS: [&str; 2] = ["ndp.en16798-1.unoccupied.residential-min", "ndp.en16798-1.unoccupied.residential-max"];

fn dwelling_design_rate(annex: AnnexChoice, recorded_l_s_m2: f64) -> Option<f64> {
    let [low, high] = DWELLING_RATE_NDPS.map(|id| ndp_number_opt(id, annex));
    (low?..=high?).contains(&recorded_l_s_m2).then_some(recorded_l_s_m2)
}

/// 🌬️ Connects the ventilation evidence to the full and incremental zone assessment.
pub(super) fn check(zone: &ZoneDocument, usage: OccupancyType, annex: AnnexChoice) -> Option<CheckResult> {
    let recorded = zone.unoccupied_ventilation.as_ref();
    let residential = recorded.map_or(usage == OccupancyType::Residential, |record| matches!(record.operation, Operation::ResidentialReduced | Operation::ResidentialShutdown));
    let clause = if residential { "B.3.2.5" } else { "B.3.1.5" };
    let target = format!("zones[id={}].unoccupiedVentilation", zone.id);
    let builder = CheckResult::assess(
        format!("din16798-1.vent.unoccupied.{}", zone.id), "DIN EN 16798-1",
        ClauseId::new("EN 16798-1:2019", "Annex B", clause),
        zone_subject(zone, target.clone()),
        if recorded.is_some() && annex != AnnexChoice::En {
            loc("Ventilation outside occupancy in m³/h", "Lüftung bei Nichtbelegung in m³/h")
        } else {
            loc("Ventilation outside occupancy", "Lüftung bei Nichtbelegung")
        },
    ).annex(annex);
    let Some(record) = recorded else {
        return Some(builder.evidence_only(CheckStatus::UnverifiedBasis).explanation(loc(
            "No operating regime outside occupancy is recorded, so its outdoor air is not assessed.",
            "Es ist keine Betriebsweise bei Nichtbelegung erfasst; deren Außenluft ist nicht bewertet.",
        )).remedy(Remedy::advisory(zone_subject(zone, target), loc(
            "Record the operating regime outside occupancy and its outdoor air.",
            "Betriebsweise bei Nichtbelegung und zugehörige Außenluft erfassen.",
        ))).build());
    };
    if annex != AnnexChoice::En {
        return Some(builder.informative(hourly(record.outdoor_air_m3_h)).status(CheckStatus::UnverifiedBasis).explanation(loc(
            "Verify the applicable national basis for the unoccupied regime.",
            "Geltende nationale Grundlage für den Betrieb bei Nichtbelegung prüfen.",
        )).build());
    }
    if residential != matches!(usage, OccupancyType::Residential) {
        return Some(builder.status(CheckStatus::UnverifiedBasis).explanation(loc(
            "Confirm the use and assessment scope of the documented operating regime.",
            "Nutzung und Bewertungsbereich der dokumentierten Betriebsweise bestätigen.",
        )).build());
    }
    let evidence = match record.operation {
        Operation::NonResidentialPurge => AirflowEvidence::NonResidentialPurge {
            zone_volume_m3: record.zone_volume_m3,
            minutes_before_occupancy: record.minutes_before_occupancy,
        },
        Operation::NonResidentialReduced => AirflowEvidence::NonResidentialSetback {
            room_area_m2: record.assessed_area_m2,
        },
        Operation::ResidentialReduced | Operation::ResidentialShutdown => AirflowEvidence::ResidentialSetback {
            dwelling_area_m2: record.assessed_area_m2,
            basis_l_s_m2: dwelling_design_rate(annex, record.residential_design_rate_l_per_s_m2),
        },
    };
    let supplied = record.outdoor_air_m3_h;
    let (assessment, reads) = record_ndp_reads(|| assess_unoccupied_airflow(true, evidence, supplied));
    let cited = if residential { DWELLING_RATE_NDPS.to_vec() } else if assessment == AirflowAssessment::MissingPurge { vec!["ndp.en16798-1.unoccupied.purge-window"] } else { reads };
    let basis_verified = cited.iter().all(|id| ndp_is_verified_for(id, annex));
    let builder = match assessment {
        AirflowAssessment::Checked { required_m3_h, meets } => {
            let (basis_en, basis_de) = if basis_verified {
                ("", "")
            } else if !residential {
                (" Unverified basis: the airflow per floor area and the purge window await a check against EN 16798-1 Annex B.", " Ungeprüfte Grundlage: der flächenbezogene Volumenstrom und das Zeitfenster für die Spülung sind noch gegen EN 16798-1 Anhang B zu prüfen.")
            } else {
                (" Unverified basis: the design rate awaits a check against EN 16798-1 Annex B.", " Ungeprüfte Grundlage: der Auslegungswert ist noch gegen EN 16798-1 Anhang B zu prüfen.")
            };
            let builder = if meets { builder } else {
                builder.remedy(Remedy::at_least(zone_subject(zone, format!("{target}.outdoorAirM3H")), hourly(supplied), hourly(required_m3_h), loc(
                    format!("Raise the outdoor air outside occupancy to at least {required_m3_h:.1} m³/h."),
                    format!("Außenluft bei Nichtbelegung auf mindestens {} m³/h erhöhen.", semio_s_plugin_norm_compliance::german_number(format_args!("{required_m3_h:.1}"))),
                )))
            };
            builder.minimum(Quantity::new(QuantityKind::Dimensionless, supplied / required_m3_h), Quantity::new(QuantityKind::Dimensionless, 1.0))
            .status(match (basis_verified, meets) {
                (_, false) => CheckStatus::Fail,
                (true, true) => CheckStatus::Pass,
                (false, true) => CheckStatus::UnverifiedBasis,
            })
            .explanation(loc(
                format!("Documented total outdoor airflow {supplied:.1} m³/h. Annex B design airflow {required_m3_h:.1} m³/h.{basis_en}"),
                format!("Dokumentierter gesamter Außenluftvolumenstrom {} m³/h. Auslegungsvolumenstrom nach Anhang B {} m³/h.{basis_de}", semio_s_plugin_norm_compliance::german_number(format_args!("{supplied:.1}")), semio_s_plugin_norm_compliance::german_number(format_args!("{required_m3_h:.1}"))),
            ))
        }
        AirflowAssessment::MissingPurge => builder.status(CheckStatus::Fail).explanation(loc(
            format!("Provide one zone air volume within the {:.0} hours before occupancy.", purge_window_h()),
            format!("In den {:.0} Stunden vor Belegung einmal das Zonenluftvolumen zuführen.", purge_window_h()),
        )).remedy(Remedy::advisory(zone_subject(zone, format!("{target}.minutesBeforeOccupancy")), loc(
            "Start the purge before occupancy and record its duration.",
            "Spülung vor der Belegung beginnen und deren Dauer erfassen.",
        ))),
        AirflowAssessment::Unverified => builder.status(CheckStatus::UnverifiedBasis).explanation(loc(
            "Document the operating regime, assessment scope and delivered outdoor air. For a residential setback, confirm the applicable design rate.",
            "Betriebsweise, Bewertungsbereich und zugeführte Außenluft dokumentieren. Für abgesenkte Wohnungslüftung den geltenden Auslegungswert bestätigen.",
        )),
    };
    Some(builder.build().citing(&cited))
}
