use semio_framework_test_fixtures::fixture_path;
use semio_s_artifact_norm_en1998_schema::*;
use semio_s_plugin_norm_compliance::{AnnexChoice, CheckReport, CheckStatus};
use semio_s_plugin_norm_mechanics::geotechnics::earth_pressure::{active_coefficient, thrust, Acceleration, Interface, Side, Water};
use semio_s_artifact_norm_en1998_editor::field_meta::en1998_field_meta;
use semio_s_artifact_norm_en1998_inferences as inferences;
use semio_s_artifact_norm_en1998_model::{DeGroundCombo, En1998Snapshot};
use std::path::PathBuf;
use std::process::Command;

#[semio_framework_async_macros::async_test]
async fn de_na_br_spectrum_at_t1() {
    let combo = na_de::GroundCombo::BR;
    let (s, tb, tc, td) = combo.spectrum_params();
    let a_g = na_de::a_gr_from_s_ap_r(1.5);
    let s_e = part_1::elastic_response_spectrum(a_g, s, tb, tc, td, 0.25);
    assert!((s_e - 1.875).abs() < 1e-9);
}

#[semio_framework_async_macros::async_test]
async fn en_type1_vs_de_divergence() {
    let de = AnnexParams::De { s_ap_r: 1.5, combo: na_de::GroundCombo::BR };
    let en = AnnexParams::En { a_gr: 0.6, ground: 'B', spectrum_type1: true };
    let s_e_de = de.elastic_response_spectrum(0.25);
    let s_e_en = en.elastic_response_spectrum(0.25);
    assert!((s_e_de - 1.875).abs() < 1e-9);
    assert!((s_e_en - 0.6 * 1.2 * 2.5).abs() < 1e-9);
    assert!((s_e_en - s_e_de).abs() > 0.05);
}

#[semio_framework_async_macros::async_test]
async fn t1_ct_and_base_shear_lambda() {
    let h = 12.0;
    let t1 = part_1::t1_from_ct(0.075, h);
    assert!((t1 - 0.075 * h.powf(0.75)).abs() < 1e-12);
    let lambda = part_1::lambda_factor(t1, 0.25, 4);
    assert!((lambda - 0.85).abs() < 1e-12);
    let f_b = part_1::base_shear_n(0.5, 1_000_000.0, lambda);
    assert!((f_b - 0.5 * 1_000_000.0 * 0.85).abs() < 1e-6);
    let tall = part_1::t1_from_ct(0.075, 14.0);
    assert!((part_1::lambda_factor(tall, 0.25, 4) - 1.0).abs() < 1e-12);
}

#[semio_framework_async_macros::async_test]
async fn de_plateau_acceleration_maps_to_reference_acceleration() {
    assert!((na_de::a_gr_from_s_ap_r(2.0) - 0.8).abs() < 1e-12);
    assert_eq!(na_de::a_gr_from_s_ap_r(0.0), 0.0);
    let mut doc = semio_s_artifact_norm_en1998_model::En1998Snapshot::compliant_de_office();
    doc.site.s_ap_r = 0.0;
    doc.site.a_gr = 0.0;
    zone_is_open(&inferences::check_full_seismic(&doc), "en1998.site.zone0", "sApR");
}

#[semio_framework_async_macros::async_test]
async fn compliant_default_has_no_fail() {
    let report = inferences::evaluate(&semio_s_artifact_norm_en1998_model::En1998Snapshot::example(semio_s_plugin_norm_compliance::AnnexChoice::De));
    assert!(report.failing().next().is_none(), "fails: {:?}", report.failing().map(|c| &c.id).collect::<Vec<_>>());
    assert_eq!(report.complies(), report.unverified().next().is_none(), "complies only without an unverified basis");
}

#[semio_framework_async_macros::async_test]
async fn noncompliant_has_failures_and_remedies() {
    let report = inferences::evaluate(&semio_s_artifact_norm_en1998_model::En1998Snapshot::noncompliant_de_office());
    let fails: Vec<_> = report.checks.iter().filter(|c| c.status == CheckStatus::Fail).collect();
    assert!(fails.len() >= 2);
    assert!(fails.iter().all(|c| !c.remedies.is_empty()));
}

#[semio_framework_async_macros::async_test]
async fn a_lighter_lowest_storey_is_offered_only_when_it_carries_the_base_shear() {
    use semio_s_artifact_norm_en1998_model::{AnalysisMethodChoice, T1Method};
    for method in [T1Method::Ct, T1Method::Rayleigh] {
        let mut doc = En1998Snapshot::compliant_de_office();
        (doc.buildings[0].t1_method, doc.buildings[0].analysis_method) = (method, AnalysisMethodChoice::Lf);
        let id = format!(".{}.baseShear", doc.buildings[0].systems[0].id);
        let shear = find(&inferences::evaluate(&doc), &id).utilization * doc.buildings[0].systems[0].base_shear_resistance_n;
        let offers = |doc: &En1998Snapshot| {
            let check = find(&inferences::evaluate(doc), &id).clone();
            assert_eq!(check.status, CheckStatus::Fail, "{method:?}");
            check.remedies.into_iter().find(|r| r.target.path.ends_with(".permanentGkN")).expect("load remedy")
        };
        doc.buildings[0].systems[0].base_shear_resistance_n = 0.98 * shear;
        let lighter = offers(&doc);
        assert!(lighter.applicable && lighter.required.value > 0.0 && lighter.required.value < lighter.current.value, "{method:?}");
        let mut changed = doc.clone();
        changed.buildings[0].storeys[0].permanent_gk_n = lighter.required.value;
        assert!(find(&inferences::evaluate(&changed), &id).utilization <= 1.0 + 1e-9, "{method:?}: the offered load suffices");
        doc.buildings[0].systems[0].base_shear_resistance_n = 0.05 * shear;
        assert!(!offers(&doc).applicable, "{method:?}: one storey is not enough");
    }
}

#[semio_framework_async_macros::async_test]
async fn remedy_raising_vrd_improves_base_shear() {
    let mut doc = semio_s_artifact_norm_en1998_model::En1998Snapshot::noncompliant_de_office();
    let before = inferences::evaluate(&doc);
    let fail = before.checks.iter().find(|c| c.id.contains("baseShear") && c.status == CheckStatus::Fail).expect("base shear fail");
    let remedy = fail.remedies.iter().find(|r| r.target.path.contains("baseShearResistanceN")).expect("vrd remedy");
    doc.buildings[0].systems[0].base_shear_resistance_n = remedy.required.value;
    doc.buildings[0].systems[1].base_shear_resistance_n = remedy.required.value;
    let after = inferences::evaluate(&doc);
    let after_check = after.checks.iter().find(|c| c.id == fail.id).expect("same check");
    assert!(after_check.utilization <= 1.0 + 1e-9, "u={}", after_check.utilization);
}

#[semio_framework_async_macros::async_test]
async fn remedy_setting_detailing_flips_q_detail() {
    let mut doc = semio_s_artifact_norm_en1998_model::En1998Snapshot::noncompliant_de_office();
    let before = inferences::evaluate(&doc);
    let fail = before.checks.iter().find(|c| c.id.contains("qDetail") && c.status == CheckStatus::Fail).expect("qDetail fail");
    assert!(fail.remedies.iter().any(|r| r.target.path.contains("detailingCompatibleWithQ") && r.target.path.contains("[id=")));
    for m in &mut doc.buildings[0].members {
        m.detailing_compatible_with_q = true;
        m.min_dimension_m = 0.35;
        m.rho = 0.012;
        m.rho_prime = 0.006;
        m.omega_wd = 0.12;
    }
    let after = inferences::evaluate(&doc);
    let after_check = after.checks.iter().find(|c| c.id == fail.id).expect("same check");
    assert_eq!(after_check.status, CheckStatus::Pass, "qDetail must Pass after detailing; u={}", after_check.utilization);
}

/// 🏢️ EN 1998-1 4.2.3 allows an irregular building with other analysis rules: declaring it does not fail, claiming regularity against the geometry does.
#[semio_framework_async_macros::async_test]
async fn a_declared_irregularity_is_open_and_only_a_false_regularity_claim_fails() {
    let mut document = En1998Snapshot::compliant_de_office();
    let mut claim_of = |plan: bool, elevation: bool| {
        (document.buildings[0].plan_regular, document.buildings[0].elevation_regular) = (plan, elevation);
        find(&inferences::evaluate(&document), &format!("{}.regularity.claim", document.buildings[0].id)).clone()
    };
    assert_eq!(claim_of(true, true).status, CheckStatus::Pass);
    for (plan, elevation, needed_en, needed_de) in [(false, true, "spatial model", "räumliches Modell"), (true, false, "modal response spectrum analysis", "Modalanalyse"), (false, false, "on a spatial model", "am räumlichen Modell")] {
        let claim = claim_of(plan, elevation);
        assert_eq!(claim.status, CheckStatus::UnverifiedBasis, "{}", claim.explanation.en);
        assert!(claim.explanation.en.contains(needed_en) && claim.explanation.de.contains(needed_de), "{}", claim.explanation.en);
    }
    let mut document = En1998Snapshot::compliant_de_office();
    document.buildings[0].setback_ratio = 0.35;
    let id = document.buildings[0].id.clone();
    let false_claim = find(&inferences::evaluate(&document), &format!("{id}.regularity.derived")).clone();
    assert_eq!(false_claim.status, CheckStatus::Fail);
    assert!(false_claim.remedies.iter().any(|r| r.target.path.ends_with(".elevationRegular")));
    document.buildings[0].elevation_regular = false;
    assert_ne!(find(&inferences::evaluate(&document), &format!("{id}.regularity.derived")).status, CheckStatus::Fail);
}

#[semio_framework_async_macros::async_test]
async fn a_declared_method_or_model_the_irregularity_excludes_fails_and_an_allowed_one_stays_open() {
    use semio_s_artifact_norm_en1998_model::{AnalysisMethodChoice, StructuralModel};
    let mut document = En1998Snapshot::compliant_de_office();
    let id = document.buildings[0].id.clone();
    let mut row_of = |plan: bool, elevation: bool, method: AnalysisMethodChoice, model: StructuralModel, row: &str| {
        let building = &mut document.buildings[0];
        (building.plan_regular, building.elevation_regular, building.analysis_method, building.structural_model) = (plan, elevation, method, model);
        find(&inferences::evaluate(&document), &format!("{id}.{row}")).clone()
    };
    for (plan, elevation, method, model, status, field) in [
        (true, false, AnalysisMethodChoice::Lf, StructuralModel::Unstated, CheckStatus::Fail, Some(".analysisMethod")),
        (true, false, AnalysisMethodChoice::Mrs, StructuralModel::Planar, CheckStatus::UnverifiedBasis, None),
        (false, true, AnalysisMethodChoice::Lf, StructuralModel::Planar, CheckStatus::Fail, Some(".structuralModel")),
        (false, true, AnalysisMethodChoice::Lf, StructuralModel::Spatial, CheckStatus::UnverifiedBasis, None),
        (true, true, AnalysisMethodChoice::Lf, StructuralModel::Planar, CheckStatus::Pass, None),
    ] {
        let claim = row_of(plan, elevation, method, model, "regularity.claim");
        assert_eq!(claim.status, status, "{}", claim.explanation.en);
        assert_eq!(claim.remedies.first().map(|remedy| remedy.target.path.rsplit_once('.').expect("field").1.to_owned()), field.map(|field| field[1..].to_owned()));
    }
    assert_eq!(row_of(true, false, AnalysisMethodChoice::Lf, StructuralModel::Unstated, "lfm").status, CheckStatus::Fail);
    assert_eq!(row_of(true, false, AnalysisMethodChoice::Derived, StructuralModel::Unstated, "lfm").status, CheckStatus::UnverifiedBasis, "a warning that rests on unverified table values is open");
    assert_eq!(row_of(true, false, AnalysisMethodChoice::Mrs, StructuralModel::Unstated, "lfm").status, CheckStatus::NotApplicable);
    assert_eq!(row_of(false, true, AnalysisMethodChoice::Derived, StructuralModel::Unstated, "sys-x.torsion").status, CheckStatus::Info);
    for model in [StructuralModel::Unstated, StructuralModel::Spatial] {
        let shear = row_of(false, true, AnalysisMethodChoice::Derived, model, "sys-x.storeyForces.s1");
        assert_eq!(shear.status, CheckStatus::UnverifiedBasis, "{}", shear.explanation.en);
        assert!(shear.explanation.en.contains("4.2.3.1") && shear.explanation.de.contains("räumliches Modell"), "{}", shear.explanation.en);
    }
}

#[semio_framework_async_macros::async_test]
async fn a_capacity_after_a_retrofit_counts_only_with_its_source_and_is_never_verified() {
    let mut document = En1998Snapshot::full_showcase();
    let row = document.assessments.iter().position(|a| a.id == "as-2").expect("as-2");
    let mut check_of = |demand: f64, retrofit: f64, source: &str| {
        let a = &mut document.assessments[row];
        (a.chord_rotation_demand_rad, a.retrofit_chord_rotation_ultimate_rad, a.retrofit_capacity_source) = (demand, retrofit, source.into());
        find(&inferences::evaluate(&document), "as-2.chordRotation").clone()
    };
    let targets = |check: &semio_s_plugin_norm_compliance::CheckResult, field: &str| check.remedies.iter().any(|remedy| remedy.target.path.ends_with(field));
    let without = check_of(0.06, 0.0, "");
    assert!(without.status == CheckStatus::Fail && targets(&without, ".retrofitChordRotationUltimateRad"), "{}", without.explanation.en);
    let unsourced = check_of(0.06, 0.09, "  ");
    assert!(unsourced.status == CheckStatus::Fail && targets(&unsourced, ".retrofitCapacitySource"), "{}", unsourced.explanation.en);
    assert!((unsourced.utilization - without.utilization).abs() < 1.0e-12);
    let sourced = check_of(0.06, 0.09, "Test report 18/2026");
    assert_eq!(sourced.status, CheckStatus::UnverifiedBasis, "{}", sourced.explanation.en);
    assert!((sourced.utilization - 0.06 / 0.09).abs() < 1.0e-12);
    assert!(sourced.explanation.en.contains("Test report 18/2026") && sourced.explanation.de.contains("Test report 18/2026"));
    let weak = check_of(0.06, 0.05, "Test report 18/2026");
    assert!(weak.status == CheckStatus::Fail && targets(&weak, ".retrofitChordRotationUltimateRad"), "{}", weak.explanation.en);
}

#[semio_framework_async_macros::async_test]
async fn compliant_example_evaluates_clean() {
    let snap = En1998Snapshot::compliant_de_office();
    let report = inferences::evaluate(&snap);
    assert!(report.failing().next().is_none(), "fails={:?}", report.failing().map(|c| &c.id).collect::<Vec<_>>());
    assert_eq!(report.complies(), report.unverified().next().is_none(), "complies only without an unverified basis");
}

#[semio_framework_async_macros::async_test]
async fn fail_example_has_expected_fails() {
    let snap = En1998Snapshot::noncompliant_de_office();
    let report = inferences::evaluate(&snap);
    let fails = report.checks.iter().filter(|c| c.status == CheckStatus::Fail).count();
    assert!(fails >= 2, "fail_count={fails}");
}

#[semio_framework_async_macros::async_test]
async fn emitted_remedy_paths_use_id_selectors_and_resolve() {
    let report = inferences::evaluate(&En1998Snapshot::noncompliant_de_office());
    let mut saw_id = false;
    for check in &report.checks {
        for remedy in &check.remedies {
            let path = &remedy.target.path;
            if path.contains("buildings[") || path.contains("systems[") || path.contains("storeys[") || path.contains("members[") {
                assert!(path.contains("[id="), "expected id selector in {path}");
                saw_id = true;
                let tree = semio_framework_value::ToValue::to_value(&En1998Snapshot::noncompliant_de_office());
                semio_s_plugin_norm_app_surface::get_value_at_path(&tree, path).unwrap_or_else(|e| panic!("path {path} must resolve: {e}"));
            }
        }
    }
    assert!(saw_id, "expected at least one id-path remedy");
}

#[semio_framework_async_macros::async_test]
async fn field_meta_covers_every_editable_leaf_of_default_snapshot() {
    let tree = semio_framework_value::ToValue::to_value(&En1998Snapshot::example(semio_s_plugin_norm_compliance::AnnexChoice::De));
    let mut missing = Vec::new();
    fn walk(prefix: &str, value: &semio_framework_value::DslValue, missing: &mut Vec<String>) {
        match value {
            semio_framework_value::DslValue::Object(entries) => {
                for (k, v) in entries {
                    let p = if prefix.is_empty() { k.clone() } else { format!("{prefix}.{k}") };
                    walk(&p, v, missing);
                }
            }
            semio_framework_value::DslValue::Array(items) => {
                for (i, item) in items.iter().enumerate() {
                    let p = format!("{prefix}[{i}]");
                    walk(&p, item, missing);
                }
            }
            _ => {
                if prefix.is_empty() { return; }
                match en1998_field_meta(prefix) {
                    Some(meta) if !meta.label.en.is_empty() && !meta.label.de.is_empty() => {}
                    Some(_) => missing.push(format!("{prefix} (empty label)")),
                    None => missing.push(prefix.to_string()),
                }
            }
        }
    }
    walk("", &tree, &mut missing);
    assert!(missing.is_empty(), "missing field-meta for: {missing:?}");
    let plateau = en1998_field_meta("site.sApR").expect("plateau meta");
    assert!(plateau.label.en.contains("S_aP,R") && plateau.label.de.contains("S_aP,R"));
    let combo = en1998_field_meta("site.deGroundCombo").expect("combo");
    assert!(combo.choices().unwrap().iter().any(|c| c.value == "B-R" && (c.label_en.contains("rock") || c.label_de.contains("Fels") || c.label_en.contains("B-R"))));
}

#[semio_framework_async_macros::async_test]
async fn example_snapshot_validates_against_json_schema() {
    let schema_path = snapshot_schema_path();
    for snap in [En1998Snapshot::compliant_de_office(), En1998Snapshot::noncompliant_de_office()] {
        let instance = serde_json::to_string(&snap).expect("instance");
        let tmp = std::env::temp_dir().join(format!("en1998-instance-{}.json", snap.buildings[0].id));
        std::fs::write(&tmp, &instance).unwrap();
        let status = semio_s_plugin_norm_compliance::python_oracle::command()
            .arg("-c")
            .arg("import json,sys,jsonschema; s=json.load(open(sys.argv[1])); i=json.load(open(sys.argv[2])); jsonschema.validate(instance=i, schema=s); print('ok')")
            .arg(&schema_path)
            .arg(&tmp)
            .output()
            .expect("python jsonschema");
        assert!(status.status.success(), "jsonschema: {}\n{}", String::from_utf8_lossy(&status.stdout), String::from_utf8_lossy(&status.stderr));
    }
}

#[semio_framework_async_macros::async_test]
async fn python_oracle_matches_within_half_percent() {
    let script = family_any_dir().join("🔮️oracles/⚖️compliance/🐍️.py");
    assert!(script.exists(), "oracle script missing: {}", script.display());
    for (label, snap) in [("compliant", En1998Snapshot::compliant_de_office()), ("noncompliant", En1998Snapshot::noncompliant_de_office())] {
        let rust = inferences::evaluate(&snap);
        let input = serde_json::to_string(&snap).expect("json");
        let mut child = semio_s_plugin_norm_compliance::python_oracle::command().arg(&script).arg("--json").stdin(std::process::Stdio::piped()).stdout(std::process::Stdio::piped()).stderr(std::process::Stdio::piped()).spawn().expect("oracle spawn");
        {
            use std::io::Write;
            child.stdin.as_mut().unwrap().write_all(input.as_bytes()).unwrap();
        }
        let output = child.wait_with_output().unwrap();
        assert!(output.status.success(), "{label} oracle failed: {}", String::from_utf8_lossy(&output.stderr));
        let py: serde_json::Value = serde_json::from_slice(&output.stdout).expect("oracle json");
        let py_checks = py.get("checks").and_then(|c| c.as_array()).expect("oracle checks array");
        assert!(!py_checks.is_empty(), "{label}: oracle returned no checks");
        for pc in py_checks {
            let id = pc.get("id").and_then(|v| v.as_str()).unwrap_or("");
            let pu = pc.get("utilization").and_then(|v| v.as_f64()).unwrap_or_else(|| panic!("{label} oracle check {id} has no utilization"));
            let rc = rust.checks.iter().find(|c| c.id == id).unwrap_or_else(|| panic!("{label} oracle check {id} missing in the Rust report"));
            let denom = pu.abs().max(rc.utilization.abs()).max(1e-9);
            let rel = (pu - rc.utilization).abs() / denom;
            assert!(rel <= 0.005 || (pu - rc.utilization).abs() <= 0.005, "{label} {id}: py={pu} rust={}", rc.utilization);
        }
    }
}

fn is_numbers_only(s: &str) -> bool {
    let t = s.trim();
    !t.is_empty()
        && t.chars().all(|c| c.is_ascii_digit() || " .,;:%°+-*/=<>≤≥≈±()[]{}_".contains(c))
}

fn walk_leaves(path: &str, value: &serde_json::Value, visit: &mut dyn FnMut(&str)) {
    match value {
        serde_json::Value::Object(map) => {
            for (k, v) in map {
                let child = if path.is_empty() { k.clone() } else { format!("{path}.{k}") };
                if matches!(v, serde_json::Value::Object(_) | serde_json::Value::Array(_)) {
                    walk_leaves(&child, v, visit);
                } else {
                    visit(&child);
                }
            }
        }
        serde_json::Value::Array(items) => {
            for (i, v) in items.iter().enumerate() {
                let child = format!("{path}[{i}]");
                if matches!(v, serde_json::Value::Object(_) | serde_json::Value::Array(_)) {
                    walk_leaves(&child, v, visit);
                } else {
                    visit(&child);
                }
            }
        }
        _ => visit(path),
    }
}

fn resolve_path<'a>(root: &'a serde_json::Value, path: &str) -> Option<&'a serde_json::Value> {
    let mut cursor = root;
    let mut rest = path;
    while !rest.is_empty() {
        if rest.starts_with('.') {
            rest = &rest[1..];
        }
        if rest.starts_with('[') {
            let close = rest.find(']')?;
            let inner = &rest[1..close];
            let arr = cursor.as_array()?;
            cursor = if let Some(id) = inner.strip_prefix("id=") {
                arr.iter().find(|el| el.get("id").and_then(|v| v.as_str()) == Some(id))?
            } else {
                arr.get(inner.parse::<usize>().ok()?)?
            };
            rest = &rest[close + 1..];
            continue;
        }
        let end = rest.find(['.', '[']).unwrap_or(rest.len());
        let field = &rest[..end];
        cursor = cursor.get(field)?;
        rest = &rest[end..];
    }
    Some(cursor)
}

enum PathSeg<'a> {
    Field(&'a str),
    Index(usize),
}

fn parse_segments(path: &str) -> Result<Vec<PathSeg<'_>>, String> {
    let mut rest = path;
    let mut out = Vec::new();
    while !rest.is_empty() {
        if rest.starts_with('.') {
            rest = &rest[1..];
        }
        if rest.starts_with('[') {
            let close = rest.find(']').ok_or_else(|| "unclosed [".to_string())?;
            let inner = &rest[1..close];
            if inner.starts_with("id=") {
                return Err("id selectors not supported for mutation paths in perturbation".into());
            }
            out.push(PathSeg::Index(inner.parse::<usize>().map_err(|e| e.to_string())?));
            rest = &rest[close + 1..];
            continue;
        }
        let end = rest.find(['.', '[']).unwrap_or(rest.len());
        if end == 0 {
            return Err("empty field".into());
        }
        out.push(PathSeg::Field(&rest[..end]));
        rest = &rest[end..];
    }
    Ok(out)
}

