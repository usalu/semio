//! ⚖️ EN 1992 compliance numeric worked examples + remedy law + oracle parity.

use semio_framework_test_fixtures::fixture_path;
use semio_s_plugin_norm_compliance::{AnnexChoice, ReliabilityClass};
use semio_s_artifact_norm_en1992_checks::{combine_member_actions, governing};
use semio_s_artifact_norm_en1992_inferences::evaluate;
use semio_s_artifact_norm_en1992_checks::na_de::AnnexParams;
use semio_s_artifact_norm_en1992_checks::part_1_1;
use semio_s_artifact_norm_en1992_model::En1992Snapshot;
use std::path::PathBuf;
use std::process::Command;

#[test]
fn shear_vrdc_worked_example_de() {
    let v_de = part_1_1::shear_v_rd_c_n(0.30, 0.450, 0.15, 30.0e6, 0.01, 0.0, AnnexChoice::De);
    let v_en = part_1_1::shear_v_rd_c_n(0.30, 0.450, 0.15, 30.0e6, 0.01, 0.0, AnnexChoice::En);
    assert!(v_en > v_de, "EN C_Rd,c=0.18/γ_c exceeds DE 0.15/γ_c");
    assert!((v_de / 1e3 - 69.9).abs() < 2.0, "V_Rd,c,DE={v_de} N");
    assert!((v_en / 1e3 - 83.9).abs() < 2.0, "V_Rd,c,EN={v_en} N");
}

#[test]
fn flexure_de_vs_en_divergence() {
    let m_de = part_1_1::flexural_resistance_nm(30.0e6, 0.30, 0.500, 0.450, 1200.0e-6, 500.0e6, 0.0, AnnexChoice::De);
    let m_en = part_1_1::flexural_resistance_nm(30.0e6, 0.30, 0.500, 0.450, 1200.0e-6, 500.0e6, 0.0, AnnexChoice::En);
    assert!(m_en > m_de, "EN M_Rd should exceed DE because α_cc=1.0 vs 0.85");
    assert!((m_de / 1e3 - 208.0).abs() < 40.0, "M_Rd,DE≈208 kNm got {}", m_de / 1e3);
    assert!((m_en / 1e3 - 212.0).abs() < 40.0, "M_Rd,EN≈212 kNm got {}", m_en / 1e3);
    assert_eq!(AnnexParams::de().alpha_cc, 0.85);
    assert_eq!(AnnexParams::en().alpha_cc, 1.0);
}

#[test]
fn cot_theta_limits_follow_the_annex() {
    use semio_s_artifact_norm_en1992_checks::cot_theta_max;
    let de = cot_theta_max(AnnexChoice::De, 30.0, 300.0, 405.0, 0.0, 17.0, 200.0e3);
    assert!((de - 2.194).abs() < 2e-3, "E-03 cot θ,max = {de}");
    assert!((cot_theta_max(AnnexChoice::De, 30.0, 300.0, 405.0, 0.0, 17.0, 90.0e3) - 3.0).abs() < 1e-12);
    assert!((cot_theta_max(AnnexChoice::En, 30.0, 300.0, 405.0, 0.0, 17.0, 200.0e3) - 2.5).abs() < 1e-12);
}

#[test]
fn de_cot_theta_counts_the_concrete_shear_term_once() {
    use semio_s_artifact_norm_en1992_checks::cot_theta_max;
    use semio_s_plugin_norm_compliance::ndp_number;
    assert_eq!(ndp_number("ndp.en1992.vrdcc-c", AnnexChoice::De) * ndp_number("ndp.en1992.vrdcc-k", AnnexChoice::De), 0.24);
    let (fck, bw, z, fcd, v_ed): (f64, f64, f64, f64, f64) = (30.0, 300.0, 405.0, 17.0, 200.0e3);
    let v_rd_cc = 0.5 * 0.48 * fck.cbrt() * bw * z;
    let expected = (1.2 / (1.0 - v_rd_cc / v_ed)).min(3.0);
    assert!((cot_theta_max(AnnexChoice::De, fck, bw, z, 0.0, fcd, v_ed) - expected).abs() < 1e-9, "V_Rd,cc = c 0.48 f_ck^(1/3) b_w z with c = 0.5 once, not 0.5 · 0.48 · 0.48");
}

#[test]
fn deflection_and_anchor_limits_come_from_registry_rows() {
    use semio_s_plugin_norm_compliance::{ndp_cell_common, ndp_number};
    assert_eq!(ndp_number("ndp.en1992.defl-limit-qp", AnnexChoice::En), 250.0);
    assert_eq!(ndp_number("ndp.en1992.defl-limit-after", AnnexChoice::De), 500.0);
    assert_eq!(ndp_cell_common("ndp.en1992.anchor-gamma-ms", &["n", "min"]), 1.4);
    assert_eq!(semio_s_artifact_norm_en1992_checks::gamma_ms(900.0, 400.0, true), 1.5);
    assert!((semio_s_artifact_norm_en1992_checks::gamma_ms(500.0, 300.0, false) - 2.0).abs() < 1e-12);
}

#[test]
fn fire_r60_axis_distance() {
    use semio_s_artifact_norm_en1992_checks::part_1_2_fire;
    use semio_s_artifact_norm_en1992_model::FireRating;
    let a = part_1_2_fire::required_axis_distance_beam_m(0.160, FireRating::R60);
    assert!((a * 1000.0 - 35.0).abs() < 0.5);
}

#[test]
fn compliant_office_frame_has_no_fail() {
    let report = evaluate(&En1992Snapshot::compliant_office_frame());
    assert!(!report.checks.is_empty());
    let fails: Vec<_> = report.failing().map(|c| c.id.clone()).collect();
    assert!(fails.is_empty(), "unexpected fails: {fails:?}");
    assert!(report.checks.iter().any(|c| c.status == semio_s_plugin_norm_compliance::CheckStatus::UnverifiedBasis), "unverified NDP basis is reported, not hidden");
}

#[test]
fn failing_under_reinforced_has_multiple_fails_with_remedies() {
    let report = evaluate(&En1992Snapshot::failing_under_reinforced());
    let fails: Vec<_> = report.failing().collect();
    assert!(fails.len() >= 3, "expected ≥3 fails, got {}", fails.len());
    for f in &fails {
        assert_guided(f);
    }
}

fn assert_guided(check: &semio_s_plugin_norm_compliance::CheckResult) {
    use semio_s_plugin_norm_compliance::RemedyBound;
    assert!(!check.remedies.is_empty(), "fail {} missing remedy", check.id);
    if check.remedies.iter().any(|r| r.applicable) {
        return;
    }
    let notice = check.remedies.iter().find(|r| r.bound == RemedyBound::OneOf && !r.applicable && r.options.is_empty()).unwrap_or_else(|| panic!("fail {} has neither an applicable remedy nor an advisory naming the governing fields", check.id));
    assert!(!notice.action.en.is_empty() && !notice.action.de.is_empty(), "notice of {} lacks EN or DE text", check.id);
}

#[test]
fn gate_blocking_remedies_clear_fail_status() {
    use semio_s_plugin_norm_app_surface::apply_remedy_edit;
    use semio_s_plugin_norm_compliance::CheckStatus;
    use semio_framework_value::FromValue;
use semio_framework_value::ToValue;

    const BLOCKING: &[&str] = &[
        "en1992.6.1.flexure.acc.beam-B1",
        "en1992.7.2.sigma-s.beam-B1",
        "en1992.7.2.sigma-c.beam-B1",
        "en1992.7.2.creep.beam-B1",
        "en1992-4.cone.anc-1",
        "en1992-4.splitting.anc-1",
        "en1992-4.interaction.anc-1",
    ];

    let snap = En1992Snapshot::failing_under_reinforced();
    let report = evaluate(&snap);
    for &id in BLOCKING {
        let check = report.checks.iter().find(|c| c.id == id).unwrap_or_else(|| panic!("missing check {id}"));
        assert!(
            matches!(check.status, CheckStatus::Fail),
            "{id} expected Fail, got {:?}",
            check.status
        );
        let applicables: Vec<usize> = check
            .remedies
            .iter()
            .enumerate()
            .filter(|(_, r)| r.applicable)
            .map(|(i, _)| i)
            .collect();
        assert!(!applicables.is_empty(), "{id} has no applicable remedy");

        let mut cleared = false;
        let mut partials = Vec::new();
        for &remedy_index in &applicables {
            let mut tree = semio_framework_value::ToValue::to_value(&snap);
            apply_remedy_edit(&report, id, remedy_index, 0, &mut tree).unwrap_or_else(|e| panic!("{id} remedy[{remedy_index}] apply: {e:?}"));
            let fixed: En1992Snapshot = semio_framework_value::FromValue::from_value(tree).expect("decode after remedy");
            let after = evaluate(&fixed);
            let updated = after.checks.iter().find(|c| c.id == id).unwrap_or_else(|| panic!("{id} missing after remedy"));
            if !matches!(updated.status, CheckStatus::Fail) {
                cleared = true;
                break;
            }
            partials.push(format!(
                "remedy[{remedy_index}] u {:.4}→{:.4} path={}",
                check.utilization,
                updated.utilization,
                check.remedies[remedy_index].target.path
            ));
        }
        if !cleared && applicables.len() > 1 {
            let mut tree = semio_framework_value::ToValue::to_value(&snap);
            for &remedy_index in &applicables {
                apply_remedy_edit(&report, id, remedy_index, 0, &mut tree).expect("sequential apply");
            }
            let fixed: En1992Snapshot = semio_framework_value::FromValue::from_value(tree).expect("decode sequential");
            let after = evaluate(&fixed);
            let updated = after.checks.iter().find(|c| c.id == id).expect("id after sequential");
            if !matches!(updated.status, CheckStatus::Fail) {
                cleared = true;
            } else {
                partials.push(format!("sequential left u={:.4}", updated.utilization));
            }
        }
        assert!(
            cleared,
            "{id}: no applicable remedy cleared Fail ({})",
            partials.join("; ")
        );
    }
}

