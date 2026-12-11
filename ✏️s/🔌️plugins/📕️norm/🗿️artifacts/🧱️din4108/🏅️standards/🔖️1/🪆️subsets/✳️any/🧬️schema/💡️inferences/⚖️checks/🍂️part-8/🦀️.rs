//! 🍂️ Simplified surface-humidity exposure criterion under DIN/TS 4108-8:2022-09 §4.2.1.

use semio_s_plugin_norm_compliance::design_case::{CaseCatalogue, CaseEntry, CaseValues, DesignCase, InputChoice, InputSpec};
use semio_s_plugin_norm_compliance::{AnnexChoice, CheckResult, CheckStatus, ClauseId, LocalizedCopy, Quantity, QuantityKind, SubjectRef, UnitId};

const ENTRY: &str = "DINM-02";
#[path = "steady-humidity.rs"]
mod steady;
use steady::ENTRY as STEADY_ENTRY;
const STANDARD: &str = "DIN/TS 4108-8:2022-09";
const TITLE: (&str, &str) = ("Five-day surface humidity exposure", "Fünftägige Oberflächenfeuchtebelastung");
const KEYS: &[&str] = &["mould_surface", "mould_reference", "mould_coverage", "mould_day_1", "mould_day_2", "mould_day_3", "mould_day_4", "mould_day_5"];
const COVERAGE: &[InputChoice] = &[
    InputChoice::new("confirmed", "Five complete consecutive days at one surface", "Fünf vollständige aufeinanderfolgende Tage an einer Oberfläche"),
    InputChoice::new("unconfirmed", "Measurement coverage unconfirmed", "Messabdeckung unbestätigt"),
];
const INPUTS: &[InputSpec] = &[
    InputSpec::text(KEYS[0], "Measured surface location", "Messstelle an der Oberfläche").scope(ENTRY).example_text("M-01"),
    InputSpec::text(KEYS[1], "Measurement record reference", "Referenz des Messprotokolls").scope(ENTRY).example_text("RH-01"),
    InputSpec::choice(KEYS[2], "Measurement coverage", "Messabdeckung", COVERAGE).scope(ENTRY).example_text("confirmed"),
    InputSpec::number(KEYS[3], "Day 1 above 80% surface humidity", "Tag 1 über 80 % Oberflächenfeuchte", UnitId::Hour).scope(ENTRY).range(0.0, 24.0).example(12.0),
    InputSpec::number(KEYS[4], "Day 2 above 80% surface humidity", "Tag 2 über 80 % Oberflächenfeuchte", UnitId::Hour).scope(ENTRY).range(0.0, 24.0).example(12.0),
    InputSpec::number(KEYS[5], "Day 3 above 80% surface humidity", "Tag 3 über 80 % Oberflächenfeuchte", UnitId::Hour).scope(ENTRY).range(0.0, 24.0).example(12.0),
    InputSpec::number(KEYS[6], "Day 4 above 80% surface humidity", "Tag 4 über 80 % Oberflächenfeuchte", UnitId::Hour).scope(ENTRY).range(0.0, 24.0).example(12.0),
    InputSpec::number(KEYS[7], "Day 5 above 80% surface humidity", "Tag 5 über 80 % Oberflächenfeuchte", UnitId::Hour).scope(ENTRY).range(0.0, 24.0).example(12.0),
];

fn exposure(location: &str, reference: &str, complete_consecutive_days: bool, hours_above_80: [f64; 5]) -> Option<(f64, bool)> {
    if location.trim().is_empty() || reference.trim().is_empty() || !complete_consecutive_days {
        return None;
    }
    let minimum = hours_above_80.into_iter().try_fold(24.0_f64, |minimum, hours| {
        (0.0..=24.0).contains(&hours).then_some(minimum.min(hours))
    })?;
    Some((minimum, minimum >= 12.0))
}

/// 🏠️ A recorded exposure window for one construction surface.
pub struct MouldExposureCases;

impl MouldExposureCases {
    /// 🍂️ Return whether this case belongs to the Part 8 catalogue.
    pub fn contains(id: &str) -> bool { matches!(id, ENTRY | STEADY_ENTRY) }
}

impl CaseCatalogue for MouldExposureCases {
    fn entries() -> Vec<CaseEntry> {
        vec![CaseEntry { id: ENTRY, part: STANDARD, clause: "4.2.1", en: TITLE.0, de: TITLE.1, inputs: KEYS, geometry: None }, steady::entry()]
    }

    fn vocabulary() -> &'static [InputSpec] {
        static SPECS: std::sync::OnceLock<Vec<InputSpec>> = std::sync::OnceLock::new();
        SPECS.get_or_init(|| INPUTS.iter().chain(steady::INPUTS).copied().collect())
    }

    fn new_document_case(entry: &CaseEntry, id: &str) -> DesignCase {
        DesignCase { id: id.into(), entry_id: entry.id.into(), label_en: entry.en.into(), label_de: entry.de.into(), values: CaseValues::default() }
    }

    fn evaluate(entry: &CaseEntry, annex: AnnexChoice, case: &DesignCase) -> Vec<CheckResult> {
        if entry.id == STEADY_ENTRY { return steady::evaluate(annex, case); }
        let read = |key| case.values.texts.get(key).map_or("", String::as_str);
        let location = read(KEYS[0]);
        let hours = std::array::from_fn(|day| case.values.numbers.get(KEYS[3 + day]).copied().unwrap_or(f64::NAN));
        let subject = SubjectRef::new(&case.id, format!("cases[id={}]", case.id), LocalizedCopy::new(TITLE.0, TITLE.1));
        let check = CheckResult::assess(format!("din4108-8.surface-exposure.{}", case.id), STANDARD, ClauseId::new("DIN/TS 4108", "8", "4.2.1"), subject, LocalizedCopy::new(TITLE.0, TITLE.1)).annex(annex);
        let result = match exposure(location, read(KEYS[1]), read(KEYS[2]) == "confirmed", hours) {
            Some((minimum, meets_criterion)) => {
                let (status, explanation) = if meets_criterion {
                    (CheckStatus::Warning, LocalizedCopy::new(
                        "Surface humidity exceeded 80% for at least 12 hours on each of five consecutive days. The exposure can support mould growth.",
                        "Die Oberflächenfeuchte lag an fünf aufeinanderfolgenden Tagen jeweils mindestens 12 Stunden über 80 %. Die Belastung kann Schimmelwachstum begünstigen.",
                    ))
                } else {
                    (CheckStatus::Info, LocalizedCopy::new(
                        "At least one day had fewer than 12 hours above 80% surface humidity. At higher humidity, mould growth can occur sooner.",
                        "An mindestens einem Tag lag die Oberflächenfeuchte weniger als 12 Stunden über 80 %. Bei höherer Feuchte kann Schimmelwachstum früher einsetzen.",
                    ))
                };
                check.informative(Quantity::new(QuantityKind::Time, minimum * 3600.0)).status(status).explanation(explanation)
            }
            None => check.status(CheckStatus::UnverifiedBasis).explanation(LocalizedCopy::new(
                "Identify the surface and measurement record, confirm five complete consecutive days and enter the hours above 80% surface humidity for each day.",
                "Oberfläche und Messprotokoll angeben, fünf vollständige aufeinanderfolgende Tage bestätigen und für jeden Tag die Stunden über 80 % Oberflächenfeuchte erfassen.",
            )),
        };
        vec![result.build()]
    }
}