fn walk_mut<'a>(root: &'a mut serde_json::Value, parents: &[PathSeg<'_>]) -> Result<&'a mut serde_json::Value, String> {
    let mut cursor = root;
    for seg in parents {
        cursor = match seg {
            PathSeg::Field(name) => cursor.get_mut(name).ok_or_else(|| format!("missing {name}"))?,
            PathSeg::Index(i) => cursor.as_array_mut().and_then(|a| a.get_mut(*i)).ok_or_else(|| format!("missing [{i}]"))?,
        };
    }
    Ok(cursor)
}

fn set_number_at_path(root: &mut serde_json::Value, path: &str, value: f64) -> Result<(), String> {
    let segments = parse_segments(path)?;
    let (last, parents) = segments.split_last().ok_or_else(|| "empty path".to_string())?;
    let cursor = walk_mut(root, parents)?;
    match last {
        PathSeg::Field(name) => {
            let slot = cursor.get_mut(name).ok_or_else(|| format!("missing leaf {name}"))?;
            *slot = serde_json::json!(value);
            Ok(())
        }
        _ => Err("leaf must be a field".into()),
    }
}

fn set_bool_at_path(root: &mut serde_json::Value, path: &str, value: bool) -> Result<(), String> {
    let segments = parse_segments(path)?;
    let (last, parents) = segments.split_last().ok_or_else(|| "empty path".to_string())?;
    let cursor = walk_mut(root, parents)?;
    match last {
        PathSeg::Field(name) => {
            let slot = cursor.get_mut(name).ok_or_else(|| format!("missing leaf {name}"))?;
            *slot = serde_json::Value::Bool(value);
            Ok(())
        }
        _ => Err("leaf must be a field".into()),
    }
}

fn set_i64_at_path(root: &mut serde_json::Value, path: &str, value: i64) -> Result<(), String> {
    let segments = parse_segments(path)?;
    let (last, parents) = segments.split_last().ok_or_else(|| "empty path".to_string())?;
    let cursor = walk_mut(root, parents)?;
    match last {
        PathSeg::Field(name) => {
            let slot = cursor.get_mut(name).ok_or_else(|| format!("missing leaf {name}"))?;
            *slot = serde_json::json!(value);
            Ok(())
        }
        _ => Err("leaf must be a field".into()),
    }
}

fn set_string_at_path(root: &mut serde_json::Value, path: &str, value: &str) -> Result<(), String> {
    let segments = parse_segments(path)?;
    let (last, parents) = segments.split_last().ok_or_else(|| "empty path".to_string())?;
    let cursor = walk_mut(root, parents)?;
    match last {
        PathSeg::Field(name) => {
            let slot = cursor.get_mut(name).ok_or_else(|| format!("missing leaf {name}"))?;
            *slot = serde_json::json!(value);
            Ok(())
        }
        _ => Err("leaf must be a field".into()),
    }
}

fn swap_enum(s: &str) -> String {
    match s {
        "de" => "en".into(),
        "en" => "de".into(),
        "zone0" => "zone1".into(),
        "zone1" => "zone2".into(),
        "zone2" => "zone3".into(),
        "zone3" => "zone2".into(),
        "A-R" => "B-R".into(),
        "B-R" => "C-R".into(),
        "C-R" => "B-T".into(),
        "B-T" => "C-T".into(),
        "C-T" => "C-S".into(),
        "C-S" => "A-R".into(),
        "frame" => "wall".into(),
        "wall" => "dual".into(),
        "dual" => "frame".into(),
        "rc" => "steel".into(),
        "steel" => "rc".into(),
        "dch" => "dcm".into(),
        "dcm" => "dcl".into(),
        "dcl" => "dch".into(),
        "ct" => "given".into(),
        "given" => "rayleigh".into(),
        "rayleigh" => "ct".into(),
        "ductile" => "brittle".into(),
        "brittle" => "ductile".into(),
        "x" => "y".into(),
        "y" => "x".into(),
        "nc" => "sd".into(),
        "sd" => "dl".into(),
        "dl" => "nc".into(),
        "kl1" => "kl2".into(),
        "kl2" => "kl3".into(),
        "kl3" => "kl1".into(),
        "a" => "e".into(),
        "b" => "e".into(),
        "c" => "e".into(),
        "d" => "e".into(),
        "e" => "d".into(),
        "f" => "a".into(),
        "g" => "a".into(),
        "trafficNormal" => "trafficRail".into(),
        "trafficRail" => "trafficRoadSevere".into(),
        "trafficRoadSevere" => "trafficRail".into(),
        "h" => "b".into(),
        "composite" => "steel".into(),
        "timber" => "rc".into(),
        "masonry" => "rc".into(),
        "derived" => "lf".into(),
        "lf" => "mrs".into(),
        "mrs" => "pushover".into(),
        "pushover" => "nlth".into(),
        "nlth" => "derived".into(),
        "column" => "beam".into(),
        "beam" => "column".into(),
        "type1" => "type2".into(),
        "type2" => "type1".into(),
        "De" => "En".into(),
        "En" => "De".into(),
        "i" => "ii".into(),
        "ii" => "iii".into(),
        "iii" => "iv".into(),
        "iv" => "i".into(),
        "declared" => "simplified".into(),
        "simplified" => "declared".into(),
        "computed" => "declared".into(),
        "snow" => "wind".into(),
        "wind" => "snow".into(),
        "unstated" => "planar".into(),
        "planar" => "spatial".into(),
        "spatial" => "planar".into(),
        "elastomeric" | "isolator" => "sliding".into(),
        "sliding" | "fixed" => "elastomeric".into(),
        other => format!("{other}-x"),
    }
}

fn is_reference_id_leaf(path: &str) -> bool {
    let leaf = path.rsplit(['.', '[']).next().unwrap_or(path).trim_end_matches(']');
    matches!(
        leaf,
        "supportedBuildingId" | "supported_building_id"
    ) || leaf.ends_with("BuildingId") || leaf.ends_with("buildingId")
}

fn report_signature(snapshot: &En1998Snapshot) -> Vec<(String, CheckStatus, i64, i64, i64)> {
    inferences::evaluate(snapshot)
        .checks
        .iter()
        .map(|c| (c.id.clone(), c.status, (c.computed.value * 1e9).round() as i64, (c.limit.value * 1e9).round() as i64, (c.utilization * 1e12).round() as i64))
        .collect()
}

fn leaf_template(path: &str) -> String {
    let mut out = String::new();
    let mut chars = path.chars();
    while let Some(c) = chars.next() {
        out.push(c);
        if c == '[' {
            let inner: String = chars.by_ref().take_while(|x| *x != ']').collect();
            out.push_str(if inner.chars().all(|x| x.is_ascii_digit()) { "" } else { &inner });
            out.push(']');
        }
    }
    out
}

fn perturbed_variants(tree: &serde_json::Value, path: &str) -> Vec<serde_json::Value> {
    let Some(current) = resolve_path(tree, path).cloned() else { return Vec::new() };
    let mut variants = Vec::new();
    let mut push = |edit: &dyn Fn(&mut serde_json::Value) -> Result<(), String>| {
        let mut copy = tree.clone();
        if edit(&mut copy).is_ok() {
            variants.push(copy);
        }
    };
    if is_reference_id_leaf(path) {
        push(&|t| set_string_at_path(t, path, "dangling-ref-does-not-exist"));
        return variants;
    }
    match current {
        serde_json::Value::Number(n) => {
            if let Some(i) = n.as_i64().or_else(|| n.as_u64().map(|u| u as i64)) {
                push(&|t| set_i64_at_path(t, path, i.saturating_add(1)));
            } else {
                let v = n.as_f64().unwrap_or(0.0);
                if v.abs() < 1e-12 {
                    push(&|t| set_number_at_path(t, path, 0.1));
                    push(&|t| set_number_at_path(t, path, 1.0));
                } else {
                    push(&|t| set_number_at_path(t, path, v * 1.10));
                    push(&|t| set_number_at_path(t, path, v * 0.90));
                    if v == 1.0 {
                        push(&|t| set_number_at_path(t, path, 0.0));
                    }
                }
            }
        }
        serde_json::Value::Bool(b) => push(&|t| set_bool_at_path(t, path, !b)),
        serde_json::Value::String(text) => {
            push(&|t| set_string_at_path(t, path, &swap_enum(&text)));
            push(&|t| set_string_at_path(t, path, ""));
        }
        _ => {}
    }
    variants
}

fn influence_of(base: &En1998Snapshot, templates: &mut std::collections::BTreeSet<String>, covered: &mut std::collections::BTreeSet<String>) {
    let base_sig = report_signature(base);
    let value = serde_json::to_value(base).expect("json");
    let mut leaves = Vec::new();
    walk_leaves("", &value, &mut |path| {
        let leaf = path.rsplit(['.', '[']).next().unwrap_or(path).trim_end_matches(']');
        if path.is_empty() || leaf == "id" || leaf == "name" || leaf == "title" || leaf.starts_with("id=") {
            return;
        }
        leaves.push(path.to_string());
    });
    for path in &leaves {
        let template = leaf_template(path);
        templates.insert(template.clone());
        if covered.contains(&template) {
            continue;
        }
        let changed = perturbed_variants(&value, path).into_iter().filter_map(|tree| serde_json::from_value::<En1998Snapshot>(tree).ok()).any(|perturbed| report_signature(&perturbed) != base_sig);
        if changed {
            covered.insert(template);
        }
    }
}

fn scope_bases() -> Vec<(&'static str, En1998Snapshot)> {
    use semio_s_artifact_norm_en1998_model::{StiffnessBasis, StructuralMaterial};
    let mut walls = En1998Snapshot::compliant_de_office();
    walls.buildings[0].storeys[0].height_m = 3.2;
    let rows = wall_rows(&walls, StructuralMaterial::Rc);
    walls.buildings[0].members.extend(rows);
    walls.buildings[0].members.iter_mut().for_each(|m| (m.effective_stiffness_basis, m.effective_stiffness_ratio) = (StiffnessBasis::Declared, 0.6));
    walls.buildings[0].storey_stiffness_basis = StiffnessBasis::Declared;
    walls.buildings[0].storey_stiffness_ratio = 0.6;
    let mut details = En1998Snapshot::compliant_de_office();
    {
        let building = &mut details.buildings[0];
        (building.nonstructural_weight_n, building.nonstructural_height_m, building.nonstructural_period_s, building.nonstructural_resistance_n) = (1.0e6, 12.0, 0.4, 1.0e7);
        (building.column_moment_sum_nm, building.beam_moment_sum_nm) = (5.0e6, 4.0e6);
        building.members[0].fastener_diameter_mm = 16.0;
        building.members[0].timber_thickness_mm = 100.0;
        building.members[1].wall_thickness_m = 0.2;
        building.members[1].wall_effective_height_m = 3.6;
    }
    let mut joint = En1998Snapshot::compliant_de_office();
    let mut next = joint.buildings[0].clone();
    next.id = "bldg-next".into();
    joint.buildings.push(next);
    joint.buildings[0].joint_gap_m = 0.05;
    let mut en_alluvium = En1998Snapshot::compliant_en_office();
    (en_alluvium.site.alluvium_thickness_m, en_alluvium.site.alluvium_v_s_m_s, en_alluvium.site.below_alluvium_v_s_m_s, en_alluvium.site.v_s30_m_s) = (19.0, 350.0, 850.0, 285.0);
    en_alluvium.site.en_ground_type = semio_s_artifact_norm_en1998_model::EnGroundType::E;
    let mut en_clay = En1998Snapshot::compliant_en_office();
    (en_clay.site.soft_clay_thickness_m, en_clay.site.soft_clay_pi, en_clay.site.v_s30_m_s) = (10.5, 42.0, 150.0);
    let mut en_spt = En1998Snapshot::compliant_en_office();
    (en_spt.site.n_spt, en_spt.site.c_u_kpa, en_spt.site.v_s30_m_s) = (30.0, 80.0, 0.0);
    let mut derived = En1998Snapshot::full_showcase();
    derived.assessments.iter_mut().for_each(|a| (a.chord_rotation_yield_rad, a.chord_rotation_ultimate_rad) = (0.0, 0.0));
    derived.retaining_walls.iter_mut().for_each(|w| w.permeability_m_s = 5.2e-4);
    derived.towers.iter_mut().flat_map(|t| &mut t.variables).for_each(|v| v.category = semio_s_artifact_norm_en1998_model::ImposedCategory::B);
    let mut retrofitted = En1998Snapshot::full_showcase();
    retrofitted.assessments.iter_mut().for_each(|a| (a.retrofit_chord_rotation_yield_rad, a.retrofit_chord_rotation_ultimate_rad, a.retrofit_capacity_source) = (0.02, 0.06, "test report 12".into()));
    let mut rigid_bearing = En1998Snapshot::compliant_de_structures();
    rigid_bearing.bearings[1].stiffness_n_per_m = 0.0;
    let mut clay_slope = En1998Snapshot::compliant_de_multipart();
    let showcase = En1998Snapshot::full_showcase();
    clay_slope.soil_layers = vec![semio_s_artifact_norm_en1998_model::En1998SoilLayer { foundation_id: clay_slope.foundations[0].id.clone(), ..showcase.soil_layers[0].clone() }];
    clay_slope.slopes = vec![semio_s_artifact_norm_en1998_model::En1998Slope { friction_angle: 0.0, cohesion: 6.0e4, circle_centre_x: 7.0, circle_centre_z: 16.0, circle_radius: 34.0, ..showcase.slopes[0].clone() }];
    vec![("rigid_bearing", rigid_bearing), ("clay_slope", clay_slope), ("walls", walls), ("details", details), ("joint", joint), ("en_alluvium", en_alluvium), ("en_soft_clay", en_clay), ("en_spt", en_spt), ("derived_capacities", derived), ("retrofitted", retrofitted)]
}

/// 🖊️ The fields no check reads; the label of each says so in both languages.
const SHOWN_ONLY: &[&str] = &[
    "accelerograms[].label",
    "diaphragms[].material",
    "joints[].xM",
    "joints[].yM",
    "placements[].x",
    "placements[].y",
    "placements[].yaw",
    "placements[].z",
    "tanks[].contentCategory",
    "tieBeams[].depth",
    "tieBeams[].span",
    "tieBeams[].width",
];

#[semio_framework_async_macros::async_test]
async fn every_field_no_check_reads_says_so_in_both_languages() {
    for path in SHOWN_ONLY {
        let label = en1998_field_meta(&path.replace("[]", "[0]")).unwrap_or_else(|| panic!("{path} has no field meta")).label;
        assert!((label.en.contains("drawing only") && label.de.contains("nur Zeichnung")) || (label.en.contains("documentation only") && label.de.contains("nur Dokumentation")), "{path}: {} / {}", label.en, label.de);
    }
}

#[semio_framework_async_macros::async_test]
async fn every_editable_leaf_perturbation_changes_report() {
    let mut bases: Vec<(&str, En1998Snapshot)> = vec![
        ("compliant_de_office", En1998Snapshot::compliant_de_office()),
        ("noncompliant_de_office", En1998Snapshot::noncompliant_de_office()),
        ("compliant_de_multipart", En1998Snapshot::compliant_de_multipart()),
        ("noncompliant_de_multipart", En1998Snapshot::noncompliant_de_multipart()),
        ("compliant_en_office", En1998Snapshot::compliant_en_office()),
        ("noncompliant_en_office", En1998Snapshot::noncompliant_en_office()),
        ("compliant_de_torsion_regular", En1998Snapshot::compliant_de_torsion_regular()),
        ("noncompliant_de_torsion_irregular", En1998Snapshot::noncompliant_de_torsion_irregular()),
        ("compliant_de_structures", En1998Snapshot::compliant_de_structures()),
        ("full_showcase", En1998Snapshot::full_showcase()),
    ];
    bases.extend(scope_bases());
    let (mut templates, mut covered) = (std::collections::BTreeSet::new(), std::collections::BTreeSet::new());
    for (_, base) in &bases {
        influence_of(base, &mut templates, &mut covered);
    }
    let missing: Vec<_> = templates.difference(&covered).map(String::as_str).collect();
    assert_eq!(missing, SHOWN_ONLY, "exactly the fields declared as shown only change no report in any base");
}

fn assert_localized_report(snap: &En1998Snapshot, label: &str) {
    let report = inferences::evaluate(snap);
    let mut bad = Vec::new();
    for c in &report.checks {
        let en = c.explanation.en.trim();
        let de = c.explanation.de.trim();
        if en == de && !is_numbers_only(en) {
            bad.push(format!("{} explanation: {en}", c.id));
        }
        for (i, r) in c.remedies.iter().enumerate() {
            let en = r.action.en.trim();
            let de = r.action.de.trim();
            if en == de && !is_numbers_only(en) {
                bad.push(format!("{} remedy[{i}]: {en}", c.id));
            }
        }
    }
    assert!(bad.is_empty(), "{label}: identical en/de text: {bad:?}");
}

#[semio_framework_async_macros::async_test]
async fn committed_examples_have_localized_explanations_and_remedies() {
    assert_localized_report(&En1998Snapshot::compliant_de_office(), "compliant_de_office");
    assert_localized_report(&En1998Snapshot::noncompliant_de_office(), "noncompliant_de_office");
    assert_localized_report(&En1998Snapshot::compliant_de_multipart(), "compliant_de_multipart");
    assert_localized_report(&En1998Snapshot::noncompliant_de_multipart(), "noncompliant_de_multipart");
    assert_localized_report(&En1998Snapshot::compliant_en_office(), "compliant_en_office");
    assert_localized_report(&En1998Snapshot::noncompliant_de_torsion_irregular(), "noncompliant_de_torsion_irregular");
}

#[semio_framework_async_macros::async_test]
async fn multipart_examples_evaluate_expected_verdicts() {
    let ok = inferences::evaluate(&En1998Snapshot::compliant_de_multipart());
    assert!(ok.failing().next().is_none(), "multipart compliant fails: {:?}", ok.failing().map(|c| &c.id).collect::<Vec<_>>());
    assert_eq!(ok.complies(), ok.unverified().next().is_none(), "complies only without an unverified basis");
    assert!(ok.checks.iter().any(|c| c.id.contains("en1998.2.") && c.status != CheckStatus::NotApplicable));
    assert!(ok.checks.iter().any(|c| c.id.contains("en1998.4.") && c.status != CheckStatus::NotApplicable));
    assert!(ok.checks.iter().any(|c| c.id.contains("en1998.5.") && c.status != CheckStatus::NotApplicable));
    assert!(ok.checks.iter().any(|c| c.id.contains("en1998.6.") && c.status != CheckStatus::NotApplicable));
    let bad = inferences::evaluate(&En1998Snapshot::noncompliant_de_multipart());
    let fails = bad.checks.iter().filter(|c| c.status == CheckStatus::Fail).count();
    assert!(fails >= 2, "multipart fail_count={fails}");
}

#[semio_framework_async_macros::async_test]
async fn de_ground_combo_table_matches_oracle_for_all_combos() {
    let script = family_any_dir().join("🔮️oracles/⚖️compliance/🐍️.py");
    let output = semio_s_plugin_norm_compliance::python_oracle::command().arg(&script).arg("--combo-table").output().expect("oracle combo table");
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    let py: serde_json::Value = serde_json::from_slice(&output.stdout).expect("json");
    for (combo, rust_combo) in [
        ("A-R", na_de::GroundCombo::AR),
        ("B-R", na_de::GroundCombo::BR),
        ("C-R", na_de::GroundCombo::CR),
        ("B-T", na_de::GroundCombo::BT),
        ("C-T", na_de::GroundCombo::CT),
        ("C-S", na_de::GroundCombo::CS),
    ] {
        let (s, tb, tc, td) = rust_combo.spectrum_params();
        let row = py.get(combo).expect(combo);
        let ps = row.get("S").and_then(|v| v.as_f64()).unwrap();
        let ptb = row.get("TB").and_then(|v| v.as_f64()).unwrap();
        let ptc = row.get("TC").and_then(|v| v.as_f64()).unwrap();
        let ptd = row.get("TD").and_then(|v| v.as_f64()).unwrap();
        assert!((ps - s).abs() <= 0.005 * s.max(1.0), "{combo} S rust={s} py={ps}");
        assert!((ptb - tb).abs() <= 1e-9, "{combo} TB");
        assert!((ptc - tc).abs() <= 1e-9, "{combo} TC");
        assert!((ptd - td).abs() <= 1e-9, "{combo} TD");
        let mut snap = En1998Snapshot::compliant_de_office();
        snap.site.de_ground_combo = match combo {
            "A-R" => semio_s_artifact_norm_en1998_model::DeGroundCombo::AR,
            "B-R" => semio_s_artifact_norm_en1998_model::DeGroundCombo::BR,
            "C-R" => semio_s_artifact_norm_en1998_model::DeGroundCombo::CR,
            "B-T" => semio_s_artifact_norm_en1998_model::DeGroundCombo::BT,
            "C-T" => semio_s_artifact_norm_en1998_model::DeGroundCombo::CT,
            "C-S" => semio_s_artifact_norm_en1998_model::DeGroundCombo::CS,
            _ => unreachable!(),
        };
        let input = serde_json::to_string(&snap).unwrap();
        let mut child = semio_s_plugin_norm_compliance::python_oracle::command()
            .arg(&script)
            .arg("--json")
            .stdin(std::process::Stdio::piped())
            .stdout(std::process::Stdio::piped())
            .stderr(std::process::Stdio::piped())
            .spawn()
            .unwrap();
        {
            use std::io::Write;
            child.stdin.as_mut().unwrap().write_all(input.as_bytes()).unwrap();
        }
        let out = child.wait_with_output().unwrap();
        assert!(out.status.success(), "{combo} oracle: {}", String::from_utf8_lossy(&out.stderr));
        let py_rep: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
        let rust = inferences::evaluate(&snap);
        for pc in py_rep.get("checks").and_then(|c| c.as_array()).unwrap() {
            let id = pc.get("id").and_then(|v| v.as_str()).unwrap();
            let pu = pc.get("utilization").and_then(|v| v.as_f64()).unwrap();
            let rc = rust.checks.iter().find(|c| c.id == id).expect(id);
            let denom = pu.abs().max(rc.utilization.abs()).max(1e-9);
            let rel = (pu - rc.utilization).abs() / denom;
            assert!(rel <= 0.005 || (pu - rc.utilization).abs() <= 0.005, "{combo} {id}: py={pu} rust={}", rc.utilization);
        }
    }
}

#[semio_framework_async_macros::async_test]
async fn torsion_irregular_examples_evaluate_expected_verdicts() {
    let ok = inferences::evaluate(&En1998Snapshot::compliant_de_torsion_regular());
    assert!(ok.failing().next().is_none(), "torsion-regular compliant fails: {:?}", ok.failing().map(|c| &c.id).collect::<Vec<_>>());
    assert_eq!(ok.complies(), ok.unverified().next().is_none(), "complies only without an unverified basis");
    assert!(ok.checks.iter().any(|c| c.id.contains("planRegularity")));
    assert!(ok.checks.iter().any(|c| c.id.contains(".torsion")));
    let bad = inferences::evaluate(&En1998Snapshot::noncompliant_de_torsion_irregular());
    let fails = bad.checks.iter().filter(|c| c.status == CheckStatus::Fail).count();
    assert!(fails >= 2, "torsion-irregular fail_count={fails}");
    assert!(bad.checks.iter().any(|c| c.id.contains("planRegularity") && c.status == CheckStatus::Fail)
        || bad.checks.iter().any(|c| c.id.contains("elevationRegularity") && c.status == CheckStatus::Fail));
}

#[semio_framework_async_macros::async_test]
async fn en_annex_examples_evaluate_expected_verdicts() {
    let ok = inferences::evaluate(&En1998Snapshot::compliant_en_office());
    assert!(ok.failing().next().is_none(), "EN compliant fails: {:?}", ok.failing().map(|c| &c.id).collect::<Vec<_>>());
    assert_eq!(ok.complies(), ok.unverified().next().is_none(), "complies only without an unverified basis");
    let bad = inferences::evaluate(&En1998Snapshot::noncompliant_en_office());
    let fails = bad.checks.iter().filter(|c| c.status == CheckStatus::Fail).count();
    assert!(fails >= 2, "EN fail_count={fails}");
}

#[semio_framework_async_macros::async_test]
async fn catalogue_na4_cell_matches_evaluated_spectrum_params() {
    use semio_s_plugin_norm_app_surface::CatalogueCell;
    use semio_s_artifact_norm_en1998_editor::panels::catalogue::reference_tables;
    use semio_s_artifact_norm_en1998_schema::{na_de, AnnexParams};

    let snap = En1998Snapshot::compliant_de_office();
    let combo = na_de::GroundCombo::from(snap.site.de_ground_combo);
    let annex = AnnexParams::De {
        s_ap_r: snap.site.s_ap_r,
        combo,
    };
    let (_a_g, s, tb, tc, td) = annex.ground_params();
    let label = match combo {
        na_de::GroundCombo::AR => "A-R",
        na_de::GroundCombo::BR => "B-R",
        na_de::GroundCombo::CR => "C-R",
        na_de::GroundCombo::BT => "B-T",
        na_de::GroundCombo::CT => "C-T",
        na_de::GroundCombo::CS => "C-S",
    };
    let tables = reference_tables();
    let na4 = tables.iter().find(|t| t.id == "table-na-4-ground-combos").expect("catalogue NA.4");
    assert_ne!(na4.title_en, na4.title_de);
    let row = na4.rows.iter().find(|r| r.id == label).expect(label);
    let CatalogueCell::Number { value: cell_s, .. } = &row.cells[1] else { panic!("S cell") };
    let CatalogueCell::Number { value: cell_tb, .. } = &row.cells[2] else { panic!("TB cell") };
    let CatalogueCell::Number { value: cell_tc, .. } = &row.cells[3] else { panic!("TC cell") };
    let CatalogueCell::Number { value: cell_td, .. } = &row.cells[4] else { panic!("TD cell") };
    assert!((*cell_s - s).abs() <= 0.005 * s.max(1.0), "S catalogue={cell_s} evaluated={s}");
    assert!((*cell_tb - tb).abs() <= 1e-9);
    assert!((*cell_tc - tc).abs() <= 1e-9);
    assert!((*cell_td - td).abs() <= 1e-9);
}

#[semio_framework_async_macros::async_test]
async fn duplicate_building_id_fails_integrity() {
    use semio_s_plugin_norm_compliance::RemedyBound;

    let mut snap = En1998Snapshot::compliant_de_office();
    let twin = snap.buildings[0].clone();
    snap.buildings.push(twin);
    let report = inferences::evaluate(&snap);
    let dup = report
        .checks
        .iter()
        .find(|c| c.id.contains("integrity.duplicate.buildings") && c.status == CheckStatus::Fail)
        .expect("duplicate building Fail");
    assert!(!dup.remedies.is_empty());
    assert!(dup.remedies.iter().any(|r| r.bound == RemedyBound::OneOf));
    assert_ne!(dup.explanation.en, dup.explanation.de);
    assert!(!report.complies());
}

#[semio_framework_async_macros::async_test]
async fn dangling_supported_building_fails_with_one_of_remedy() {
    use semio_s_plugin_norm_compliance::RemedyBound;

    let mut snap = En1998Snapshot::compliant_de_multipart();
    assert!(!snap.foundations.is_empty() || !snap.assessments.is_empty());
    if let Some(f) = snap.foundations.first_mut() {
        f.supported_building_id = "missing-building".into();
    }
    if let Some(a) = snap.assessments.first_mut() {
        a.supported_building_id = "missing-building".into();
    }
    let report = inferences::evaluate(&snap);
    let href = report
        .checks
        .iter()
        .find(|c| c.id.contains("supportedBuilding") && c.status == CheckStatus::Fail)
        .expect("dangling supportedBuilding Fail");
    let remedy = href.remedies.iter().find(|r| r.bound == RemedyBound::OneOf).expect("one_of remedy");
    assert!(!remedy.options.is_empty());
    assert!(remedy.options.iter().any(|id| snap.buildings.iter().any(|b| b.id == *id)));
    assert_ne!(href.explanation.en, href.explanation.de);
}

pub(crate) fn family_any_dir() -> PathBuf {
    fixture_path!("../../🏅️standards/🔖️1/🪆️subsets/✳️any")
}

fn snapshot_schema_path() -> PathBuf {
    family_any_dir().join("🧬️schema/📸️snapshot/🔣️.json")
}

#[semio_framework_async_macros::async_test]
async fn python_oracle_formula_table_matches_rust_part_1() {
    let script = family_any_dir().join("🔮️oracles/⚖️compliance/🐍️.py");
    assert!(script.exists(), "oracle script missing: {}", script.display());
    let output = semio_s_plugin_norm_compliance::python_oracle::command().arg(&script).arg("--formulas").output().expect("oracle formulas");
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    let py: serde_json::Value = serde_json::from_slice(&output.stdout).expect("json");
    let close = |label: &str, key: &str, rust: f64| {
        let expected = py.get(key).and_then(|v| v.as_f64()).unwrap_or_else(|| panic!("{label}: oracle key {key} missing"));
        assert!((expected - rust).abs() <= 1e-9 + 1e-6 * expected.abs(), "{label}: oracle={expected} rust={rust}");
    };
    let (a_g, s, tb, tc, td) = (0.6, 1.25, 0.05, 0.25, 2.0);
    for (key, t) in [("sd_q3_t0_02", 0.02), ("sd_q3_t0_15", 0.15), ("sd_q3_t0_6", 0.6), ("sd_q3_t3", 3.0)] {
        close("design spectrum", key, part_1::design_spectrum_horizontal(a_g, s, tb, tc, td, 3.0, t));
    }
    for (key, t) in [("sve_t0_03", 0.03), ("sve_t0_1", 0.1), ("sve_t0_5", 0.5), ("sve_t2", 2.0)] {
        close("vertical spectrum", key, part_1::vertical_elastic_spectrum(a_g, 0.9, t));
    }
    close("torsion", "delta_x5_le10", part_1::torsion_amplification(part_1::TORSION_FACTOR, 5.0, 10.0));
    close("torsion", "delta_planar_x5_le10", part_1::torsion_amplification(part_1::TORSION_FACTOR_PLANAR, 5.0, 10.0));
    close("drift", "drift_util", part_1::drift_utilization(0.012, 0.5, 0.0075, 3.5));
    close("cqc", "cqc_rho_0_9", part_1::cqc_correlation(0.05, 1.0, 0.9));
    close("srss", "srss_3_4", part_1::srss_combine(&[3.0, 4.0]));
    close("cqc", "cqc_two_modes", part_1::cqc_combine(&[3.0, 4.0], &[0.5, 0.45], 0.05));
    close("envelope", "envelope", part_1::horizontal_component_envelope(100.0, 50.0));
    let (periods, shapes) = part_1::shear_building_modes(&[1.0e5, 1.0e5], &[4.0e7, 4.0e7]);
    close("mode 1", "two_storey_t1", periods[0]);
    close("mode 2", "two_storey_t2", periods[1]);
    let meff = part_1::effective_modal_masses(&[1.0e5, 1.0e5], &shapes);
    close("meff sum", "two_storey_meff_sum", meff.iter().sum::<f64>());
    close("non-structural", "fa", part_1::non_structural_force_n(0.06, 1.25, 8.0, 12.0, 0.2, 0.5, 1000.0, 1.0, 2.0));
    close("cantilever period", "cantilever_period", part_6::uniform_cantilever_period_s(5.0e5, 45.0, 2.0e10));
    close("liq rd 6", "liq_rd_6", part_5::liquefaction_rd(6.0));
    close("liq rd 15", "liq_rd_15", part_5::liquefaction_rd(15.0));
    close("liq msf", "liq_msf_6_5", part_5::liquefaction_msf(6.5));
    close("liq n cs", "liq_n1_60cs_fc20", part_5::liquefaction_n1_60cs(12.0, 20.0));
    close("liq crr", "liq_crr_12", part_5::liquefaction_crr75(12.0));
    close("liq factor", "liq_factor", part_5::liquefaction_safety_factor(12.0, 20.0, 0.75, 18000.0 * 6.0, 18000.0 * 6.0 - 9810.0 * 4.0, 6.0, 6.5));
    close("pier shear", "pier_shear", part_2::pier_capacity_design_shear_n(1.35, 4.0e6, 8.0));
    close("timber", "timber_util", part_1::timber_connection_utilization(14.0, 100.0));
    close("masonry", "masonry_util", part_1::masonry_wall_utilization(3.6, 0.3));
    close("v_s30", "vs30_two_layers", part_1::vs30_from_layers(&[(10.0, 200.0), (20.0, 400.0)]));
    close("v_s30 layers", "gt_vs_layers", part_1::harmonic_average_over_layers(&[(10.0, 200.0), (20.0, 400.0)]));
    close("n_spt layers", "gt_n_layers", part_1::harmonic_average_over_layers(&[(5.0, 10.0), (25.0, 40.0)]));
    close("c_u layers", "gt_cu_layers", part_1::harmonic_average_over_layers(&[(10.0, 50.0), (20.0, 100.0)]));
    let index = |t: Option<part_1::GroundType>| match t.expect("ground type") { part_1::GroundType::A => 0.0, part_1::GroundType::B => 1.0, part_1::GroundType::C => 2.0, part_1::GroundType::D => 3.0, part_1::GroundType::E => 4.0, part_1::GroundType::S1 => 5.0, part_1::GroundType::S2 => 6.0 };
    let by = |v_s30_m_s: f64, n_spt: f64, c_u_kpa: f64| index(part_1::ground_type_table_3_1(&part_1::GroundInputs { v_s30_m_s, n_spt, c_u_kpa, ..Default::default() }));
    close("depth continued", "gt_depth_continued", part_1::time_averaged_over_depth(&[(10.0, 200.0), (15.0, 300.0)], 30.0));
    close("depth cut", "gt_depth_cut", part_1::time_averaged_over_depth(&[(20.0, 200.0), (20.0, 400.0)], 30.0));
    assert_eq!(part_1::time_averaged_over_depth(&[(10.0, 0.0)], 30.0), 0.0);
    close("class v_s layers", "gt_class_vs_layers", by(part_1::harmonic_average_over_layers(&[(10.0, 200.0), (20.0, 400.0)]), 0.0, 0.0));
    close("class v_s 900", "gt_class_vs_900", by(900.0, 0.0, 0.0));
    close("class v_s 800", "gt_class_vs_800", by(800.0, 0.0, 0.0));
    close("class v_s 360", "gt_class_vs_360", by(360.0, 0.0, 0.0));
    close("class v_s 120", "gt_class_vs_120", by(120.0, 0.0, 0.0));
    close("class n layers", "gt_class_n_layers", by(0.0, part_1::harmonic_average_over_layers(&[(5.0, 10.0), (25.0, 40.0)]), 0.0));
    close("class n 15", "gt_class_n_15", by(0.0, 15.0, 0.0));
    close("class n 60", "gt_class_n_60", by(0.0, 60.0, 0.0));
    close("class c_u layers", "gt_class_cu_layers", by(0.0, 0.0, part_1::harmonic_average_over_layers(&[(10.0, 50.0), (20.0, 100.0)])));
    close("class c_u 250", "gt_class_cu_250", by(0.0, 0.0, 250.0));
    close("class c_u 60", "gt_class_cu_60", by(0.0, 0.0, 60.0));
    let alluvium = part_1::GroundInputs { v_s30_m_s: 300.0, alluvium_thickness_m: 12.0, alluvium_v_s_m_s: 250.0, below_alluvium_v_s_m_s: 900.0, ..Default::default() };
    close("class alluvium", "gt_class_alluvium", index(part_1::ground_type_table_3_1(&alluvium)));
    close("class soft clay", "gt_class_soft_clay", index(part_1::ground_type_table_3_1(&part_1::GroundInputs { v_s30_m_s: 90.0, soft_clay_thickness_m: 12.0, soft_clay_pi: 50.0, ..Default::default() })));
    close("class liquefiable", "gt_class_liquefiable", index(part_1::ground_type_table_3_1(&part_1::GroundInputs { v_s30_m_s: 250.0, liquefiable_or_sensitive: true, ..Default::default() })));
    assert_eq!(part_1::ground_type_table_3_1(&part_1::GroundInputs { soft_clay_thickness_m: 8.0, soft_clay_pi: 50.0, v_s30_m_s: 150.0, ..Default::default() }), Some(part_1::GroundType::D));
    assert_eq!(part_1::ground_type_table_3_1(&part_1::GroundInputs::default()), None);
    assert_eq!(part_1::GroundType::S1.spectrum_letter(), None);
    assert_eq!(part_1::GroundType::E.spectrum_letter(), Some('E'));
    close("slenderness", "slenderness_util_30_10", part_1::plan_slenderness_utilization(30.0, 10.0));
    close("recess", "envelope_util_0_06", part_1::plan_envelope_utilization(0.06));
    close("set-back", "setback_util_0_3", part_1::setback_utilization(0.3));
    close("strong column", "strong_column_ratio", part_1::strong_column_ratio(1.0e6, 6.0e5));
    let walls = [(6.0, 0.3, 0.0, "s1"), (4.0, 0.3, 0.0, "s1"), (5.0, 0.3, std::f64::consts::FRAC_PI_2, "s1"), (3.0, 0.3, std::f64::consts::FRAC_PI_2, ""), (2.0, 0.25, 0.3, "s2")].map(|(length_m, thickness_m, direction_rad, storey_id)| part_1::MasonryWall { length_m, thickness_m, direction_rad, storey_id: storey_id.into() });
    for (key, along_y, storey) in [("mw_x_1", false, "s1"), ("mw_y_1", true, "s1"), ("mw_x_2", false, "s2"), ("mw_y_2", true, "s2")] {
        close(key, key, part_1::masonry_wall_density(&walls, 80.0, along_y, storey));
    }
    close("mw governing 1", "mw_governing_1", part_1::masonry_governing_density(&walls, 80.0, &["s1"]).expect("walls").0);
    close("mw governing 2", "mw_governing_2", part_1::masonry_governing_density(&walls, 80.0, &["s1", "s2"]).expect("walls").0);
    assert_eq!(part_1::masonry_governing_density(&walls, 80.0, &["s1", "s2"]).map(|g| (g.1, g.2)), Some((false, "s2".to_owned())));
    assert_eq!(part_1::masonry_governing_density(&[], 80.0, &["s1", "s2"]), None);
    let dangling = [part_1::MasonryWall { length_m: 9.0, thickness_m: 0.3, direction_rad: 0.0, storey_id: "missing".into() }];
    assert_eq!(part_1::masonry_governing_density(&dangling, 80.0, &["s1", "s2"]).map(|g| g.0), Some(0.0), "a wall naming no storey row counts in no storey");
}

#[semio_framework_async_macros::async_test]
async fn ground_class_follows_table_3_1_with_the_lower_class_on_a_boundary() {
    for (v, class) in [(900.0, 'A'), (800.0, 'B'), (500.0, 'B'), (360.0, 'C'), (200.0, 'C'), (180.0, 'D'), (100.0, 'D')] {
        assert_eq!(part_1::ground_class_from_vs30(v), Some(class), "{v}");
    }
    assert_eq!(part_1::ground_class_from_vs30(0.0), None);
}

fn holds(status: CheckStatus) -> bool {
    matches!(status, CheckStatus::Pass | CheckStatus::UnverifiedBasis)
}

fn details_report(edit: impl FnOnce(&mut En1998Snapshot)) -> CheckReport {
    let mut snap = En1998Snapshot::compliant_de_office();
    edit(&mut snap);
    inferences::evaluate(&snap)
}

fn status_of(report: &CheckReport, suffix: &str) -> CheckStatus {
    report.checks.iter().find(|c| c.id.ends_with(suffix)).unwrap_or_else(|| panic!("no check {suffix}")).status
}

#[semio_framework_async_macros::async_test]
async fn disputed_soil_factors_are_named_with_both_values_in_both_languages() {
    let tails = [".baseShear", "en1998.2.br-1.totalShear", "en1998.4.tk-1.shear", "en1998.5.fd-1.sliding", "en1998.6.tw-1.overturning"];
    let report = |combo| {
        let mut document = En1998Snapshot::compliant_de_multipart();
        document.site.de_ground_combo = combo;
        inferences::evaluate(&document)
    };
    let explanations = |report: &CheckReport| tails.map(|tail| report.checks.iter().find(|c| c.id.ends_with(tail)).unwrap_or_else(|| panic!("no check {tail}")).explanation.clone());
    for (combo, id, used, named) in [(DeGroundCombo::BT, "ndp.en1998.na4.bt.s", "1.25", "1.00"), (DeGroundCombo::CT, "ndp.en1998.na4.ct.s", "1.50", "1.25")] {
        let report = report(combo);
        for copy in explanations(&report) {
            assert!(copy.en.contains(&format!("S = {used}")) && copy.en.contains(&format!("S = {named}")), "{}", copy.en);
            assert!(copy.de.contains(&format!("S = {}", used.replace('.', ","))) && copy.de.contains(&format!("S = {}", named.replace('.', ","))), "{}", copy.de);
        }
        let check = report.checks.iter().find(|c| c.id.ends_with(".baseShear")).expect("base shear check");
        assert!(check.ndps().iter().any(|cited| cited == id), "{id}");
    }
    for copy in explanations(&report(DeGroundCombo::BR)) {
        assert!(!copy.en.contains("disputed") && !copy.de.contains("strittig"), "{}", copy.en);
    }
}

#[semio_framework_async_macros::async_test]
async fn geometry_derived_regularity_fails_a_false_claim_with_a_remedy() {
    let fine = details_report(|_| {});
    assert_eq!(status_of(&fine, ".plan.slenderness"), CheckStatus::UnverifiedBasis, "the slenderness limit is an unverified registry value");
    assert_eq!(status_of(&fine, ".regularity.derived"), CheckStatus::UnverifiedBasis, "the envelope limit is an unverified registry value");
    let bad = details_report(|d| { d.buildings[0].setback_ratio = 0.3; d.buildings[0].plan_envelope_gap_ratio = 0.06; });
    assert_eq!(status_of(&bad, ".elevation.setback"), CheckStatus::Fail);
    assert_eq!(status_of(&bad, ".plan.envelope"), CheckStatus::Fail);
    let claim = bad.checks.iter().find(|c| c.id.ends_with(".regularity.derived")).expect("claim check");
    assert_eq!(claim.status, CheckStatus::Fail);
    assert!(!claim.remedies.is_empty());
}

#[semio_framework_async_macros::async_test]
async fn non_structural_element_and_capacity_design_checks_have_remedies() {
    let ok = details_report(|d| { let b = &mut d.buildings[0]; b.nonstructural_weight_n = 1000.0; b.nonstructural_height_m = 8.0; b.nonstructural_period_s = 0.2; b.nonstructural_resistance_n = 5000.0; b.column_moment_sum_nm = 1.0e6; b.beam_moment_sum_nm = 6.0e5; });
    assert_eq!(status_of(&ok, ".nonstructural.force"), CheckStatus::UnverifiedBasis, "γ_I and S are unverified registry values");
    assert_eq!(status_of(&ok, ".capacityDesign.nodes"), CheckStatus::Pass);
    let bad = details_report(|d| { let b = &mut d.buildings[0]; b.nonstructural_weight_n = 1.0e6; b.nonstructural_height_m = 12.0; b.nonstructural_resistance_n = 1.0; b.column_moment_sum_nm = 5.0e5; b.beam_moment_sum_nm = 6.0e5; });
    for suffix in [".nonstructural.force", ".capacityDesign.nodes"] {
        let check = bad.checks.iter().find(|c| c.id.ends_with(suffix)).expect(suffix);
        assert_eq!(check.status, CheckStatus::Fail, "{suffix}");
        assert!(!check.remedies.is_empty(), "{suffix}");
    }
}

#[semio_framework_async_macros::async_test]
async fn the_site_inputs_drive_the_ground_type_and_the_spectrum_letter_with_the_unverified_basis_reported() {
    let by_spt = details_report(|d| { d.site.v_s30_m_s = 0.0; d.site.n_spt = 30.0; d.site.de_ground_combo = semio_s_artifact_norm_en1998_model::DeGroundCombo::CR; });
    assert_eq!(status_of(&by_spt, "site.groundClass"), CheckStatus::UnverifiedBasis);
    assert!(find(&by_spt, "site.groundClass").explanation.en.contains("ground type C"));
    let liquefiable = details_report(|d| { d.site.v_s30_m_s = 500.0; d.site.liquefiable_layer = true; });
    assert!(find(&liquefiable, "site.groundClass").explanation.en.contains("ground type S2"));
    let mut site = En1998Snapshot::compliant_de_office().site;
    site.en_ground_type = semio_s_artifact_norm_en1998_model::EnGroundType::B;
    assert_eq!(part_1::spectrum_ground_letter(&site), 'B');
    site.v_s30_m_s = 150.0;
    assert_eq!(part_1::spectrum_ground_letter(&site), 'D', "the derived type replaces the declared letter");
    site.liquefiable_layer = true;
    assert_eq!(part_1::spectrum_ground_letter(&site), 'B', "S2 has no spectrum letter and falls back to the declared one");
    site.liquefiable_layer = false;
    site.soft_clay_thickness_m = 12.0;
    site.soft_clay_pi = 50.0;
    assert_eq!(part_1::ground_type_table_3_1(&part_1::ground_inputs_of_site(&site, 150.0)), Some(part_1::GroundType::S1));
    assert!(part_1::GROUND_NDP_IDS.iter().all(|id| !semio_s_plugin_norm_compliance::ndp_is_verified(id)));
}

#[semio_framework_async_macros::async_test]
async fn the_spectrum_ground_follows_the_foundation_layers_before_the_site_input() {
    let mut snap = En1998Snapshot::compliant_de_multipart();
    snap.annex = semio_s_plugin_norm_compliance::AnnexChoice::En;
    snap.site.en_ground_type = semio_s_artifact_norm_en1998_model::EnGroundType::B;
    snap.site.v_s30_m_s = 500.0;
    snap.soil_layers.clear();
    assert_eq!(part_1::effective_v_s30(&snap), (500.0, part_1::GroundSource::Site));
    assert_eq!(part_1::spectrum_ground_letter_of(&snap), 'B');
    let foundation = snap.foundations[0].id.clone();
    let layer = |id: &str, thickness_m: f64, v_s: f64| semio_s_artifact_norm_en1998_model::En1998SoilLayer { id: id.into(), foundation_id: foundation.clone(), thickness_m, unit_weight_n_m3: 18000.0, shear_wave_velocity_m_s: v_s, n1_60: 0.0, fines_percent: 0.0 };
    snap.soil_layers = vec![layer("sl-1", 30.0, 150.0)];
    let (v, source) = part_1::effective_v_s30(&snap);
    assert!((v - 150.0).abs() < 1e-9 && source == part_1::GroundSource::FoundationLayers { foundation_id: foundation.clone() });
    assert_eq!(part_1::spectrum_ground_letter_of(&snap), 'D', "the layers replace the site value");
    snap.site.liquefiable_layer = true;
    assert_eq!(part_1::spectrum_ground_letter_of(&snap), 'B', "S2 keeps the special study and the declared letter");
}

#[semio_framework_async_macros::async_test]
async fn simple_masonry_measures_the_wall_rows_per_direction_and_reports_the_unverified_limit() {
    let wall = |d: &En1998Snapshot, id: &str, length: f64, direction: f64| {
        let mut m = d.buildings[0].members[0].clone();
        (m.id, m.material, m.role) = (id.into(), semio_s_artifact_norm_en1998_model::StructuralMaterial::Masonry, semio_s_artifact_norm_en1998_model::MemberKind::Wall);
        (m.wall_length_m, m.wall_thickness_m, m.wall_direction_rad, m.wall_storey_id) = (length, 0.3, direction, String::new());
        m
    };
    let rows = |d: &mut En1998Snapshot, y_length: f64| {
        d.buildings[0].claims_simple_masonry = true;
        let long = 0.2 * d.buildings[0].plan_width_m * d.buildings[0].plan_length_m / 0.3;
        let (x, y) = (wall(d, "w-x", long, 0.0), wall(d, "w-y", y_length, std::f64::consts::FRAC_PI_2));
        d.buildings[0].members.extend([x, y]);
    };
    let strong = details_report(|d| rows(d, 1.0e6));
    let ok = find(&strong, ".masonry.simple");
    assert_eq!(ok.status, CheckStatus::UnverifiedBasis, "the wall-ratio limits are unverified registry rows");
    assert!(ok.explanation.en.contains("governing direction"), "{}", ok.explanation.en);
    let weak = details_report(|d| rows(d, 1.0));
    let bad = find(&weak, ".masonry.simple");
    assert_eq!(bad.status, CheckStatus::Fail);
    assert!(bad.explanation.en.contains("governing direction y"), "{}", bad.explanation.en);
    assert!(bad.remedies.iter().any(|r| r.target.path.ends_with("members[id=w-y].wallLengthM")));
}

#[semio_framework_async_macros::async_test]
async fn a_wall_storey_id_must_name_a_storey_row_of_the_building_and_empty_means_every_storey() {
    let fine = details_report(|d| d.buildings[0].members[0].wall_storey_id = d.buildings[0].storeys[1].id.clone());
    assert!(!fine.checks.iter().any(|c| c.id.contains("integrity.reference") && c.id.ends_with("wallStoreyId")));
    let every = details_report(|d| d.buildings[0].members[0].wall_storey_id = String::new());
    assert!(!every.checks.iter().any(|c| c.id.contains("integrity.reference") && c.id.ends_with("wallStoreyId")));
    let dangling = details_report(|d| d.buildings[0].members[0].wall_storey_id = "s9".into());
    let check = dangling.checks.iter().find(|c| c.id.contains("integrity.reference") && c.id.ends_with("wallStoreyId")).expect("dangling reference");
    assert_eq!(check.status, CheckStatus::Fail);
    assert!(check.subject.path.contains("members[id=col-c1].wallStoreyId"), "{}", check.subject.path);
    assert!(!check.remedies.is_empty());
}

#[semio_framework_async_macros::async_test]
async fn v_s30_ground_class_and_joint_gap_checks_report_mismatches() {
    let ok = details_report(|d| d.site.v_s30_m_s = 500.0);
    assert_eq!(status_of(&ok, "site.groundClass"), CheckStatus::UnverifiedBasis, "the Table 3.1 thresholds are unverified registry rows");
    let bad = details_report(|d| d.site.v_s30_m_s = 150.0);
    assert_eq!(status_of(&bad, "site.groundClass"), CheckStatus::Fail);
    let mut two = En1998Snapshot::compliant_de_office();
    let mut second = two.buildings[0].clone();
    second.id = "bldg-annex".into();
    two.buildings.push(second);
    two.buildings[0].joint_gap_m = 0.001;
    let report = inferences::evaluate(&two);
    assert_eq!(status_of(&report, ".joint.gap"), CheckStatus::Fail);
}

#[semio_framework_async_macros::async_test]
async fn zero_resistance_with_demand_fails_instead_of_passing() {
    let mut snap = En1998Snapshot::compliant_de_office();
    for b in &mut snap.buildings {
        for sys in &mut b.systems {
            sys.base_shear_resistance_n = 0.0;
        }
    }
    let report = inferences::evaluate(&snap);
    assert!(report.checks.iter().any(|c| c.id.ends_with(".baseShear") && c.status == CheckStatus::Fail));
}

#[semio_framework_async_macros::async_test]
async fn member_and_masonry_check_ids_are_unique() {
    let snap = En1998Snapshot::compliant_de_multipart();
    let report = inferences::evaluate(&snap);
    let mut seen = std::collections::BTreeSet::new();
    for c in &report.checks {
        assert!(seen.insert(c.id.clone()), "duplicate check id {}", c.id);
    }
}

#[semio_framework_async_macros::async_test]
async fn drift_limit_multiplies_nu_on_the_demand_side() {
    assert!((part_1::drift_utilization(0.012, 0.5, 0.0075, 3.5) - 0.012 * 0.5 / (0.0075 * 3.5)).abs() < 1e-12);
    assert!(part_1::drift_utilization(0.001, 0.5, 0.0, 3.5).is_infinite());
    assert!((part_1::torsion_amplification(part_1::TORSION_FACTOR, 5.0, 10.0) - 1.3).abs() < 1e-12);
    assert!(part_1::soft_storey_utilization(1.0e6, 2.0e6) > 1.0);
    assert!(part_1::soft_storey_utilization(2.0e6, 1.0e6) < 1.0);
    assert_eq!((part_1::soft_storey_utilization(0.0, 1.0e6), part_1::soft_storey_utilization(1.0e6, 0.0)), (0.0, 0.0));
}

/// 📐 A missing storey stiffness leaves the plan regularity open and names storey and field; an eccentricity too large for every stiffness ratio still fails.
#[semio_framework_async_macros::async_test]
async fn a_missing_storey_stiffness_opens_the_plan_regularity_but_hides_no_proven_eccentricity() {
    let floor = part_1::plan_eccentricity_floor(3.0, 4.0, 12.0, 20.0);
    let of_ratio = |ratio: f64| {
        let (_, _, rx, ry, _) = part_1::plan_regularity_metrics(3.0, 4.0, 0.0, 0.0, ratio * 1.0e8, 1.0e8, 12.0, 20.0);
        part_1::plan_eccentricity_utilization(3.0, 4.0, rx, ry)
    };
    let least = (1..=4000).map(|step| of_ratio(f64::from(step) * 1.0e-3)).fold(f64::INFINITY, f64::min);
    assert!((least - floor).abs() < 1.0e-3 && least >= floor - 1.0e-12, "{least} {floor}");
    assert!((of_ratio(0.5625) - floor).abs() < 1.0e-9, "{floor}");
    assert_eq!(part_1::plan_eccentricity_floor(3.0, 0.0, 12.0, 20.0), 0.0);
    let mut snap = En1998Snapshot::compliant_de_multipart();
    let (building, storey) = (snap.buildings[0].id.clone(), snap.buildings[0].storeys[0].id.clone());
    let path = format!("buildings[id={building}].storeys[id={storey}].");
    let check = |snap: &En1998Snapshot| inferences::evaluate(snap).checks.into_iter().find(|c| c.id == format!("en1998.1.{building}.storey.{storey}.planRegularity")).expect("plan regularity");
    for field in ["stiffnessX", "stiffnessY"] {
        let mut gap = snap.clone();
        let row = &mut gap.buildings[0].storeys[0];
        *(if field == "stiffnessX" { &mut row.stiffness_x } else { &mut row.stiffness_y }) = 0.0;
        let open = check(&gap);
        assert_eq!((open.status, open.utilization), (CheckStatus::UnverifiedBasis, 0.0), "{field}");
        assert_eq!(open.remedies.iter().map(|r| r.target.path.clone()).collect::<Vec<_>>(), vec![format!("{path}{field}")]);
    }
    let (width, length) = (snap.buildings[0].plan_width_m, snap.buildings[0].plan_length_m);
    let row = &mut snap.buildings[0].storeys[0];
    row.stiffness_x = 0.0;
    (row.centre_of_stiffness_x_m, row.centre_of_stiffness_y_m) = (row.centre_of_mass_x_m + 0.5 * width, row.centre_of_mass_y_m + 0.5 * length);
    let eccentric = check(&snap);
    assert_eq!(eccentric.status, CheckStatus::Fail);
    assert!((eccentric.utilization - 1.0 / (0.30 * 2.0_f64.sqrt())).abs() < 1.0e-9, "{}", eccentric.utilization);
    assert!(!eccentric.remedies.is_empty());
}

/// 🏚️ A missing storey stiffness leaves the elevation regularity open and names storey and field; a soft storey proven in the other direction still fails.
#[semio_framework_async_macros::async_test]
async fn a_missing_storey_stiffness_opens_the_elevation_regularity_but_hides_no_proven_soft_storey() {
    let mut snap = En1998Snapshot::compliant_de_office();
    for storey in &mut snap.buildings[0].storeys {
        (storey.stiffness_x, storey.stiffness_y) = (2.0e8, 2.0e8);
    }
    let (building, lower, upper) = (snap.buildings[0].id.clone(), snap.buildings[0].storeys[0].id.clone(), snap.buildings[0].storeys[1].id.clone());
    let check = |snap: &En1998Snapshot| inferences::evaluate(snap).checks.into_iter().find(|c| c.id == format!("en1998.1.{building}.elevationRegularity.{lower}-{upper}")).expect("elevation regularity");
    assert_ne!(check(&snap).status, CheckStatus::Fail);
    assert!(check(&snap).utilization > 0.0);
    for (index, storey) in [&lower, &upper].into_iter().enumerate() {
        let mut gap = snap.clone();
        gap.buildings[0].storeys[index].stiffness_x = 0.0;
        let open = check(&gap);
        assert_eq!((open.status, open.utilization), (CheckStatus::UnverifiedBasis, 0.0), "{storey}");
        assert!(open.explanation.en.contains(&format!("stiffness in x of storey {storey}")), "{}", open.explanation.en);
        assert_eq!(open.remedies.iter().map(|r| r.target.path.clone()).collect::<Vec<_>>(), vec![format!("buildings[id={building}].storeys[id={storey}].stiffnessX")]);
    }
    snap.buildings[0].storeys[0].stiffness_x = 0.0;
    snap.buildings[0].storeys[0].stiffness_y = 1.0e8;
    let soft = check(&snap);
    assert_eq!(soft.status, CheckStatus::Fail);
    assert!((soft.utilization - 1.4).abs() < 1.0e-9, "{}", soft.utilization);
}

#[semio_framework_async_macros::async_test]
async fn torsion_le_is_the_plan_side_perpendicular_to_the_action() {
    let mut snap = En1998Snapshot::compliant_de_office();
    for b in &mut snap.buildings {
        b.plan_width_m = 30.0;
        b.plan_length_m = 10.0;
        for st in &mut b.storeys {
            st.centre_of_mass_x_m = 0.0;
            st.centre_of_stiffness_x_m = 0.0;
            st.centre_of_mass_y_m = 0.0;
            st.centre_of_stiffness_y_m = 0.0;
        }
        if !b.systems.iter().any(|sys| sys.id == "sys-y") {
            let mut y = b.systems[0].clone();
            y.id = "sys-y".into();
            b.systems.push(y);
        }
        for sys in &mut b.systems {
            sys.direction = if sys.id == "sys-y" { semio_s_artifact_norm_en1998_model::AnalysisDirection::Y } else { semio_s_artifact_norm_en1998_model::AnalysisDirection::X };
        }
    }
    let report = inferences::evaluate(&snap);
    let explanation = |suffix: &str| report.checks.iter().find(|c| c.id.ends_with(suffix)).unwrap_or_else(|| panic!("missing {suffix}")).explanation.en.clone();
    assert!(explanation(".sys-x.torsion").contains("L_e=10.0"), "{}", explanation(".sys-x.torsion"));
    assert!(explanation(".sys-y.torsion").contains("L_e=30.0"), "{}", explanation(".sys-y.torsion"));
    for id in [".sys-x.torsion", ".sys-y.torsion"] {
        let row = find(&report, id);
        assert!((row.computed.value - 1.3).abs() < 1e-12, "δ at the edge of a symmetric plan is 1 + 0.6·0.5, without e_ai");
        assert_eq!((row.status, row.utilization, row.limit.value, row.rated_utilisation()), (CheckStatus::Info, 0.0, 0.0, None), "δ is shown, not checked");
        assert!(row.explanation.en.contains("storey by storey") && row.explanation.de.contains("je Geschoss"), "{}", row.explanation.en);
    }
    for building in &mut snap.buildings {
        building.accidental_eccentricity_ratio = 0.1;
    }
    let larger = inferences::evaluate(&snap);
    for check in larger.checks.iter().filter(|check| check.id.contains(".storeyForces.")) {
        assert_eq!(check.status, CheckStatus::UnverifiedBasis, "{}: δ covers 0.05·L only", check.id);
    }
}

#[semio_framework_async_macros::async_test]
async fn a_symmetric_plan_names_both_torsion_factors_and_stays_open_and_an_offset_takes_the_larger() {
    let mut snap = En1998Snapshot::compliant_de_office();
    snap.buildings.truncate(1);
    for storey in &mut snap.buildings[0].storeys {
        (storey.centre_of_stiffness_x_m, storey.centre_of_stiffness_y_m) = (storey.centre_of_mass_x_m, storey.centre_of_mass_y_m);
    }
    let id = format!(".{}.storeyForces.{}", snap.buildings[0].systems[0].id, snap.buildings[0].storeys[0].id);
    let base = find(&inferences::evaluate(&snap), &id).computed.value;
    let mut judged = |resistance: f64| {
        snap.buildings[0].storeys[0].shear_resistance_n = resistance;
        find(&inferences::evaluate(&snap), &id).clone()
    };
    let between = judged(base * 1.1);
    assert_eq!(between.status, CheckStatus::UnverifiedBasis, "passes with 0.6 only");
    assert!((between.utilization - 1.0 / 1.1).abs() < 1e-9, "{}", between.utilization);
    let utilisation = format!("{:.3}", 1.6 / 1.3 / 1.1);
    for (text, factor, utilisation) in [(&between.explanation.en, "1.600", utilisation.clone()), (&between.explanation.de, "1,600", utilisation.replace('.', ","))] {
        assert!(text.contains("4.3.3.2.4(2)") && text.contains(factor) && text.contains(&utilisation), "{text}");
    }
    assert_eq!(judged(base * 2.0).status, CheckStatus::UnverifiedBasis, "passes with both factors");
    assert_eq!(judged(base * 0.9).status, CheckStatus::Fail, "fails with 0.6");
    snap.buildings[0].storeys[0].shear_resistance_n = base * 2.0;
    snap.buildings[0].storeys[0].centre_of_stiffness_x_m += 1e-3;
    let shifted = find(&inferences::evaluate(&snap), &id).computed.value;
    assert!((shifted / base - 1.6 / 1.3).abs() < 1e-3, "the edge of a plan with an offset takes 1.2: {shifted} {base}");
}

#[semio_framework_async_macros::async_test]
async fn centres_farther_apart_than_half_the_plan_are_an_input_error() {
    let mut snap = En1998Snapshot::compliant_de_office();
    let (width, building, storey) = (snap.buildings[0].plan_width_m, snap.buildings[0].id.clone(), snap.buildings[0].storeys[0].id.clone());
    let id = format!("en1998.integrity.centre.buildings[id={building}].storeys[id={storey}].centreOfMassXM");
    for (share, reported) in [(0.0, false), (0.5, false), (0.51, true), (-0.51, true)] {
        let row = &mut snap.buildings[0].storeys[0];
        row.centre_of_stiffness_x_m = row.centre_of_mass_x_m + share * width;
        let report = inferences::evaluate(&snap);
        let found: Vec<_> = report.checks.iter().filter(|c| c.id.starts_with("en1998.integrity.centre.")).collect();
        assert_eq!(found.iter().map(|c| c.id.as_str()).collect::<Vec<_>>(), if reported { vec![id.as_str()] } else { vec![] }, "{share}");
        assert!(found.iter().all(|c| c.status == CheckStatus::Fail && !c.remedies.is_empty()));
    }
}

#[semio_framework_async_macros::async_test]
async fn review_regressions_match_the_python_oracle() {
    let script = family_any_dir().join("🔮️oracles/⚖️compliance/🐍️.py");
    let output = semio_s_plugin_norm_compliance::python_oracle::command().arg(&script).arg("--formulas").output().expect("oracle formulas");
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    let py: serde_json::Value = serde_json::from_slice(&output.stdout).expect("json");
    let close = |key: &str, rust: f64| {
        let expected = py.get(key).and_then(|v| v.as_f64()).unwrap_or_else(|| panic!("oracle key {key} missing"));
        assert!((expected - rust).abs() <= 1e-9 + 1e-6 * expected.abs(), "{key}: oracle={expected} rust={rust}");
    };
    let t = part_1::rayleigh_period_shear_building(&[4.0e5; 4], &[1.2e9; 4]).expect("rayleigh");
    close("rayleigh_4_storeys", t);
    let exact = py.get("exact_t1_4_storeys").and_then(|v| v.as_f64()).expect("exact t1");
    assert!(t <= exact * (1.0 + 1e-12) && t >= exact * 0.95, "the Rayleigh frequency bounds the exact one from above, so its period lies just below T1: rayleigh={t} exact={exact}");
    assert!((t - 1.74).abs() > 0.3, "the Rayleigh period must follow the stiffness, got {t}");
    assert!(part_1::rayleigh_period_shear_building(&[4.0e5; 4], &[0.0; 4]).is_none());
    close("psi_e_retail_storey", part_1::psi_e(semio_s_artifact_norm_en1998_model::ImposedCategory::D, false, true));
    close("psi_e_office_storey", part_1::psi_e(semio_s_artifact_norm_en1998_model::ImposedCategory::B, false, true));
    close("kae_kh_0_2", active_coefficient(&Interface::vertical(30.0, 0.0), 0.2_f64.atan()).expect("limit equilibrium"));
    let wall = |permeable: bool| thrust(Side::Active, &Interface::vertical(32.0, 0.0), 18000.0, 4.0, Water { height_m: 3.0, saturated_unit_weight: 20000.0, permeable }, Acceleration { kh: 0.2, kv: 0.0 }).expect("wall thrust");
    close("wall_thrust_permeable", wall(true).total());
    close("wall_thrust_low_permeability", wall(false).total());
    close("westergaard_thrust", wall(true).water_dynamic);
    close("sliding_friction_n", part_5::sliding_friction_resistance_n(2.0e7, 40000.0 * 200.0, 25.0, 1.0));
    close("sd_below_tb_q39", part_1::design_spectrum_at(0.6, 1.0, 1.25, 0.05, 0.25, 2.0, 3.9, 0.02));
    close("sd_floor_gamma_1_4", part_1::design_spectrum_at(0.6, 1.4, 1.25, 0.05, 0.25, 2.0, 3.0, 3.0));
    assert!(active_coefficient(&Interface::vertical(30.0, 0.0), 0.7_f64.atan()).is_none());
    assert_eq!(part_3::design_capacity_n(1.0e6, 1.2, 0.0), 0.0);
    assert!(part_1::drift_sensitivity(1.0e6, 0.01, 0.0, 3.0).is_infinite());
    assert!(part_1::p_delta_amplification(0.35).is_none());
}

#[semio_framework_async_macros::async_test]
async fn cancelled_evaluation_never_complies() {
    let snap = En1998Snapshot::compliant_de_office();
    let report = inferences::check_full_seismic_scoped(&snap, semio_s_plugin_norm_compliance::incremental_evaluation::Scope::All, &mut |_| false);
    assert!(!report.complies());
    assert!(report.checks.iter().any(|c| c.id == "en1998.cancelled" && c.status == CheckStatus::Fail));
}

/// 🔮️ EN 1998 third-party oracle cases: the shared harness recomputes every blessed case in `🧪️tests/🧫️fixtures/🔮️oracle-cases` with the registered libraries and independent formulations and fails on any mismatch beyond the tolerance profile or between references.
#[test]
fn third_party_libraries_reproduce_the_blessed_oracle_cases() {
    let verified = semio_s_plugin_norm_compliance::python_oracle::verify_cases_above(env!("CARGO_MANIFEST_DIR"));
    assert!(verified >= 10, "expected at least 10 verified oracle cases, got {verified}");
}

#[semio_framework_async_macros::async_test]
async fn liquefaction_stress_ratio_matches_groundhog_cyclicstressratio_youd() {
    let sigma_v = 18000.0 * 6.0;
    let csr = part_5::liquefaction_csr(0.75, sigma_v, sigma_v - 9810.0 * 4.0, 6.0);
    assert!((csr - 0.0744710360728181).abs() < 1e-9, "{csr}");
    assert!((part_5::liquefaction_msf(6.5) - 1.4419221291650135).abs() < 1e-9);
    assert!((part_5::liquefaction_rd(6.0) - 0.9541).abs() < 1e-12);
}

#[semio_framework_async_macros::async_test]
async fn part_detail_checks_report_failures_with_remedies_and_unverified_warnings() {
    let mut snap = En1998Snapshot::compliant_de_office();
    snap.towers.push(semio_s_artifact_norm_en1998_model::En1998Tower { id: "tw-x".into(), height_m: 45.0, m_rd_nm: 1.0e12, is_chimney: false, q_nominal: 2.5, permanent_gk_n: 5.0e6, correlated_occupancy: true, variables: Vec::new(), ei_nm2: 2.0e10, base_rotational_stiffness_nm: 0.0 });
    snap.assessments.push(semio_s_artifact_norm_en1998_model::En1998Assessment { id: "as-x".into(), knowledge_level: semio_s_artifact_norm_en1998_model::KnowledgeLevel::Kl2, limit_state: semio_s_artifact_norm_en1998_model::LimitState::Nc, supported_building_id: "bldg-office".into(), r_k_n: 1.0e9, gamma_el: 1.0, chord_rotation_demand_rad: 0.05, chord_rotation_yield_rad: 0.005, chord_rotation_ultimate_rad: 0.02, section_depth_m: 0.0, section_width_m: 0.0, effective_depth_m: 0.0, shear_span_m: 0.0, axial_force_n: 0.0, tension_steel_area_m2: 0.0, compression_steel_area_m2: 0.0, bar_diameter_mm: 0.0, steel_yield_mpa: 0.0, concrete_strength_mpa: 0.0, stirrup_leg_area_m2: 0.0, stirrup_spacing_m: 0.0, stirrup_yield_mpa: 0.0, core_width_m: 0.0, core_depth_m: 0.0, restrained_bar_count: 0.0, restrained_bar_spacing_m: 0.0, diagonal_reinforcement_ratio: 0.0, shear_cracking_before_yield: 0.0, shear_force_demand_n: 0.0, intermediate_steel_area_m2: 0.0, analysis_method: semio_s_artifact_norm_en1998_model::AnalysisMethodChoice::Derived, retrofit_chord_rotation_yield_rad: 0.0, retrofit_chord_rotation_ultimate_rad: 0.0, retrofit_capacity_source: String::new() });
    snap.foundations.push(semio_s_artifact_norm_en1998_model::En1998Foundation { id: "fd-x".into(), supported_building_id: "bldg-office".into(), area_m2: 100.0, p_rd_pa: 1.0e9, passive_resistance_n: 1.0e9, k_foundation: 1.0e9, k_soil: 1.0e8, liq_n1_60: 3.0, liq_fines_percent: 10.0, liq_depth_m: 6.0, liq_water_depth_m: 2.0, liq_unit_weight_n_m3: 18000.0, liq_magnitude: 7.0, liq_layer_thickness_m: 0.0, footing_width_m: 0.0, bearing_axial_n: 0.0, pile_axial_load_n: 0.0, bearing_shear_n: 0.0, bearing_moment_nm: 0.0, bearing_n_max_n: 0.0, soil_friction_angle_deg: 0.0, pile_diameter_m: 0.0, pile_length_m: 0.0, pile_modulus_pa: 0.0, pile_subgrade_modulus_n_m3: 0.0, pile_head_shear_n: 0.0, pile_head_fixed: 0.0, pile_interface_depth_m: 0.0, pile_upper_vs_m_s: 0.0, pile_lower_vs_m_s: 0.0, pile_moment_rd_nm: 0.0, base_friction_angle_deg: 0.0, base_pore_pressure_pa: 0.0 });
    snap.bridges.push(semio_s_artifact_norm_en1998_model::En1998Bridge { id: "br-x".into(), period_ratio: 3.0, fundamental_period_s: 1.0, v_rd_n: 1.0e9, bearing_d_rd_m: 1.0, permanent_gk_n: 1.0e6, variables: Vec::new(), pier_height_m: 8.0, pier_moment_rd_nm: 4.0e6, pier_shear_rd_n: 1.0e5, deck_length_m: 0.0, deck_ei_nm2: 0.0, importance_class: 2.0, vertical_period_s: 0.0, pier_cracked_inertia_ratio: 1.0, bearing_offset_displacement_m: 0.0 });
    let members = &mut snap.buildings[0].members;
    members[0].fastener_diameter_mm = 16.0;
    members[0].timber_thickness_mm = 100.0;
    members[1].wall_thickness_m = 0.2;
    members[1].wall_effective_height_m = 3.6;
    let report = inferences::evaluate(&snap);
    for suffix in [".period", ".chordRotation", ".liquefaction", ".pier.shear", ".timberConnection", ".masonryWall"] {
        let check = report.checks.iter().find(|c| c.id.ends_with(suffix)).unwrap_or_else(|| panic!("no check {suffix}"));
        if suffix != ".period" {
            assert_eq!(check.status, CheckStatus::Fail, "{suffix}");
            assert!(!check.remedies.is_empty(), "{suffix}");
        }
    }
    let liquefaction = report.checks.iter().find(|c| c.id.ends_with(".liquefaction")).expect("liquefaction check");
    for cited in ["ndp.en1998.en5.liquefaction.annex-b.procedure", "ndp.en1998.ref.liquefaction.youd-2001.resistance"] {
        assert!(liquefaction.ndps().iter().any(|id| id == cited), "{cited}");
    }
    assert!(!liquefaction.ndps().iter().any(|id| id == "ndp.en1998.ref.liquefaction.youd-2001.depth-reduction"));
    let pier = report.checks.iter().find(|c| c.id.ends_with(".pier.shear")).expect("pier check");
    assert!(pier.ndps().iter().any(|id| id == "ndp.en1998.en2.pier.gamma-0"));
}

pub(crate) fn oracle_values() -> serde_json::Value {
    let script = family_any_dir().join("🔮️oracles/⚖️compliance/🐍️.py");
    let output = semio_s_plugin_norm_compliance::python_oracle::command().arg(&script).arg("--formulas").output().expect("oracle formulas");
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    serde_json::from_slice(&output.stdout).expect("json")
}

#[semio_framework_async_macros::async_test]
async fn the_section_response_follows_its_strain_limits_and_leaves_the_registry_range_to_the_elastic_yield_curvature() {
    let k = part_3::AnnexA::from_registry(semio_s_plugin_norm_compliance::AnnexChoice::En);
    let member = part_3::RcMember { h: 0.5, b: 0.3, d: 0.45, l_v: 2.0, n: 300.0e3, a_s1: 1.8e-3, a_s2: 0.9e-3, a_si: 0.0, d_b: 0.02, f_y: 500.0, f_c: 30.0, a_sx: 1.57e-4, s_h: 0.1, f_yw: 500.0, b_0: 0.24, h_0: 0.44, restrained: 4.0, b_i: 0.12, rho_d: 0.0, shear_cracking: false };
    let response = member.section_response(&k).expect("response");
    assert!(response.kappa_u > response.kappa_y && response.m_u > response.m_y && response.m_y > 0.0, "{response:?}");
    let curve = member.moment_curvature(&k, 32);
    assert_eq!(curve.first(), Some(&(0.0, 0.0)));
    assert!((curve.last().expect("last").1 - response.m_u).abs() <= 1e-9 * response.m_u);
    let theta_y = part_3::chord_rotation_yield_of_curvature_rad(&member, &k, response.kappa_y);
    assert!((part_3::chord_rotation_yield_rad(&member, &k) - theta_y).abs() <= 1e-15);
    let strong = part_3::RcMember { f_c: k.max_concrete_mpa + 1.0, ..member };
    assert!(strong.section_response(&k).is_none() && strong.moment_curvature(&k, 8).is_empty());
    let elastic = part_3::chord_rotation_yield_of_curvature_rad(&strong, &k, part_3::yield_curvature_per_m(&strong, k.steel_modulus_mpa));
    assert!((part_3::chord_rotation_yield_rad(&strong, &k) - elastic).abs() <= 1e-15);
    let crushed = part_3::RcMember { n: 1.0e9, ..member };
    assert!(crushed.section_response(&k).is_none());
    assert!(part_3::beyond_linear_section(&crushed, &k) && !part_3::beyond_linear_section(&strong, &k) && !part_3::beyond_linear_section(&member, &k));
}

#[semio_framework_async_macros::async_test]
async fn annex_a_b_f_pile_n2_and_cantilever_formulas_match_the_independent_oracle() {
    let py = oracle_values();
    let close = |key: &str, rust: f64, relative: f64| {
        let expected = py.get(key).and_then(|v| v.as_f64()).unwrap_or_else(|| panic!("oracle key {key} missing"));
        assert!((expected - rust).abs() <= 1e-12 + relative * expected.abs(), "{key}: oracle={expected} rust={rust}");
    };
    let annex = semio_s_plugin_norm_compliance::AnnexChoice::En;
    let k = part_3::AnnexA::from_registry(annex);
    let member = part_3::RcMember { h: 0.5, b: 0.3, d: 0.45, l_v: 2.0, n: 300.0e3, a_s1: 1.8e-3, a_s2: 0.9e-3, a_si: 0.0, d_b: 0.02, f_y: 500.0, f_c: 30.0, a_sx: 1.57e-4, s_h: 0.1, f_yw: 500.0, b_0: 0.24, h_0: 0.44, restrained: 4.0, b_i: 0.12, rho_d: 0.0, shear_cracking: false };
    close("rc_xi_y", part_3::yield_neutral_axis_ratio(&member, k.steel_modulus_mpa), 1e-9);
    close("rc_phi_y", part_3::yield_curvature_per_m(&member, k.steel_modulus_mpa), 1e-9);
    close("rc_theta_y_elastic", part_3::chord_rotation_yield_of_curvature_rad(&member, &k, part_3::yield_curvature_per_m(&member, k.steel_modulus_mpa)), 1e-9);
    let section = member.section_response(&k).expect("section response");
    close("rc_section_phi_y", section.kappa_y, 3e-3);
    close("rc_section_m_y", section.m_y, 3e-3);
    close("rc_section_phi_u", section.kappa_u, 3e-3);
    close("rc_section_m_u", section.m_u, 3e-3);
    close("rc_theta_y", part_3::chord_rotation_yield_rad(&member, &k), 3e-3);
    close("rc_alpha", part_3::confinement_effectiveness(&member), 1e-12);
    close("rc_theta_um", part_3::chord_rotation_ultimate_rad(&member, 1.5, &k), 1e-9);
    close("rc_stress_ratio", part_3::concrete_stress_ratio_at_yield(&member, k.steel_modulus_mpa), 1e-9);

    let layer = part_5::LiquefactionLayer { n1_60: 12.0, fines_percent: 20.0, unit_weight_n_m3: 18000.0, water_depth_m: 2.0, magnitude: 6.5, a_g_s_ms2: 0.75, csr_factor: semio_s_plugin_norm_compliance::ndp_number("ndp.en1998.en5.liquefaction.annex-b.csr-factor", annex) };
    let (total, effective) = layer.stresses(6.0);
    close("liq_csr_annex_b", part_5::liquefaction_csr_annex_b(layer.csr_factor, 0.75, total, effective), 1e-9);
    close("liq_csr_youd", part_5::liquefaction_csr(0.75, total, effective, 6.0), 1e-9);
    close("liq_factor_annex_b", layer.factor_annex_b(6.0), 1e-9);
    close("liq_factor_youd_check", layer.factor_youd(6.0), 1e-9);

    let surface = part_5::AnnexF::from_registry(annex);
    let f_bar = part_5::AnnexF::soil_inertia(0.25 * 9.81, 35.0);
    let (n, v, m) = surface.normalise(0.3e6, 0.05e6, 0.08e6, 2.0, 1.0e6).expect("normalised loads");
    close("annexf_f_bar", f_bar, 1e-12);
    close("annexf_bound", surface.vertical_bound(f_bar), 1e-12);
    close("annexf_surface", surface.surface(n, v, m, f_bar), 1e-9);
    close("annexf_util", surface.utilisation(n, v, m, f_bar), 1e-9);
    close("annexf_v_limit", surface.horizontal_limit(n, f_bar), 1e-9);
    close("annexf_m_limit", surface.moment_limit(n, f_bar), 1e-9);

    let free = part_5::pile_inertial(30.0e9, 0.6, 40.0, 20.0e6, 100.0e3, false);
    let fixed = part_5::pile_inertial(30.0e9, 0.6, 40.0, 20.0e6, 100.0e3, true);
    close("pile_beta", free.beta, 1e-9);
    close("pile_free_mmax", free.max_moment_nm, 1e-4);
    close("pile_free_y0", free.head_deflection_m, 1e-4);
    close("pile_fixed_mmax", fixed.max_moment_nm, 1e-4);
    close("pile_fixed_y0", fixed.head_deflection_m, 1e-4);
    let tau = part_5::interface_shear_stress_pa(0.25 * 9.81, 18000.0, 6.0);
    let e_1 = part_5::soil_young_modulus_pa(18000.0, 100.0);
    close("pile_kinematic", part_5::pile_kinematic_moment_nm(&part_5::Nikolaou::from_registry(annex), tau, 0.6, 20.0, 30.0e9, e_1, 100.0, 300.0), 1e-9);

    let (masses, stiffness, resistance) = ([200.0e3, 200.0e3, 150.0e3], [80.0e6, 70.0e6, 60.0e6], [900.0e3, 650.0e3, 350.0e3]);
    let (periods, shapes) = part_1::shear_building_modes(&masses, &stiffness);
    let roof = *shapes[0].last().expect("roof");
    let shape: Vec<f64> = shapes[0].iter().map(|x| x / roof).collect();
    let (gamma, m_star) = part_1::n2_participation(&masses, &shape).expect("participation");
    let (d_y, v_y, _) = part_1::n2_pushover_yield(&masses, &stiffness, &resistance, &shape).expect("yield");
    let sdof = [(0.0, 0.0), (d_y / gamma, v_y / gamma), (1.0e3 * d_y / gamma, v_y / gamma)];
    let spectrum = |t: f64| part_1::elastic_response_spectrum(1.0, 1.2, 0.15, 0.5, 2.0, t);
    let (target, _) = part_1::n2_solve(&sdof, &spectrum, 0.5, m_star).expect("n2");
    close("n2_period_1", periods[0], 1e-7);
    close("n2_gamma", gamma, 1e-7);
    close("n2_m_star", m_star, 1e-7);
    close("n2_d_y", d_y, 1e-7);
    close("n2_v_y", v_y, 1e-7);
    close("n2_t_star", target.t_star, 1e-6);
    close("n2_q_u", target.q_u, 1e-6);
    close("n2_d_t_star", target.d_t_star, 1e-6);
    let (adrs_sd, adrs_sa) = part_1::n2_adrs_point(spectrum(target.t_star), target.t_star);
    close("adrs_sa_y", part_1::n2_adrs_capacity_sa(v_y / gamma, m_star), 1e-9);
    close("adrs_sa_e", adrs_sa, 1e-9);
    close("adrs_sd_e", adrs_sd, 1e-6);
    close("adrs_radial_at_dy", part_1::n2_adrs_radial_sa(target.t_star, d_y / gamma), 1e-6);

    for n in 1..=3_u32 {
        close(&format!("cantilever_root_{n}"), part_6::cantilever_beta_l(n), 1e-12);
        close(&format!("cantilever_shape_{n}_half"), part_6::cantilever_mode_shape(n, 0.5), 1e-9);
        close(&format!("cantilever_participation_{n}"), part_6::cantilever_participation(n), 1e-4);
        close(&format!("cantilever_period_ratio_{n}"), part_6::cantilever_period_ratio(n), 1e-12);
    }
}

#[semio_framework_async_macros::async_test]
async fn every_registry_row_the_annex_a_b_f_and_pile_checks_cite_exists_and_is_unverified() {
    let ids = [
        "ndp.en1998.en3.annex-a.theta-y.base", "ndp.en1998.en3.annex-a.theta-y.slenderness", "ndp.en1998.en3.annex-a.theta-y.bar-slip", "ndp.en1998.en3.annex-a.theta-um.base", "ndp.en1998.en3.annex-a.theta-um.axial",
        "ndp.en1998.en3.annex-a.theta-um.reinforcement", "ndp.en1998.en3.annex-a.theta-um.shear-span", "ndp.en1998.en3.annex-a.theta-um.confinement", "ndp.en1998.en3.annex-a.theta-um.diagonal", "ndp.en1998.en3.annex-a.steel-modulus-mpa", "ndp.en1998.en3.annex-a.section.eps-c2-permille", "ndp.en1998.en3.annex-a.section.eps-cu-permille", "ndp.en1998.en3.annex-a.section.parabola-exponent", "ndp.en1998.en3.annex-a.section.eps-su-permille", "ndp.en1998.en3.annex-a.section.max-concrete-mpa",
        "ndp.en1998.en5.liquefaction.annex-b.csr-factor", "ndp.en1998.en5.liquefaction.screen-ag-s-g", "ndp.en1998.en5.liquefaction.screen-depth-m", "ndp.en1998.en5.annex-f.gamma-rd", "ndp.en1998.en5.annex-f.sand.a", "ndp.en1998.en5.annex-f.sand.beta",
        "ndp.en1998.en5.annex-f.sand.gamma", "ndp.en1998.en5.annex-f.sand.k-prime", "ndp.en1998.en5.pile.stiffness-contrast", "ndp.en1998.ref.pile.nikolaou-2001.coefficient", "ndp.en1998.ref.pile.nikolaou-2001.velocity-exponent",
    ];
    for id in ids {
        let entry = semio_s_plugin_norm_compliance::ndp(id).unwrap_or_else(|| panic!("registry row {id} missing"));
        assert_eq!(entry.status, semio_s_plugin_norm_compliance::NdpStatus::Unverified, "{id}");
    }
}

pub(crate) fn find<'a>(report: &'a CheckReport, suffix: &str) -> &'a semio_s_plugin_norm_compliance::CheckResult {
    report.checks.iter().find(|c| c.id.ends_with(suffix)).unwrap_or_else(|| panic!("no check {suffix}"))
}

