//! 🧷️ DIN 4108-11:2026-08 scope and case-specific laboratory evidence.
//! @see https://www.dinmedia.de/de/norm/din-4108-11/402333490

use semio_s_plugin_norm_compliance::design_case::{CaseCatalogue, CaseEntry, DesignCase, InputChoice, InputSpec};
use semio_s_plugin_norm_compliance::{AnnexChoice, CheckResult, CheckStatus, ClauseId, LocalizedCopy, SubjectRef};

const BOND_ENTRY: &str = "DINB-01";

#[path = "ageing.rs"]
mod ageing;
const STANDARD: &str = "DIN 4108-11:2026-08";
const KEYS: &[&str] = &["bond_assembly", "bond_product", "bond_substrate", "bond_adhesive_kind", "bond_airtight_layer", "bond_uv_exposure", "bond_weather_exposure", "bond_laboratory", "bond_report", "bond_methods", "bond_results"];
const YES_NO_UNKNOWN: &[InputChoice] = &[InputChoice::new("yes", "Yes", "Ja"), InputChoice::new("no", "No", "Nein"), InputChoice::new("unknown", "Unconfirmed", "Unbestätigt")];
const INPUTS: &[InputSpec] = &[
    InputSpec::text("bond_assembly", "Specific assembly or junction", "Konkreter Aufbau oder Anschluss").scope(BOND_ENTRY),
    InputSpec::text("bond_product", "Adhesive product and identification", "Klebeprodukt und Kennzeichnung").scope(BOND_ENTRY),
    InputSpec::text("bond_substrate", "Bonded substrates and preparation", "Verklebte Untergründe und Vorbereitung").scope(BOND_ENTRY),
    InputSpec::choice("bond_adhesive_kind", "Adhesive type", "Art des Klebeprodukts", &[InputChoice::new("tape", "Adhesive tape", "Klebeband"), InputChoice::new("paste", "Adhesive mass", "Klebemasse"), InputChoice::new("other", "Other", "Andere"), InputChoice::new("unknown", "Unconfirmed", "Unbestätigt")]).scope(BOND_ENTRY),
    InputSpec::choice("bond_airtight_layer", "Used to establish an airtight layer", "Zur Herstellung einer Luftdichtheitsschicht verwendet", YES_NO_UNKNOWN).scope(BOND_ENTRY),
    InputSpec::choice("bond_uv_exposure", "Permanent UV exposure", "Dauerhafte UV-Belastung", YES_NO_UNKNOWN).scope(BOND_ENTRY),
    InputSpec::choice("bond_weather_exposure", "Permanent weather exposure", "Dauerhafte Witterungsbelastung", YES_NO_UNKNOWN).scope(BOND_ENTRY),
    InputSpec::text("bond_laboratory", "Testing laboratory", "Prüflabor").scope(BOND_ENTRY),
    InputSpec::text("bond_report", "Laboratory report reference", "Prüfbericht oder Referenz").scope(BOND_ENTRY),
    InputSpec::text("bond_methods", "Test methods and specimen preparation", "Prüfverfahren und Probekörpervorbereitung").scope(BOND_ENTRY),
    InputSpec::text("bond_results", "Recorded results and assessment basis", "Dokumentierte Ergebnisse und Bewertungsgrundlage").scope(BOND_ENTRY),
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum BondScope { InScope, OutOfScope, Unconfirmed }

fn bond_scope(kind: &str, layer: &str, uv: &str, weather: &str) -> BondScope {
    if kind == "other" || layer == "no" || uv == "yes" || weather == "yes" { return BondScope::OutOfScope; }
    if ["tape", "paste"].contains(&kind) && layer == "yes" && uv == "no" && weather == "no" { BondScope::InScope } else { BondScope::Unconfirmed }
}

/// 🧷️ A specific construction, product and substrate, with laboratory evidence held for review.
/// 🧷️ Catalogue for airtight-layer bonding and ageing evidence.
pub struct Din4108BondCases;

impl Din4108BondCases {
    /// 📑️ Return whether this case belongs to the airtight bond catalogue.
    pub fn contains(id: &str) -> bool { matches!(id, BOND_ENTRY | ageing::ENTRY) }
}

impl CaseCatalogue for Din4108BondCases {
    fn entries() -> Vec<CaseEntry> {
        vec![CaseEntry { id: BOND_ENTRY, part: STANDARD, clause: "1 / 5", en: "Airtight-layer bond laboratory evidence", de: "Laborprüfung einer Verklebung der Luftdichtheitsschicht", inputs: KEYS, geometry: None }, ageing::entry()]
    }
    fn vocabulary() -> &'static [InputSpec] {
        static SPECS: std::sync::OnceLock<Vec<InputSpec>> = std::sync::OnceLock::new();
        SPECS.get_or_init(|| INPUTS.iter().chain(ageing::INPUTS).copied().collect())
    }
    fn evaluate(entry: &CaseEntry, annex: AnnexChoice, case: &DesignCase) -> Vec<CheckResult> {
        if entry.id == ageing::ENTRY { return ageing::evaluate(annex, case); }
        let text = |key: &str| case.values.texts.get(key).map_or("", String::as_str);
        let scope = bond_scope(text("bond_adhesive_kind"), text("bond_airtight_layer"), text("bond_uv_exposure"), text("bond_weather_exposure"));
        let missing = ["bond_assembly", "bond_product", "bond_substrate", "bond_laboratory", "bond_report", "bond_methods", "bond_results"].iter().any(|key| text(key).trim().is_empty());
        let (status, explanation) = match scope {
            BondScope::OutOfScope => (CheckStatus::UnverifiedBasis, LocalizedCopy::new("This specific use falls outside the stated scope of DIN 4108-11:2026-08; no durability verdict is made.", "Diese konkrete Anwendung liegt außerhalb des angegebenen Anwendungsbereichs der DIN 4108-11:2026-08; die Dauerhaftigkeit wird nicht bewertet.")),
            BondScope::Unconfirmed => (CheckStatus::UnverifiedBasis, LocalizedCopy::new("Confirm the adhesive type, airtight-layer application and permanent UV and weather exposure before assigning this standard.", "Klebeprodukt, Anwendung an der Luftdichtheitsschicht sowie dauerhafte UV- und Witterungsbelastung vor der Zuordnung der Norm bestätigen.")),
            BondScope::InScope if missing => (CheckStatus::UnverifiedBasis, LocalizedCopy::new("Identify the assembly, product and substrates and provide the laboratory, report, methods and results; durability remains unverified.", "Aufbau, Produkt und Untergründe sowie Labor, Prüfbericht, Verfahren und Ergebnisse angeben; die Dauerhaftigkeit bleibt ungeprüft.")),
            BondScope::InScope => (CheckStatus::UnverifiedBasis, LocalizedCopy::new("Laboratory evidence is recorded for this assembly, product and substrates. Applicable tests and minimum durability requirements have not been evaluated.", "Für diesen Aufbau, dieses Produkt und diese Untergründe ist ein Labornachweis erfasst. Maßgebende Prüfungen und Mindestanforderungen an die Dauerhaftigkeit wurden nicht bewertet.")),
        };
        let title = LocalizedCopy::new("Airtight-layer bond durability evidence", "Dauerhaftigkeitsnachweis der Verklebung der Luftdichtheitsschicht");
        let subject = SubjectRef::new(&case.id, format!("cases[id={}].bond_report", case.id), title.clone());
        vec![CheckResult::assess(format!("din4108-11.bond.{}", case.id), STANDARD, ClauseId::new("DIN 4108-11", "1 / 5", entry.clause), subject, title).annex(annex).status(status).explanation(explanation).build()]
    }
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