#[test]
fn anchor_interaction_joint_remedies_clear_interdependent_failures() {
    use semio_framework_value::{FromValue, ToValue};
    use semio_s_plugin_norm_app_surface::apply_remedy_edit;
    use semio_s_plugin_norm_compliance::CheckStatus;

    let snap = En1992Snapshot::failing_under_reinforced();
    let id = "en1992-4.interaction.anc-1";
    let utilization = |snapshot: &En1992Snapshot| {
        semio_s_artifact_norm_en1992_inferences::evaluate_without_remedies(snapshot)
            .checks
            .into_iter()
            .find(|check| check.id == id)
            .expect(id)
            .utilization
    };
    assert!(utilization(&snap) > 1.0);
    for field in 0..3 {
        let mut single = snap.clone();
        let anchor = &mut single.anchors[0];
        match field {
            0 => anchor.h_ef *= 8.0,
            1 => anchor.c1 *= 8.0,
            _ => anchor.a_s *= 8.0,
        }
        assert!(utilization(&single) > 1.0, "field {field} unexpectedly passes alone");
    }
    let report = evaluate(&snap);
    let check = report.checks.iter().find(|c| c.id == id).unwrap();
    assert_eq!(check.status, CheckStatus::Fail);
    let applicable: Vec<_> = check.remedies.iter().enumerate().filter(|(_, r)| r.applicable).map(|(i, _)| i).collect();
    assert_eq!(applicable.len(), 3);
    for index in applicable {
        let mut tree = snap.to_value();
        apply_remedy_edit(&report, id, index, 0, &mut tree).expect("apply joint remedy once");
        let fixed = En1992Snapshot::from_value(tree).expect("decode joint remedy");
        assert!(utilization(&fixed) <= 1.0);
    }

    let mut impossible = snap;
    impossible.anchors[0].head_diameter = impossible.anchors[0].d + 0.00001;
    let report = evaluate(&impossible);
    let check = report.checks.iter().find(|c| c.id == id).unwrap();
    assert_eq!(check.status, CheckStatus::Fail);
    assert!(!check.remedies.iter().any(|r| r.applicable));
}

#[test]
fn remedy_law_cover_as_and_stirrups_flip_to_pass() {
    let before_snap = En1992Snapshot::failing_under_reinforced();
    let before = evaluate(&before_snap);
    let mut flipped = 0usize;
    let mut after_snap = before_snap.clone();

    if let Some(fail) = before.failing().find(|c| c.id.contains("cover")) {
        let remedy = fail.remedies.iter().find(|r| r.applicable).expect("cover remedy");
        assert!(remedy.target.path.contains("[id="), "{}", remedy.target.path);
        let id = remedy.target.path.split("[id=").nth(1).unwrap().split(']').next().unwrap();
        after_snap.members.iter_mut().find(|m| m.id == id).unwrap().cover = remedy.required.value;
        flipped += 1;
    }

    if let Some(fail) = before.failing().find(|c| c.id.contains("flexure")) {
        if let Some(remedy) = fail.remedies.iter().find(|r| r.applicable && r.target.path.contains("longitudinal") && r.target.path.ends_with(".count")) {
            let mid = remedy.target.path.split("[id=").nth(1).unwrap().split(']').next().unwrap();
            let lid = remedy.target.path.split("longitudinal[id=").nth(1).unwrap().split(']').next().unwrap();
            if let Some(m) = after_snap.members.iter_mut().find(|m| m.id == mid) {
                if let Some(layer) = m.longitudinal.iter_mut().find(|l| l.id == lid) {
                    layer.count = remedy.required.value.round().max(1.0) as u32;
                    flipped += 1;
                }
            }
        }
    }

    if let Some(fail) = before.failing().find(|c| c.id.contains("shear")) {
        if let Some(remedy) = fail.remedies.iter().find(|r| r.applicable && r.target.path.contains("stirrups.spacing")) {
            let id = remedy.target.path.split("[id=").nth(1).unwrap().split(']').next().unwrap();
            if let Some(s) = after_snap.members.iter_mut().find(|m| m.id == id).unwrap().stirrups.as_mut() {
                s.spacing = remedy.required.value;
                flipped += 1;
            }
        }
    }

    assert!(flipped >= 2, "need ≥2 distinct remedies applied, got {flipped}");
    let after = evaluate(&after_snap);
    let before_ids: std::collections::HashSet<_> = before.failing().map(|c| c.id.clone()).collect();
    let after_ids: std::collections::HashSet<_> = after.failing().map(|c| c.id.clone()).collect();
    let cleared = before_ids.difference(&after_ids).count();
    assert!(cleared >= 2, "expected ≥2 fails to clear, cleared={cleared} before={before_ids:?} after={after_ids:?}");
}

#[test]
fn c_min_dur_xc3_de() {
    use semio_s_artifact_norm_en1992_model::ExposureClass;
    let c = part_1_1::c_min_dur_m(AnnexChoice::De, ExposureClass::Xc3);
    assert!((c - 0.020).abs() < 1e-9);
}

#[test]
fn subject_paths_use_id_selectors_and_resolve() {
    use semio_s_plugin_norm_app_surface::{get_value_at_path, parse_path};
    let snap = En1992Snapshot::compliant_office_frame();
    let report = evaluate(&snap);
    let root = semio_framework_value::ToValue::to_value(&snap);
    assert!(!report.checks.is_empty());
    for check in &report.checks {
        let path = &check.subject.path;
        if path.contains("members") || path.contains("anchors") {
            assert!(path.contains("[id="), "check {} path missing id selector: {path}", check.id);
        }
        parse_path(path).unwrap_or_else(|e| panic!("check {} path parse {path}: {e}", check.id));
        if get_value_at_path(&root, path).is_err() {
            if path.ends_with(".actions") {
                let parent = path.trim_end_matches(".actions");
                get_value_at_path(&root, parent).unwrap_or_else(|e| panic!("parent resolve {parent}: {e}"));
            } else {
                get_value_at_path(&root, path).unwrap_or_else(|e| panic!("check {} path resolve {path}: {e}", check.id));
            }
        }
        for remedy in &check.remedies {
            let rp = &remedy.target.path;
            if rp.contains("members") || rp.contains("anchors") {
                assert!(rp.contains("[id="), "remedy path missing id selector: {rp}");
            }
            parse_path(rp).unwrap_or_else(|e| panic!("remedy path parse {rp}: {e}"));
            get_value_at_path(&root, rp).unwrap_or_else(|e| panic!("remedy path resolve {rp}: {e}"));
        }
    }
}

#[test]
fn de_na_material_factors_and_cover_tables() {
    assert_eq!(AnnexParams::de().gamma_c, 1.5);
    assert_eq!(AnnexParams::de().gamma_s, 1.15);
    assert_eq!(AnnexParams::de().alpha_cc, 0.85);
    assert_eq!(AnnexParams::en().alpha_cc, 1.0);
    use semio_s_artifact_norm_en1992_model::ExposureClass;
    assert!((part_1_1::c_min_dur_m(AnnexChoice::De, ExposureClass::Xc3) - 0.020).abs() < 1e-12);
    assert!((part_1_1::c_min_dur_m(AnnexChoice::De, ExposureClass::Xc4) - 0.025).abs() < 1e-12);
    assert!((part_1_1::w_max_m(AnnexChoice::De, ExposureClass::Xc3) - 0.30e-3).abs() < 1e-12);
    assert!((part_1_1::w_max_m(AnnexChoice::De, ExposureClass::Xc1) - 0.40e-3).abs() < 1e-12);
    let k_ss = part_1_1::basic_ld_limit(semio_s_artifact_norm_en1992_model::SupportCondition::SimplySupported, 30.0e6, 0.01, 0.0, AnnexChoice::De);
    let k_cont = part_1_1::basic_ld_limit(semio_s_artifact_norm_en1992_model::SupportCondition::Continuous, 30.0e6, 0.01, 0.0, AnnexChoice::De);
    assert!(k_cont > k_ss, "continuous K=1.3 raises l/d vs simply-supported K=1.0");
    assert!((En1992Snapshot::compliant_office_frame().delta_c_dev - 0.010).abs() < 1e-12);
}