#[semio_framework_async_macros::async_test]
async fn chord_rotation_capacity_is_derived_from_the_section_and_fails_with_a_stirrup_remedy() {
    let mut snap = En1998Snapshot::compliant_de_multipart();
    let a = &mut snap.assessments[0];
    (a.section_depth_m, a.section_width_m, a.effective_depth_m, a.shear_span_m, a.axial_force_n) = (0.5, 0.3, 0.45, 2.0, 100.0e3);
    (a.tension_steel_area_m2, a.compression_steel_area_m2, a.bar_diameter_mm, a.steel_yield_mpa, a.concrete_strength_mpa) = (1.8e-3, 0.9e-3, 20.0, 500.0, 30.0);
    (a.stirrup_leg_area_m2, a.stirrup_spacing_m, a.stirrup_yield_mpa, a.core_width_m, a.core_depth_m, a.restrained_bar_count, a.restrained_bar_spacing_m) = (1.57e-4, 0.2, 500.0, 0.24, 0.44, 4.0, 0.12);
    a.chord_rotation_yield_rad = 0.0;
    a.chord_rotation_ultimate_rad = 0.0;
    let k = part_3::AnnexA::from_registry(semio_s_plugin_norm_compliance::AnnexChoice::De);
    let cf = part_3::confidence_factor(a.knowledge_level);
    let ultimate = part_3::chord_rotation_ultimate_rad(&part_3::RcMember::of(a).expect("section").over_cf(cf), a.gamma_el, &k);
    let design = 0.75 * ultimate;
    a.chord_rotation_demand_rad = 1.05 * design;
    let failing = inferences::evaluate(&snap);
    let check = find(&failing, ".chordRotation");
    assert_eq!(check.status, CheckStatus::Fail);
    assert!(check.utilization > 1.0 && !check.remedies.is_empty());
    assert!(check.remedies.iter().any(|r| r.target.path.ends_with(".stirrupSpacingM")), "{:?}", check.remedies.iter().map(|r| r.target.path.clone()).collect::<Vec<_>>());
    assert!(failing.checks.iter().any(|c| c.id.ends_with(".chordRotation.derivation")));
    assert!(failing.checks.iter().any(|c| c.id.ends_with(".chordRotation.linearity")));
    snap.assessments[0].chord_rotation_demand_rad = 0.5 * design;
    let passing = inferences::evaluate(&snap);
    let ok = find(&passing, ".chordRotation");
    assert!(ok.status != CheckStatus::Fail && ok.utilization < 1.0, "{:?} {}", ok.status, ok.utilization);
}

