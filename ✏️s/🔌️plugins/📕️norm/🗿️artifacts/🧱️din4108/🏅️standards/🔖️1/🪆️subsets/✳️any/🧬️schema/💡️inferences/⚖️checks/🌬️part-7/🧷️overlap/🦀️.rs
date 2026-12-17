//! 🧷️ Documented installed membrane overlap.
//! 🔗️ https://www.baunormenlexikon.de/norm/din-4108-7/b03b5034-2a8d-4e24-ac40-4369ee2b8751

use semio_s_plugin_norm_compliance::design_case::{CaseCatalogue, CaseEntry, DesignCase, InputChoice, InputSpec};
use semio_s_plugin_norm_compliance::{AnnexChoice, CheckResult, CheckStatus, ClauseId, LocalizedCopy, SubjectRef};
#[path = "model.rs"]
mod model;
pub(crate) const ENTRY: &str = "DINL-07";
const STANDARD: &str = "DIN 4108-7:2026-04";
const KEYS: &[&str] = &["overlap_detail", "overlap_inspection", "overlap_method", "overlap_finding", "overlap_method_detail"];
const METHODS: &[InputChoice] = &[
    InputChoice::new("unknown", "Unverified", "Ungeprüft"),
    InputChoice::new("tape", "Adhesive tape", "Klebeband"),
    InputChoice::new("adhesive", "Adhesive compound", "Klebemasse"),
    InputChoice::new("weld", "Welded", "Verschweißt"),
    InputChoice::new("other", "Other documented method", "Anderes dokumentiertes Verfahren"),
];
const FINDINGS: &[InputChoice] = &[
    InputChoice::new("unknown", "Unverified", "Ungeprüft"),
    InputChoice::new("planned", "Planned but not inspected", "Geplant, aber nicht geprüft"),
    InputChoice::new("complete", "Installed overlap inspected airtight", "Ausgeführte Überlappung luftdicht geprüft"),
    InputChoice::new("incomplete", "Installed overlap incomplete or leaking", "Ausgeführte Überlappung unvollständig oder undicht"),
];
const INPUTS: &[InputSpec] = &[
    InputSpec::text(KEYS[0], "Identified membrane overlap", "Bezeichnete Bahnenüberlappung").scope(ENTRY),
    InputSpec::text(KEYS[1], "Installed overlap inspection reference", "Prüfnachweis der ausgeführten Überlappung").scope(ENTRY),
    InputSpec::choice(KEYS[2], "Documented installed method", "Dokumentiertes Ausführungsverfahren", METHODS).scope(ENTRY),
    InputSpec::text(KEYS[4], "Description of other installed method", "Beschreibung eines anderen Ausführungsverfahrens").scope(ENTRY),
    InputSpec::choice(KEYS[3], "Inspection finding", "Prüfbefund", FINDINGS).scope(ENTRY),
];
pub(crate) struct OverlapCases;
impl CaseCatalogue for OverlapCases {
    fn entries() -> Vec<CaseEntry> {
        vec![CaseEntry { id: ENTRY, part: STANDARD, clause: "9.2.1", en: "Installed airtight membrane overlap", de: "Ausgeführte luftdichte Bahnenüberlappung", inputs: KEYS, geometry: None }]
    }
    fn vocabulary() -> &'static [InputSpec] { INPUTS }
    fn evaluate(_: &CaseEntry, annex: AnnexChoice, case: &DesignCase) -> Vec<CheckResult> {
        let text = |key| case.values.texts.get(key).map_or("", String::as_str);
        let (status, explanation) = match model::classify(text(KEYS[0]), text(KEYS[1]), text(KEYS[2]), text(KEYS[4]), text(KEYS[3])) {
            model::Outcome::Pass => (CheckStatus::Pass, LocalizedCopy::new("The recorded inspection identifies an airtight installed overlap. This does not assess the whole envelope or long-term durability.", "Die dokumentierte Prüfung weist eine luftdicht ausgeführte Überlappung aus. Die gesamte Gebäudehülle und die Dauerhaftigkeit werden nicht bewertet.")),
            model::Outcome::Fail => (CheckStatus::Fail, LocalizedCopy::new("The recorded inspection identifies an incomplete or leaking overlap.", "Die dokumentierte Prüfung weist eine unvollständige oder undichte Überlappung aus.")),
            model::Outcome::Unknown => (CheckStatus::UnverifiedBasis, LocalizedCopy::new("Identify the overlap and record the installed method and inspection evidence. Tape, adhesive and welding are examples; other documented methods are possible.", "Überlappung bezeichnen und Ausführungsverfahren sowie Prüfnachweis erfassen. Klebeband, Klebemasse und Verschweißen sind Beispiele; andere dokumentierte Verfahren sind möglich.")),
        };
        let title = LocalizedCopy::new("Installed overlap airtightness", "Luftdichtheit der ausgeführten Überlappung");
        let subject = SubjectRef::new(&case.id, format!("cases[id={}].overlap_finding", case.id), title.clone());
        vec![CheckResult::assess(format!("din4108-7.overlap.{}", case.id), STANDARD, ClauseId::new("DIN 4108-7", "9.2.1", "membrane overlap"), subject, title).annex(annex).status(status).explanation(explanation).build()]
    }
}
