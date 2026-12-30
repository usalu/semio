//! 🌧️ DIN 4108-3:2024-03 rain protection for measured coatings and open stepped joints.

use semio_s_plugin_norm_compliance::design_case::{CaseCatalogue, CaseEntry, DesignCase, InputChoice, InputSpec};
use semio_s_plugin_norm_compliance::{AnnexChoice, CheckResult, CheckStatus, ClauseId, LocalizedCopy, SubjectRef, UnitId, ndp_common};

const COATING: &str = "DINA-21";
const JOINT: &str = "DINA-22";
const EXPOSURE: &str = "DINA-23";
const WALL: &str = "DINA-26";
const STANDARD: &str = "DIN 4108-3:2024-03";
const GROUPS: &[InputChoice] = &[
    InputChoice::new("unknown", "Unconfirmed", "Unbestätigt"),
    InputChoice::new("I", "Group I — low exposure", "Gruppe I — geringe Beanspruchung"),
    InputChoice::new("II", "Group II — moderate exposure", "Gruppe II — mittlere Beanspruchung"),
    InputChoice::new("III", "Group III — high exposure", "Gruppe III — starke Beanspruchung"),
];
const SECOND_GROUPS: &[InputChoice] = &[
    InputChoice::new("unknown", "Unconfirmed", "Unbestätigt"),
    InputChoice::new("none", "No second candidate", "Kein zweiter Kandidat"),
    InputChoice::new("I", "Group I", "Gruppe I"), InputChoice::new("II", "Group II", "Gruppe II"), InputChoice::new("III", "Group III", "Gruppe III"),
];
const SITES: &[InputChoice] = &[
    InputChoice::new("unknown", "Unconfirmed", "Unbestätigt"),
    InputChoice::new("ordinary", "No exposed site or high-rise", "Keine exponierte Lage oder Hochhaus"),
    InputChoice::new("exposed", "Exposed site or high-rise", "Exponierte Lage oder Hochhaus"),
];
const WALL_TYPES: &[InputChoice] = &[
    InputChoice::new("unknown", "Unconfirmed", "Unbestätigt"),
    InputChoice::new("single", "Single-leaf exposed masonry", "Einschaliges Sichtmauerwerk"),
    InputChoice::new("double", "Two-leaf masonry", "Zweischaliges Mauerwerk"),
];
const PLASTER: &[InputChoice] = &[
    InputChoice::new("unknown", "Unconfirmed", "Unbestätigt"),
    InputChoice::new("present", "Interior plaster documented", "Innenputz dokumentiert"),
    InputChoice::new("absent", "Interior plaster absent", "Kein Innenputz"),
];
const SHAPES: &[InputChoice] = &[
    InputChoice::new("unknown", "Unconfirmed", "Unbestätigt"),
    InputChoice::new("figure19", "Open stepped horizontal joint (Figure 19)", "Offene schwellenförmige Horizontalfuge (Bild 19)"),
];
const INPUTS: &[InputSpec] = &[
    InputSpec::number("rain_ww", "Measured water absorption Ww [kg/(m²√h)]", "Gemessener Wasseraufnahmekoeffizient Ww [kg/(m²√h)]", UnitId::One).scope(COATING),
    InputSpec::number("rain_sd", "Measured equivalent air-layer thickness sd", "Gemessene wasserdampfdiffusionsäquivalente Luftschichtdicke sd", UnitId::Metre).scope(COATING),
    InputSpec::text("rain_ww_report", "ISO 15148 water absorption test reference", "Verweis auf die Wasseraufnahmeprüfung nach ISO 15148").scope(COATING),
    InputSpec::text("rain_sd_report", "ISO 12572 vapour diffusion test reference", "Verweis auf die Wasserdampfdiffusionsprüfung nach ISO 12572").scope(COATING),
    InputSpec::choice("rain_group", "Documented driving-rain exposure group", "Dokumentierte Schlagregenbeanspruchungsgruppe", GROUPS).example_text("unknown").scope(JOINT),
    InputSpec::choice("rain_joint_shape", "Documented joint detail", "Dokumentierte Fugenausbildung", SHAPES).example_text("unknown").scope(JOINT),
    InputSpec::number("rain_joint_height", "Stepped joint height", "Schwellenhöhe der Fuge", UnitId::Millimetre).scope(JOINT),
    InputSpec::text("rain_joint_report", "Joint and exposure assessment reference", "Verweis auf Fugen- und Beanspruchungsnachweis").scope(JOINT),
    InputSpec::choice("rain_map_primary", "Figure 18 map group", "Kartengruppe nach Bild 18", GROUPS).example_text("unknown").scope(EXPOSURE),
    InputSpec::choice("rain_map_second", "Second possible map group", "Zweite mögliche Kartengruppe", SECOND_GROUPS).example_text("unknown").scope(EXPOSURE),
    InputSpec::text("rain_map_reference", "Figure 18 map and site reference", "Verweis auf Standort und Karte nach Bild 18").scope(EXPOSURE),
    InputSpec::choice("rain_site", "Site and building exposure", "Standort- und Gebäudebeanspruchung", SITES).example_text("unknown").scope(EXPOSURE),
    InputSpec::text("rain_site_reference", "Site and building exposure evidence", "Nachweis der Standort- und Gebäudebeanspruchung").scope(EXPOSURE),
    InputSpec::choice("rain_local_group", "Documented local adjustment", "Dokumentierte örtliche Abweichung", SECOND_GROUPS).example_text("unknown").scope(EXPOSURE),
    InputSpec::text("rain_local_reference", "Specific local adjustment evidence", "Konkreter Nachweis der örtlichen Abweichung").scope(EXPOSURE),
    InputSpec::choice("rain_wall_group", "Documented driving-rain exposure group", "Dokumentierte Schlagregenbeanspruchungsgruppe", GROUPS).example_text("unknown").scope(WALL),
    InputSpec::choice("rain_wall_type", "Documented masonry construction", "Dokumentierter Mauerwerksaufbau", WALL_TYPES).example_text("unknown").scope(WALL),
    InputSpec::number("rain_wall_thickness", "Single-leaf masonry thickness", "Dicke des einschaligen Mauerwerks", UnitId::Millimetre).scope(WALL),
    InputSpec::choice("rain_wall_plaster", "Interior plaster", "Innenputz", PLASTER).example_text("unknown").scope(WALL),
    InputSpec::text("rain_wall_evidence", "Wall construction and exposure evidence", "Nachweis zu Wandaufbau und Beanspruchung").scope(WALL),
];

