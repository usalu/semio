use semio_s_artifact_norm_en1990_inferences::evaluate;
use semio_s_artifact_norm_en1990_io::text::snapshot::decode_en1990_dsl;
use semio_s_plugin_norm_compliance::CheckStatus;

fn decoded() -> semio_s_artifact_norm_en1990_model::En1990Snapshot {
    decode_en1990_dsl(crate::fatigue_compliant::PRIMARY_TEXT).expect("fatigue-compliant DSL decodes")
}

#[test]
fn primary_asset_decodes_to_the_reference_snapshot() {
    assert_eq!(decoded(), crate::fatigue_compliant::reference_snapshot());
}

#[test]
fn decoded_example_complies_with_no_failing_check() {
    let report = evaluate(&decoded());
    assert!(!report.checks.is_empty());
    assert!(report.failing().next().is_none(), "fails: {:?}", report.failing().map(|c| c.id.clone()).collect::<Vec<_>>());
    let damage = report.checks.iter().find(|c| c.id == "en1990.fat.damage.beam-B1").expect("fatigue damage check present");
    assert_eq!(damage.status, CheckStatus::UnverifiedBasis);
}

/// 🧾️ The fatigue row is complete and waits only for the confirmed values of the S-N curve; the design strength of the material rests on entered values alone and passes.
#[test]
fn fatigue_rows_are_complete_and_wait_only_for_confirmed_norm_values() {
    let report = evaluate(&decoded());
    let row = |id: &str| report.checks.iter().find(|check| check.id == id).unwrap_or_else(|| panic!("missing {id}"));
    let damage = row("en1990.fat.damage.beam-B1");
    assert!((damage.utilization - 0.07275465909114365).abs() < 1e-12, "{}", damage.utilization);
    assert!(damage.ndps().iter().any(|id| id == "ndp.en1993.1-9.sn.n-c") && damage.remedies.is_empty(), "no entry is missing: {:?}", damage.remedies);
    let material = row("en1990.e10.material.beam-B1");
    assert_eq!(material.status, CheckStatus::Pass);
    assert!((material.utilization - 210.0 * 1.1 / 235.0).abs() < 1e-12, "{}", material.utilization);
}
