use semio_s_artifact_norm_en1997_inferences::evaluate;
use semio_s_artifact_norm_en1997_io::text::snapshot::decode_en1997_dsl;
use semio_s_plugin_norm_compliance::CheckStatus;

#[test]
fn primary_asset_complies_with_no_failing_check() {
    let snapshot = decode_en1997_dsl(crate::compliant::PRIMARY_TEXT).expect("compliant DSL decodes");
    let report = evaluate(&snapshot);
    assert!(!report.checks.is_empty());
    assert!(report.failing().next().is_none(), "fails: {:?}", report.failing().map(|c| c.id.clone()).collect::<Vec<_>>());
    let precautions = report.checks.iter().find(|c| c.id == "en1997.6.5.4.eccentricity.footing-F1.lc-bsP").expect("eccentricity check present");
    assert_eq!(precautions.status, CheckStatus::Pass, "documented precautions rest on no open norm value: {}", precautions.explanation.en);
}

/// ⚖️ The main strength rows are complete: the utilisation of the independent oracle, no input missing, and only the cited norm values that nobody has confirmed yet keep them open.
#[test]
fn strength_rows_are_complete_and_wait_only_for_confirmed_norm_values() {
    let report = evaluate(&decode_en1997_dsl(crate::compliant::PRIMARY_TEXT).expect("the example decodes"));
    for (id, utilization) in [
        ("en1997.6.5.bearing.footing-F1.lc-bsP", 0.174232126),
        ("en1997.7.6.2.compression.pile-P1", 0.506021910),
        ("en1997.9.sliding.wall-W1", 0.538314306),
        ("en1997.9.overturning.wall-W1", 0.353370139),
        ("en1997.10.upl.upl-U1", 0.709876543),
    ] {
        let check = report.checks.iter().find(|c| c.id == id).unwrap_or_else(|| panic!("no check {id}"));
        assert!((check.utilization - utilization).abs() <= 1e-6 * utilization, "{id}: {} against {utilization}", check.utilization);
        assert!(check.status == CheckStatus::UnverifiedBasis && check.unverified_basis() && !check.ndps().is_empty(), "{id}: {:?} {:?}", check.status, check.ndps());
        assert!(check.remedies.is_empty(), "{id} waits for an input: {:?}", check.remedies.iter().map(|r| r.target.path.clone()).collect::<Vec<_>>());
    }
}
