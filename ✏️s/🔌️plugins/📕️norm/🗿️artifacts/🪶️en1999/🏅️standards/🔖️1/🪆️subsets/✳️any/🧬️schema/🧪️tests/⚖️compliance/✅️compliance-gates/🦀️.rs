//! ✅️ Compliance gates of the EN 1999 compliance tests: the compliant and non-compliant example reports, the remedy laws, the bundled DSL and the Python oracle. See [`super`].

use super::*;

/// 🧾️ The verdict law of a compliant document: no failing check, every utilisation within 1, and the report complies exactly when no check rests on an NDP that was not double-keyed from the print (the registry marks none of the EN 1999 rows verified; verification is a human double-key), so each `UnverifiedBasis` check cites at least one such NDP.
fn assert_compliant_up_to_the_basis(report: &semio_s_plugin_norm_compliance::CheckReport) {
    let failing: Vec<_> = report.failing().map(|c| c.id.clone()).collect();
    assert!(failing.is_empty(), "failing checks: {failing:?}");
    assert!(report.worst_utilization() <= 1.0, "worst utilisation {}", report.worst_utilization());
    assert_eq!(report.complies(), report.unverified().next().is_none(), "complies exactly without an unverified basis");
    for check in report.unverified() {
        assert!(check.ndps().iter().any(|id| !semio_s_plugin_norm_compliance::ndp_is_verified_for(id, check.annex)), "{} is unverified without an unverified NDP: {:?}", check.id, check.ndps());
    }
}

#[test]
fn compliant_example_passes() {
    assert_compliant_up_to_the_basis(&evaluate_structure(&En1999Snapshot::compliant_roof_purlin()));
}

#[test]
fn noncompliant_example_has_multiple_fails_with_remedies() {
    let report = evaluate_structure(&En1999Snapshot::noncompliant_multi_fail());
    let fails: Vec<_> = report.failing().collect();
    assert!(fails.len() >= 3, "expected >=3 fails, got {}", fails.len());
    for f in &fails {
        assert!(!f.remedies.is_empty(), "fail {} missing remedies", f.id);
    }
}

#[test]
fn de_and_en_gamma_identical() {
    let mut de = En1999Snapshot::compliant_roof_purlin();
    de.annex = AnnexChoice::De;
    let mut en = de.clone();
    en.annex = AnnexChoice::En;
    let r_de = evaluate_structure(&de);
    let r_en = evaluate_structure(&en);
    assert_eq!(r_de.checks.len(), r_en.checks.len());
    for (a, b) in r_de.checks.iter().zip(r_en.checks.iter()) {
        if a.id.contains("1-3.fat") { continue; }
        assert!((a.utilization - b.utilization).abs() < 1e-9, "{} {} vs {}", a.id, a.utilization, b.utilization);
    }
}

#[test]
fn remedy_paths_use_id_selectors_and_resolve_in_snapshot() {
    let doc = En1999Snapshot::noncompliant_multi_fail();
    let report = evaluate_structure(&doc);
    let tree = serde_json::to_value(&doc).expect("snapshot json");
    let mut seen = 0usize;
    for check in report.failing() {
        for remedy in &check.remedies {
            let path = &remedy.target.path;
            if path.is_empty() {
                continue;
            }
            assert!(path_grammar_ok(path), "path '{path}' must use field / [index] / [id=…] grammar");
            assert!(
                resolve_path(&tree, path).is_some(),
                "remedy path '{path}' must address an existing element+field in the snapshot"
            );
            seen += 1;
        }
    }
    assert!(seen >= 2, "expected ≥2 remedy paths to validate, got {seen}");
}

