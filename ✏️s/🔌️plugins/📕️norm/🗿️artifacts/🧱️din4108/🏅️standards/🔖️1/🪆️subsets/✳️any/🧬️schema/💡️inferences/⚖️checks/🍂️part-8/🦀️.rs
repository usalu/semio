//! 🍂️ Simplified surface-humidity exposure criterion under DIN/TS 4108-8:2022-09 §4.2.1.

use semio_s_plugin_norm_compliance::design_case::{CaseCatalogue, CaseEntry, CaseValues, DesignCase, InputChoice, InputSpec};
use semio_s_plugin_norm_compliance::{AnnexChoice, CheckResult, CheckStatus, ClauseId, LocalizedCopy, Quantity, QuantityKind, SubjectRef, UnitId, ndp_common};

const ENTRY: &str = "DINM-02";
const HOURS_MIN: &str = "ndp.din4108-8.surface-exposure.hours-min";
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

/// 🌡️ Five recorded days of surface humidity at one location.
#[derive(Clone, Copy, Debug, PartialEq)]
struct SurfaceHumidityEvidence<'a> {
    location: &'a str,
    reference: &'a str,
    complete_consecutive_days: bool,
    hours_above_80: [f64; 5],
}

fn exposure(evidence: SurfaceHumidityEvidence<'_>) -> Option<(f64, bool)> {
    if evidence.location.trim().is_empty() || evidence.reference.trim().is_empty() || !evidence.complete_consecutive_days {
        return None;
    }
    let minimum = evidence.hours_above_80.into_iter().try_fold(24.0_f64, |minimum, hours| {
        (0.0..=24.0).contains(&hours).then_some(minimum.min(hours))
    })?;
    Some((minimum, minimum >= ndp_common(HOURS_MIN)))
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
        let evidence = SurfaceHumidityEvidence {
            location: read(KEYS[0]),
            reference: read(KEYS[1]),
            complete_consecutive_days: read(KEYS[2]) == "confirmed",
            hours_above_80: std::array::from_fn(|day| case.values.numbers.get(KEYS[3 + day]).copied().unwrap_or(f64::NAN)),
        };
        let subject = SubjectRef::new(&case.id, format!("cases[id={}]", case.id), LocalizedCopy::new(TITLE.0, TITLE.1));
        let check = CheckResult::assess(format!("din4108-8.surface-exposure.{}", case.id), STANDARD, ClauseId::new("DIN/TS 4108", "8", "4.2.1"), subject, LocalizedCopy::new(TITLE.0, TITLE.1)).annex(annex);
        let result = match exposure(evidence) {
            Some((minimum, meets_criterion)) => {
                let hours = ndp_common(HOURS_MIN);
                let (status, explanation) = if meets_criterion {
                    (CheckStatus::Warning, LocalizedCopy::new(
                        format!("Surface humidity exceeded 80% for at least {hours} hours on each of five consecutive days. The exposure can support mould growth."),
                        format!("Die Oberflächenfeuchte lag an fünf aufeinanderfolgenden Tagen jeweils mindestens {hours} Stunden über 80 %. Die Belastung kann Schimmelwachstum begünstigen.", hours = semio_s_plugin_norm_compliance::german_number(hours)),
                    ))
                } else {
                    (CheckStatus::Info, LocalizedCopy::new(
                        format!("At least one day had fewer than {hours} hours above 80% surface humidity. At higher humidity, mould growth can occur sooner."),
                        format!("An mindestens einem Tag lag die Oberflächenfeuchte weniger als {hours} Stunden über 80 %. Bei höherer Feuchte kann Schimmelwachstum früher einsetzen.", hours = semio_s_plugin_norm_compliance::german_number(hours)),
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
