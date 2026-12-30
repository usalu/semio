//! 🫧️ Steady relative-humidity limit for documented indoor surface temperatures.
//! @see https://www.bafa.de/SharedDocs/Downloads/DE/Energie/qpeb_formelsammlung.pdf?__blob=publicationFile&v=3#page=6

use semio_s_plugin_norm_compliance::design_case::{CaseEntry, DesignCase, InputSpec};
use semio_s_plugin_norm_compliance::{AnnexChoice, CheckResult, CheckStatus, ClauseId, LocalizedCopy, Quantity, QuantityKind, SubjectRef, UnitId, ndp_common};

pub(crate) const ENTRY: &str = "DINM-04";
const KEYS: &[&str] = &["mould_steady_source", "mould_steady_indoor_c", "mould_steady_surface_c", "mould_steady_indoor_rh"];
pub(super) const INPUTS: &[InputSpec] = &[
    InputSpec::text(KEYS[0], "Surface location and measurement or calculation reference", "Messstelle an der Oberfläche und Mess- oder Berechnungsreferenz").scope(ENTRY),
    InputSpec::number(KEYS[1], "Indoor air temperature", "Raumlufttemperatur", UnitId::Celsius).scope(ENTRY),
    InputSpec::number(KEYS[2], "Internal surface temperature at the same condition", "Raumseitige Oberflächentemperatur unter denselben Bedingungen", UnitId::Celsius).scope(ENTRY),
    InputSpec::number(KEYS[3], "Indoor relative humidity at the same condition", "Relative Raumluftfeuchte unter denselben Bedingungen", UnitId::Percent).scope(ENTRY).range(0.0, 100.0),
];
const TITLE: (&str, &str) = ("Indoor humidity limit for a cold surface", "Raumluftfeuchtegrenze an einer kalten Oberfläche");

pub(super) fn entry() -> CaseEntry {
    CaseEntry { id: ENTRY, part: super::STANDARD, clause: "5.2–5.3", en: TITLE.0, de: TITLE.1, inputs: KEYS, geometry: None }
}

fn assess(source: &str, indoor: f64, surface: f64, humidity: f64) -> Option<(f64, bool)> {
    if source.trim().is_empty() || !indoor.is_finite() || indoor < 0.0 || !surface.is_finite() || surface < 0.0 || !(0.0..=100.0).contains(&humidity) {
        return None;
    }
    let limit = ndp_common("ndp.din4108-8.steady-humidity.surface-humidity") * ((109.8 + surface) / (109.8 + indoor)).powf(8.02);
    limit.is_finite().then_some((limit.min(100.0), humidity > limit))
}

pub(super) fn evaluate(annex: AnnexChoice, case: &DesignCase) -> Vec<CheckResult> {
    let source = case.values.texts.get(KEYS[0]).map_or("", String::as_str);
    let num = |index: usize| case.values.numbers.get(KEYS[index]).copied().unwrap_or(f64::NAN);
    let title = LocalizedCopy::new(TITLE.0, TITLE.1);
    let subject = SubjectRef::new(&case.id, format!("cases[id={}].{}", case.id, KEYS[0]), title.clone());
    let check = CheckResult::assess(format!("din4108-8.steady-humidity.{}", case.id), super::STANDARD, ClauseId::new("DIN/TS 4108", "8", "5.2–5.3"), subject, title).annex(annex);
    let check = match assess(source, num(1), num(2), num(3)) {
        Some((limit, exceeds)) => {
            let de_limit = semio_s_plugin_norm_compliance::german_number(format_args!("{limit:.1}"));
            let explanation = if exceeds {
                LocalizedCopy::new(format!("The indoor humidity exceeds the {limit:.1}% limit for this surface and temperature. Review the recorded conditions and five-day exposure."), format!("Die Raumluftfeuchte liegt über der Grenze von {de_limit} % für diese Oberfläche und Temperatur. Erfasste Bedingungen und fünftägige Belastung prüfen."))
            } else {
                LocalizedCopy::new(format!("The indoor humidity is within the {limit:.1}% limit for this surface and temperature. Use the five-day case to assess the duration of exposure."), format!("Die Raumluftfeuchte liegt innerhalb der Grenze von {de_limit} % für diese Oberfläche und Temperatur. Die Belastungsdauer im Fünftagesfall beurteilen."))
            };
            check.informative(Quantity::new(QuantityKind::Dimensionless, limit / 100.0)).status(if exceeds { CheckStatus::Warning } else { CheckStatus::Info }).explanation(explanation)
        }
        None => check.status(CheckStatus::UnverifiedBasis).explanation(LocalizedCopy::new("Give the surface location and source, both temperatures at or above 0 °C, and indoor humidity for the same condition.", "Oberfläche und Nachweisquelle, beide Temperaturen ab 0 °C sowie die Raumluftfeuchte unter denselben Bedingungen angeben.")),
    };
    vec![check.build()]
}