/// ⚖️ `as-2` derives θ_um = 0.049251 rad and `as-3` θ_y = 0.008719 rad from the section (strip integration and printed Annex A expressions of the Python oracle).
#[semio_framework_async_macros::async_test]
async fn the_smaller_of_the_entered_and_the_derived_chord_rotation_capacity_governs() {
    let k = part_3::AnnexA::from_registry(semio_s_plugin_norm_compliance::AnnexChoice::De);
    let document = En1998Snapshot::full_showcase();
    let row = |id: &str| document.assessments.iter().find(|a| a.id == id).expect("assessment").clone();
    let of = |yield_rad: f64, ultimate_rad: f64| part_3::design_capacities(&semio_s_artifact_norm_en1998_model::En1998Assessment { chord_rotation_yield_rad: yield_rad, chord_rotation_ultimate_rad: ultimate_rad, ..row("as-2") }, &k, 1.0);
    let derived = of(0.0, 0.0);
    assert!((derived.ultimate_rad / 0.049251 - 1.0).abs() < 1.0e-4 && (derived.yield_rad / 0.008719 - 1.0).abs() < 1.0e-3, "{derived:?}");
    let (small, large) = (of(0.005, 0.035), of(0.05, 0.35));
    assert_eq!((small.yield_rad, small.ultimate_rad, small.yield_entered, small.ultimate_entered), (0.005, 0.035, true, true));
    assert_eq!((large.yield_rad, large.ultimate_rad, large.yield_entered, large.ultimate_entered), (derived.yield_rad, derived.ultimate_rad, false, false));

    let mut document = document.clone();
    let a = document.assessments.iter_mut().find(|a| a.id == "as-2").expect("as-2");
    (a.chord_rotation_demand_rad, a.chord_rotation_ultimate_rad) = (0.2, 0.35);
    let report = inferences::evaluate(&document);
    let check = find(&report, "as-2.chordRotation");
    assert_eq!(check.status, CheckStatus::Fail, "{}", check.explanation.en);
    assert!(check.explanation.en.contains("smaller than the entered value") && check.explanation.de.contains("kleiner als der eingegebene Wert"));
    let remedy = check.remedies.first().expect("remedy");
    assert!(!remedy.target.path.ends_with(".chordRotationUltimateRad"), "raising the entered capacity changes nothing");
}

#[semio_framework_async_macros::async_test]
async fn annex_b_liquefaction_is_stricter_than_youd_by_the_depth_reduction_and_screens_are_reported() {
    let mut snap = En1998Snapshot::compliant_de_multipart();
    let f = &mut snap.foundations[0];
    (f.liq_n1_60, f.liq_fines_percent, f.liq_depth_m, f.liq_water_depth_m, f.liq_unit_weight_n_m3, f.liq_magnitude, f.liq_layer_thickness_m) = (12.0, 20.0, 6.0, 2.0, 18000.0, 6.5, 0.0);
    let report = inferences::evaluate(&snap);
    let annex_b = find(&report, ".liquefaction");
    let youd = find(&report, ".liquefaction.youd");
    let factor_b = annex_b.limit.value;
    let ratio = factor_b / youd.computed.value;
    assert!((ratio - part_5::liquefaction_rd(6.0)).abs() < 1e-9, "{ratio}");
    assert_eq!(youd.status, CheckStatus::Info);
    assert!(report.checks.iter().any(|c| c.id.ends_with(".liquefaction.screen")));
    snap.foundations[0].liq_layer_thickness_m = 4.0;
    let thick = inferences::evaluate(&snap);
    assert!(find(&thick, ".liquefaction").limit.value <= factor_b + 1e-9, "the governing depth of a thick layer cannot be safer than its middle");
}

#[semio_framework_async_macros::async_test]
async fn annex_f_bearing_check_fails_with_an_n_max_remedy_and_pile_moments_are_checked() {
    let mut snap = En1998Snapshot::compliant_de_multipart();
    let f = &mut snap.foundations[0];
    (f.footing_width_m, f.bearing_n_max_n, f.soil_friction_angle_deg, f.bearing_axial_n, f.bearing_shear_n, f.bearing_moment_nm) = (2.0, 1.0e6, 35.0, 0.3e6, 0.05e6, 0.08e6);
    (f.pile_diameter_m, f.pile_length_m, f.pile_modulus_pa, f.pile_subgrade_modulus_n_m3, f.pile_head_shear_n, f.pile_head_fixed) = (0.6, 20.0, 30.0e9, 20.0e6, 100.0e3, 0.0);
    (f.pile_interface_depth_m, f.pile_upper_vs_m_s, f.pile_lower_vs_m_s, f.pile_moment_rd_nm, f.liq_unit_weight_n_m3) = (6.0, 100.0, 300.0, 1.0e9, 18000.0);
    let safe = inferences::evaluate(&snap);
    assert!(find(&safe, ".annexF").status != CheckStatus::Fail);
    for suffix in [".pile.length", ".pile.inertial", ".pile.kinematic", ".pile.moment"] {
        assert!(safe.checks.iter().any(|c| c.id.ends_with(suffix)), "{suffix}");
    }
    assert!(find(&safe, ".pile.moment").utilization < 1.0);
    let f = &mut snap.foundations[0];
    f.bearing_shear_n *= 8.0;
    f.bearing_moment_nm *= 8.0;
    f.pile_moment_rd_nm = 1.0e4;
    let unsafe_report = inferences::evaluate(&snap);
    let bearing = find(&unsafe_report, ".annexF");
    assert_eq!(bearing.status, CheckStatus::Fail);
    assert!(bearing.remedies.iter().any(|r| r.target.path.ends_with(".bearingNMaxN")));
    let moment = find(&unsafe_report, ".pile.moment");
    assert_eq!(moment.status, CheckStatus::Fail);
    assert!(moment.remedies.iter().any(|r| r.target.path.ends_with(".pileMomentRdNm")));
}

#[test]
fn annex_switch_reads_the_registry_and_changes_only_the_expected_values() {
    let en = AnnexParams::En { a_gr: 1.0, ground: 'B', spectrum_type1: true };
    assert_eq!(en.ground_params(), (1.0, 1.2, 0.15, 0.5, 2.0));
    assert_eq!(en.ndp_ids()[0], "ndp.en1998.t32.b.s");
    let de = AnnexParams::De { s_ap_r: 2.5, combo: na_de::GroundCombo::BT };
    assert_eq!(de.ground_params(), (1.0, 1.25, 0.10, 0.30, 2.0));
    assert_eq!(de.ndp_ids()[3], "ndp.en1998.na4.bt.td");
    assert_eq!(part_1::psi2_de(semio_s_artifact_norm_en1998_model::ImposedCategory::B), 0.3);
}

#[test]
fn table_f1_constants_follow_the_target_spec_and_stay_unverified() {
    let annex = semio_s_plugin_norm_compliance::AnnexChoice::En;
    let k = part_5::AnnexF::from_registry(annex);
    let spec = [("a", k.a, 0.92), ("b", k.b, 1.25), ("c", k.c, 0.92), ("d", k.d, 1.25), ("e", k.e, 0.92), ("f", k.f, 0.41), ("m", k.m, 0.96), ("k", k.k, 0.39), ("k'", k.k_prime, 0.39), ("c_T", k.c_t, 2.14), ("c'_T", k.c_t_prime, 1.81), ("beta", k.beta, 2.57), ("gamma", k.gamma, 4.0)];
    for (name, value, expected) in spec {
        assert_eq!(value, expected, "Table F.1 {name} must equal the target spec GE-06");
    }
    for key in ["a", "b", "c", "d", "e", "f", "m", "k", "k-prime", "c-t", "c-t-prime", "c-m", "c-m-prime", "beta", "gamma"] {
        let id = format!("ndp.en1998.en5.annex-f.sand.{key}");
        let entry = semio_s_plugin_norm_compliance::ndp(&id).unwrap_or_else(|| panic!("registry row {id} missing"));
        assert_eq!(entry.status, semio_s_plugin_norm_compliance::NdpStatus::Unverified, "{id}");
    }
}

#[semio_framework_async_macros::async_test]
async fn soil_profile_n2_capacity_and_accelerogram_acceptance_match_the_independent_oracle() {
    let py = oracle_values();
    let close = |key: &str, rust: f64, relative: f64| {
        let expected = py.get(key).and_then(|v| v.as_f64()).unwrap_or_else(|| panic!("oracle key {key} missing"));
        assert!((expected - rust).abs() <= 1e-12 + relative * expected.abs(), "{key}: oracle={expected} rust={rust}");
    };
    let annex = semio_s_plugin_norm_compliance::AnnexChoice::En;
    let layer = |thickness_m: f64, unit_weight_n_m3: f64, shear_wave_velocity_m_s: f64, n1_60: f64, fines_percent: f64| part_5::ProfileLayer { thickness_m, unit_weight_n_m3, shear_wave_velocity_m_s, n1_60, fines_percent };
    let profile = part_5::SoilProfile {
        layers: vec![layer(3.0, 17000.0, 150.0, 0.0, 40.0), layer(4.0, 18000.0, 120.0, 12.0, 20.0), layer(5.0, 19000.0, 200.0, 20.0, 10.0)],
        water_depth_m: 2.0,
        magnitude: 6.5,
        a_g_s_ms2: 0.75,
        csr_factor: semio_s_plugin_norm_compliance::ndp_number("ndp.en1998.en5.liquefaction.annex-b.csr-factor", annex),
    };
    let (total, effective) = profile.stresses(6.0);
    close("soil_total_6", total, 1e-9);
    close("soil_effective_6", effective, 1e-9);
    close("soil_factor_6", profile.factor(6.0), 1e-9);
    close("soil_governing_2", profile.layer_governing(1).1, 1e-9);
    close("soil_governing_3", profile.layer_governing(2).1, 1e-9);
    close("soil_vs30", profile.equivalent_velocity_m_s(30.0), 1e-9);
    close("soil_period", profile.site_period_s(), 1e-9);
    assert_eq!(profile.layer_governing(0).1, f64::INFINITY, "a layer with (N1)60 = 0 is not assessed");

    let (masses, stiffness, resistance) = ([200.0e3, 200.0e3, 150.0e3], [80.0e6, 70.0e6, 60.0e6], [900.0e3, 650.0e3, 350.0e3]);
    let (_, shapes) = part_1::shear_building_modes(&masses, &stiffness);
    let roof = *shapes[0].last().expect("roof");
    let shape: Vec<f64> = shapes[0].iter().map(|x| x / roof).collect();
    let spectrum = |t: f64| part_1::elastic_response_spectrum(1.0, 1.2, 0.15, 0.5, 2.0, t);
    let assessment = part_1::n2_assess(&masses, &stiffness, &resistance, &shape, &spectrum, 0.5).expect("n2");
    close("n2c_weakest", assessment.weakest as f64, 0.0);
    close("n2c_weakest_drift", assessment.weakest_drift_m, 1e-7);
    close("n2c_roof_target", assessment.target_roof_m, 1e-6);
    close("n2c_roof_capacity", part_1::n2_roof_capacity_m(&assessment, 3.2, 0.03), 1e-6);
    close("n2c_required_theta", part_1::n2_required_drift_capacity_rad(&assessment, 3.2), 1e-6);

    let records = vec![vec![1.0, 1.1, 0.95, 0.9], vec![0.9, 1.2, 1.0, 0.8], vec![1.1, 1.0, 1.05, 1.0]];
    let acceptance = part_1::accelerogram_set_acceptance(&records, &[1.0, 1.0, 1.0, 1.0], 3, 0.9);
    close("th_lowest_mean_ratio", acceptance.lowest_mean_ratio, 1e-12);
    assert!(acceptance.enough_records && acceptance.spectrum_matched);
    assert!(!part_1::accelerogram_set_acceptance(&records[..2], &[1.0; 4], 3, 0.9).enough_records);
}

#[semio_framework_async_macros::async_test]
async fn soil_profile_checks_fail_with_a_blow_count_remedy_and_report_the_site_response() {
    let mut snap = En1998Snapshot::compliant_de_multipart();
    snap.annex = semio_s_plugin_norm_compliance::AnnexChoice::En;
    snap.site.en_ground_type = semio_s_artifact_norm_en1998_model::EnGroundType::B;
    let f = &mut snap.foundations[0];
    (f.liq_magnitude, f.liq_water_depth_m) = (6.5, 2.0);
    let id = f.id.clone();
    let row = |name: &str, thickness_m: f64, n1_60: f64, v_s: f64| semio_s_artifact_norm_en1998_model::En1998SoilLayer { id: name.into(), foundation_id: id.clone(), thickness_m, unit_weight_n_m3: 18000.0, shear_wave_velocity_m_s: v_s, n1_60, fines_percent: 10.0 };
    snap.soil_layers = vec![row("l1", 3.0, 0.0, 300.0), row("l2", 4.0, 3.0, 120.0), row("l3", 5.0, 30.0, 200.0)];
    let report = inferences::evaluate(&snap);
    let weak = find(&report, ".layer.l2.liquefaction");
    assert_eq!(weak.status, CheckStatus::Fail);
    let denser = weak.remedies.iter().find(|r| r.target.path.ends_with("soilLayers[id=l2].n160")).expect("blow count remedy");
    let mut densified = snap.clone();
    densified.soil_layers[1].n1_60 = denser.required.value;
    assert_ne!(find(&inferences::evaluate(&densified), ".layer.l2.liquefaction").status, CheckStatus::Fail, "the offered blow count suffices");
    names_missing(&report, ".layer.l1.liquefaction", CheckStatus::UnverifiedBasis, &["n160"]);
    assert!(report.checks.iter().any(|c| c.id.ends_with(".profile.liquefaction")));
    let site = find(&report, ".profile.siteResponse");
    assert_eq!(site.status, CheckStatus::Fail, "v_s,30 of the profile is 189 m/s (class C) while the site declares B");
    assert!(site.remedies.iter().any(|r| r.target.path == "site.enGroundType"));
}

