//! 🔬️ End-to-end compliance report for hierarchical din16798 subjects.

use crate::evaluate;
use semio_s_artifact_norm_din16798_model::Din16798Snapshot;

#[test]
fn residential_example_evaluates_unoccupied_airflow_separately() {
    use semio_s_plugin_norm_compliance::{AnnexChoice, CheckStatus};
    let mut document=Din16798Snapshot::residential_method3();
    let row=|snapshot:&Din16798Snapshot|evaluate(snapshot).checks.into_iter()
        .find(|check|check.id=="din16798-1.vent.unoccupied.zone-flat").unwrap();
    for (delivered,meets,status) in [(40.0,true,CheckStatus::UnverifiedBasis),(30.0,false,CheckStatus::Fail)] {
        document.zones[0].unoccupied_ventilation.as_mut().unwrap().outdoor_air_m3_h=delivered;
        let check=row(&document);
        assert_eq!(check.status,status,"an unconfirmed dwelling rate never passes, and too little air fails");
        assert!(check.explanation.en.contains("Unverified basis") && check.explanation.de.contains("Ungeprüfte Grundlage"));
        assert_eq!(check.remedies.iter().any(|remedy|remedy.target.path=="zones[id=zone-flat].unoccupiedVentilation.outdoorAirM3H"),!meets);
        assert_eq!(check.computed.value>=check.limit.value,meets,"the airflow ratio stays visible");
        assert_eq!(*check.ndps(),["ndp.en16798-1.unoccupied.residential-min","ndp.en16798-1.unoccupied.residential-max"]);
    }
    document.zones[0].unoccupied_ventilation.as_mut().unwrap().residential_design_rate_l_per_s_m2=0.2;
    assert_eq!(row(&document).limit.value,0.0,"a rate outside the registered range yields no requirement");
    document.annex=AnnexChoice::De;
    assert_eq!(row(&document).status,CheckStatus::UnverifiedBasis);
}

#[test]
fn compliant_office_evaluates_without_a_failing_row() {
    let report = evaluate(&Din16798Snapshot::compliant_office());
    assert_eq!(report.summary.fail, 0, "fails: {:?}", report.failing().map(|check| check.id.clone()).collect::<Vec<_>>());
    assert!(report.summary.total > 10);
}

#[test]
fn noncompliant_office_evaluate_fails_across_parts() {
    let report = evaluate(&Din16798Snapshot::noncompliant_office());
    assert!(!report.complies());
    let parts: std::collections::BTreeSet<_> = report.failing().map(|c| c.part.as_str()).collect();
    assert!(parts.contains("DIN EN 16798-1"));
    assert!(parts.iter().any(|p| p.contains("16798-3") || p.contains("16798-5") || p.contains("16798-7") || p.contains("16798-17")), "parts={parts:?}");
}

#[test]
fn empty_zones_marks_na_not_hard_fail_only() {
    let mut doc = Din16798Snapshot::compliant_office();
    doc.zones.clear();
    let report = evaluate(&doc);
    assert!(report.summary.not_applicable >= 1);
}