#[test]
fn field_meta_covers_every_editable_leaf_en_de() {
    use semio_s_artifact_norm_en1992_editor::field_meta::en1992_field_meta;
    let snap = En1992Snapshot::compliant_office_frame();
    let value = serde_json::to_value(&snap).expect("json");
    let mut missing = Vec::new();
    let mut raw_choices = std::collections::BTreeSet::new();
    walk_leaves("", &value, &mut |path| {
        if path.is_empty() {
            return;
        }
        match en1992_field_meta(path) {
            None => missing.push(path.to_string()),
            Some(meta) => {
                assert!(!meta.label.en.is_empty(), "{path} empty en");
                assert!(!meta.label.de.is_empty(), "{path} empty de");
                if let Some(choices) = meta.choices() {
                    for c in choices {
                        assert!(!c.label_en.is_empty(), "{path} choice en");
                        assert!(!c.label_de.is_empty(), "{path} choice de");
                        if c.label_en.eq_ignore_ascii_case(c.value) && c.label_de.eq_ignore_ascii_case(c.value) {
                            raw_choices.insert((wildcardize(path), c.value));
                        }
                    }
                }
            }
        }
    });
    assert!(missing.is_empty(), "missing field meta for: {missing:?}");
    assert!(raw_choices.is_empty(), "choice labels contain only codes: {raw_choices:?}");
}

fn walk_leaves(prefix: &str, value: &serde_json::Value, visit: &mut dyn FnMut(&str)) {
    match value {
        serde_json::Value::Object(map) => {
            for (k, v) in map {
                let path = if prefix.is_empty() { k.clone() } else { format!("{prefix}.{k}") };
                match v {
                    serde_json::Value::Object(_) | serde_json::Value::Array(_) => walk_leaves(&path, v, visit),
                    _ => visit(&path),
                }
            }
        }
        serde_json::Value::Array(items) => {
            for (i, v) in items.iter().enumerate() {
                let path = format!("{prefix}[{i}]");
                match v {
                    serde_json::Value::Object(_) | serde_json::Value::Array(_) => walk_leaves(&path, v, visit),
                    _ => visit(&path),
                }
            }
        }
        _ => visit(prefix),
    }
}

#[test]
fn python_oracle_matches_utilizations_within_half_percent() {
    for (label, snap) in [("compliant", En1992Snapshot::compliant_office_frame()), ("failing", En1992Snapshot::failing_under_reinforced())] {
        let rust = evaluate(&snap);
        let input = serde_json::to_string(&snap).expect("json");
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
        assert!(output.status.success(), "{label} oracle stderr={}", String::from_utf8_lossy(&output.stderr));
        let py: serde_json::Value = serde_json::from_slice(&output.stdout).expect("oracle json");
        let py_checks = py.get("checks").and_then(|c| c.as_array()).expect("checks array");
        assert!(!py_checks.is_empty(), "{label} oracle returned no checks");
        let mut compared = 0usize;
        for pc in py_checks {
            let id = pc.get("id").and_then(|v| v.as_str()).unwrap_or("");
            let Some(pu) = pc.get("utilization").and_then(|v| v.as_f64()) else { continue };
            let Some(rc) = rust.checks.iter().find(|c| c.id == id) else {
                panic!("{label} missing rust check id {id}");
            };
            let denom = pu.abs().max(rc.utilization.abs()).max(1e-9);
            let rel = (pu - rc.utilization).abs() / denom;
            assert!(
                rel <= 0.005 || (pu - rc.utilization).abs() <= 0.005,
                "{label} check {id}: python={pu} rust={} rel={rel}",
                rc.utilization
            );
            compared += 1;
        }
        let need = py_checks.len().min(10);
        assert!(
            compared >= need,
            "{label}: expected full ULS/SLS oracle overlap (need ≥{need} of {}), got {compared}",
            py_checks.len()
        );
    }
}

#[test]
fn reinforcement_limits_match_the_independent_catalogue_oracle() {
    for snap in [En1992Snapshot::compliant_office_frame(), En1992Snapshot::failing_under_reinforced(), En1992Snapshot::flat_slab_punching()] {
        let mut child = semio_s_plugin_norm_compliance::python_oracle::command().arg(catalogue_oracle_script()).arg("--json").stdin(std::process::Stdio::piped()).stdout(std::process::Stdio::piped()).stderr(std::process::Stdio::piped()).spawn().expect("catalogue oracle spawn");
        {
            use std::io::Write;
            child.stdin.as_mut().unwrap().write_all(serde_json::to_string(&snap).unwrap().as_bytes()).unwrap();
        }
        let output = child.wait_with_output().unwrap();
        assert!(output.status.success(), "catalogue oracle stderr={}", String::from_utf8_lossy(&output.stderr));
        let py: serde_json::Value = serde_json::from_slice(&output.stdout).expect("catalogue oracle json");
        let report = evaluate(&snap);
        let mut compared = 0;
        for row in py["checks"].as_array().unwrap().iter().filter(|row| row["id"].as_str().is_some_and(|id| id.starts_with("en1992.9.minas.") || id.starts_with("en1992.9.maxas."))) {
            let id = row["id"].as_str().unwrap();
            let expected = row["utilization"].as_f64().unwrap();
            let actual = report.checks.iter().find(|c| c.id == id).unwrap_or_else(|| panic!("missing {id}")).utilization;
            assert!((actual - expected).abs() <= 1e-6 * expected.max(1.0), "{id}: oracle {expected} rust {actual}");
            compared += 1;
        }
        assert!(compared >= 2, "catalogue returned no reinforcement limits");
    }
}

#[test]
fn example_snapshot_validates_against_json_schema() {
    let schema_path = snapshot_schema_path();
    for snap in [En1992Snapshot::compliant_office_frame(), En1992Snapshot::failing_under_reinforced(), En1992Snapshot::flat_slab_punching()] {
        let instance_val = serde_json::to_value(&snap).expect("json value");
        let instance = serde_json::to_string(&instance_val).expect("instance");
        let tmp = std::env::temp_dir().join(format!("en1992-instance-{}.json", snap.title.replace(' ', "_")));
        std::fs::write(&tmp, &instance).unwrap();
        let status = semio_s_plugin_norm_compliance::python_oracle::command()
            .arg("-c")
            .arg("import json,sys,jsonschema; s=json.load(open(sys.argv[1])); i=json.load(open(sys.argv[2])); jsonschema.validate(instance=i, schema=s); print('ok')")
            .arg(&schema_path)
            .arg(&tmp)
            .output()
            .expect("python jsonschema");
        assert!(
            status.status.success(),
            "jsonschema: {}\n{}",
            String::from_utf8_lossy(&status.stdout),
            String::from_utf8_lossy(&status.stderr)
        );
    }
}

fn family_any_dir() -> PathBuf {
    fixture_path!("../../🏅️standards/🔖️1/🪆️subsets/✳️any")
}

fn oracle_script() -> PathBuf {
    family_any_dir().join("🧬️schema/🧪️tests/⚖️compliance/🐍️.py")
}

fn catalogue_oracle_script() -> PathBuf {
    family_any_dir().join("🔮️oracles/🚦️check-outcome/🐍️.py")
}

fn snapshot_schema_path() -> PathBuf {
    family_any_dir().join("🧬️schema/📸️snapshot/🔣️.json")
}

#[test]
fn accidental_de_gamma_reduces_vs_uls() {
    let p_uls = AnnexParams::for_situation(AnnexChoice::De, "uls");
    let p_acc = AnnexParams::for_situation(AnnexChoice::De, "accidental");
    let p_fire = AnnexParams::for_situation(AnnexChoice::De, "fire");
    assert_eq!(p_uls.gamma_c, 1.5);
    assert_eq!(p_acc.gamma_c, 1.3);
    assert_eq!(p_acc.gamma_s, 1.0);
    assert_eq!(p_fire.gamma_c, 1.3);
    assert!(p_acc.f_cd_pa(30.0e6) > p_uls.f_cd_pa(30.0e6));
    let snap = En1992Snapshot::compliant_office_frame();
    let report = evaluate(&snap);
    assert!(
        report.checks.iter().any(|c| c.id.contains("flexure.acc") || c.explanation.en.contains("ACC-6.11")),
        "ACC-6.11 companion missing: {:?}",
        report.checks.iter().map(|c| c.id.clone()).collect::<Vec<_>>()
    );
}

