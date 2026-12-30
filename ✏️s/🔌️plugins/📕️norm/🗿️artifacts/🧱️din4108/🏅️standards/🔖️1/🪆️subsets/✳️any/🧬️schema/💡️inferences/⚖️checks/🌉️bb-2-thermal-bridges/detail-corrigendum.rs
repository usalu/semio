//! 🌉️ Figure-specific corrected thermal-bridge reference comparisons.
//! @see https://www.dinmedia.de/de/technische-regel/din-4108-beiblatt-2-berichtigung-1/381836517
use semio_s_plugin_norm_compliance::design_case::{CaseCatalogue, CaseEntry, DesignCase, InputChoice, InputSpec};
use semio_s_plugin_norm_compliance::{AnnexChoice, CheckResult, CheckStatus, ClauseId, LocalizedCopy, SubjectRef, UnitId, ndp_common};
#[path = "category-reference.rs"]
mod category_reference;

const DETAIL_ENTRY: &str = "DINT-01";
const STANDARD: &str = "DIN 4108 Beiblatt 2:2019-06 / Berichtigung 1:2025-02";
const KEYS: &[&str] = &["detail_figure", "detail_model", "detail_identity", "detail_calculation", "detail_basis", "detail_psi"];
const SETBACK_ENTRY: &str = "DINT-05";
const CATEGORY_B_ENTRY: &str = "DINT-06";
const CATEGORY_B_PART: &str = "DIN 4108 Beiblatt 2:2019-06";
const INPUTS: &[InputSpec] = &[
    InputSpec::text("detail_category_a_figure", "Documented Category A figure number", "Dokumentierte Bildnummer der Kategorie A").scope(CATEGORY_B_ENTRY),
    InputSpec::text("detail_category_a_evidence", "Evidence of pictorial Category A equivalence", "Nachweis der bildlichen Gleichwertigkeit in Kategorie A").scope(CATEGORY_B_ENTRY),
    InputSpec::text("detail_category_b_absence", "Evidence that no corresponding Category B detail is available", "Nachweis, dass kein entsprechendes Detail der Kategorie B verfügbar ist").scope(CATEGORY_B_ENTRY),
    InputSpec::choice("detail_setback_figure", "Applicable catalogue figure", "Zutreffendes Katalogbild", &[InputChoice::new("unknown", "Unconfirmed", "Unbestätigt"), InputChoice::new("375", "Figure 375", "Bild 375"), InputChoice::new("376", "Figure 376", "Bild 376")]).scope(SETBACK_ENTRY),
    InputSpec::text("detail_setback_evidence", "Project detail and dimension evidence reference", "Projektanschluss und Referenz zum Maßnachweis").scope(SETBACK_ENTRY),
    InputSpec::number("detail_setback_mm", "Setback for the pictorial equivalence criterion", "Rücksprung für den bildlichen Gleichwertigkeitsnachweis", UnitId::Millimetre).scope(SETBACK_ENTRY),
    InputSpec::text("detail_note_evidence", "Project detail and evidence reference", "Projektanschluss und Nachweisreferenz").scope("DINT-02,DINT-03,DINT-04"),
    InputSpec::choice("detail_note_material", "Catalogue material 4", "Katalogmaterial 4", NOTE_CHOICES).scope(GARAGE_ENTRY),
    InputSpec::choice("detail_note_wall_minimum", "Verified minimum thermal protection of the interior wall", "Nachgewiesener Mindestwärmeschutz der Innenwand", NOTE_CHOICES).scope("DINT-03,DINT-04"),
    InputSpec::choice("detail_note_exterior_insulation", "Both flanking insulation layers on the exterior wall", "Beide Flankendämmungen an der Außenwand", NOTE_CHOICES).scope("DINT-03,DINT-04"),
    InputSpec::choice("detail_figure", "Corrected catalogue figure", "Berichtigtes Katalogbild", &[InputChoice::new("unknown", "Unconfirmed", "Unbestätigt"), InputChoice::new("222", "Figure 222", "Bild 222"), InputChoice::new("223", "Figure 223", "Bild 223"), InputChoice::new("386", "Figure 386", "Bild 386"), InputChoice::new("388", "Figure 388", "Bild 388")]).scope(DETAIL_ENTRY),
    InputSpec::choice("detail_model", "Reference model", "Referenzmodell", &[InputChoice::new("unknown", "Unconfirmed", "Unbestätigt"), InputChoice::new("replacement", "Replacement model Ψref,Ers", "Ersatzmodell Ψref,Ers"), InputChoice::new("detailed", "Detailed model Ψref,det", "Detailmodell Ψref,det")]).scope(DETAIL_ENTRY),
    InputSpec::text("detail_identity", "Identified project detail and boundary conditions", "Projektanschluss und Randbedingungen").scope(DETAIL_ENTRY),
    InputSpec::text("detail_calculation", "Independent calculation and evidence reference", "Unabhängige Berechnung und Nachweisreferenz").scope(DETAIL_ENTRY),
    InputSpec::choice("detail_basis", "Figure, model, detail and boundary evidence", "Nachweis zu Bild, Modell, Anschluss und Randbedingungen", &[InputChoice::new("unknown", "Not confirmed", "Nicht bestätigt"), InputChoice::new("confirmed", "Calculation and reference use the declared detail and matching boundary conditions", "Berechnung und Referenz gelten für den angegebenen Anschluss und übereinstimmende Randbedingungen")]).scope(DETAIL_ENTRY),
    InputSpec::number("detail_psi", "Calculated signed linear thermal transmittance Ψ", "Berechneter vorzeichenbehafteter längenbezogener Wärmedurchgangskoeffizient Ψ", UnitId::WattPerMetreKelvin).scope(DETAIL_ENTRY),
];

