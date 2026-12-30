//! ✅️ Records the construction-stage evidence recommended by DIN 4108-7:2026-04 Annex B.

use super::STANDARD;
use semio_s_plugin_norm_compliance::design_case::{CaseEntry, DesignCase, InputChoice, InputSpec};
use semio_s_plugin_norm_compliance::{AnnexChoice, CheckResult, CheckStatus, ClauseId, LocalizedCopy, SubjectRef};

pub(super) const ENTRY: CaseEntry = CaseEntry {
    id: "DINL-02", part: STANDARD, clause: "Annex B",
    en: "Airtightness checks during construction", de: "Luftdichtheitsprüfungen während der Bauausführung",
    inputs: &["quality_visual_access", "quality_visual", "quality_measurement_access", "quality_measurement"], geometry: None,
};

const ACCESS_CHOICES: &[InputChoice] = &[
    InputChoice::new("unknown", "Unconfirmed", "Unbestätigt"),
    InputChoice::new("accessible", "Finished and still visible and accessible", "Fertiggestellt, noch sichtbar und zugänglich"),
    InputChoice::new("covered", "Already covered", "Bereits verdeckt"),
];

pub(super) const INPUTS: &[InputSpec] = &[
    InputSpec::choice("quality_visual_access", "Airtight layer during visual inspection", "Luftdichtheitsebene bei der Sichtprüfung", ACCESS_CHOICES).example_text("unknown").scope("DINL-02"),
    InputSpec::text("quality_visual", "Visual inspection reference", "Verweis auf die Sichtprüfung").scope("DINL-02"),
    InputSpec::choice("quality_measurement_access", "Airtight layer during the measurement", "Luftdichtheitsebene bei der Messung", ACCESS_CHOICES).example_text("unknown").scope("DINL-02"),
    InputSpec::text("quality_measurement", "Construction-stage air permeability measurement reference", "Verweis auf die baubegleitende Luftdurchlässigkeitsmessung").scope("DINL-02"),
];

pub(super) fn verified_at_accessible_stage(access: &str, reference: &str) -> bool {
    access == "accessible" && !reference.trim().is_empty()
}

pub(super) fn evaluate(annex: AnnexChoice, case: &DesignCase) -> Vec<CheckResult> {
    let text = |key| case.values.texts.get(key).map_or("", String::as_str);
    [(INPUTS[0], INPUTS[1]), (INPUTS[2], INPUTS[3])].into_iter().map(|(access, input)| {
        let title = LocalizedCopy::new(input.en, input.de);
        let subject = SubjectRef::new(&case.id, format!("cases[id={}].{}", case.id, input.key), title.clone());
        let documented = verified_at_accessible_stage(text(access.key), text(input.key));
        let copy = if documented {
            LocalizedCopy::new("A record is referenced for the completed, accessible airtight layer.", "Ein Nachweis für die fertiggestellte, zugängliche Luftdichtheitsebene ist angegeben.")
        } else {
            LocalizedCopy::new("Record when the completed airtight layer was accessible and provide the verification reference.", "Prüfzeitpunkt mit zugänglicher, fertiggestellter Luftdichtheitsebene und Nachweisverweis erfassen.")
        };
        CheckResult::assess(format!("din4108-7.quality.{}.{}", input.key, case.id), STANDARD, ClauseId::new("DIN 4108-7", "Annex B", "B"), subject, title)
            .annex(annex).status(if documented { CheckStatus::Info } else { CheckStatus::UnverifiedBasis }).explanation(copy).build()
    }).collect()
}