#[test]
fn fire_tables_route_per_kind_and_rating() {
    use semio_s_artifact_norm_en1992_checks::part_1_2_fire;
    use semio_s_artifact_norm_en1992_model::{FireRating, MemberKind, SlabFireSystem, SupportCondition};
    let ratings = [FireRating::R30, FireRating::R60, FireRating::R90, FireRating::R120];
    for r in ratings {
        let (b_a, a_a) = part_1_2_fire::required_for(MemberKind::Column, SupportCondition::Fixed, r, SlabFireSystem::OneWay);
        let (b_b, a_b) = part_1_2_fire::required_for(MemberKind::Column, SupportCondition::Fixed, r, SlabFireSystem::OneWay);
        assert!(b_a > 0.0 && a_a > 0.0, "5.2a R{:?}", r);
        assert!(b_b > 0.0 && a_b > 0.0, "5.2b R{:?}", r);
        assert!((b_a - b_b).abs() < 1e-12 && (a_a - a_b).abs() < 1e-12, "one column table for both methods {:?}", r);
        let (_, a_w) = part_1_2_fire::required_for(MemberKind::Wall, SupportCondition::Fixed, r, SlabFireSystem::OneWay);
        assert!(a_w > 0.0, "5.4 wall {:?}", r);
        let (_, a_t) = part_1_2_fire::required_for(MemberKind::TensionMember, SupportCondition::SimplySupported, r, SlabFireSystem::OneWay);
        assert!(a_t > 0.0, "5.3 tension {:?}", r);
        let (_, a_ss) = part_1_2_fire::required_for(MemberKind::Beam, SupportCondition::SimplySupported, r, SlabFireSystem::OneWay);
        let (_, a_ct) = part_1_2_fire::required_for(MemberKind::Beam, SupportCondition::Continuous, r, SlabFireSystem::OneWay);
        assert!(a_ss > 0.0 && a_ct > 0.0, "5.5/5.6 beams {:?}", r);
        let (_, a_1) = part_1_2_fire::required_for(MemberKind::Slab, SupportCondition::SimplySupported, r, SlabFireSystem::OneWay);
        let (_, a_2) = part_1_2_fire::required_for(MemberKind::Slab, SupportCondition::SimplySupported, r, SlabFireSystem::TwoWay);
        let (_, a_f) = part_1_2_fire::required_for(MemberKind::FlatSlab, SupportCondition::SimplySupported, r, SlabFireSystem::OneWay);
        let (_, a_r) = part_1_2_fire::required_for(MemberKind::RibbedSlab, SupportCondition::SimplySupported, r, SlabFireSystem::OneWay);
        assert!(a_1 > 0.0 && a_2 > 0.0 && a_f > 0.0 && a_r > 0.0, "5.8–5.11 slabs {:?}", r);
    }
}

#[test]
fn no_identical_en_de_explanations_in_committed_examples() {
    let examples = [
        En1992Snapshot::compliant_office_frame(),
        En1992Snapshot::failing_under_reinforced(),
        En1992Snapshot::compliant_prestressed_beam(),
        En1992Snapshot::failing_prestressed_beam(),
        En1992Snapshot::liquid_retaining_fem_anchor(),
        En1992Snapshot::flat_slab_punching(),
    ];
    let mut identical = Vec::new();
    for snap in examples {
        let report = evaluate(&snap);
        for c in &report.checks {
            if c.explanation.en == c.explanation.de && !c.explanation.en.is_empty() {
                let stripped: String = c.explanation.en.chars().filter(|ch| ch.is_alphabetic()).collect();
                if !stripped.is_empty() {
                    identical.push((c.id.clone(), c.explanation.en.clone()));
                }
            }
            if c.title.en == c.title.de && !c.title.en.is_empty() {
                let stripped: String = c.title.en.chars().filter(|ch| ch.is_alphabetic()).collect();
            }
            if !c.remedies.is_empty() {
                for rem in &c.remedies {
                    if rem.action.en == rem.action.de {
                        let stripped: String = rem.action.en.chars().filter(|ch| ch.is_alphabetic()).collect();
                        if !stripped.is_empty() {
                            identical.push((format!("{}#remedy", c.id), rem.action.en.clone()));
                        }
                    }
                }
            }
        }
    }
    assert!(identical.is_empty(), "identical en/de text: {identical:?}");
}

#[test]
fn mutation_facets_have_no_placeholder_or_unknown() {
    let root = family_any_dir().join("🧬️schema/🧬️mutations");
    let mut bad = Vec::new();
    for gql in walkdir_graphql(&root) {
        let t = std::fs::read_to_string(&gql).unwrap();
        if t.contains("_placeholder") {
            bad.push(format!("placeholder {}", gql.display()));
        }
    }
    for ts in walkdir_ts(&root) {
        let t = std::fs::read_to_string(&ts).unwrap();
        if t.contains("_placeholder") || t.contains("Record<string, unknown>") || t.contains("export type ") && t.contains("= unknown") {
            if t.contains("_placeholder") || t.contains("Record<string, unknown>") {
                bad.push(format!("unknown/placeholder {}", ts.display()));
            }
        }
    }
    assert!(bad.is_empty(), "{bad:?}");
}

fn walkdir_graphql(root: &PathBuf) -> Vec<PathBuf> {
    let mut out = Vec::new();
    if let Ok(rd) = std::fs::read_dir(root) {
        for e in rd.flatten() {
            let p = e.path();
            if p.is_dir() {
                let gql = p.join("🧬️schema").join("🔗️.graphql");
                if gql.exists() { out.push(gql); }
            }
        }
    }
    out
}
fn walkdir_ts(root: &PathBuf) -> Vec<PathBuf> {
    let mut out = Vec::new();
    if let Ok(rd) = std::fs::read_dir(root) {
        for e in rd.flatten() {
            let p = e.path();
            if p.is_dir() {
                let ts = p.join("🧬️schema").join("🟦️.ts");
                if ts.exists() { out.push(ts); }
            }
        }
    }
    out
}

#[test]
fn field_meta_no_prefix_only_fallback_for_editable_leaves() {
    use semio_s_artifact_norm_en1992_editor::field_meta::en1992_field_meta;
    let examples = [
        En1992Snapshot::compliant_office_frame(),
        En1992Snapshot::failing_prestressed_beam(),
        En1992Snapshot::liquid_retaining_fem_anchor(),
    ];
    let mut missing = Vec::new();
    for snap in examples {
        let value = serde_json::to_value(&snap).expect("json");
        walk_leaves("", &value, &mut |path| {
            if path.is_empty() { return; }
            let leaf = path.rsplit(['.', '[']).next().unwrap_or(path);
            if leaf == "id" || leaf.starts_with("id=") { return; }
            let wild = wildcardize(path);
            match en1992_field_meta(path).or_else(|| en1992_field_meta(&wild)) {
                None => missing.push(path.to_string()),
                Some(_) => {}
            }
        });
    }
    assert!(missing.is_empty(), "editable leaves without explicit meta (no prefix fallback): {missing:?}");
}

fn early_age_case_example() -> En1992Snapshot {
    let mut snap = En1992Snapshot::compliant_office_frame();
    snap.cases.iter_mut().flat_map(|case| case.numbers.iter_mut()).filter(|number| number.id == "t").for_each(|number| number.value = 7.0);
    snap
}

fn deep_beam_example() -> En1992Snapshot {
    let mut snap = En1992Snapshot::compliant_office_frame();
    for beam in snap.members.iter_mut().filter(|member| member.kind == semio_s_artifact_norm_en1992_model::MemberKind::Beam) {
        beam.span = 1.5;
        beam.height = 0.6;
        beam.effective_depth = 0.54;
        beam.bearing_width = 0.2;
    }
    snap
}

fn check_signature(report: &semio_s_plugin_norm_compliance::CheckReport) -> Vec<(String, String, i64, i64, i64)> {
    report.checks.iter().map(|c| (c.id.clone(), format!("{:?}", c.status), (c.computed.value * 1e6).round() as i64, (c.limit.value * 1e6).round() as i64, (c.utilization * 1e6).round() as i64)).collect()
}

#[test]
fn checks_without_remedies_match_full_evaluation() {
    for snap in [En1992Snapshot::compliant_office_frame(), En1992Snapshot::liquid_retaining_fem_anchor()] {
        assert_eq!(check_signature(&evaluate(&snap)), check_signature(&semio_s_artifact_norm_en1992_inferences::evaluate_without_remedies(&snap)));
    }
}

