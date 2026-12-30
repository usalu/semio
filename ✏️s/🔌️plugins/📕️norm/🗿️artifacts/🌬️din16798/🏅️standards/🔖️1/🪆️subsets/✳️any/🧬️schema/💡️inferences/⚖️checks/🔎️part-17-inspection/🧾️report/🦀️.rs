//! 🧾️ EN 16798-17 inspection records in the ventilation system report.

use semio_s_artifact_norm_din16798_model::VentSystemDocument;
use semio_s_plugin_norm_compliance::{AnnexChoice, CheckResult, CheckStatus, ClauseId, LocalizedCopy, Quantity, QuantityKind, SubjectRef};

use super::{InspectionDocumentation, inspection_evidence_coverage};
use super::part_17_central_pressure::{PressurePair, measured_pressure_pair};
use super::part_17_site_sampling::{SamplingEvidence, sampling_evidence};

fn cooling_sizing_complete(applicability: &str, scope: &str, method: &str, factors: &str, conclusion: &str, uncertainty: &str, inspector: &str, reference: &str) -> bool {
    matches!(applicability, "applicable" | "notApplicable") && [scope, method, factors, conclusion, uncertainty, inspector, reference].iter().all(|value| !value.trim().is_empty())
}

fn refrigeration_parameters_visible(method: Option<&str>, assessment: &str, parameters: &str, reference: &str) -> bool {
    method == Some("method2") && [assessment, parameters, reference].iter().any(|value| !value.trim().is_empty())
}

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

fn specific_fan_power(
    power: RecordedMeasurement, supply: RecordedMeasurement, extract: RecordedMeasurement, operating_point: &str,
) -> Option<f64> {
    let (RecordedMeasurement::Documented(power), RecordedMeasurement::Documented(supply), RecordedMeasurement::Documented(extract)) = (power, supply, extract) else {
        return None;
    };
    if operating_point.trim().is_empty() || power <= 0.0 || supply.max(extract) <= 0.0 {
        return None;
    }
    let sfp = (power / supply.max(extract)) * 3_600_000.0;
    (sfp.is_finite() && sfp > 0.0).then_some(sfp)
}

/// 🎟️ Requires explicit agreement, visit, determined values and a reference for the narrow German Annex NA.4 record.
fn method2_level1_complete(method: &str, agreement: &str, visit: &str, parameters: &str, efficiency: &str, reference: &str) -> bool {
    method == "method2" && agreement == "agreed" && visit == "completed" && [parameters, efficiency, reference].iter().all(|value| !value.trim().is_empty())
}

fn meter_recommendation_complete(presence: &str, records: &str, consistency: &str, reference: &str, recording: &str, reduction: &str) -> bool {
    if presence != "present" || reference.trim().is_empty() { return false; }
    match records {
        "unavailable" => ["", "unknown", "notAssessed"].contains(&consistency) && !recording.trim().is_empty(),
        "regular" => consistency == "consistent" || consistency == "inconsistent" && !reduction.trim().is_empty(),
        _ => false,
    }
}

fn operating_periods_complete(building: &str, controls: &str, comparison: &str) -> bool {
    [building, controls, comparison].iter().all(|text| !text.trim().is_empty())
}

fn filter_findings_complete(findings: &str, survey: &str) -> bool {
    !findings.trim().is_empty() && !survey.trim().is_empty()
}

fn air_terminals_complete(scope: &str, cleanliness: &str, function: &str, adequacy: &str, concerns: &str, reference: &str) -> bool {
    [scope, cleanliness, function, adequacy, concerns, reference].iter().all(|text| !text.trim().is_empty())
}

fn documentation_review_complete(deficiencies: &str, priorities: &str, comparison: &str, reference: &str) -> bool {
    [deficiencies, priorities, comparison, reference].iter().all(|text| !text.trim().is_empty())
}

fn gas_mitigation_complete(state: &str, operation: &str, scope: &str, reference: &str) -> bool {
    !scope.trim().is_empty() && !reference.trim().is_empty() && (state == "absent" || state == "present" && ["running", "stopped"].contains(&operation))
}

fn filter_monitoring_complete(gauge: &str, gauge_findings: &str, warning: &str, warning_findings: &str, reference: &str) -> bool {
    let documented=|state: &str, findings: &str| state == "absent" || state == "present" && !findings.trim().is_empty();
    documented(gauge,gauge_findings) && documented(warning,warning_findings) && !reference.trim().is_empty()
}

fn filter_maintenance_complete(frequency: &str, elapsed: &str, comparison: &str, reference: &str) -> bool {
    [frequency, elapsed, comparison, reference].iter().all(|text| !text.trim().is_empty())
}

fn heat_exchanger_complete(state: &str, scope: &str, condition: &str, cleanliness: &str, reference: &str) -> bool {
    !scope.trim().is_empty() && !reference.trim().is_empty() && (state == "absent" || state == "present" && !condition.trim().is_empty() && !cleanliness.trim().is_empty())
}

/// 🗣️ An observed state in words; an observation without a state is not given.
fn state_words(state: &str) -> (&'static str, &'static str) {
    match state {
        "present" => ("present", "vorhanden"),
        "absent" => ("absent", "nicht vorhanden"),
        "inaccessible" => ("inaccessible", "nicht zugänglich"),
        "unknown" => ("unknown", "unbekannt"),
        _ => ("not given", "nicht angegeben"),
    }
}

