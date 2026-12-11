use semio_s_plugin_norm_compliance::CheckStatus;
use crate::evaluate;
use semio_s_artifact_norm_din4108_model::Din4108Snapshot;
use semio_framework_value::ToValue;

#[test]
fn drying_reserve_evidence_requires_a_unique_existing_element() {
    use semio_s_plugin_norm_compliance::design_case::{CaseCatalogue, DesignCase};
    use semio_s_artifact_norm_din4108_checks::part_3::catalogue::{Din4108PeriodCases, DRYING_RESERVE_ENTRY};
    let mut snap = Din4108Snapshot::compliant_etics_dwelling();
    let entry = Din4108PeriodCases::entries().into_iter().find(|entry| entry.id == DRYING_RESERVE_ENTRY).unwrap();
    let mut case: DesignCase = Din4108PeriodCases::new_document_case(&entry, "reserve-test");
    case.values.texts.insert("reserve_method".into(), "airtight".into());
    case.values.texts.insert("reserve_basis".into(), "confirmed".into());
    case.values.texts.insert("reserve_justification".into(), "Continuous room-side concrete deck".into());
    case.values.texts.insert("reserve_element".into(), "missing".into());
    let case_index = snap.cases.len();
    snap.cases.push((&case).into());
    let status = |snap: &Din4108Snapshot| evaluate(snap).checks.into_iter().find(|check| check.id == "din4108-3.annex-a.basis.reserve-test").unwrap().status;
    assert_eq!(status(&snap), CheckStatus::UnverifiedBasis);
    case.values.texts.insert("reserve_element".into(), snap.elements[0].id.clone());
    snap.cases[case_index] = (&case).into();
    assert_eq!(status(&snap), CheckStatus::Info);
    snap.elements.push(snap.elements[0].clone());
    assert_eq!(status(&snap), CheckStatus::UnverifiedBasis);
}

fn apply_numeric(snap: &mut Din4108Snapshot, path: &str, value: f64) {
    let mut root = semio_framework_value::ToValue::to_value(&*snap);
    semio_s_plugin_norm_app_surface::set_value_at_path(&mut root, path, semio_framework_value::DslValue::float(value)).expect("set");
    *snap = semio_framework_value::FromValue::from_value(root).expect("decode");
}

#[semio_framework_async_macros::async_test]
async fn compliant_example_complies() {
    let report = evaluate(&Din4108Snapshot::compliant_etics_dwelling());
    assert!(report.complies(), "fails: {:?}", report.failing().map(|c| c.id.clone()).collect::<Vec<_>>());
    assert!(report.checks.len() >= 10);
}

#[semio_framework_async_macros::async_test]
async fn failing_example_has_failures_and_remedies() {
    let report = evaluate(&Din4108Snapshot::failing_thin_insulation());
    assert!(!report.complies());
    let fails: Vec<_> = report.failing().collect();
    assert!(fails.len() >= 2);
    for f in fails {
        assert!(!f.remedies.is_empty(), "no remedy on {}", f.id);
        assert!(f.remedies.iter().any(|r| r.applicable), "no applicable remedy on {}", f.id);
    }
    let frsi = report.checks.iter().find(|c| c.id == "din4108-2.frsi.wall-north").unwrap();
    assert_eq!(frsi.status, CheckStatus::Fail);
}

#[semio_framework_async_macros::async_test]
async fn remedy_law_insulation_thickness_fixes_min_r() {
    let mut snap = Din4108Snapshot::failing_thin_insulation();
    let report = evaluate(&snap);
    let fail = report.failing().find(|c| c.id.contains("table3") && c.id.contains("wall-north")).expect("wall table3 fail");
    let remedy = fail.remedies.iter().find(|r| r.applicable && r.target.path.contains("thicknessM")).expect("thickness remedy");
    assert!(remedy.target.path.contains("elements[id=wall-north]"), "{}", remedy.target.path);
    apply_numeric(&mut snap, &remedy.target.path, remedy.required.value.max(remedy.current.value));
    let after = evaluate(&snap);
    let again = after.checks.iter().find(|c| c.id == fail.id).unwrap();
    assert_ne!(again.status, CheckStatus::Fail);
}

#[semio_framework_async_macros::async_test]
async fn bare_n50_value_is_retained_and_flags_the_missing_test_basis() {
    let snap = Din4108Snapshot::failing_thin_insulation();
    let report = evaluate(&snap);
    let result = report.checks.iter().find(|c| c.id == "din4108-7.n50").expect("n50 result");
    assert_eq!(result.status, CheckStatus::UnverifiedBasis);
    assert_eq!(result.computed.value, snap.airtightness_n50);
    assert_eq!(result.clause.part, "§5");
    assert!(result.remedies.is_empty());
}