#[test]
fn every_editable_leaf_influences_a_check_scope_aware() {
    const SPECIAL_INPUTS: [&str; 8] = ["pointForce", "tK", "prestress", "prestressSteelId", "ductility", "epsUk", "fP01k", "slabSystem"];
    let punching_moments = family_any_dir().join("🧪️tests/🧫️fixtures/🚦️check-outcome/flat-slab-punching-moments/🔣️.json");
    let punching_moments = serde_json::from_slice(&std::fs::read(punching_moments).expect("punching moments fixture")).expect("snapshot");
    let examples = [
        En1992Snapshot::compliant_office_frame(),
        En1992Snapshot::failing_under_reinforced(),
        En1992Snapshot::compliant_prestressed_beam(),
        En1992Snapshot::failing_prestressed_beam(),
        En1992Snapshot::liquid_retaining_fem_anchor(),
        En1992Snapshot::flat_slab_punching(),
        punching_moments,
        En1992Snapshot::example(AnnexChoice::En),
        early_age_case_example(),
        deep_beam_example(),
    ];
    let exempt = |templ: &str| -> bool {
        let leaf = templ.rsplit(['.', '[']).next().unwrap_or(templ).trim_end_matches(']');
        matches!(leaf, "id" | "name" | "labelEn" | "labelDe" | "title")
    };
    let mut templates: std::collections::BTreeSet<String> = std::collections::BTreeSet::new();
    let mut covered: std::collections::BTreeSet<String> = std::collections::BTreeSet::new();
    let mut special = std::collections::HashSet::new();
    for snap in &examples {
        let base_sig = check_signature(&semio_s_artifact_norm_en1992_inferences::evaluate_without_remedies(snap));
        let value = serde_json::to_value(snap).expect("json");
        let mut leaves = Vec::new();
        walk_leaves("", &value, &mut |path| {
            if path.is_empty() { return; }
            if resolve_json_path(&value, path).map(|v| v.is_null()).unwrap_or(false) { return; }
            leaves.push(path.to_string());
        });
        for path in &leaves {
            let templ = wildcardize(path);
            if exempt(&templ) { continue; }
            let special_inputs = || SPECIAL_INPUTS.into_iter().filter(|key| path.contains(*key));
            if covered.contains(&templ) && special_inputs().all(|key| special.contains(key)) { continue; }
            let mut tree = value.clone();
            if !perturb_json_value(&mut tree, path) { continue; }
            templates.insert(templ.clone());
            let Some(perturbed) = (std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                serde_json::from_value::<En1992Snapshot>(tree).ok().map(|s| semio_s_artifact_norm_en1992_inferences::evaluate_without_remedies(&s))
            })).ok().flatten()) else { continue; };
            let sig = check_signature(&perturbed);
            if sig != base_sig {
                covered.insert(templ);
                special.extend(special_inputs());
            }
        }
    }
    let missing: Vec<_> = templates.difference(&covered).cloned().collect();
    assert!(special.contains("pointForce"), "pointForce not covered: {special:?}");
    assert!(special.contains("tK"), "tK not covered: {special:?}");
    assert!(special.contains("prestress") || special.contains("prestressSteelId") || special.contains("fP01k"), "prestress not covered: {special:?}");
    assert!(
        missing.is_empty(),
        "templates without effect in any example ({}): {missing:?}\nspecial={special:?}",
        missing.len()
    );
}

fn resolve_json_path<'a>(tree: &'a serde_json::Value, path: &str) -> Option<&'a serde_json::Value> {
    let mut segs = Vec::new();
    let mut buf = String::new();
    let mut chars = path.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '.' {
            if !buf.is_empty() { segs.push(buf.clone()); buf.clear(); }
        } else if c == '[' {
            if !buf.is_empty() { segs.push(buf.clone()); buf.clear(); }
            let mut inner = String::new();
            for x in chars.by_ref() { if x == ']' { break; } inner.push(x); }
            segs.push(inner);
        } else { buf.push(c); }
    }
    if !buf.is_empty() { segs.push(buf); }
    let mut cur = tree;
    for seg in segs {
        if let Ok(idx) = seg.parse::<usize>() {
            cur = cur.get(idx)?;
        } else {
            cur = cur.get(&seg)?;
        }
    }
    Some(cur)
}

fn wildcardize(path: &str) -> String {
    let mut out = String::new();
    let mut chars = path.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '[' {
            out.push_str("[]");
            for x in chars.by_ref() { if x == ']' { break; } }
        } else { out.push(c); }
    }
    out
}

fn perturb_json_value(tree: &mut serde_json::Value, path: &str) -> bool {
    let mut segs = Vec::new();
    let mut buf = String::new();
    let mut chars = path.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '.' {
            if !buf.is_empty() { segs.push(buf.clone()); buf.clear(); }
        } else if c == '[' {
            if !buf.is_empty() { segs.push(buf.clone()); buf.clear(); }
            let mut inner = String::new();
            for x in chars.by_ref() { if x == ']' { break; } inner.push(x); }
            segs.push(inner);
        } else { buf.push(c); }
    }
    if !buf.is_empty() { segs.push(buf); }
    if segs.is_empty() { return false; }
    let mut cur = tree;
    let last = segs.len() - 1;
    for (i, seg) in segs.iter().enumerate() {
        if i == last {
            let Some(map) = cur.as_object_mut() else { return false; };
            let Some(v) = map.get_mut(seg) else { return false; };
            match v {
                serde_json::Value::Number(n) => {
                    let x = n.as_f64().unwrap_or(0.0);
                    let nx = if *seg == "k" {
                        1.0
                    } else if *seg == "epsUk" {
                        0.01
                    } else if *seg == "count" || *seg == "legs" || seg.ends_with("Years") {
                        if x < 2.0 { 8.0 } else { (x * 2.0).round().max(x + 1.0) }
                    } else if *seg == "lossRatio" {
                        0.45
                    } else if *seg == "fP01k" || *seg == "fP0_1k" || *seg == "f_p0_1k" || *seg == "fPk" {
                        x * 0.55
                    } else if x.abs() < 1e-18 {
                        1.0
                    } else {
                        x * 1.35
                    };
                    if n.as_u64().is_some() || (*seg == "count" || *seg == "legs") {
                        *v = serde_json::json!(nx.round() as u64);
                    } else {
                        *v = serde_json::json!(nx);
                    }
                    return true;
                }
                serde_json::Value::Bool(b) => { *v = serde_json::json!(!*b); return true; }
                serde_json::Value::String(s) => {
                    let ns = match s.as_str() {
                        "" => "dangling-ref",
                        "De" => "En", "En" => "De",
                        "A" => "B", "B" => "C", "C" => "A", "a" => "c", "b" => "c", "c" => "a",
                        "Beam" => "Column", "Column" => "Wall", "Wall" => "Beam",
                        "Slab" => "FlatSlab", "FlatSlab" => "RibbedSlab", "RibbedSlab" => "Slab",
                        "one-way" => "two-way", "two-way" => "ribbed", "ribbed" => "flat", "flat" => "one-way",
                        "c30" => "c50", "c50" => "c30", "c35" => "c50",
                        "b500" => "b500c", "b500a" => "b500", "b500c" => "b500",
                        "yp1860" => "yp1860b", "yp1860b" => "yp1860",
                        "SimplySupported" => "Continuous", "Continuous" => "Cantilever", "Cantilever" => "Fixed", "Fixed" => "SimplySupported",
                        "Xc1" => "Xc3", "Xc3" => "Xc1", "Xc2" => "Xc4",
                        "R60" => "R90", "R90" => "R60", "R30" => "R60", "R120" => "R90",
                        "udl" => "external", "external" => "udl", "point" => "udl",
                        "permanent" => "imposed", "imposed" => "snow", "snow" => "imposed",
                        "office" => "storage", "storage" => "office", "self" => "office",
                        "good" => "poor", "poor" => "good",
                        "bottom" => "top", "top" => "bottom",
                        "N" => "R", "R" => "N",
                        "Tc1" => "Tc2", "Tc2" => "Tc0", "Tc0" => "Tc1",
                        "interior" => "edge", "edge" => "corner", "corner" => "interior",
                        _ => return false,
                    };
                    *v = serde_json::json!(ns);
                    return true;
                }
                _ => return false,
            }
        } else if let Ok(idx) = seg.parse::<usize>() {
            let Some(arr) = cur.as_array_mut() else { return false; };
            if idx >= arr.len() { return false; }
            cur = &mut arr[idx];
        } else {
            let Some(map) = cur.as_object_mut() else { return false; };
            let Some(next) = map.get_mut(seg) else { return false; };
            cur = next;
        }
    }
    false
}

#[test]
fn prestressed_examples_evaluate() {
    let ok = En1992Snapshot::compliant_prestressed_beam();
    let report = evaluate(&ok);
    assert!(report.checks.iter().any(|c| c.id.contains("prestress")), "{:?}", report.checks.iter().map(|c| &c.id).collect::<Vec<_>>());
    let fail = En1992Snapshot::failing_prestressed_beam();
    let fr = evaluate(&fail);
    assert!(!fr.complies());
}

#[test]
fn title_appears_in_subject_labels() {
    let mut snap = En1992Snapshot::compliant_office_frame();
    snap.title = "UniqueTitleXYZ".into();
    let report = evaluate(&snap);
    assert!(report.checks.iter().any(|c| c.subject.label.en.contains("UniqueTitleXYZ")));
}

#[test]
fn concrete_table_3_1_derived_not_in_snapshot_json() {
    let snap = En1992Snapshot::compliant_office_frame();
    let v = serde_json::to_value(&snap).unwrap();
    let g = &v["concreteGrades"][0];
    assert!(g.get("fCk").is_some());
    assert!(g.get("fCkCube").is_none());
    assert!(g.get("epsCu2").is_none());
    assert!(g.get("fCm").is_none());
}