#[test]
fn remedy_law_writing_required_improves_fail() {
    let doc = En1999Snapshot::noncompliant_multi_fail();
    let report = evaluate_structure(&doc);
    let mut tree = serde_json::to_value(&doc).expect("json");
    let mut applied = 0usize;
    let mut targeted_ids: Vec<String> = Vec::new();
    for fail in report.failing() {
        if applied >= 2 {
            break;
        }
        for remedy in &fail.remedies {
            if !remedy.applicable || !remedy.options.is_empty() {
                continue;
            }
            let path = remedy.target.path.as_str();
            if path.is_empty() {
                continue;
            }
            let required = remedy.required.value;
            if let Err(e) = set_number_at_path(&mut tree, path, required) {
                if set_u64_at_path(&mut tree, path, required.round() as u64).is_err() {
                    continue;
                }
            }
            applied += 1;
            targeted_ids.push(fail.id.clone());
            break;
        }
    }
    assert!(applied >= 2, "expected ≥2 distinct applicable remedies applied, got {applied}");
    let corrected: En1999Snapshot = serde_json::from_value(tree).expect("decode");
    let after = evaluate_structure(&corrected);
    for id in &targeted_ids {
        let before = report.checks.iter().find(|c| c.id == *id).expect("before");
        let now = after.checks.iter().find(|c| c.id == *id).expect("after");
        let pass_or_better = matches!(now.status, CheckStatus::Pass)
            || now.utilization <= 1.0 + 1e-9
            || now.utilization < before.utilization - 1e-6;
        assert!(
            pass_or_better,
            "remedy for {id} must reach Pass or u≤1 (before u={}, after u={}, status={:?})",
            before.utilization, now.utilization, now.status
        );
    }
}

#[test]
fn chi_never_read_from_snapshot() {
    let json = serde_json::to_value(En1999Snapshot::example(semio_s_plugin_norm_compliance::AnnexChoice::De)).unwrap();
    assert!(json.get("chi").is_none());
}

#[test]
fn bundled_dsl_parses_and_evaluates_compliant() {
    let dsl = include_str!("../../../../🖼️assets/🏠️aluminium-roof-purlin/🏠️aluminium-roof-purlin/🗣️.dsl.semio");
    let snap = decode_en1999_dsl(dsl).expect("bundled DSL must parse");
    assert_compliant_up_to_the_basis(&evaluate_structure(&snap));
    assert_eq!(snap, En1999Snapshot::compliant_roof_purlin());
    let _ = encode_en1999_dsl(&snap);
}

#[test]
fn python_oracle_matches_rust_utilizations_within_half_percent() {
    for (label, snap) in [
        ("compliant", En1999Snapshot::compliant_roof_purlin()),
        ("noncompliant", En1999Snapshot::noncompliant_multi_fail()),
    ]
    .into_iter()
    .chain(safe_side::variants())
    {
        let rust = evaluate_structure(&snap);
        let input = semio_s_artifact_norm_en1999_io::text::snapshot::encode_en1999_snapshot_json(&snap);
        let mut child = semio_s_plugin_norm_compliance::python_oracle::command()
            .arg(oracle_script())
            .arg("--json")
            .stdin(std::process::Stdio::piped())
            .stdout(std::process::Stdio::piped())
            .stderr(std::process::Stdio::piped())
            .spawn()
            .unwrap_or_else(|e| panic!("oracle spawn failed: {e}"));
        {
            use std::io::Write;
            child.stdin.as_mut().unwrap().write_all(input.as_bytes()).unwrap();
        }
        let output = child.wait_with_output().unwrap();
        assert!(
            output.status.success(),
            "{label} oracle stderr={}",
            String::from_utf8_lossy(&output.stderr)
        );
        let py: serde_json::Value = serde_json::from_slice(&output.stdout).expect("oracle json");
        let py_checks = py.get("checks").and_then(|c| c.as_array()).expect("checks array");
        let mut seen = std::collections::BTreeSet::new();
        for pc in py_checks {
            let id = pc.get("id").and_then(|v| v.as_str()).expect("oracle id");
            let pu = pc.get("utilization").and_then(|v| v.as_f64()).expect("oracle utilization");
            let rc = rust.checks.iter().find(|c| c.id == id).unwrap_or_else(|| panic!("{label}: oracle check {id} has no Rust counterpart"));
            let denom = pu.abs().max(rc.utilization.abs()).max(1e-9);
            let rel = (pu - rc.utilization).abs() / denom;
            assert!(rel <= 0.005 || (pu - rc.utilization).abs() <= 0.005, "{label} check {id}: python={pu} rust={} rel={rel}", rc.utilization);
            seen.insert(id.to_owned());
        }
        let uncovered: Vec<&str> = rust.checks.iter()
            .filter(|c| ["en1999.6.", "en1999.7.", "en1999.8.", "en1999.1-"].iter().any(|p| c.id.starts_with(p)) && c.status != CheckStatus::NotApplicable && !c.id.ends_with(".empty") && !seen.contains(&c.id))
            .map(|c| c.id.as_str())
            .collect();
        assert!(uncovered.is_empty(), "{label}: Rust checks not covered by the oracle: {uncovered:?}");
        assert!(seen.len() >= 40, "{label}: expected >=40 oracle checks, got {}", seen.len());
    }
}