#[semio_framework_async_macros::async_test]
async fn n2_performance_points_are_checked_against_the_displacement_capacity_with_remedies() {
    let mut snap = En1998Snapshot::compliant_de_multipart();
    let building_id = snap.buildings[0].id.clone();
    for storey in &mut snap.buildings[0].storeys {
        (storey.stiffness_x, storey.stiffness_y, storey.shear_resistance_n) = (8.0e7, 8.0e7, 2.0e4);
    }
    let a = &mut snap.assessments[0];
    (a.supported_building_id, a.chord_rotation_yield_rad, a.chord_rotation_ultimate_rad, a.gamma_el) = (building_id, 0.005, 0.05, 1.0);
    let roomy = inferences::evaluate(&snap);
    for state in [".n2.sd", ".n2.nc"] {
        assert!(roomy.checks.iter().any(|c| c.id.ends_with(state)), "{state}");
    }
    snap.assessments[0].chord_rotation_ultimate_rad = 1.0e-4;
    let tight = inferences::evaluate(&snap);
    let nc = find(&tight, ".n2.nc");
    assert_eq!(nc.status, CheckStatus::Fail);
    assert!(nc.remedies.iter().any(|r| r.target.path.ends_with(".chordRotationUltimateRad")));
    assert!(nc.utilization > find(&roomy, ".n2.nc").utilization);
}

#[semio_framework_async_macros::async_test]
async fn every_sei_id_is_traced_and_the_overview_standing_aggregates_the_building_checks() {
    use semio_s_plugin_norm_compliance::spec_trace::{assert_traced, standing, Emitted};
    let report = inferences::evaluate(&En1998Snapshot::compliant_de_multipart());
    let mut with_records = En1998Snapshot::compliant_de_multipart();
    with_records.accelerograms = record_rows(&with_records, 1.0, 3);
    with_records.diaphragms = vec![diaphragm_row(&with_records, 0.25)];
    with_records.tank_shell_assessments = vec![semio_s_artifact_norm_en1998_model::En1998TankShellAssessment { id: "shell-1".into(), tank_id: with_records.tanks[0].id.clone(), scope: "cylindrical-steel".into(), height_m: with_records.tanks[0].height_m, roster_source: "drawing".into(), sections: Vec::new() }];
    let extra = inferences::evaluate(&with_records);
    let structures = inferences::evaluate(&En1998Snapshot::compliant_de_structures());
    let showcase = inferences::evaluate(&En1998Snapshot::full_showcase());
    let low = inferences::evaluate(&En1998Snapshot::low_seismicity());
    let retrofit = inferences::evaluate(&frp_retrofit().0);
    let (modal, unbraced) = (inferences::evaluate(&outcome_document("seismic-declared-methods")), inferences::evaluate(&outcome_document("seismic-structure-fail")));
    let emitted = Emitted::default().with_checks(report.checks.iter().chain(modal.checks.iter()).chain(unbraced.checks.iter()).chain(extra.checks.iter()).chain(structures.checks.iter()).chain(showcase.checks.iter()).chain(low.checks.iter()).chain(retrofit.checks.iter()).map(|c| c.id.clone()))
        .with_case_catalogue::<semio_s_artifact_norm_en1998_schema::case_catalogue::En1998Cases>(semio_s_plugin_norm_compliance::AnnexChoice::De);
    assert_traced(&inferences::spec_trace::TABLE, &emitted);
    let overview = standing(&inferences::spec_trace::TABLE, &report);
    assert!(overview.iter().any(|row| row.id == "SEI-46" && row.checks > 0));
    for suffix in [".importance", ".ductility", ".diaphragm"] {
        assert!(report.checks.iter().any(|c| c.id.ends_with(suffix)), "{suffix}");
    }
}

fn oracle_record(seed: i64) -> Vec<f64> {
    (0..200_i64).map(|k| (((k * (37 + 2 * seed) + 11 * (seed + 1)) % 101 - 50) as f64) / 25.0).collect()
}

fn diaphragm_row(snap: &En1998Snapshot, thickness_m: f64) -> semio_s_artifact_norm_en1998_model::En1998Diaphragm {
    let building = &snap.buildings[0];
    semio_s_artifact_norm_en1998_model::En1998Diaphragm { id: "dia-1".into(), building_id: building.id.clone(), storey_id: building.storeys[1].id.clone(), material: semio_s_artifact_norm_en1998_model::DiaphragmMaterial::Concrete, thickness_m, span_m: 0.0, depth_m: 0.0, opening_width_m: 2.4, shear_strength_mpa: 1.0, chord_area_m2: 0.01, chord_strength_mpa: 435.0, gamma_d: 0.0 }
}

fn record_rows(snap: &En1998Snapshot, scale: f64, count: usize) -> Vec<semio_s_artifact_norm_en1998_model::En1998Accelerogram> {
    (0..count as i64)
        .map(|seed| semio_s_artifact_norm_en1998_model::En1998Accelerogram { id: format!("rec-{seed}"), building_id: snap.buildings[0].id.clone(), label: format!("synthetic {seed}"), samples: oracle_record(seed).iter().map(|a| a.to_string()).collect::<Vec<_>>().join(" "), dt_s: 0.02, scale_factor: scale })
        .collect()
}

#[semio_framework_async_macros::async_test]
async fn horizontal_kernels_diaphragm_overturning_accelerogram_and_surface_match_the_independent_oracle() {
    use horizontal::{diaphragm, overturning, spectrum_surface, time_history};
    let py = oracle_values();
    let close = |key: &str, rust: f64, relative: f64| {
        let expected = py.get(key).and_then(|v| v.as_f64()).unwrap_or_else(|| panic!("oracle key {key} missing"));
        assert!((expected - rust).abs() <= 1e-12 + relative * expected.abs(), "{key}: oracle={expected} rust={rust}");
    };
    let (f_d, span, depth) = (diaphragm::design_force_n(500.0e3, 1.3), 24.0, 16.0);
    close("dia_f_d", f_d, 1e-12);
    close("dia_v_ed", diaphragm::support_shear_n(f_d), 1e-12);
    close("dia_v_rd", diaphragm::shear_resistance_n(1.0, 0.2, depth, 2.4), 1e-12);
    close("dia_t_req", diaphragm::required_thickness_m(diaphragm::support_shear_n(f_d), 1.0, depth, 2.4), 1e-12);
    close("dia_shear_flow", diaphragm::shear_flow_n_per_m(diaphragm::support_shear_n(f_d), depth, 2.4), 1e-12);
    close("dia_n_mid", diaphragm::chord_force_n(f_d, span, depth), 1e-9);
    close("dia_n_mid", diaphragm::chord_force_at_n(f_d, span, depth, span / 2.0), 1e-9);
    close("dia_n_quarter", diaphragm::chord_force_at_n(f_d, span, depth, span / 4.0), 1e-9);
    close("dia_n_rd", diaphragm::chord_resistance_n(0.01, 435.0), 1e-12);
    close("dia_a_req", diaphragm::required_chord_area_m2(diaphragm::chord_force_n(f_d, span, depth), 435.0), 1e-9);
    assert!((diaphragm::shear_at_n(f_d, span, 0.0) - f_d / 2.0).abs() < 1e-9 && diaphragm::shear_at_n(f_d, span, span / 2.0).abs() < 1e-9);

    let (forces, elevations) = ([100.0e3, 200.0e3, 300.0e3], [3.5, 7.0, 10.5]);
    close("ov_moment", overturning::moment_nm(&forces, &elevations), 1e-12);
    close("ov_stabilising", overturning::stabilising_moment_nm(1.0e6, 4.0, 1.0e5, 1.0), 1e-12);
    close("ov_base_req", overturning::required_base_width_m(4.9e6, 1.0e6, 1.0e5, 1.0), 1e-9);
    close("ov_tie_req", overturning::required_tie_down_moment_nm(4.9e6, 1.0e6, 4.0, 1.0), 1e-9);

    let records: Vec<Vec<f64>> = (0..3).map(oracle_record).collect();
    close("th_pga_0", time_history::peak_acceleration(&records[0]), 1e-12);
    close("th_sa_0_t0p1", time_history::pseudo_acceleration(&records[0], 0.02, 0.1, 0.05), 1e-9);
    close("th_sa_0_t0p5", time_history::pseudo_acceleration(&records[0], 0.02, 0.5, 0.05), 1e-9);
    close("th_sa_1_t1p0", time_history::pseudo_acceleration(&records[1], 0.02, 1.0, 0.05), 1e-9);
    close("th_sa_0_t0p5_xi2", time_history::pseudo_acceleration(&records[0], 0.02, 0.5, 0.02), 1e-9);
    let (a_g, s, tb, tc, td, t1) = (1.5, 1.2, 0.15, 0.5, 2.0, 0.6);
    let periods = time_history::periods_s(t1, t1, time_history::PERIOD_SAMPLES);
    let elastic: Vec<f64> = periods.iter().map(|t| part_1::elastic_response_spectrum(a_g, s, tb, tc, td, *t)).collect();
    let set: Vec<(f64, Vec<f64>)> = records.iter().zip([1.0, 1.2, 0.8]).map(|(r, k)| (time_history::peak_acceleration(r) * k, time_history::record_spectrum(r, k, 0.02, &periods))).collect();
    let judged = time_history::judge_set(&set, &periods, &elastic, a_g * s, 1.0, 0.9);
    close("th_mean_zero", judged.mean_zero_period, 1e-12);
    close("th_lowest_ratio", judged.lowest_mean_ratio, 1e-9);
    close("th_lowest_period", judged.lowest_period_s, 1e-12);
    close("th_scale_to_accept", judged.scale_to_accept, 1e-9);

    let surface = spectrum_surface::grid(0.6, 1.2, 0.15, 0.5, 2.0, &[0.3, 1.0, 0.1, 3.0], &[2.0, 5.0, 30.0]);
    close("surface_xi2_t0p3", surface[0][0], 1e-12);
    close("surface_xi5_t1", surface[1][1], 1e-12);
    close("surface_xi30_t0p1", surface[2][2], 1e-12);
    close("surface_xi5_t3", surface[1][3], 1e-12);
    close("surface_eta_xi30", part_1::damping_correction(30.0), 1e-12);
}

#[semio_framework_async_macros::async_test]
async fn diaphragm_shear_and_chord_fail_with_thickness_strength_opening_and_chord_remedies_that_fix_them() {
    let mut snap = En1998Snapshot::compliant_de_multipart();
    snap.diaphragms = vec![diaphragm_row(&snap, 0.25)];
    let roomy = inferences::evaluate(&snap);
    for suffix in [".diaphragm.dia-1.shear", ".diaphragm.dia-1.chord"] {
        assert!(holds(find(&roomy, suffix).status), "{suffix}");
    }
    assert!(!roomy.checks.iter().any(|c| c.id.ends_with(".diaphragm")), "the informative amplified force gives way to the modelled diaphragm");
    snap.diaphragms[0] = semio_s_artifact_norm_en1998_model::En1998Diaphragm { thickness_m: 0.0005, chord_area_m2: 1.0e-6, ..snap.diaphragms[0].clone() };
    let weak = inferences::evaluate(&snap);
    let shear = find(&weak, ".diaphragm.dia-1.shear");
    assert_eq!(shear.status, CheckStatus::Fail);
    let paths: Vec<&str> = shear.remedies.iter().map(|r| r.target.path.as_str()).collect();
    for field in ["thicknessM", "shearStrengthMpa", "openingWidthM"] {
        assert!(paths.iter().any(|p| p.ends_with(field)), "{field} in {paths:?}");
    }
    let chord = find(&weak, ".diaphragm.dia-1.chord");
    assert_eq!(chord.status, CheckStatus::Fail);
    assert!(chord.remedies.iter().any(|r| r.target.path.ends_with("chordAreaM2")) && chord.remedies.iter().any(|r| r.target.path.ends_with("chordStrengthMpa")));
    let thickness = shear.remedies.iter().find(|r| r.target.path.ends_with("thicknessM")).map(|r| r.required.value).expect("thickness remedy");
    let area = chord.remedies.iter().find(|r| r.target.path.ends_with("chordAreaM2")).map(|r| r.required.value).expect("area remedy");
    snap.diaphragms[0].thickness_m = thickness * 1.001;
    snap.diaphragms[0].chord_area_m2 = area * 1.001;
    let fixed = inferences::evaluate(&snap);
    assert!(holds(find(&fixed, ".diaphragm.dia-1.shear").status));
    assert!(holds(find(&fixed, ".diaphragm.dia-1.chord").status));
    snap.diaphragms[0].storey_id = "no-such-storey".into();
    let dangling = inferences::evaluate(&snap);
    assert_eq!(find(&dangling, "diaphragms.dia-1.storeyId").status, CheckStatus::Fail);
}

#[semio_framework_async_macros::async_test]
async fn overturning_fails_on_a_narrow_base_and_the_base_width_and_tie_down_remedies_fix_it() {
    let mut snap = En1998Snapshot::compliant_de_multipart();
    let roomy = inferences::evaluate(&snap);
    assert!(roomy.checks.iter().any(|c| c.id.ends_with(".overturning") && holds(c.status)));
    (snap.buildings[0].overturning_base_x_m, snap.buildings[0].overturning_base_y_m) = (0.1, 0.1);
    let narrow = inferences::evaluate(&snap);
    let failing: Vec<_> = narrow.checks.iter().filter(|c| c.id.ends_with(".overturning") && c.status == CheckStatus::Fail).collect();
    assert!(!failing.is_empty());
    for check in &failing {
        assert!(check.remedies.iter().any(|r| r.target.path.ends_with("tieDownMomentNm")));
        let base = check.remedies.iter().find(|r| r.target.path.contains("overturningBase")).expect("base remedy");
        if base.target.path.ends_with("overturningBaseYM") { snap.buildings[0].overturning_base_y_m = base.required.value * 1.001 } else { snap.buildings[0].overturning_base_x_m = base.required.value * 1.001 }
    }
    let widened = inferences::evaluate(&snap);
    assert!(widened.checks.iter().filter(|c| c.id.ends_with(".overturning")).all(|c| holds(c.status)));
    (snap.buildings[0].overturning_base_x_m, snap.buildings[0].overturning_base_y_m) = (0.1, 0.1);
    let tie = failing.iter().flat_map(|c| c.remedies.iter()).filter(|r| r.target.path.ends_with("tieDownMomentNm")).map(|r| r.required.value).fold(0.0_f64, f64::max);
    snap.buildings[0].tie_down_moment_nm = tie * 1.001;
    let anchored = inferences::evaluate(&snap);
    assert!(anchored.checks.iter().filter(|c| c.id.ends_with(".overturning")).all(|c| holds(c.status)));
}

#[semio_framework_async_macros::async_test]
async fn accelerogram_set_is_judged_with_scale_factor_remedies_and_unusable_records_fail() {
    let mut snap = En1998Snapshot::compliant_de_multipart();
    snap.accelerograms = record_rows(&snap, 0.01, 3);
    let weak = inferences::evaluate(&snap);
    assert!(holds(find(&weak, ".timeHistory.records").status));
    let zero = find(&weak, ".timeHistory.zeroPeriod");
    let spectrum = find(&weak, ".timeHistory.spectrum");
    assert_eq!((zero.status, spectrum.status), (CheckStatus::Fail, CheckStatus::Fail));
    assert_eq!(spectrum.remedies.len(), 3);
    for (row, remedy) in snap.accelerograms.iter_mut().zip(&spectrum.remedies) {
        assert!(remedy.target.path.ends_with("scaleFactor") && remedy.required.value > row.scale_factor);
        row.scale_factor = remedy.required.value * 1.001;
    }
    let scaled = inferences::evaluate(&snap);
    assert!(holds(find(&scaled, ".timeHistory.spectrum").status));
    assert!(holds(find(&scaled, ".timeHistory.zeroPeriod").status));
    let two = record_rows(&snap, 5.0, 2);
    snap.accelerograms = two;
    let short = inferences::evaluate(&snap);
    let records = find(&short, ".timeHistory.records");
    assert_eq!(records.status, CheckStatus::Fail);
    assert_eq!(records.remedies.len(), 1);
    snap.accelerograms = record_rows(&snap, 5.0, 3);
    snap.accelerograms[1].samples = "0.1 x 0.3".into();
    let broken = inferences::evaluate(&snap);
    assert_eq!(find(&broken, ".timeHistory.record.rec-1").status, CheckStatus::Fail);
    assert_eq!(find(&broken, ".timeHistory.records").status, CheckStatus::Fail, "only two records are usable");
    let trace = semio_s_plugin_norm_compliance::spec_trace::standing(&inferences::spec_trace::TABLE, &broken);
    assert!(trace.iter().any(|r| r.id == "SEI-06" && r.checks >= 3 && r.failing >= 1));
    snap.accelerograms[0].building_id = "no-such-building".into();
    assert_eq!(find(&inferences::evaluate(&snap), "accelerograms.rec-0.buildingId").status, CheckStatus::Fail);
}

#[semio_framework_async_macros::async_test]
async fn the_suggested_accelerogram_id_is_unused_after_a_removal_and_in_every_building() {
    let mut snap = En1998Snapshot::compliant_de_multipart();
    let building = snap.buildings[0].id.clone();
    let suggested = |snap: &En1998Snapshot| find(&inferences::evaluate(snap), &format!("en1998.1.{building}.timeHistory.records")).remedies[0].options.clone();
    snap.accelerograms = record_rows(&snap, 5.0, 2);
    assert_eq!(suggested(&snap), [format!("{building}-record-3")]);
    (snap.accelerograms[0].id, snap.accelerograms[1].id) = (format!("{building}-record-1"), format!("{building}-record-3"));
    assert_eq!(suggested(&snap), [format!("{building}-record-4")], "record 2 was removed, record 3 is still there");
    let mut other = snap.buildings[0].clone();
    other.id = "bldg-other".into();
    snap.buildings.push(other);
    let foreign = semio_s_artifact_norm_en1998_model::En1998Accelerogram { id: format!("{building}-record-4"), building_id: "bldg-other".into(), ..snap.accelerograms[0].clone() };
    snap.accelerograms.push(foreign);
    assert_eq!(suggested(&snap), [format!("{building}-record-5")], "the id of a record of another building is taken as well");
}

#[semio_framework_async_macros::async_test]
async fn horizontal_constants_are_registered_unverified_and_cited_by_their_checks() {
    let mut snap = En1998Snapshot::compliant_de_multipart();
    snap.diaphragms = vec![diaphragm_row(&snap, 0.25)];
    snap.accelerograms = record_rows(&snap, 1.0, 3);
    let report = inferences::evaluate(&snap);
    for (suffix, id) in [(".overturning", "ndp.en1998.en1.overturning.stabilising-factor"), (".diaphragm.dia-1.shear", "ndp.en1998.en1.diaphragm.transfer-factor"), (".timeHistory.zeroPeriod", "ndp.en1998.en1.time-history.zero-period-ratio"), (".timeHistory.spectrum", "ndp.en1998.en1.time-history.mean-spectrum-ratio")] {
        assert!(find(&report, suffix).ndps().iter().any(|n| n == id), "{suffix} cites {id}");
        let entry = semio_s_plugin_norm_compliance::ndp(id).expect("registered");
        assert_eq!(entry.status, semio_s_plugin_norm_compliance::NdpStatus::Unverified, "{id} stays unverified until read from the printed standard");
    }
}

const SHOWCASE_UNREACHED: &[(&str, &str)] = &[
    (".zone0", "the row of very low seismicity needs a_gR = 0, which switches off every other building check of the same document"),
    (".modalMass", "the showcase buildings use the lateral force method; a building with a declared modal response spectrum analysis emits the row"),
    (".unbraced.", "every building of the showcase has systems in both directions; a building with systems in one direction only emits the row"),
    ("en1998.2.*.pier.shear", "the pier data of a bridge count only without pier rows, and every bridge of the showcase has pier rows; the multipart example emits the row"),
    ("en1998.2.*.bearing", "the bearing data of a bridge count only without bearing rows, and every bridge of the showcase has bearing rows; the multipart example emits the row"),
    ("en1998.3.*.retrofit.frp-shear.*.verification", "the row needs an FRP design case of an assessment, and the showcase holds no design cases"),
    ("en1998.4.*.shell.*", "the shell check compares section stresses of a documented shell analysis, and the showcase tank has none"),
];

fn zone_is_open(report: &CheckReport, row: &str, field: &str) {
    let check = find(report, row);
    assert_eq!(check.status, CheckStatus::UnverifiedBasis, "{row}: {}", check.explanation.en);
    assert!(check.remedies.iter().any(|remedy| remedy.target.path == format!("site.{field}") && remedy.action.en.contains("state it with a reason") && remedy.action.de.contains("mit Begründung bestätigen")), "{row} names site.{field}");
    assert!(!report.complies());
}

#[semio_framework_async_macros::async_test]
async fn a_site_without_seismic_action_leaves_the_zone_exemption_open() {
    let mut document = En1998Snapshot { stated_zeros: None, ..En1998Snapshot::low_seismicity() };
    for (annex, field) in [(semio_s_plugin_norm_compliance::AnnexChoice::De, "sApR"), (semio_s_plugin_norm_compliance::AnnexChoice::En, "aGr")] {
        document.annex = annex;
        let report = inferences::evaluate(&document);
        zone_is_open(&report, "bldg-office.zone0", field);
        zone_is_open(&report, "en1998.site.zone0", field);
    }
    document.buildings.clear();
    zone_is_open(&inferences::evaluate(&document), "en1998.site.zone0", "aGr");
}

#[semio_framework_async_macros::async_test]
async fn a_stated_zero_clears_its_own_entry_only() {
    use semio_s_artifact_norm_en1998_model::StatedZero;
    let mut document = En1998Snapshot::low_seismicity();
    let report = inferences::evaluate(&document);
    for row in ["en1998.site.zone0", "bldg-office.zone0"] {
        let check = find(&report, row);
        assert_eq!(check.status, CheckStatus::NotApplicable);
        assert!(check.explanation.en.contains("“Seismic zone map of DIN EN 1998-1/NA: the site lies in zone 0”") && check.explanation.de.contains("bestätigt"), "{}", check.explanation.en);
    }
    assert!(report.checks.iter().all(|check| !check.id.starts_with("en1998.statedZero")));
    document.site.a_gr = 0.6;
    assert_eq!(find(&inferences::evaluate(&document), "en1998.site.aGr.derived").status, CheckStatus::Fail);
    document.site.a_gr = 0.0;
    document.annex = semio_s_plugin_norm_compliance::AnnexChoice::En;
    zone_is_open(&inferences::evaluate(&document), "en1998.site.zone0", "aGr");
    document.stated_zeros.get_or_insert_default().insert(0, StatedZero { path: "site.aGr".into(), reason: "National zone map".into() });
    assert_eq!(find(&inferences::evaluate(&document), "en1998.site.zone0").status, CheckStatus::NotApplicable);
    document.site.a_gr = 0.6;
    assert_eq!(find(&inferences::evaluate(&document), "en1998.statedZero.1").status, CheckStatus::Fail);
}

#[semio_framework_async_macros::async_test]
async fn the_full_showcase_alone_reaches_every_check_fragment_of_the_trace_but_the_zone_exemption() {
    use semio_s_plugin_norm_compliance::spec_trace::{assert_reaches_all_but, Emitted};
    let showcase = En1998Snapshot::full_showcase();
    for (collection, rows) in [("buildings", showcase.buildings.len()), ("bridges", showcase.bridges.len()), ("assessments", showcase.assessments.len()), ("silos", showcase.silos.len()), ("tanks", showcase.tanks.len()), ("foundations", showcase.foundations.len()), ("retainingWalls", showcase.retaining_walls.len()), ("towers", showcase.towers.len()), ("soilLayers", showcase.soil_layers.len()), ("diaphragms", showcase.diaphragms.len()), ("accelerograms", showcase.accelerograms.len()), ("piers", showcase.piers.len()), ("bearings", showcase.bearings.len()), ("joints", showcase.joints.len()), ("placements", showcase.placements.len())] {
        assert!(rows > 0, "the showcase leaves {collection} empty");
    }
    let emitted = Emitted::default().with_checks(inferences::evaluate(&showcase).checks.into_iter().map(|c| c.id));
    assert_reaches_all_but(&inferences::spec_trace::TABLE, &emitted, SHOWCASE_UNREACHED);
}

fn wall_rows(snap: &En1998Snapshot, material: semio_s_artifact_norm_en1998_model::StructuralMaterial) -> Vec<semio_s_artifact_norm_en1998_model::En1998Member> {
    [("w-a", 1.0, 2.0, 6.0, 0.0), ("w-b", 9.0, 1.0, 5.0, std::f64::consts::FRAC_PI_2), ("w-c", 2.0, 10.0, 4.0, 0.0), ("w-d", 3.0, 3.0, 4.0, 0.5)]
        .into_iter()
        .map(|(id, x, y, length, direction)| {
            let mut m = snap.buildings[0].members[0].clone();
            (m.id, m.material, m.role) = (id.into(), material, semio_s_artifact_norm_en1998_model::MemberKind::Wall);
            (m.wall_start_x_m, m.wall_start_y_m, m.wall_length_m, m.wall_thickness_m, m.wall_direction_rad, m.wall_storey_id) = (x, y, length, 0.3, direction, String::new());
            m
        })
        .collect()
}

#[semio_framework_async_macros::async_test]
async fn positioned_walls_give_the_stiffness_centre_and_radii_of_the_python_oracle_and_feed_the_plan_regularity() {
    let script = family_any_dir().join("🔮️oracles/⚖️compliance/🐍️.py");
    let output = semio_s_plugin_norm_compliance::python_oracle::command().arg(&script).arg("--formulas").output().expect("oracle formulas");
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    let py: serde_json::Value = serde_json::from_slice(&output.stdout).expect("json");
    let close = |key: &str, rust: f64| {
        let expected = py.get(key).and_then(|v| v.as_f64()).unwrap_or_else(|| panic!("oracle key {key} missing"));
        assert!((expected - rust).abs() <= 1e-9 + 1e-6 * expected.abs(), "{key}: oracle={expected} rust={rust}");
    };
    let mut snap = En1998Snapshot::compliant_de_office();
    snap.buildings[0].storeys[0].height_m = 3.2;
    let rows = wall_rows(&snap, semio_s_artifact_norm_en1998_model::StructuralMaterial::Rc);
    let walls = wall_plan::placed_walls_of(&rows);
    close("wall_plan_k_l6", wall_plan::stiffness_per_modulus_m(6.0, 0.3, 3.2, wall_plan::shear_to_young_ratio(0.25)));
    close("wall_plan_k_l6_nu02", wall_plan::stiffness_per_modulus_m(6.0, 0.3, 3.2, wall_plan::shear_to_young_ratio(0.2)));
    let plan = wall_plan::wall_plan_of_storey(&walls, &snap.buildings[0].storeys[0]).expect("wall plan");
    close("wall_plan_cs_x", plan.centre_of_stiffness_x_m);
    close("wall_plan_cs_y", plan.centre_of_stiffness_y_m);
    close("wall_plan_k_x", plan.stiffness_x);
    close("wall_plan_k_y", plan.stiffness_y);
    close("wall_plan_r_x", plan.radius_x_m);
    close("wall_plan_r_y", plan.radius_y_m);
    assert!(wall_plan::wall_plan_of_storey(&walls[..1], &snap.buildings[0].storeys[0]).is_none(), "parallel walls give no centre");
    let mut mixed = rows.clone();
    mixed[0].material = semio_s_artifact_norm_en1998_model::StructuralMaterial::Masonry;
    assert!(wall_plan::wall_plan_of_storey(&wall_plan::placed_walls_of(&mixed), &snap.buildings[0].storeys[0]).is_none(), "the Young moduli of mixed materials are unknown");
    let mut other_storey = rows.clone();
    other_storey.iter_mut().for_each(|m| m.wall_storey_id = "elsewhere".into());
    assert!(wall_plan::wall_plan_of_storey(&wall_plan::placed_walls_of(&other_storey), &snap.buildings[0].storeys[0]).is_none());

    let mut positioned = snap.clone();
    let building = &mut positioned.buildings[0];
    building.plan_width_m = 24.0;
    building.plan_length_m = 16.0;
    building.members.extend(rows);
    for storey in &mut building.storeys {
        (storey.height_m, storey.centre_of_mass_x_m, storey.centre_of_mass_y_m) = (3.2, plan.centre_of_stiffness_x_m + 1.5, plan.centre_of_stiffness_y_m + 1.5);
        (storey.centre_of_stiffness_x_m, storey.centre_of_stiffness_y_m) = (storey.centre_of_mass_x_m, storey.centre_of_mass_y_m);
    }
    let report = inferences::evaluate(&positioned);
    let regularity = report.checks.iter().find(|c| c.id.ends_with(&format!("storey.{}.planRegularity", positioned.buildings[0].storeys[0].id))).expect("plan regularity");
    assert!(regularity.explanation.en.contains("positioned wall rows") && regularity.explanation.en.contains("e0x=1.500") && regularity.explanation.en.contains("e0y=1.500"), "{}", regularity.explanation.en);
    assert!(regularity.explanation.de.contains("angeordneten Wandzeilen"), "{}", regularity.explanation.de);
    let torsion = report.checks.iter().find(|c| c.id.ends_with(".torsion")).expect("torsion");
    assert!(torsion.explanation.en.contains("e0(max over storeys)=1.500"), "the entered centre of stiffness is replaced by the walls: {}", torsion.explanation.en);
}

