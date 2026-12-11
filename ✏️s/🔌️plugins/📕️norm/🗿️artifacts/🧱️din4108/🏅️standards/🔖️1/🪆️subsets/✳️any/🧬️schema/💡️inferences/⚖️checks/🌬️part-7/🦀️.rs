//! 🌬️ DIN 4108-7 of the compliance checks: the recorded airtightness rate and pressure-test cases. See [`super`].

//#region 🔖️ComplianceHelpers
// #region 🔖️Part7
use crate::*;
use semio_s_plugin_norm_compliance::CheckStatus;

#[path = "📋️concept/🦀️.rs"]
pub(crate) mod concept;

#[path = "🧪️material/🦀️.rs"]
pub(crate) mod material;

#[path = "📏️pressure/🦀️.rs"]
pub mod pressure_test;

/// 📏️ Volume-normalised limit under GModG §26(2).
pub fn n50_limit(has_mechanical_ventilation: bool) -> f64 {
    if has_mechanical_ventilation { 1.5 } else { 3.0 }
}

/// 🧾️ Record the entered airflow rate while the building scope and test method remain unknown.
pub fn record_airtightness(n50: f64) -> CheckResult {
    let title = loc("Recorded airtightness rate n50", "Erfasste Luftwechselrate n50");
    let subject = SubjectRef::new("", "airtightnessN50", title.clone());
    let mut result = CheckResult::assess(
        "din4108-7.n50", "DIN 4108-7:2026-04", ClauseId::new("DIN 4108-7", "§5", "n50"), subject, title,
    ).annex(AnnexChoice::De);
    let valid = n50.is_finite() && n50 >= 0.0;
    if valid {
        result = result.informative(Quantity::new(QuantityKind::VentilationRate, n50));
    }
    result.status(CheckStatus::UnverifiedBasis).explanation(if valid {
        loc("Record the building scope and the DIN EN ISO 9972 method 3 test evidence before assessing the measured rate.", "Vor der Bewertung der Messung den Anwendungsbereich des Gebäudes und den Prüfnachweis nach DIN EN ISO 9972, Verfahren 3, dokumentieren.")
    } else {
        loc("Enter a finite, non-negative measurement and document its test basis.", "Einen endlichen, nichtnegativen Messwert eingeben und seine Prüfgrundlage dokumentieren.")
    }).build()
}
// #endregion 🔖️Part7
//#endregion 🔖️ComplianceHelpers