/// 🌧️ Rain protection design cases for the document editor.
pub struct RainCases;
impl RainCases {
    pub fn contains(id: &str) -> bool { matches!(id, COATING | JOINT | EXPOSURE | WALL) }
}

fn coating_limits() -> [f64; 3] {
    ["ww-max", "sd-max", "product-max"].map(|key| ndp_common(&format!("ndp.din4108-3.rain.coating.{key}")))
}

fn coating(ww: f64, sd: f64, ww_report: &str, sd_report: &str) -> Option<(f64, bool)> {
    if ww_report.trim().is_empty() || sd_report.trim().is_empty() || !ww.is_finite() || !sd.is_finite() || ww < 0.0 || sd < 0.0 { return None; }
    let product = ww * sd;
    if !product.is_finite() { return None; }
    let limits = coating_limits();
    Some((product, ww <= limits[0] && sd <= limits[1] && product <= f64::from_bits(limits[2].to_bits() + 1)))
}

fn joint(group: &str, shape: &str, height: f64, reference: &str) -> Option<(f64, bool)> {
    if shape != "figure19" || reference.trim().is_empty() || !height.is_finite() || height < 0.0 { return None; }
    let minimum = ndp_common(match group { "I" => "ndp.din4108-3.rain.joint.height-min.i", "II" => "ndp.din4108-3.rain.joint.height-min.ii", "III" => "ndp.din4108-3.rain.joint.height-min.iii", _ => return None });
    Some((minimum, height >= minimum))
}