#[semio_framework_async_macros::async_test]
async fn joint_rows_follow_the_capacity_design_rule_of_the_numpy_oracle_with_remedies_for_the_failing_joint() {
    let script = family_any_dir().join("🔮️oracles/⚖️compliance/🐍️.py");
    let output = semio_s_plugin_norm_compliance::python_oracle::command().arg(&script).arg("--formulas").output().expect("oracle formulas");
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    let py: serde_json::Value = serde_json::from_slice(&output.stdout).expect("json");
    let close = |key: &str, rust: f64| {
        let expected = py.get(key).and_then(|v| v.as_f64()).unwrap_or_else(|| panic!("oracle key {key} missing"));
        assert!((expected - rust).abs() <= 1e-9 + 1e-9 * expected.abs(), "{key}: oracle={expected} rust={rust}");
    };
    let mut snap = En1998Snapshot::compliant_de_office();
    let building = snap.buildings[0].id.clone();
    let storey = snap.buildings[0].storeys[0].id.clone();
    snap.joints = [(0, 9.0e6, 4.0e6), (1, 6.0e6, 5.0e6), (2, 7.5e6, 2.5e6)]
        .into_iter()
        .map(|(i, rc, rb)| semio_s_artifact_norm_en1998_model::En1998Joint { id: format!("j{i}"), building_id: building.clone(), storey_id: storey.clone(), column_id: "col-c1".into(), beam_id: "beam-b1".into(), x_m: 4.0 + 4.0 * i as f64, y_m: 4.0, column_moment_rd_nm: rc, beam_moment_rd_nm: rb })
        .collect();
    let report = inferences::evaluate(&snap);
    for (i, joint) in snap.joints.iter().enumerate() {
        close(&format!("joint_sum_rc_{i}"), joint.column_moment_rd_nm);
        close(&format!("joint_sum_rb_{i}"), joint.beam_moment_rd_nm);
        close(&format!("joint_ratio_{i}"), joints::ratio(joint));
        close(&format!("joint_demand_{i}"), joints::demand_nm(joint));
        let check = report.checks.iter().find(|c| c.id == format!("en1998.1.{building}.capacityDesign.joint.{}", joint.id)).unwrap_or_else(|| panic!("joint check {i}"));
        close(&format!("joint_utilisation_{i}"), check.utilization);
        assert_eq!(check.status, if joints::is_satisfied(joint) { CheckStatus::Pass } else { CheckStatus::Fail });
    }
    let failing = report.checks.iter().find(|c| c.id.ends_with("capacityDesign.joint.j1")).expect("failing joint");
    assert_eq!(failing.status, CheckStatus::Fail);
    let column = failing.remedies.iter().find(|r| r.target.path == "joints[id=j1].columnMomentRdNm").expect("column remedy");
    close("joint_demand_1", column.required.value);
    let beam = failing.remedies.iter().find(|r| r.target.path == "joints[id=j1].beamMomentRdNm").expect("beam remedy");
    close("joint_max_beam_1", beam.required.value);
    assert!(joints::ratio(&semio_s_artifact_norm_en1998_model::En1998Joint { id: "j".into(), building_id: building.clone(), storey_id: storey.clone(), column_id: String::new(), beam_id: String::new(), x_m: 0.0, y_m: 0.0, column_moment_rd_nm: 1.0, beam_moment_rd_nm: 0.0 }).is_infinite());
    snap.joints[0].storey_id = "nowhere".into();
    let dangling = inferences::evaluate(&snap);
    assert!(dangling.checks.iter().any(|c| c.id == "en1998.integrity.reference.joints.j0.storeyId" && c.status == CheckStatus::Fail));
}

#[semio_framework_async_macros::async_test]
async fn cracked_stiffness_lengthens_the_period_by_the_inverse_root_of_the_factor_and_moves_the_stiffness_centre_like_the_scipy_oracle() {
    let script = family_any_dir().join("🔮️oracles/⚖️compliance/🐍️.py");
    let output = semio_s_plugin_norm_compliance::python_oracle::command().arg(&script).arg("--formulas").output().expect("oracle formulas");
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    let py: serde_json::Value = serde_json::from_slice(&output.stdout).expect("json");
    let close = |key: &str, rust: f64| {
        let expected = py.get(key).and_then(|v| v.as_f64()).unwrap_or_else(|| panic!("oracle key {key} missing"));
        assert!((expected - rust).abs() <= 1e-9 + 1e-6 * expected.abs(), "{key}: oracle={expected} rust={rust}");
    };
    close_value(cracked_stiffness::simplified_factor(), 0.5, "the registry factor of the simplified method");
    let mut snap = En1998Snapshot::compliant_de_office();
    let template = snap.buildings[0].storeys[0].clone();
    let mut building = snap.buildings[0].clone();
    building.storeys = [80.0e6, 70.0e6, 60.0e6].iter().enumerate().map(|(i, k)| semio_s_artifact_norm_en1998_model::En1998Storey { id: format!("s{}", i + 1), stiffness_x: *k, stiffness_y: *k, ..template.clone() }).collect();
    let masses = [200.0e3, 200.0e3, 150.0e3];
    let fundamental = |building: &semio_s_artifact_norm_en1998_model::En1998Building| {
        let (x, _) = cracked_stiffness::storeys_xy(building);
        part_1::shear_building_modes(&masses, &x).0.into_iter().fold(0.0_f64, f64::max)
    };
    (building.storey_stiffness_basis, building.storey_stiffness_ratio) = (semio_s_artifact_norm_en1998_model::StiffnessBasis::Declared, 1.0);
    let gross = fundamental(&building);
    building.storey_stiffness_basis = semio_s_artifact_norm_en1998_model::StiffnessBasis::Simplified;
    let simplified = fundamental(&building);
    (building.storey_stiffness_basis, building.storey_stiffness_ratio) = (semio_s_artifact_norm_en1998_model::StiffnessBasis::Declared, 0.8);
    let declared = fundamental(&building);
    close("cracked_t1_gross", gross);
    close("cracked_t1_half", simplified);
    close("cracked_t1_ratio", simplified / gross);
    close_value(simplified / gross, 1.0 / 0.5_f64.sqrt(), "pure frame: T scales with 1/sqrt(factor)");
    close_value(declared / gross, 1.0 / 0.8_f64.sqrt(), "declared effective stiffness");
    let rayleigh = |basis: semio_s_artifact_norm_en1998_model::StiffnessBasis, ratio: f64| {
        let mut b = building.clone();
        (b.storey_stiffness_basis, b.storey_stiffness_ratio) = (basis, ratio);
        let (x, _) = cracked_stiffness::storeys_xy(&b);
        part_1::rayleigh_period_shear_building(&masses, &x).expect("rayleigh")
    };
    close_value(rayleigh(semio_s_artifact_norm_en1998_model::StiffnessBasis::Simplified, 1.0) / rayleigh(semio_s_artifact_norm_en1998_model::StiffnessBasis::Declared, 1.0), 1.0 / 0.5_f64.sqrt(), "the Rayleigh period follows the same scaling");

    snap.buildings[0].storeys[0].height_m = 3.2;
    let mut rows = wall_rows(&snap, semio_s_artifact_norm_en1998_model::StructuralMaterial::Rc);
    let storey = &snap.buildings[0].storeys[0];
    let uniform = wall_plan::wall_plan_of_storey(&wall_plan::placed_walls_of(&rows), storey).expect("gross plan");
    rows.iter_mut().for_each(|m| m.effective_stiffness_basis = semio_s_artifact_norm_en1998_model::StiffnessBasis::Simplified);
    let halved = wall_plan::wall_plan_of_storey(&wall_plan::placed_walls_of(&rows), storey).expect("uniform cracked plan");
    close_value(halved.stiffness_x, 0.5 * uniform.stiffness_x, "uniform factor scales the wall stiffness");
    close_value(halved.centre_of_stiffness_x_m, uniform.centre_of_stiffness_x_m, "uniform factor leaves the centre");
    close_value(halved.radius_x_m, uniform.radius_x_m, "uniform factor leaves the radii");
    for (row, basis) in rows.iter_mut().zip([semio_s_artifact_norm_en1998_model::StiffnessBasis::Simplified, semio_s_artifact_norm_en1998_model::StiffnessBasis::Declared, semio_s_artifact_norm_en1998_model::StiffnessBasis::Declared, semio_s_artifact_norm_en1998_model::StiffnessBasis::Simplified]) {
        (row.effective_stiffness_basis, row.effective_stiffness_ratio) = (basis, 1.0);
    }
    let mixed = wall_plan::wall_plan_of_storey(&wall_plan::placed_walls_of(&rows), storey).expect("mixed plan");
    close("cracked_wall_cs_x", mixed.centre_of_stiffness_x_m);
    close("cracked_wall_cs_y", mixed.centre_of_stiffness_y_m);
    close("cracked_wall_k_x", mixed.stiffness_x);
    close("cracked_wall_k_y", mixed.stiffness_y);
    close("cracked_wall_r_x", mixed.radius_x_m);
    close("cracked_wall_r_y", mixed.radius_y_m);
    assert!((mixed.centre_of_stiffness_x_m - uniform.centre_of_stiffness_x_m).abs() > 1e-3, "walls with different factors move the stiffness centre");
    assert_eq!(mixed.stiffness_factor_text(), "50–100 %");
}

#[test]
fn a_declared_stiffness_share_outside_zero_to_one_fails_while_the_simplified_basis_ignores_the_share() {
    let mut snap = En1998Snapshot::compliant_de_office();
    let id = snap.buildings[0].id.clone();
    let status = |snap: &En1998Snapshot| inferences::evaluate(snap).checks.iter().find(|c| c.id == format!("en1998.1.{id}.t1Given")).map(|c| c.status).expect("t1Given check");
    (snap.buildings[0].storey_stiffness_basis, snap.buildings[0].storey_stiffness_ratio) = (semio_s_artifact_norm_en1998_model::StiffnessBasis::Declared, 1.5);
    assert_eq!(status(&snap), CheckStatus::Fail, "a declared share above 1 is invalid");
    snap.buildings[0].storey_stiffness_basis = semio_s_artifact_norm_en1998_model::StiffnessBasis::Simplified;
    assert_ne!(status(&snap), CheckStatus::Fail, "the share is ignored under the simplified basis");
    close_value(cracked_stiffness::building_factor(&snap.buildings[0]), cracked_stiffness::simplified_factor(), "simplified basis uses the registry factor");
}

fn close_value(actual: f64, expected: f64, what: &str) {
    assert!((actual - expected).abs() <= 1e-9 + 1e-9 * expected.abs(), "{what}: expected {expected}, got {actual}");
}

#[semio_framework_async_macros::async_test]
async fn joints_of_the_top_storey_of_a_multi_storey_building_are_exempt_from_the_capacity_design_rule() {
    let mut snap = En1998Snapshot::compliant_de_office();
    let building = snap.buildings[0].id.clone();
    let storeys: Vec<String> = snap.buildings[0].storeys.iter().map(|s| s.id.clone()).collect();
    assert!(storeys.len() > 1, "the office has several storeys");
    let joint = |id: &str, storey: &str| semio_s_artifact_norm_en1998_model::En1998Joint { id: id.into(), building_id: building.clone(), storey_id: storey.into(), column_id: "col-c1".into(), beam_id: "beam-b1".into(), x_m: 4.0, y_m: 4.0, column_moment_rd_nm: 5.0e6, beam_moment_rd_nm: 6.0e6 };
    snap.joints = vec![joint("lower", &storeys[0]), joint("top", storeys.last().expect("top storey"))];
    assert!(!joints::is_top_storey_exempt(&snap.buildings[0], &snap.joints[0]));
    assert!(joints::is_top_storey_exempt(&snap.buildings[0], &snap.joints[1]));
    let report = inferences::evaluate(&snap);
    let find = |id: &str| report.checks.iter().find(|c| c.id == format!("en1998.1.{building}.capacityDesign.joint.{id}")).unwrap_or_else(|| panic!("joint check {id}"));
    assert_eq!(find("lower").status, CheckStatus::Fail, "ΣM_Rc below 1.3 ΣM_Rb fails below the top storey");
    assert_eq!(find("top").status, CheckStatus::NotApplicable, "the same resistances at the top storey are exempt");
    let mut single = snap.clone();
    single.buildings[0].storeys.truncate(1);
    single.joints = vec![joint("only", &storeys[0])];
    assert!(!joints::is_top_storey_exempt(&single.buildings[0], &single.joints[0]), "a single-storey building has no exemption");
}

fn sectioned_assessment() -> En1998Snapshot {
    let mut snap = En1998Snapshot::compliant_de_multipart();
    let a = &mut snap.assessments[0];
    (a.section_depth_m, a.section_width_m, a.effective_depth_m, a.shear_span_m, a.axial_force_n) = (0.5, 0.3, 0.45, 2.0, 100.0e3);
    (a.tension_steel_area_m2, a.compression_steel_area_m2, a.bar_diameter_mm, a.steel_yield_mpa, a.concrete_strength_mpa) = (1.8e-3, 0.9e-3, 20.0, 500.0, 30.0);
    (a.stirrup_leg_area_m2, a.stirrup_spacing_m, a.stirrup_yield_mpa, a.core_width_m, a.core_depth_m, a.restrained_bar_count, a.restrained_bar_spacing_m) = (1.57e-4, 0.2, 500.0, 0.24, 0.44, 4.0, 0.12);
    a.chord_rotation_yield_rad = 0.0;
    a.chord_rotation_ultimate_rad = 0.0;
    a.chord_rotation_demand_rad = 0.01;
    snap
}

#[semio_framework_async_macros::async_test]
async fn the_cyclic_shear_check_verifies_the_brittle_mechanism_with_a_stirrup_remedy_that_fixes_it() {
    let mut snap = sectioned_assessment();
    let silent = inferences::evaluate(&snap);
    let unentered = find(&silent, ".cyclicShear");
    assert_eq!(unentered.status, CheckStatus::UnverifiedBasis);
    assert!(unentered.explanation.en.contains("shear demand V_Ed"), "{}", unentered.explanation.en);
    snap.assessments[0].shear_force_demand_n = 1.0;
    let yielding = inferences::evaluate(&snap);
    let hinge = find(&yielding, ".cyclicShear");
    assert!((hinge.computed.value - 229_390.0).abs() <= 5.0e-3 * hinge.computed.value, "a yielding member carries the shear of its own flexural strength: {}", hinge.computed.value);
    assert!(hinge.explanation.en.contains("the member yields in bending") && hinge.explanation.de.contains("das Bauteil fließt auf Biegung"));
    snap.assessments[0].chord_rotation_demand_rad = 0.004;
    let capacity = part_3_state::assessment_shear_capacity(&snap.assessments[0], AnnexChoice::De).expect("capacity").resistance_n;
    assert!(capacity > 0.0);
    snap.assessments[0].shear_force_demand_n = 0.5 * capacity;
    let ok = inferences::evaluate(&snap);
    let check = find(&ok, ".cyclicShear");
    assert!(holds(check.status));
    assert!((check.utilization - 0.5).abs() < 1e-9, "{}", check.utilization);
    snap.assessments[0].shear_force_demand_n = -1.5 * capacity;
    let reversed = inferences::evaluate(&snap);
    assert_eq!(find(&reversed, ".cyclicShear").status, CheckStatus::Fail);
    assert!((find(&reversed, ".cyclicShear").utilization - 1.5).abs() < 1e-9);
    snap.assessments[0].shear_force_demand_n = 1.5 * capacity;
    let bad = inferences::evaluate(&snap);
    let check = find(&bad, ".cyclicShear");
    assert_eq!(check.status, CheckStatus::Fail);
    assert!((check.utilization - 1.5).abs() < 1e-9, "{}", check.utilization);
    let remedy = check.remedies.first().expect("a remedy");
    assert!(remedy.target.path.ends_with(".stirrupSpacingM") || remedy.target.path.ends_with(".shearForceDemandN"), "{}", remedy.target.path);
    if remedy.target.path.ends_with(".stirrupSpacingM") {
        snap.assessments[0].stirrup_spacing_m = remedy.required.value * 0.999;
        let fixed = part_3_state::assessment_shear_capacity(&snap.assessments[0], AnnexChoice::De).expect("capacity").resistance_n;
        assert!(fixed >= snap.assessments[0].shear_force_demand_n, "{fixed}");
    }
}

#[semio_framework_async_macros::async_test]
async fn brittle_strengths_divide_by_cf_and_the_partial_factor_so_a_lower_knowledge_level_lowers_the_shear_capacity() {
    let mut snap = sectioned_assessment();
    snap.assessments[0].limit_state = semio_s_artifact_norm_en1998_model::LimitState::Nc;
    snap.assessments[0].knowledge_level = semio_s_artifact_norm_en1998_model::KnowledgeLevel::Kl3;
    let kl3 = part_3_state::assessment_shear_capacity(&snap.assessments[0], AnnexChoice::De).expect("kl3").resistance_n;
    snap.assessments[0].knowledge_level = semio_s_artifact_norm_en1998_model::KnowledgeLevel::Kl1;
    let kl1 = part_3_state::assessment_shear_capacity(&snap.assessments[0], AnnexChoice::De).expect("kl1").resistance_n;
    assert!(kl1 < kl3, "{kl1} {kl3}");
}

#[semio_framework_async_macros::async_test]
async fn the_pushover_at_knowledge_level_one_warns_with_a_remedy_that_raises_the_level() {
    let mut snap = sectioned_assessment();
    let building = snap.assessments[0].supported_building_id.clone();
    snap.buildings.iter_mut().filter(|b| b.id == building).for_each(|b| b.storeys.iter_mut().for_each(|s| s.shear_resistance_n = 1.0e7));
    snap.assessments[0].knowledge_level = semio_s_artifact_norm_en1998_model::KnowledgeLevel::Kl2;
    assert!(holds(find(&inferences::evaluate(&snap), ".analysisMethod").status));
    snap.assessments[0].knowledge_level = semio_s_artifact_norm_en1998_model::KnowledgeLevel::Kl1;
    let report = inferences::evaluate(&snap);
    let check = find(&report, ".analysisMethod");
    assert_eq!(check.status, CheckStatus::Warning);
    assert!(check.remedies.iter().any(|r| r.target.path.ends_with(".knowledgeLevel")));
}

#[semio_framework_async_macros::async_test]
async fn the_assessment_rows_of_the_registry_exist_are_unverified_and_hold_the_spec_values() {
    for (id, value) in [("cf.kl1", 1.35), ("cf.kl2", 1.20), ("cf.kl3", 1.00), ("return-period.nc", 2475.0), ("return-period.sd", 475.0), ("return-period.dl", 225.0), ("return-period.exponent", 3.0), ("shear.axial-limit", 0.55), ("shear.ductility-cap", 5.0), ("shear.ductility-slope", 0.05), ("shear.base", 0.16), ("shear.rho-min", 0.5), ("shear.slenderness-slope", 0.16), ("shear.slenderness-cap", 5.0)] {
        let id = format!("ndp.en1998.en3.{id}");
        let entry = semio_s_plugin_norm_compliance::ndp(&id).unwrap_or_else(|| panic!("registry row {id} missing"));
        assert_eq!(entry.status, semio_s_plugin_norm_compliance::NdpStatus::Unverified, "{id}");
        assert_eq!(semio_s_plugin_norm_compliance::ndp_common(&id), value, "{id}");
    }
    assert_eq!(semio_s_plugin_norm_compliance::ndp_number("ndp.en1998.en3.na.return-period", AnnexChoice::De), 475.0);
    assert!(semio_s_plugin_norm_compliance::ndp_number_opt("ndp.en1998.en3.na.return-period", AnnexChoice::En).is_none());
}

#[semio_framework_async_macros::async_test]
async fn the_limit_state_check_reports_the_return_period_and_under_the_german_annex_the_na_period() {
    let report = inferences::evaluate(&sectioned_assessment());
    let explanation = &find(&report, ".limitState").explanation;
    assert!(explanation.en.contains("T_R = ") && explanation.en.contains("NA-DE fixes T_R = 475"), "{}", explanation.en);
    assert!(explanation.de.contains("NA-DE legt T_R = 475"), "{}", explanation.de);
}

#[semio_framework_async_macros::async_test]
async fn under_the_german_annex_the_capacity_demand_does_not_depend_on_the_limit_state() {
    let utilisation = |annex: semio_s_plugin_norm_compliance::AnnexChoice, state: semio_s_artifact_norm_en1998_model::LimitState| {
        let mut snap = sectioned_assessment();
        snap.annex = annex;
        snap.assessments[0].limit_state = state;
        snap.assessments[0].r_k_n = 1.0e6;
        find(&inferences::evaluate(&snap), ".capacity").utilization
    };
    use semio_s_artifact_norm_en1998_model::LimitState::{Nc, Sd};
    let (de_nc, de_sd) = (utilisation(AnnexChoice::De, Nc), utilisation(AnnexChoice::De, Sd));
    assert!((de_nc - de_sd).abs() <= 1e-9 * de_sd.max(1.0), "{de_nc} {de_sd}");
    assert!(de_sd > 0.0, "the demand is evaluated");
}

/// 📄️ A committed outcome document by the name of its folder.
pub(crate) fn outcome_document(name: &str) -> En1998Snapshot {
    let path = family_any_dir().join(format!("🧪️tests/🧫️fixtures/🚦️check-outcome/{name}/🔣️.json"));
    serde_json::from_slice(&std::fs::read(path).expect("committed document")).expect("snapshot")
}

#[semio_framework_async_macros::async_test]
async fn the_tie_beam_force_is_the_ground_type_coefficient_times_alpha_s_and_the_larger_supported_weight() {
    let report = inferences::evaluate(&outcome_document("seismic-tie-slope-pass"));
    let tie = find(&report, "tb-1.tie");
    let doc = outcome_document("seismic-tie-slope-pass");
    let weight = |building: &str| {
        let b = doc.buildings.iter().find(|b| b.id == building).expect("building");
        b.storeys.iter().map(|s| part_1::storey_gravity_n(s).1).sum::<f64>()
    };
    let (a_g, s) = (1.2 * 1.5 / 2.5, 1.25);
    let expected = 0.3 * (a_g / 9.81) * s * weight("bldg-office").max(weight("bldg-annex"));
    assert!((tie.computed.value - expected).abs() <= 1e-6 * expected, "N_tie={} expected={expected}", tie.computed.value);
    assert_eq!(tie.status, CheckStatus::UnverifiedBasis);
    assert!((tie.utilization - 0.5590716996).abs() < 1e-6, "{}", tie.utilization);
    assert!((find(&report, "tb-1.displacement").utilization - 1.0 / 3.0).abs() < 1e-12);
    let failing = inferences::evaluate(&outcome_document("seismic-tie-slope-fail"));
    assert_eq!(find(&failing, "tb-1.tie").status, CheckStatus::Fail);
    assert_eq!(find(&failing, "tb-1.displacement").status, CheckStatus::Fail);
    assert_eq!(find(&report, "tb-1.displacement").status, CheckStatus::Pass);
    assert!(find(&report, "tb-1.displacement").explanation.en.contains(doc.tie_beams[0].displacement_limit_source.as_str()));
    let mut unsourced = outcome_document("seismic-tie-slope-fail");
    unsourced.tie_beams[0].displacement_limit_source = " ".into();
    names_missing(&inferences::evaluate(&unsourced), "tb-1.displacement", CheckStatus::UnverifiedBasis, &["displacementLimitSource"]);
    assert!(find(&failing, "tb-1.tie").remedies.iter().any(|r| r.target.path.ends_with(".steelArea")));
}

#[semio_framework_async_macros::async_test]
async fn ground_types_without_a_registered_tie_coefficient_are_not_applicable_and_dangling_ends_fail() {
    let mut doc = outcome_document("seismic-tie-slope-pass");
    doc.site.en_ground_type = semio_s_artifact_norm_en1998_model::EnGroundType::A;
    assert_eq!(find(&inferences::evaluate(&doc), "tb-1.tie").status, CheckStatus::UnverifiedBasis, "the German annex takes the ground type of the ground combination");
    doc.site.de_ground_combo = semio_s_artifact_norm_en1998_model::DeGroundCombo::AR;
    assert_eq!(find(&inferences::evaluate(&doc), "tb-1.tie").status, CheckStatus::NotApplicable);
    let mut dangling = outcome_document("seismic-tie-slope-pass");
    dangling.tie_beams[0].foundation_b_id = "fd-9".into();
    let report = inferences::evaluate(&dangling);
    assert_eq!(find(&report, "tb-1.foundationBId").status, CheckStatus::Fail);
    assert!(report.checks.iter().all(|c| c.id != "en1998.5.tb-1.tie"));
}

#[semio_framework_async_macros::async_test]
async fn the_seismic_slope_factor_is_the_least_bishop_factor_of_the_given_and_the_critical_circle() {
    let pass = inferences::evaluate(&outcome_document("seismic-tie-slope-pass"));
    let slope = find(&pass, "sl-1.slope");
    assert_eq!(slope.status, CheckStatus::UnverifiedBasis);
    assert!((slope.utilization - 0.866431290).abs() < 1e-5, "{}", slope.utilization);
    assert!((slope.computed.value - 1.0 / slope.utilization).abs() < 1e-9);
    let fail = inferences::evaluate(&outcome_document("seismic-tie-slope-fail"));
    let failing = find(&fail, "sl-1.slope");
    assert_eq!(failing.status, CheckStatus::Fail);
    assert!(failing.remedies.iter().any(|r| r.target.path.ends_with(".frictionAngle")) && failing.remedies.iter().any(|r| r.target.path.ends_with(".angle")));
    let mut doc = outcome_document("seismic-tie-slope-pass");
    doc.slopes[0].governing_layer_id = "l9".into();
    assert_eq!(find(&inferences::evaluate(&doc), "sl-1.slope").status, CheckStatus::Fail);
}

/// 🪨️ The slope check knows one soil: a softer layer within reach of the circles leaves a passing slope open and is named, a stiffer or a deeper one does not.
#[semio_framework_async_macros::async_test]
async fn a_softer_layer_under_the_slope_leaves_the_single_soil_check_open() {
    let slope = |velocity: f64, blows: f64, cover: f64| {
        let mut document = outcome_document("seismic-tie-slope-pass");
        let mut layer = document.soil_layers.iter().find(|layer| layer.id == document.slopes[0].governing_layer_id).expect("governing layer").clone();
        layer.id = "l-below".into();
        (layer.shear_wave_velocity_m_s, layer.n1_60) = (velocity, blows);
        document.soil_layers.iter_mut().for_each(|own| own.thickness_m = cover);
        document.soil_layers.push(layer);
        find(&inferences::evaluate(&document), "sl-1.slope").clone()
    };
    for soft in [slope(150.0, 30.0, 3.0), slope(900.0, 4.0, 3.0), slope(0.0, 0.0, 3.0)] {
        assert_eq!((soft.status, soft.utilization), (CheckStatus::UnverifiedBasis, 0.0));
        assert!(soft.explanation.en.contains("l-below") && soft.explanation.de.contains("l-below"), "{}", soft.explanation.en);
    }
    assert!(slope(900.0, 50.0, 3.0).utilization > 0.5 && slope(150.0, 4.0, 40.0).utilization > 0.5);
}

/// 🌾️ A silo that holds only while it is partly filled names the full silo and the missing discharge pressure.
#[semio_framework_async_macros::async_test]
async fn a_partly_filled_silo_names_the_full_silo_and_the_uncovered_discharge() {
    let mut document = En1998Snapshot::compliant_de_multipart();
    document.silos[0].filling_ratio = 0.5;
    let demand = find(&inferences::evaluate(&document), "si-1.wall").computed.value;
    document.silos[0].n_rd_n = 1.01 * demand;
    let wall = find(&inferences::evaluate(&document), "si-1.wall").clone();
    assert_eq!(wall.status, CheckStatus::UnverifiedBasis);
    assert!(wall.utilization < 1.0 && wall.remedies.iter().any(|remedy| remedy.target.path.ends_with(".fillingRatio") && !remedy.applicable));
    assert!(wall.explanation.en.contains("discharge") && wall.explanation.de.contains("Entleeren"));
}

/// ⛰️ An amplification below 1 or a transfer factor below the registry value would lower the demand and hide a failure; the larger value governs.
#[semio_framework_async_macros::async_test]
async fn an_entered_factor_below_its_lower_limit_does_not_lower_the_demand() {
    let slope = |amplification: f64| {
        let mut doc = outcome_document("seismic-tie-slope-pass");
        doc.slopes[0].topographic_amplification = amplification;
        find(&inferences::evaluate(&doc), "sl-1.slope").utilization
    };
    assert_eq!(slope(0.5), slope(1.0));
    let shear = |gamma_d: f64| {
        let mut doc = En1998Snapshot::compliant_de_office();
        doc.diaphragms = vec![semio_s_artifact_norm_en1998_model::En1998Diaphragm { gamma_d, ..diaphragm_row(&doc, 0.25) }];
        find(&inferences::evaluate(&doc), ".diaphragm.dia-1.shear").utilization
    };
    assert_eq!(shear(0.5), shear(0.0));
    assert!(shear(2.0) > shear(0.0));
}

/// 🏷️ The name of a committed document states its verdict: `-pass` has no failing check, `-fail` has at least one.
#[semio_framework_async_macros::async_test]
async fn every_outcome_document_keeps_the_promise_of_its_name() {
    let folder = family_any_dir().join("🧪️tests/🧫️fixtures/🚦️check-outcome");
    let (mut names, mut broken) = (0, Vec::new());
    for entry in std::fs::read_dir(folder).expect("outcome documents") {
        let folder = entry.expect("entry").path();
        let name = folder.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
        let expects_failure = name.ends_with("-fail");
        if !folder.join("🔣️.json").is_file() || (!expects_failure && !name.ends_with("-pass")) {
            continue;
        }
        names += 1;
        let failing: Vec<_> = inferences::evaluate(&outcome_document(&name)).checks.into_iter().filter(|c| c.status == CheckStatus::Fail).map(|c| c.id).collect();
        if failing.is_empty() == expects_failure {
            broken.push(format!("{name}: {failing:?}"));
        }
    }
    assert!(names >= 20 && broken.is_empty(), "{names} documents, broken:\n{}", broken.join("\n"));
}

#[semio_framework_async_macros::async_test]
async fn a_steeper_site_amplification_lowers_the_slope_factor() {
    let mut doc = outcome_document("seismic-tie-slope-pass");
    let flat = find(&inferences::evaluate(&doc), "sl-1.slope").computed.value;
    doc.slopes[0].topographic_amplification = 1.4;
    assert!(find(&inferences::evaluate(&doc), "sl-1.slope").computed.value < flat);
}