/// 🔮️ EN 1999 third-party oracle cases: the shared harness recomputes every blessed case in `🧪️tests/🧫️fixtures/🔮️oracle-cases` with the registered libraries and independent formulations and fails on any mismatch beyond the tolerance profile or between references.
#[test]
fn third_party_libraries_reproduce_the_blessed_oracle_cases() {
    let verified = semio_s_plugin_norm_compliance::python_oracle::verify_cases_above(env!("CARGO_MANIFEST_DIR"));
    assert!(verified >= 7, "expected at least 7 verified oracle cases, got {verified}");
}

/// 🎯️ EN 1999 third-party cross-check: the independent script recomputes A-02, A-21, A-22, A-60, A-62 and A-70..A-72 with sympy, shapely, scipy, numpy, sectionproperties and anastruct; the Rust evaluation of the very same documents must agree.
#[test]
fn third_party_cross_check_agrees_with_rust() {
    let script = family_any_dir().join("🔮️oracles").join("🎯️third-party-crosscheck").join("🐍️.py");
    let output = semio_s_plugin_norm_compliance::python_oracle::command().arg(script).output().unwrap_or_else(|e| panic!("cross-check spawn failed: {e}"));
    assert!(output.status.success(), "cross-check stderr={}", String::from_utf8_lossy(&output.stderr));
    let py: serde_json::Value = serde_json::from_slice(&output.stdout).expect("cross-check json");
    let rows = py["rows"].as_array().expect("rows");
    assert!(rows.len() >= 52, "expected >=52 cross-check rows, got {}", rows.len());
    for row in rows {
        let rel = row["rel"].as_f64().expect("rel");
        assert!(rel <= 5e-2, "{} rel={rel}", row["name"]);
    }
    for (id, entry) in py["spec_rows"].as_object().expect("spec_rows") {
        assert!(entry["checks"].as_array().is_some_and(|c| !c.is_empty()), "spec row {id} has no checks");
    }
    let template = serde_json::to_value(En1999Snapshot::compliant_roof_purlin()).unwrap();
    let (mut documents, mut widths) = (0, 0);
    for row in rows {
        let name = row["name"].as_str().unwrap();
        let theirs = row["theirs"].as_f64().unwrap();
        if let Some(element) = row.get("element") {
            let element: semio_s_artifact_norm_en1999_model::PlateElement = serde_json::from_value(element.clone()).unwrap_or_else(|e| panic!("{name}: {e}"));
            let ours = part_1_1::haz_width_for(&element);
            assert!((ours - theirs).abs() <= 1e-12, "{name}: rust={ours} sympy={theirs}");
            widths += 1;
        }
        if let Some(document) = row.get("document") {
            let mut tree = document.clone();
            for (key, value) in template.as_object().unwrap() {
                if value.is_array() {
                    tree.as_object_mut().unwrap().entry(key.clone()).or_insert_with(|| serde_json::json!([]));
                }
            }
            let snapshot: En1999Snapshot = serde_json::from_value(tree).unwrap_or_else(|e| panic!("{name}: {e}"));
            let id = row["check_id"].as_str().unwrap();
            let report = evaluate_structure(&snapshot);
            let check = report.checks.iter().find(|c| c.id == id).unwrap_or_else(|| panic!("{name}: Rust has no check {id}"));
            assert!((check.utilization - theirs).abs() <= 5e-3 * theirs.abs().max(1e-9), "{name}: rust={} third-party={theirs}", check.utilization);
            documents += 1;
        }
    }
    assert_eq!(widths, 10, "A-02 b_haz rows");
    assert_eq!(documents, 11, "A-21 and A-22 utilisation rows");
}

