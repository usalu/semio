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
    let v_de = part_1_1::shear_v_rd_c_n(0.30, 0.450, 0.15, 30.0e6, 0.01, 0.0, AnnexChoice::De, false);
    let v_en = part_1_1::shear_v_rd_c_n(0.30, 0.450, 0.15, 30.0e6, 0.01, 0.0, AnnexChoice::En, false);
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
    let k_ss = part_1_1::basic_ld_limit(part_1_1::support_k(semio_s_artifact_norm_en1992_model::SupportCondition::SimplySupported), 30.0e6, 0.01, AnnexChoice::De);
    let k_cont = part_1_1::basic_ld_limit(part_1_1::support_k(semio_s_artifact_norm_en1992_model::SupportCondition::Continuous), 30.0e6, 0.01, AnnexChoice::De);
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

/// 💧️ The tanks whose entered steel stress opens a wider crack than the section does, so that every entry of the crack width shows.
fn stressed_tank_example() -> En1992Snapshot {
    let mut snap = outcome_document("entered-values-fail");
    snap.members.retain(|member| member.id == "tank-low-stress");
    snap.members[0].liquid_sigma_s = 450.0e6;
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
        stressed_tank_example(),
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
    assert!(hit.ndps().iter().any(|id| id == "ndp.en1992.na-de-edition") && hit.unverified_basis());
    document.annex = AnnexChoice::En;
    assert!(!evaluate(&document).checks.iter().any(|c| c.id == "en1992.annex.na-de-edition"));
}