fn exposure(primary: &str, second: &str, map_ref: &str, site: &str, site_ref: &str, local: &str, local_ref: &str) -> Option<(u8, bool)> {
    fn group(value: &str) -> Option<u8> { match value { "I" => Some(1), "II" => Some(2), "III" => Some(3), _ => None } }
    if map_ref.trim().is_empty() || site_ref.trim().is_empty() { return None; }
    let primary = group(primary)?;
    let second = if second == "none" { primary } else { group(second)? };
    let mapped = primary.max(second);
    let baseline = match site { "ordinary" => mapped, "exposed" => (mapped + 1).min(3), _ => return None };
    if local == "none" { return Some((baseline, false)); }
    let adjusted = group(local)?;
    if adjusted != baseline && local_ref.trim().is_empty() { return None; }
    Some((adjusted, adjusted != baseline))
}

fn wall_example(group: &str, wall: &str, thickness: f64, plaster: &str, evidence: &str) -> bool {
    if plaster != "present" || evidence.trim().is_empty() { return false; }
    match (group, wall) { ("I", "single") => thickness == ndp_common("ndp.din4108-3.rain.wall.thickness.i"), ("II", "single") => thickness == ndp_common("ndp.din4108-3.rain.wall.thickness.ii"), ("III", "double") => true, _ => false }
}