fn corrected_limit(figure: &str, model: &str) -> Option<f64> {
    matches!((figure, model), ("222" | "223" | "386" | "388", "replacement") | ("386" | "388", "detailed")).then(|| ndp_common(&format!("ndp.din4108-bb2.corrected-psi.figure-{figure}.{model}")))
}

/// 🌉️ A documented comparison for one corrected catalogue figure and reference model.
pub struct Din4108DetailCases;
impl CaseCatalogue for Din4108DetailCases {
    fn entries() -> Vec<CaseEntry> {
        vec![
            CaseEntry { id: DETAIL_ENTRY, part: STANDARD, clause: "7.13.3 / 7.26", en: "Corrected thermal-bridge detail reference", de: "Berichtigter Wärmebrücken-Detailreferenzwert", inputs: KEYS, geometry: None },
            CaseEntry { id: GARAGE_ENTRY, part: STANDARD, clause: "7.7.4 / 33 / 147", en: "Underground garage, row 147", de: "Tiefgarage, Zeile 147", inputs: &["detail_note_evidence", "detail_note_material"], geometry: None },
            CaseEntry { id: WALL_155_ENTRY, part: STANDARD, clause: "7.7.5 / 35 / 155", en: "Interior wall, row 155", de: "Innenwand, Zeile 155", inputs: &["detail_note_evidence", "detail_note_wall_minimum", "detail_note_exterior_insulation"], geometry: None },
            CaseEntry { id: WALL_159_ENTRY, part: STANDARD, clause: "7.7.5 / 36 / 159", en: "Interior wall, row 159", de: "Innenwand, Zeile 159", inputs: &["detail_note_evidence", "detail_note_wall_minimum", "detail_note_exterior_insulation"], geometry: None },
            CaseEntry { id: SETBACK_ENTRY, part: STANDARD, clause: "7.23.3 / 375–376", en: "Pictorial setback for figures 375 and 376", de: "Rücksprung für den bildlichen Nachweis zu Bild 375 und 376", inputs: &["detail_setback_figure", "detail_setback_evidence", "detail_setback_mm"], geometry: None },
            CaseEntry { id: CATEGORY_B_ENTRY, part: CATEGORY_B_PART, clause: "7.1–7.28 / DIN interpretations 4–5", en: "Category B reference for a Category A detail", de: "Referenz der Kategorie B für ein Detail der Kategorie A", inputs: &["detail_category_a_figure", "detail_category_a_evidence", "detail_category_b_absence"], geometry: None },
        ]
    }
    fn vocabulary() -> &'static [InputSpec] { INPUTS }
    fn evaluate(entry: &CaseEntry, annex: AnnexChoice, case: &DesignCase) -> Vec<CheckResult> {
        if entry.id == SETBACK_ENTRY { return evaluate_setback(entry, annex, case); }
        if entry.id == CATEGORY_B_ENTRY { return evaluate_category_reference(entry, annex, case); }
        if entry.id != DETAIL_ENTRY { return evaluate_note(entry, annex, case); }
        let text = |key: &str| case.values.texts.get(key).map_or("", String::as_str);
        let value = case.values.numbers.get("detail_psi").copied();
        let limit = corrected_limit(text("detail_figure"), text("detail_model"));
        let basis = text("detail_basis") == "confirmed" && !text("detail_identity").trim().is_empty() && !text("detail_calculation").trim().is_empty();
        let title = LocalizedCopy::new("Corrected figure reference comparison", "Vergleich mit berichtigtem Bildreferenzwert");
        let (status, explanation) = match (basis, value, limit) {
            (true, Some(v), Some(l)) if v.is_finite() => (if v <= l { CheckStatus::Pass } else { CheckStatus::Fail }, LocalizedCopy::new(format!("Signed Ψ {v} compared with corrected reference {l}. This comparison does not establish the remaining catalogue conditions."), format!("Vorzeichenbehaftetes Ψ {v} im Vergleich zum berichtigten Referenzwert {l}. Weitere Katalogbedingungen werden damit nicht nachgewiesen.", v = semio_s_plugin_norm_compliance::german_number(v), l = semio_s_plugin_norm_compliance::german_number(l)))),
            _ => (CheckStatus::UnverifiedBasis, LocalizedCopy::new("Select a supported figure and model, enter a finite calculated Ψ and document the matching detail, boundary conditions and calculation.", "Unterstütztes Bild und Modell wählen, ein endliches berechnetes Ψ eingeben und Anschluss, Randbedingungen und Berechnung dokumentieren.")),
        };
        let subject = SubjectRef::new(&case.id, format!("cases[id={}].detail_psi", case.id), title.clone());
        vec![CheckResult::assess(format!("din4108-bb2.corrected-detail.{}", case.id), STANDARD, ClauseId::new("DIN 4108 Beiblatt 2", "corrigendum", entry.clause), subject, title).annex(annex).status(status).explanation(explanation).build()]
    }
}