/// 🔀️ `document` once per value of every choice of the site, of the annex and of the rows, each with the path of what changed; of the buildings only the first is changed.
fn choice_changes(document: &En1998Snapshot) -> Vec<(String, En1998Snapshot)> {
    use semio_s_artifact_norm_en1998_model::{AnalysisDirection, AnalysisMethodChoice, BearingDevice, DiaphragmMaterial, DriftLimitClass, DuctilityClass, EnGroundType, EnSpectrumType, ImportanceClass, ImposedCategory, KnowledgeLevel, LimitState, MemberKind, PierStiffnessBasis, StiffnessBasis, StructuralMaterial, StructuralModel, SystemType, T1Method};
    let mut changes = Vec::new();
    let mut put = |path: String, edit: &dyn Fn(&mut En1998Snapshot)| {
        let mut changed = document.clone();
        edit(&mut changed);
        changes.push((path, changed));
    };
    let methods = [AnalysisMethodChoice::Derived, AnalysisMethodChoice::Lf, AnalysisMethodChoice::Mrs, AnalysisMethodChoice::Pushover, AnalysisMethodChoice::Nlth];
    let materials = [StructuralMaterial::Rc, StructuralMaterial::Steel, StructuralMaterial::Composite, StructuralMaterial::Timber, StructuralMaterial::Masonry];
    let categories = [ImposedCategory::A, ImposedCategory::E, ImposedCategory::H, ImposedCategory::Snow, ImposedCategory::TrafficRoadSevere];
    [AnnexChoice::De, AnnexChoice::En].into_iter().for_each(|v| put("annex".into(), &|d| d.annex = v));
    [DeGroundCombo::AR, DeGroundCombo::BR, DeGroundCombo::CR, DeGroundCombo::BT, DeGroundCombo::CT, DeGroundCombo::CS].into_iter().for_each(|v| put("site.deGroundCombo".into(), &|d| d.site.de_ground_combo = v));
    [EnGroundType::A, EnGroundType::B, EnGroundType::C, EnGroundType::D, EnGroundType::E].into_iter().for_each(|v| put("site.enGroundType".into(), &|d| d.site.en_ground_type = v));
    [EnSpectrumType::Type1, EnSpectrumType::Type2].into_iter().for_each(|v| put("site.enSpectrumType".into(), &|d| d.site.en_spectrum_type = v));
    [ImportanceClass::I, ImportanceClass::Ii, ImportanceClass::Iii, ImportanceClass::Iv].into_iter().for_each(|v| put("site.importanceClass".into(), &|d| d.site.importance_class = v));
    [T1Method::Ct, T1Method::Rayleigh, T1Method::Given].into_iter().for_each(|v| put("buildings.0.t1Method".into(), &|d| d.buildings[0].t1_method = v));
    [DriftLimitClass::Brittle, DriftLimitClass::Ductile, DriftLimitClass::Isolated].into_iter().for_each(|v| put("buildings.0.driftLimitClass".into(), &|d| d.buildings[0].drift_limit_class = v));
    [StiffnessBasis::Simplified, StiffnessBasis::Declared].into_iter().for_each(|v| put("buildings.0.storeyStiffnessBasis".into(), &|d| d.buildings[0].storey_stiffness_basis = v));
    [StructuralModel::Planar, StructuralModel::Spatial, StructuralModel::Unstated].into_iter().for_each(|v| put("buildings.0.structuralModel".into(), &|d| d.buildings[0].structural_model = v));
    [AnalysisDirection::X, AnalysisDirection::Y].into_iter().for_each(|v| put("buildings.0.systems.0.direction".into(), &|d| d.buildings[0].systems.iter_mut().for_each(|s| s.direction = v)));
    [SystemType::Frame, SystemType::Wall, SystemType::Dual, SystemType::Masonry].into_iter().for_each(|v| put("buildings.0.systems.0.systemType".into(), &|d| d.buildings[0].systems.iter_mut().for_each(|s| s.system_type = v)));
    [DuctilityClass::Dcl, DuctilityClass::Dcm, DuctilityClass::Dch].into_iter().for_each(|v| put("buildings.0.systems.0.ductilityClass".into(), &|d| d.buildings[0].systems.iter_mut().for_each(|s| s.ductility_class = v)));
    [MemberKind::Beam, MemberKind::Column, MemberKind::Wall, MemberKind::Brace].into_iter().for_each(|v| put("buildings.0.members.0.role".into(), &|d| d.buildings[0].members.iter_mut().for_each(|m| m.role = v)));
    [KnowledgeLevel::Kl1, KnowledgeLevel::Kl2, KnowledgeLevel::Kl3].into_iter().for_each(|v| put("assessments.0.knowledgeLevel".into(), &|d| d.assessments[0].knowledge_level = v));
    [LimitState::Nc, LimitState::Sd, LimitState::Dl].into_iter().for_each(|v| put("assessments.0.limitState".into(), &|d| d.assessments[0].limit_state = v));
    [DiaphragmMaterial::Concrete, DiaphragmMaterial::Timber, DiaphragmMaterial::SteelDeck].into_iter().for_each(|v| put("diaphragms.0.material".into(), &|d| d.diaphragms[0].material = v));
    [PierStiffnessBasis::Declared, PierStiffnessBasis::Computed].into_iter().for_each(|v| put("piers.0.stiffnessBasis".into(), &|d| d.piers[0].stiffness_basis = v));
    [BearingDevice::Fixed, BearingDevice::Elastomeric, BearingDevice::Sliding, BearingDevice::Isolator].into_iter().for_each(|v| put("bearings.0.device".into(), &|d| d.bearings[0].device = v));
    for v in methods {
        put("buildings.0.analysisMethod".into(), &|d| d.buildings[0].analysis_method = v);
        put("assessments.0.analysisMethod".into(), &|d| d.assessments[0].analysis_method = v);
    }
    for v in materials {
        put("buildings.0.systems.0.material".into(), &|d| d.buildings[0].systems.iter_mut().for_each(|s| s.material = v));
        put("buildings.0.members.0.material".into(), &|d| d.buildings[0].members.iter_mut().for_each(|m| m.material = v));
    }
    for v in categories {
        put("silos.0.contentCategory".into(), &|d| d.silos[0].content_category = v);
        put("tanks.0.contentCategory".into(), &|d| d.tanks[0].content_category = v);
        put("bridges.0.variables.0.category".into(), &|d| d.bridges[0].variables.iter_mut().for_each(|a| a.category = v));
        put("buildings.0.storeys.0.variables.0.category".into(), &|d| d.buildings[0].storeys.iter_mut().flat_map(|s| &mut s.variables).for_each(|a| a.category = v));
    }
    changes
}

/// 🧮️ A unit whose declared reads leave out a choice or a row keeps its old rows when that input changes: the shared law cannot see it for a choice, whose changed text is no value, nor for a number that must cross a limit. Under the EN annex the ground type follows the soil layers, so a softer layer reaches every building.
#[test]
fn every_unit_declares_the_choices_and_the_other_rows_it_reads() {
    use inferences::En1998Units;
    use semio_s_plugin_norm_compliance::incremental_evaluation::UnitSource;
    let (mut undeclared, mut moved) = (std::collections::BTreeSet::new(), std::collections::BTreeSet::new());
    for annex in [AnnexChoice::De, AnnexChoice::En] {
        let mut document = outcome_document("isolation-pass");
        document.annex = annex;
        document.site.a_gr = 1.5;
        document.site.liquefiable_layer = false;
        (document.site.soft_clay_thickness_m, document.site.alluvium_thickness_m) = (0.0, 0.0);
        let mut changes = choice_changes(&document);
        let mut put = |path: &str, edit: &dyn Fn(&mut En1998Snapshot)| {
            let mut changed = document.clone();
            edit(&mut changed);
            changes.push((path.to_owned(), changed));
        };
        for v_s in [120.0, 900.0] {
            put("soilLayers.0.shearWaveVelocityMS", &|d| d.soil_layers.iter_mut().for_each(|l| l.shear_wave_velocity_m_s = v_s));
        }
        put("soilLayers.0.foundationId", &|d| d.soil_layers.iter_mut().for_each(|l| l.foundation_id.clear()));
        put("slopes.0.angle", &|d| d.slopes[0].angle *= 0.1);
        put("slopes.0.governingLayerId", &|d| d.slopes[0].governing_layer_id.clear());
        put("bearings.0.stiffnessNPerM", &|d| d.bearings.iter_mut().for_each(|b| b.stiffness_n_per_m *= 0.1));
        put("piers.0.heightM", &|d| d.piers.iter_mut().for_each(|p| p.height_m *= 1.5));
        put("tanks.1.id", &|d| d.tanks.push(d.tanks[0].clone()));
        put("assessments.1.id", &|d| d.assessments[1].id = d.assessments[0].id.clone());
        let units = En1998Units::units(&document);
        let rows: Vec<_> = units.iter().map(|unit| unit.execute(&document)).collect();
        for (path, changed) in &changes {
            for (unit, before) in units.iter().zip(&rows) {
                let covered = unit.reads.covers(path);
                let document_wide = path == "annex" || path.starts_with("site.") || path == "soilLayers.0.shearWaveVelocityMS";
                if (covered && !(document_wide && unit.id.0.starts_with("buildings:"))) || unit.execute(changed) == *before {
                    continue;
                }
                moved.insert(format!("{annex:?} {path}"));
                if !covered {
                    undeclared.insert(format!("{annex:?}: {:?} reads {path}", unit.id));
                }
            }
        }
    }
    assert!(undeclared.is_empty(), "{undeclared:#?}");
    for path in ["De annex", "De site.deGroundCombo", "De site.importanceClass", "En site.enSpectrumType", "En soilLayers.0.shearWaveVelocityMS"] {
        assert!(moved.contains(path), "{path} moves no building: {moved:?}");
    }
}

/// 🪨 Table 5.1 cap of the sliding demand: the design base shear of a system whose q exceeds q_max is evaluated at q_max (plateau S_d = a_g·γ_I·S·2.5/q_max, hand value), reduced by 0.8 on an irregular elevation, with λ = 0.85 for T1 ≤ 2 T_C and more than two storeys; the oracle mirror `design_base_shear` of `🔮️oracles/🚦️check-outcome/🐍️.py` computes the same.
#[semio_framework_async_macros::async_test]
async fn the_design_base_shear_caps_q_at_the_table_5_1_limit_and_reduces_it_for_irregular_elevation() {
    let mut doc = En1998Snapshot::compliant_de_office();
    let system = &mut doc.buildings[0].systems[0];
    system.q0 = 50.0;
    let q_max = part_1::q_max_for_system(system.system_type, system.material, system.ductility_class);
    let (a_g, gamma_i, s, tb, tc, td, t1, mass) = (2.0, 1.0, 1.0, 0.15, 0.5, 2.0, 0.5, 1000.0);
    let regular = part_1::design_base_shear(Some(system), true, 3, mass, t1, a_g, gamma_i, s, tb, tc, td);
    assert!(regular.q > q_max);
    let expected_s_d = a_g * gamma_i * s * 2.5 / q_max;
    assert!((regular.s_d - expected_s_d).abs() < 1e-9 * expected_s_d, "{} != {expected_s_d}", regular.s_d);
    assert!((regular.f_b - expected_s_d * mass * 0.85).abs() < 1e-6 * regular.f_b);
    let irregular = part_1::design_base_shear(Some(system), false, 3, mass, t1, a_g, gamma_i, s, tb, tc, td);
    let expected_irregular = a_g * gamma_i * s * 2.5 / (q_max * 0.8);
    assert!((irregular.s_d - expected_irregular).abs() < 1e-9 * expected_irregular);
}

/// 📇️ Only an irregular elevation cites the registry row of the factor on q, and the q limit never does.
#[semio_framework_async_macros::async_test]
async fn the_reduced_behaviour_factor_is_cited_where_it_counts() {
    let mut doc = En1998Snapshot::compliant_de_office();
    let cited = |doc: &En1998Snapshot, tail: &str| inferences::check_full_seismic(doc).checks.iter().any(|c| c.id.ends_with(tail) && c.ndps().iter().any(|id| id == part_1::ELEVATION_Q_FACTOR));
    assert!(!cited(&doc, ".baseShear") && !cited(&doc, ".regularity.claim"));
    doc.buildings[0].elevation_regular = false;
    assert!(cited(&doc, ".baseShear") && cited(&doc, ".regularity.claim") && !cited(&doc, ".qLimit"));
}

/// 🛡️ The foundation takes 1.4 times the seismic effects of a dissipative building (EN 1998-1 4.4.2.6(8)), at most the elastic response (q = 1), and the plain effects of a low-dissipative one.
#[semio_framework_async_macros::async_test]
async fn the_foundation_overstrength_follows_the_dissipation_of_the_structure_and_stops_at_the_elastic_response() {
    use semio_s_artifact_norm_en1998_model::DuctilityClass;
    let mut system = En1998Snapshot::compliant_de_office().buildings[0].systems[0].clone();
    (system.q0, system.alpha_u_over_alpha_1, system.k_w) = (3.0, 1.0, 1.0);
    let factor = |system: &semio_s_artifact_norm_en1998_model::En1998System, t1: f64| part_1::foundation_overstrength(Some(system), true, t1, 1.25, 0.05, 0.25, 2.0);
    system.ductility_class = DuctilityClass::Dcm;
    assert!((factor(&system, 0.2) - 1.4).abs() < 1e-12);
    assert!((factor(&system, 0.0) - 1.0).abs() < 1e-12);
    let rising: f64 = (2.0 / 3.0 + 0.2 * (2.5 - 2.0 / 3.0)) / (2.0 / 3.0 + 0.2 * (2.5 / 3.0 - 2.0 / 3.0));
    assert!((factor(&system, 0.01) - rising.min(1.4)).abs() < 1e-12);
    system.q0 = 1.5;
    assert_eq!(factor(&system, 0.2), 1.0);
    (system.q0, system.ductility_class) = (3.0, DuctilityClass::Dcl);
    assert_eq!(factor(&system, 0.2), 1.0);
}

/// 🌉 The bridge mass takes ψ_2,1 of railway traffic without the building factor φ: 9.81 MN + 0.3·9.81 MN give 1300 t (EN 1998-2 4.1.2).
#[semio_framework_async_macros::async_test]
async fn the_bridge_mass_takes_the_quasi_permanent_traffic_without_the_occupancy_factor() {
    let traffic = semio_s_artifact_norm_en1998_model::En1998VariableAction { id: "q".into(), category: semio_s_artifact_norm_en1998_model::ImposedCategory::TrafficRail, qk_n: 9.81e6 };
    assert!((part_2::seismic_mass_kg(9.81e6, &[traffic]) - 1.3e6).abs() < 1e-6);
}

/// 🧮️ The seismic combination gives the governing values of the shared EN 1990 vectors: the relieving variable load is left out, the seismic action acts in both directions, and an interaction is one weighted sum.
#[semio_framework_async_macros::async_test]
async fn the_seismic_combination_reproduces_the_shared_vectors() {
    let document: serde_json::Value = serde_json::from_str(include_str!("../../../../../../../../../📇️registry/🧮️combination-vectors/🧫️fixtures/🔣️.json")).expect("vectors");
    let list = |value: &serde_json::Value| value.as_array().expect("list").clone();
    let number = |value: &serde_json::Value| value.as_f64().expect("number");
    let near = |actual: f64, expected: f64, name: &str| assert!((actual - expected).abs() <= 1e-9 * expected.abs().max(1.0), "{name}: {actual} against {expected}");
    let mut compared = 0;
    for case in list(&document["cases"]) {
        let loads = list(&case["loads"]);
        let combined = |share: &dyn Fn(&str) -> f64| {
            let of = |class: &str| loads.iter().filter(|load| load["class"] == class).map(|load| (share(load["id"].as_str().expect("id")), load.clone())).collect::<Vec<_>>();
            let quasi_permanent: Vec<f64> = of("variable").iter().map(|(value, load)| value * number(&load["psi"][2])).collect();
            part_1::seismic_combination(of("permanent").iter().map(|row| row.0).sum(), &quasi_permanent, of("seismic").iter().map(|row| row.0).sum())
        };
        let effects = list(&case["effects"]);
        let share = |effect: &str, load: &str| number(&effects.iter().find(|row| row["id"] == effect).expect("effect")["characteristic"][load]);
        for expected in list(&case["situations"]).iter().filter(|row| row["situation"] == "seismic") {
            for (effect, governing) in expected["effects"].as_object().expect("effects") {
                let (least, greatest) = combined(&|load| share(effect, load));
                near(least, number(&governing["min"]["value"]), effect);
                near(greatest, number(&governing["max"]["value"]), effect);
                if let Some(resistance) = expected["resistances"].get(effect) {
                    near((greatest / number(&resistance["positive"])).max(-least / number(&resistance["negative"])), number(&expected["utilisations"][effect]), effect);
                }
                compared += 1;
            }
            for interaction in list(&case["interactions"]) {
                let weights = interaction["weights"].as_object().expect("weights").clone();
                let (_, greatest) = combined(&|load| weights.iter().map(|(effect, weight)| number(weight) * share(effect, load)).sum());
                near(greatest, number(&expected["interactions"][interaction["id"].as_str().expect("id")]["value"]), "interaction");
                compared += 1;
            }
        }
    }
    assert_eq!(compared, 3);
}

/// 🏗 Table 4.2 reduces categories A–C below the roof only; vehicles, storage and snow keep φ = 1.0, and the gravity load of the P-Δ and foundation checks takes ψ₂ without φ.
#[semio_framework_async_macros::async_test]
async fn the_occupancy_factor_reduces_the_mass_of_categories_a_to_c_and_never_the_gravity_load() {
    use semio_s_artifact_norm_en1998_model::ImposedCategory as C;
    for (category, below) in [(C::A, 0.5), (C::B, 0.5), (C::C, 0.5), (C::D, 1.0), (C::E, 1.0), (C::F, 1.0), (C::G, 1.0), (C::H, 1.0), (C::Snow, 1.0), (C::Wind, 1.0)] {
        assert_eq!((part_1::phi_table_4_2(category, false, false), part_1::phi_table_4_2(category, true, false)), (below, 1.0), "{category:?}");
    }
    let mut storey = En1998Snapshot::compliant_de_office().buildings[0].storeys[0].clone();
    (storey.permanent_gk_n, storey.correlated_occupancy) = (1.0e6, true);
    (storey.variables[0].category, storey.variables[0].qk_n) = (C::B, 1.0e6);
    let (least, greatest) = part_1::storey_gravity_n(&storey);
    assert!((least - 1.0e6).abs() < 1e-6 && (greatest - 1.3e6).abs() < 1e-6);
    assert!((part_1::storey_seismic_action_n(&storey, false) - 1.24e6).abs() < 1e-6);
}

/// 🧭 The foundation and the assessment take the direction with the larger demand, not the first system; every rule of the document fails one check that the earlier rule let pass.
#[semio_framework_async_macros::async_test]
async fn the_foundation_and_the_assessment_follow_the_worse_direction_in_either_order() {
    let document = outcome_document("seismic-combination-patterns-fail");
    let mut swapped = document.clone();
    swapped.buildings.iter_mut().for_each(|building| building.systems.reverse());
    let (report, reversed) = (inferences::evaluate(&document), inferences::evaluate(&swapped));
    for (id, utilisation) in [("fd-2.sliding", 1.223967697), ("fd-2.bearing", 1.145598135), ("en1998.3.as-1.capacity", 1.19942188)] {
        assert!((find(&report, id).utilization - utilisation).abs() < 1e-6 * utilisation, "{id}: {}", find(&report, id).utilization);
        assert!((find(&reversed, id).utilization - utilisation).abs() < 1e-6 * utilisation, "{id} reversed");
    }
    for id in ["bldg-office.joint.gap", "en1998.3.as-1.cyclicShear", "bldg-annex.sys-x.drift.s1", "bldg-office.nonstructural.force", "bldg-annex.nonstructural.importance", "isolation.iso-1.displacement"] {
        assert_eq!(find(&report, id).status, CheckStatus::Fail, "{id}");
    }
    let category = find(&report, "bridges[id=br-1].variables[id=br-q1].category");
    assert_eq!(category.status, CheckStatus::Fail);
    assert!(category.remedies.iter().any(|remedy| remedy.target.path == "bridges[id=br-1].variables[id=br-q1].category"));
}

fn showcase_check(report: &CheckReport, id: &str) -> semio_s_plugin_norm_compliance::CheckResult {
    report.checks.iter().find(|c| c.id == id).unwrap_or_else(|| panic!("{id} missing")).clone()
}

/// 🫧 The excess pore pressure ratio of a showcase layer is the arcsine law of its settled factor of safety (the layer check stores F_L as its limit), and a liquefied layer under a gently sloping ground flags lateral spreading with a densification and a grading remedy.
#[semio_framework_async_macros::async_test]
async fn the_pore_pressure_ratio_follows_the_settled_factor_and_a_liquefied_slope_flags_lateral_spreading_with_remedies() {
    let report = inferences::evaluate(&En1998Snapshot::full_showcase());
    let factor = showcase_check(&report, "en1998.5.fd-3.layer.l7.liquefaction").limit.value;
    assert!(factor < 1.25, "{factor}");
    let r_u = showcase_check(&report, "en1998.5.fd-3.layer.l7.poreRatio");
    assert_eq!(r_u.status, CheckStatus::Info);
    assert!((r_u.computed.value - liquefaction_hazard::excess_pore_pressure_ratio(factor, 0.7, 0.34)).abs() < 1e-12);
    let spreading = showcase_check(&report, "en1998.5.fd-3.spreading");
    assert_eq!(spreading.status, CheckStatus::UnverifiedBasis);
    assert!((spreading.computed.value - 4.0).abs() < 1e-12);
    let targets: Vec<String> = spreading.remedies.iter().map(|r| r.target.path.clone()).collect();
    assert!(targets.contains(&"soilLayers[id=l7].n160".to_owned()) && targets.contains(&"slopes[id=sl-2].angle".to_owned()), "{targets:?}");
    assert!(spreading.remedies.iter().all(|remedy| !remedy.applicable), "no edit settles a row that stays open or goes away");
    let grading = spreading.remedies.iter().find(|r| r.target.path == "slopes[id=sl-2].angle").expect("grading");
    let level = format!("{:.3}", (0.1_f64 / 100.0).atan().to_degrees());
    assert!(grading.action.en.contains(&level) && grading.action.de.contains(&level.replace('.', ",")), "{}", grading.action.en);
}

/// 🏗️ The pile of the third showcase foundation buckles over the liquefied length of its layer l7 plus the depth to fixity: utilisation N_Ed/N_cr of the hand formula, and the head shear moment over the same length.
#[semio_framework_async_macros::async_test]
async fn the_pile_in_the_liquefied_showcase_layer_buckles_over_the_liquefied_length_plus_the_depth_to_fixity() {
    let showcase = En1998Snapshot::full_showcase();
    let report = inferences::evaluate(&showcase);
    let f = showcase.foundations.iter().find(|f| f.id == "fd-3").expect("fd-3");
    let ei = part_5::pile_bending_stiffness(f.pile_modulus_pa, f.pile_diameter_m);
    let beta = part_5::pile_beta_per_m(f.pile_modulus_pa, f.pile_diameter_m, f.pile_subgrade_modulus_n_m3);
    let l_eff = liquefaction_hazard::pile_effective_length_m(4.0, 1.0, beta, 1.0);
    let n_cr = liquefaction_hazard::pile_buckling_load_n(ei, l_eff);
    let buckling = showcase_check(&report, "en1998.5.fd-3.pile.liquefiedBuckling");
    assert!((buckling.utilization - f.pile_axial_load_n / n_cr).abs() < 1e-9 * (f.pile_axial_load_n / n_cr));
    let moment = showcase_check(&report, "en1998.5.fd-3.pile.liquefiedMoment");
    let expected = liquefaction_hazard::pile_unsupported_moment_nm(f.pile_head_shear_n, l_eff, true) / f.pile_moment_rd_nm;
    assert!((moment.utilization - expected).abs() < 1e-9 * expected);
}

/// 🛞 The showcase isolation system settles its equivalent linear state: the period of the maximum-period check is 2π √(M d/F) of the displacement and the isolation shear of the other checks, and the bridge shear resistance carries the isolation shear.
#[semio_framework_async_macros::async_test]
async fn the_showcase_isolation_system_settles_a_consistent_equivalent_linear_state() {
    let showcase = En1998Snapshot::full_showcase();
    let report = inferences::evaluate(&showcase);
    for (trace_id, own, other) in [
        ("SEI-53", "en1998.1.isolation.iso-office.", "en1998.2.isolation.iso-1."),
        ("BR-10", "en1998.2.isolation.iso-1.", "en1998.1.isolation.iso-office."),
    ] {
        let trace = inferences::spec_trace::TABLE.items.iter().find(|row| row.id == trace_id).unwrap().realisation;
        let ids = report.checks.iter().filter(|check| trace.matches_check_id(&check.id)).map(|check| check.id.as_str()).collect::<Vec<_>>();
        assert_eq!(ids.len(), 5, "{trace_id}: {ids:?}");
        assert!(ids.iter().all(|id| id.starts_with(own) && !id.starts_with(other)), "{trace_id}: {ids:?}");
    }
    let bridge = showcase.bridges.iter().find(|b| b.id == "br-1").expect("br-1");
    let mass = part_2::seismic_mass_kg(bridge.permanent_gk_n, &bridge.variables);
    let d = showcase_check(&report, "en1998.2.isolation.iso-1.displacement").computed.value;
    let force = showcase_check(&report, "en1998.2.isolation.iso-1.shear").computed.value;
    let t_eff = showcase_check(&report, "en1998.2.isolation.iso-1.maxPeriod").computed.value;
    assert!((t_eff - isolation::effective_period_s(mass, force / d)).abs() < 1e-9 * t_eff);
    let system = &showcase.isolation_systems[0];
    let law = isolation::Bilinear { strength_n: system.strength_n, post_yield_n_per_m: system.stiffness_n_per_m, yield_displacement_m: system.yield_displacement_m };
    assert!((law.force_n(d) - force).abs() < 1e-9 * force);
    assert!((showcase_check(&report, "en1998.2.isolation.iso-1.damping").computed.value - law.state(d, mass).damping).abs() < 1e-9);
}

#[semio_framework_async_macros::async_test]
async fn spec_rows_and_new_references_match_rust() {
    let script = family_any_dir().join("🔮️oracles/⚖️compliance/🐍️.py");
    let run = |flag: &str| {
        let output = semio_s_plugin_norm_compliance::python_oracle::command().arg(&script).arg(flag).output().expect("oracle");
        assert!(output.status.success(), "{flag}: {}", String::from_utf8_lossy(&output.stderr));
        serde_json::from_slice::<serde_json::Value>(&output.stdout).expect("json")
    };
    let rows = run("--spec-rows");
    for id in ["SEI-06", "SEI-48", "SEI-52", "GE-06", "GE-08", "BR-04", "BR-05", "AS-04", "AS-05", "ST-01", "TW-03"] {
        let values = rows.get(id).and_then(|row| row.get("values")).and_then(|values| values.as_object()).unwrap_or_else(|| panic!("{id}: no reference values"));
        assert!(!values.is_empty() && values.values().all(|v| v.as_f64().is_some_and(f64::is_finite)), "{id}: reference values must be finite numbers");
    }
    let formulas = run("--formulas");
    let mut pairs = Vec::new();
    let mut close = |key: &str, rust: f64| {
        let oracle = formulas.get(key).and_then(|v| v.as_f64()).unwrap_or_else(|| panic!("oracle key {key} missing"));
        assert!((oracle - rust).abs() <= 1e-9 * oracle.abs().max(1.0), "{key}: oracle={oracle} rust={rust}");
        pairs.push((key.to_string(), oracle, rust));
    };
    for (key, coefficient) in [("tie_force_b", 0.3), ("tie_force_c", 0.4), ("tie_force_d", 0.6)] {
        close(key, part_5::tie_force_n(coefficient, 9.81, 1.2, 2.0e6));
    }
    close("tie_util_c", part_5::tie_force_n(0.4, 9.81, 1.2, 2.0e6) / part_5::tie_resistance_n(6.0e-4, 435.0e6));
    let mass = 1.5e6 / 9.81;
    close("silo_n_ed", part_4::silo_axial_demand_n(mass, 0.6, 0.0));
    close("silo_n_ed_overturning", part_4::silo_axial_demand_n(mass, 0.6, part_4::silo_overturning_axial_n(part_4::silo_overturning_moment_nm(3.0e5, 20.0), 3.0)));
    close("silo_f_h", mass * part_1::design_spectrum_horizontal(0.6, 1.25, 0.05, 0.25, 2.0, 1.5, 0.15));
    assert_eq!(pairs.len(), 7);
}

/// 🧵️ A sectioned assessment whose hinge is wrapped with FRP, and the design case that documents the wrap.
pub(crate) fn frp_retrofit() -> (En1998Snapshot, semio_s_plugin_norm_compliance::design_case::DesignCase) {
    use semio_s_plugin_norm_compliance::design_case::{CaseValues, DesignCase};
    use semio_s_artifact_norm_en1998_inferences::case_catalogue::En1998Cases;
    let mut snap = sectioned_assessment();
    let mut other = snap.assessments[0].clone();
    other.id = "another-assessment".into();
    snap.assessments.push(other);
    let id = snap.assessments[0].id.clone();
    let base = part_3_state::assessment_shear_capacity(&snap.assessments[0], AnnexChoice::De).unwrap();
    let added = base.degradation * 864_000.0 / snap.assessments[0].gamma_el;
    snap.assessments[0].shear_force_demand_n = base.resistance_n + added * 0.5;
    let entry = semio_s_plugin_norm_compliance::design_case::entry::<En1998Cases>("C98-56").expect("FRP assessment workflow");
    let case = DesignCase { id: "jacket-1".into(), label_en: "FRP hinge".into(), label_de: "FRP-Gelenk".into(), entry_id: entry.id.into(), values: CaseValues::default()
        .with_text("frp_assessment_id", &id).with_text("frp_member_ref", "column C1 end A").with_text("frp_source", "survey S1 and design D1")
        .with_text("cyclic_frp_basis", "confirmed").with_number("cyclic_frp_width", 300.0).with_number("cyclic_frp_height", 500.0)
        .with_number("cyclic_frp_depth", 450.0).with_number("cyclic_frp_length", 500.0).with_number("cyclic_frp_thickness", 1.2)
        .with_number("cyclic_frp_ultimate", 2400.0).with_number("cyclic_frp_factor", 1.5) };
    snap.cases.push((&case).into());
    (snap, case)
}

#[semio_framework_async_macros::async_test]
async fn frp_retrofit_case_changes_only_its_associated_assessment() {
    let (mut snap, case) = frp_retrofit();
    let report = inferences::evaluate(&snap);
    assert_eq!(find(&report, ".retrofit.frp-shear.jacket-1.verification").status, CheckStatus::UnverifiedBasis, "the resistance rests on unverified registry values");
    assert!(!report.checks.iter().any(|check| check.id.contains("another-assessment.retrofit.frp-shear")));
    let reopened = crate::sqlite_snapshot_tests::roundtrip(&snap);
    assert_eq!(reopened, snap);
    let reopened_report = inferences::evaluate(&reopened);
    assert_eq!(find(&reopened_report, ".retrofit.frp-shear.jacket-1.verification").status, CheckStatus::UnverifiedBasis, "the resistance rests on unverified registry values");
    assert!(!reopened_report.checks.iter().any(|check| check.id.contains("another-assessment.retrofit.frp-shear")));
    snap = reopened;
    let mut unconfirmed = case.clone(); unconfirmed.values = unconfirmed.values.with_text("cyclic_frp_basis", "unconfirmed");
    snap.cases[0] = (&unconfirmed).into();
    assert_eq!(find(&inferences::evaluate(&snap), ".retrofit.frp-shear.jacket-1.verification").status, CheckStatus::UnverifiedBasis);
    let mut short = case.clone(); short.values = short.values.with_number("cyclic_frp_length", 499.0);
    snap.cases[0] = (&short).into();
    assert_eq!(find(&inferences::evaluate(&snap), ".retrofit.frp-shear.jacket-1.verification").status, CheckStatus::UnverifiedBasis);
    let mut mismatch = case.clone(); mismatch.values = mismatch.values.with_number("cyclic_frp_depth", 400.0);
    snap.cases[0] = (&mismatch).into();
    assert_eq!(find(&inferences::evaluate(&snap), ".retrofit.frp-shear.jacket-1.verification").status, CheckStatus::UnverifiedBasis);
    let mut no_source = case.clone(); no_source.values = no_source.values.with_text("frp_source", "");
    snap.cases[0] = (&no_source).into();
    assert_eq!(find(&inferences::evaluate(&snap), ".retrofit.frp-shear.jacket-1.verification").status, CheckStatus::UnverifiedBasis);
    let mut orphan = case.clone(); orphan.values = orphan.values.with_text("frp_assessment_id", "missing-assessment");
    snap.cases[0] = (&orphan).into();
    assert_eq!(find(&inferences::evaluate(&snap), ".retrofit.frp-shear.association.jacket-1.verification").status, CheckStatus::UnverifiedBasis);
    snap.cases[0] = (&case).into();
    snap.assessments.push(snap.assessments[0].clone());
    assert_eq!(find(&inferences::evaluate(&snap), ".retrofit.frp-shear.jacket-1.verification").status, CheckStatus::UnverifiedBasis);
}