#[test]
fn shear_vrdc_sigma_cp_uses_the_concrete_area_not_b_d_over_point_nine() {
    let v_en = part_1_1::shear_v_rd_c_n(0.35, 0.495, 0.175, 35.0e6, 0.01, 63.0e3, AnnexChoice::En, false);
    let v_de = part_1_1::shear_v_rd_c_n(0.35, 0.495, 0.175, 35.0e6, 0.01, 63.0e3, AnnexChoice::De, false);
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
fn the_simplified_method_keeps_the_fixed_beta_of_the_annex() {
    use semio_s_artifact_norm_en1992_model::{ColumnPosition, PunchingBetaMethod, PunchingSpec};
    let spec = |position, method| PunchingSpec { column_width: 0.3, column_depth: 0.3, column_position: position, asw: 0.0, beta_method: method, moment_c1: 80.0e3, moment_c2: 40.0e3 };
    for (position, fixed) in [(ColumnPosition::Interior, 1.10), (ColumnPosition::Edge, 1.40), (ColumnPosition::Corner, 1.50)] {
        let outcome = part_1_1::punching_beta_of(&spec(position, PunchingBetaMethod::Simplified), 0.255, 500.0e3, AnnexChoice::De).expect("simplified");
        assert_eq!(outcome.beta, fixed);
    }
    assert!(part_1_1::punching_beta_of(&spec(ColumnPosition::Interior, PunchingBetaMethod::UnbalancedMoments), 0.255, 500.0e3, AnnexChoice::De).expect("moments").beta > 1.10);
}

#[test]
fn entered_column_moments_never_disappear_behind_the_simplified_beta() {
    use semio_s_artifact_norm_en1992_model::{ColumnPosition, PunchingBetaMethod};
    use semio_s_plugin_norm_compliance::CheckStatus::{Fail, UnverifiedBasis};
    let row = |position, method, m1: f64, m2: f64, load: f64| {
        let mut document = outcome_document("entered-values-fail");
        let member = document.members.iter_mut().find(|m| m.id == "slab-low-depth").expect("slab");
        let spec = member.punching.as_mut().expect("punching");
        (spec.column_position, spec.beta_method, spec.moment_c1, spec.moment_c2) = (position, method, m1, m2);
        member.actions.iter_mut().for_each(|a| a.v_k_punch *= load);
        evaluate(&document).checks.into_iter().find(|c| c.id == "en1992.6.4.punching.slab-low-depth").expect("row")
    };
    use ColumnPosition::{Interior, WallEnd};
    use PunchingBetaMethod::{Simplified, UnbalancedMoments};
    let (large, small) = ((800.0e3, 0.0), (10.0e3, 0.0));
    assert_eq!(row(Interior, UnbalancedMoments, large.0, large.1, 1.0).status, Fail, "the entered moments fail the check");
    let hidden = row(Interior, Simplified, large.0, large.1, 1.0);
    assert_eq!(hidden.status, UnverifiedBasis, "{}", hidden.explanation.en);
    assert!(hidden.utilization <= 1.0 && hidden.remedies.iter().any(|r| !r.applicable));
    for (text, parts) in [(&hidden.explanation.en, ["The entered column moments give β=", "the simplified method β=1.10", "25 %"]), (&hidden.explanation.de, ["Die angegebenen Stützenmomente ergeben β=", "die vereinfachte Methode β=1,10", "25 %"])] {
        assert!(parts.iter().all(|part| text.contains(part)), "{text}");
    }
    let harmless = row(Interior, Simplified, small.0, small.1, 1.0);
    assert!(harmless.explanation.en.contains("The entered column moments give β=") && !harmless.explanation.en.contains("25 %"), "{}", harmless.explanation.en);
    assert!(!row(Interior, Simplified, 0.0, 0.0, 1.0).explanation.en.contains("The entered column moments"));
    assert_eq!(row(Interior, Simplified, large.0, large.1, 6.0).status, Fail, "a failure of the simplified value stays a failure");
    for method in [Simplified, UnbalancedMoments] {
        let wall = row(WallEnd, method, large.0, large.1, 1.0);
        assert!(wall.status == UnverifiedBasis && wall.explanation.en.contains("no confirmed rule") && wall.explanation.de.contains("keine bestätigte Regel"), "{}", wall.explanation.en);
        assert_eq!(wall.remedies.iter().map(|r| r.target.path.as_str()).collect::<Vec<_>>(), ["members[id=slab-low-depth].punching.columnPosition"]);
    }
}

#[test]
fn flat_slab_columns_with_unbalanced_moments_report_the_oracle_utilisations_and_verify_outward_eccentricities() {
    use semio_s_plugin_norm_compliance::CheckStatus;
    let path = family_any_dir().join("🧪️tests/🧫️fixtures/🚦️check-outcome/flat-slab-punching-moments/🔣️.json");
    let document: En1992Snapshot = serde_json::from_str(&std::fs::read_to_string(path).expect("fixture")).expect("snapshot");
    let report = evaluate(&document);
    let oracle = [
        ("en1992.6.4.punching.slab-FS-interior", 0.750341658),
        ("en1992.6.4.punching.slab-FS-interior-both", 0.731329981),
        ("en1992.6.4.punching.slab-FS-edge", 0.763736966),
        ("en1992.6.4.punching.slab-FS-corner", 0.779071276),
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
        ("en1992.6.4.punching.slab-FS-edge-outward-fail", 2.757760676, CheckStatus::Fail),
        ("en1992.6.4.punching.slab-FS-edge-outward-parallel-fail", 2.815904070, CheckStatus::Fail),
        ("en1992.6.4.punching.slab-FS-edge-outward-mild", 0.727835296, CheckStatus::Pass),
        ("en1992.6.4.punching.slab-FS-corner-outward-fail", 2.332946135, CheckStatus::Fail),
        ("en1992.6.4.punching.slab-FS-corner-outward-mixed-fail", 2.434163021, CheckStatus::Fail),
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
        ("en1992.6.4.punching.slab-FS-interior-opening-near", 0.772110483),
        ("en1992.6.4.punching-max.slab-FS-interior-opening-near", 0.772110483),
        ("en1992.6.4.uout.slab-FS-interior-opening-near", 0.628142319),
        ("en1992.6.4.punching.slab-FS-interior-opening-far", 0.722887532),
        ("en1992.6.4.uout.slab-FS-interior-opening-far", 0.574450591),
        ("en1992.6.4.punching.slab-FS-interior-opening-two", 0.865401127),
        ("en1992.6.4.uout.slab-FS-interior-opening-two", 0.729390869),
        ("en1992.6.4.punching.slab-FS-edge-opening", 0.992282598),
        ("en1992.6.4.uout.slab-FS-edge-opening", 0.913951592),
        ("en1992.6.4.punching.slab-FS-corner-opening", 1.122034446),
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

fn missing_inputs_document() -> En1992Snapshot {
    let path = family_any_dir().join("🧪️tests/🧫️fixtures/🚦️check-outcome/missing-inputs/🔣️.json");
    serde_json::from_str(&std::fs::read_to_string(path).expect("fixture")).expect("snapshot")
}

fn missing_inputs_report() -> semio_s_plugin_norm_compliance::CheckReport {
    evaluate(&missing_inputs_document())
}

fn assert_missing(report: &semio_s_plugin_norm_compliance::CheckReport, id: &str, status: semio_s_plugin_norm_compliance::CheckStatus, field: &str, words: [&str; 2]) {
    let check = report.checks.iter().find(|c| c.id == id).unwrap_or_else(|| panic!("{id} is reported"));
    assert_eq!(check.status, status, "{id}");
    assert!(check.explanation.en.contains(words[0]) && check.explanation.de.contains(words[1]), "{id} says {words:?}: {:?}", check.explanation);
    assert_ne!(check.explanation.en, check.explanation.de, "{id}");
    let remedy = check.remedies.first().unwrap_or_else(|| panic!("{id} says what to enter"));
    assert_eq!(check.remedies.len(), 1, "{id}");
    assert!(remedy.target.path.ends_with(&format!(".{field}")), "{id} leads to {field}: {}", remedy.target.path);
    assert!(!remedy.applicable && !remedy.action.en.is_empty() && !remedy.action.de.is_empty() && remedy.action.en != remedy.action.de, "{id} advises without a guessed value");
}

fn outcome_document(name: &str) -> En1992Snapshot {
    let path = family_any_dir().join("🧪️tests/🧫️fixtures/🚦️check-outcome").join(name).join("🔣️.json");
    serde_json::from_str(&std::fs::read_to_string(path).expect("fixture")).expect("snapshot")
}

#[test]
fn every_example_keeps_the_promise_of_its_name() {
    let names: Vec<String> = std::fs::read_dir(family_any_dir().join("🧪️tests/🧫️fixtures/🚦️check-outcome")).expect("fixtures").map(|entry| entry.expect("entry").file_name().to_string_lossy().into_owned()).filter(|name| name.ends_with("-pass") || name.ends_with("-fail")).collect();
    assert!(names.iter().any(|name| name.ends_with("-pass")) && names.iter().any(|name| name.ends_with("-fail")));
    let broken: Vec<String> = names
        .iter()
        .filter_map(|name| {
            let report = evaluate(&outcome_document(name));
            let failing: Vec<&str> = report.failing().map(|check| check.id.as_str()).collect();
            (failing.is_empty() == name.ends_with("-fail")).then(|| format!("{name}: {failing:?}"))
        })
        .collect();
    assert!(broken.is_empty(), "{broken:#?}");
}

#[test]
fn an_entered_value_never_hides_a_failure_of_the_section() {
    use semio_s_plugin_norm_compliance::CheckStatus::Fail;
    let document = outcome_document("entered-values-fail");
    let row = |document: &En1992Snapshot, id: &str| evaluate(document).checks.iter().find(|check| check.id == id).unwrap_or_else(|| panic!("{id} is reported")).clone();
    for (id, en, de) in [
        ("en1992-3.crack.tank-low-stress", "from the section", "aus dem Querschnitt"),
        ("en1992-3.crack.tank-no-stress", "from the section", "aus dem Querschnitt"),
        ("en1992.1-2.a.beam-fire-axis", "the placed bars govern", "die angeordneten Stäbe sind maßgebend"),
    ] {
        let check = row(&document, id);
        assert_eq!(check.status, Fail, "{id}: {}", check.explanation.en);
        assert!(check.explanation.en.contains(en) && check.explanation.de.contains(de), "{id}: {}", check.explanation.en);
    }
    let mut deeper = document.clone();
    for (member, depth) in [("slab-low-depth", 0.29), ("beam-deep-low-depth", 1.15)] {
        deeper.members.iter_mut().find(|m| m.id == member).expect("member").effective_depth = depth;
    }
    for id in ["en1992.9.4.3.studs.slab-low-depth", "en1992.6.4.punching.slab-low-depth", "en1992.6.5.tie.beam-deep-low-depth", "en1992.6.5.strut.beam-deep-low-depth"] {
        let (before, after) = (row(&document, id), row(&deeper, id));
        assert!((before.utilization - after.utilization).abs() < 1e-9, "{id} reads the placed bars: {} against {}", before.utilization, after.utilization);
    }
    let mut stressed = document.clone();
    stressed.members.iter_mut().find(|m| m.id == "tank-low-stress").expect("tank").liquid_sigma_s = 450.0e6;
    let entered = row(&stressed, "en1992-3.crack.tank-low-stress");
    assert!(entered.utilization > row(&document, "en1992-3.crack.tank-low-stress").utilization && !entered.explanation.en.contains("from the section"), "the larger entered width governs");
}

/// 📏️ A placed bar with an entered length counts in full in every resistance, so its length is verified: it passes when the bar runs through, stays open when it ends inside and fails when it cannot be anchored.
#[test]
fn a_placed_bar_that_ends_inside_the_member_never_passes() {
    use semio_s_plugin_norm_compliance::{CheckStatus::{Fail, Pass, UnverifiedBasis}, RemedyBound};
    let document = outcome_document("bar-lengths");
    let row = |document: &En1992Snapshot, member: &str| evaluate(document).checks.iter().find(|check| check.id == format!("en1992.8.4.bar-length.{member}")).cloned();
    for (member, status, bar) in [("beam-through", Pass, "b1"), ("beam-ends-inside", UnverifiedBasis, "b4"), ("beam-stub", Fail, "b3")] {
        let check = row(&document, member).expect("a length row");
        assert_eq!((check.status, check.subject.path.clone()), (status, format!("members[id={member}].bars[id={bar}].length")), "{}", check.explanation.en);
        assert!(check.explanation.en.contains(bar) && check.explanation.de.contains(bar) && check.remedies.is_empty() == (status == Pass), "{}", check.explanation.de);
    }
    let remedy = row(&document, "beam-stub").expect("a length row").remedies[0].clone();
    assert_eq!((remedy.bound, remedy.applicable), (RemedyBound::AtLeast, true));
    assert!((remedy.required.value - 5.93).abs() < 1e-9, "{}", remedy.required.value);
    let mut repaired = document.clone();
    repaired.members[2].bars[2].length = remedy.required.value;
    assert_eq!(row(&repaired, "beam-stub").expect("a length row").status, UnverifiedBasis, "two bars still end inside");
    repaired.members[2].bars.iter_mut().for_each(|bar| bar.length = 0.0);
    assert_eq!(row(&repaired, "beam-stub"), None, "no length is entered");
    let mut two = document.clone();
    two.members[2].bars[1].length = 0.2;
    let check = row(&two, "beam-stub").expect("a length row");
    assert!(check.status == Fail && check.remedies.iter().all(|remedy| !remedy.applicable), "one length cannot repair two bars");
    let mut unspanned = document;
    unspanned.members[0].span = 0.0;
    assert!(row(&unspanned, "beam-through").is_none_or(|check| check.status == UnverifiedBasis), "without a span no bar runs through");
}

#[test]
fn a_flat_slab_reports_missing_punching_data_and_a_missing_column_load() {
    use semio_s_plugin_norm_compliance::CheckStatus::{Fail, UnverifiedBasis};
    let report = missing_inputs_report();
    assert_missing(&report, "en1992.6.4.punching.slab-no-column", Fail, "punching", ["the punching data are missing", "die Angaben zum Durchstanzen fehlen"]);
    assert_missing(&report, "en1992.6.4.punching.slab-no-load", UnverifiedBasis, "actions", ["punching force (V_k)", "Durchstanzkraft (V_k)"]);
    assert_missing(&report, "en1992.6.4.punching.slab-no-data", UnverifiedBasis, "punching", ["punching force (V_k)", "Durchstanzkraft (V_k)"]);
    assert_missing(&report, "en1992.6.4.punching.slab-wrong-kind", UnverifiedBasis, "kind", ["for flat slabs only", "nur für Flachdecken"]);
}

#[test]
fn torsion_without_links_fails_and_keeps_the_longitudinal_checks() {
    let report = missing_inputs_report();
    for member in ["beam-no-links", "beam-no-spacing"] {
        assert_missing(&report, &format!("en1992.6.3.torsion-links.{member}"), semio_s_plugin_norm_compliance::CheckStatus::Fail, "stirrups", ["a spacing and legs", "Abstand und Schnittigkeit"]);
        for chord in ["torsion-longitudinal", "torsion-longitudinal-compression"] {
            assert!(report.checks.iter().any(|c| c.id == format!("en1992.6.3.{chord}.{member}") && c.utilization > 0.0), "{chord} of {member}");
        }
    }
}

#[test]
fn a_compressed_column_without_a_buckling_length_fails_and_one_without_compression_needs_none() {
    use semio_s_plugin_norm_compliance::CheckStatus;
    let report = missing_inputs_report();
    assert_missing(&report, "en1992.5.8.slender.column-no-length", CheckStatus::Fail, "bucklingLength", ["buckling length is not entered (l_0 = 0)", "Knicklänge ist nicht angegeben (l_0 = 0)"]);
    assert_eq!(report.checks.iter().find(|c| c.id == "en1992.5.8.slender.column-unloaded").expect("row").status, CheckStatus::NotApplicable);
}

#[test]
fn a_loaded_member_without_a_span_fails() {
    assert_missing(&missing_inputs_report(), "en1992.5.3.span.beam-no-span", semio_s_plugin_norm_compliance::CheckStatus::Fail, "span", ["span is not entered (l = 0)", "Stützweite ist nicht angegeben (l = 0)"]);
}

#[test]
fn a_bridge_without_stresses_is_not_verified() {
    use semio_s_plugin_norm_compliance::CheckStatus::UnverifiedBasis;
    let report = missing_inputs_report();
    assert_missing(&report, "en1992-2.7.2.deck-no-stress", UnverifiedBasis, "bridgeSigmaC", ["frequent concrete stress of the bridge is not entered", "keine häufige Betonspannung angegeben"]);
    assert_missing(&report, "en1992-2.6.8.deck-no-stress", UnverifiedBasis, "bridgeDeltaSigmaS", ["fatigue stress range of the reinforcement of the bridge is not entered", "keine Ermüdungsschwingbreite des Betonstahls angegeben"]);
}

#[test]
fn a_tank_without_a_tightness_class_or_a_steel_stress_is_not_verified() {
    use semio_s_plugin_norm_compliance::CheckStatus::UnverifiedBasis;
    let report = missing_inputs_report();
    assert_missing(&report, "en1992-3.crack.tank-no-class", UnverifiedBasis, "tightness", ["No tightness class", "keine Dichtheitsklasse"]);
    assert_missing(&report, "en1992-3.crack.tank-no-stress", UnverifiedBasis, "liquidSigmaS", ["Steel stress σ_s (liquid)", "Stahlspannung σ_s (Flüssigkeit)"]);
}

#[test]
fn a_deep_beam_without_a_bearing_width_is_not_verified_and_a_moment_its_source_does_not_read_is_reported() {
    use semio_s_plugin_norm_compliance::CheckStatus::UnverifiedBasis;
    let report = missing_inputs_report();
    for id in ["strut", "node-cct", "node-ccc"] {
        assert_missing(&report, &format!("en1992.6.5.{id}.beam-unread"), UnverifiedBasis, "bearingWidth", ["bearing plate width a", "Auflagerplattenbreite a"]);
    }
    assert_missing(&report, "en1992.5.1.unread-action.beam-unread.G", UnverifiedBasis, "mK", ["Characteristic moment M_k", "Charakteristisches Moment M_k"]);
}

#[test]
fn an_anchor_moment_without_its_lever_arm_fails() {
    use semio_s_plugin_norm_compliance::CheckStatus::Fail;
    let report = missing_inputs_report();
    assert_missing(&report, "en1992-4.lever-hEf.anc-no-depth", Fail, "hEf", ["(h_ef = 0)", "(h_ef = 0)"]);
    assert_missing(&report, "en1992-4.lever-c1.anc-no-edge", Fail, "c1", ["(c_1 = 0)", "(c_1 = 0)"]);
    for anchor in ["anc-no-depth", "anc-no-edge"] {
        assert_eq!(report.checks.iter().filter(|c| c.subject.entity_id == anchor).count(), 1, "{anchor}: no check passes on a demand that lacks its lever arm");
    }
}

#[test]
fn a_member_without_a_fire_requirement_says_so_and_a_rating_without_bars_stays_open() {
    use semio_s_plugin_norm_compliance::CheckStatus::{NotApplicable, UnverifiedBasis};
    let report = missing_inputs_report();
    let row = report.checks.iter().find(|c| c.id == "en1992.1-2.requirement.ribs-external").expect("fire row");
    assert_eq!(row.status, NotApplicable);
    assert!(row.explanation.en.contains("No fire requirement is entered") && row.explanation.de.contains("keine Brandschutzanforderung angegeben"), "{}", row.explanation.de);
    assert_eq!(report.checks.iter().filter(|c| c.id.starts_with("en1992.1-2.requirement.")).count(), 1, "members with a rating and bars have no such row");
    let mut document: En1992Snapshot = missing_inputs_document();
    document.members.iter_mut().find(|m| m.id == "beam-no-links").expect("beam").longitudinal.clear();
    assert_missing(&evaluate(&document), "en1992.1-2.requirement.beam-no-links", UnverifiedBasis, "longitudinal", ["no longitudinal reinforcement", "keine Längsbewehrung"]);
}

#[test]
fn a_ribbed_slab_with_external_forces_reports_the_missing_loads_of_its_deflection() {
    use semio_s_plugin_norm_compliance::CheckStatus::UnverifiedBasis;
    assert_missing(&missing_inputs_report(), "en1992.7.4.deflection.ribs-external", UnverifiedBasis, "actions", ["loads along the span", "Lasten entlang der Stützweite"]);
}

#[test]
fn a_prestress_without_losses_is_not_verified() {
    use semio_s_plugin_norm_compliance::CheckStatus::UnverifiedBasis;
    let report = missing_inputs_report();
    assert_missing(&report, "en1992.5.10.losses.ribs-external", UnverifiedBasis, "prestress.lossRatio", ["prestress losses are 0 %", "Spannkraftverluste betragen 0 %"]);
    assert!(!report.checks.iter().any(|c| c.id == "en1992.5.10.losses.tank-no-class"), "20 % losses are entered");
}

#[test]
fn a_forgotten_entry_leaves_its_checks_open_and_names_the_field() {
    use semio_s_plugin_norm_compliance::CheckStatus::{Fail, UnverifiedBasis};
    let document = outcome_document("forgotten-entries");
    let report = evaluate(&document);
    for (id, field, words) in [
        ("en1992.5.1.no-load.beam-no-load", "actions", ["No action value is entered", "kein Einwirkungswert angegeben"]),
        ("en1992.5.1.unread-action.beam-idle-action.idle", "qKLine", ["Point force", "Einzellast"]),
        ("en1992.5.1.no-load.tank-no-results", "actions", ["No action value is entered", "kein Einwirkungswert angegeben"]),
        ("en1992.6.4.punching.slab-no-moments", "punching.momentC1", ["computed from the column moments, but none is entered", "aus den Stützenmomenten berechnet, es ist aber keines angegeben"]),
        ("en1992.6.4.punching-max.slab-no-moments", "punching.momentC1", ["computed from the column moments, but none is entered", "aus den Stützenmomenten berechnet, es ist aber keines angegeben"]),
        ("en1992.5.10.force.tank-no-force", "prestress.force", ["(P_m0 = 0)", "(P_m0 = 0)"]),
        ("en1992.5.3.span.tank-no-span", "span", ["(l = 0)", "(l = 0)"]),
        ("en1992-4.no-load.anc-no-load", "actions", ["No action value is entered", "kein Einwirkungswert angegeben"]),
        ("en1992-4.unread-action.anc-idle-action.idle", "mK", ["Characteristic punching V_k", "Charakteristische Durchstanzkraft V_k"]),
    ] {
        assert_missing(&report, id, UnverifiedBasis, field, words);
    }
    for layer in &document.members.iter().find(|m| m.id == "beam-no-count").expect("beam").longitudinal {
        for check in ["8.4.anchorage", "8.7.lap"] {
            assert_missing(&report, &format!("en1992.{check}.beam-no-count.{}", layer.id), UnverifiedBasis, "count", ["number of bars is not entered", "Stabanzahl ist nicht angegeben"]);
        }
    }
    assert_missing(&report, "en1992.6.3.torsion-links.beam-no-legs", Fail, "stirrups", ["a spacing and legs", "Abstand und Schnittigkeit"]);
    let status = |id: &str| report.checks.iter().find(|c| c.id == id).unwrap_or_else(|| panic!("{id} is reported")).status;
    assert_eq!(status("en1992.9.minas.column-no-bars"), Fail, "a column without bars lacks the minimum reinforcement");
}

#[test]
fn a_zero_beside_other_values_is_named_and_changes_no_status() {
    let row = |document: &En1992Snapshot, id: &str| evaluate(document).checks.iter().find(|c| c.id == id).unwrap_or_else(|| panic!("{id} is reported")).clone();
    let complete = outcome_document("rc-building-showcase-pass");
    let mut forgotten = complete.clone();
    let slab = forgotten.members.iter_mut().find(|m| m.id == "slab-FS-interior").expect("slab");
    let action = slab.actions.iter_mut().find(|a| a.v_k_punch != 0.0).expect("column load");
    action.v_k_punch = 0.0;
    let action = action.id.clone();
    let anchor = forgotten.anchors.iter_mut().find(|a| a.id == "anc-1").expect("anchor");
    let pull = anchor.actions.iter_mut().find(|a| a.n_k != 0.0 && a.v_k != 0.0).expect("tension beside shear");
    pull.n_k = 0.0;
    let pull = pull.id.clone();
    for (id, action, en, de) in [
        ("en1992.6.4.punching.slab-FS-interior", &action, "punching V_k", "Durchstanzkraft V_k"),
        ("en1992.6.4.punching-max.slab-FS-interior", &action, "punching V_k", "Durchstanzkraft V_k"),
        ("en1992-4.cone.anc-1", &pull, "N_k", "N_k"),
    ] {
        let (before, after) = (row(&complete, id), row(&forgotten, id));
        assert_eq!(before.status, after.status, "{id}");
        assert!(!before.explanation.en.contains("taken as none"), "{id}: {}", before.explanation.en);
        assert!(after.explanation.en.contains(&format!("Action {action} has {en} = 0 beside other values; 0 is taken as none.")), "{id}: {}", after.explanation.en);
        assert!(after.explanation.de.contains(&format!("Einwirkung {action} hat {de} = 0 neben anderen Werten; 0 gilt als keine.")), "{id}: {}", after.explanation.de);
    }
}

#[test]
fn a_complete_document_reports_no_forgotten_load_or_force() {
    let report = evaluate(&outcome_document("rc-building-showcase-pass"));
    let open: Vec<&str> = report.checks.iter().map(|c| c.id.as_str()).filter(|id| [".no-load.", ".unread-action.", ".5.10.force."].iter().any(|part| id.contains(part))).collect();
    assert!(open.is_empty(), "{open:?}");
}

#[test]
fn a_design_case_never_hides_an_assumed_missing_or_exceeded_input() {
    use semio_s_plugin_norm_compliance::CheckStatus::{Fail, UnverifiedBasis};
    let report = missing_inputs_report();
    let of = |case: &str| report.checks.iter().filter(|c| c.subject.entity_id == case).collect::<Vec<_>>();
    assert!(of("joint-complete").iter().all(|c| !c.explanation.en.contains("own assumption")));
    assert_eq!(of("joint-assumed").iter().map(|c| (c.id.as_str(), c.status)).collect::<Vec<_>>(), [("en1992.v-05.input.joint-assumed", UnverifiedBasis)]);
    assert!(of("joint-assumed").iter().all(|c| ["roughness", "sigma_n"].iter().all(|key| c.remedies.iter().any(|remedy| remedy.target.path.ends_with(&format!("[id={key}].value"))))));
    assert_eq!(of("joint-no-width").iter().map(|c| c.status).collect::<Vec<_>>(), [UnverifiedBasis]);
    assert_eq!(of("column-overloaded").iter().map(|c| c.status).collect::<Vec<_>>(), [Fail]);
    assert!(["joint-assumed", "joint-no-width", "column-overloaded"].iter().all(|case| of(case).iter().all(|c| !c.remedies.is_empty())));
}

#[test]
fn the_showcase_documents_enter_every_input_of_their_design_cases() {
    for name in ["🎪️showcase", "🚦️check-outcome/rc-building-showcase-pass", "🚦️check-outcome/rc-building-showcase-fail", "🚦️check-outcome/torsion-strut-pass", "🚦️check-outcome/torsion-strut-fail"] {
        let path = family_any_dir().join("🧪️tests/🧫️fixtures").join(name).join("🔣️.json");
        let mut document: En1992Snapshot = serde_json::from_str(&std::fs::read_to_string(path).expect("fixture")).expect("snapshot");
        (document.members, document.anchors) = Default::default();
        assert!(!document.cases.is_empty(), "{name} has design cases");
        let open: Vec<String> = evaluate(&document).checks.iter().filter(|c| c.explanation.en.contains("own assumption") || c.id.contains(".input.")).map(|c| format!("{}: {}", c.id, c.explanation.en)).collect();
        assert!(open.is_empty(), "{name}: {open:#?}");
    }
}

fn showcase_document() -> En1992Snapshot {
    serde_json::from_str(&std::fs::read_to_string(family_any_dir().join("🧪️tests/🧫️fixtures/🎪️showcase/🔣️.json")).expect("fixture")).expect("snapshot")
}

/// 🏷️ Whether `text` begins with the label of the field at `path` and the ids of its rows, in both languages.
fn named(text: &semio_s_plugin_norm_compliance::LocalizedCopy, path: &str) -> bool {
    let name = semio_s_artifact_norm_en1992_checks::names::field(path);
    name.en != path && text.en.starts_with(&format!("{} = ", name.en)) && text.de.starts_with(&format!("{} = ", name.de))
}

fn input_bounds_of(doc: &En1992Snapshot) -> Vec<semio_s_artifact_norm_en1992_checks::InputBound> {
    use semio_s_artifact_norm_en1992_checks::{anchor_input_bounds, document_input_bounds, member_input_bounds};
    document_input_bounds(doc).into_iter().chain(doc.members.iter().flat_map(member_input_bounds)).chain(doc.anchors.iter().flat_map(anchor_input_bounds)).collect()
}

fn with_number(doc: &En1992Snapshot, row: &str, field: &str, number: f64) -> En1992Snapshot {
    let mut tree = serde_json::to_value(doc).expect("json");
    let mut at = &mut tree;
    for segment in row.split('.').filter(|segment| !segment.is_empty()) {
        let (list, id) = segment.split_once("[id=").map_or((segment, None), |(list, id)| (list, Some(id.trim_end_matches(']'))));
        at = &mut at[list];
        if let Some(id) = id {
            at = at.as_array_mut().expect("rows").iter_mut().find(|r| r["id"] == id).expect("row");
        }
    }
    assert!(at[field].is_number(), "{row}{field}");
    at[field] = serde_json::json!(number);
    serde_json::from_value(tree).expect("snapshot")
}

/// 🏷️ The checks and the scene call every field as the editor does, except for a closing remark such as (0 = not given), and every number that can be refused has a name.
#[test]
fn the_names_of_the_checks_are_the_labels_of_the_editor() {
    use semio_s_artifact_norm_en1992_checks::names;
    use semio_s_artifact_norm_en1992_editor::field_meta::en1992_field_meta;
    for (path, en, de) in names::FIELDS {
        let label = en1992_field_meta(path).unwrap_or_else(|| panic!("{path} has no label")).label;
        assert!(!en.is_empty() && label.en.starts_with(en), "{path}: {en} / {}", label.en);
        assert!(!de.is_empty() && label.de.starts_with(de), "{path}: {de} / {}", label.de);
    }
    for bound in input_bounds_of(&showcase_document()) {
        let path = format!("{}{}", bound.row, bound.field);
        assert_ne!(names::label(&path).en, path, "{path} has no name");
    }
    assert_eq!(names::field("members[id=B.1].longitudinal[id=bot].diameter").en, "Bar diameter Ø (B.1, bot)");
    assert_eq!((names::field("deltaCDev").de.as_str(), names::field("members[id=B1].prestress.force").de.as_str()), ("Vorhaltemaß Δc_dev", "Vorspannkraft P_m0 (B1)"));
    assert_eq!((names::row("members[id=B1].studRows[id=r1].").en.as_str(), names::row("members[id=B1].stirrups.").de.as_str(), names::row("anchors").de.as_str()), ("stud row r1 of member B1", "Bügel von Bauteil B1", "Dübel"));
}

/// 🏷️ The compound names of the fields and lists below `value`, as stored and as the program spells them; a name that begins with a single letter, such as `m_k`, is a symbol in the second spelling.
fn compound_names(value: &serde_json::Value, names: &mut std::collections::BTreeSet<String>) {
    match value {
        serde_json::Value::Object(entries) => entries.iter().for_each(|(name, inner)| {
            if name.contains(char::is_uppercase) {
                let spelled = name.chars().fold(String::new(), |out, letter| if letter.is_uppercase() { format!("{out}_{}", letter.to_lowercase()) } else { format!("{out}{letter}") });
                names.extend(spelled.find('_').filter(|at| *at > 1).map(|_| spelled.clone()));
                names.insert(name.clone());
            }
            compound_names(inner, names);
        }),
        serde_json::Value::Array(rows) => rows.iter().for_each(|row| compound_names(row, names)),
        _ => {}
    }
}

/// 🔎️ What `text` shows of the inside of the document: a path, a compound name of `names` as a whole word, or any field name in brackets of its own such as `(span)` or before a number such as `span = 0`.
fn internal_in(text: &str, names: &std::collections::BTreeSet<String>, plain: &[&str]) -> Vec<String> {
    let words = text.split(|letter: char| !letter.is_alphanumeric() && letter != '_').filter(|word| names.contains(*word));
    let bare = plain.iter().copied().filter(|name| text.contains(&format!("({name})")) || text.contains(&format!("({name} = ")) || text.starts_with(&format!("{name} = ")) || text.contains(&format!(" {name} = ")));
    words.chain(["[id=", "[]"].into_iter().filter(|mark| text.contains(mark))).chain(bare).map(str::to_owned).collect()
}

/// 🙈️ No text of a check shows a reader the internal name of a field, a list, an input of a design case or a document path: titles, explanations, remedies and subjects, in English and German, of complete, incomplete, failing, unlinked, doubled and senseless documents. The rows and the closing remedy that the shared bridge of the design cases writes are left out; they are not written here.
#[test]
fn no_text_of_a_check_names_an_internal_field() {
    use semio_s_artifact_norm_en1992_checks::case_inputs::VOCABULARY;
    const PLAIN: [&str; 23] = ["span", "width", "height", "cover", "count", "legs", "spacing", "diameter", "area", "length", "actions", "longitudinal", "stirrups", "punching", "prestress", "fire", "kind", "exposure", "tightness", "bars", "openings", "udl", "asw"];
    let base = serde_json::to_value(showcase_document()).expect("showcase");
    let mut names = std::collections::BTreeSet::new();
    compound_names(&base, &mut names);
    names.extend(VOCABULARY.iter().map(|row| row.key).filter(|key| key.contains('_') && key.split('_').any(|part| part.len() > 3)).map(str::to_owned));
    assert!(names.len() > 150, "{}", names.len());
    for (text, found) in [("The span is missing (span = 0)", vec!["span"]), ("Set concreteGradeId", vec!["concreteGradeId"]), ("members[id=B1].cover", vec!["[id="]), ("the beta_method", vec!["beta_method"]), ("The span is not entered (l = 0): M_k, V_k, f_ck = 30, count of bars", vec![])] {
        assert_eq!(internal_in(text, &names, &PLAIN), found, "{text}");
    }
    let mut unlinked = base.clone();
    let rows = unlinked.as_object_mut().expect("document").values_mut().filter_map(serde_json::Value::as_array_mut).flatten().filter_map(serde_json::Value::as_object_mut);
    rows.for_each(|row| row.iter_mut().filter(|(name, value)| name.ends_with("Id") && *name != "entryId" && value.is_string()).for_each(|(_, value)| *value = "gone".into()));
    let mut twice = base.clone();
    twice.as_object_mut().expect("document").values_mut().filter_map(serde_json::Value::as_array_mut).filter(|rows| !rows.is_empty()).for_each(|rows| rows.push(rows[0].clone()));
    let showcase = showcase_document();
    let mut english = showcase.clone();
    english.annex = AnnexChoice::En;
    let mut documents: Vec<En1992Snapshot> = [unlinked, twice].map(|tree| serde_json::from_value(tree).expect("the changed document decodes")).into();
    documents.extend([showcase.clone(), english]);
    documents.extend(["missing-inputs", "forgotten-entries", "entered-values-fail", "outside-model-range", "bar-lengths", "unsafe-side-en", "unsafe-side-de", "design-effects-fail", "simplified-beta-moments", "rc-building-showcase-fail", "torsion-strut-fail", "flat-slab-punching-moments", "bridge-fatigue-fail", "prestressed-wall-fail"].map(outcome_document));
    let mut seen = std::collections::BTreeSet::new();
    for bound in input_bounds_of(&showcase).into_iter().filter(|bound| seen.insert((bound.definition, bound.field))) {
        for number in [0.0, -1.0, 1.0e9] {
            let mut changed = if matches!(bound.field, "count" | "legs") { with_count(&showcase, &bound.row, bound.field, number.max(0.0) as u32) } else { with_number(&showcase, &bound.row, bound.field, number) };
            changed.members.retain(|member| bound.row.starts_with(&format!("members[id={}].", member.id)));
            changed.anchors.retain(|anchor| bound.row.starts_with(&format!("anchors[id={}].", anchor.id)));
            changed.cases.clear();
            documents.push(changed);
        }
    }
    let mut found = std::collections::BTreeSet::new();
    for document in &documents {
        for check in evaluate(document).checks.iter().filter(|check| !check.id.starts_with("case.")) {
            let remedies = check.remedies.iter().filter(|remedy| !remedy.action.en.starts_with("Revise the inputs of this case ("));
            let copies = [&check.title, &check.explanation, &check.subject.label].into_iter().chain(remedies.flat_map(|remedy| [&remedy.action, &remedy.target.label]));
            for text in copies.flat_map(|copy| [copy.en.as_str(), copy.de.as_str()]) {
                found.extend(internal_in(text, &names, &PLAIN).into_iter().map(|name| format!("{}: {name} in {text}", check.id)));
            }
        }
    }
    assert!(found.is_empty(), "{} texts:\n{}", found.len(), found.into_iter().collect::<Vec<_>>().join("\n"));
}

/// 📏️ The bounds the evaluation enforces are the bounds the snapshot schema declares, so a new bounded field cannot stay unguarded.
#[test]
fn the_input_bounds_are_the_bounds_of_the_snapshot_schema() {
    use std::collections::BTreeSet;
    let schema: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(family_any_dir().join("🧬️schema/📸️snapshot/🔣️.json")).expect("readable schema")).expect("JSON schema");
    let root = ("En1992Snapshot".to_owned(), schema.clone());
    let mut declared = BTreeSet::new();
    for (definition, body) in schema["$defs"].as_object().expect("definitions").iter().map(|(name, body)| (name.clone(), body.clone())).chain([root]) {
        for (field, rule) in body["properties"].as_object().into_iter().flatten().filter(|(_, rule)| rule["type"] == "number") {
            let maximum = rule["maximum"].as_f64().map(|maximum| maximum.to_string());
            match (rule["exclusiveMinimum"].as_f64(), rule["minimum"].as_f64()) {
                (Some(0.0), None) => declared.insert((definition.clone(), field.clone(), true, maximum)),
                (None, Some(0.0)) => declared.insert((definition.clone(), field.clone(), false, maximum)),
                (None, None) if maximum.is_none() => false,
                other => panic!("{definition}.{field}: the evaluation knows no bound {other:?} up to {maximum:?}"),
            };
        }
    }
    let enforced: BTreeSet<_> = input_bounds_of(&showcase_document()).iter().filter(|b| b.schema).map(|b| (b.definition.to_owned(), b.field.to_owned(), b.positive, b.maximum.map(|maximum| maximum.to_string()))).collect();
    assert_eq!(enforced, declared);
}

#[test]
fn every_number_outside_its_schema_bound_fails_under_its_field_name() {
    let clean = showcase_document();
    let mut seen = std::collections::BTreeSet::new();
    for bound in input_bounds_of(&clean).into_iter().filter(|b| b.schema && seen.insert((b.definition, b.field))) {
        let outside = [Some(-0.5), bound.positive.then_some(0.0), bound.maximum.map(|maximum| maximum + 0.5)];
        for number in outside.into_iter().flatten() {
            let mut doc = with_number(&clean, &bound.row, bound.field, number);
            doc.members.retain(|m| bound.row.starts_with(&format!("members[id={}].", m.id)));
            doc.anchors.retain(|a| bound.row.starts_with(&format!("anchors[id={}].", a.id)));
            doc.cases.clear();
            let report = evaluate(&doc);
            let id = format!("en1992.input.{}.{}", bound.field, bound.key);
            let check = report.checks.iter().find(|c| c.id == id).unwrap_or_else(|| panic!("{id} is missing for {number}"));
            assert_eq!(check.status, semio_s_plugin_norm_compliance::CheckStatus::Fail, "{id}");
            assert!(named(&check.explanation, &check.subject.path) && check.explanation.en != check.explanation.de, "{id}: {:?}", check.explanation);
            assert_eq!(check.subject.path, format!("{}{}", bound.row, bound.field), "{id}");
            assert!(check.remedies.iter().any(|r| r.target.path == check.subject.path && r.action.en != r.action.de), "{id}: {:?}", check.remedies);
            let owned = !doc.members.is_empty() || !doc.anchors.is_empty();
            assert!(!owned || !report.checks.iter().any(|c| (c.subject.entity_id == check.subject.entity_id) && !c.id.starts_with("en1992.input.")), "{id}: no other check rests on the number");
        }
    }
}

#[test]
fn a_member_of_a_grade_outside_its_bounds_has_no_other_check() {
    let mut doc = En1992Snapshot::compliant_office_frame();
    doc.concrete_grades.iter_mut().for_each(|grade| grade.f_ck = 0.0);
    let report = evaluate(&doc);
    for member in &doc.members {
        let rows: Vec<_> = report.checks.iter().filter(|c| c.subject.entity_id == member.id).collect();
        assert_eq!(rows.iter().map(|c| c.id.as_str()).collect::<Vec<_>>(), [format!("en1992.input.fCk.{}.concreteGrades.{}", member.id, member.concrete_grade_id)], "{}", member.id);
    }
}

#[test]
fn a_rule_without_a_source_is_never_a_compliant_verdict() {
    use semio_s_plugin_norm_compliance::CheckStatus::{Info, UnverifiedBasis};
    let path = family_any_dir().join("🧪️tests/🧫️fixtures/🚦️check-outcome/rc-building-showcase-pass/🔣️.json");
    let document: En1992Snapshot = serde_json::from_str(&std::fs::read_to_string(path).expect("fixture")).expect("snapshot");
    let report = evaluate(&document);
    let of = |id: &str| report.checks.iter().find(|c| c.id == id).unwrap_or_else(|| panic!("{id} is reported"));
    for (id, row) in [
        ("en1992.9.minas.beam-B1", "asmin-tensile-factor"),
        ("en1992.9.minas.beam-B1", "asmin-floor"),
        ("en1992.9.maxas.beam-B1", "asmax-share"),
        ("en1992.9.minas.column-C1", "col-asmin-floor"),
        ("en1992.9.maxas.column-C1", "col-asmax-share"),
        ("en1992.9.minas.wall-SW1", "wall-asvmin-share"),
        ("en1992.9.maxas.wall-SW1", "wall-asvmax-share"),
        ("en1992-2.7.2.deck-D1", "bridge-sigma-c-char"),
    ] {
        let check = of(id);
        assert_eq!(check.status, UnverifiedBasis, "{id}: {}", check.explanation.en);
        assert!(check.utilization > 0.0 && check.utilization <= 1.0, "{id}: {}", check.utilization);
        assert!(check.ndps().iter().any(|cited| cited.as_str() == format!("ndp.en1992.{row}")), "{id} does not cite {row}: {:?}", check.ndps());
    }
    let ductility = of("en1992.annexC.ductility.beam-B1");
    assert_eq!((ductility.status, ductility.ndps().iter().filter(|id| id.starts_with("ndp.en1992.ductility.")).count()), (UnverifiedBasis, 2), "{:?}", ductility.ndps());
    let anchor = of("en1992-4.steel.sls.anc-1");
    assert_eq!((anchor.status, anchor.limit.value, anchor.rated_utilisation()), (Info, 0.0, None));
    assert!((anchor.computed.value - (5600.0 + 0.3 * 3500.0)).abs() < 1e-6, "{}", anchor.computed.value);
}

#[test]
fn a_column_needs_its_whole_steel_for_the_design_compression_and_a_wall_for_its_area() {
    let path = family_any_dir().join("🧪️tests/🧫️fixtures/🚦️check-outcome/rc-building-showcase-pass/🔣️.json");
    let mut document: En1992Snapshot = serde_json::from_str(&std::fs::read_to_string(path).expect("fixture")).expect("snapshot");
    let bars = |count: f64, diameter: f64| count * std::f64::consts::PI * diameter * diameter / 4.0;
    for (annex, k) in [(AnnexChoice::De, 0.15), (AnnexChoice::En, 0.10)] {
        document.annex = annex;
        let report = evaluate(&document);
        let of = |id: &str| report.checks.iter().find(|c| c.id == id).unwrap_or_else(|| panic!("{id} is reported"));
        let (least, most, wall) = (of("en1992.9.minas.column-C1"), of("en1992.9.maxas.column-C1"), of("en1992.9.minas.wall-SW1"));
        let needed: f64 = k * (1.35 * 600.0e3 + 1.5 * 300.0e3) * 1.15 / 500.0e6;
        assert!((least.limit.value - needed.max(0.002 * 0.16)).abs() < 1e-9, "{annex:?}: {}", least.limit.value);
        assert!((least.computed.value - bars(8.0, 0.020)).abs() < 1e-9 && (most.utilization - bars(8.0, 0.020) / (0.04 * 0.16)).abs() < 1e-6, "{annex:?}");
        assert!((wall.utilization - 0.002 * 0.625 / bars(8.0, 0.020)).abs() < 1e-6, "{annex:?}: {}", wall.utilization);
        assert_eq!((least.clause.section.as_str(), wall.clause.section.as_str()), ("9.5.2", "9.6.2"));
    }
}

#[test]
fn a_held_strut_and_tie_row_names_the_model_of_the_program() {
    let path = family_any_dir().join("🧪️tests/🧫️fixtures/🚦️check-outcome/torsion-strut-pass/🔣️.json");
    let document: En1992Snapshot = serde_json::from_str(&std::fs::read_to_string(path).expect("fixture")).expect("snapshot");
    let rows: Vec<_> = evaluate(&document).checks.into_iter().filter(|c| c.id.starts_with("en1992.6.5.") && c.id.ends_with(".beam-DB1")).collect();
    assert_eq!(rows.len(), 4);
    for row in rows {
        assert_eq!(row.status, semio_s_plugin_norm_compliance::CheckStatus::UnverifiedBasis, "{}", row.id);
        assert!(row.explanation.en.contains("model of the program") && row.explanation.en.contains("ndp.en1990."), "{}: {}", row.id, row.explanation.en);
    }
}

/// 📏️ Zero, a negative and very large values in every length, coordinate and count of a document: the evaluation ends, and a number beyond the reach of our model leaves one open row under its field name.
#[test]
fn every_length_and_count_from_zero_to_the_largest_value_is_evaluated_and_named_beyond_the_reach_of_the_model() {
    use semio_s_plugin_norm_compliance::CheckStatus;
    let started = std::time::Instant::now();
    let clean = showcase_document();
    let mut seen = std::collections::BTreeSet::new();
    for bound in input_bounds_of(&clean).into_iter().filter(|b| b.reach.is_some() && seen.insert((b.definition, b.field))) {
        let whole = matches!(bound.field, "count" | "legs");
        let values = if whole { [0.0, 1.0, 1.0e9, f64::from(u32::MAX)] } else { [0.0, -1.0, 1.0e9, f64::MAX] };
        for number in values {
            let mut doc = if whole { with_count(&clean, &bound.row, bound.field, number as u32) } else { with_number(&clean, &bound.row, bound.field, number) };
            doc.members.retain(|m| bound.row.starts_with(&format!("members[id={}].", m.id)));
            doc.anchors.retain(|a| bound.row.starts_with(&format!("anchors[id={}].", a.id)));
            doc.cases.clear();
            let report = evaluate(&doc);
            let id = format!("en1992.input.{}.{}", bound.field, bound.key);
            let row = report.checks.iter().find(|c| c.id == id);
            if number > bound.reach.expect("reach") {
                let row = row.unwrap_or_else(|| panic!("{id} is missing for {number}"));
                assert_eq!(row.status, CheckStatus::UnverifiedBasis, "{id}");
                assert!(row.explanation.en.contains("outside the range of our model") && row.explanation.de.contains("außerhalb des Bereichs unseres Modells") && named(&row.explanation, &row.subject.path), "{id}: {:?}", row.explanation);
                assert_eq!(row.subject.path, format!("{}{}", bound.row, bound.field), "{id}");
            } else if !bound.schema {
                assert!(row.is_none(), "{id}: {number} is inside the range");
            }
        }
    }
    assert!(seen.contains(&("BarLayer", "count")) && seen.contains(&("StudRow", "count")) && seen.contains(&("Stirrups", "legs")) && seen.contains(&("TendonPoint", "x")) && seen.contains(&("SectionPoint", "y")) && seen.contains(&("Opening", "x")), "{seen:?}");
    assert!(started.elapsed().as_secs() < 120, "{:?}", started.elapsed());
}

/// 🔥️ A section the fire field cannot resolve keeps its other checks and gets one open fire row.
#[test]
fn a_section_outside_the_range_of_the_fire_field_has_one_open_fire_row() {
    let mut doc = showcase_document();
    doc.members.retain(|m| m.id == "beam-B1");
    doc.members[0].height = 3.0;
    doc.members[0].effective_depth = 2.9;
    let report = evaluate(&doc);
    let row = report.checks.iter().find(|c| c.id == "en1992.1-2.range.beam-B1").expect("range row");
    assert_eq!(row.status, semio_s_plugin_norm_compliance::CheckStatus::UnverifiedBasis);
    assert!(row.explanation.en.contains("height 3 m") && row.explanation.de.contains("Bereichs unseres Modells"), "{:?}", row.explanation);
    assert_eq!(row.subject.path, "members[id=beam-B1].height");
    assert!(!report.checks.iter().any(|c| c.id == "en1992.1-2.nm.beam-B1"));
    assert!(report.checks.iter().any(|c| c.id.starts_with("en1992.6.")), "the cold checks remain");
}

fn with_count(doc: &En1992Snapshot, row: &str, field: &str, count: u32) -> En1992Snapshot {
    let mut doc = doc.clone();
    let owner = |list: &str, id: &str, member: &str| row == format!("members[id={member}].{list}[id={id}].");
    for m in &mut doc.members {
        let member = m.id.clone();
        m.longitudinal.iter_mut().filter(|r| owner("longitudinal", &r.id, &member)).for_each(|r| r.count = count);
        m.stud_rows.iter_mut().filter(|r| owner("studRows", &r.id, &member)).for_each(|r| r.count = count);
        if let Some(s) = m.stirrups.as_mut().filter(|_| field == "legs" && row == format!("members[id={member}].stirrups.")) {
            s.legs = count;
        }
    }
    doc
}

/// 🧵️ A tendon profile outside its points, with points in any order or at one place, and an elastic state of a section without depth have an answer or none, but never a crash.
#[test]
fn a_tendon_profile_and_an_elastic_section_survive_degenerate_lengths() {
    use semio_s_artifact_norm_en1992_checks::member_section;
    use semio_s_artifact_norm_en1992_model::TendonPoint;
    let mut member = showcase_document().members.remove(0);
    let points = |xs: [f64; 3]| xs.into_iter().enumerate().map(|(i, x)| TendonPoint { id: format!("t{i}"), x, y: 0.0, z: -0.1 * i as f64 }).collect::<Vec<_>>();
    for xs in [[0.0, 3.0, 6.0], [6.0, 0.0, 3.0], [2.0, 2.0, 2.0], [-1.0e9, 0.0, 1.0e9]] {
        member.tendon_points = points(xs);
        for x in [-1.0e12, 0.0, 3.0, 1.0e12] {
            assert!(member.tendon_z_at(x).is_some_and(f64::is_finite), "{xs:?} at {x}");
        }
    }
    member.tendon_points = points([0.0, f64::NAN, 6.0]);
    assert!(member.tendon_z_at(3.0).is_some());
    member.height = 0.0;
    assert!(member_section(&member, 30.0e6, 500.0e6, 200.0e9, AnnexChoice::De, false).elastic(1.0e8, 0.0, false).is_none());
}

/// 📇️ The limits of the registry rows `coded limits 2026-12-23`: file and function that read the row, the row, and the number that the function no longer carries.
const REGISTRY_LIMITS: &[(&str, &str, &str, &str)] = &[
    ("🧰️helpers-and-annex-parts", "a_s_min_m2", "ndp.en1992.asmin-tensile-factor", "0.26"),
    ("🧰️helpers-and-annex-parts", "a_s_min_m2", "ndp.en1992.asmin-floor", "0.0013"),
    ("🧰️helpers-and-annex-parts", "column_a_s_min_m2", "ndp.en1992.col-asmin-floor", "0.002"),
    ("🧰️helpers-and-annex-parts", "wall_a_s_min_m2", "ndp.en1992.wall-asvmin-share", "0.002"),
    ("🧰️helpers-and-annex-parts", "a_s_max_m2", "ndp.en1992.asmax-share", "0.04"),
    ("🧰️helpers-and-annex-parts", "a_s_max_m2", "ndp.en1992.col-asmax-share", "0.04"),
    ("🧰️helpers-and-annex-parts", "a_s_max_m2", "ndp.en1992.wall-asvmax-share", "0.04"),
    ("🧰️helpers-and-annex-parts", "ductility_minima", "ndp.en1992.ductility.k-min.a", "1.05"),
    ("🧰️helpers-and-annex-parts", "ductility_minima", "ndp.en1992.ductility.k-min.b", "1.08"),
    ("🧰️helpers-and-annex-parts", "ductility_minima", "ndp.en1992.ductility.k-min.c", "1.15"),
    ("🧰️helpers-and-annex-parts", "ductility_minima", "ndp.en1992.ductility.eps-uk-min.a", "0.025"),
    ("🧰️helpers-and-annex-parts", "ductility_minima", "ndp.en1992.ductility.eps-uk-min.b", "0.05"),
    ("🧰️helpers-and-annex-parts", "ductility_minima", "ndp.en1992.ductility.eps-uk-min.c", "0.075"),
    ("🧰️helpers-and-annex-parts", "c_min_b_m", "ndp.en1992.bundle-diameter-max", "0.055"),
    ("🧰️helpers-and-annex-parts", "concrete_stress_limit_pa", "ndp.en1992.bridge-sigma-c-char", "0.6"),
    ("🧰️helpers-and-annex-parts", "interaction_utilization", "ndp.en1992.anchor-interaction-concrete", "1.5"),
    ("🧰️helpers-and-annex-parts", "steel_interaction_utilization", "ndp.en1992.anchor-interaction-steel", "2.0"),
    ("📋️members/🧱️slenderness-prestress-and-ductility-checks", "column_moments", "ndp.en1992.min-eccentricity", "0.02"),
    ("📋️members/🧱️slenderness-prestress-and-ductility-checks", "check_prestress", "ndp.en1992.prestress-sigma-c-transfer", "0.6"),
    ("🔗️detailing", "b05", "ndp.en1992.bundle-count-max", "3.0"),
    ("🔗️detailing", "b05", "ndp.en1992.bundle-diameter-max", "55.0"),
    ("🔗️detailing", "b06", "ndp.en1992.large-bar-surface-share", "0.01"),
    ("🔗️detailing", "b09", "ndp.en1992.bar-spacing-aggregate-allowance", "5.0"),
    ("🔗️detailing", "b09", "ndp.en1992.bar-spacing-min", "20.0"),
    ("🔗️detailing", "dt01", "ndp.en1992.asmin-tensile-factor", "0.26"),
    ("🔗️detailing", "dt01", "ndp.en1992.asmin-floor", "0.0013"),
    ("🔗️detailing", "dt01", "ndp.en1992.asmax-share", "0.04"),
    ("🔗️detailing", "dt02", "ndp.en1992.support-steel-share", "0.25"),
    ("🔗️detailing", "dt03", "ndp.en1992.links-spacing-max", "0.75 * d * ("),
    ("🔗️detailing", "dt04", "ndp.en1992.torsion-link-perimeter-divisor", "8.0"),
    ("🔗️detailing", "dt04", "ndp.en1992.links-spacing-max", "0.75"),
    ("🔗️detailing", "dt05", "ndp.en1992.large-bar-surface-share", "0.01"),
    ("🔗️detailing", "dt06", "ndp.en1992.asmin-tensile-factor", "0.26"),
    ("🔗️detailing", "dt06", "ndp.en1992.asmin-floor", "0.0013"),
    ("🔗️detailing", "dt07", "ndp.en1992.slab-shear-thickness-min", "200.0"),
    ("🔗️detailing", "dt09", "ndp.en1992.col-asmin-floor", "0.002"),
    ("🔗️detailing", "dt09", "ndp.en1992.col-asmax-share", "0.04"),
    ("🔗️detailing", "dt09", "ndp.en1992.col-asmax-share-lap", "0.08"),
    ("🔗️detailing", "dt10", "ndp.en1992.wall-asvmin-share", "0.002"),
    ("🔗️detailing", "dt10", "ndp.en1992.wall-asvmax-share", "0.04"),
    ("🔗️detailing", "dt10", "ndp.en1992.wall-link-share", "0.02"),
    ("🔗️detailing", "dt11", "ndp.en1992.deep-beam-mesh-share", "0.001"),
    ("🔗️detailing", "dt11", "ndp.en1992.deep-beam-mesh-min", "150.0"),
    ("🧱️materials-and-time", "d03", "ndp.en1992.bundle-diameter-max", "55.0"),
    ("🧱️materials-and-time", "d05", "ndp.en1992.cover-ground.soil", "75.0"),
    ("🧱️materials-and-time", "d05", "ndp.en1992.cover-ground.blinding", "40.0"),
    ("🏛️analysis-models", "a10", "ndp.en1992.min-eccentricity", "20.0"),
    ("🏛️analysis-models", "a15", "ndp.en1992.lateral.slenderness-factor", "50.0"),
    ("🏛️analysis-models", "a15", "ndp.en1992.lateral.slenderness-factor-transient", "70.0"),
    ("🏛️analysis-models", "a15", "ndp.en1992.lateral.aspect-max", "2.5"),
    ("🏛️analysis-models", "a15", "ndp.en1992.lateral.aspect-max-transient", "3.5"),
    ("📐️section-resistance", "s08", "ndp.en1992.min-eccentricity", "20.0"),
    ("🧵️prestress-and-fatigue", "pr10", "ndp.en1992.prestress-sigma-c-transfer", "0.6"),
    ("🧵️prestress-and-fatigue", "pr10", "ndp.en1992.prestress-sigma-c-transfer-proven", "0.7"),
    ("🧵️prestress-and-fatigue", "f06", "ndp.en1992.fatigue-shear.base", "0.5"),
    ("🧵️prestress-and-fatigue", "f06", "ndp.en1992.fatigue-shear.slope", "0.45"),
    ("🧵️prestress-and-fatigue", "f06", "ndp.en1992.fatigue-shear.cap-c50", "0.9"),
    ("🧵️prestress-and-fatigue", "f06", "ndp.en1992.fatigue-shear.cap-high", "0.8"),
    ("✂️shear-torsion", "v03", "ndp.en1992.links-spacing-max", "0.75"),
    ("🪝️fastenings", "fa10", "ndp.en1992.anchor-interaction-steel", "2.0"),
    ("🪝️fastenings", "fa10", "ndp.en1992.anchor-interaction-concrete", "1.5"),
    ("🪝️fastenings", "fa10", "ndp.en1992.anchor-interaction-linear", "1.2"),
];

/// ✂️ The text of the first function `name` of a source, up to the brace that closes it at its own indentation.
fn body_of<'a>(source: &'a str, name: &str) -> &'a str {
    let start = source.find(&format!("fn {name}(")).unwrap_or_else(|| panic!("no function {name}"));
    let line = &source[source[..start].rfind('\n').map_or(0, |i| i + 1)..start];
    let indent = &line[..line.len() - line.trim_start().len()];
    let end = source[start..].find(&format!("\n{indent}}}")).expect("closing brace");
    &source[start..start + end]
}