impl CaseCatalogue for RainCases {
    fn entries() -> Vec<CaseEntry> {
        vec![
            CaseEntry { id: COATING, part: STANDARD, clause: "6.4 / Table 5", en: "Measured water-repellent coating", de: "Gemessene wasserabweisende Beschichtung", inputs: &["rain_ww", "rain_sd", "rain_ww_report", "rain_sd_report"], geometry: None },
            CaseEntry { id: JOINT, part: STANDARD, clause: "6.5.2 / Table 7 / Figure 19", en: "Open stepped horizontal joint", de: "Offene schwellenförmige Horizontalfuge", inputs: &["rain_group", "rain_joint_shape", "rain_joint_height", "rain_joint_report"], geometry: None },
            CaseEntry { id: EXPOSURE, part: STANDARD, clause: "6.2.1–6.2.4 / Figure 18", en: "Driving-rain site exposure", de: "Schlagregenbeanspruchung am Standort", inputs: &["rain_map_primary", "rain_map_second", "rain_map_reference", "rain_site", "rain_site_reference", "rain_local_group", "rain_local_reference"], geometry: None },
            CaseEntry { id: WALL, part: STANDARD, clause: "6.5.1 / Table 6 row 2", en: "Masonry wall rain-protection example", de: "Mauerwerksbeispiel zum Schlagregenschutz", inputs: &["rain_wall_group", "rain_wall_type", "rain_wall_thickness", "rain_wall_plaster", "rain_wall_evidence"], geometry: None },
        ]
    }
    fn vocabulary() -> &'static [InputSpec] { INPUTS }
    fn evaluate(entry: &CaseEntry, annex: AnnexChoice, case: &DesignCase) -> Vec<CheckResult> {
        let title = LocalizedCopy::new(entry.en, entry.de);
        let subject = SubjectRef::new(&case.id, format!("cases[id={}]", case.id), title.clone());
        let assessment = CheckResult::assess(format!("din4108-3.rain.{}.{}", entry.id, case.id), STANDARD, ClauseId::new("DIN 4108-3", "6", entry.clause), subject, title).annex(annex);
        let number = |key| case.values.numbers.get(key).copied().unwrap_or(f64::NAN);
        let text = |key| case.values.texts.get(key).map_or("", String::as_str);
        let (result, message) = if entry.id == COATING {
            let [ww_max, sd_max, _] = coating_limits();
            let [ww_max_de, sd_max_de] = [ww_max, sd_max].map(|limit| semio_s_plugin_norm_compliance::german_number(limit));
            match coating(number("rain_ww"), number("rain_sd"), text("rain_ww_report"), text("rain_sd_report")) {
                Some((product, pass)) => (Some(pass), LocalizedCopy::new(format!("Ww × sd = {product} kg/(m√h). Table 5 also requires Ww ≤ {ww_max} kg/(m²√h) and sd ≤ {sd_max} m. Wall construction and site exposure require separate review."), format!("Ww × sd = {product} kg/(m√h). Tabelle 5 verlangt zusätzlich Ww ≤ {ww_max_de} kg/(m²√h) und sd ≤ {sd_max_de} m. Wandaufbau und Standortbeanspruchung sind gesondert zu prüfen.", product = semio_s_plugin_norm_compliance::german_number(product)))),
                None => (None, LocalizedCopy::new("Provide nonnegative measured Ww and sd and references to both ISO 15148 and ISO 12572 tests.", "Nichtnegative Messwerte für Ww und sd sowie Verweise auf beide Prüfungen nach ISO 15148 und ISO 12572 angeben.")),
            }
        } else if entry.id == WALL {
            if wall_example(text("rain_wall_group"), text("rain_wall_type"), number("rain_wall_thickness"), text("rain_wall_plaster"), text("rain_wall_evidence")) {
                (Some(true), LocalizedCopy::new("The recorded wall matches the Table 6 row 2 example for the documented group. This example does not certify the complete assembly or establish site exposure.", "Die erfasste Wand entspricht dem Beispiel in Tabelle 6 Zeile 2 für die dokumentierte Gruppe. Das Beispiel zertifiziert weder die gesamte Konstruktion noch die Standortbeanspruchung."))
            } else {
                (None, LocalizedCopy::new("The supplied evidence does not establish this exact Table 6 row 2 example. Other documented wall constructions may also be suitable.", "Die Angaben belegen dieses konkrete Beispiel nach Tabelle 6 Zeile 2 nicht. Andere dokumentierte Wandaufbauten können ebenfalls geeignet sein."))
            }
        } else if entry.id == EXPOSURE {
            match exposure(text("rain_map_primary"), text("rain_map_second"), text("rain_map_reference"), text("rain_site"), text("rain_site_reference"), text("rain_local_group"), text("rain_local_reference")) {
                Some((group, adjusted)) => {
                    let (adjusted, adjusted_de) = if adjusted { ("Yes", "Ja") } else { ("No", "Nein") };
                    let group = ["I", "II", "III"][(group - 1) as usize];
                    (Some(true), LocalizedCopy::new(format!("Recorded map and site evidence indicate group {group}; local adjustment: {adjusted}. This is a documented preliminary judgment, not a physical exposure certification."), format!("Kartierungs- und Standortnachweis ergeben Gruppe {group}; örtliche Abweichung: {adjusted_de}. Dies ist eine dokumentierte vorläufige Beurteilung, keine physikalische Zertifizierung.")))
                },
                None => (None, LocalizedCopy::new("Record the map candidates, map and site evidence, site exposure and any locally supported adjustment.", "Kartengruppen, Karten- und Standortnachweis, Standortbeanspruchung und gegebenenfalls örtlich belegte Abweichung erfassen.")),
            }
        } else {
            match joint(text("rain_group"), text("rain_joint_shape"), number("rain_joint_height"), text("rain_joint_report")) {
                Some((minimum, pass)) => (Some(pass), LocalizedCopy::new(format!("Table 7 row 3 requires a stepped height of at least {minimum} mm for the documented group. This example does not verify the complete joint or determine exposure."), format!("Tabelle 7 Zeile 3 verlangt für die dokumentierte Gruppe eine Schwellenhöhe von mindestens {minimum} mm. Dieses Beispiel prüft weder die gesamte Fuge noch die Beanspruchungsgruppe.", minimum = semio_s_plugin_norm_compliance::german_number(minimum)))),
                None => (None, LocalizedCopy::new("Document the exposure group, Figure 19 horizontal joint, height and assessment reference.", "Beanspruchungsgruppe, horizontale Fuge nach Bild 19, Schwellenhöhe und Nachweisverweis dokumentieren.")),
            }
        };
        vec![assessment.status(match result { Some(true) if entry.id == EXPOSURE || entry.id == WALL => CheckStatus::Info, Some(true) => CheckStatus::Pass, Some(false) => CheckStatus::Fail, None => CheckStatus::UnverifiedBasis }).explanation(message).build()]
    }
}
