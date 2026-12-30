//! 🧪️ Scope and ageing duration in EN 17990:2025 bond laboratory evidence.
//! @see https://knowledge.bsigroup.com/products/thermal-insulation-and-energy-economy-in-buildings-method-to-determine-the-durability-of-bondings-with-adhesive-tapes-and-adhesive-masses-for-the-establishment-of-airtight-layers-under-climatic-conditions-representative-for-indoor-environments

use semio_s_plugin_norm_compliance::design_case::{CaseEntry, DesignCase, InputChoice, InputSpec};
use semio_s_plugin_norm_compliance::{AnnexChoice, CheckResult, CheckStatus, ClauseId, LocalizedCopy, Quantity, QuantityKind, SubjectRef, UnitId, ndp_common};

pub(super) const ENTRY: &str = "DINB-02";
const DAYS_MIN: &str = "ndp.din4108-11.bond-ageing.days-min";
const STANDARD: &str = "DIN EN 17990:2025-12";
const TITLE: (&str, &str) = ("Bond test ageing evidence", "Alterungsnachweis der Verklebungsprüfung");
const KEYS: &[&str] = &["bond_ageing_source", "bond_ageing_application", "bond_ageing_conditioning", "bond_ageing_days"];
pub(super) const INPUTS: &[InputSpec] = &[
    InputSpec::text(KEYS[0], "Laboratory report and specimen reference", "Prüfbericht und Probekörperreferenz").scope(ENTRY),
    InputSpec::choice(KEYS[1], "Documented application within the EN 17990 scope", "Dokumentierte Anwendung im Geltungsbereich der EN 17990", &[
        InputChoice::new("sheet-overlap", "Flexible airtight sheet overlap", "Überlappung flexibler Luftdichtheitsbahnen"),
        InputChoice::new("flexible-junction", "Flexible airtight sheet at a component or penetration", "Anschluss flexibler Luftdichtheitsbahnen an Bauteile oder Durchdringungen"),
        InputChoice::new("taped-boards", "Airtight sheet material joint sealed with tape", "Luftdichter Plattenstoß mit Klebeband"),
        InputChoice::new("excluded", "Application excluded by EN 17990", "Durch EN 17990 ausgeschlossene Anwendung"),
        InputChoice::new("unknown", "Applicability unconfirmed", "Anwendbarkeit unbestätigt"),
    ]).scope(ENTRY),
    InputSpec::choice(KEYS[2], "Documented test method", "Dokumentiertes Prüfverfahren", &[
        InputChoice::new("aged", "Laboratory test after ageing", "Laborprüfung nach Alterung"),
        InputChoice::new("unaged", "Laboratory test without ageing", "Laborprüfung ohne Alterung"),
        InputChoice::new("field", "On-site test", "Baustellenprüfung"),
        InputChoice::new("unknown", "Test method unconfirmed", "Prüfverfahren unbestätigt"),
    ]).scope(ENTRY),
    InputSpec::number(KEYS[3], "Recorded ageing duration", "Dokumentierte Alterungsdauer", UnitId::Day).scope(ENTRY),
];

#[derive(Clone, Copy, PartialEq, Eq)]
enum Ageing { DurationMet, TooShort, Unaged, OutOfScope, Unknown }

fn classify(source: &str, application: &str, method: &str, days: f64) -> Ageing {
    if source.trim().is_empty() { return Ageing::Unknown; }
    if application == "excluded" || method == "field" { return Ageing::OutOfScope; }
    if !matches!(application, "sheet-overlap" | "flexible-junction" | "taped-boards") { return Ageing::Unknown; }
    match method {
        "unaged" => Ageing::Unaged,
        "aged" if !(days * 86_400.0).is_finite() || days < 0.0 => Ageing::Unknown,
        "aged" if days < ndp_common(DAYS_MIN) => Ageing::TooShort,
        "aged" => Ageing::DurationMet,
        _ => Ageing::Unknown,
    }
}

pub(super) fn entry() -> CaseEntry {
    CaseEntry { id: ENTRY, part: STANDARD, clause: "1", en: TITLE.0, de: TITLE.1, inputs: KEYS, geometry: None }
}

pub(super) fn evaluate(annex: AnnexChoice, case: &DesignCase) -> Vec<CheckResult> {
    let text = |index: usize| case.values.texts.get(KEYS[index]).map_or("", String::as_str);
    let days = case.values.numbers.get(KEYS[3]).copied().unwrap_or(f64::NAN);
    let title = LocalizedCopy::new(TITLE.0, TITLE.1);
    let subject = SubjectRef::new(&case.id, format!("cases[id={}].{}", case.id, KEYS[0]), title.clone());
    let mut check = CheckResult::assess(format!("din4108-11.bond-ageing.{}", case.id), STANDARD, ClauseId::new("EN 17990", "1", "Scope"), subject, title).annex(annex);
    let condition = classify(text(0), text(1), text(2), days);
    if matches!(condition, Ageing::DurationMet | Ageing::TooShort) {
        check = check.informative(Quantity::new(QuantityKind::Time, days * 86_400.0));
    }
    let minimum = || ndp_common(DAYS_MIN);
    let (status, explanation) = match condition {
        Ageing::DurationMet => (CheckStatus::Info, LocalizedCopy::new(format!("The reported ageing lasted at least {} days. Assessment of the test conditions and bond performance is separate.", minimum()), format!("Die dokumentierte Alterung dauerte mindestens {} Tage. Prüfbedingungen und Klebeleistung sind gesondert zu beurteilen.", minimum()))),
        Ageing::TooShort => (CheckStatus::Fail, LocalizedCopy::new(format!("The reported ageing duration is below the {}-day method minimum.", minimum()), format!("Die dokumentierte Alterungsdauer unterschreitet die Mindestdauer des Verfahrens von {} Tagen.", minimum()))),
        Ageing::Unaged => (CheckStatus::Info, LocalizedCopy::new("This is an unaged laboratory result. The duration comparison applies to the aged test.", "Dies ist eine Laborprüfung ohne Alterung. Der Dauervergleich gilt für die Prüfung nach Alterung.")),
        Ageing::OutOfScope => (CheckStatus::UnverifiedBasis, LocalizedCopy::new("The selected application or on-site test is outside the EN 17990 laboratory method.", "Die ausgewählte Anwendung oder Baustellenprüfung liegt außerhalb des Laborverfahrens nach EN 17990.")),
        Ageing::Unknown => (CheckStatus::UnverifiedBasis, LocalizedCopy::new("Record the laboratory report, application and test method. For an aged test, enter a valid duration.", "Prüfbericht, Anwendung und Prüfverfahren angeben. Bei einer Prüfung nach Alterung eine gültige Dauer erfassen.")),
    };
    vec![check.status(status).explanation(explanation).build()]
}