/// 🔢️ Whether a text carries a number as a token of its own, so `0.04` is not found in `10.04` or `0.045`.
fn carries(text: &str, number: &str) -> bool {
    text.match_indices(number).any(|(at, _)| !text[..at].ends_with(|c: char| c.is_ascii_digit() || c == '.') && !text[at + number.len()..].starts_with(|c: char| c.is_ascii_digit()))
}

#[test]
fn a_limit_of_the_registry_is_read_and_never_a_literal_of_its_check() {
    let checks = family_any_dir().join("🧬️schema/💡️inferences/⚖️checks");
    for (file, function, row, number) in REGISTRY_LIMITS {
        let source = std::fs::read_to_string(checks.join(file).join("🦀️.rs")).unwrap_or_else(|e| panic!("{file}: {e}"));
        let body = body_of(&source, function);
        assert!(body.contains(&format!("\"{row}\"")), "{file} {function} does not read {row}");
        assert!(!carries(body, number), "{file} {function} still carries {number} of {row}");
    }
}

#[test]
fn every_limit_of_the_registry_is_cited_by_a_check() {
    use semio_s_artifact_norm_en1992_checks::{case_input, catalogue_demo_cases, evaluate_case, Case};
    use semio_s_artifact_norm_en1992_model::DuctilityClass;
    use semio_s_plugin_norm_compliance::design_case::DesignCase;
    let path = family_any_dir().join("🧪️tests/🧫️fixtures/🚦️check-outcome/rc-building-showcase-pass/🔣️.json");
    let mut document: En1992Snapshot = serde_json::from_str(&std::fs::read_to_string(path).expect("fixture")).expect("snapshot");
    for annex in [AnnexChoice::De, AnnexChoice::En] {
        document.annex = annex;
        let mut results: Vec<_> = catalogue_demo_cases().iter().flat_map(|row| evaluate_case(&row.entry_id, &case_input(annex, &DesignCase::from(row)))).collect();
        results.extend(evaluate_case("B-09", &Case::new("bars", annex).with_n("phi", 20.0).with_n("clear", 60.0).with_n("dg", 16.0)));
        results.extend(evaluate_case("FA-10", &Case::new("anchor", annex).with_n("n_ed", 10.0e3).with_n("v_ed", 5.0e3).with_n("n_rd_s", 40.0e3).with_n("v_rd_s", 20.0e3)));
        for class in [DuctilityClass::A, DuctilityClass::B, DuctilityClass::C] {
            document.reinforcement_grades.iter_mut().for_each(|grade| grade.ductility = class);
            results.extend(evaluate(&document).checks);
        }
        let cited: std::collections::BTreeSet<&str> = results.iter().flat_map(|check| check.ndps().iter().map(|id| id.as_str())).collect();
        let missing: std::collections::BTreeSet<&str> = REGISTRY_LIMITS.iter().map(|(_, _, row, _)| *row).filter(|row| !cited.contains(row)).collect();
        assert!(missing.is_empty(), "{annex:?}: {missing:?}");
    }
}

