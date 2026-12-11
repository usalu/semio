//! 🧾️ EN 16798-17 inspection records in the ventilation system report.

use semio_s_artifact_norm_din16798_model::VentSystemDocument;
use semio_s_plugin_norm_compliance::{AnnexChoice, CheckResult, CheckStatus, ClauseId};

use super::part_17_inspection::{InspectionDocumentation, inspection_evidence_coverage};
use super::{loc, vent_subject};

enum RecordedMeasurement {
    Absent,
    Incomplete,
    Documented(f64),
}

fn recorded_measurement(value: Option<f64>, reference: &str) -> RecordedMeasurement {
    let cited = !reference.trim().is_empty();
    match value {
        None if !cited => RecordedMeasurement::Absent,
        Some(value) if value.is_finite() && value >= 0.0 && cited => RecordedMeasurement::Documented(value),
        _ => RecordedMeasurement::Incomplete,
    }
}

fn operating_periods_complete(building: &str, controls: &str, comparison: &str) -> bool {
    [building, controls, comparison].iter().all(|text| !text.trim().is_empty())
}

fn filter_findings_complete(findings: &str, survey: &str) -> bool {
    !findings.trim().is_empty() && !survey.trim().is_empty()
}

/// 📚️ Assess the documentary minimum and pre-inspection record separately from inspection age.
pub(super) fn extend(vent: &VentSystemDocument, annex: AnnexChoice, out: &mut Vec<CheckResult>) {
    let coverage = vent.inspection_evidence.as_ref().map(|record| inspection_evidence_coverage(InspectionDocumentation {
        originals: &record.original_documents,
        original_basis: &record.original_documents_basis,
        alterations: &record.subsequent_alterations,
        alteration_basis: &record.subsequent_alterations_basis,
        design: &record.design_documentation,
        characteristics: &record.system_characteristics,
        maintenance: &record.operations_and_maintenance,
        visual_survey: &record.visual_survey,
        report: &record.inspection_report,
        recommendations: &record.recommendations,
    })).unwrap_or_default();
    let edition = match annex {
        AnnexChoice::En => "EN 16798-17:2017",
        AnnexChoice::De => "DIN EN 16798-17:2019-09",
    };
    let subject = vent_subject(vent, format!("ventSystems[id={}].inspectionEvidence", vent.id));
    let check = |key, clause, label, complete| CheckResult::assess(
        format!("din16798-17.{key}.{}", vent.id),
        edition,
        ClauseId::new(edition, clause, "inspection"),
        subject.clone(),
        label,
    ).annex(annex).status(if complete { CheckStatus::Info } else { CheckStatus::UnverifiedBasis });
    out.push(check("pre-inspection-documents", "§5.3.1", loc("Pre-inspection documentation", "Unterlagen für die Vorprüfung"), coverage.pre_inspection)
        .explanation(if coverage.pre_inspection {
            loc("Records cover available original and alteration documents, design, system characteristics, operation and maintenance, and the survey.", "Die Einträge erfassen verfügbare Ursprungs- und Änderungsunterlagen, Planung, Systemeigenschaften, Betrieb und Instandhaltung sowie die Bestandsaufnahme.")
        } else {
            loc("Record the search and review of original and alteration documents, plus design, system characteristics, operation and maintenance, and the survey.", "Suche und Auswertung der Ursprungs- und Änderungsunterlagen sowie Planung, Systemeigenschaften, Betrieb und Instandhaltung und die Bestandsaufnahme dokumentieren.")
        }).build());
    out.push(check("inspection-evidence", "§3.2", loc("Minimum inspection evidence", "Mindestnachweise der Inspektion"), coverage.minimum_inspection)
        .explanation(if coverage.minimum_inspection {
            loc("The record identifies document collection, an on-site visual survey, and an inspection report with recommendations.", "Die Einträge weisen die Unterlagenerhebung, die Sichtprüfung vor Ort und einen Inspektionsbericht mit Empfehlungen aus.")
        } else {
            loc("Record the document collection, an on-site visual survey, and the inspection report and its recommendations.", "Unterlagenerhebung, Sichtprüfung vor Ort sowie den Inspektionsbericht und seine Empfehlungen dokumentieren.")
        }).build());
    if matches!(vent.system_type.as_str(), "central_mech" | "decentral_mech") {
        let periods = vent.inspection_evidence.as_ref().map(|record| (record.building_use_periods.as_str(), record.control_operating_periods.as_str(), record.operating_period_comparison.as_str())).unwrap_or(("", "", ""));
        let complete = operating_periods_complete(periods.0, periods.1, periods.2);
        out.push(check("operating-period-comparison", "§6.4.2.8", loc("Control settings and building use", "Regelung und Gebäudenutzung"), complete)
            .explanation(if complete {
                loc(
                    format!("Building use: {}. Control settings: {}. Inspector comparison: {}", periods.0.trim(), periods.1.trim(), periods.2.trim()),
                    format!("Gebäudenutzung: {}. Regelung: {}. Vergleich der Inspektion: {}", periods.0.trim(), periods.1.trim(), periods.2.trim()),
                )
            } else {
                loc("Record building use periods and their source, control operating periods and their source, and the inspector's comparison.", "Gebäudenutzungszeiten und ihre Quelle, Betriebszeiten der Regelung und ihre Quelle sowie den Vergleich der Inspektion erfassen.")
            }).build());
    }
    let record = vent.inspection_evidence.as_ref();
    if matches!(vent.system_type.as_str(), "central_mech" | "decentral_mech") {
        let findings = record.and_then(|record| record.filter_findings.as_deref()).unwrap_or("");
        let survey = record.map(|record| record.visual_survey.as_str()).unwrap_or("");
        let complete = filter_findings_complete(findings, survey);
        let filter = CheckResult::assess(format!("din16798-17.filter-findings.{}", vent.id), edition, ClauseId::new(edition, "§6.4.2", "filter inspection"), vent_subject(vent, format!("ventSystems[id={}].inspectionEvidence.filterFindings", vent.id)), loc("Inspected air-filter findings", "Feststellungen zur Luftfilterinspektion")).annex(annex);
        out.push(if complete {
            filter.status(CheckStatus::Info).explanation(loc(format!("Filter findings: {}. Visual survey reference: {}. No filter performance or replacement limit is assessed.", findings.trim(), survey.trim()), format!("Filterfeststellungen: {}. Sichtprüfungsnachweis: {}. Filterleistung oder Austauschgrenze werden nicht bewertet.", findings.trim(), survey.trim())))
        } else {
            filter.status(CheckStatus::UnverifiedBasis).explanation(loc("Record the filter findings, including missing, blocked or damaged elements where present, and cite the visual survey.", "Filterfeststellungen einschließlich gegebenenfalls fehlender, blockierter oder beschädigter Elemente sowie den Sichtprüfungsnachweis erfassen."))
        }.build());
        let reference = record.and_then(|record| record.fan_power_reference.as_deref()).unwrap_or("");
        let power = record.and_then(|record| record.fan_power_kw);
        let (status, explanation) = match recorded_measurement(power, reference) {
            RecordedMeasurement::Documented(value) => (CheckStatus::Info, loc(format!("Recorded fan electrical power {value} kW. Reference {}. No efficiency limit is assessed.", reference.trim()), format!("Erfasste elektrische Ventilatorleistung {} kW. Nachweis {}. Ein Effizienzgrenzwert wird nicht bewertet.", value.to_string().replace('.', ","), reference.trim()))),
            _ => (CheckStatus::UnverifiedBasis, loc("Record the inspected fan electrical power in kW and its measurement or calculation reference.", "Die bei der Inspektion erfasste elektrische Ventilatorleistung in kW und ihren Mess- oder Berechnungsnachweis angeben.")),
        };
        let row_subject = vent_subject(vent, format!("ventSystems[id={}].inspectionEvidence.fanPowerKw", vent.id));
        out.push(CheckResult::assess(format!("din16798-17.recorded-fan-power.{}", vent.id), edition, ClauseId::new(edition, "§6.2, §6.4.2.3", "report evidence"), row_subject, loc("Recorded fan electrical power", "Erfasste elektrische Ventilatorleistung")).annex(annex).status(status).explanation(explanation).build());
    }

    let Some(record) = record else { return; };
    for (key, field, en, de, flow, reference) in [
        ("supply", "supplyAirflowM3H", "Recorded AHU supply airflow", "Erfasster RLT-Zuluftvolumenstrom", record.supply_airflow_m3_h, record.supply_airflow_reference.as_str()),
        ("extract", "extractAirflowM3H", "Recorded AHU extract airflow", "Erfasster RLT-Abluftvolumenstrom", record.extract_airflow_m3_h, record.extract_airflow_reference.as_str()),
    ] {
        let (status, explanation) = match recorded_measurement(flow, reference) {
            RecordedMeasurement::Absent => continue,
            RecordedMeasurement::Incomplete => (CheckStatus::UnverifiedBasis, loc(
                "Record the total airflow in m³/h and cite its measurement or calculation.",
                "Gesamtvolumenstrom in m³/h und den zugehörigen Mess- oder Berechnungsnachweis erfassen.",
            )),
            RecordedMeasurement::Documented(value) => (CheckStatus::Info, loc(
                &format!("Total airflow {value} m³/h. Reference {}", reference.trim()),
                &format!("Gesamtvolumenstrom {} m³/h. Nachweis {}", value.to_string().replace('.', ","), reference.trim()),
            )),
        };
        let row_subject = vent_subject(vent, format!("ventSystems[id={}].inspectionEvidence.{field}", vent.id));
        out.push(CheckResult::assess(
            format!("din16798-17.recorded-airflow.{key}.{}", vent.id),
            edition,
            ClauseId::new(edition, "§6.2, §6.4.2.3", "report evidence"),
            row_subject,
            loc(en, de),
        ).annex(annex).status(status).explanation(explanation).build());
    }

}

