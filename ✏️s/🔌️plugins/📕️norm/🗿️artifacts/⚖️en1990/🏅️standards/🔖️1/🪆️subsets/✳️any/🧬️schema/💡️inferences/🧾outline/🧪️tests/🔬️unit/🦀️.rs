use crate::outline::*;

#[semio_framework_async_macros::async_test]
async fn outline_field_count_matches_section_outline_length() {
    let outline = En1990Outline::compute(&En1990Snapshot::example(semio_s_plugin_norm_compliance::AnnexChoice::De));
    assert_eq!(outline.field_count as usize, outline.section_outline.len());
}

#[semio_framework_async_macros::async_test]
async fn outline_is_deterministic() {
    let snapshot = En1990Snapshot::example(semio_s_plugin_norm_compliance::AnnexChoice::De);
    assert_eq!(En1990Outline::compute(&snapshot), En1990Outline::compute(&snapshot));
}

#[semio_framework_async_macros::async_test]
async fn outline_counts_checks_from_norm_computation() {
    let outline = En1990Outline::compute(&En1990Snapshot::example(semio_s_plugin_norm_compliance::AnnexChoice::De));
    assert!(outline.check_count > 0);
    assert!(outline.pass_count <= outline.check_count, "pass count cannot exceed total checks");
    assert!(!outline.governing_clause.is_empty());
    assert!(outline.governing_utilization > 0.0);
}

/// 👑️ The road bridge fails STR at 2.13 while its fatigue range, superseded by the damage sum, reaches 5.91 without failing: the outline names the failure.
#[semio_framework_async_macros::async_test]
async fn outline_names_the_failing_check_before_a_higher_utilisation() {
    let snapshot: En1990Snapshot = serde_json::from_str(include_str!("../../../../../🧪️tests/🧫️fixtures/🚦️check-outcome/road-bridge-showcase-fail/🔣️.json")).expect("fixture");
    let (outline, report) = (En1990Outline::compute(&snapshot), crate::evaluate(&snapshot));
    let worst = report.checks.iter().filter(|check| check.status == CheckStatus::Fail).map(|check| check.utilization).fold(0.0, f64::max);
    let range = report.checks.iter().find(|check| check.id == "en1990.fat.span-1").expect("fatigue range");
    assert!(range.status != CheckStatus::Fail && range.utilization > worst);
    assert_eq!(outline.governing_utilization, worst);
    assert!(report.checks.iter().any(|check| check.status == CheckStatus::Fail && check.utilization == worst && check.clause.to_string() == outline.governing_clause));
}