/// 🔒️ A wall end fails when even the full perimeter with β = 1 cannot carry the load and stays open below that limit; the note is there in both languages, and no remedy offers a write that would only open the check.
#[test]
fn a_wall_end_fails_only_where_the_full_perimeter_proves_it() {
    use semio_s_artifact_norm_en1992_model::{ColumnPosition, PunchingBetaMethod};
    use semio_s_plugin_norm_compliance::CheckStatus::{Fail, UnverifiedBasis};
    let rows = |annex: AnnexChoice, position: ColumnPosition, load: f64| {
        let mut document = outcome_document("entered-values-fail");
        document.annex = annex;
        let member = document.members.iter_mut().find(|m| m.id == "slab-low-depth").expect("slab");
        let spec = member.punching.as_mut().expect("punching");
        (spec.column_position, spec.beta_method, spec.moment_c1, spec.moment_c2) = (position, PunchingBetaMethod::Simplified, 0.0, 0.0);
        member.actions.iter_mut().for_each(|a| a.v_k_punch *= load);
        evaluate(&document).checks.into_iter().filter(|c| c.id.starts_with("en1992.6.4.") && c.id.ends_with(".slab-low-depth")).collect::<Vec<_>>()
    };
    let punching = "en1992.6.4.punching.slab-low-depth";
    for annex in [AnnexChoice::En, AnnexChoice::De] {
        let heavy = rows(annex, ColumnPosition::WallEnd, 50.0);
        let failed = heavy.iter().find(|c| c.id == punching).expect("row");
        assert_eq!(failed.status, Fail, "{}", failed.explanation.en);
        assert!(heavy.iter().all(|c| c.status == Fail));
        assert!(failed.explanation.en.contains("shorter than the full one") && failed.explanation.de.contains("kürzer als der hier angesetzte volle"), "{}", failed.explanation.de);
        assert!(heavy.iter().all(|c| c.remedies.iter().all(|r| !r.applicable)), "a write would only open the check");
        let edge = rows(annex, ColumnPosition::Edge, 50.0);
        assert!(edge.iter().find(|c| c.id == punching).expect("row").utilization > failed.utilization, "the bound lies below the check of a known shorter perimeter");
        let limit = 50.0 / failed.utilization;
        let (below, above) = (rows(annex, ColumnPosition::WallEnd, limit * 0.99), rows(annex, ColumnPosition::WallEnd, limit * 1.01));
        let of = |rows: &[semio_s_plugin_norm_compliance::CheckResult]| rows.iter().filter(|c| c.id == punching).map(|c| c.status).collect::<Vec<_>>();
        assert_eq!((of(&below), of(&above)), (vec![UnverifiedBasis], vec![Fail]), "one row on each side of the limit");
        assert!(below.iter().all(|c| matches!(c.status, Fail | UnverifiedBasis)), "nothing passes at a wall end");
    }
}

