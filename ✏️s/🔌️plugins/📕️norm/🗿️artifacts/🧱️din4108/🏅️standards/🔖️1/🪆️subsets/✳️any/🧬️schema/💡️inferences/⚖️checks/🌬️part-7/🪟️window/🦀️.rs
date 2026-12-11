//! 🪟️ Documented masonry window reveal smooth-coat sequence.
//! @see https://www.baunormenlexikon.de/norm/din-4108-7/b03b5034-2a8d-4e24-ac40-4369ee2b8751

use semio_s_plugin_norm_compliance::design_case::{CaseCatalogue, CaseEntry, DesignCase, InputChoice, InputSpec};
use semio_s_plugin_norm_compliance::{AnnexChoice, CheckResult, CheckStatus, ClauseId, LocalizedCopy, SubjectRef};

pub(crate) const ENTRY: &str = "DINL-04";
const STANDARD: &str = "DIN 4108-7:2026-04";
const KEYS: &[&str] = &["window_reveal_detail", "window_reveal_evidence", "window_reveal_sequence", "window_perimeter_evidence", "window_perimeter_seal"];
const CHOICES: &[InputChoice] = &[
    InputChoice::new("unknown", "Unverified", "Ungeprüft"),
    InputChoice::new("before", "Smooth coat before window installation", "Glattstrich vor Fenstereinbau"),
    InputChoice::new("after", "Smooth coat after window installation", "Glattstrich nach Fenstereinbau"),
];
const PERIMETER: &[InputChoice] = &[
    InputChoice::new("unknown", "Unverified", "Ungeprüft"),
    InputChoice::new("complete", "Airtight around the full perimeter", "Umlaufend luftdicht"),
    InputChoice::new("incomplete", "Perimeter airtightness incomplete", "Umlaufende Luftdichtheit unvollständig"),
];
const INPUTS: &[InputSpec] = &[
    InputSpec::text("window_reveal_detail", "Masonry window reveal with smooth coat", "Fensterlaibung im Mauerwerk mit Glattstrich").scope(ENTRY),
    InputSpec::text("window_reveal_evidence", "Construction sequence evidence reference", "Nachweisreferenz zum Bauablauf").scope(ENTRY),
    InputSpec::choice("window_reveal_sequence", "Documented smooth coat sequence", "Dokumentierte Reihenfolge des Glattstrichs", CHOICES).scope(ENTRY),
    InputSpec::text("window_perimeter_evidence", "Window connection inspection evidence reference", "Nachweisreferenz zur Prüfung des Fensteranschlusses").scope(ENTRY),
    InputSpec::choice("window_perimeter_seal", "Interior window connection airtight around perimeter", "Raumseitiger Fensteranschluss umlaufend luftdicht", PERIMETER).scope(ENTRY),
];

fn sequence_status(detail: &str, evidence: &str, sequence: &str) -> CheckStatus {
    match (detail.trim().is_empty(), evidence.trim().is_empty(), sequence) {
        (false, false, "before") => CheckStatus::Pass,
        (false, false, "after") => CheckStatus::Fail,
        _ => CheckStatus::UnverifiedBasis,
    }
}

fn perimeter_status(detail: &str, evidence: &str, perimeter: &str) -> CheckStatus {
    sequence_status(detail, evidence, match perimeter { "complete" => "before", "incomplete" => "after", _ => "unknown" })
}

/// 🪟️ Assessment of a documented masonry window reveal with smooth coat.
pub(crate) struct WindowRevealCases;
impl CaseCatalogue for WindowRevealCases {
    fn entries() -> Vec<CaseEntry> {
        vec![CaseEntry { id: ENTRY, part: STANDARD, clause: "9.4.2", en: "Masonry window reveal smooth-coat sequence", de: "Reihenfolge des Glattstrichs bei Fensterlaibungen im Mauerwerk", inputs: KEYS, geometry: None }]
    }
    fn vocabulary() -> &'static [InputSpec] { INPUTS }
    fn evaluate(_: &CaseEntry, annex: AnnexChoice, case: &DesignCase) -> Vec<CheckResult> {
        let text = |key| case.values.texts.get(key).map_or("", String::as_str);
        let status = sequence_status(text(KEYS[0]), text(KEYS[1]), text(KEYS[2]));
        let explanation = match status {
            CheckStatus::Pass => LocalizedCopy::new("The evidence records application of the smooth coat before window installation.", "Der Nachweis dokumentiert den Auftrag des Glattstrichs vor dem Fenstereinbau."),
            CheckStatus::Fail => LocalizedCopy::new("The evidence records application of the smooth coat after window installation.", "Der Nachweis dokumentiert den Auftrag des Glattstrichs nach dem Fenstereinbau."),
            _ => LocalizedCopy::new("Identify the masonry window reveal and record the construction sequence with an evidence reference.", "Fensterlaibung im Mauerwerk angeben und die Bauabfolge mit Nachweisreferenz erfassen."),
        };
        let title = LocalizedCopy::new("Smooth coat before window installation", "Glattstrich vor Fenstereinbau");
        let subject = SubjectRef::new(&case.id, format!("cases[id={}].window_reveal_sequence", case.id), title.clone());
        let perimeter_status = perimeter_status(text(KEYS[0]), text(KEYS[3]), text(KEYS[4]));
        let perimeter_title = LocalizedCopy::new("Interior window connection airtight around perimeter", "Raumseitiger Fensteranschluss umlaufend luftdicht");
        let perimeter_subject = SubjectRef::new(&case.id, format!("cases[id={}].window_perimeter_seal", case.id), perimeter_title.clone());
        let perimeter_explanation = match perimeter_status {
            CheckStatus::Pass => LocalizedCopy::new("The evidence records an airtight interior connection around the full window perimeter. Overall envelope airtightness is not assessed.", "Der Nachweis dokumentiert den umlaufend luftdichten raumseitigen Anschluss. Die Luftdichtheit der gesamten Gebäudehülle wird nicht bewertet."),
            CheckStatus::Fail => LocalizedCopy::new("The evidence records an incomplete airtight interior connection around the window perimeter.", "Der Nachweis dokumentiert einen unvollständig luftdichten raumseitigen Fensteranschluss."),
            _ => LocalizedCopy::new("Identify the window and record the interior perimeter inspection with an evidence reference.", "Fenster angeben und die Prüfung des raumseitigen Anschlusses mit Nachweisreferenz erfassen."),
        };
        vec![CheckResult::assess(format!("din4108-7.window-sequence.{}", case.id), STANDARD, ClauseId::new("DIN 4108-7", "9.4.2", "window reveal"), subject, title)
            .annex(annex).status(status).explanation(explanation).build(),
            CheckResult::assess(format!("din4108-7.window-perimeter.{}", case.id), STANDARD, ClauseId::new("DIN 4108-7", "9.4.1", "window connection"), perimeter_subject, perimeter_title)
            .annex(annex).status(perimeter_status).explanation(perimeter_explanation).build()]
    }
}