#[test]
fn en1998_a1_caps_the_shear_span_in_the_rotation_capacity() {
    let source = include_str!("../../../🧪️tests/🧫️fixtures/en1998-a1-shear-span-cap.json");
    let vectors: Vec<serde_json::Value> = serde_json::from_str(source).unwrap();
    let mut document = En1998Snapshot::full_showcase();
    let assessment = document.assessments.iter().position(|row| row.id == "as-2").expect("section-backed assessment");
    let a = &mut document.assessments[assessment];
    a.chord_rotation_ultimate_rad = 0.0;
    let member = part_3::RcMember::of(a).expect("section");
    let k = part_3::AnnexA::from_registry(semio_s_plugin_norm_compliance::AnnexChoice::En);
    let at_cap = part_3::chord_rotation_ultimate_rad(&part_3::RcMember { l_v: 9.0 * member.h, ..member }, a.gamma_el, &k);
    assert!(at_cap > 0.0);
    for row in vectors {
        let span = row["ratio"].as_f64().unwrap() * member.h;
        let actual = part_3::chord_rotation_ultimate_rad(&part_3::RcMember { l_v: span, ..member }, a.gamma_el, &k);
        let expected = at_cap * (row["effective"].as_f64().unwrap() / 9.0).powf(k.u_shear_span);
        assert!((actual - expected).abs() <= 1.0e-12, "{row}, {actual} vs {expected}");
    }
}

/// 🧭️ Outside the range of its model a check gets no verdict, and no check that rests on the same model passes.
#[semio_framework_async_macros::async_test]
async fn a_check_outside_its_calculation_model_stays_open_with_every_passing_check_that_rests_on_it() {
    let open = |report: &CheckReport, suffix: &str| {
        let check = find(report, suffix);
        assert_eq!(check.status, CheckStatus::UnverifiedBasis, "{suffix}");
        assert!(check.explanation.en.contains("Outside the range of the calculation model") && check.explanation.de.contains("Außerhalb des Gültigkeitsbereichs des Rechenmodells"), "{suffix}: {}", check.explanation.en);
    };
    let mut document = outcome_document("geotechnics-fail");
    let report = inferences::evaluate(&document);
    open(&report, "fd-1.pile.length");
    open(&report, "fd-1.pile.moment");
    let pile = document.foundations.iter_mut().find(|f| f.id == "fd-1").expect("fd-1");
    pile.pile_moment_rd_nm = 1.0;
    assert_eq!(find(&inferences::evaluate(&document), "fd-1.pile.moment").status, CheckStatus::Fail, "a failure stays a failure");
    let mut crushed = sectioned_assessment();
    crushed.assessments[0].shear_force_demand_n = 1.0;
    assert_eq!(find(&inferences::evaluate(&crushed), ".chordRotation.linearity").status, CheckStatus::Info, "the fibre section replaces the linear one");
    (crushed.assessments[0].axial_force_n, crushed.assessments[0].limit_state) = (1.0e9, semio_s_artifact_norm_en1998_model::LimitState::Dl);
    let report = inferences::evaluate(&crushed);
    for suffix in [".chordRotation.linearity", ".chordRotation", ".cyclicShear"] {
        open(&report, suffix);
    }
}

/// ℹ️ Quantities without a known limit are shown for information, and the limits that no one has read in the standard are registry rows marked unverified.
#[test]
fn quantities_without_a_limit_are_information_and_the_unread_limits_are_unverified_registry_rows() {
    let report = inferences::evaluate(&outcome_document("families-pass"));
    for suffix in ["br-1.periodRatio", "fd-1.radiationDamping"] {
        assert_eq!(find(&report, suffix).status, CheckStatus::Info, "{suffix}");
    }
    let detail = inferences::evaluate(&outcome_document("seismic-detail-fail"));
    for suffix in ["bldg-office.t1Given", "beam-b1.rc.omegaWdBeam"] {
        assert_eq!(find(&detail, suffix).status, CheckStatus::Info, "{suffix}");
    }
    assert_eq!(find(&detail, "en1998.integrity.steelClass.buildings[id=bldg-office].members[id=col-c1].steelSectionClass").status, CheckStatus::Fail);
    for id in ["ndp.en1998.en1.plan.slenderness-max", "ndp.en1998.en1.elevation.setback-max", "ndp.en1998.en1.elevation.soft-storey-share", "ndp.en1998.en1.elevation.mass-ratio-max", "ndp.en1998.en1.p-delta.theta-max", "ndp.en1998.en1.rc.beam.compression-steel-share", "ndp.en1998.en5.slope.min-safety-factor"] {
        assert_ne!(semio_s_plugin_norm_compliance::ndp(id).unwrap_or_else(|| panic!("registry row {id} missing")).status, semio_s_plugin_norm_compliance::NdpStatus::Verified, "{id}");
    }
}

/// 🕳️ The check `suffix` has `status` and, unless it is not applicable, names every one of `fields` in both languages with a remedy at that field.
fn names_missing(report: &CheckReport, suffix: &str, status: CheckStatus, fields: &[&str]) {
    let check = find(report, suffix);
    assert_eq!(check.status, status, "{suffix}: {}", check.explanation.en);
    assert!(!check.explanation.en.is_empty() && !check.explanation.de.is_empty() && check.explanation.en != check.explanation.de, "{suffix}");
    for field in fields {
        let remedy = check.remedies.iter().find(|r| r.target.path.ends_with(field)).unwrap_or_else(|| panic!("{suffix} has no remedy at {field}"));
        let name = &remedy.target.label;
        assert!(check.explanation.en.to_lowercase().contains(&name.en.to_lowercase()) && check.explanation.de.contains(name.de.as_str()), "{suffix} names {}: {}", name.en, check.explanation.en);
        assert!(!remedy.action.en.is_empty() && !remedy.action.de.is_empty(), "{suffix} {field}");
    }
}

fn missing_inputs(edit: impl FnOnce(&mut En1998Snapshot)) -> CheckReport {
    let mut document = outcome_document("seismic-missing-inputs");
    edit(&mut document);
    inferences::evaluate(&document)
}

/// 🕳️ A forgotten entry never counts as zero in favour of a check: the row stays open and names the field, unless the entered values already prove a failure.
#[semio_framework_async_macros::async_test]
async fn a_forgotten_entry_leaves_the_check_open_and_hides_no_proven_failure() {
    let document = outcome_document("seismic-forgotten-entries");
    let report = inferences::evaluate(&document);
    for (check, field) in [
        ("en1998.1.bldg-office.storey.s1.planRegularity", "stiffnessX"),
        ("en1998.1.bldg-office.elevationRegularity.s1-s2", "stiffnessX"),
        ("en1998.1.bldg-office.sys-x.drift.s1", "nu"),
        ("en1998.1.bldg-office.nonstructural.force", "nonstructuralPeriodS"),
        ("en1998.1.bldg-office.joint.gap", "driftXM"),
        ("en1998.1.bldg-masonry-house.sys-x.storeyForces.m1", "accidentalEccentricityRatio"),
        ("en1998.1.bldg-office.capacityDesign.joint.joint-1", "beamMomentRdNm"),
        ("en1998.1.bldg-office.region.cr-1.length", "clearLengthM"),
        ("en1998.1.bldg-office.region.cr-1.hoopDiameter", "longitudinalBarMaxDiameterM"),
        ("en1998.4.si-1.wall", "fillingRatio"),
        ("en1998.4.si-1.anchor", "fillingRatio"),
        ("en1998.4.tk-1.shear", "fillingRatio"),
        ("en1998.4.tk-1.pressure", "fillingRatio"),
        ("en1998.4.tk-1.slosh", "fillingRatio"),
        ("en1998.5.rw-1.thrust", "soilGamma"),
        ("en1998.5.sl-1.slope", "frictionAngle"),
        ("en1998.5.tb-1.displacement", "relativeDisplacement"),
        ("en1998.2.br-1.pier.pier-1.shear", "momentRdNm"),
    ] {
        names_missing(&report, check, CheckStatus::UnverifiedBasis, &[field]);
    }
    let failing = |edit: fn(&mut En1998Snapshot), check: &str| {
        let mut proven = document.clone();
        edit(&mut proven);
        assert_eq!(find(&inferences::evaluate(&proven), check).status, CheckStatus::Fail, "{check}");
    };
    failing(|d| d.silos[0].v_rd_n = 1.0, "en1998.4.si-1.anchor");
    failing(|d| d.tanks[0].v_rd_n = 1.0, "en1998.4.tk-1.shear");
    failing(|d| d.buildings[0].nonstructural_resistance_n = 1.0, "bldg-office.nonstructural.force");
    failing(|d| d.critical_regions[0].hooped_length_m = 0.1, "region.cr-1.length");
    failing(|d| (d.retaining_walls[0].water_height_m, d.retaining_walls[0].h_rd_n_per_m) = (2.0, 1.0), "en1998.5.rw-1.thrust");
}

#[semio_framework_async_macros::async_test]
async fn a_liquefaction_layer_without_magnitude_fails_and_an_empty_one_is_not_applicable() {
    names_missing(&missing_inputs(|_| ()), "en1998.5.fd-1.liquefaction", CheckStatus::Fail, &["liqMagnitude"]);
    let empty = missing_inputs(|d| { let f = &mut d.foundations[0]; (f.liq_n1_60, f.liq_depth_m, f.liq_layer_thickness_m, f.liq_fines_percent) = (0.0, 0.0, 0.0, 0.0); });
    names_missing(&empty, "en1998.5.fd-1.liquefaction", CheckStatus::NotApplicable, &[]);
}

#[semio_framework_async_macros::async_test]
async fn a_soil_profile_without_magnitude_or_unit_weight_fails_its_liquefaction_check() {
    names_missing(&missing_inputs(|_| ()), "fd-1.profile.liquefaction", CheckStatus::Fail, &["liqMagnitude"]);
    names_missing(&missing_inputs(|d| d.soil_layers[0].unit_weight_n_m3 = 0.0), "fd-1.profile.liquefaction", CheckStatus::Fail, &["liqMagnitude", "unitWeightNM3"]);
    names_missing(&missing_inputs(|d| { d.soil_layers[0].n1_60 = 0.0; d.site.liquefiable_layer = true; }), "fd-1.profile.liquefaction", CheckStatus::Fail, &["n160"]);
    names_missing(&missing_inputs(|d| { d.soil_layers[0].n1_60 = 0.0; d.site.liquefiable_layer = false; }), "fd-1.profile.liquefaction", CheckStatus::UnverifiedBasis, &["n160"]);
    names_missing(&missing_inputs(|d| { d.soil_layers[0].n1_60 = 0.0; d.foundations[0].liq_water_depth_m = 100.0; }), "fd-1.profile.liquefaction", CheckStatus::NotApplicable, &[]);
    let open = inferences::evaluate(&outcome_document("seismic-open-inputs"));
    names_missing(&open, "fd-1.layer.l0.liquefaction", CheckStatus::NotApplicable, &[]);
    names_missing(&open, "fd-1.layer.l2.liquefaction", CheckStatus::UnverifiedBasis, &["n160"]);
}

#[semio_framework_async_macros::async_test]
async fn a_footing_without_its_ultimate_force_fails_annex_f_and_without_a_friction_angle_is_unverified() {
    names_missing(&missing_inputs(|_| ()), "fd-1.annexF", CheckStatus::Fail, &["bearingNMaxN"]);
    let cohesive = missing_inputs(|d| (d.foundations[0].bearing_n_max_n, d.foundations[0].soil_friction_angle_deg) = (5.0e6, 0.0));
    names_missing(&cohesive, "fd-1.annexF", CheckStatus::UnverifiedBasis, &["soilFrictionAngleDeg"]);
}

#[semio_framework_async_macros::async_test]
async fn a_pile_without_a_length_fails_and_a_layer_interface_without_velocities_fails() {
    names_missing(&missing_inputs(|_| ()), "fd-1.pile.moment", CheckStatus::Fail, &["pileLengthM"]);
    let interface = missing_inputs(|d| { let f = &mut d.foundations[0]; (f.pile_length_m, f.pile_interface_depth_m, f.pile_upper_vs_m_s, f.pile_lower_vs_m_s) = (15.0, 5.0, 0.0, 400.0); });
    names_missing(&interface, "fd-1.pile.kinematic", CheckStatus::Fail, &["pileUpperVsMS"]);
}

#[semio_framework_async_macros::async_test]
async fn a_pier_without_its_hinge_moment_fails_the_capacity_design_shear() {
    names_missing(&missing_inputs(|_| ()), "br-1.pier.shear", CheckStatus::Fail, &["pierMomentRdNm"]);
    let none = missing_inputs(|d| { let b = &mut d.bridges[0]; (b.pier_height_m, b.pier_moment_rd_nm, b.pier_shear_rd_n) = (0.0, 0.0, 0.0); });
    names_missing(&none, "br-1.pier.shear", CheckStatus::NotApplicable, &[]);
}

#[semio_framework_async_macros::async_test]
async fn a_shear_demand_without_a_section_width_fails_the_cyclic_shear_check() {
    names_missing(&missing_inputs(|_| ()), "as-1.cyclicShear", CheckStatus::Fail, &["sectionWidthM"]);
}

#[semio_framework_async_macros::async_test]
async fn a_building_beside_another_without_a_joint_gap_is_unverified() {
    names_missing(&missing_inputs(|_| ()), "bldg-office.joint.gap", CheckStatus::UnverifiedBasis, &["jointGapM"]);
    for gap in [0.0, 0.05] {
        let report = missing_inputs(|d| d.buildings[0].joint_gap_m = gap);
        let check = find(&report, "bldg-office.joint.gap");
        assert!(check.explanation.en.contains("next building in the list") && check.explanation.de.contains("nächste") && check.explanation.de.contains("der Liste"), "{}", check.explanation.de);
    }
}

#[semio_framework_async_macros::async_test]
async fn a_supported_building_without_permanent_load_fails_bearing_and_sliding() {
    let report = missing_inputs(|_| ());
    names_missing(&report, "fd-1.bearing", CheckStatus::Fail, &["storeys"]);
    names_missing(&report, "fd-1.sliding", CheckStatus::Fail, &["storeys"]);
    let unknown = missing_inputs(|d| d.foundations[0].supported_building_id = "bldg-gone".into());
    names_missing(&unknown, "fd-1.sliding", CheckStatus::Fail, &["supportedBuildingId"]);
}

#[semio_framework_async_macros::async_test]
async fn structures_without_weight_or_content_fail_their_seismic_checks() {
    let report = missing_inputs(|_| ());
    names_missing(&report, "bldg-annex.sys-x.baseShear", CheckStatus::Fail, &["permanentGkN"]);
    names_missing(&report, "br-1.totalShear", CheckStatus::Fail, &["permanentGkN"]);
    names_missing(&report, "si-1.wall", CheckStatus::Fail, &["contentQkN"]);
    names_missing(&report, "si-1.anchor", CheckStatus::Fail, &["contentQkN"]);
    names_missing(&report, "tk-1.shear", CheckStatus::Fail, &["permanentGkN"]);
    names_missing(&report, "tw-1.overturning", CheckStatus::Fail, &["permanentGkN"]);
    names_missing(&missing_inputs(|d| d.tanks[0].radius_m = 0.0), "tk-1.shear", CheckStatus::Fail, &["radiusM"]);
}

#[semio_framework_async_macros::async_test]
async fn a_storey_without_a_drift_fails_the_drift_and_second_order_checks() {
    let report = missing_inputs(|_| ());
    for suffix in ["bldg-office.sys-x.drift.s1", "bldg-office.sys-x.pdelta.s1"] {
        names_missing(&report, suffix, CheckStatus::Fail, &["driftXM"]);
    }
}

#[semio_framework_async_macros::async_test]
async fn a_non_structural_element_without_weight_fails_and_missing_node_sums_are_reported() {
    let report = missing_inputs(|_| ());
    names_missing(&report, "bldg-office.nonstructural.force", CheckStatus::Fail, &["nonstructuralWeightN"]);
    names_missing(&report, "bldg-annex.nonstructural.force", CheckStatus::NotApplicable, &[]);
    names_missing(&report, "bldg-office.capacityDesign.nodes", CheckStatus::NotApplicable, &[]);
    names_missing(&report, "bldg-annex.capacityDesign.nodes", CheckStatus::UnverifiedBasis, &["beamMomentSumNm"]);
}

#[semio_framework_async_macros::async_test]
async fn a_pushover_assessment_without_storey_strengths_or_rotation_capacity_fails() {
    use semio_s_artifact_norm_en1998_model::AnalysisMethodChoice;
    let evaluate = |edit: fn(&mut En1998Snapshot)| {
        let mut document = sectioned_assessment();
        document.assessments[0].analysis_method = AnalysisMethodChoice::Pushover;
        edit(&mut document);
        inferences::evaluate(&document)
    };
    names_missing(&evaluate(|d| d.buildings.iter_mut().for_each(|b| b.storeys[0].shear_resistance_n = 0.0)), ".n2.sd", CheckStatus::Fail, &["shearResistanceN"]);
    names_missing(&evaluate(|d| d.assessments[0].section_width_m = 0.0), ".n2.nc", CheckStatus::Fail, &["chordRotationUltimateRad"]);
}

#[semio_framework_async_macros::async_test]
async fn members_without_their_governing_dimension_fail() {
    use semio_s_artifact_norm_en1998_model::{MemberKind, StructuralMaterial};
    let report = details_report(|d| {
        let members = &mut d.buildings[0].members;
        (members[0].timber_thickness_mm, members[0].fastener_diameter_mm) = (100.0, 0.0);
        (members[1].material, members[1].role, members[1].wall_thickness_m) = (StructuralMaterial::Masonry, MemberKind::Wall, 0.0);
    });
    names_missing(&report, ".timberConnection", CheckStatus::Fail, &["fastenerDiameterMm"]);
    names_missing(&report, ".masonryWall", CheckStatus::Fail, &["wallThicknessM"]);
}

#[semio_framework_async_macros::async_test]
async fn a_pile_in_liquefied_soil_without_axial_load_or_head_shear_is_unverified() {
    let mut document = En1998Snapshot::full_showcase();
    let pile = document.foundations.iter_mut().find(|f| f.id == "fd-3").expect("fd-3");
    (pile.pile_axial_load_n, pile.pile_head_shear_n) = (0.0, 0.0);
    let report = inferences::evaluate(&document);
    names_missing(&report, "fd-3.pile.liquefiedBuckling", CheckStatus::UnverifiedBasis, &["pileAxialLoadN"]);
    names_missing(&report, "fd-3.pile.liquefiedMoment", CheckStatus::UnverifiedBasis, &["pileHeadShearN"]);
}

#[semio_framework_async_macros::async_test]
async fn a_critical_region_of_a_column_or_beam_without_section_hoops_or_bars_fails() {
    use semio_s_artifact_norm_en1998_model::{DuctilityClass, MemberKind, StructuralMaterial};
    let role_report = |role: MemberKind, edit: fn(&mut semio_s_artifact_norm_en1998_model::En1998CriticalRegion)| {
        let mut document = En1998Snapshot::full_showcase();
        let mut region = document.critical_regions[0].clone();
        region.id = "cr-x".into();
        edit(&mut region);
        let building = document.buildings.iter_mut().find(|b| b.id == region.building_id).expect("building of the region");
        building.systems.iter_mut().for_each(|system| system.ductility_class = DuctilityClass::Dcm);
        let member = building.members.iter_mut().find(|m| m.id == region.member_id).expect("member of the region");
        (member.material, member.role) = (StructuralMaterial::Rc, role);
        document.critical_regions = vec![region];
        inferences::evaluate(&document)
    };
    let region_report = |edit| role_report(MemberKind::Column, edit);
    names_missing(&role_report(MemberKind::Beam, |r| r.section_depth_m = 0.0), "region.cr-x.length", CheckStatus::Fail, &["sectionDepthM"]);
    let beam = role_report(MemberKind::Beam, |r| (r.hoop_spacing_m, r.axial_force_n, r.restrained_bar_count) = (0.0, 0.0, 0.0));
    names_missing(&beam, "region.cr-x.hoopSpacing", CheckStatus::Fail, &["hoopSpacingM"]);
    assert!(!beam.checks.iter().any(|c| c.id.ends_with("region.cr-x.nuD") || c.id.ends_with("region.cr-x.barSpacing")), "a beam needs no axial force and no restrained bars");
    names_missing(&region_report(|r| r.section_width_m = 0.0), "region.cr-x.length", CheckStatus::Fail, &["sectionWidthM"]);
    let hoops = region_report(|r| r.hoop_spacing_m = 0.0);
    names_missing(&hoops, "region.cr-x.hoopSpacing", CheckStatus::Fail, &["hoopSpacingM"]);
    names_missing(&hoops, "region.cr-x.confinement", CheckStatus::Fail, &["hoopSpacingM"]);
    names_missing(&region_report(|r| r.longitudinal_steel_area_m2 = 0.0), "region.cr-x.rhoTot", CheckStatus::Fail, &["longitudinalSteelAreaM2"]);
    names_missing(&region_report(|r| (r.restrained_bar_count, r.restrained_bar_spacing_m) = (8.0, 0.0)), "region.cr-x.barSpacing", CheckStatus::Fail, &["restrainedBarSpacingM"]);
    names_missing(&region_report(|r| r.axial_force_n = 0.0), "region.cr-x.nuD", CheckStatus::UnverifiedBasis, &["axialForceN"]);
}

#[semio_framework_async_macros::async_test]
async fn pier_rows_without_height_and_a_tower_base_without_bending_stiffness_fail() {
    let mut document = En1998Snapshot::compliant_de_structures();
    document.piers[0].height_m = 0.0;
    document.towers[0].ei_nm2 = 0.0;
    let report = inferences::evaluate(&document);
    names_missing(&report, ".pier.pier-1.flexure", CheckStatus::Fail, &["heightM"]);
    names_missing(&report, ".pier.pier-1.shear", CheckStatus::Fail, &["heightM"]);
    names_missing(&report, "tw-1.interaction", CheckStatus::Fail, &["eiNm2"]);
    names_missing(&report, "tw-1.modal.massParticipation", CheckStatus::NotApplicable, &[]);
}

#[semio_framework_async_macros::async_test]
async fn a_tie_beam_without_supported_load_and_a_diaphragm_without_extent_fail() {
    let mut document = outcome_document("seismic-tie-slope-pass");
    document.buildings.iter_mut().flat_map(|b| b.storeys.iter_mut()).for_each(|storey| storey.permanent_gk_n = 0.0);
    names_missing(&inferences::evaluate(&document), "tb-1.tie", CheckStatus::Fail, &["storeys"]);
    let mut flat = En1998Snapshot::compliant_de_multipart();
    flat.diaphragms = vec![semio_s_artifact_norm_en1998_model::En1998Diaphragm { span_m: 0.0, depth_m: 0.0, ..diaphragm_row(&flat, 0.25) }];
    flat.buildings.iter_mut().for_each(|b| (b.plan_width_m, b.plan_length_m) = (0.0, 0.0));
    names_missing(&inferences::evaluate(&flat), ".diaphragm.dia-1.shear", CheckStatus::Fail, &["spanM", "depthM"]);
}

#[semio_framework_async_macros::async_test]
async fn an_assessed_section_without_a_chord_rotation_demand_is_unverified_and_an_empty_assessment_is_not_applicable() {
    let mut document = outcome_document("seismic-open-inputs");
    let open = inferences::evaluate(&document);
    names_missing(&open, "as-1.chordRotation", CheckStatus::UnverifiedBasis, &["chordRotationDemandRad"]);
    names_missing(&open, "as-1.cyclicShear", CheckStatus::UnverifiedBasis, &["shearForceDemandN"]);
    let a = &mut document.assessments[0];
    (a.section_depth_m, a.section_width_m) = (0.0, 0.0);
    names_missing(&inferences::evaluate(&document), "as-1.chordRotation", CheckStatus::UnverifiedBasis, &["chordRotationDemandRad"]);
    let a = &mut document.assessments[0];
    (a.effective_depth_m, a.shear_span_m, a.tension_steel_area_m2) = (0.0, 0.0, 0.0);
    let empty = inferences::evaluate(&document);
    names_missing(&empty, "as-1.chordRotation", CheckStatus::NotApplicable, &[]);
    names_missing(&empty, "as-1.cyclicShear", CheckStatus::NotApplicable, &[]);
    document.assessments[0].chord_rotation_demand_rad = 0.01;
    assert_eq!(find(&inferences::evaluate(&document), "as-1.chordRotation").status, CheckStatus::Fail, "a demand without a capacity is not passed");
}

#[semio_framework_async_macros::async_test]
async fn a_bridge_without_piers_and_without_a_period_fails_its_shear_check() {
    let report = missing_inputs(|d| (d.bridges[0].permanent_gk_n, d.bridges[0].fundamental_period_s) = (5.0e6, 0.0));
    names_missing(&report, "br-1.totalShear", CheckStatus::Fail, &["fundamentalPeriodS"]);
    let mut rows = En1998Snapshot::compliant_de_structures();
    rows.bridges[0].fundamental_period_s = 0.0;
    assert_ne!(find(&inferences::evaluate(&rows), "br-1.totalShear").status, CheckStatus::Fail, "with pier rows the period follows from the model");
}

/// 🏷️ The checks call every field as the editor does, except for a closing remark such as (0 = not given), and every number that can be refused has a name.
#[test]
fn the_names_of_the_checks_are_the_labels_of_the_editor() {
    use semio_s_artifact_norm_en1998_schema::inputs::{model_range, names};
    for (path, en, de) in names::FIELDS.iter().filter(|(path, ..)| *path != "bridges[].supports") {
        let label = en1998_field_meta(&path.replace("[]", "[0]")).unwrap_or_else(|| panic!("{path} has no field meta")).label;
        assert!(!en.is_empty() && label.en.starts_with(en), "{path}: {en} / {}", label.en);
        assert!(!de.is_empty() && label.de.starts_with(de), "{path}: {de} / {}", label.de);
    }
    model_range::numbers(&mut En1998Snapshot::full_showcase(), &mut |number| {
        let path = format!("{}.{}", (number.row)(), model_range::camel(number.field));
        assert_ne!(names::field(&path).en, path, "{path} has no name");
    });
    assert_eq!(names::field("buildings[id=b-1].storeys[id=s.2].heightM").en, "Storey height (b-1, s.2)");
    assert_eq!(names::field("site.aGr").de, "EN-Bezugsspitzenwert a_gR");
    assert_eq!((names::row("buildings[id=b.1].members").en.as_str(), names::row("piers").de.as_str()), ("member", "Pfeiler"));
}

/// 🔎️ What `text` shows of the inside of the document: a path, or a compound name of `names` as a whole word.
pub(crate) fn internal_in(text: &str, names: &std::collections::BTreeSet<String>) -> Vec<String> {
    let words = text.split(|letter: char| !letter.is_alphanumeric() && letter != '_').filter(|word| names.contains(*word));
    words.chain(["[id=", "[]"].into_iter().filter(|mark| text.contains(mark))).map(str::to_owned).collect()
}

/// 🏷️ The compound names of the fields and lists below `value`, as stored and as the program spells them; a name that begins with a single letter, such as `k_w`, is a symbol in the second spelling.
pub(crate) fn compound_names(value: &serde_json::Value, names: &mut std::collections::BTreeSet<String>) {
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

/// 🙈️ No text of a check shows a reader the internal name of a field, a list or a document path: titles, explanations, remedies and subjects, in English and German, of complete, empty, contradictory, unlinked, doubled and senseless documents.
#[test]
fn no_text_of_a_check_names_an_internal_field() {
    let base = serde_json::to_value(En1998Snapshot::full_showcase()).expect("showcase");
    let mut names = std::collections::BTreeSet::new();
    compound_names(&base, &mut names);
    assert!(names.len() > 250, "{}", names.len());
    for (text, found) in [("steelSectionClass is missing", vec!["steelSectionClass"]), ("a detailing_compatible_with_q", vec!["detailing_compatible_with_q"]), ("piers[id=p].b", vec!["[id="]), ("q = q_0 k_w, a_gR = 0.6 m/s², S_aP,R", vec![])] {
        assert_eq!(internal_in(text, &names), found, "{text}");
    }
    let mut unlinked = base.clone();
    let rows = unlinked.as_object_mut().expect("document").values_mut().filter_map(serde_json::Value::as_array_mut).flatten().filter_map(serde_json::Value::as_object_mut);
    rows.for_each(|row| row.iter_mut().filter(|(name, value)| name.ends_with("Id") && *name != "entryId" && value.is_string()).for_each(|(_, value)| *value = "gone".into()));
    let mut twice = En1998Snapshot::full_showcase();
    let (building, bridge, pier) = (twice.buildings[0].clone(), twice.bridges[0].clone(), twice.piers[0].clone());
    twice.buildings.push(building);
    twice.bridges.push(bridge);
    twice.piers.push(pier);
    let changed = |value: f64| {
        let mut document = En1998Snapshot::full_showcase();
        semio_s_artifact_norm_en1998_schema::inputs::model_range::numbers(&mut document, &mut |number| *number.value = value);
        document.bridges.iter_mut().for_each(|bridge| bridge.importance_class = value);
        document
    };
    let mut english = En1998Snapshot::full_showcase();
    english.annex = AnnexChoice::En;
    let mut documents = vec![En1998Snapshot::full_showcase(), english, serde_json::from_value(unlinked).expect("the document without links decodes"), twice, changed(0.0), changed(-1.0), changed(1.0e19), frp_retrofit().0];
    documents.extend(["families-fail", "families-en-fail", "seismic-missing-inputs", "seismic-forgotten-entries", "seismic-open-inputs", "seismic-unsafe-patterns-fail", "seismic-detail-fail", "seismic-structure-fail", "seismic-declared-methods", "seismic-zone0-unstated", "seismic-stated-nonzero-fail", "geotechnics-fail"].map(outcome_document));
    let mut found = std::collections::BTreeSet::new();
    for document in &documents {
        for check in inferences::evaluate(document).checks {
            let copies = [&check.title, &check.explanation, &check.subject.label].into_iter().chain(check.remedies.iter().flat_map(|remedy| [&remedy.action, &remedy.target.label]));
            for text in copies.flat_map(|copy| [copy.en.as_str(), copy.de.as_str()]) {
                found.extend(internal_in(text, &names).into_iter().map(|name| format!("{}: {name} in {text}", check.id)));
            }
        }
    }
    assert!(found.is_empty(), "{} texts:\n{}", found.len(), found.into_iter().collect::<Vec<_>>().join("\n"));
}