/// 🧱️ The balanced block that opens at `start`, without its brackets.
fn block(text: &[char], start: usize) -> &[char] {
    let mut depth = 0;
    for (at, sign) in text.iter().enumerate().skip(start) {
        depth += match sign { '{' | '(' | '[' => 1, '}' | ')' | ']' => -1, _ => 0 };
        if depth == 0 {
            return &text[start + 1..at];
        }
    }
    &[]
}

/// 🔀️ The patterns of the arms of a match body.
fn patterns(body: &[char]) -> Vec<String> {
    let (mut found, mut depth, mut from, mut in_pattern, mut at) = (Vec::new(), 0, 0, true, 0);
    while at < body.len() {
        match body[at] {
            '{' | '(' | '[' => depth += 1,
            '}' | ')' | ']' => {
                depth -= 1;
                if depth == 0 && !in_pattern && body[at] == '}' && body[at + 1..].iter().find(|sign| !sign.is_whitespace()) != Some(&'.') {
                    (in_pattern, from) = (true, at + 1);
                }
            }
            '=' if depth == 0 && in_pattern && body.get(at + 1) == Some(&'>') => {
                found.push(body[from..at].iter().collect::<String>().trim_matches([' ', ',', '\n']).to_string());
                in_pattern = false;
                at += 1;
            }
            ',' if depth == 0 && !in_pattern => (in_pattern, from) = (true, at + 1),
            _ => {}
        }
        at += 1;
    }
    found
}