#[cfg(test)]
mod tests {
    use super::{RecordedMeasurement, recorded_measurement, operating_periods_complete, filter_findings_complete};

    #[test]
    fn filter_findings_match_shared_vectors() {
        for line in include_str!("filter-findings.tsv").lines().skip(1) {
            let c: Vec<_> = line.split('\t').collect();
            assert_eq!(if filter_findings_complete(c[1], c[2]) { "info" } else { "unverified" }, c[3], "{}", c[0]);
        }
    }

    #[test]
    fn recorded_fan_power_matches_shared_vectors() {
        for line in include_str!("fan-power.tsv").lines().skip(1) {
            let c: Vec<_> = line.split('\t').collect();
            let status = match recorded_measurement(c[1].parse().ok(), c[2]) { RecordedMeasurement::Documented(_) => "info", _ => "unverified" };
            assert_eq!(status, c[3], "{}", c[0]);
        }
    }

    #[test]
    fn operating_period_evidence_matches_shared_vectors() {
        for line in include_str!("🔣️operating-periods.tsv").lines().skip(1) {
            let c: Vec<_> = line.split('\t').collect();
            let status = if operating_periods_complete(c[1], c[2], c[3]) { "info" } else { "unverified" };
            assert_eq!(status, c[4], "{}", c[0]);
        }
    }

    #[test]
    fn recorded_airflow_matches_directional_evidence_vectors() {
        for line in include_str!("🔣️airflow.tsv").lines().skip(1) {
            let c: Vec<_> = line.split('\t').collect();
            let flow = c[1].parse::<f64>().ok();
            let status = match recorded_measurement(flow, c[2]) {
                RecordedMeasurement::Absent => "absent",
                RecordedMeasurement::Incomplete => "unverified",
                RecordedMeasurement::Documented(value) => {
                    assert_eq!(Some(value), flow);
                    "info"
                }
            };
            assert_eq!(status, c[3], "{}", c[0]);
        }
    }
}
