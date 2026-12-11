//! 🌬️ Measured material coupon permeability compared with the FLiB/dena recommendation.

use semio_s_plugin_norm_compliance::design_case::{CaseCatalogue, CaseEntry, DesignCase, InputSpec};
use semio_s_plugin_norm_compliance::{AnnexChoice, CheckResult, CheckStatus, ClauseId, LocalizedCopy, Quantity, QuantityKind, SubjectRef, UnitId};

pub(crate) const ENTRY: &str = "DINL-03";
const KEYS: &[&str] = &["material_sample", "material_pressure", "material_flow", "material_area"];
const INPUTS: &[InputSpec] = &[
    InputSpec::text("material_sample", "Sample and measurement report reference", "Proben- und Messberichtreferenz").example_text("").scope(ENTRY),
    InputSpec::number("material_pressure", "Measured pressure difference (Pa)", "Gemessene Druckdifferenz (Pa)", UnitId::Pascal).range(0.0, 1000000.0).example(0.0).scope(ENTRY),
    InputSpec::number("material_flow", "Measured sample airflow (m³/h)", "Gemessener Probenvolumenstrom (m³/h)", UnitId::CubicMetrePerHour).range(0.0, 1000000.0).scope(ENTRY),
    InputSpec::number("material_area", "Measured sample area (m²)", "Gemessene Probenfläche (m²)", UnitId::SquareMetre).range(0.0, 1000000.0).example(0.0).scope(ENTRY),
];

/// 🧪️ Material coupon measurement, not an installed assembly or building test.
pub(crate) struct MaterialCases;

/// 🧮️ Allow one binary floating-point step at the inclusive published decimal boundary.
fn material_permeability(sample: &str, pressure: f64, flow: f64, area: f64) -> Option<(f64, bool)> {
    if sample.trim().is_empty() || pressure != 50.0 || !flow.is_finite() || !(0.0..=1_000_000.0).contains(&flow) || !area.is_finite() || area <= 0.0 || area > 1_000_000.0 {
        return None;
    }
    let value = flow / area;
    value.is_finite().then_some((value, value <= f64::from_bits(0.1_f64.to_bits() + 1)))
}

impl CaseCatalogue for MaterialCases {
    fn entries() -> Vec<CaseEntry> {
        vec![CaseEntry { id: "DINL-03", part: "FLiB/dena 2026", clause: "Material benchmark at 50 Pa", en: "Measured airtight-layer material", de: "Gemessener Baustoff der Luftdichtheitsebene", inputs: KEYS, geometry: None }]
    }
    fn vocabulary() -> &'static [InputSpec] { INPUTS }
    fn evaluate(entry: &CaseEntry, annex: AnnexChoice, case: &DesignCase) -> Vec<CheckResult> {
        let subject = SubjectRef::new(&case.id, format!("cases[id={}]", case.id), LocalizedCopy::new(entry.en, entry.de));
        let assessment = CheckResult::assess(format!("din4108-7.material.{}", case.id), entry.part, ClauseId::new("FLiB/dena", "Material", entry.clause), subject, LocalizedCopy::new(entry.en, entry.de)).annex(annex);
        let n = |key| case.values.numbers.get(key).copied().unwrap_or(f64::NAN);
        let (pressure, flow, area) = (n("material_pressure"), n("material_flow"), n("material_area"));
        let sample = case.values.texts.get("material_sample").map_or("", String::as_str);
        let Some((value, passes)) = material_permeability(sample, pressure, flow, area) else {
            return vec![assessment.status(CheckStatus::UnverifiedBasis).explanation(LocalizedCopy::new("Enter a sample and report reference, measured airflow, positive sample area and a pressure difference of 50 Pa.", "Proben- und Messberichtreferenz, gemessenen Volumenstrom, positive Probenfläche und 50 Pa Druckdifferenz eingeben.")).build()];
        };
        vec![assessment.utilization(Quantity::new(QuantityKind::AirPermeability, value), Quantity::new(QuantityKind::AirPermeability, 0.1)).status(if passes { CheckStatus::Info } else { CheckStatus::Warning }).explanation(LocalizedCopy::new(
            "Material sample comparison with the FLiB/dena 50 Pa benchmark, corroborated by WTA E-6-9:2024 Annex 2. Assess installed joints, whole-building airtightness and DIN 4108-7 §5 proof separately. The benchmark is published guidance, not a verified figure from DIN Annex A.",
            "Baustoffprobenvergleich mit dem 50-Pa-Richtwert von FLiB/dena, bestätigt durch WTA E-6-9:2024 Anhang 2. Einbaufugen, Gebäudeluftdichtheit und den Nachweis nach DIN 4108-7 §5 gesondert beurteilen. Der Richtwert stammt aus veröffentlichter Fachinformation und ist kein überprüfter Wert aus DIN Anhang A.",
        )).build()]
    }
}
