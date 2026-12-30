//! 🌬️ DIN 4108-7 of the compliance checks: the entered airtightness rate against its limit and the pressure-test cases. See [`super`].

//#region 🔖️ComplianceHelpers
// #region 🔖️Part7
use crate::*;
use semio_s_plugin_norm_compliance::{within_limit, CheckStatus};

pub(crate) use semio_s_artifact_norm_din4108_airtightness_plans as concept;

#[path = "🧪️material/🦀️.rs"]
pub(crate) mod material;

#[path = "📏️pressure/🦀️.rs"]
pub mod pressure_test;

/// 📏️ Volume-normalised limit under GModG §26(2).
pub fn n50_limit(has_mechanical_ventilation: bool) -> f64 {
    if has_mechanical_ventilation { 1.5 } else { 3.0 }
}

/// 🌬️ The entered air change rate against [`n50_limit`]: a rate above it fails, a rate within it stays open until the test evidence is recorded, and an impossible one fails by name. With `by_envelope_area` the building is judged by its envelope area ([`pressure_test::judged_by_envelope_area`]), so the row only reports the rate.
/// See [GModG §26](https://www.gesetze-im-internet.de/geg/__26.html).
pub fn check_airtightness(n50: f64, has_mechanical_ventilation: bool, by_envelope_area: bool) -> CheckResult {
    let title = loc("Airtightness rate n50", "Luftwechselrate n50");
    let clause = ClauseId::new("DIN 4108-7", "§5", "n50");
    if let Some(gap) = airtightness_gap(n50) {
        return gap.check("din4108-7.n50".into(), "DIN 4108-7:2026-04", clause, title);
    }
    let subject = SubjectRef::new("", "airtightnessN50", title.clone());
    let (computed, limit) = (Quantity::new(QuantityKind::VentilationRate, n50), n50_limit(has_mechanical_ventilation));
    let maximum = Quantity::new(QuantityKind::VentilationRate, limit);
    let check = CheckResult::assess("din4108-7.n50", "DIN 4108-7:2026-04", clause, subject.clone(), title).annex(AnnexChoice::De);
    if by_envelope_area {
        return check
            .informative(computed)
            .status(CheckStatus::UnverifiedBasis)
            .explanation(loc(
                "The building has more than 1,500 m³, so the limit applies to the envelope area. The pressure test case judges it; this rate alone proves nothing.",
                "Das Gebäude hat mehr als 1.500 m³, daher gilt der Grenzwert für die Hüllfläche. Der Fall zur Differenzdruckmessung beurteilt ihn; dieser Wert allein weist nichts nach.",
            ))
            .build();
    }
    let (system, system_de) = if has_mechanical_ventilation { ("with", "mit raumlufttechnischer Anlage") } else { ("without", "ohne raumlufttechnische Anlage") };
    let (found, found_de) = (format!("n50 = {n50:.2} 1/h against at most {limit:.1} 1/h {system} mechanical ventilation."), format!("n50 = {} 1/h gegenüber höchstens {} 1/h {system_de}.", semio_s_plugin_norm_compliance::german_number(format_args!("{n50:.2}")), semio_s_plugin_norm_compliance::german_number(format_args!("{limit:.1}"))));
    let check = check.utilization(computed, maximum);
    if within_limit(n50 / limit) {
        return check
            .status(CheckStatus::UnverifiedBasis)
            .explanation(loc(
                &format!("{found} The rate is within the limit, but the test evidence is missing. Record the pressure test as a case."),
                &format!("{found_de} Der Wert hält den Grenzwert ein, der Prüfnachweis fehlt aber. Die Differenzdruckmessung als Fall erfassen."),
            ))
            .build();
    }
    let mut remedy = Remedy::at_most(subject, computed, maximum, loc("Seal the leakage paths and repeat the pressure test. Record the new measured rate.", "Leckagen abdichten und die Differenzdruckmessung wiederholen. Den neu gemessenen Wert erfassen."));
    remedy.applicable = false;
    check
        .explanation(loc(
            &format!("{found} A building of more than 1,500 m³ is judged by its envelope area instead; record that pressure test as a case."),
            &format!("{found_de} Ein Gebäude mit mehr als 1.500 m³ wird stattdessen nach der Hüllfläche beurteilt; diese Messung als Fall erfassen."),
        ))
        .remedy(remedy)
        .build()
}
// #endregion 🔖️Part7
//#endregion 🔖️ComplianceHelpers
