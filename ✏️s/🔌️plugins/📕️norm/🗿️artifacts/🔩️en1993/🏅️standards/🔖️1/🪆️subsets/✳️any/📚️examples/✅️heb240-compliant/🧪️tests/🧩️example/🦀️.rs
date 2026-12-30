use semio_s_artifact_norm_en1993_inferences::evaluate;
use semio_s_artifact_norm_en1993_io::text::snapshot::decode_en1993_dsl;

#[test]
fn decoded_example_has_no_failing_check() {
    let snapshot = decode_en1993_dsl(crate::heb240_compliant::PRIMARY_TEXT).expect("heb240-compliant DSL decodes");
    let report = evaluate(&snapshot);
    assert!(report.failing().next().is_none(), "fails: {:?}", report.failing().map(|c| c.id.clone()).collect::<Vec<_>>());
    assert!(report.checks.iter().any(|c| c.status == semio_s_plugin_norm_compliance::CheckStatus::Pass), "at least one check must pass");
}

/// ⚖️ The main rows of the example against the independent Python oracle: every input is entered, and only norm values that nobody has confirmed keep them open.
#[test]
fn strength_rows_are_complete_and_wait_only_for_confirmed_norm_values() {
    use semio_s_plugin_norm_compliance::CheckStatus;

    let snapshot = decode_en1993_dsl(crate::heb240_compliant::PRIMARY_TEXT).expect("heb240-compliant DSL decodes");
    let report = evaluate(&snapshot);
    let worst = |family: &str| report.checks.iter().filter(|c| c.id.starts_with(family)).max_by(|a, b| a.utilization.total_cmp(&b.utilization)).unwrap_or_else(|| panic!("{family} is missing"));
    for (family, utilization, open_value) in [
        ("en1993.6.2.4.n.", 0.05314895030560723, "ndp.en1993.gamma-m0"),
        ("en1993.6.2.5.my.", 0.2140082661209422, "ndp.en1993.gamma-m0"),
        ("en1993.6.2.6.vz.", 0.1016451576913616, "ndp.en1993.gamma-m0"),
        ("en1993.6.3.1.nb.", 0.09365187872091062, "ndp.en1993.gamma-m1"),
        ("en1993.6.3.2.mb.", 0.24689267187614428, "ndp.en1993.gamma-m1"),
        ("en1993.6.3.3.intb.", 0.3272800207590675, "ndp.en1993.gamma-m1"),
        ("en1993.1-8.3.6.shear.", 0.20062579719387755, "ndp.en1993.gamma-m2"),
        ("en1993.1-8.3.6.bearing.", 0.18753776235547864, "ndp.en1993.gamma-m2"),
    ] {
        let check = worst(family);
        assert_eq!(check.status, CheckStatus::UnverifiedBasis, "{}", check.id);
        assert!(!check.evidence_only && check.remedies.is_empty(), "{} compares demand and resistance, no entry is missing", check.id);
        assert!((check.utilization - utilization).abs() <= 1e-2 * utilization, "{}: {} instead of {utilization}", check.id, check.utilization);
        assert!(check.unverified_basis() && check.ndps().iter().any(|cited| cited == open_value), "{} cites {open_value}: {:?}", check.id, check.ndps());
    }
    let deflection = worst("en1993.7.sls.");
    assert_eq!(deflection.status, CheckStatus::Pass, "the entered deflection limit rests on no norm value");
    assert!((deflection.utilization - 0.3030798020806902).abs() <= 1e-2 * 0.3030798020806902);
}