#[test]
fn liquid_retaining_example_has_verdict() {
    let snap = En1992Snapshot::liquid_retaining_fem_anchor();
    let report = evaluate(&snap);
    assert!(!report.checks.is_empty());
    let fails = report.failing().count();
    report.failing().for_each(assert_guided);
    let _ = fails;
}

#[test]
fn evaluated_concrete_fck_matches_catalogue_cell() {
    use semio_s_plugin_norm_app_surface::CatalogueCell;
    use semio_s_artifact_norm_en1992_editor::panels::catalogue::{reference_tables, TABLE_3_1_FCK_MPA};
    let snap = En1992Snapshot::compliant_office_frame();
    let grade = snap.concrete("c30").expect("c30");
    let from_const = TABLE_3_1_FCK_MPA.iter().find(|(f, _)| *f == 30).expect("const row");
    assert!((grade.f_ck / 1.0e6 - from_const.0 as f64).abs() < 1e-9);
    let tables = reference_tables();
    let concrete_table = tables.iter().find(|t| t.id == "table-3-1-concrete").expect("table 3.1");
    let row = concrete_table.rows.iter().find(|r| r.id == "c30").expect("c30 row");
    let nums: Vec<f64> = row.cells.iter().filter_map(|c| match c {
        CatalogueCell::Number { value, .. } => Some(*value),
        _ => None,
    }).collect();
    assert!(!nums.is_empty());
    assert!((grade.f_ck / 1.0e6 - nums[0]).abs() < 1e-9, "evaluate f_ck={} catalogue={}", grade.f_ck / 1e6, nums[0]);
    let report = evaluate(&snap);
    let flex = report.checks.iter().find(|c| c.id.contains("flexure") && !c.id.contains("acc")).expect("flexure");
    assert!(flex.limit.value > 0.0);
}

#[test]
fn dangling_prestress_steel_id_fails() {
    let mut snap = En1992Snapshot::compliant_prestressed_beam();
    snap.members[0].prestress_steel_id = "missing-steel".into();
    let report = evaluate(&snap);
    assert!(report.checks.iter().any(|c| c.id.contains("prestressSteel") && matches!(c.status, semio_s_plugin_norm_compliance::CheckStatus::Fail)));
}

/// 🔮️ EN 1992 third-party oracle cases: the shared harness recomputes every blessed case in `🧪️tests/🧫️fixtures/🔮️oracle-cases` with the registered libraries and fails on any mismatch beyond the tolerance profile or between libraries.
#[test]
fn third_party_libraries_reproduce_the_blessed_oracle_cases() {
    let verified = semio_s_plugin_norm_compliance::python_oracle::verify_cases_above(env!("CARGO_MANIFEST_DIR"));
    assert!(verified >= 73, "expected at least 73 verified oracle cases, got {verified}");
}

#[test]
fn annex_switch_reads_the_registry_and_changes_only_the_expected_values() {
    let (en, de) = (AnnexParams::en(), AnnexParams::de());
    assert_eq!((en.alpha_cc, de.alpha_cc, en.alpha_ct, de.alpha_ct), (1.0, 0.85, 1.0, 0.85));
    assert_eq!((en.gamma_c, de.gamma_c, en.gamma_s, de.gamma_s), (1.5, 1.5, 1.15, 1.15));
    assert_eq!((AnnexParams::accidental(AnnexChoice::En).gamma_c, AnnexParams::accidental(AnnexChoice::De).gamma_c), (1.2, 1.3));
}

#[test]
fn a_german_report_states_the_national_annex_edition_as_an_unverified_basis() {
    let mut document = En1992Snapshot::compliant_office_frame();
    document.annex = AnnexChoice::De;
    let report = evaluate(&document);
    let hit = report.checks.iter().find(|c| c.id == "en1992.annex.na-de-edition").expect("edition check");
    assert!(hit.ndps.iter().any(|id| id == "ndp.en1992.na-de-edition") && hit.unverified_basis());
    document.annex = AnnexChoice::En;
    assert!(!evaluate(&document).checks.iter().any(|c| c.id == "en1992.annex.na-de-edition"));
}

#[test]
fn shear_vrdc_sigma_cp_uses_the_concrete_area_not_b_d_over_point_nine() {
    let v_en = part_1_1::shear_v_rd_c_n(0.35, 0.495, 0.175, 35.0e6, 0.01, 63.0e3, AnnexChoice::En);
    let v_de = part_1_1::shear_v_rd_c_n(0.35, 0.495, 0.175, 35.0e6, 0.01, 63.0e3, AnnexChoice::De);
    assert!((v_en - 101877.082031).abs() < 1e-5 * 101877.082031, "V_Rd,c,EN={v_en} N, oracle 101877.082 N");
    assert!((v_de - 85209.418359).abs() < 1e-5 * 85209.418359, "V_Rd,c,DE={v_de} N, oracle 85209.418 N");
}

#[test]
fn stud_layout_check_matches_the_python_oracle_and_the_hand_value() {
    let mut snap = En1992Snapshot::compliant_office_frame();
    let slab = snap.members.iter_mut().find(|m| m.kind == semio_s_artifact_norm_en1992_model::MemberKind::FlatSlab).expect("flat slab");
    slab.punching.as_mut().expect("punching").column_width = 0.3;
    slab.punching.as_mut().expect("punching").column_depth = 0.3;
    slab.punching.as_mut().expect("punching").column_position = semio_s_artifact_norm_en1992_model::ColumnPosition::Interior;
    slab.stud_rows = (0..8).map(|k| semio_s_artifact_norm_en1992_model::StudRow { id: format!("r{k}"), angle: std::f64::consts::FRAC_PI_4 * f64::from(k), count: 3, spacing_first: 0.15, spacing_radial: 0.2, diameter: 0.012 }).collect();
    let (id, d) = (slab.id.clone(), slab.effective_depth);
    let chord = |r: f64| { let (a, b) = (0.15 + r, 0.15 * std::f64::consts::SQRT_2 + r); (a * a + b * b - 2.0 * a * b * std::f64::consts::FRAC_PI_4.cos()).sqrt() };
    let hand = [0.15 / (0.5 * d), 0.2 / (0.75 * d), (0..3).map(|k| { let r = 0.15 + 0.2 * f64::from(k); chord(r) / ((if r <= 2.0 * d { 1.5 } else { 2.0 }) * d) }).fold(0.0, f64::max)].into_iter().fold(0.0, f64::max).max(if 0.15 < 0.3 * d { 0.3 * d / 0.15 } else { 0.0 });
    let rust = evaluate(&snap).checks.iter().find(|c| c.id == format!("en1992.9.4.3.studs.{id}")).map(|c| c.utilization).expect("stud layout row");
    assert!((rust - hand).abs() <= 1e-9 * hand.max(1.0), "rust {rust} hand {hand}");
    let mut child = semio_s_plugin_norm_compliance::python_oracle::command().arg(oracle_script()).arg("--json").stdin(std::process::Stdio::piped()).stdout(std::process::Stdio::piped()).stderr(std::process::Stdio::piped()).spawn().expect("oracle spawn");
    {
        use std::io::Write;
        child.stdin.as_mut().unwrap().write_all(serde_json::to_string(&snap).expect("json").as_bytes()).unwrap();
    }
    let output = child.wait_with_output().unwrap();
    assert!(output.status.success(), "oracle stderr={}", String::from_utf8_lossy(&output.stderr));
    let py: serde_json::Value = serde_json::from_slice(&output.stdout).expect("oracle json");
    let py_util = py["checks"].as_array().expect("checks").iter().find(|c| c["id"] == format!("en1992.9.4.3.studs.{id}")).and_then(|c| c["utilization"].as_f64()).expect("python stud row");
    assert!((py_util - rust).abs() <= 1e-9 * rust.max(1.0), "python {py_util} rust {rust}");
}

#[test]
fn the_stud_layout_of_every_column_position_matches_the_python_oracle_and_the_hand_values() {
    let snap = En1992Snapshot::flat_slab_punching();
    let mut child = semio_s_plugin_norm_compliance::python_oracle::command().arg(oracle_script()).arg("--json").stdin(std::process::Stdio::piped()).stdout(std::process::Stdio::piped()).stderr(std::process::Stdio::piped()).spawn().expect("oracle spawn");
    {
        use std::io::Write;
        child.stdin.as_mut().unwrap().write_all(serde_json::to_string(&snap).expect("json").as_bytes()).unwrap();
    }
    let output = child.wait_with_output().unwrap();
    assert!(output.status.success(), "oracle stderr={}", String::from_utf8_lossy(&output.stderr));
    let py: serde_json::Value = serde_json::from_slice(&output.stdout).expect("oracle json");
    let report = evaluate(&snap);
    let d = 0.255_f64;
    let floor = |s_r: f64| (0.10 / (0.5 * d)).max(s_r / (0.75 * d));
    let expected = [("slab-FS-interior", floor(0.14), false), ("slab-FS-edge", floor(0.14), false), ("slab-FS-corner", floor(0.24), true)];
    for (id, hand_value, fails) in expected {
        let row = format!("en1992.9.4.3.studs.{id}");
        let rust = report.checks.iter().find(|c| c.id == row).unwrap_or_else(|| panic!("{row} missing"));
        assert!(rust.utilization >= hand_value - 1e-9, "{row}: rust {} below the s_0 / s_r hand floor {hand_value}", rust.utilization);
        assert_eq!(rust.utilization > 1.0, fails, "{row}");
        let py_util = py["checks"].as_array().expect("checks").iter().find(|c| c["id"] == row.as_str()).and_then(|c| c["utilization"].as_f64()).unwrap_or_else(|| panic!("python {row} missing"));
        assert!((py_util - rust.utilization).abs() <= 1e-9 * hand_value.max(1.0), "{row}: python {py_util} rust {}", rust.utilization);
    }
}