/// 📚️ Assess the documentary minimum and pre-inspection record separately from inspection age.
pub fn extend(vent: &VentSystemDocument, annex: AnnexChoice, out: &mut Vec<CheckResult>, subject_for: impl Fn(String) -> SubjectRef) {
    let coverage = vent.inspection_evidence.as_ref().map(|record| inspection_evidence_coverage(InspectionDocumentation {
        originals: record.original_documents,
        original_basis: &record.original_documents_basis,
        alterations: record.subsequent_alterations,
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
    let subject = subject_for(format!("ventSystems[id={}].inspectionEvidence", vent.id));
    let check = |key, clause, label, complete| CheckResult::assess(
        format!("din16798-17.{key}.{}", vent.id),
        edition,
        ClauseId::new(edition, clause, "inspection"),
        subject.clone(),
        label,
    ).annex(annex).status(if complete { CheckStatus::Info } else { CheckStatus::UnverifiedBasis });
    out.push(check("pre-inspection-documents", "§5.3.1", LocalizedCopy::new("Pre-inspection documentation", "Unterlagen für die Vorprüfung"), coverage.pre_inspection)
        .explanation(if coverage.pre_inspection {
            LocalizedCopy::new("Records cover available original and alteration documents, design, system characteristics, operation and maintenance, and the survey.", "Die Einträge erfassen verfügbare Ursprungs- und Änderungsunterlagen, Planung, Systemeigenschaften, Betrieb und Instandhaltung sowie die Bestandsaufnahme.")
        } else {
            LocalizedCopy::new("Record the search and review of original and alteration documents, plus design, system characteristics, operation and maintenance, and the survey.", "Suche und Auswertung der Ursprungs- und Änderungsunterlagen sowie Planung, Systemeigenschaften, Betrieb und Instandhaltung und die Bestandsaufnahme dokumentieren.")
        }).build());
    out.push(check("inspection-evidence", "§3.2", LocalizedCopy::new("Minimum inspection evidence", "Mindestnachweise der Inspektion"), coverage.minimum_inspection)
        .explanation(if coverage.minimum_inspection {
            LocalizedCopy::new("The record identifies document collection, an on-site visual survey, and an inspection report with recommendations.", "Die Einträge weisen die Unterlagenerhebung, die Sichtprüfung vor Ort und einen Inspektionsbericht mit Empfehlungen aus.")
        } else {
            LocalizedCopy::new("Record the document collection, an on-site visual survey, and the inspection report and its recommendations.", "Unterlagenerhebung, Sichtprüfung vor Ort sowie den Inspektionsbericht und seine Empfehlungen dokumentieren.")
        }).build());
    let record = vent.inspection_evidence.as_ref();
    let method = record.and_then(|r| r.inspection_method.map(semio_s_artifact_norm_din16798_model::InspectionMethod::as_str));
    if annex == AnnexChoice::De && method != Some("method1") {
        let agreement=record.and_then(|r|r.method2_level1_agreement.map(semio_s_artifact_norm_din16798_model::Level1Agreement::as_str)).unwrap_or("");
        let visit=record.and_then(|r|r.method2_on_site_visit.map(semio_s_artifact_norm_din16798_model::OnSiteVisitState::as_str)).unwrap_or("");
        let parameters=record.and_then(|r|r.method2_system_parameters.as_deref()).unwrap_or("");
        let efficiency=record.and_then(|r|r.method2_efficiency_values.as_deref()).unwrap_or("");
        let reference=record.and_then(|r|r.method2_level1_reference.as_deref()).unwrap_or("");
        let complete=method2_level1_complete(method.unwrap_or(""),agreement,visit,parameters,efficiency,reference);
        out.push(CheckResult::assess(format!("din16798-17.method2-level1.{}",vent.id),edition,ClauseId::new(edition,"NA.4 Table NA.3(a)","inspection"),subject.clone(),LocalizedCopy::new("Agreed Method 2 level 1 evidence", "Nachweis der vereinbarten Stufe 1 nach Methode 2")).annex(annex).evidence_only(if complete { CheckStatus::Info } else { CheckStatus::UnverifiedBasis })
            .explanation(if complete { LocalizedCopy::new(format!("On-site visit and determined system parameters: {}. Efficiency values: {}. Reference: {}. Other inspection requirements remain separate.",parameters.trim(),efficiency.trim(),reference.trim()),format!("Vor-Ort-Besichtigung und ermittelte Anlagenparameter: {}. Effizienzwerte: {}. Nachweis: {}. Weitere Inspektionsanforderungen bleiben gesondert zu prüfen.",parameters.trim(),efficiency.trim(),reference.trim())) } else { LocalizedCopy::new("Record explicit agreement to Method 2 level 1, the on-site system visit, determined system parameters and efficiency values, and their reference. This record does not establish the full inspection.","Vereinbarung der Stufe 1 nach Methode 2, Vor-Ort-Besichtigung der Anlage, ermittelte Anlagenparameter und Effizienzwerte sowie deren Nachweis erfassen. Dieser Eintrag belegt nicht die vollständige Inspektion.") }).build());
    }
    if matches!(vent.system_type.as_str(), "central_mech" | "decentral_mech") && record.is_some_and(|r| r.ahu_observation_state.is_some() || r.ahu_observation_scope.is_some() || r.ahu_observation_condition.is_some() || r.ahu_casing_tightness.is_some() || r.ahu_cleanliness.is_some() || r.ahu_observation_reference.is_some()) {
        let state=record.and_then(|r| r.ahu_observation_state.map(semio_s_artifact_norm_din16798_model::ObservationState::as_str)).unwrap_or("");
        let (state_en,state_de)=state_words(state);
        let scope=record.and_then(|r| r.ahu_observation_scope.as_deref()).unwrap_or("");
        let condition=record.and_then(|r| r.ahu_observation_condition.as_deref()).unwrap_or("");
        let casing=record.and_then(|r| r.ahu_casing_tightness.as_deref()).unwrap_or("");
        let cleanliness=record.and_then(|r| r.ahu_cleanliness.as_deref()).unwrap_or("");
        let reference=record.and_then(|r| r.ahu_observation_reference.as_deref()).unwrap_or("");
        out.push(CheckResult::assess(format!("din16798-17.ahu-observation.{}",vent.id),edition,ClauseId::new(edition,"§§6.4.2.3, 7.4.6","inspection"),subject_for(format!("ventSystems[id={}].inspectionEvidence.ahuObservationState",vent.id)),LocalizedCopy::new("Air-handling unit observation", "Beobachtung des RLT-Geräts")).annex(annex).evidence_only(CheckStatus::Info).explanation(LocalizedCopy::new(
            format!("Recorded AHU state: {state_en}. Accessible scope: {scope}. Condition: {condition}. Visible casing tightness: {casing}. Cleanliness: {cleanliness}. Reference: {reference}. This observation does not assess performance, measured leakage or the complete inspection."),
            format!("Erfasster Gerätestatus: {state_de}. Zugänglicher Umfang: {scope}. Zustand: {condition}. Sichtbare Gehäusedichtheit: {casing}. Sauberkeit: {cleanliness}. Nachweis: {reference}. Diese Beobachtung bewertet weder Leistung noch gemessene Leckage oder die vollständige Inspektion."),
        )).build());
    }
    if method == Some("method2") {
        let load=record.and_then(|r| r.cooling_specific_load_wm2);
        let capacity=record.and_then(|r| r.cooling_specific_capacity_wm2);
        let basis=record.and_then(|r| r.cooling_specific_area_basis.as_deref()).unwrap_or("");
        let load_reference=record.and_then(|r| r.cooling_load_reference.as_deref()).unwrap_or("");
        let capacity_reference=record.and_then(|r| r.cooling_capacity_reference.as_deref()).unwrap_or("");
        let complete=load.is_some_and(|v| v.is_finite() && v >= 0.0) && capacity.is_some_and(|v| v.is_finite() && v >= 0.0) && [basis,load_reference,capacity_reference].iter().all(|v| !v.trim().is_empty());
        let summary=if complete { LocalizedCopy::new(format!("Recorded specific load: {} W/m² ({}). Installed specific capacity: {} W/m² ({}). Shared area basis: {}. No sizing or efficiency assessment is made.",load.unwrap(),load_reference.trim(),capacity.unwrap(),capacity_reference.trim(),basis.trim()),format!("Erfasste spezifische Kühllast: {} W/m² ({}). Installierte spezifische Kühlleistung: {} W/m² ({}). Gemeinsame Bezugsfläche: {}. Weder Dimensionierung noch Effizienz werden bewertet.",semio_s_plugin_norm_compliance::german_number(load.unwrap()),load_reference.trim(),semio_s_plugin_norm_compliance::german_number(capacity.unwrap()),capacity_reference.trim(),basis.trim())) } else { LocalizedCopy::new("Record the specific cooling load and installed capacity on the same conditioned-area basis, with separate sources. Sizing and efficiency require separate assessment.","Spezifische Kühllast und installierte Kühlleistung auf derselben Bezugsfläche mit getrennten Quellen erfassen. Dimensionierung und Effizienz sind gesondert zu bewerten.") };
        out.push(CheckResult::assess(format!("din16798-17.specific-cooling.{}",vent.id),edition,ClauseId::new(edition,"§7.2, Table 3","inspection"),subject.clone(),LocalizedCopy::new("Specific cooling inspection evidence", "Nachweis spezifischer Kühlwerte")).annex(annex).evidence_only(if complete {CheckStatus::Info} else {CheckStatus::UnverifiedBasis}).explanation(summary).build());
    }
    if method == Some("method2") {
        let cooling_sizing_applicability=record.and_then(|r| r.cooling_sizing_applicability.map(semio_s_artifact_norm_din16798_model::CoolingSizingApplicability::as_str)).unwrap_or("");
        let cooling_sizing_scope=record.and_then(|r| r.cooling_sizing_scope.as_deref()).unwrap_or("");
        let cooling_sizing_method=record.and_then(|r| r.cooling_sizing_method.as_deref()).unwrap_or("");
        let cooling_sizing_factors=record.and_then(|r| r.cooling_sizing_factors.as_deref()).unwrap_or("");
        let cooling_sizing_conclusion=record.and_then(|r| r.cooling_sizing_conclusion.as_deref()).unwrap_or("");
        let cooling_sizing_uncertainty=record.and_then(|r| r.cooling_sizing_uncertainty.as_deref()).unwrap_or("");
        let cooling_sizing_inspector=record.and_then(|r| r.cooling_sizing_inspector.as_deref()).unwrap_or("");
        let cooling_sizing_reference=record.and_then(|r| r.cooling_sizing_reference.as_deref()).unwrap_or("");
        let complete=cooling_sizing_complete(cooling_sizing_applicability,cooling_sizing_scope,cooling_sizing_method,cooling_sizing_factors,cooling_sizing_conclusion,cooling_sizing_uncertainty,cooling_sizing_inspector,cooling_sizing_reference);
        let (en, de)=match cooling_sizing_applicability { "applicable" => ("Applicable", "Anwendbar"), "notApplicable" => ("Not applicable", "Nicht anwendbar"), "inaccessible" => ("Inaccessible", "Nicht zugänglich"), _ => ("Unknown", "Unbekannt") };
        let detail=LocalizedCopy::new(format!("Inspector assessment: {}. Scope: {}. Method: {}. Factors and evidence: {}. Conclusion: {}. Uncertainty and limitations: {}. Inspector: {}. Reference: {}. The software records the inspector’s assessment; it does not independently establish sizing or efficiency.",en,cooling_sizing_scope.trim(),cooling_sizing_method.trim(),cooling_sizing_factors.trim(),cooling_sizing_conclusion.trim(),cooling_sizing_uncertainty.trim(),cooling_sizing_inspector.trim(),cooling_sizing_reference.trim()),format!("Bewertung der Inspektion: {}. Umfang: {}. Verfahren: {}. Faktoren und Nachweise: {}. Ergebnis: {}. Unsicherheit und Grenzen: {}. Inspektionsperson: {}. Nachweis: {}. Die Software erfasst die Bewertung der Inspektion; sie bewertet Dimensionierung oder Effizienz nicht selbstständig.",de,cooling_sizing_scope.trim(),cooling_sizing_method.trim(),cooling_sizing_factors.trim(),cooling_sizing_conclusion.trim(),cooling_sizing_uncertainty.trim(),cooling_sizing_inspector.trim(),cooling_sizing_reference.trim()));
        out.push(CheckResult::assess(format!("din16798-17.cooling-sizing.{}",vent.id),edition,ClauseId::new(edition,"§§5.1, 7.2, Table 3","inspection"),subject.clone(),LocalizedCopy::new("Cooling sizing assessment", "Bewertung der Kühlungsdimensionierung")).annex(annex).evidence_only(if complete {CheckStatus::Info} else {CheckStatus::UnverifiedBasis}).explanation(detail).build());
    }
    if method == Some("method2") {
        let presence=record.and_then(|r| r.meter_presence.map(semio_s_artifact_norm_din16798_model::ObservationState::as_str)).unwrap_or("");
        let records=record.and_then(|r| r.meter_records.map(semio_s_artifact_norm_din16798_model::MeterRecordsState::as_str)).unwrap_or("");
        let consistency=record.and_then(|r| r.meter_use_consistency.map(semio_s_artifact_norm_din16798_model::MeterUseConsistency::as_str)).unwrap_or("");
        let reference=record.and_then(|r| r.meter_evidence_reference.as_deref()).unwrap_or("");
        let recording=record.and_then(|r| r.meter_recording_recommendation.as_deref()).unwrap_or("");
        let reduction=record.and_then(|r| r.meter_reduction_recommendation.as_deref()).unwrap_or("");
        let complete=meter_recommendation_complete(presence,records,consistency,reference,recording,reduction);
        let detail=if complete && records == "unavailable" { LocalizedCopy::new(format!("Installed meters, no consumption records. Recommendation: {}. Evidence: {}. This records the recommendation, not an efficiency assessment.",recording.trim(),reference.trim()),format!("Zähler vorhanden, keine Verbrauchsaufzeichnungen. Empfehlung: {}. Nachweis: {}. Erfasst wird die Empfehlung, keine Effizienzbewertung.",recording.trim(),reference.trim())) } else if complete && consistency == "inconsistent" { LocalizedCopy::new(format!("Recorded consumption was assessed as inconsistent with building use. Recommendation: {}. Evidence: {}. The assessment is not independently calculated here.",reduction.trim(),reference.trim()),format!("Der aufgezeichnete Verbrauch wurde als nicht mit der Gebäudenutzung vereinbar bewertet. Empfehlung: {}. Nachweis: {}. Die Bewertung wird hier nicht unabhängig berechnet.",reduction.trim(),reference.trim())) } else if complete { LocalizedCopy::new(format!("Recorded consumption was assessed as consistent with building use. Evidence: {}. The assessment is not independently calculated here.",reference.trim()),format!("Der aufgezeichnete Verbrauch wurde als mit der Gebäudenutzung vereinbar bewertet. Nachweis: {}. Die Bewertung wird hier nicht unabhängig berechnet.",reference.trim())) } else { LocalizedCopy::new("Record meter availability, consumption-record availability, the applicable use-consistency assessment and its source; document the relevant recommendation when triggered. Unknown or conflicting evidence remains unverified.","Zähler und Verbrauchsaufzeichnungen, die anwendbare Bewertung zur Gebäudenutzung und deren Nachweis erfassen; bei gegebenem Anlass die zugehörige Empfehlung dokumentieren. Unbekannte oder widersprüchliche Angaben bleiben ungeprüft.") };
        out.push(CheckResult::assess(format!("din16798-17.meter-recommendation.{}",vent.id),edition,ClauseId::new(edition,"§7.4.8, Table 3","inspection"),subject.clone(),LocalizedCopy::new("Meter evidence and recommendations", "Zählernachweise und Empfehlungen")).annex(annex).evidence_only(if complete {CheckStatus::Info} else {CheckStatus::UnverifiedBasis}).explanation(detail).build());
    }
    if method == Some("method2") {
        let assessment=record.and_then(|r| r.refrigeration_parameter_assessment.map(semio_s_artifact_norm_din16798_model::RefrigerationAssessment::as_str)).unwrap_or("");
        let parameters=record.and_then(|r| r.refrigeration_parameters.as_deref()).unwrap_or("");
        let reference=record.and_then(|r| r.refrigeration_parameter_reference.as_deref()).unwrap_or("");
        if refrigeration_parameters_visible(method, assessment, parameters, reference) {
            let (en, de)=match assessment { "identified" => ("Parameters identified", "Messgrößen festgestellt"), "noneIdentified" => ("None identified", "Keine festgestellt"), _ => ("Not established", "Nicht festgestellt") };
            let detail=LocalizedCopy::new(format!("Inspector assessment: {}. Parameters: {}. Reference: {}. Any measurements are separately defined and performed; this is not an efficiency measurement.",en,parameters.trim(),reference.trim()),format!("Bewertung der Inspektion: {}. Messgrößen: {}. Nachweis: {}. Etwaige Messungen werden gesondert festgelegt und durchgeführt; dies ist keine Effizienzmessung.",de,parameters.trim(),reference.trim()));
            out.push(CheckResult::assess(format!("din16798-17.refrigeration-parameters.{}",vent.id),edition,ClauseId::new(edition,"§7.4.2, Table 3","inspection"),subject.clone(),LocalizedCopy::new("Refrigeration measurement parameters", "Messgrößen der Kälteanlage")).annex(annex).evidence_only(CheckStatus::Info).explanation(detail).build());
        }
    }
    let deficiencies=record.and_then(|r| r.documentation_deficiencies.as_deref()).unwrap_or("");
    let priorities=record.and_then(|r| r.documentation_site_priorities.as_deref()).unwrap_or("");
    let comparison=record.and_then(|r| r.documentation_as_built_comparison.as_deref()).unwrap_or("");
    let reference=record.and_then(|r| r.documentation_review_reference.as_deref()).unwrap_or("");
    let complete=documentation_review_complete(deficiencies,priorities,comparison,reference);
    let review=CheckResult::assess(format!("din16798-17.documentation-review.{}",vent.id),edition,ClauseId::new(edition,"§5.3.6, §§6.3, 7.3","inspection report"),subject_for(format!("ventSystems[id={}].inspectionEvidence.documentationDeficiencies",vent.id)),LocalizedCopy::new("Documentation deficiencies and as-built review", "Unterlagenmängel und Abgleich mit der Anlage")).annex(annex);
    out.push(if complete {
        review.status(CheckStatus::Info).explanation(LocalizedCopy::new(format!("Missing or outdated documentation: {}. Collection priorities: {}. Installed components and drawings compared with records: {}. Reference: {}.",deficiencies.trim(),priorities.trim(),comparison.trim(),reference.trim()),format!("Fehlende oder veraltete Unterlagen: {}. Erhebungsprioritäten: {}. Abgleich von Anlage und Zeichnungen mit den Unterlagen: {}. Nachweis: {}.",deficiencies.trim(),priorities.trim(),comparison.trim(),reference.trim())))
    } else {
        review.status(CheckStatus::UnverifiedBasis).explanation(LocalizedCopy::new("Record missing or outdated documentation, priorities for collecting missing information, the comparison with installed components and drawings, and a reference. Explicitly record when none were found.","Fehlende oder veraltete Unterlagen, Prioritäten für deren Erhebung, den Abgleich mit Anlage und Zeichnungen sowie einen Nachweis erfassen. Das Fehlen von Feststellungen ausdrücklich dokumentieren."))
    }.build());

    if matches!(vent.system_type.as_str(), "central_mech" | "decentral_mech") && method != Some("method2") {
        let periods = vent.inspection_evidence.as_ref().map(|record| (record.building_use_periods.as_str(), record.control_operating_periods.as_str(), record.operating_period_comparison.as_str())).unwrap_or(("", "", ""));
        let complete = method == Some("method1") && operating_periods_complete(periods.0, periods.1, periods.2);
        out.push(check("operating-period-comparison", "§6.4.2.8", LocalizedCopy::new("Control settings and building use", "Regelung und Gebäudenutzung"), complete)
            .explanation(if method != Some("method1") {
                LocalizedCopy::new("Select the documented inspection method to establish applicability.","Das dokumentierte Inspektionsverfahren zur Klärung der Anwendbarkeit auswählen.")
            } else if complete {
                LocalizedCopy::new(
                    format!("Building use: {}. Control settings: {}. Inspector comparison: {}", periods.0.trim(), periods.1.trim(), periods.2.trim()),
                    format!("Gebäudenutzung: {}. Regelung: {}. Vergleich der Inspektion: {}", periods.0.trim(), periods.1.trim(), periods.2.trim()),
                )
            } else {
                LocalizedCopy::new("Record building use periods and their source, control operating periods and their source, and the inspector's comparison.", "Gebäudenutzungszeiten und ihre Quelle, Betriebszeiten der Regelung und ihre Quelle sowie den Vergleich der Inspektion erfassen.")
            }).build());
    }

    if method != Some("method2") {
        let state=record.and_then(|r| r.terminal_measurement_state.map(semio_s_artifact_norm_din16798_model::ObservationState::as_str)).unwrap_or("unknown");
        let scope=record.and_then(|r| r.terminal_measurement_scope.as_deref()).unwrap_or("");
        let guidance=record.and_then(|r| r.terminal_selection_guidance.as_deref()).unwrap_or("");
        let reference=record.and_then(|r| r.terminal_selection_reference.as_deref()).unwrap_or("");
        let complete=method==Some("method1") && !scope.trim().is_empty() && !reference.trim().is_empty() && (state=="absent" || state=="present" && !guidance.trim().is_empty());
        let selection=CheckResult::assess(format!("din16798-17.terminal-selection.{}",vent.id),edition,ClauseId::new(edition,"§6.4.2.6","inspection report"),subject_for(format!("ventSystems[id={}].inspectionEvidence.terminalMeasurementState",vent.id)),LocalizedCopy::new("Airflow measurement terminal selection", "Messstellenwahl für Volumenströme")).annex(annex);
        out.push(if complete && state=="present" {
            selection.evidence_only(CheckStatus::Info).explanation(LocalizedCopy::new(format!("Measured terminals: {}. Selection guidance: {}. Reference: {}. Representativeness is not assessed.",scope.trim(),guidance.trim(),reference.trim()),format!("Gemessene Luftdurchlässe: {}. Auswahlhinweise: {}. Nachweis: {}. Die Repräsentativität wird nicht bewertet.",scope.trim(),guidance.trim(),reference.trim())))
        } else if complete {
            selection.evidence_only(CheckStatus::Info).explanation(LocalizedCopy::new(format!("No terminal airflow measurements recorded: {}. Reference: {}.",scope.trim(),reference.trim()),format!("Keine Volumenstrommessungen an Luftdurchlässen erfasst: {}. Nachweis: {}.",scope.trim(),reference.trim())))
        } else {
            selection.evidence_only(CheckStatus::UnverifiedBasis).explanation(LocalizedCopy::new("Select Method 1 and record the measured terminals, selection guidance and reference, or explicitly document that no terminal airflow measurements were performed.","Methode 1 auswählen und gemessene Luftdurchlässe, Auswahlhinweise und Nachweis erfassen oder ausdrücklich dokumentieren, dass keine Volumenstrommessungen an Luftdurchlässen durchgeführt wurden."))
        }.build());
    }

    let maintenance_state=record.and_then(|r| r.maintenance_scope_state.map(semio_s_artifact_norm_din16798_model::ObservationState::as_str)).unwrap_or("unknown");
    let maintenance_aspects=record.and_then(|r| r.maintenance_scope_aspects.as_deref()).unwrap_or("");
    let maintenance_evidence=record.and_then(|r| r.maintenance_scope_evidence.as_deref()).unwrap_or("");
    let maintenance_reference=record.and_then(|r| r.maintenance_scope_reference.as_deref()).unwrap_or("");
    let maintenance_complete=!maintenance_aspects.trim().is_empty() && !maintenance_reference.trim().is_empty() && (maintenance_state=="absent" || maintenance_state=="present" && !maintenance_evidence.trim().is_empty());
    let maintenance=CheckResult::assess(format!("din16798-17.maintenance-scope.{}",vent.id),edition,ClauseId::new(edition,"§§6.4.1.1, 7.4.2","inspection report"),subject_for(format!("ventSystems[id={}].inspectionEvidence.maintenanceScopeState",vent.id)),LocalizedCopy::new("Maintenance-based inspection scope", "Wartungsbedingter Inspektionsumfang")).annex(annex);
    out.push(if maintenance_complete && maintenance_state=="present" {
        maintenance.evidence_only(CheckStatus::Info).explanation(LocalizedCopy::new(format!("Simplified or reduced aspects: {}. Maintenance evidence: {}. Reference: {}. The adequacy of the reduction is not assessed.",maintenance_aspects.trim(),maintenance_evidence.trim(),maintenance_reference.trim()),format!("Vereinfachte oder reduzierte Aspekte: {}. Wartungsnachweis: {}. Nachweis: {}. Die Angemessenheit der Reduzierung wird nicht bewertet.",maintenance_aspects.trim(),maintenance_evidence.trim(),maintenance_reference.trim())))
    } else if maintenance_complete {
        maintenance.evidence_only(CheckStatus::Info).explanation(LocalizedCopy::new(format!("No maintenance-based reduction recorded for: {}. Reference: {}.",maintenance_aspects.trim(),maintenance_reference.trim()),format!("Keine wartungsbedingte Reduzierung erfasst für: {}. Nachweis: {}.",maintenance_aspects.trim(),maintenance_reference.trim())))
    } else {
        maintenance.evidence_only(CheckStatus::UnverifiedBasis).explanation(LocalizedCopy::new("Record the affected inspection scope, maintenance evidence and reference, or explicitly document no reduction for the described scope.","Betroffenen Inspektionsumfang, Wartungsnachweis und Referenz erfassen oder ausdrücklich dokumentieren, dass der beschriebene Umfang nicht reduziert wurde."))
    }.build());

    let access_state=record.and_then(|r| r.access_limitations_state.map(semio_s_artifact_norm_din16798_model::ObservationState::as_str)).unwrap_or("unknown");
    let access_scope=record.and_then(|r| r.access_limitations_scope.as_deref()).unwrap_or("");
    let access_reason=record.and_then(|r| r.access_limitations_reason.as_deref()).unwrap_or("");
    let access_reference=record.and_then(|r| r.access_limitations_reference.as_deref()).unwrap_or("");
    let access_complete=!access_scope.trim().is_empty() && !access_reference.trim().is_empty() && (access_state=="absent" || access_state=="present" && !access_reason.trim().is_empty());
    let access=CheckResult::assess(format!("din16798-17.access-limitations.{}",vent.id),edition,ClauseId::new(edition,"§5.4","inspection report"),subject_for(format!("ventSystems[id={}].inspectionEvidence.accessLimitationsState",vent.id)),LocalizedCopy::new("Inspection access limitations", "Zugangsbeschränkungen der Inspektion")).annex(annex);
    out.push(if access_complete && access_state=="present" {
        access.evidence_only(CheckStatus::Info).explanation(LocalizedCopy::new(format!("Parts not checked: {}. Reason: {}. Reference: {}. Inaccessibility is not a physical defect.",access_scope.trim(),access_reason.trim(),access_reference.trim()),format!("Nicht geprüfte Teile: {}. Grund: {}. Nachweis: {}. Unzugänglichkeit ist kein physischer Mangel.",access_scope.trim(),access_reason.trim(),access_reference.trim())))
    } else if access_complete {
        access.evidence_only(CheckStatus::Info).explanation(LocalizedCopy::new(format!("No access limitations recorded within: {}. Reference: {}. The remainder is not assessed.",access_scope.trim(),access_reference.trim()),format!("Keine Zugangsbeschränkungen erfasst für: {}. Nachweis: {}. Der übrige Umfang wird nicht bewertet.",access_scope.trim(),access_reference.trim())))
    } else {
        access.evidence_only(CheckStatus::UnverifiedBasis).explanation(LocalizedCopy::new("Record the inaccessible parts and reasons with a reference, or explicitly record the inspected scope without access limitations.","Unzugängliche Teile und Gründe mit Nachweis erfassen oder den geprüften Umfang ohne Zugangsbeschränkungen ausdrücklich dokumentieren."))
    }.build());

    if method != Some("method2") || record.is_some_and(|r| r.ductwork_state.is_some() || r.ductwork_scope.is_some() || r.ductwork_condition.is_some() || r.ductwork_integrity.is_some() || r.ductwork_cleanliness.is_some() || r.ductwork_reference.is_some()) {
        let state=record.and_then(|r| r.ductwork_state.map(semio_s_artifact_norm_din16798_model::ObservationState::as_str)).unwrap_or("unknown");
        let scope=record.and_then(|r| r.ductwork_scope.as_deref()).unwrap_or("");
        let condition=record.and_then(|r| r.ductwork_condition.as_deref()).unwrap_or("");
        let integrity=record.and_then(|r| r.ductwork_integrity.as_deref()).unwrap_or("");
        let cleanliness=record.and_then(|r| r.ductwork_cleanliness.as_deref()).unwrap_or("");
        let reference=record.and_then(|r| r.ductwork_reference.as_deref()).unwrap_or("");
        let complete=matches!(method, Some("method1" | "method2")) && !scope.trim().is_empty() && !reference.trim().is_empty() && (state=="absent" || state=="present" && [condition,integrity,cleanliness].iter().all(|v| !v.trim().is_empty()));
        let ductwork=CheckResult::assess(format!("din16798-17.ductwork.{}",vent.id),edition,ClauseId::new(edition,"§§6.4.1.5, 6.4.2.2, 7.4.6","inspection report"),subject_for(format!("ventSystems[id={}].inspectionEvidence.ductworkState",vent.id)),LocalizedCopy::new("Ductwork condition, integrity and cleanliness", "Zustand, Unversehrtheit und Sauberkeit der Luftleitungen")).annex(annex);
        out.push(if method == Some("method2") {
            let (state_en,state_de)=state_words(state);
            ductwork.evidence_only(CheckStatus::Info).explanation(LocalizedCopy::new(format!("Optional ductwork observation: state {state_en}; scope {scope}; condition {condition}; integrity {integrity}; cleanliness {cleanliness}; reference {reference}. This is not a required detailed Method 2 report item."),format!("Freiwillige Beobachtung der Luftleitungen: Status {state_de}; Umfang {scope}; Zustand {condition}; Unversehrtheit {integrity}; Sauberkeit {cleanliness}; Nachweis {reference}. Dies ist keine verpflichtende detaillierte Berichtsangabe für Verfahren 2.")))
        } else if complete && state=="present" {
            ductwork.evidence_only(CheckStatus::Info).explanation(LocalizedCopy::new(format!("Inspected: {}. Condition: {}. Integrity: {}. Cleanliness: {}. Reference: {}. Uninspected ductwork is not assessed.",scope.trim(),condition.trim(),integrity.trim(),cleanliness.trim(),reference.trim()),format!("Geprüft: {}. Zustand: {}. Unversehrtheit: {}. Sauberkeit: {}. Nachweis: {}. Ungeprüfte Luftleitungen werden nicht bewertet.",scope.trim(),condition.trim(),integrity.trim(),cleanliness.trim(),reference.trim())))
        } else if complete {
            ductwork.evidence_only(CheckStatus::Info).explanation(LocalizedCopy::new(format!("Absence or non-applicability: {}. Reference: {}.",scope.trim(),reference.trim()),format!("Abwesenheit oder Nichtanwendbarkeit: {}. Nachweis: {}.",scope.trim(),reference.trim())))
        } else {
            ductwork.evidence_only(CheckStatus::UnverifiedBasis).explanation(LocalizedCopy::new("Select the inspection method and record the accessible ductwork, condition, integrity, cleanliness and reference, or document its absence. Inaccessible ductwork remains unverified.","Inspektionsverfahren auswählen und zugängliche Luftleitungen, Zustand, Unversehrtheit, Sauberkeit und Nachweis erfassen oder die Abwesenheit dokumentieren. Unzugängliche Luftleitungen bleiben ungeprüft."))
        }.build());
    }

    if method != Some("method2") {
        let state=record.and_then(|r| r.noise_observation_state.map(semio_s_artifact_norm_din16798_model::ObservationState::as_str)).unwrap_or("unknown");
        let scope=record.and_then(|r| r.noise_observation_scope.as_deref()).unwrap_or("");
        let cause=record.and_then(|r| r.noise_probable_cause.as_deref()).unwrap_or("");
        let reference=record.and_then(|r| r.noise_observation_reference.as_deref()).unwrap_or("");
        let complete=method==Some("method1") && !scope.trim().is_empty() && !reference.trim().is_empty() && (state=="absent" || state=="present" && !cause.trim().is_empty());
        let noise=CheckResult::assess(format!("din16798-17.noise-observation.{}",vent.id),edition,ClauseId::new(edition,"§6.4.2.10.1","inspection report"),subject_for(format!("ventSystems[id={}].inspectionEvidence.noiseObservationState",vent.id)),LocalizedCopy::new("Ventilation noise, vibration and cross-talk", "Lärm, Vibration und Übersprechen der Lüftungsanlage")).annex(annex);
        out.push(if complete && state=="present" {
            noise.evidence_only(CheckStatus::Info).explanation(LocalizedCopy::new(format!("Observation: {}. Probable cause: {}. Reference: {}. No acoustic limit is assessed.",scope.trim(),cause.trim(),reference.trim()),format!("Beobachtung: {}. Vermutete Ursache: {}. Nachweis: {}. Ein akustischer Grenzwert wird nicht bewertet.",scope.trim(),cause.trim(),reference.trim())))
        } else if complete {
            noise.evidence_only(CheckStatus::Info).explanation(LocalizedCopy::new(format!("No excessive noise, vibration or cross-talk recorded for: {}. Reference: {}.",scope.trim(),reference.trim()),format!("Kein übermäßiger Lärm, keine Vibration und kein Übersprechen erfasst für: {}. Nachweis: {}.",scope.trim(),reference.trim())))
        } else {
            noise.evidence_only(CheckStatus::UnverifiedBasis).explanation(LocalizedCopy::new("Select Method 1 and record the observation, probable cause and reference, or document that none were observed in the inspected scope. Inaccessible areas remain unverified.","Methode 1 auswählen und Beobachtung, vermutete Ursache und Nachweis erfassen oder dokumentieren, dass im geprüften Bereich nichts beobachtet wurde. Unzugängliche Bereiche bleiben ungeprüft."))
        }.build());
    }

    if matches!(vent.system_type.as_str(), "central_mech" | "decentral_mech") {
        let state=record.and_then(|r| r.heat_exchanger_state.map(semio_s_artifact_norm_din16798_model::ObservationState::as_str)).unwrap_or("unknown");
        let scope=record.and_then(|r| r.heat_exchanger_scope.as_deref()).unwrap_or("");
        let condition=record.and_then(|r| r.heat_exchanger_condition.as_deref()).unwrap_or("");
        let cleanliness=record.and_then(|r| r.heat_exchanger_cleanliness.as_deref()).unwrap_or("");
        let reference=record.and_then(|r| r.heat_exchanger_reference.as_deref()).unwrap_or("");
        let complete=heat_exchanger_complete(state,scope,condition,cleanliness,reference);
        let exchanger=CheckResult::assess(format!("din16798-17.heat-exchanger.{}",vent.id),edition,ClauseId::new(edition,"§6.4.2.5","inspection report"),subject_for(format!("ventSystems[id={}].inspectionEvidence.heatExchangerState",vent.id)),LocalizedCopy::new("Heat exchanger condition and cleanliness", "Zustand und Sauberkeit des Wärmeübertragers")).annex(annex);
        out.push(if complete && state=="present" {
            exchanger.status(CheckStatus::Info).explanation(LocalizedCopy::new(format!("Inspected: {}. Condition: {}. Cleanliness: {}. Reference: {}. No performance limit is assessed.",scope.trim(),condition.trim(),cleanliness.trim(),reference.trim()),format!("Geprüft: {}. Zustand: {}. Sauberkeit: {}. Nachweis: {}. Eine Leistungsgrenze wird nicht bewertet.",scope.trim(),condition.trim(),cleanliness.trim(),reference.trim())))
        } else if complete {
            exchanger.status(CheckStatus::Info).explanation(LocalizedCopy::new(format!("Absence or non-applicability: {}. Reference: {}.",scope.trim(),reference.trim()),format!("Abwesenheit oder Nichtanwendbarkeit: {}. Nachweis: {}.",scope.trim(),reference.trim())))
        } else {
            exchanger.status(CheckStatus::UnverifiedBasis).explanation(LocalizedCopy::new("Record the exchanger, its condition and cleanliness and a reference, or document its absence. Inaccessible equipment remains unverified.","Wärmeübertrager, Zustand und Sauberkeit sowie Nachweis erfassen oder die Abwesenheit dokumentieren. Unzugängliche Anlagen bleiben ungeprüft."))
        }.build());
    }
    if matches!(vent.system_type.as_str(), "central_mech" | "decentral_mech") && method != Some("method2") {
        let scope=record.and_then(|r| r.air_terminal_scope.as_deref()).unwrap_or("");
        let cleanliness=record.and_then(|r| r.air_terminal_cleanliness.as_deref()).unwrap_or("");
        let function=record.and_then(|r| r.air_terminal_function.as_deref()).unwrap_or("");
        let adequacy=record.and_then(|r| r.air_terminal_adequacy.as_deref()).unwrap_or("");
        let concerns=record.and_then(|r| r.air_delivery_occupant_concerns.as_deref()).unwrap_or("");
        let reference=record.and_then(|r| r.air_terminal_reference.as_deref()).unwrap_or("");
        let complete=method == Some("method1") && air_terminals_complete(scope,cleanliness,function,adequacy,concerns,reference);
        let terminals=CheckResult::assess(format!("din16798-17.air-terminals.{}",vent.id),edition,ClauseId::new(edition,"§6.4.2.6","inspection report"),subject_for(format!("ventSystems[id={}].inspectionEvidence.airTerminalScope",vent.id)),LocalizedCopy::new("Air inlet and outlet inspection", "Inspektion der Luftein- und Luftauslässe")).annex(annex);
        out.push(if method != Some("method1") {
            terminals.status(CheckStatus::UnverifiedBasis).explanation(LocalizedCopy::new("Select the documented inspection method to establish applicability.","Das dokumentierte Inspektionsverfahren zur Klärung der Anwendbarkeit auswählen."))
        } else if complete {
            terminals.status(CheckStatus::Info).explanation(LocalizedCopy::new(format!("Scope: {}. Cleanliness: {}. Operation: {}. Adequacy: {}. Occupant concerns: {}. Reference: {}. These are recorded observations, not a performance assessment.",scope.trim(),cleanliness.trim(),function.trim(),adequacy.trim(),concerns.trim(),reference.trim()),format!("Umfang: {}. Sauberkeit: {}. Funktion: {}. Eignung: {}. Nutzerhinweise: {}. Nachweis: {}. Dies sind dokumentierte Beobachtungen, keine Leistungsbewertung.",scope.trim(),cleanliness.trim(),function.trim(),adequacy.trim(),concerns.trim(),reference.trim())))
        } else {
            terminals.status(CheckStatus::UnverifiedBasis).explanation(LocalizedCopy::new("Record the inspected inlets and outlets, cleanliness, operation, adequacy, occupant concerns or their documented absence, and a reference.","Geprüfte Ein- und Auslässe, Sauberkeit, Funktion, Eignung, Nutzerhinweise oder deren dokumentiertes Fehlen sowie einen Nachweis erfassen."))
        }.build());
    }
    if method != Some("method2") {
        let state=record.and_then(|r| r.gas_mitigation_state.map(semio_s_artifact_norm_din16798_model::ObservationState::as_str)).unwrap_or("unknown");let operation=record.and_then(|r| r.gas_mitigation_operation.map(semio_s_artifact_norm_din16798_model::GasMitigationOperation::as_str)).unwrap_or("unknown");
        let scope=record.and_then(|r| r.gas_mitigation_scope.as_deref()).unwrap_or("");let reference=record.and_then(|r| r.gas_mitigation_reference.as_deref()).unwrap_or("");
        let complete=gas_mitigation_complete(state,operation,scope,reference);
        let gas=CheckResult::assess(format!("din16798-17.gas-mitigation.{}",vent.id),edition,ClauseId::new(edition,"§6.4.1.4","inspection report"),subject_for(format!("ventSystems[id={}].inspectionEvidence.gasMitigationState",vent.id)),LocalizedCopy::new("Specific-gas mitigation system during inspection", "Anlage zur Schadgasminderung während der Inspektion")).annex(annex);
        out.push(if method != Some("method1") {
            gas.status(CheckStatus::UnverifiedBasis).explanation(LocalizedCopy::new("Select the documented inspection method to establish applicability.","Das dokumentierte Inspektionsverfahren zur Klärung der Anwendbarkeit auswählen."))
        } else if complete && state=="present" {
            let (en,de)=if operation=="running" {("running","in Betrieb")} else {("stopped","nicht in Betrieb")};
            gas.status(CheckStatus::Info).explanation(LocalizedCopy::new(format!("System: {}. Observed during inspection: {en}. Reference: {}. No gas concentration or safety verdict is inferred.",scope.trim(),reference.trim()),format!("Anlage: {}. Während der Inspektion beobachtet: {de}. Nachweis: {}. Daraus wird keine Schadgaskonzentration oder Sicherheitsbewertung abgeleitet.",scope.trim(),reference.trim())))
        } else if complete {
            gas.status(CheckStatus::Info).explanation(LocalizedCopy::new(format!("No specific-gas mitigation system: {}. Reference: {}.",scope.trim(),reference.trim()),format!("Keine Anlage zur Schadgasminderung: {}. Nachweis: {}.",scope.trim(),reference.trim())))
        } else {
            gas.status(CheckStatus::UnverifiedBasis).explanation(LocalizedCopy::new("Record the system or documented absence, its observed operation if present, and a reference. Inaccessible equipment remains unverified.","Anlage oder dokumentierte Abwesenheit, gegebenenfalls den beobachteten Betrieb sowie einen Nachweis erfassen. Unzugängliche Anlagen bleiben ungeprüft."))
        }.build());
    }
    if matches!(vent.system_type.as_str(), "central_mech" | "decentral_mech") && (method != Some("method2") || record.is_some_and(|r| r.filter_gauge_status.is_some() || r.filter_gauge_findings.is_some() || r.filter_warning_status.is_some() || r.filter_warning_findings.is_some() || r.filter_monitoring_reference.is_some())) {
        let gauge=record.and_then(|r| r.filter_gauge_status.map(semio_s_artifact_norm_din16798_model::ObservationState::as_str)).unwrap_or("unknown");let gauge_findings=record.and_then(|r| r.filter_gauge_findings.as_deref()).unwrap_or("");
        let warning=record.and_then(|r| r.filter_warning_status.map(semio_s_artifact_norm_din16798_model::ObservationState::as_str)).unwrap_or("unknown");let warning_findings=record.and_then(|r| r.filter_warning_findings.as_deref()).unwrap_or("");
        let reference=record.and_then(|r| r.filter_monitoring_reference.as_deref()).unwrap_or("");
        let complete=filter_monitoring_complete(gauge,gauge_findings,warning,warning_findings,reference);
        let monitor=CheckResult::assess(format!("din16798-17.filter-monitoring.{}",vent.id),edition,ClauseId::new(edition,"§§6.4.2.4, 7.4.6","inspection report"),subject_for(format!("ventSystems[id={}].inspectionEvidence.filterGaugeStatus",vent.id)),LocalizedCopy::new("Filter pressure and warning devices", "Filterdruckmessung und Wechselanzeige")).annex(annex);
        out.push(if method == Some("method2") {
            let ((gauge_en,gauge_de),(warning_en,warning_de))=(state_words(gauge),state_words(warning));
            monitor.evidence_only(CheckStatus::Info).explanation(LocalizedCopy::new(format!("Optional filter monitoring observation: gauge {gauge_en} ({gauge_findings}), warning {warning_en} ({warning_findings}), reference {reference}. This is not a required Method 2 report field."),format!("Freiwillige Beobachtung zur Filterüberwachung: Messgerät {gauge_de} ({gauge_findings}), Anzeige {warning_de} ({warning_findings}), Nachweis {reference}. Dies ist keine verpflichtende Berichtsangabe für Verfahren 2.")))
        } else if method != Some("method1") {
            monitor.status(CheckStatus::UnverifiedBasis).explanation(LocalizedCopy::new("Select the documented inspection method to establish applicability.","Das dokumentierte Inspektionsverfahren zur Klärung der Anwendbarkeit auswählen."))
        } else if complete {
            let ((gauge_en,gauge_de),(warning_en,warning_de))=(state_words(gauge),state_words(warning));
            let observed = |text: &str| {
                let text = text.trim();
                if text.is_empty() { String::new() } else { format!(" ({text})") }
            };
            let gauge_observation = observed(gauge_findings);
            let warning_observation = observed(warning_findings);
            let reference = reference.trim();
            monitor.status(CheckStatus::Info).explanation(LocalizedCopy::new(
                format!("Gauge: {gauge_en}{gauge_observation}. Warning device or control: {warning_en}{warning_observation}. Reference: {reference}."),
                format!("Druckmessgerät: {gauge_de}{gauge_observation}. Anzeige oder Regelung: {warning_de}{warning_observation}. Nachweis: {reference}."),
            ))
        } else {
            monitor.status(CheckStatus::UnverifiedBasis).explanation(LocalizedCopy::new("Document whether the gauge and warning device or control are present, their condition and issues if present, and a reference. Inaccessible equipment remains unverified.","Vorhandensein von Druckmessgerät und Anzeige oder Regelung, gegebenenfalls ihren Zustand und Auffälligkeiten sowie einen Nachweis erfassen. Unzugängliche Geräte bleiben ungeprüft."))
        }.build());
    }
    if matches!(vent.system_type.as_str(), "central_mech" | "decentral_mech") && (method != Some("method2") || record.is_some_and(|r| r.filter_service_frequency.is_some() || r.filter_time_since_service.is_some() || r.filter_record_comparison.is_some() || r.filter_service_reference.is_some())) {
        let frequency=record.and_then(|r| r.filter_service_frequency.as_deref()).unwrap_or("");
        let elapsed=record.and_then(|r| r.filter_time_since_service.as_deref()).unwrap_or("");
        let comparison=record.and_then(|r| r.filter_record_comparison.as_deref()).unwrap_or("");
        let reference=record.and_then(|r| r.filter_service_reference.as_deref()).unwrap_or("");
        let complete=matches!(method, Some("method1" | "method2")) && filter_maintenance_complete(frequency,elapsed,comparison,reference);
        let history=CheckResult::assess(format!("din16798-17.filter-maintenance.{}",vent.id),edition,ClauseId::new(edition,"§§6.4.2.4, 7.4.6","inspection report"),subject_for(format!("ventSystems[id={}].inspectionEvidence.filterServiceFrequency",vent.id)),LocalizedCopy::new("Filter maintenance history", "Wartungsverlauf des Filters")).annex(annex);
        out.push(if method == Some("method2") {
            history.evidence_only(CheckStatus::Info).explanation(LocalizedCopy::new(format!("Optional filter maintenance observation: frequency {frequency}, elapsed time {elapsed}, comparison {comparison}, reference {reference}. This is not a required Method 2 report field."),format!("Freiwillige Beobachtung zur Filterwartung: Häufigkeit {frequency}, verstrichene Zeit {elapsed}, Abgleich {comparison}, Nachweis {reference}. Dies ist keine verpflichtende Berichtsangabe für Verfahren 2.")))
        } else if method != Some("method1") {
            history.status(CheckStatus::UnverifiedBasis).explanation(LocalizedCopy::new("Select the documented inspection method to establish applicability.","Das dokumentierte Inspektionsverfahren zur Klärung der Anwendbarkeit auswählen."))
        } else if complete {
            history.status(CheckStatus::Info).explanation(LocalizedCopy::new(format!("Change or cleaning frequency: {}. Time since last service: {}. Records compared with visual evidence: {}. Reference: {}. No replacement limit is assessed.",frequency.trim(),elapsed.trim(),comparison.trim(),reference.trim()),format!("Wechsel- oder Reinigungsintervall: {}. Zeit seit der letzten Wartung: {}. Abgleich von Aufzeichnungen und Sichtbefund: {}. Nachweis: {}. Eine Austauschgrenze wird nicht bewertet.",frequency.trim(),elapsed.trim(),comparison.trim(),reference.trim())))
        } else {
            history.status(CheckStatus::UnverifiedBasis).explanation(LocalizedCopy::new("Record the filter change or cleaning frequency, time since the last service, comparison of written records with visual evidence, and a reference.","Wechsel- oder Reinigungsintervall, Zeit seit der letzten Wartung, Abgleich von Aufzeichnungen und Sichtbefund sowie einen Nachweis erfassen."))
        }.build());
    }
    if matches!(vent.system_type.as_str(), "central_mech" | "decentral_mech") && method != Some("method2") {
        let findings = record.and_then(|record| record.filter_findings.as_deref()).unwrap_or("");
        let survey = record.map(|record| record.visual_survey.as_str()).unwrap_or("");
        let complete = method == Some("method1") && filter_findings_complete(findings, survey);
        let filter = CheckResult::assess(format!("din16798-17.filter-findings.{}", vent.id), edition, ClauseId::new(edition, "§6.4.2", "filter inspection"), subject_for(format!("ventSystems[id={}].inspectionEvidence.filterFindings", vent.id)), LocalizedCopy::new("Inspected air-filter findings", "Feststellungen zur Luftfilterinspektion")).annex(annex);
        out.push(if method != Some("method1") {
            filter.status(CheckStatus::UnverifiedBasis).explanation(LocalizedCopy::new("Select the documented inspection method to establish applicability.","Das dokumentierte Inspektionsverfahren zur Klärung der Anwendbarkeit auswählen."))
        } else if complete {
            filter.status(CheckStatus::Info).explanation(LocalizedCopy::new(format!("Filter findings: {}. Visual survey reference: {}. No filter performance or replacement limit is assessed.", findings.trim(), survey.trim()), format!("Filterfeststellungen: {}. Sichtprüfungsnachweis: {}. Filterleistung oder Austauschgrenze werden nicht bewertet.", findings.trim(), survey.trim())))
        } else {
            filter.status(CheckStatus::UnverifiedBasis).explanation(LocalizedCopy::new("Record the filter findings, including missing, blocked or damaged elements where present, and cite the visual survey.", "Filterfeststellungen einschließlich gegebenenfalls fehlender, blockierter oder beschädigter Elemente sowie den Sichtprüfungsnachweis erfassen."))
        }.build());
        let reference = record.and_then(|record| record.fan_power_reference.as_deref()).unwrap_or("");
        let power = record.and_then(|record| record.fan_power_kw);
        let (status, explanation) = if method != Some("method1") { (CheckStatus::UnverifiedBasis, LocalizedCopy::new("Select the documented inspection method to establish applicability.","Das dokumentierte Inspektionsverfahren zur Klärung der Anwendbarkeit auswählen.")) } else { match recorded_measurement(power, reference) {
            RecordedMeasurement::Documented(value) => (CheckStatus::Info, LocalizedCopy::new(format!("Recorded fan electrical power {value} kW. Reference {}. No efficiency limit is assessed.", reference.trim()), format!("Erfasste elektrische Ventilatorleistung {} kW. Nachweis {}. Ein Effizienzgrenzwert wird nicht bewertet.", semio_s_plugin_norm_compliance::german_number(value), reference.trim()))),
            _ => (CheckStatus::UnverifiedBasis, LocalizedCopy::new("Record the inspected fan electrical power in kW and its measurement or calculation reference.", "Die bei der Inspektion erfasste elektrische Ventilatorleistung in kW und ihren Mess- oder Berechnungsnachweis angeben.")),
        }};
        let row_subject = subject_for(format!("ventSystems[id={}].inspectionEvidence.fanPowerKw", vent.id));
        out.push(CheckResult::assess(format!("din16798-17.recorded-fan-power.{}", vent.id), edition, ClauseId::new(edition, "§6.2, §6.4.2.3", "report evidence"), row_subject, LocalizedCopy::new("Recorded fan electrical power", "Erfasste elektrische Ventilatorleistung")).annex(annex).status(status).explanation(explanation).build());
    }

    let Some(record) = record else { return; };
    if vent.system_type == "central_mech" && method != Some("method2") {
        for (key, field, en, de, before, after) in [
            ("ahu", "ahuPressureBeforePa", "Air handling unit pressure", "Druck am Lüftungsgerät", record.ahu_pressure_before_pa, record.ahu_pressure_after_pa),
            ("filter", "filterPressureBeforePa", "Air filter pressure", "Druck am Luftfilter", record.filter_pressure_before_pa, record.filter_pressure_after_pa),
        ] {
            let pair = measured_pressure_pair(before, after, record.method1_pressure_test_reference.as_deref());
            let check = CheckResult::assess(
                format!("din16798-17.central-pressure.{key}.{}", vent.id),
                edition,
                ClauseId::new(edition, "§6.4.2.3, §8", "Method 1 inspection evidence"),
                subject_for(format!("ventSystems[id={}].inspectionEvidence.{field}", vent.id)),
                LocalizedCopy::new(en, de),
            ).annex(annex);
            if matches!(&pair, PressurePair::Absent) { continue; }
            if method != Some("method1") {
                out.push(check.status(CheckStatus::UnverifiedBasis).explanation(LocalizedCopy::new("Select the documented inspection method to establish applicability.","Das dokumentierte Inspektionsverfahren zur Klärung der Anwendbarkeit auswählen.")).build());
                continue;
            }
            out.push(match pair {
                PressurePair::Absent => continue,
                PressurePair::Incomplete => check.status(CheckStatus::UnverifiedBasis).explanation(LocalizedCopy::new(
                    "Record finite upstream and downstream readings in Pa with a common Method 1 test and operating-point reference.",
                    "Endliche Druckwerte vor und nach dem Bauteil in Pa mit einem gemeinsamen Prüf- und Betriebspunktnachweis nach Methode 1 erfassen.",
                )),
                PressurePair::Documented { before_pa, after_pa, change_pa, reference } => {
                    let before_de = semio_s_plugin_norm_compliance::german_number(before_pa);
                    let after_de = semio_s_plugin_norm_compliance::german_number(after_pa);
                    check.informative(Quantity::new(QuantityKind::Pressure, change_pa)).explanation(LocalizedCopy::new(
                        format!("Upstream: {before_pa} Pa. Downstream: {after_pa} Pa. Reported change is downstream minus upstream. Test reference: {reference}."),
                        format!("Vor dem Bauteil: {before_de} Pa. Nach dem Bauteil: {after_de} Pa. Druckänderung aus dem Wert nach abzüglich dem Wert vor dem Bauteil. Prüfnachweis: {reference}."),
                    ))
                }
            }.build());
        }
    }
    let sampling = sampling_evidence(
        record.on_site_inspected_scope.as_deref(),
        record.on_site_measurement_count,
        record.on_site_sampling_reference.as_deref(),
    );
    let sampling = match sampling {
        SamplingEvidence::Absent => None,
        SamplingEvidence::Incomplete => Some((CheckStatus::UnverifiedBasis, LocalizedCopy::new(
            "Record the building parts or components inspected, the number of measurements performed and the inspection reference.",
            "Die geprüften Gebäudeteile oder Komponenten, die Anzahl durchgeführter Messungen und den Inspektionsnachweis erfassen.",
        ))),
        SamplingEvidence::Documented { scope, count, reference } => Some((CheckStatus::Info, LocalizedCopy::new(
            format!("Inspected scope: {scope}. Measurements performed: {count}. Inspection reference: {reference}."),
            format!("Geprüfter Umfang: {scope}. Durchgeführte Messungen: {count}. Inspektionsnachweis: {reference}."),
        ))),
    };
    if let Some((status, explanation)) = sampling {
        out.push(check("on-site-sampling", "§5.5, §8", LocalizedCopy::new("On-site inspection sampling", "Stichprobe der Vor-Ort-Inspektion"), status == CheckStatus::Info)
            .explanation(explanation).build());
    }
    if matches!(vent.system_type.as_str(), "central_mech" | "decentral_mech") && method != Some("method2") {
        let evidence = record.fan_performance_test_reference.as_deref().unwrap_or("").trim();
        if !evidence.is_empty() {
            let sfp = specific_fan_power(
                recorded_measurement(record.fan_power_kw, record.fan_power_reference.as_deref().unwrap_or("")),
                recorded_measurement(record.supply_airflow_m3_h, &record.supply_airflow_reference),
                recorded_measurement(record.extract_airflow_m3_h, &record.extract_airflow_reference),
                evidence,
            );
            let measurement = CheckResult::assess(
                format!("din16798-17.inspected-sfp.{}", vent.id), edition,
                ClauseId::new(edition, "§6.2, §6.4.2.3 / CEN/TR 16798-18 §6", "inspection operating point"),
                subject_for(format!("ventSystems[id={}].inspectionEvidence.fanPerformanceTestReference", vent.id)),
                LocalizedCopy::new("Specific fan power at the inspected operating point", "Spezifische Ventilatorleistung am geprüften Betriebspunkt"),
            ).annex(annex);
            if method != Some("method1") {
                out.push(measurement.status(CheckStatus::UnverifiedBasis).explanation(LocalizedCopy::new("Select the documented inspection method to establish applicability.","Das dokumentierte Inspektionsverfahren zur Klärung der Anwendbarkeit auswählen.")).build());
            } else { out.push(match sfp {
                Some(value) => measurement.informative(Quantity::new(QuantityKind::FanPower, value)).explanation(LocalizedCopy::new(
                    format!("Total electrical fan power divided by the greater of the documented supply and extract airflows at the same operating point. Test reference {}.", evidence),
                    format!("Gesamte elektrische Ventilatorleistung geteilt durch den größeren der nachgewiesenen Zu- und Abluftvolumenströme am selben Betriebspunkt. Prüfnachweis {}.", evidence),
                )),
                None => measurement.status(CheckStatus::UnverifiedBasis).explanation(LocalizedCopy::new(
                    "Record positive total electrical power and both direction totals with their references at the same operating point. Use a documented zero for a direction without fans.",
                    "Positive elektrische Gesamtleistung und beide Richtungsvolumenströme mit Nachweisen am selben Betriebspunkt erfassen. Für eine Richtung ohne Ventilator eine nachgewiesene Null eingeben.",
                )),
            }.build()); }
        }
    }
    if method != Some("method2") { for (key, field, en, de, flow, reference) in [
        ("supply", "supplyAirflowM3H", "Recorded AHU supply airflow", "Erfasster RLT-Zuluftvolumenstrom", record.supply_airflow_m3_h, record.supply_airflow_reference.as_str()),
        ("extract", "extractAirflowM3H", "Recorded AHU extract airflow", "Erfasster RLT-Abluftvolumenstrom", record.extract_airflow_m3_h, record.extract_airflow_reference.as_str()),
    ] {
        let measured = recorded_measurement(flow, reference);
        if matches!(&measured, RecordedMeasurement::Absent) { continue; }
        let (status, explanation) = if method != Some("method1") { (CheckStatus::UnverifiedBasis, LocalizedCopy::new("Select the documented inspection method to establish applicability.","Das dokumentierte Inspektionsverfahren zur Klärung der Anwendbarkeit auswählen.")) } else { match measured {
            RecordedMeasurement::Absent => continue,
            RecordedMeasurement::Incomplete => (CheckStatus::UnverifiedBasis, LocalizedCopy::new(
                "Record the total airflow in m³/h and cite its measurement or calculation.",
                "Gesamtvolumenstrom in m³/h und den zugehörigen Mess- oder Berechnungsnachweis erfassen.",
            )),
            RecordedMeasurement::Documented(value) => (CheckStatus::Info, LocalizedCopy::new(
                &format!("Total airflow {value} m³/h. Reference {}", reference.trim()),
                &format!("Gesamtvolumenstrom {} m³/h. Nachweis {}", semio_s_plugin_norm_compliance::german_number(value), reference.trim()),
            )),
        }};
        let row_subject = subject_for(format!("ventSystems[id={}].inspectionEvidence.{field}", vent.id));
        out.push(CheckResult::assess(
            format!("din16798-17.recorded-airflow.{key}.{}", vent.id),
            edition,
            ClauseId::new(edition, "§6.2, §6.4.2.3", "report evidence"),
            row_subject,
            LocalizedCopy::new(en, de),
        ).annex(annex).status(status).explanation(explanation).build());
    }}

}

#[cfg(test)]
mod tests {
    use super::{refrigeration_parameters_visible, RecordedMeasurement, recorded_measurement, operating_periods_complete, filter_findings_complete, heat_exchanger_complete, filter_maintenance_complete, filter_monitoring_complete, gas_mitigation_complete, documentation_review_complete, air_terminals_complete, specific_fan_power};

    #[test]
    fn refrigeration_parameters_match_neutral_vectors() {
        for row in include_str!("refrigeration-parameters.tsv").lines().skip(1) { let c: Vec<_> = row.split('\t').collect(); assert_eq!(refrigeration_parameters_visible(Some(c[0]), c[1], c[2], c[3]), c[4] == "info", "{row}"); }
    }

    #[test]
    fn air_terminal_inspection_matches_shared_vectors() {
        for line in include_str!("air-terminals.tsv").lines().skip(1) { let c: Vec<_> = line.split('\t').collect(); assert_eq!(if air_terminals_complete(c[1],c[2],c[3],c[4],c[5],c[6]) { "info" } else { "unverified" },c[7],"{}",c[0]); }
    }

    #[test]
    fn documentation_review_matches_shared_vectors() {
        for line in include_str!("documentation-review.tsv").lines().skip(1) { let c: Vec<_> = line.split('\t').collect(); assert_eq!(if documentation_review_complete(c[1],c[2],c[3],c[4]) { "info" } else { "unverified" },c[5],"{}",c[0]); }
    }

    #[test]
    fn gas_mitigation_matches_shared_vectors() {
        for line in include_str!("gas-mitigation.tsv").lines().skip(1) { let c: Vec<_> = line.split('\t').collect(); assert_eq!(if gas_mitigation_complete(c[1],c[2],c[3],c[4]) { "info" } else { "unverified" },c[5],"{}",c[0]); }
    }

    #[test]
    fn filter_monitoring_matches_shared_vectors() {
        for line in include_str!("filter-monitoring.tsv").lines().skip(1) { let c: Vec<_> = line.split('\t').collect(); assert_eq!(if filter_monitoring_complete(c[1],c[2],c[3],c[4],c[5]) { "info" } else { "unverified" },c[6],"{}",c[0]); }
    }

    #[test]
    fn filter_maintenance_matches_shared_vectors() {
        for line in include_str!("filter-maintenance.tsv").lines().skip(1) { let c: Vec<_> = line.split('\t').collect(); assert_eq!(if filter_maintenance_complete(c[1],c[2],c[3],c[4]) { "info" } else { "unverified" },c[5],"{}",c[0]); }
    }

    #[test]
    fn heat_exchanger_scope_matches_shared_vectors() {
        for line in include_str!("heat-exchanger.tsv").lines().skip(1) { let c: Vec<_> = line.split('\t').collect(); assert_eq!(if heat_exchanger_complete(c[1],c[2],c[3],c[4],c[5]) { "info" } else { "unverified" },c[6],"{}",c[0]); }
    }

    #[test]
    fn inspected_sfp_matches_independent_shared_vectors() {
        for row in include_str!("sfp-operating-point.tsv").lines().skip(1) {
            let v: Vec<_> = row.split('\t').collect();
            let cited = |column| if v[column] == "yes" { "documented" } else { "" };
            let measure = |value: usize, reference: usize| recorded_measurement(v[value].parse().ok(), cited(reference));
            let computed = specific_fan_power(measure(1, 4), measure(2, 5), measure(3, 6), cited(7));
            if let Ok(expected) = v[8].parse::<f64>() {
                assert!((computed.unwrap() - expected).abs() < 1e-10, "{row}");
            } else {
                assert_eq!(computed, None, "{row}");
            }
        }
    }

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

#[cfg(test)]
mod method2_level1_tests {
    use super::*;

    #[test]
    fn documented_level1_matches_neutral_vectors() {
        for row in include_str!("method2-level1.tsv").lines().skip(1) {
            let c: Vec<_> = row.split('\t').collect();
            assert_eq!(method2_level1_complete(c[0],c[1],c[2],c[3],c[4],c[5]), c[6] == "true", "{row}");
        }
    }
}