const GARAGE_ENTRY: &str = "DINT-02";
const WALL_155_ENTRY: &str = "DINT-03";
const WALL_159_ENTRY: &str = "DINT-04";
const SETBACK_MAX: &str = "ndp.din4108-bb2.pictorial-setback.max";
const NOTE_CHOICES: &[InputChoice] = &[
    InputChoice::new("unknown", "Unverified", "Ungeprüft"),
    InputChoice::new("yes", "Confirmed", "Bestätigt"),
    InputChoice::new("no", "Does not meet the criterion", "Kriterium nicht erfüllt"),
];

impl Din4108DetailCases {
    pub fn contains(id: &str) -> bool {
        matches!(id, DETAIL_ENTRY | GARAGE_ENTRY | WALL_155_ENTRY | WALL_159_ENTRY | SETBACK_ENTRY | CATEGORY_B_ENTRY)
    }
}

fn evaluate_category_reference(entry: &CaseEntry, annex: AnnexChoice, case: &DesignCase) -> Vec<CheckResult> {
    use category_reference::{reference, Reference};
    let text = |key| case.values.texts.get(key).map_or("", String::as_str);
    let (status, explanation) = match reference(text("detail_category_a_figure"), text("detail_category_a_evidence"), text("detail_category_b_absence")) {
        Some(Reference::Candidates(figures)) => (CheckStatus::Info, LocalizedCopy::new(
            format!("Recommended Category B figures {figures}. Confirm which detail fits the project before using its reference value."),
            format!("Empfohlene Bilder der Kategorie B: {figures}. Vor Verwendung des Referenzwerts den passenden Projektanschluss bestätigen."),
        )),
        Some(Reference::Fallback(value)) => (CheckStatus::Info, LocalizedCopy::new(
            format!("The committee provides Ψref,B = {value:.2} W/(m·K) when no corresponding Category B detail is available."),
            format!("Der Normenausschuss nennt Ψref,B = {} W/(m·K), wenn kein entsprechendes Detail der Kategorie B verfügbar ist.", semio_s_plugin_norm_compliance::german_number(format_args!("{value:.2}"))),
        )),
        None => (CheckStatus::UnverifiedBasis, LocalizedCopy::new(
            "Identify the Category A figure and document pictorial equivalence. If there is no corresponding Category B detail, document that finding before using a published fallback value.",
            "Bild der Kategorie A angeben und die bildliche Gleichwertigkeit nachweisen. Fehlt ein entsprechendes Detail der Kategorie B, dies vor Verwendung eines veröffentlichten Ersatzwerts dokumentieren.",
        )),
    };
    let title = LocalizedCopy::new(entry.en, entry.de);
    let subject = SubjectRef::new(&case.id, format!("cases[id={}].detail_category_a_figure", case.id), title.clone());
    vec![CheckResult::assess(format!("din4108-bb2.category-b-reference.{}", case.id), entry.part,
        ClauseId::new("DIN 4108 Beiblatt 2", "7", entry.clause), subject, title)
        .annex(annex).status(status).explanation(explanation).build()]
}

