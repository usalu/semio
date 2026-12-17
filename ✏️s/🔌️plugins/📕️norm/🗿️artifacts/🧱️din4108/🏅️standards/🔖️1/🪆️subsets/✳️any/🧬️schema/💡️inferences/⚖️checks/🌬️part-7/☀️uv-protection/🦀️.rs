//! ☀️ Documented installed protection against UV exposure.
//! 🔗️ https://www.baunormenlexikon.de/norm/din-4108-7/b03b5034-2a8d-4e24-ac40-4369ee2b8751

use semio_s_plugin_norm_compliance::design_case::{CaseCatalogue, CaseEntry, DesignCase, InputChoice, InputSpec};
use semio_s_plugin_norm_compliance::{AnnexChoice, CheckResult, CheckStatus, ClauseId, LocalizedCopy, SubjectRef, UnitId};
#[path = "model.rs"]
mod model;
pub(crate) const ENTRY: &str = "DINL-06";
const STANDARD: &str = "DIN 4108-7:2026-04";
const KEYS: &[&str] = &["uv_detail", "uv_observation", "uv_product_basis", "uv_condition", "uv_exposure_days", "uv_limit_days"];
const CHOICES: &[InputChoice] = &[
    InputChoice::new("unknown", "Unverified", "Ungeprüft"),
    InputChoice::new("covered", "Installed covering protects the assessed interval", "Ausgeführte Bekleidung schützt im bewerteten Zeitraum"),
    InputChoice::new("other-protection", "Other installed protection covers the assessed interval", "Anderer ausgeführter Schutz wirkt im bewerteten Zeitraum"),
    InputChoice::new("exposed", "Unprotected UV exposure during the assessed interval", "Ungeschützte UV-Belastung im bewerteten Zeitraum"),
    InputChoice::new("planned", "Protection planned but not verified installed", "Schutz geplant, Ausführung nicht nachgewiesen"),
];
const INPUTS: &[InputSpec] = &[
    InputSpec::text(KEYS[0], "Identified airtight membrane or adhesive", "Bezeichnete Luftdichtheitsbahn oder Klebung").scope(ENTRY),
    InputSpec::text(KEYS[1], "Observation or exposure-log reference for the assessed interval", "Beobachtungs- oder Expositionsnachweis für den bewerteten Zeitraum").scope(ENTRY),
    InputSpec::text(KEYS[2], "Applicable product UV-exposure instruction reference", "Nachweis der anwendbaren Produktangabe zur UV-Belastung").scope(ENTRY),
    InputSpec::choice(KEYS[3], "Observed protection during the assessed interval", "Beobachteter Schutz im bewerteten Zeitraum", CHOICES).scope(ENTRY),
    InputSpec::number(KEYS[4], "Documented unprotected UV-exposure duration", "Dokumentierte ungeschützte UV-Belastungsdauer", UnitId::Day).scope(ENTRY),
    InputSpec::number(KEYS[5], "Product-specific permitted UV-exposure duration", "Produktspezifisch zulässige UV-Belastungsdauer", UnitId::Day).scope(ENTRY),
];
pub(crate) struct UvProtectionCases;
impl CaseCatalogue for UvProtectionCases {
    fn entries() -> Vec<CaseEntry> {
        vec![CaseEntry { id: ENTRY, part: STANDARD, clause: "8.1", en: "UV protection of airtight materials", de: "UV-Schutz luftdichter Materialien", inputs: KEYS, geometry: None }]
    }
    fn vocabulary() -> &'static [InputSpec] { INPUTS }
    fn evaluate(_: &CaseEntry, annex: AnnexChoice, case: &DesignCase) -> Vec<CheckResult> {
        let text = |index: usize| case.values.texts.get(KEYS[index]).map_or("", String::as_str);
        let number = |index: usize| case.values.numbers.get(KEYS[index]).copied();
        let outcome = model::classify(text(0), text(1), text(2), text(3), number(4), number(5));
        let (status, explanation) = match outcome {
            model::Outcome::Protected => (CheckStatus::Pass, LocalizedCopy::new("The observation records installed protection for the assessed interval. Product suitability and the airtight assembly remain unverified.", "Der Nachweis dokumentiert ausgeführten Schutz für den bewerteten Zeitraum. Produkteignung und Luftdichtheitsaufbau bleiben ungeprüft.")),
            model::Outcome::Within => (CheckStatus::Pass, LocalizedCopy::new("The recorded UV exposure does not exceed this product’s documented duration limit. Other application conditions and the airtight assembly remain unverified.", "Die dokumentierte UV-Belastung überschreitet die angegebene zulässige Dauer dieses Produkts nicht. Weitere Anwendungsbedingungen und der Luftdichtheitsaufbau bleiben ungeprüft.")),
            model::Outcome::Exceeded => (CheckStatus::Fail, LocalizedCopy::new("The recorded UV exposure exceeds this product’s documented duration limit. Assess the affected material and replacement with the responsible designer.", "Die dokumentierte UV-Belastung überschreitet die angegebene zulässige Dauer dieses Produkts. Betroffenes Material und Austausch mit der verantwortlichen Planung bewerten.")),
            model::Outcome::Unknown => (CheckStatus::UnverifiedBasis, LocalizedCopy::new("Identify the material and document actual installed protection or the observed exposure and its product-specific limit. A proposed covering is not installed protection.", "Material bezeichnen und ausgeführten Schutz oder beobachtete Belastung mit produktspezifischer Grenze nachweisen. Eine geplante Bekleidung ist kein ausgeführter Schutz.")),
        };
        vec![CheckResult::assess(format!("din4108-7.uv-protection.{}", case.id), STANDARD, ClauseId::new("DIN 4108-7", "7", "8.1"), SubjectRef::new(&case.id, format!("cases[id={}].{}", case.id, KEYS[0]), LocalizedCopy::new("Airtight material", "Luftdichtes Material")), LocalizedCopy::new("UV protection evidence", "UV-Schutznachweis")).annex(annex).status(status).explanation(explanation).build()]
    }
}