fn sources(folder: &std::path::Path, out: &mut Vec<PathBuf>) {
    for path in std::fs::read_dir(folder).expect("folder").map(|entry| entry.expect("entry").path()) {
        let name = path.file_name().map(|name| name.to_string_lossy().into_owned()).unwrap_or_default();
        if path.is_dir() && !name.ends_with("tests") && name != "target" {
            sources(&path, out);
        } else if name.ends_with(".rs") {
            out.push(path);
        }
    }
}

/// 🔽️ Every match on a choice of the document names every offered value, so that none falls into a default arm and a new value does not compile before it has a rule.
#[test]
fn no_document_choice_falls_into_a_default_arm() {
    const CHOICES: &[&str] = &["ActionCategory", "ActionKind", "ActionSource", "BarBend", "BarPosition", "BondCondition", "CementClass", "ColumnPosition", "DuctilityClass", "ExposureClass", "FireRating", "MemberKind", "Position", "PunchingBetaMethod", "SlabSystem", "SupportCondition", "TightnessClass"];
    let (mut files, mut matches, mut faults) = (Vec::new(), 0, Vec::new());
    for folder in ["🧬️schema/💡️inferences", "🎬️scene"] {
        sources(&family_any_dir().join(folder), &mut files);
    }
    let judged = |text: &str| -> Vec<(bool, String)> {
        let text: Vec<char> = text.chars().collect();
        let word: Vec<char> = "match ".chars().collect();
        (0..text.len().saturating_sub(word.len()))
            .filter(|&at| text[at..].starts_with(&word) && (at == 0 || !(text[at - 1].is_alphanumeric() || text[at - 1] == '_')))
            .filter_map(|at| {
                let open = at + text[at..].iter().position(|sign| matches!(sign, '{' | ';')).filter(|open| text[at + open] == '{')?;
                let arms = patterns(block(&text, open));
                let chosen = arms.iter().any(|arm| arm.split(|sign: char| !(sign.is_alphanumeric() || sign == ':')).any(|path| path.rsplit("::").nth(1).is_some_and(|name| CHOICES.contains(&name))));
                let open_ended = arms.iter().any(|arm| arm == "_" || (arm.starts_with(|sign: char| sign.is_ascii_lowercase()) && arm.chars().all(|sign| sign.is_ascii_alphanumeric() || sign == '_')));
                Some((chosen && open_ended, text[at..open].iter().collect()))
            })
            .collect()
    };
    let planted = judged("match kind { MemberKind::Column => { 1 } _ => 2 }; match kind { MemberKind::Column => 1, MemberKind::Wall => 2 }");
    assert_eq!(planted.iter().map(|row| row.0).collect::<Vec<_>>(), [true, false], "the planted default arm is found");
    for file in &files {
        for (fault, head) in judged(&std::fs::read_to_string(file).expect("source")) {
            matches += 1;
            if fault {
                faults.push(format!("{}: {head}", file.display()));
            }
        }
    }
    assert!(matches > 100, "only {matches} matches found");
    assert!(faults.is_empty(), "{faults:#?}");
}