fn note_status(evidence: &str, decision: Option<&str>) -> CheckStatus {
    match (evidence.trim().is_empty(), decision) {
        (false, Some("yes")) => CheckStatus::Pass,
        (false, Some("no")) => CheckStatus::Fail,
        _ => CheckStatus::UnverifiedBasis,
    }
}

fn evaluate_note(entry: &CaseEntry, annex: AnnexChoice, case: &DesignCase) -> Vec<CheckResult> {
    let (key, title, explanation) = if entry.id == GARAGE_ENTRY {
        ("detail_note_material", LocalizedCopy::new("Material selection for row 147", "Materialauswahl für Zeile 147"),
         LocalizedCopy::new("For the underground-garage detail, table 33 allows catalogue material 4 only.", "Für den Tiefgaragenanschluss lässt Tabelle 33 nur Katalogmaterial 4 zu."))
    } else {
        ("detail_note_wall_minimum", LocalizedCopy::new("Minimum thermal protection of the interior wall", "Mindestwärmeschutz der Innenwand"),
         LocalizedCopy::new("The pictorial equivalence criterion allows omission of the flanking insulation on the interior wall; its minimum thermal protection still applies.", "Beim bildlichen Gleichwertigkeitsnachweis dürfen die Flankendämmungen an der Innenwand entfallen. Ihr Mindestwärmeschutz gilt weiterhin."))
    };
    let evidence = case.values.texts.get("detail_note_evidence").map_or("", String::as_str);
    let build = |id, key, title: LocalizedCopy, explanation| {
        let subject = SubjectRef::new(&case.id, format!("cases[id={}].{key}", case.id), title.clone());
        let status = note_status(evidence, case.values.texts.get(key).map(String::as_str));
        CheckResult::assess(id, STANDARD, ClauseId::new("DIN 4108 Beiblatt 2", "corrigendum", entry.clause), subject, title)
            .annex(annex).status(status).explanation(explanation).build()
    };
    let id = format!("din4108-bb2.corrected-note.{}.{}", entry.id, case.id);
    let mut results = vec![build(id.clone(), key, title, explanation)];
    if matches!(entry.id, WALL_155_ENTRY | WALL_159_ENTRY) {
        results.push(build(format!("{id}.exterior-insulation"), "detail_note_exterior_insulation",
            LocalizedCopy::new("Exterior-wall flanking insulation", "Flankendämmung an der Außenwand"),
            LocalizedCopy::new("Both exterior-wall flanking insulation layers are required for pictorial equivalence under DIN interpretation 12.", "Nach DIN-Auslegung 12 sind beide Flankendämmungen an der Außenwand für den bildlichen Gleichwertigkeitsnachweis erforderlich."),
        ));
    }
    results
}

fn setback_status(figure: &str, evidence: &str, setback_mm: Option<f64>) -> CheckStatus {
    match (figure, evidence.trim().is_empty(), setback_mm) {
        ("375" | "376", false, Some(value)) if value.is_finite() && value >= 0.0 => if value <= ndp_common(SETBACK_MAX) { CheckStatus::Pass } else { CheckStatus::Fail },
        _ => CheckStatus::UnverifiedBasis,
    }
}

fn evaluate_setback(entry: &CaseEntry, annex: AnnexChoice, case: &DesignCase) -> Vec<CheckResult> {
    let text = |key: &str| case.values.texts.get(key).map_or("", String::as_str);
    let value = case.values.numbers.get("detail_setback_mm").copied();
    let maximum = ndp_common(SETBACK_MAX);
    let status = setback_status(text("detail_setback_figure"), text("detail_setback_evidence"), value);
    let title = LocalizedCopy::new(format!("Pictorial setback no greater than {maximum} mm"), format!("Rücksprung für bildlichen Nachweis höchstens {maximum} mm", maximum = semio_s_plugin_norm_compliance::german_number(maximum)));
    let explanation = LocalizedCopy::new(format!("DIN's interpretation limits the setback to {maximum} mm for figures 375 and 376. Other pictorial equivalence conditions remain unassessed."), format!("Die DIN-Auslegung begrenzt den Rücksprung für Bild 375 und 376 auf {maximum} mm. Andere Bedingungen des bildlichen Gleichwertigkeitsnachweises bleiben ungeprüft.", maximum = semio_s_plugin_norm_compliance::german_number(maximum)));
    let subject = SubjectRef::new(&case.id, format!("cases[id={}].detail_setback_mm", case.id), title.clone());
    vec![CheckResult::assess(format!("din4108-bb2.pictorial-setback.{}", case.id), STANDARD, ClauseId::new("DIN 4108 Beiblatt 2", "7.23.3", entry.clause), subject, title)
        .annex(annex).status(status).explanation(explanation).build()]
}