#[test]
fn a_stud_row_spacing_drag_changes_the_punching_resistance_through_the_radial_spacing_s_r() {
    let punching_of = |snap: &En1992Snapshot, id: &str| {
        let mut child = semio_s_plugin_norm_compliance::python_oracle::command().arg(catalogue_oracle_script()).arg("--json").stdin(std::process::Stdio::piped()).stdout(std::process::Stdio::piped()).stderr(std::process::Stdio::piped()).spawn().expect("oracle spawn");
        {
            use std::io::Write;
            child.stdin.as_mut().unwrap().write_all(serde_json::to_string(snap).expect("json").as_bytes()).unwrap();
        }
        let output = child.wait_with_output().unwrap();
        assert!(output.status.success(), "oracle stderr={}", String::from_utf8_lossy(&output.stderr));
        let py: serde_json::Value = serde_json::from_slice(&output.stdout).expect("oracle json");
        let row = format!("en1992.6.4.punching.{id}");
        let python = py["checks"].as_array().expect("checks").iter().find(|c| c["id"] == row.as_str()).and_then(|c| c["utilization"].as_f64()).expect("python punching row");
        let rust = evaluate(snap).checks.iter().find(|c| c.id == row).map(|c| c.utilization).expect("rust punching row");
        assert!((python - rust).abs() <= 1e-6 * rust.max(1.0), "{row}: python {python} rust {rust}");
        rust
    };
    let base = En1992Snapshot::flat_slab_punching();
    let before = punching_of(&base, "slab-FS-interior");
    let mut dragged = base.clone();
    let slab = dragged.members.iter_mut().find(|m| m.id == "slab-FS-interior").expect("interior slab");
    assert!((slab.stud_radial_spacing().expect("four studs") - 0.14).abs() < 1e-12);
    slab.stud_rows.last_mut().expect("row").spacing_radial = 0.28;
    assert!((slab.stud_radial_spacing().expect("four studs") - 0.28).abs() < 1e-12);
    let after = punching_of(&dragged, "slab-FS-interior");
    assert!(after > before, "a wider radial spacing lowers v_Rd,cs: {before} -> {after}");
    let mut single = base.clone();
    let slab = single.members.iter_mut().find(|m| m.id == "slab-FS-interior").expect("interior slab");
    slab.stud_rows.iter_mut().for_each(|r| r.count = 1);
    assert!(slab.stud_radial_spacing().is_none());
}

#[test]
fn beta_from_unbalanced_moments_follows_the_hand_values_of_each_rule_of_6_4_3() {
    use semio_s_artifact_norm_en1992_checks::punching_and_struts::{beta_unbalanced, BetaRefusal, BetaRule, Position};
    let (c, d, v) = (0.3, 0.255, 500.0e3);
    let beta = |position, m1, m2| beta_unbalanced(position, c, c, d, v, m1, m2);
    let one_axis = beta(Position::Interior, 40.0e3, 0.0).expect("Eq. 6.39");
    assert_eq!(one_axis.rule, BetaRule::InteriorOneAxis);
    assert!((one_axis.beta - 1.10775).abs() < 1e-4, "1 + 0.60 (0.08) 4.4044/1.9621 = 1.10775, got {}", one_axis.beta);
    assert!((beta(Position::Interior, 0.0, 50.0e3).expect("Eq. 6.39 along c2").beta - 1.13469).abs() < 1e-4);
    let both = beta(Position::Interior, 40.0e3, 25.0e3).expect("Eq. 6.43");
    assert_eq!(both.rule, BetaRule::InteriorBothAxes);
    assert!((both.beta - (1.0 + 1.8 * ((0.08_f64 / (c + 4.0 * d)).powi(2) + (0.05_f64 / (c + 4.0 * d)).powi(2)).sqrt())).abs() < 1e-12 && (both.beta - 1.128645).abs() < 1e-6);
    assert_eq!(beta(Position::Interior, 0.0, 0.0).expect("no moment").beta, 1.0);
    let edge = beta(Position::Edge, 0.0, 0.0).expect("Eq. 6.44");
    assert_eq!(edge.rule, BetaRule::EdgeInward);
    assert!((edge.beta - 2.50221 / 2.20221).abs() < 1e-5 && (edge.beta - 1.136227).abs() < 1e-6, "u1/u1* = 2.50221/2.20221, got {}", edge.beta);
    let parallel = beta(Position::Edge, 10.0e3, 30.0e3).expect("Eq. 6.45");
    assert_eq!(parallel.rule, BetaRule::EdgeInwardParallel);
    assert!((parallel.beta - 1.193525).abs() < 1e-4, "u1/u1* + 0.45 u1/W1 e_par = 1.136227 + 0.057298, got {}", parallel.beta);
    let corner = beta(Position::Corner, 10.0e3, 10.0e3).expect("Eq. 6.46");
    assert_eq!(corner.rule, BetaRule::CornerInward);
    assert!((corner.beta - 1.401106 / 1.101106).abs() < 1e-5);
    let outward_edge = beta(Position::Edge, -100.0e3, 0.0).expect("outward edge");
    assert_eq!(outward_edge.rule, BetaRule::EdgeOutward);
    assert!((outward_edge.beta - 1.526451).abs() < 1e-4, "1 + 0.60 (0.2) 2.50221/0.570357 = 1.52645, got {}", outward_edge.beta);
    assert!((beta(Position::Edge, -100.0e3, 30.0e3).expect("outward and parallel").beta - 1.583752).abs() < 1e-4);
    assert_eq!(beta(Position::Edge, -1.0, 0.0).expect("floor").beta, edge.beta, "a tiny outward moment never gives less than the inward value");
    let outward_corner = beta(Position::Corner, -100.0e3, 0.0).expect("outward corner");
    assert_eq!(outward_corner.rule, BetaRule::CornerOutward);
    assert!((outward_corner.beta - 1.528188).abs() < 1e-4, "1 + 0.60 (0.2) 1.401106/0.318320 = 1.52819, got {}", outward_corner.beta);
    assert!((beta(Position::Corner, -60.0e3, -40.0e3).expect("both outward").beta - 1.528188).abs() < 1e-4);
    assert_eq!(beta(Position::Corner, 20.0e3, -40.0e3).expect("mixed").rule, BetaRule::CornerOutward);
    assert!(beta(Position::Corner, 20.0e3, -40.0e3).expect("mixed").beta >= corner.beta);
    assert_eq!(beta(Position::WallEnd, 0.0, 0.0), Err(BetaRefusal::WallEnd));
    assert_eq!(beta_unbalanced(Position::Interior, c, c, d, 0.0, 1.0, 0.0), Err(BetaRefusal::NoPunchingForce));
}

#[test]
fn the_simplified_method_keeps_the_fixed_beta_of_the_annex_and_ignores_the_moments() {
    use semio_s_artifact_norm_en1992_model::{ColumnPosition, PunchingBetaMethod, PunchingSpec};
    let spec = |position, method| PunchingSpec { column_width: 0.3, column_depth: 0.3, column_position: position, asw: 0.0, beta_method: method, moment_c1: 80.0e3, moment_c2: 40.0e3 };
    for (position, fixed) in [(ColumnPosition::Interior, 1.10), (ColumnPosition::Edge, 1.40), (ColumnPosition::Corner, 1.50)] {
        let outcome = part_1_1::punching_beta_of(&spec(position, PunchingBetaMethod::Simplified), 0.255, 500.0e3, AnnexChoice::De).expect("simplified");
        assert_eq!(outcome.beta, fixed);
    }
    assert!(part_1_1::punching_beta_of(&spec(ColumnPosition::Interior, PunchingBetaMethod::UnbalancedMoments), 0.255, 500.0e3, AnnexChoice::De).expect("moments").beta > 1.10);
}