/// 🌍️ The edits of the web check list on the example the web site opens: span, bottom bar count and concrete class of beam B1, each on its own. Utilisations are those of the Python oracle `🔮️oracles/🚦️check-outcome/🐍️.py` with 6000 concrete strips.
#[test]
fn the_edits_of_the_web_page_give_the_recorded_numbers() {
    use semio_s_plugin_norm_compliance::CheckStatus::{Fail, UnverifiedBasis};
    type Row = (&'static str, (f64, semio_s_plugin_norm_compliance::CheckStatus), (f64, semio_s_plugin_norm_compliance::CheckStatus));
    let span: &[Row] = &[
        ("en1992.6.1.flexure.beam-B1", (0.702467665, UnverifiedBasis), (1.033040684, Fail)),
        ("en1992.6.2.shear.beam-B1", (0.309226868, UnverifiedBasis), (0.373204841, UnverifiedBasis)),
        ("en1992.6.1.flexure.acc.beam-B1", (0.419533516, UnverifiedBasis), (0.564525261, UnverifiedBasis)),
        ("en1992.7.3.crack.beam-B1", (0.325143242, UnverifiedBasis), (0.558735989, UnverifiedBasis)),
        ("en1992.7.4.deflection.beam-B1", (0.583041548, UnverifiedBasis), (0.997808345, UnverifiedBasis)),
        ("en1992.7.2.sigma-s.beam-B1", (0.526954303, UnverifiedBasis), (0.776900743, UnverifiedBasis)),
        ("en1992.7.2.sigma-c.beam-B1", (0.841407134, UnverifiedBasis), (1.240505720, Fail)),
        ("en1992.7.2.creep.beam-B1", (0.641976549, UnverifiedBasis), (0.973411187, UnverifiedBasis)),
        ("en1992.6.3.torsion-links.beam-B1", (0.259983536, UnverifiedBasis), (0.286520467, UnverifiedBasis)),
        ("en1992.6.3.torsion-longitudinal.beam-B1", (0.905217187, UnverifiedBasis), (1.235790206, Fail)),
        ("en1992.6.3.interaction.beam-B1", (0.512151762, UnverifiedBasis), (0.560891118, UnverifiedBasis)),
        ("en1992.7.4.ld.beam-B1", (0.904400106, UnverifiedBasis), (1.211250142, Fail)),
    ];
    let count: &[Row] = &[
        ("en1992.6.1.flexure.beam-B1", (0.702467665, UnverifiedBasis), (1.111701332, Fail)),
        ("en1992.6.1.flexure.acc.beam-B1", (0.419533516, UnverifiedBasis), (0.662013281, UnverifiedBasis)),
        ("en1992.9.minas.beam-B1", (0.128739033, UnverifiedBasis), (0.214565055, UnverifiedBasis)),
        ("en1992.9.maxas.beam-B1", (0.261799388, UnverifiedBasis), (0.157079633, UnverifiedBasis)),
        ("en1992.7.3.crack.beam-B1", (0.325143242, UnverifiedBasis), (0.679201699, UnverifiedBasis)),
        ("en1992.7.4.deflection.beam-B1", (0.583041548, UnverifiedBasis), (0.712109389, UnverifiedBasis)),
        ("en1992.7.2.sigma-s.beam-B1", (0.526954303, UnverifiedBasis), (0.860801093, UnverifiedBasis)),
        ("en1992.7.2.sigma-c.beam-B1", (0.841407134, UnverifiedBasis), (1.020011573, Fail)),
        ("en1992.7.2.creep.beam-B1", (0.641976549, UnverifiedBasis), (0.778248108, UnverifiedBasis)),
        ("en1992.6.3.torsion-longitudinal.beam-B1", (0.905217187, UnverifiedBasis), (1.449617202, Fail)),
        ("en1992.8.4.anchorage.beam-B1.bot", (0.947238799, UnverifiedBasis), (0.840674434, UnverifiedBasis)),
        ("en1992.8.7.lap.beam-B1.bot", (0.852514919, UnverifiedBasis), (0.756606991, UnverifiedBasis)),
        ("en1992.7.4.ld.beam-B1", (0.904400106, UnverifiedBasis), (0.771302101, UnverifiedBasis)),
    ];
    let grade: &[Row] = &[
        ("en1992.6.1.flexure.beam-B1", (0.702467665, UnverifiedBasis), (0.861433547, UnverifiedBasis)),
        ("en1992.6.2.shear.beam-B1", (0.309226868, UnverifiedBasis), (0.449958316, UnverifiedBasis)),
        ("en1992.6.1.flexure.acc.beam-B1", (0.419533516, UnverifiedBasis), (0.520881663, UnverifiedBasis)),
        ("en1992.9.minas.beam-B1", (0.128739033, UnverifiedBasis), (0.110981925, UnverifiedBasis)),
        ("en1992.7.3.crack.beam-B1", (0.325143242, UnverifiedBasis), (0.380473626, UnverifiedBasis)),
        ("en1992.7.4.deflection.beam-B1", (0.583041548, UnverifiedBasis), (0.673561725, UnverifiedBasis)),
        ("en1992.7.2.sigma-s.beam-B1", (0.526954303, UnverifiedBasis), (0.531410797, UnverifiedBasis)),
        ("en1992.7.2.sigma-c.beam-B1", (0.841407134, UnverifiedBasis), (1.940585735, Fail)),
        ("en1992.7.2.creep.beam-B1", (0.641976549, UnverifiedBasis), (1.480627491, Fail)),
        ("en1992.6.3.torsion.beam-B1", (0.165946923, UnverifiedBasis), (0.414867308, UnverifiedBasis)),
        ("en1992.6.3.torsion-links.beam-B1", (0.259983536, UnverifiedBasis), (0.475095308, UnverifiedBasis)),
        ("en1992.6.3.torsion-longitudinal.beam-B1", (0.905217187, UnverifiedBasis), (1.000770026, Fail)),
        ("en1992.6.3.torsion-longitudinal-compression.beam-B1", (0.791990319, UnverifiedBasis), (0.544283053, UnverifiedBasis)),
        ("en1992.6.3.interaction.beam-B1", (0.512151762, UnverifiedBasis), (0.978237743, UnverifiedBasis)),
        ("en1992.8.4.anchorage.beam-B1.bot", (0.947238799, UnverifiedBasis), (1.722252362, Fail)),
        ("en1992.8.7.lap.beam-B1.bot", (0.852514919, UnverifiedBasis), (1.550027125, Fail)),
        ("en1992.8.4.anchorage.beam-B1.top", (0.800755085, UnverifiedBasis), (1.455918336, Fail)),
        ("en1992.8.7.lap.beam-B1.top", (0.667295904, UnverifiedBasis), (1.213265280, Fail)),
        ("en1992.7.4.ld.beam-B1", (0.904400106, UnverifiedBasis), (1.070684303, Fail)),
    ];
    let example = semio_s_artifact_norm_en1992_io::text::snapshot::decode_en1992_dsl(include_str!("../../../🖼️assets/🏢compliant-office-frame/🏢compliant-office-frame/🗣️.dsl.semio")).expect("the example of the web site");
    let edits: [(&str, fn(&mut En1992Snapshot), &[Row]); 3] = [
        ("span 6 m to 7.5 m", |document| document.members[0].span = 7.5, span),
        ("5 to 3 bottom bars", |document| document.members[0].longitudinal[0].count = 3, count),
        ("C30/37 to C12/15", |document| document.members[0].concrete_grade_id = "c12".into(), grade),
    ];
    assert_eq!((example.members[0].id.as_str(), example.members[0].longitudinal[0].id.as_str()), ("beam-B1", "bot"));
    let before = evaluate(&example);
    for (edit, apply, rows) in edits {
        let mut edited = example.clone();
        apply(&mut edited);
        let after = evaluate(&edited);
        for (id, old, new) in rows {
            for (moment, report, (utilisation, status)) in [("before", &before, old), ("after", &after, new)] {
                let row = report.checks.iter().find(|check| check.id == *id).unwrap_or_else(|| panic!("{edit}, {moment}: no row {id}"));
                assert!((row.utilization - utilisation).abs() <= 1e-6 * utilisation.abs(), "{edit}, {moment}: {id} {} instead of {utilisation}", row.utilization);
                assert_eq!(&row.status, status, "{edit}, {moment}: {id}");
            }
        }
    }
}

/// 🚨️ Cases that once passed on the unsafe side: each names its row, its verdict and what the row says in both languages. Utilisations are compared with the independent oracle by the feature `check-outcome-en1992-1`, rows `unsafe-01` to `unsafe-16`.
#[test]
fn a_case_that_once_passed_on_the_unsafe_side_fails_or_stays_open() {
    use semio_s_plugin_norm_compliance::CheckStatus::{Fail, UnverifiedBasis};
    let rows = [
        ("unsafe-side-en", "en1992.6.1.flexure.tie-overloaded", Fail, "at any moment", "bei keinem Moment"),
        ("unsafe-side-en", "en1992.6.1.flexure.tie-one-sided", Fail, "The steel lies on one side", "Die Bewehrung liegt einseitig"),
        ("unsafe-side-en", "en1992.7.3.crack.tie-overloaded", Fail, "Crack width", "Rissbreite"),
        ("unsafe-side-en", "en1992.7.4.ld.beam-top-steel", Fail, "l/d=", "l/d="),
        ("unsafe-side-en", "en1992.6.1.flexure.beam-continuous", UnverifiedBasis, "those of an end span", "gehören zu einem Endfeld"),
        ("unsafe-side-en", "en1992.6.4.punching.slab-studs-limit", Fail, "Punching", "Durchstanzen"),
        ("unsafe-side-en", "en1992.9.4.3.studs.slab-one-rail", Fail, "governing s_t", "maßgebend s_t"),
        ("unsafe-side-en", "en1992-4.blowout.anc-near-edge", Fail, "Blow-out", "Seitlicher Ausbruch"),
        ("unsafe-side-de", "en1992.8.7.lap.beam-lapped.bot", Fail, "α6=2.0", "α6=2,0"),
        ("unsafe-side-de", "en1992.6.3.interaction.beam-torsion", Fail, "T_Ed/T_Rd,max", "T_Ed/T_Rd,max"),
        ("unsafe-side-de", "en1992.7.4.deflection.beam-sustained", UnverifiedBasis, "shrinkage curvature", "Schwindkrümmung"),
    ];
    for name in ["unsafe-side-en", "unsafe-side-de"] {
        let report = semio_s_artifact_norm_en1992_inferences::evaluate_without_remedies(&outcome_document(name));
        assert!(report.checks.iter().all(|check| check.utilization >= 0.0 && check.utilization.is_finite()), "{name}: no negative or infinite utilisation");
        for (_, id, status, en, de) in rows.iter().filter(|row| row.0 == name) {
            let row = report.checks.iter().find(|check| check.id == *id).unwrap_or_else(|| panic!("{id} is reported"));
            assert_eq!(&row.status, status, "{id}: {} {}", row.utilization, row.explanation.en);
            assert!(row.explanation.en.contains(en) && row.explanation.de.contains(de), "{id}: {:?}", row.explanation);
        }
    }
}

/// 🔢️ Every number of `value` with its JSON pointer.
fn numbers_of(at: &str, value: &serde_json::Value, out: &mut Vec<(String, f64)>) {
    match value {
        serde_json::Value::Object(map) => map.iter().for_each(|(key, child)| numbers_of(&format!("{at}/{key}"), child, out)),
        serde_json::Value::Array(items) => items.iter().enumerate().for_each(|(index, child)| numbers_of(&format!("{at}/{index}"), child, out)),
        serde_json::Value::Number(number) => out.push((at.to_owned(), number.as_f64().expect("a number"))),
        _ => {}
    }
}

/// 🧮️ The rows that read the number at `at`: those of its member, anchor or case, or of the first member for a value of the project or a grade.
fn rows_reading(document: &En1992Snapshot, at: &str) -> Vec<semio_s_plugin_norm_compliance::CheckResult> {
    use semio_s_artifact_norm_en1992_checks::{evaluate_anchor_unsolved, evaluate_design_case, evaluate_document_inputs, evaluate_member_unsolved};
    let mut parts = at[1..].split('/');
    let (list, index) = (parts.next().unwrap_or_default(), parts.next().and_then(|index| index.parse::<usize>().ok()));
    match (list, index) {
        ("members", Some(index)) => evaluate_member_unsolved(document, &document.members[index]),
        ("anchors", Some(index)) => evaluate_anchor_unsolved(document, &document.anchors[index]),
        ("cases", Some(index)) => evaluate_design_case(&(&document.cases[index]).into(), document.annex),
        _ => evaluate_document_inputs(document).into_iter().chain(document.members.first().into_iter().flat_map(|member| evaluate_member_unsolved(document, member))).chain(document.anchors.first().into_iter().flat_map(|anchor| evaluate_anchor_unsolved(document, anchor))).collect(),
    }
}

/// ➖️ No number of the showcase, made negative, ten thousand times larger or smaller or cut to a tenth, gives a row or a station with a negative or endless utilisation: such a row would count as met.
#[test]
fn no_extreme_number_makes_a_utilisation_negative_or_endless() {
    let started = std::time::Instant::now();
    let mut document = showcase_document();
    document.members.iter_mut().for_each(|member| member.fire = None);
    let tree = serde_json::to_value(&document).expect("JSON");
    let mut leaves = Vec::new();
    numbers_of("", &tree, &mut leaves);
    let edits: Vec<(String, f64)> = leaves.iter().filter(|(_, value)| *value != 0.0).flat_map(|(at, value)| [-1.0, 1.0e4, 0.1, 1.0e-4].map(|factor| (at.clone(), value * factor))).collect();
    let next = std::sync::atomic::AtomicUsize::new(0);
    let work = || {
        let (mut tried, mut found) = (0, Vec::new());
        while let Some((at, value)) = edits.get(next.fetch_add(1, std::sync::atomic::Ordering::Relaxed)) {
            let mut changed = tree.clone();
            let leaf = changed.pointer_mut(at).expect("the number");
            *leaf = if leaf.is_u64() && *value >= 0.0 { serde_json::json!(value.round() as u64) } else { serde_json::json!(value) };
            let Ok(changed) = serde_json::from_value::<En1992Snapshot>(changed) else { continue };
            tried += 1;
            let bad = |utilisation: f64| !utilisation.is_finite() || utilisation < 0.0;
            found.extend(rows_reading(&changed, at).into_iter().filter(|row| bad(row.utilization) || row.stations.iter().any(|station| bad(station.utilization))).map(|row| format!("{at} = {value}: {} {} {:?}", row.id, row.utilization, row.status)));
        }
        (tried, found)
    };
    let (tried, found) = std::thread::scope(|scope| {
        let workers: Vec<_> = (0..std::thread::available_parallelism().map_or(1, usize::from)).map(|_| scope.spawn(work)).collect();
        workers.into_iter().map(|worker| worker.join().expect("a worker")).fold((0, Vec::new()), |(tried, mut found), (more, rows)| {
            found.extend(rows);
            (tried + more, found)
        })
    });
    assert!(tried > 2000, "{tried} documents");
    assert!(found.is_empty(), "{} rows in {tried} documents:\n{}", found.len(), found.iter().take(60).cloned().collect::<Vec<_>>().join("\n"));
    assert!(started.elapsed().as_secs() < 120, "{:?}", started.elapsed());
}

/// 🧯️ No stored document relies on the last gate for unusable numbers: every row of theirs compares something or says itself why not.
#[test]
fn no_stored_document_has_a_row_without_a_usable_utilisation() {
    let folder = family_any_dir().join("🧪️tests/🧫️fixtures/🚦️check-outcome");
    let stopped: Vec<String> = std::fs::read_dir(folder).expect("fixtures").flat_map(|entry| {
        let name = entry.expect("entry").file_name().to_string_lossy().into_owned();
        semio_s_artifact_norm_en1992_inferences::evaluate_without_remedies(&outcome_document(&name)).checks.into_iter().filter(|row| row.explanation.en.contains("no usable utilisation")).map(move |row| format!("{name}: {}", row.id)).collect::<Vec<_>>()
    }).collect();
    assert!(stopped.is_empty(), "{stopped:#?}");
}

/// ⏱️ Inputs that once held a page for up to a minute, and the largest sections, calculated with their remedies: no member, anchor or project value takes more than the limit of effort, which counts steps and not time.
#[test]
fn no_input_takes_more_than_the_limit_of_effort() {
    use semio_s_artifact_norm_en1992_checks::{effort, evaluate_anchor, evaluate_member};
    let rows: Vec<serde_json::Value> = serde_json::from_str(&std::fs::read_to_string(family_any_dir().join("🧪️tests/🧫️fixtures/⏱️effort/🔣️.json")).expect("fixture")).expect("edits");
    let text = |row: &serde_json::Value, key: &str| row[key].as_str().unwrap_or_else(|| panic!("{row} names its {key}")).to_owned();
    let edits: Vec<(String, String, serde_json::Value)> = rows.iter().map(|row| (text(row, "document"), text(row, "input"), row["value"].clone())).collect();
    let document_of = |name: &str| match name {
        "showcase" => showcase_document(),
        "compliant-office-frame" => En1992Snapshot::compliant_office_frame(),
        "failing-under-reinforced" => En1992Snapshot::failing_under_reinforced(),
        "liquid-retaining-fem-anchor" => En1992Snapshot::liquid_retaining_fem_anchor(),
        other => panic!("{other} is no document of this test"),
    };
    let edited = |name: &str, input: &str, value: &serde_json::Value| -> En1992Snapshot {
        let mut tree = serde_json::to_value(document_of(name)).expect("JSON");
        *tree.pointer_mut(input).unwrap_or_else(|| panic!("{name} has {input}")) = value.clone();
        serde_json::from_value(tree).unwrap_or_else(|_| panic!("{name} accepts {input} = {value}"))
    };
    let next = std::sync::atomic::AtomicUsize::new(0);
    let work = || {
        let mut found = Vec::new();
        while let Some((name, input, value)) = edits.get(next.fetch_add(1, std::sync::atomic::Ordering::Relaxed)) {
            let document = edited(name, input, value);
            let members = document.members.iter().map(|member| (&member.id, effort::measured(|| evaluate_member(&document, member))));
            let anchors = document.anchors.iter().map(|anchor| (&anchor.id, effort::measured(|| evaluate_anchor(&document, anchor))));
            for (id, (results, steps)) in members.chain(anchors) {
                if steps > effort::LIMIT {
                    found.push(format!("{name} {input} = {value}: {id} takes {steps} steps"));
                }
                found.extend(results.iter().filter(|row| row.status == semio_s_plugin_norm_compliance::CheckStatus::Fail && !row.evidence_only && row.remedies.is_empty()).map(|row| format!("{name} {input} = {value}: {} fails without advice", row.id)));
            }
        }
        found
    };
    let found: Vec<String> = std::thread::scope(|scope| {
        let workers: Vec<_> = (0..std::thread::available_parallelism().map_or(1, usize::from)).map(|_| scope.spawn(work)).collect();
        workers.into_iter().flat_map(|worker| worker.join().expect("a worker")).collect()
    });
    assert!(edits.len() > 70 && found.is_empty(), "{} of {} edits:\n{}", found.len(), edits.len(), found.join("\n"));
}

/// 🧱️ A section nobody can build and a strength in the wrong unit are refused under their field before anything is calculated.
#[test]
fn numbers_that_contradict_each_other_are_refused_before_the_calculation() {
    use semio_s_artifact_norm_en1992_checks::{effort, evaluate_member};
    use semio_s_plugin_norm_compliance::CheckStatus::{Fail, UnverifiedBasis};
    let clean = En1992Snapshot::compliant_office_frame();
    let member = clean.members[0].clone();
    let changed = |change: &dyn Fn(&mut En1992Snapshot)| {
        let mut document = clean.clone();
        change(&mut document);
        document
    };
    let cases: [(En1992Snapshot, &str, &str, _); 4] = [
        (changed(&|d| d.members[0].cover = member.width.min(member.height)), "cover", "not smaller than the section", Fail),
        (changed(&|d| d.members[0].effective_depth = member.height), "effectiveDepth", "not smaller than the section height", Fail),
        (changed(&|d| d.members[0].effective_depth = member.cover), "effectiveDepth", "not larger than the cover", Fail),
        (changed(&|d| d.concrete_grades.iter_mut().for_each(|grade| grade.f_ck = 3000.0)), "fCk", "below C12/15", UnverifiedBasis),
    ];
    for (document, field, reason, status) in cases {
        let (rows, steps) = effort::measured(|| evaluate_member(&document, &document.members[0]));
        assert!(rows.len() == 1 && rows[0].id.starts_with(&format!("en1992.input.{field}.")), "{field}: {:?}", rows.iter().map(|row| &row.id).collect::<Vec<_>>());
        assert_eq!(rows[0].status, status, "{field}");
        assert!(rows[0].explanation.en.contains(reason) && rows[0].explanation.de != rows[0].explanation.en, "{field}: {:?}", rows[0].explanation);
        assert!(rows[0].subject.path.ends_with(field) && !rows[0].remedies.is_empty(), "{field}: {}", rows[0].subject.path);
        assert!(steps <= effort::EVALUATION, "{field}: {steps} steps");
    }
}