/// 🔄️ EN 1999-1-3 7.1 S-N hand values of detail category 71 (`m1 = 4.3`, `m2 = 6.3`, `N = 6e6`) at the annex γ_Mf of the document: `Δσ_D = Δσ_C (2e6 / 5e6)^(1/m1)`, `Δσ_R(N > N_D) = Δσ_D (5e6 / N)^(1/m2)`, range check `Δσ_Ed / (Δσ_R / γ_Mf)`, damage `N / N_allow` with `N_allow` at `γ_Mf Δσ_Ed` (zero below the cut-off `Δσ_L`), and the fire ceiling of a vanished resistance (k_θ = 0) as one finite utilisation of 1e6 for the sum of terms.
#[test]
fn fatigue_and_fire_rows_follow_the_hand_s_n_curve_and_the_fire_ceiling() {
    use semio_s_artifact_norm_en1999_io::text::snapshot::decode_en1999_snapshot_json;
    let gamma_mf = na_de::AnnexParams::de().gamma_mf;
    let (dc, m1, m2, n) = (71.0e6_f64, 4.3_f64, 6.3_f64, 6.0e6_f64);
    let delta_d = dc * (2.0e6_f64 / 5.0e6).powf(1.0 / m1);
    let delta_l = delta_d * (5.0e6_f64 / 1.0e8).powf(1.0 / m2);
    let resistance = delta_d * (5.0e6_f64 / n).powf(1.0 / m2) / gamma_mf;
    let damage = |ds: f64| {
        let d = ds * gamma_mf;
        if d < delta_l { 0.0 } else { n / if d >= delta_d { 2.0e6 * (dc / d).powf(m1) } else { 5.0e6 * (delta_d / d).powf(m2) } }
    };
    let row = |text: &str, id: &str| evaluate_structure(&decode_en1999_snapshot_json(text).expect("fixture")).checks.into_iter().find(|c| c.id == id).unwrap_or_else(|| panic!("missing {id}")).utilization;
    let spread = include_str!("../../../../🧪️tests/🧫️fixtures/🚦️check-outcome/bolts-spread-fail/🔣️.json");
    let overload = include_str!("../../../../🧪️tests/🧫️fixtures/🚦️check-outcome/overload-fail/🔣️.json");
    let close = |a: f64, b: f64| assert!((a - b).abs() <= 1e-9 * b.abs().max(1.0), "{a} !≈ {b}");
    close(row(spread, "en1999.1-3.fat.range.fat-1"), 35.0e6 / resistance);
    close(row(spread, "en1999.1-3.fat.fat-1"), damage(35.0e6));
    close(row(overload, "en1999.1-3.fat.fat-1"), damage(90.0e6));
    close(row(overload, "en1999.1-3.fat.range.fat-1"), 90.0e6 / resistance);
    close(row(include_str!("../../../../🧪️tests/🧫️fixtures/🧬️mutations/❄️change-sheet-action-category/✅apply/🔣️.after.json"), "en1999.1-2.fire.fire-1"), 1.0e6);
}

/// 🏷️ The name of an outcome document is a promise: `-pass` has no failing check, `-fail` has at least one. The oracle side is `broken_promises` of `🔮️oracles/🚦️check-outcome/🐍️.py`.
#[test]
fn an_outcome_document_keeps_the_promise_of_its_name() {
    use semio_s_artifact_norm_en1999_io::text::snapshot::decode_en1999_snapshot_json;
    let folder = family_any_dir().join("🧪️tests/🧫️fixtures/🚦️check-outcome");
    let (mut passing, mut failing) = (0, 0);
    for entry in std::fs::read_dir(&folder).expect("the outcome fixtures are readable").map(|entry| entry.expect("directory entry").path()) {
        let name = entry.file_name().and_then(|n| n.to_str()).expect("a readable name").to_owned();
        let document = decode_en1999_snapshot_json(&std::fs::read_to_string(entry.join("🔣️.json")).expect("the document is readable")).unwrap_or_else(|e| panic!("{name}: {e}"));
        let fails: Vec<String> = evaluate_structure(&document).failing().map(|c| c.id.clone()).collect();
        if name.ends_with("-pass") {
            passing += 1;
            assert!(fails.is_empty(), "{name} promises to pass but fails {fails:?}");
        }
        if name.ends_with("-fail") {
            failing += 1;
            assert!(!fails.is_empty(), "{name} promises to fail but no check fails");
        }
    }
    assert!(passing > 0 && failing > 0, "{passing} passing and {failing} failing documents in {folder:?}");
}