#[test]
fn flat_slab_columns_with_unbalanced_moments_report_the_oracle_utilisations_and_verify_outward_eccentricities() {
    use semio_s_plugin_norm_compliance::CheckStatus;
    let path = family_any_dir().join("🧪️tests/🧫️fixtures/🚦️check-outcome/flat-slab-punching-moments/🔣️.json");
    let document: En1992Snapshot = serde_json::from_str(&std::fs::read_to_string(path).expect("fixture")).expect("snapshot");
    let report = evaluate(&document);
    let oracle = [
        ("en1992.6.4.punching.slab-FS-interior", 0.399754067),
        ("en1992.6.4.punching.slab-FS-interior-both", 0.389625354),
        ("en1992.6.4.punching.slab-FS-edge", 0.362014065),
        ("en1992.6.4.punching.slab-FS-corner", 0.472096493),
        ("en1992.6.4.punching-max.slab-FS-interior", 0.750341658),
        ("en1992.6.4.uout.slab-FS-edge", 0.626195746),
    ];
    for (id, expected) in oracle {
        let rust = report.checks.iter().find(|c| c.id == id).map(|c| c.utilization).expect(id);
        assert!((rust - expected).abs() <= 1e-4 * expected.max(1.0), "{id}: oracle {expected} rust {rust}");
    }
    let outward_path = family_any_dir().join("🧪️tests/🧫️fixtures/🚦️check-outcome/flat-slab-punching-outward/🔣️.json");
    let outward: En1992Snapshot = serde_json::from_str(&std::fs::read_to_string(outward_path).expect("fixture")).expect("snapshot");
    let report = evaluate(&outward);
    let oracle = [
        ("en1992.6.4.punching.slab-FS-edge-outward-fail", 1.307188463, CheckStatus::Fail),
        ("en1992.6.4.punching.slab-FS-edge-outward-parallel-fail", 1.334748641, CheckStatus::Fail),
        ("en1992.6.4.punching.slab-FS-edge-outward-mild", 0.344996544, CheckStatus::Pass),
        ("en1992.6.4.punching.slab-FS-corner-outward-fail", 1.413703371, CheckStatus::Fail),
        ("en1992.6.4.punching.slab-FS-corner-outward-mixed-fail", 1.475038114, CheckStatus::Fail),
        ("en1992.6.4.punching-max.slab-FS-edge-outward-fail", 2.757760676, CheckStatus::Fail),
        ("en1992.6.4.uout.slab-FS-corner-outward-fail", 1.973356022, CheckStatus::Fail),
    ];
    for (id, expected, status) in oracle {
        let check = report.checks.iter().find(|c| c.id == id).expect(id);
        assert_ne!(check.status, CheckStatus::NotApplicable, "{id}: punching is always verified");
        assert_eq!(check.utilization > 1.0, status == CheckStatus::Fail, "{id}");
        assert!((check.utilization - expected).abs() <= 1e-4 * expected.max(1.0), "{id}: oracle {expected} rust {}", check.utilization);
    }
}

#[test]
fn the_centroidal_w1_of_the_full_perimeter_matches_the_shapely_hand_values() {
    use semio_s_artifact_norm_en1992_checks::punching_and_struts::{perimeter_w1_centroidal, Position};
    assert!((perimeter_w1_centroidal(Position::Edge, 0.3, 0.3, 0.255) - 0.570357).abs() < 1e-5);
    assert!((perimeter_w1_centroidal(Position::Edge, 0.4, 0.25, 0.255) - 0.682605).abs() < 1e-5);
    assert!((perimeter_w1_centroidal(Position::Corner, 0.3, 0.3, 0.255) - 0.318320).abs() < 1e-5);
    assert!((perimeter_w1_centroidal(Position::Corner, 0.4, 0.25, 0.255) - 0.375198).abs() < 1e-5);
    assert!((perimeter_w1_centroidal(Position::Corner, 0.25, 0.4, 0.255) - 0.303468).abs() < 1e-5);
}

#[test]
fn reliability_class_rc3_raises_the_governing_design_effect_by_k_fi() {
    for annex in [AnnexChoice::De, AnnexChoice::En] {
        let base = En1992Snapshot { annex, ..En1992Snapshot::compliant_office_frame() };
        let member = base.members.iter().find(|m| m.id == "beam-B1").cloned().expect("beam-B1");
        let moment = |reliability_class| {
            let document = En1992Snapshot { reliability_class, ..base.clone() };
            governing(&combine_member_actions(&member, &document.action_factors()), "uls").expect("uls combination").m_ed.abs()
        };
        let k_fi = ReliabilityClass::RC3.k_fi(annex);
        assert!((k_fi - 1.1).abs() < 1e-9, "registry K_FI of RC3 (unverified) is {k_fi}");
        let ratio = moment(ReliabilityClass::RC3) / moment(ReliabilityClass::RC2);
        assert!((ratio - k_fi / ReliabilityClass::RC2.k_fi(annex)).abs() < 1e-9, "M_Ed ratio {ratio}");
    }
}

#[test]
fn reliability_class_of_the_document_reaches_the_evaluation() {
    let rc2 = En1992Snapshot::compliant_office_frame();
    let rc3 = En1992Snapshot { reliability_class: ReliabilityClass::RC3, ..rc2.clone() };
    let load_effect = |document: &En1992Snapshot| evaluate(document).checks.iter().map(|c| c.utilization).sum::<f64>();
    assert!(load_effect(&rc3) > load_effect(&rc2));
}

#[test]
fn openings_cut_the_control_perimeter_between_the_tangents_of_6_4_2_3() {
    use semio_s_artifact_norm_en1992_checks::punching_and_struts::{clear_distance, effective_wedges, offset_of_effective_perimeter, perimeter_lengths, tangent_wedge, OpeningRect, OpeningRefusal, Position};
    let near = OpeningRect { x: 1.0, y: 0.0, width: 0.2, depth: 0.2 };
    let far = OpeningRect { x: 2.5, y: 0.0, width: 0.2, depth: 0.2 };
    assert!((clear_distance(0.3, 0.3, &near) - 0.75).abs() < 1e-12);
    let wedges = effective_wedges(0.3, 0.3, 0.25, &[near, far]).expect("wedges");
    assert_eq!(wedges.len(), 1, "the opening beyond 6 d is ignored");
    let (total, lost) = perimeter_lengths(Position::Interior, 0.3, 0.3, 0.5, &wedges);
    assert!((total - (4.0 * 0.3 + 2.0 * std::f64::consts::PI * 0.5)).abs() < 1e-9);
    assert!((lost - 2.0 * 0.65 / 9.0).abs() < 1e-9, "tangents y = ±x/9 meet the right side at x = 0.65: {lost}");
    let (_, none) = perimeter_lengths(Position::Interior, 0.3, 0.3, 0.5, &[]);
    assert_eq!(none, 0.0);
    let a = offset_of_effective_perimeter(Position::Interior, 0.3, 0.3, total - lost, &wedges);
    assert!((a - 0.5).abs() < 1e-6, "the offset of the effective length returns the radius: {a}");
    assert_eq!(tangent_wedge(&OpeningRect { x: 0.0, y: 0.1, width: 0.4, depth: 0.4 }), Err(OpeningRefusal::Encloses));
}

#[test]
fn flat_slab_columns_with_openings_report_the_oracle_utilisations() {
    let path = family_any_dir().join("🧪️tests/🧫️fixtures/🚦️check-outcome/flat-slab-punching-openings/🔣️.json");
    let document: En1992Snapshot = serde_json::from_str(&std::fs::read_to_string(path).expect("fixture")).expect("snapshot");
    let report = evaluate(&document);
    let oracle = [
        ("en1992.6.4.punching.slab-FS-interior-opening-near", 0.392264843),
        ("en1992.6.4.punching-max.slab-FS-interior-opening-near", 0.772110483),
        ("en1992.6.4.uout.slab-FS-interior-opening-near", 0.628142319),
        ("en1992.6.4.punching.slab-FS-interior-opening-far", 0.385127532),
        ("en1992.6.4.uout.slab-FS-interior-opening-far", 0.574450591),
        ("en1992.6.4.punching.slab-FS-interior-opening-two", 0.404121599),
        ("en1992.6.4.uout.slab-FS-interior-opening-two", 0.729390869),
        ("en1992.6.4.punching.slab-FS-edge-opening", 0.425476934),
        ("en1992.6.4.uout.slab-FS-edge-opening", 0.913951592),
        ("en1992.6.4.punching.slab-FS-corner-opening", 0.603324751),
        ("en1992.6.4.punching-max.slab-FS-corner-opening", 1.122034446),
        ("en1992.6.4.uout.slab-FS-corner-opening", 0.882593997),
    ];
    for (id, expected) in oracle {
        let rust = report.checks.iter().find(|c| c.id == id).map(|c| c.utilization).expect(id);
        assert!((rust - expected).abs() <= 1e-4 * expected.max(1.0), "{id}: oracle {expected} rust {rust}");
    }
    let util = |id: &str| report.checks.iter().find(|c| c.id == id).map(|c| c.utilization).expect(id);
    assert!(util("en1992.6.4.punching.slab-FS-interior-opening-near") > util("en1992.6.4.punching.slab-FS-interior-opening-far"), "a lost stretch of the perimeter raises the utilisation");
}
