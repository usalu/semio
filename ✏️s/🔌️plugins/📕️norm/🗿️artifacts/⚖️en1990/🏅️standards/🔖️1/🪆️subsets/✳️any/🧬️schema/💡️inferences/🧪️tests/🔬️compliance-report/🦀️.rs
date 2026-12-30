use semio_s_artifact_norm_en1990_checks::*;
use semio_s_artifact_norm_en1990_checks::catalogue::{evaluate_case, evaluate_outcomes, Case};
use semio_s_artifact_norm_en1990_inferences::*;
use semio_s_artifact_norm_en1990_model::*;
use semio_s_plugin_norm_compliance::{AnnexChoice, CheckReport};
use semio_framework_test_fixtures::fixture_path;
use semio_s_plugin_norm_compliance::CheckStatus;

#[semio_framework_async_macros::async_test]
async fn evaluate_default_produces_checks() {
    let doc = En1990Snapshot::example(semio_s_plugin_norm_compliance::AnnexChoice::De);
    let report = evaluate(&doc);
    assert!(!report.checks.is_empty(), "default document must produce checks");
    assert!(report.checks.iter().any(|c| c.id.contains("6.10") || c.clause.section.contains("6.10")));
}

#[semio_framework_async_macros::async_test]
async fn default_subject_complies() {
    let report = evaluate(&En1990Snapshot::example(semio_s_plugin_norm_compliance::AnnexChoice::De));
    let fails: Vec<_> = report.checks.iter().filter(|c| c.status == CheckStatus::Fail).map(|c| c.id.clone()).collect();
    assert!(fails.is_empty(), "default must comply, fails={fails:?}");
    assert!(report.summary.fail == 0);
}

#[semio_framework_async_macros::async_test]
async fn high_consequence_office_fails_with_multiple_checks() {
    let doc = semio_s_artifact_norm_en1990_examples::high_consequence_office::reference_snapshot();
    let report = evaluate(&doc);
    let fails: Vec<_> = report.checks.iter().filter(|c| c.status == CheckStatus::Fail).collect();
    assert!(fails.len() >= 2, "expected ≥2 fails, got {} {:?}", fails.len(), fails.iter().map(|c| &c.id).collect::<Vec<_>>());
    assert!(!report.complies());
    assert!(fails.iter().all(|c| !c.remedies.is_empty()), "every Fail needs a remedy");
}

#[semio_framework_async_macros::async_test]
async fn high_consequence_office_dsl_asset_decodes_and_fails() {
    let text = semio_s_artifact_norm_en1990_examples::high_consequence_office::PRIMARY_TEXT;
    let doc = semio_s_artifact_norm_en1990_io::text::snapshot::decode_en1990_dsl(text).expect("dsl");
    assert_eq!(doc.consequence_class, 3);
    let report = evaluate(&doc);
    assert!(report.summary.fail >= 2, "fail_count={}", report.summary.fail);
}

#[semio_framework_async_macros::async_test]
async fn default_office_dsl_asset_decodes_and_complies() {
    let text = include_str!("../../../../🖼️assets/🏢️default-office/🏢️default-office/🗣️.dsl.semio");
    let doc = semio_s_artifact_norm_en1990_io::text::snapshot::decode_en1990_dsl(text).expect("dsl");
    assert!(evaluate(&doc).summary.fail == 0);
}

#[semio_framework_async_macros::async_test]
async fn evaluate_marks_seismic_not_applicable_when_no_a_ek() {
    let doc = En1990Snapshot::example(semio_s_plugin_norm_compliance::AnnexChoice::De);
    assert!(doc.seismics.is_empty());
    let report = evaluate(&doc);
    let seismic = report.checks.iter().find(|c| c.clause.section == "6.12b" || c.id.contains("6.12b")).expect("6.12b check present on default");
    assert_eq!(seismic.status, CheckStatus::NotApplicable, "empty seismics must yield NotApplicable, got {:?}", seismic.status);
}

#[semio_framework_async_macros::async_test]
async fn dangling_effect_action_id_fails_referential_integrity() {
    let mut doc = En1990Snapshot::example(semio_s_plugin_norm_compliance::AnnexChoice::De);
    doc.effects[0].action_id = format!("{}-x", doc.effects[0].action_id);
    let report = evaluate(&doc);
    assert!(report.checks.iter().any(|c| c.id.contains("integrity.effects") && c.id.contains("actionId") && c.status == CheckStatus::Fail));
    assert!(!report.complies());
}

#[semio_framework_async_macros::async_test]
async fn dangling_bridge_sls_member_id_fails_referential_integrity() {
    let mut doc = semio_s_artifact_norm_en1990_examples::road_bridge_compliant::reference_snapshot();
    doc.bridge_sls[0].member_id = format!("{}-x", doc.bridge_sls[0].member_id);
    let report = evaluate(&doc);
    assert!(report.checks.iter().any(|c| c.id.contains("integrity.bridgeSls") && c.id.contains("memberId") && c.status == CheckStatus::Fail));
    assert!(!report.complies());
}

#[semio_framework_async_macros::async_test]
async fn duplicate_member_id_fails_integrity() {
    let mut doc = En1990Snapshot::example(semio_s_plugin_norm_compliance::AnnexChoice::De);
    let twin = doc.members[0].clone();
    doc.members.push(twin);
    let report = evaluate(&doc);
    assert!(report.checks.iter().any(|c| c.id.contains("integrity.duplicate.members") && c.status == CheckStatus::Fail));
    assert!(!report.complies());
}

#[semio_framework_async_macros::async_test]
async fn every_emitted_subject_path_parses_and_resolves() {
    let doc = En1990Snapshot::example(semio_s_plugin_norm_compliance::AnnexChoice::De);
    let report = evaluate(&doc);
    let root = semio_framework_value::ToValue::to_value(&doc);
    let mut seen = 0usize;
    for check in &report.checks {
        for path in std::iter::once(check.subject.path.as_str()).chain(check.remedies.iter().map(|r| r.target.path.as_str())) {
            if path.is_empty() {
                continue;
            }
            semio_s_plugin_norm_app_surface::parse_path(path).unwrap_or_else(|e| panic!("parse '{path}': {e}"));
            semio_s_plugin_norm_app_surface::get_value_at_path(&root, path).unwrap_or_else(|e| panic!("resolve '{path}': {e}"));
            seen += 1;
            assert!(!path.contains("members[") || path.contains("members[id="), "entity list path must use [id=…]: {path}");
        }
    }
    assert!(seen > 0, "expected at least one subject/remedy path");
}

#[semio_framework_async_macros::async_test]
async fn editing_gk_changes_str_utilization() {
    let mut doc = En1990Snapshot::example(semio_s_plugin_norm_compliance::AnnexChoice::De);
    let before = evaluate(&doc);
    let u0 = before.checks.iter().find(|c| c.id.starts_with("en1990.str.") && c.id.ends_with(".6.10")).map(|c| c.utilization).unwrap();
    doc.permanents.iter_mut().find(|p| p.kind == semio_s_artifact_norm_en1990_model::PermanentKind::GSup).unwrap().gk *= 2.0;
    let after = evaluate(&doc);
    let u1 = after.checks.iter().find(|c| c.id.starts_with("en1990.str.") && c.id.ends_with(".6.10")).map(|c| c.utilization).unwrap();
    assert!(u1 > u0 + 0.05, "doubling gk must raise STR utilization ({u0} → {u1})");
}

#[semio_framework_async_macros::async_test]
async fn remedy_law_beta_writing_required_makes_check_pass() {
    let mut doc = semio_s_artifact_norm_en1990_examples::high_consequence_office::reference_snapshot();
    let report = evaluate(&doc);
    let fail = report.checks.iter().find(|c| c.id.contains("beta") && c.status == CheckStatus::Fail && c.remedies.iter().any(|r| r.applicable)).expect("β fail");
    let remedy = fail.remedies.iter().find(|r| r.applicable).unwrap();
    apply_path(&mut doc, &remedy.target.path, remedy.required.value);
    let after = evaluate(&doc);
    let same = after.checks.iter().find(|c| c.id == fail.id).expect("check");
    assert!(same.status != CheckStatus::Fail || semio_s_plugin_norm_compliance::within_limit(same.utilization), "β remedy failed: {:?} util={}", same.status, same.utilization);
}

#[semio_framework_async_macros::async_test]
async fn remedy_law_deflection_writing_required_makes_check_pass() {
    let mut doc = semio_s_artifact_norm_en1990_examples::high_consequence_office::reference_snapshot();
    let report = evaluate(&doc);
    let fail = report
        .checks
        .iter()
        .find(|c| c.id.contains("deflection") && c.status == CheckStatus::Fail && c.remedies.iter().any(|r| r.applicable))
        .expect("deflection fail");
    let remedy = fail.remedies.iter().find(|r| r.applicable).unwrap();
    apply_path(&mut doc, &remedy.target.path, remedy.required.value);
    let after = evaluate(&doc);
    let same = after.checks.iter().find(|c| c.id == fail.id).expect("check");
    assert!(same.status != CheckStatus::Fail || semio_s_plugin_norm_compliance::within_limit(same.utilization), "deflection remedy failed: {:?} util={}", same.status, same.utilization);
}

#[semio_framework_async_macros::async_test]
async fn sls_clause_ids_are_614b_615b_616b() {
    let report = evaluate(&En1990Snapshot::example(semio_s_plugin_norm_compliance::AnnexChoice::De));
    assert!(report.checks.iter().any(|c| c.clause.section == "6.14b"));
    assert!(report.checks.iter().any(|c| c.clause.section == "6.15b"));
    assert!(report.checks.iter().any(|c| c.clause.section == "6.16b"));
    assert!(!report.checks.iter().any(|c| c.clause.section == "6.17"));
}

#[semio_framework_async_macros::async_test]
async fn geo_and_equ_stab_checks_emitted() {
    let report = evaluate(&En1990Snapshot::example(semio_s_plugin_norm_compliance::AnnexChoice::De));
    assert!(report.checks.iter().any(|c| c.id.contains(".geo.")));
    assert!(report.checks.iter().any(|c| c.id.contains("equ.stab")));
}

#[test]
fn catalogue_matches_the_independent_python_oracle() {
    let oracle = fixture_path!("../../🏅️standards/🔖️1/🪆️subsets/✳️any/🔮️oracles/⚖️compliance/🐍️.py");
    let fixture = fixture_path!("../../🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/📇️catalogue/🔣️.json");
    let cases: Vec<serde_json::Value> = serde_json::from_str(&std::fs::read_to_string(&fixture).expect("fixture")).expect("fixture json");
    let output = semio_s_plugin_norm_compliance::python_oracle::run_ok(&oracle, &[std::ffi::OsStr::new("catalogue"), fixture.as_os_str()], None);
    let expected: serde_json::Value = serde_json::from_slice(&output.stdout).expect("oracle json");
    let mut compared = 0usize;
    for case in &cases {
        let id = case["id"].as_str().expect("id");
        let entry = case["entry"].as_str().expect("entry");
        let annex = if case["annex"] == "De" { semio_s_plugin_norm_compliance::AnnexChoice::De } else { semio_s_plugin_norm_compliance::AnnexChoice::En };
        let mut input = catalogue::Case::new(id, annex);
        for (key, value) in case["num"].as_object().expect("num") {
            input = input.with_n(key, value.as_f64().expect("number"));
        }
        for (key, value) in case["text"].as_object().expect("text") {
            input = input.with_s(key, value.as_str().expect("text"));
        }
        let outcomes = catalogue::evaluate_outcomes(entry, &input).unwrap_or_else(|reason| panic!("{entry} {id}: {reason}"));
        let wanted = expected[id].as_object().unwrap_or_else(|| panic!("oracle has no case {id}"));
        let tolerance = if id.starts_with("form-") { 2e-4 } else { 1e-7 };
        for outcome in &outcomes {
            let pair = wanted.get(&outcome.key).unwrap_or_else(|| panic!("{entry} {id}: oracle has no outcome {}", outcome.key));
            let (demand, capacity) = (pair[0].as_f64().expect("demand"), pair[1].as_f64().expect("capacity"));
            for (rust, python, side) in [(outcome.demand, demand, "demand"), (outcome.capacity, capacity, "capacity")] {
                assert!((rust - python).abs() <= tolerance * python.abs().max(1.0), "{entry} {id} {} {side}: rust {rust} vs python {python}", outcome.key);
            }
            compared += 1;
        }
        for key in wanted.keys().filter(|key| !key.starts_with('_')) {
            assert!(outcomes.iter().any(|outcome| &outcome.key == key), "{entry} {id}: rust lacks outcome {key}");
        }
        if let Some(exact) = wanted.get("_exact-beta") {
            let beta = outcomes.iter().find(|outcome| outcome.key == "beta").expect("beta").capacity;
            let first_order_error = if id == "form-weibull-lognormal" { 0.034 } else { 0.01 };
            assert!((beta / exact[1].as_f64().expect("exact") - 1.0).abs() < first_order_error, "{id}: FORM beta {beta} vs exact integration {exact}");
        }
    }
    assert!(compared >= 200, "compared only {compared} outcomes");
}

#[test]
fn snapshot_checks_match_the_brute_force_python_oracle() {
    let oracle = fixture_path!("../../🏅️standards/🔖️1/🪆️subsets/✳️any/🔮️oracles/⚖️compliance/🐍️.py");
    let mut documents = serde_json::Map::new();
    let examples = [
        ("default", En1990Snapshot::example(semio_s_plugin_norm_compliance::AnnexChoice::De)),
        ("high", semio_s_artifact_norm_en1990_examples::high_consequence_office::reference_snapshot()),
        ("road", semio_s_artifact_norm_en1990_examples::road_bridge_compliant::reference_snapshot()),
        ("road-failing", semio_s_artifact_norm_en1990_examples::road_bridge_failing::reference_snapshot()),
        ("accidental", semio_s_artifact_norm_en1990_examples::accidental_seismic_compliant::reference_snapshot()),
        ("accidental-failing", semio_s_artifact_norm_en1990_examples::accidental_seismic_failing::reference_snapshot()),
        ("fatigue", semio_s_artifact_norm_en1990_examples::fatigue_compliant::reference_snapshot()),
        ("fatigue-failing", semio_s_artifact_norm_en1990_examples::fatigue_failing::reference_snapshot()),
        ("analysed", analysed()),
        ("rail", bridge_document(semio_s_artifact_norm_en1990_model::StructureKind::RailBridge, semio_s_plugin_norm_compliance::AnnexChoice::De)),
        ("footbridge", bridge_document(semio_s_artifact_norm_en1990_model::StructureKind::Footbridge, semio_s_plugin_norm_compliance::AnnexChoice::De)),
    ];
    for (name, snapshot) in examples {
        let mut english = snapshot.clone();
        english.annex = semio_s_plugin_norm_compliance::AnnexChoice::En;
        documents.insert(format!("{name}-de"), serde_json::to_value(&snapshot).expect("json"));
        documents.insert(format!("{name}-en"), serde_json::to_value(&english).expect("json"));
    }
    let payload = serde_json::Value::Object(documents.clone()).to_string();
    let output = semio_s_plugin_norm_compliance::python_oracle::run_ok(&oracle, &[std::ffi::OsStr::new("snapshot")], Some(payload.as_bytes()));
    let expected: serde_json::Value = serde_json::from_slice(&output.stdout).expect("oracle json");
    let mut compared = 0usize;
    for (name, value) in &documents {
        let snapshot: En1990Snapshot = serde_json::from_value(value.clone()).expect("snapshot");
        let report = evaluate(&snapshot);
        let wanted = expected[name].as_object().expect("oracle snapshot");
        for check in &report.checks {
            if let Some(number) = wanted.get(&format!("_form.{}", check.id)).and_then(|n| n.as_f64()) {
                assert!((check.computed.value - number).abs() <= 1e-3 * number.abs().max(1.0), "{name} {}: FORM rust {} vs scipy {number}", check.id, check.computed.value);
                compared += 1;
            }
            if let Some(number) = wanted.get(&check.id).and_then(|n| n.as_f64()) {
                assert!((check.computed.value - number).abs() <= 1e-9 * number.abs().max(1.0), "{name} {}: rust {} vs python {number}", check.id, check.computed.value);
                compared += 1;
            }
        }
        for key in wanted.keys().filter(|key| !key.starts_with("_limit.")) {
            let id = key.strip_prefix("_form.").unwrap_or(key);
            assert!(report.checks.iter().any(|check| check.id == id), "{name}: the report lacks the check {id} of the oracle");
        }
        let beta = report.checks.iter().find(|c| c.id == "en1990.annex-c.beta").expect("beta check");
        let target = wanted["_limit.en1990.annex-c.beta"].as_f64().expect("target");
        assert!((beta.limit.value - target).abs() < 1e-6, "{name}: beta target {} vs {target}", beta.limit.value);
    }
    assert!(compared >= 300, "compared only {compared} checks");
}

fn apply_path(doc: &mut En1990Snapshot, path: &str, value: f64) {
    let mut root = semio_framework_value::ToValue::to_value(&*doc);
    semio_s_plugin_norm_app_surface::set_value_at_path(&mut root, path, semio_framework_value::DslValue::float(value)).unwrap_or_else(|e| panic!("set {path}: {e}"));
    *doc = semio_framework_value::FromValue::from_value(root).expect("from_value");
}

#[semio_framework_async_macros::async_test]
async fn table_2_1_bridge_category_remedy_flips_to_pass() {
    let mut doc = En1990Snapshot::example(semio_s_plugin_norm_compliance::AnnexChoice::De);
    doc.structure_kind = semio_s_artifact_norm_en1990_model::StructureKind::Footbridge;
    doc.design_working_life_category = 9;
    let report = evaluate(&doc);
    let fail = report.checks.iter().find(|c| c.id == "en1990.table-2.1.category").expect("a category outside Table 2.1");
    assert_eq!(fail.status, CheckStatus::Fail);
    let remedy = fail.remedies.iter().find(|r| r.applicable).expect("remedy");
    assert_eq!(remedy.target.path, "designWorkingLifeCategory");
    assert_eq!(remedy.options, ["1", "2", "3", "4", "5"]);
    doc.design_working_life_category = remedy.options.last().expect("bridge category").parse().unwrap();
    let short = evaluate(&doc);
    assert!(short.checks.iter().all(|c| c.id != fail.id), "a category of Table 2.1 is accepted");
    let life = short.checks.iter().find(|check| check.id == "en1990.a2.working-life").expect("working life of a bridge");
    assert_eq!((life.status, life.utilization, life.remedies.len()), (CheckStatus::UnverifiedBasis, 0.5, 1), "50 years are less than the 100 years of a bridge, an unverified row");
    doc.design_working_life_years = 100.0;
    let after = evaluate(&doc);
    for id in ["en1990.table-2.1.design-working-life", "en1990.a2.working-life"] {
        assert_eq!(status_of(&after, id), CheckStatus::UnverifiedBasis, "{id}: met, but the registry row is not verified");
    }
}

#[semio_framework_async_macros::async_test]
async fn bridge_a2_partial_factors_come_from_the_ndp_table() {
    use semio_s_plugin_norm_compliance::AnnexChoice;
    for annex in [AnnexChoice::De, AnnexChoice::En] {
        assert!((gamma_q(annex, Domain::Bridge, FactorSet::StrB, "rail_traffic") - 1.45).abs() < 1e-12);
        assert!((gamma_q(annex, Domain::Bridge, FactorSet::StrB, "road_traffic") - 1.35).abs() < 1e-12);
        assert!((gamma_q(annex, Domain::Bridge, FactorSet::EquA, "wind_bridge") - 1.5).abs() < 1e-12);
    }
}

#[semio_framework_async_macros::async_test]
async fn evaluate_reads_project_id_in_subject_labels() {
    let doc = En1990Snapshot::example(semio_s_plugin_norm_compliance::AnnexChoice::De);
    let report = evaluate(&doc);
    assert!(
        report.checks.iter().any(|c| c.subject.label.en.contains(&doc.project_id) || c.subject.entity_id == doc.project_id),
        "projectId must appear as report/entity label"
    );
}

#[semio_framework_async_macros::async_test]
async fn road_bridge_compliant_subject_complies() {
    let doc = semio_s_artifact_norm_en1990_examples::road_bridge_compliant::reference_snapshot();
    let report = evaluate(&doc);
    assert!(report.summary.fail == 0, "bridge compliant must pass, fails={:?}", report.checks.iter().filter(|c| c.status == CheckStatus::Fail).map(|c| &c.id).collect::<Vec<_>>());
}

#[semio_framework_async_macros::async_test]
async fn road_bridge_failing_fails_with_multiple_checks() {
    let doc = semio_s_artifact_norm_en1990_examples::road_bridge_failing::reference_snapshot();
    let report = evaluate(&doc);
    assert!(report.summary.fail >= 2, "fail_count={}", report.summary.fail);
    assert!(!report.complies());
}

#[semio_framework_async_macros::async_test]
async fn accidental_seismic_compliant_activates_6_11b_and_6_12b() {
    let doc = semio_s_artifact_norm_en1990_examples::accidental_seismic_compliant::reference_snapshot();
    let report = evaluate(&doc);
    let c611 = report.checks.iter().find(|c| c.clause.section == "6.11b").expect("6.11");
    let c612 = report.checks.iter().find(|c| c.clause.section == "6.12b").expect("6.12b");
    assert_ne!(c611.status, CheckStatus::NotApplicable);
    assert_ne!(c612.status, CheckStatus::NotApplicable);
    assert!(report.summary.fail == 0, "accidental/seismic compliant should pass");
}

#[semio_framework_async_macros::async_test]
async fn accidental_seismic_failing_fails_6_11_or_6_12b() {
    let doc = semio_s_artifact_norm_en1990_examples::accidental_seismic_failing::reference_snapshot();
    let report = evaluate(&doc);
    assert!(report.summary.fail >= 2, "fail_count={}", report.summary.fail);
    assert!(report.checks.iter().any(|c| c.clause.section == "6.11b" && c.status == CheckStatus::Fail));
    assert!(report.checks.iter().any(|c| c.clause.section == "6.12b" && c.status == CheckStatus::Fail));
}

#[semio_framework_async_macros::async_test]
async fn fatigue_compliant_subject_complies() {
    let doc = semio_s_artifact_norm_en1990_examples::fatigue_compliant::reference_snapshot();
    let report = evaluate(&doc);
    let fat = report.checks.iter().find(|c| c.id.contains("fat") || c.clause.section.to_lowercase().contains("fat")).expect("FAT");
    assert_ne!(fat.status, CheckStatus::NotApplicable);
    assert!(report.summary.fail == 0);
}

#[semio_framework_async_macros::async_test]
async fn fatigue_failing_fails_fat_check() {
    let doc = semio_s_artifact_norm_en1990_examples::fatigue_failing::reference_snapshot();
    let report = evaluate(&doc);
    assert!(report.checks.iter().any(|c| (c.id.contains("fat") || c.clause.section.to_lowercase().contains("fat")) && c.status == CheckStatus::Fail));
    assert!(!report.complies());
}

#[semio_framework_async_macros::async_test]
async fn every_editable_leaf_changes_a_check_when_perturbed_in_applicable_scope() {











    let mut building = En1990Snapshot::example(semio_s_plugin_norm_compliance::AnnexChoice::De);
    building.members[0] = Member {
        frame_height: 12.0,
        frame_drift: 0.01,
        storey_height: 3.5,
        storey_drift: 0.008,
        material_strength_k: 355.0e6,
        material_conversion_factor: 0.9,
        material_partial_factor: 1.1,
        material_design_strength: 280.0e6,
        nominal_dimension: 0.3,
        dimension_tolerance: 0.005,
        design_dimension: 0.306,
        member_alpha_cr: 12.0,
        ..building.members[0].clone()
    };
    let situational = |path: &str| ["Accidental", "Seismic"].iter().any(|suffix| path.ends_with(suffix));
    let mut building_snow = semio_s_artifact_norm_en1990_examples::high_consequence_office::reference_snapshot();
    building_snow.annex = semio_s_plugin_norm_compliance::AnnexChoice::De;
    building_snow.altitude_m = 0.0;
    let mut bridge = fast_rail_document();
    bridge.bridge_sls[0].basic_wind_speed = 50.0;
    bridge.bridge_sls[0].damping_ratio = 0.01;
    (bridge.bridge_sls[0].deck_acceleration_limit, bridge.bridge_sls[0].deck_twist_limit, bridge.bridge_sls[0].bridge_deflection_limit) = (2.0, 0.0005, 0.02);

    let mut unchanged = Vec::new();
    let mut checked = 0usize;

    {
        let base = &building;
        let mut grouped = building.clone();
        grouped.variables.iter_mut().for_each(|action| action.group = "one at a time".into());
        let (free_sig, grouped_sig) = (sig(&evaluate(base)), sig(&evaluate(&grouped)));
        let (free, grouped) = (serde_json::to_value(base).expect("json"), serde_json::to_value(&grouped).expect("json"));
        let mut leaves = Vec::new();
        walk("", &free, &mut leaves);
        for path in leaves {
            if is_exempt(&path) {
                continue;
            }
            if path.starts_with("bridgeSls") || path == "altitudeM" || situational(&path) {
                continue;
            }
            let (tree0, base_sig) = if path.ends_with(".group") { (&grouped, &grouped_sig) } else { (&free, &free_sig) };
            let cur = match get_json(&tree0, &path) {
                Some(v) => v.clone(),
                None => continue,
            };
            let next = if path == "referencePeriodYears" {
                let v = cur.as_f64().unwrap_or(50.0);
                serde_json::json!(if v >= 25.0 { 10.0 } else { 50.0 })
            } else {
                match perturb_leaf(&path, &cur, tree0) {
                    Some(v) => v,
                    None => continue,
                }
            };
            let mut tree = tree0.clone();
            if !set_json(&mut tree, &path, next) {
                continue;
            }
            let Ok(perturbed) = serde_json::from_value::<En1990Snapshot>(tree) else { continue };
            checked += 1;
            if path == "annex" {
                let mut annex_base = semio_s_artifact_norm_en1990_examples::accidental_seismic_compliant::reference_snapshot();
                annex_base.annex = semio_s_plugin_norm_compliance::AnnexChoice::De;
                let annex_sig = sig(&evaluate(&annex_base));
                annex_base.annex = semio_s_plugin_norm_compliance::AnnexChoice::En;
                if sig(&evaluate(&annex_base)) == annex_sig {
                    unchanged.push(format!("building:{path}"));
                }
            } else if sig(&evaluate(&perturbed)) == *base_sig {
                unchanged.push(format!("building:{path}"));
            }
        }
    }

    {
        let base = &building_snow;
        let base_sig = sig(&evaluate(base));
        let mut tree = serde_json::to_value(base).expect("json");
        assert!(set_json(&mut tree, "altitudeM", serde_json::json!(1200.0)));
        let perturbed: En1990Snapshot = serde_json::from_value(tree).expect("from");
        checked += 1;
        if sig(&evaluate(&perturbed)) == base_sig {
            unchanged.push("building_snow:altitudeM".into());
        }
    }

    {
        let base = &bridge;
        let base_sig = sig(&evaluate(base));
        let tree0 = serde_json::to_value(base).expect("json");
        let mut leaves = Vec::new();
        walk("", &tree0, &mut leaves);
        for path in leaves {
            if is_exempt(&path) {
                continue;
            }
            if !path.starts_with("bridgeSls") {
                continue;
            }
            let cur = match get_json(&tree0, &path) {
                Some(v) => v.clone(),
                None => continue,
            };
            let Some(next) = perturb(&cur) else { continue };
            let mut tree = tree0.clone();
            if !set_json(&mut tree, &path, next) {
                continue;
            }
            let Ok(perturbed) = serde_json::from_value::<En1990Snapshot>(tree) else { continue };
            checked += 1;
            if sig(&evaluate(&perturbed)) == base_sig {
                unchanged.push(format!("bridge:{path}"));
            }
        }
    }

    
    {
        let base = semio_s_artifact_norm_en1990_examples::accidental_seismic_compliant::reference_snapshot();
        let base_report = evaluate(&base);
        assert!(base_report.checks.iter().any(|c| c.clause.section == "6.11b" && c.status != CheckStatus::NotApplicable));
        assert!(base_report.checks.iter().any(|c| c.clause.section == "6.12b" && c.status != CheckStatus::NotApplicable));
        let base_sig = sig(&base_report);
        let tree0 = serde_json::to_value(&base).expect("json");
        let mut leaves = Vec::new();
        walk("", &tree0, &mut leaves);
        for path in leaves {
            if is_exempt(&path) {
                continue;
            }
            if !(path.starts_with("accidentals") || path.starts_with("seismics") || situational(&path)) {
                continue;
            }
            let cur = match get_json(&tree0, &path) {
                Some(v) => v.clone(),
                None => continue,
            };
            let next = if path.ends_with("importanceClass") {
                let s = cur.as_str().unwrap_or("II");
                serde_json::json!(match s { "I" => "II", "II" => "III", "III" => "IV", _ => "I" })
            } else {
                match perturb_leaf(&path, &cur, &tree0) {
                    Some(v) => v,
                    None => continue,
                }
            };
            let mut tree = tree0.clone();
            if !set_json(&mut tree, &path, next) {
                continue;
            }
            let Ok(perturbed) = serde_json::from_value::<En1990Snapshot>(tree) else { continue };
            checked += 1;
            let after = evaluate(&perturbed);
            if sig(&after) == base_sig {
                unchanged.push(format!("accidental_seismic:{path}"));
            }
        }
        let mut cleared = base.clone();
        cleared.accidentals.clear();
        cleared.seismics.clear();
        cleared.effects.retain(|e| e.action_id != "A-impact" && e.action_id != "E-1");
        let cleared_report = evaluate(&cleared);
        assert!(cleared_report.checks.iter().any(|c| c.clause.section == "6.11b" && c.status == CheckStatus::NotApplicable));
        assert!(cleared_report.checks.iter().any(|c| c.clause.section == "6.12b" && c.status == CheckStatus::NotApplicable));
    }

    assert!(checked >= 20, "expected broad leaf coverage, checked={checked}");
    assert!(unchanged.is_empty(), "leaves with no check influence: {unchanged:?} (checked={checked})");
}

const LABEL_EXCEPTIONS: &[&str] = &["projectId", "labelEn", "labelDe"];

fn leaf_name(path: &str) -> &str {
    path.rsplit(['.', ']']).next().unwrap_or(path).trim_start_matches('.')
}

fn is_exempt(path: &str) -> bool {
    let leaf = leaf_name(path);
    LABEL_EXCEPTIONS.contains(&leaf) || leaf == "name" || leaf == "title"
}

fn table_name(path: &str) -> Option<&str> {
    path.split('[').next()
}

fn sibling_id(path: &str, tree: &serde_json::Value, current: &str) -> Option<String> {
    let table = table_name(path)?;
    let arr = get_json(tree, table)?.as_array()?;
    for item in arr {
        if let Some(id) = item.get("id").and_then(|v| v.as_str()) {
            if id != current {
                return Some(id.to_string());
            }
        }
    }
    None
}

fn perturb_leaf(path: &str, cur: &serde_json::Value, tree: &serde_json::Value) -> Option<serde_json::Value> {
    let leaf = leaf_name(path);
    if leaf == "memberId" || leaf == "actionId" {
        let s = cur.as_str()?;
        return Some(serde_json::json!(format!("{s}-x")));
    }
    if leaf == "id" {
        let s = cur.as_str()?;
        if let Some(sibling) = sibling_id(path, tree, s) {
            return Some(serde_json::json!(sibling));
        }
        return Some(serde_json::json!(format!("{s}-x")));
    }
    perturb(cur)
}

fn walk(prefix: &str, value: &serde_json::Value, out: &mut Vec<String>) {
    match value {
        serde_json::Value::Object(map) => {
            for (k, v) in map {
                let p = if prefix.is_empty() { k.clone() } else { format!("{prefix}.{k}") };
                walk(&p, v, out);
            }
        }
        serde_json::Value::Array(items) => {
            for (i, v) in items.iter().enumerate() {
                let id = v.get("id").and_then(|x| x.as_str());
                let p = match id {
                    Some(id) => format!("{prefix}[id={id}]"),
                    None => format!("{prefix}[{i}]"),
                };
                walk(&p, v, out);
            }
        }
        _ => {
            if !prefix.is_empty() {
                out.push(prefix.to_string());
            }
        }
    }
}

fn get_json<'a>(root: &'a serde_json::Value, path: &str) -> Option<&'a serde_json::Value> {
    let mut cur = root;
    let mut rest = path;
    while !rest.is_empty() {
        if let Some(r) = rest.strip_prefix('.') {
            rest = r;
        }
        if let Some(r) = rest.strip_prefix('[') {
            let close = r.find(']')?;
            let inner = &r[..close];
            let arr = cur.as_array()?;
            cur = if let Some(id) = inner.strip_prefix("id=") {
                arr.iter().find(|v| v.get("id").and_then(|x| x.as_str()) == Some(id))?
            } else {
                arr.get(inner.parse::<usize>().ok()?)?
            };
            rest = &r[close + 1..];
            continue;
        }
        let end = rest.find(['.', '[']).unwrap_or(rest.len());
        let key = &rest[..end];
        cur = cur.get(key)?;
        rest = &rest[end..];
    }
    Some(cur)
}

fn set_json(root: &mut serde_json::Value, path: &str, value: serde_json::Value) -> bool {
    let mut cur = root;
    let mut rest = path;
    while !rest.is_empty() {
        if let Some(r) = rest.strip_prefix('.') {
            rest = r;
        }
        if let Some(r) = rest.strip_prefix('[') {
            let close = match r.find(']') {
                Some(c) => c,
                None => return false,
            };
            let inner = &r[..close];
            let arr = match cur.as_array_mut() {
                Some(a) => a,
                None => return false,
            };
            let idx = if let Some(id) = inner.strip_prefix("id=") {
                match arr.iter().position(|v| v.get("id").and_then(|x| x.as_str()) == Some(id)) {
                    Some(i) => i,
                    None => return false,
                }
            } else {
                match inner.parse::<usize>() {
                    Ok(i) => i,
                    Err(_) => return false,
                }
            };
            rest = &r[close + 1..];
            if rest.is_empty() {
                arr[idx] = value;
                return true;
            }
            cur = &mut arr[idx];
            continue;
        }
        let end = rest.find(['.', '[']).unwrap_or(rest.len());
        let key = &rest[..end];
        rest = &rest[end..];
        if rest.is_empty() {
            if let Some(obj) = cur.as_object_mut() {
                obj.insert(key.to_string(), value);
                return true;
            }
            return false;
        }
        cur = match cur.get_mut(key) {
            Some(v) => v,
            None => return false,
        };
    }
    false
}

fn perturb(cur: &serde_json::Value) -> Option<serde_json::Value> {
    match cur {
        serde_json::Value::Number(n) => {
            let v = n.as_f64().unwrap_or(0.0);
            let nv = if v.abs() < 1e-12 {
                1.0
            } else if (0.0..1000.0).contains(&v) && (v - 0.0).abs() < 1e-9 {
                1200.0
            } else {
                v * 1.25 + 0.5
            };
            Some(serde_json::json!(nv))
        }
        serde_json::Value::String(s) => {
            let ns = match s.as_str() {
                "De" => "En",
                "En" => "De",
                "building" => "roadBridge",
                "roadBridge" | "footbridge" | "railBridge" => "building",
                "dsl1" => "dsl2",
                "dsl2" => "dsl3",
                "dsl3" => "dsl1",
                "il1" => "il2",
                "il2" => "il3",
                "il3" => "il1",
                "office" => "snow",
                "wind" => "snow",
                "snow" => "wind",
                "road_traffic" => "rail_traffic",
                "g_sup" => "g_inf",
                "g_inf" => "prestress",
                other => return Some(serde_json::json!(format!("{other}-x"))),
            };
            Some(serde_json::json!(ns))
        }
        serde_json::Value::Bool(b) => Some(serde_json::json!(!b)),
        _ => None,
    }
}

fn sig(report: &semio_s_plugin_norm_compliance::CheckReport) -> Vec<(String, CheckStatus, i64, i64, i64)> {
    report
        .checks
        .iter()
        .map(|c| {
            (
                c.id.clone(),
                c.status,
                (c.computed.value * 1e3).round() as i64,
                (c.limit.value * 1e3).round() as i64,
                (c.utilization * 1e6).round() as i64,
            )
        })
        .collect()
}

/// 🔮️ EN 1990 third-party oracle cases: the shared harness recomputes every blessed case in `🧪️tests/🧫️fixtures/🔮️oracle-cases` with the registered libraries and fails on any mismatch beyond the tolerance profile or between libraries.
#[test]
fn third_party_libraries_reproduce_the_blessed_oracle_cases() {
    let verified = semio_s_plugin_norm_compliance::python_oracle::verify_cases_above(env!("CARGO_MANIFEST_DIR"));
    assert!(verified >= 12, "expected at least 12 verified oracle cases, got {verified}");
}

/// 🧪️ A subject with a spectrum, two FORM analyses and two test series: the document-driven Annex B/C/D and Miner checks.
fn analysed() -> En1990Snapshot {
    use semio_s_artifact_norm_en1990_model::{FatigueSpectrum, ReliabilityAnalysis, TestSeries};
    let mut doc = En1990Snapshot::example(semio_s_plugin_norm_compliance::AnnexChoice::De);
    doc.fatigue_spectra = vec![
        FatigueSpectrum { id: "FS-1".into(), member_id: "beam-B1".into(), detail_category: 71.0e6, stress_range: 80.0e6, cycles: 2.0e6 },
        FatigueSpectrum { id: "FS-2".into(), member_id: "beam-B1".into(), detail_category: 71.0e6, stress_range: 40.0e6, cycles: 2.0e6 },
        FatigueSpectrum { id: "FS-3".into(), member_id: "beam-B1".into(), detail_category: 71.0e6, stress_range: 20.0e6, cycles: 1.0e7 },
    ];
    doc.reliability_analyses = vec![
        ReliabilityAnalysis { id: "RA-1".into(), resistance_distribution: semio_s_artifact_norm_en1990_model::DistributionKind::Lognormal, resistance_mean: 600.0e3, resistance_sd: 60.0e3, action_distribution: semio_s_artifact_norm_en1990_model::DistributionKind::Gumbel, action_mean: 250.0e3, action_sd: 50.0e3, second_action_distribution: semio_s_artifact_norm_en1990_model::DistributionKind::Normal, second_action_mean: 0.0, second_action_sd: 0.0, member_id: String::new() },
        ReliabilityAnalysis { id: "RA-2".into(), resistance_distribution: semio_s_artifact_norm_en1990_model::DistributionKind::Normal, resistance_mean: 300.0e3, resistance_sd: 45.0e3, action_distribution: semio_s_artifact_norm_en1990_model::DistributionKind::Normal, action_mean: 200.0e3, action_sd: 40.0e3, second_action_distribution: semio_s_artifact_norm_en1990_model::DistributionKind::Normal, second_action_mean: 0.0, second_action_sd: 0.0, member_id: String::new() },
    ];
    doc.test_series = vec![
        TestSeries { id: "TS-1".into(), quantity: "yield strength".into(), distribution: semio_s_artifact_norm_en1990_model::TestDistribution::Normal, sample_size: 10, mean: 30.0, std_dev: 3.0, variation_known: 0.0, conversion_factor: 1.0, required: 20.0, pairs: String::new(), theory_variation: 0.0, theory_mean: 0.0 },
        TestSeries { id: "TS-2".into(), quantity: "bond strength".into(), distribution: semio_s_artifact_norm_en1990_model::TestDistribution::Lognormal, sample_size: 6, mean: 12.0, std_dev: 1.5, variation_known: 0.1, conversion_factor: 0.9, required: 10.0, pairs: String::new(), theory_variation: 0.0, theory_mean: 0.0 },
    ];
    doc
}

#[semio_framework_async_macros::async_test]
async fn analysis_rows_produce_miner_form_and_annex_d_checks() {
    let report = evaluate(&analysed());
    let get = |id: &str| report.checks.iter().find(|c| c.id == id).unwrap_or_else(|| panic!("missing {id}"));
    let damage = get("en1990.fat.damage.beam-B1");
    assert!(damage.computed.value > 1.0 && damage.status == CheckStatus::Fail && !damage.remedies.is_empty(), "D = {}", damage.computed.value);
    let form = get("en1990.annex-c.form.RA-1");
    assert!(form.computed.value > 3.0 && form.computed.value < 7.0, "beta = {}", form.computed.value);
    assert!(get("en1990.annex-c.form.RA-2").status == CheckStatus::Fail);
    assert_eq!(get("en1990.annex-d.TS-1").status, CheckStatus::UnverifiedBasis, "met with a k_n of Table D1 that is not verified");
    assert!(get("en1990.annex-d.TS-1").computed.value > 20.0 && get("en1990.annex-d.TS-1").computed.value < 30.0);
    assert!(report.checks.iter().filter(|c| c.status == CheckStatus::Fail).all(|c| !c.remedies.is_empty()), "every Fail needs a remedy");
}

#[semio_framework_async_macros::async_test]
async fn indeterminate_analyses_leave_the_basis_unverified_and_name_the_input() {
    let mut doc = analysed();
    doc.test_series[0].sample_size = 2;
    doc.fatigue_spectra[0].detail_category = 0.0;
    let report = evaluate(&doc);
    for id in ["en1990.annex-d.TS-1", "en1990.fat.damage.beam-B1"] {
        let check = report.checks.iter().find(|c| c.id == id).expect(id);
        assert!(check.status == CheckStatus::UnverifiedBasis && !check.remedies.is_empty(), "{id}");
    }
}

#[semio_framework_async_macros::async_test]
async fn dangling_spectrum_member_and_duplicate_analysis_ids_fail_integrity() {
    let mut doc = analysed();
    doc.fatigue_spectra[0].member_id = "missing".into();
    doc.test_series[1].id = "TS-1".into();
    let report = evaluate(&doc);
    assert!(report.checks.iter().any(|c| c.id == "en1990.integrity.fatigueSpectra.FS-1.memberId" && c.status == CheckStatus::Fail));
    assert!(report.checks.iter().any(|c| c.id == "en1990.integrity.duplicate.testSeries.TS-1" && c.status == CheckStatus::Fail));
}

#[semio_framework_async_macros::async_test]
async fn analyses_evaluate_without_members_and_per_row_units_equal_the_whole() {
    use semio_s_plugin_norm_compliance::incremental_evaluation::UnitSource;
    let mut doc = analysed();
    doc.members.clear();
    doc.effects.clear();
    doc.fatigue_spectra.clear();
    let whole = evaluate(&doc);
    assert!(whole.checks.iter().any(|c| c.id == "en1990.annex-c.form.RA-1"));
    let parts = En1990Units::units(&analysed());
    assert!(parts.len() >= 5, "global, member, two analyses and two series units, got {}", parts.len());
}

#[semio_framework_async_macros::async_test]
async fn actions_of_one_group_never_act_together_and_different_groups_do() {
    let mut doc = En1990Snapshot::example(semio_s_plugin_norm_compliance::AnnexChoice::De);
    doc.variables.push(semio_s_artifact_norm_en1990_model::VariableAction { id: "Q-span2".into(), category: "office".into(), qk: 40_000.0, group: String::new() });
    doc.effects.push(semio_s_artifact_norm_en1990_model::MemberEffect { member_id: "beam-B1".into(), action_id: "Q-span2".into(), influence: 1.0 });
    let effect = |groups: [&str; 2]| {
        let mut doc = doc.clone();
        (doc.variables[0].group, doc.variables[3].group) = (groups[0].into(), groups[1].into());
        let ctx = context_for(&doc, FactorSet::StrB).expect("context");
        governing(&combinations(&ctx, &member_actions(&doc, "beam-B1"), Equation::E610).expect("combinations"), false).expect("governing").total()
    };
    let free = effect(["", ""]);
    assert!(effect(["span", "span"]) < free, "two alternatives stay below two independent loads");
    for groups in [["span-1", "span-2"], ["span-1", ""], ["", "span-2"], [" ", " "], ["-", "-"]] {
        assert_eq!(effect(groups), free, "{groups:?}: no group, an empty name and a group with one member act with every other action");
    }
    let example = En1990Snapshot::example(semio_s_plugin_norm_compliance::AnnexChoice::De);
    let shown = evaluate(&example).checks.into_iter().find(|check| check.id == "en1990.str.beam-B1.6.10").expect("STR").computed.value;
    assert!((shown - (1.35 * 80e3 - 20e3 + 1.5 * (40e3 + 0.6 * 20e3 + 0.7 * 15e3))).abs() < 1e-6, "{shown}");
}

#[semio_framework_async_macros::async_test]
async fn table_b2_is_continuous_and_monotonic_between_and_beyond_its_anchors() {
    for rc in 1u8..=3 {
        let betas: Vec<f64> = [0.5, 1.0, 2.0, 10.0, 40.0, 50.0, 51.0, 100.0].iter().map(|t| target_reliability_index_for(rc, *t).expect("beta")).collect();
        assert!(betas.windows(2).all(|w| w[1] < w[0]), "RC{rc} must fall with T: {betas:?}");
        let (below, above) = (target_reliability_index_for(rc, 49.999).unwrap(), target_reliability_index_for(rc, 50.001).unwrap());
        assert!((below - above).abs() < 1e-3, "continuous at 50 a");
    }
}

#[semio_framework_async_macros::async_test]
async fn seismic_combination_scales_psi_by_phi() {
    let ctx = context_for(&En1990Snapshot::example(semio_s_plugin_norm_compliance::AnnexChoice::De), FactorSet::StrB).expect("context");
    let build = |scale: f64| vec![
        Action::new("G", ActionClass::Permanent, 100.0),
        Action::new("E", ActionClass::Seismic, 50.0),
        Action::new("Q", ActionClass::Variable, 40.0).category("office").psi_scale(scale),
    ];
    let total = |scale: f64| combinations(&ctx, &build(scale), Equation::E612b).expect("6.12b").iter().map(|c| c.total()).fold(f64::MIN, f64::max);
    assert!((total(0.5) - total(1.0)).abs() > 1e-9 && total(0.5) < total(1.0));
}

#[semio_framework_async_macros::async_test]
async fn geo2_uses_the_factors_of_set_b_and_geo3_those_of_set_c() {
    use semio_s_artifact_norm_en1990_checks::{gamma_g, gamma_q, Domain};
    for annex in [semio_s_plugin_norm_compliance::AnnexChoice::En, semio_s_plugin_norm_compliance::AnnexChoice::De] {
        assert_eq!(gamma_g(annex, Domain::Building, FactorSet::Geo2), gamma_g(annex, Domain::Building, FactorSet::StrB));
        assert_eq!(gamma_q(annex, Domain::Building, FactorSet::Geo2, "office"), 1.5);
        assert_eq!(gamma_q(annex, Domain::Building, FactorSet::GeoC, "office"), 1.3);
    }
}

fn bridge_document(kind: semio_s_artifact_norm_en1990_model::StructureKind, annex: semio_s_plugin_norm_compliance::AnnexChoice) -> En1990Snapshot {
    use semio_s_artifact_norm_en1990_model::{MemberEffect, VariableAction};
    let mut doc = En1990Snapshot::example(semio_s_plugin_norm_compliance::AnnexChoice::De);
    doc.annex = annex;
    doc.structure_kind = kind;
    doc.design_working_life_category = 5;
    doc.design_working_life_years = 100.0;
    doc.reference_period_years = 100.0;
    doc.variables = vec![
        VariableAction { id: "TS".into(), category: "road_traffic".into(), qk: 60_000.0, group: String::new() },
        VariableAction { id: "SA".into(), category: "road_single_axle".into(), qk: 50_000.0, group: String::new() },
        VariableAction { id: "W".into(), category: "wind_bridge".into(), qk: 20_000.0, group: String::new() },
    ];
    doc.effects = ["G-sup", "TS", "SA", "W"].iter().map(|action| MemberEffect { member_id: "beam-B1".into(), action_id: (*action).into(), influence: 1.0 }).collect();
    doc.effects.push(MemberEffect { member_id: "beam-B1".into(), action_id: "G-inf".into(), influence: -1.0 });
    doc
}

#[semio_framework_async_macros::async_test]
async fn annex_c_derived_rows_and_annex_d_sample_warning() {
    let mut doc = analysed();
    doc.test_series[1].sample_size = 2;
    doc.test_series[1].variation_known = 0.1;
    let report = evaluate(&doc);
    let alpha = report.checks.iter().find(|c| c.id == "en1990.annex-c.alpha.RA-1").expect("alpha row");
    assert!((alpha.computed.value - 50.0 / 60.0).abs() < 1e-9, "sigma_E / sigma_R");
    assert_eq!(alpha.status, CheckStatus::Info);
    let factors = report.checks.iter().find(|c| c.id == "en1990.annex-c.partial-factors.RA-1").expect("partial factors");
    let form = analysis_form(("lognormal", 600.0e3, 60.0e3), ("gumbel", 250.0e3, 50.0e3)).expect("form");
    let r = Dist::parse("lognormal", 600.0e3, 60.0e3).expect("r");
    let e = Dist::parse("gumbel", 250.0e3, 50.0e3).expect("e");
    let wanted = (r.fractile(0.05) / form.design_r) * (form.design_e / e.fractile(0.98));
    assert!((factors.computed.value - wanted).abs() < 1e-9 * wanted.abs(), "{} vs {wanted}", factors.computed.value);
    assert_eq!(status_of(&report, "en1990.annex-d.TS-2.sample"), CheckStatus::Warning);
    assert!(report.checks.iter().all(|c| c.id != "en1990.annex-d.TS-1.sample"));
}

#[semio_framework_async_macros::async_test]
async fn member_without_actions_is_not_assessed_and_table_2_1_deviation_is_a_warning() {
    let mut doc = En1990Snapshot::example(semio_s_plugin_norm_compliance::AnnexChoice::De);
    doc.effects.clear();
    doc.design_working_life_years = 80.0;
    let report = evaluate(&doc);
    assert_eq!(status_of(&report, "en1990.actions.beam-B1"), CheckStatus::UnverifiedBasis);
    assert_eq!(status_of(&report, "en1990.actions.missing.beam-B1"), CheckStatus::UnverifiedBasis);
    assert!(report.checks.iter().all(|c| !c.id.starts_with("en1990.str.beam-B1")), "no trivial pass against an empty combination");
    let life = report.checks.iter().find(|check| check.id == "en1990.table-2.1.design-working-life").expect("Table 2.1");
    assert!(life.status == CheckStatus::UnverifiedBasis && !life.remedies.is_empty(), "outside the category, against unverified rows");
}

#[semio_framework_async_macros::async_test]
async fn na_de_psi_rows_cover_settlement_other_actions_rail_wind_and_the_stair_categories() {
    use semio_s_plugin_norm_compliance::AnnexChoice::De;
    for (category, expected) in [("settlement", (1.0, 1.0, 1.0)), ("variable_other", (0.8, 0.7, 0.5)), ("wind_rail", (0.75, 0.5, 0.0)), ("rail_hslm", (1.0, 1.0, 0.0)), ("T1", (0.7, 0.5, 0.3)), ("Z", (0.7, 0.5, 0.3))] {
        let row = psi_lookup(De, category).unwrap_or_else(|| panic!("no psi row for {category}"));
        assert_eq!((row.psi_0, row.psi_1, row.psi_2), expected, "{category}");
        assert!(psi_is_ordered(row));
    }
}

#[semio_framework_async_macros::async_test]
async fn table_d1_matches_the_student_t_derivation_of_scipy() {
    let oracle = fixture_path!("../../🏅️standards/🔖️1/🪆️subsets/✳️any/🔮️oracles/⚖️compliance/🐍️.py");
    let output = semio_s_plugin_norm_compliance::python_oracle::run_ok(&oracle, &[std::ffi::OsStr::new("table-d1")], None);
    let derived: serde_json::Value = serde_json::from_slice(&output.stdout).expect("oracle json");
    let nodes = derived["nodes"].as_array().expect("nodes");
    let mut compared = 0;
    for (index, node) in nodes.iter().enumerate() {
        let n = node.as_f64().expect("n");
        let known = derived["known"][index].as_f64().expect("known");
        assert!((k_n(AnnexChoice::En, n, true).expect("k_n") - known).abs() < 0.02, "V known n = {n}: table {:?} vs t derivation {known}", k_n(AnnexChoice::En, n, true));
        compared += 1;
        if let Some(unknown) = derived["unknown"][index].as_f64() {
            assert!((k_n(AnnexChoice::En, n, false).expect("k_n") - unknown).abs() < 0.02, "V unknown n = {n}: table {:?} vs t derivation {unknown}", k_n(AnnexChoice::En, n, false));
            compared += 1;
        } else {
            assert!(k_n(AnnexChoice::En, n, false).is_none());
        }
    }
    assert!((k_n(AnnexChoice::En, f64::INFINITY, true).expect("k_n") - derived["infinity"].as_f64().expect("u")).abs() < 0.01 && compared >= 18);
}

#[semio_framework_async_macros::async_test]
async fn table_d2_stays_within_the_scipy_closed_form_band() {
    let oracle = fixture_path!("../../🏅️standards/🔖️1/🪆️subsets/✳️any/🔮️oracles/⚖️compliance/🐍️.py");
    let output = semio_s_plugin_norm_compliance::python_oracle::run_ok(&oracle, &[std::ffi::OsStr::new("table-d2")], None);
    let derived: serde_json::Value = serde_json::from_slice(&output.stdout).expect("oracle json");
    for (index, node) in derived["nodes"].as_array().expect("nodes").iter().enumerate() {
        let n = node.as_f64().expect("n");
        let closed = derived["known"][index].as_f64().expect("closed");
        let printed = k_d_n(AnnexChoice::En, n, true).expect("k_d_n");
        assert_eq!(printed, derived["printed"][index].as_f64().expect("printed"));
        assert!(printed >= closed && printed - closed < 0.07, "n = {n}: {printed} vs {closed}");
    }
    assert!((k_d_n(AnnexChoice::En, f64::INFINITY, true).expect("k_d_n") - derived["infinity"].as_f64().expect("u")).abs() < 0.01);
}

/// 🧪️ The V-unknown row of Table D2 is not transcribed (print checklist W3-S01c): no value is invented, so a series with unknown V_X gets no direct design value.
#[test]
fn table_d2_has_no_value_for_an_unknown_variation_coefficient() {
    for n in [3.0, 10.0, 100.0, f64::INFINITY] {
        assert!(k_d_n(AnnexChoice::En, n, false).is_none(), "n = {n}");
    }
}

fn utilization_of(report: &semio_s_plugin_norm_compliance::CheckReport, id: &str) -> f64 {
    report.checks.iter().find(|c| c.id == id).unwrap_or_else(|| panic!("missing check {id}")).utilization
}

#[semio_framework_async_macros::async_test]
async fn rail_twist_acceleration_and_end_rotation_follow_the_line_speed() {
    use semio_s_artifact_norm_en1990_model::BridgeSls;
    use semio_s_plugin_norm_compliance::AnnexChoice::En;
    let row = |speed: f64, ballast: f64| BridgeSls { id: "BS".into(), member_id: "beam-B1".into(), deck_acceleration: 4.0, deck_acceleration_limit: 9.0, deck_twist: 0.002, deck_twist_limit: 0.004, bridge_deflection: 0.0, bridge_deflection_limit: 0.0, track_gauge: 1.435, line_speed: speed, ballast_depth: ballast, deck_mass: 20_000.0, natural_frequency: 4.0, end_rotation: 0.006, basic_wind_speed: 0.0, damping_ratio: 0.0 };
    let run = |speed: f64, ballast: f64| {
        let mut rail = bridge_document(semio_s_artifact_norm_en1990_model::StructureKind::RailBridge, semio_s_plugin_norm_compliance::AnnexChoice::En);
        rail.members[0].span = 30.0;
        rail.bridge_sls = vec![row(speed, ballast)];
        evaluate(&rail)
    };
    let slow = run(100.0, 0.0);
    assert!((utilization_of(&slow, "en1990.a2.rail-twist.beam-B1.BS") - 2.87 / 4.5).abs() < 1e-9, "t = 0.002 rad · 1.435 m · 1000 against the lowest band");
    assert!(utilization_of(&slow, "en1990.a2.rail-acceleration.beam-B1.BS") < 1.0, "slab track allows 5 m/s²");
    assert!(utilization_of(&slow, "en1990.a2.rail-end-rotation.beam-B1.BS") < 1.0);
    let ballasted = run(100.0, 0.35);
    assert!(utilization_of(&ballasted, "en1990.a2.rail-acceleration.beam-B1.BS") > 1.0, "ballasted track allows 3.5 m/s²");
    let fast = run(250.0, 0.0);
    assert!(utilization_of(&fast, "en1990.a2.rail-twist.beam-B1.BS") > 1.0, "2.87 mm exceeds the 1.5 mm band above 200 km/h");
    assert!(utilization_of(&fast, "en1990.a2.rail-end-rotation.beam-B1.BS") > 1.0, "the high-speed end rotation limit is tighter");
    let building = evaluate(&En1990Snapshot::example(semio_s_plugin_norm_compliance::AnnexChoice::De));
    assert!(building.checks.iter().all(|c| !c.id.starts_with("en1990.a2.rail-")));
}

#[semio_framework_async_macros::async_test]
async fn building_frame_and_storey_drift_use_h_over_500_and_h_over_300() {
    let mut doc = En1990Snapshot::example(semio_s_plugin_norm_compliance::AnnexChoice::De);
    doc.members[0].frame_height = 12.0;
    doc.members[0].frame_drift = 0.03;
    doc.members[0].storey_height = 3.0;
    doc.members[0].storey_drift = 0.008;
    let report = evaluate(&doc);
    assert!((utilization_of(&report, "en1990.a14.frame-drift.beam-B1") - 0.03 / (12.0 / 500.0)).abs() < 1e-9);
    assert!((utilization_of(&report, "en1990.a14.storey-drift.beam-B1") - 0.008 / (3.0 / 300.0)).abs() < 1e-9);
    assert!(evaluate(&En1990Snapshot::example(semio_s_plugin_norm_compliance::AnnexChoice::De)).checks.iter().filter(|c| c.id.starts_with("en1990.a14.frame-drift") || c.id.starts_with("en1990.a14.storey-drift")).map(|c| c.status).eq([CheckStatus::NotApplicable; 2]), "without height and displacement both rows say so");
}

#[test]
fn wind_and_thermal_never_act_together_and_the_wind_cap_applies_with_traffic() {
    use semio_s_plugin_norm_compliance::AnnexChoice::En;
    let ctx = Context::new(En, Domain::Bridge, FactorSet::StrB, 1.0);
    assert!(ctx.wind_thermal_exclusive, "the registry default excludes simultaneous wind and thermal actions");
    let actions = vec![
        Action::new("G", ActionClass::Permanent, 100.0),
        Action::new("TS", ActionClass::Variable, 60.0).category("road_traffic").group("gr1a"),
        Action::new("W", ActionClass::Variable, 20.0).category("wind_bridge").cap(5.0),
        Action::new("T", ActionClass::Variable, 10.0).category("temperature_bridge"),
    ];
    let has = |combination: &Combination, id: &str| combination.terms.iter().any(|term| term.action == id);
    let all = combinations(&ctx, &actions, Equation::E610).expect("combinations");
    assert!(all.iter().all(|combination| !(has(combination, "W") && has(combination, "T"))), "no combination holds wind and thermal together");
    assert!(all.iter().any(|combination| combination.excluded == "thermal" && has(combination, "W")) && all.iter().any(|combination| combination.excluded == "wind" && has(combination, "T")));
    let alone = all.iter().find(|combination| combination.excluded == "traffic+thermal" && !has(combination, "TS")).expect("the full wind without traffic");
    assert!((alone.total() - (1.35 * 100.0 + 1.5 * 20.0)).abs() < 1e-9, "{}", alone.describe());
    for combination in all.iter().filter(|combination| has(combination, "W") && has(combination, "TS")) {
        let term = combination.terms.iter().find(|term| term.action == "W").expect("wind term");
        assert!((term.contribution - term.factor * 5.0).abs() < 1e-9, "F*_W is capped at 5 while traffic acts");
    }
    let free = Context { wind_thermal_exclusive: false, ..ctx };
    assert!(combinations(&free, &actions, Equation::E610).expect("combinations").iter().any(|combination| has(combination, "W") && has(combination, "T")));
    let alone = vec![Action::new("G", ActionClass::Permanent, 100.0), Action::new("W", ActionClass::Variable, 20.0).category("wind_bridge").cap(5.0)];
    let wind = combinations(&ctx, &alone, Equation::E610).expect("combinations");
    assert!(wind.iter().all(|combination| combination.terms.iter().filter(|term| term.action == "W").all(|term| (term.contribution - term.factor * 20.0).abs() < 1e-9)), "without traffic the wind action is uncapped");
}

#[semio_framework_async_macros::async_test]
async fn the_declared_basic_wind_speed_caps_the_member_wind_action_at_the_registry_speed() {
    use semio_s_plugin_norm_compliance::AnnexChoice::En;
    let mut doc = bridge_document(semio_s_artifact_norm_en1990_model::StructureKind::RoadBridge, En);
    doc.bridge_sls = vec![semio_s_artifact_norm_en1990_model::BridgeSls { id: "BS".into(), member_id: "beam-B1".into(), deck_acceleration: 0.0, deck_acceleration_limit: 0.0, deck_twist: 0.0, deck_twist_limit: 0.0, bridge_deflection: 0.0, bridge_deflection_limit: 0.0, track_gauge: 0.0, line_speed: 0.0, ballast_depth: 0.0, deck_mass: 0.0, natural_frequency: 0.0, end_rotation: 0.0, basic_wind_speed: 50.0, damping_ratio: 0.0 }];
    let wind = |doc: &En1990Snapshot| member_actions(doc, "beam-B1").into_iter().find(|action| action.id == "W").expect("wind action").cap;
    let capped = wind(&doc).expect("capped");
    assert!((capped - 20_000.0 * (35.0_f64 / 50.0).powi(2)).abs() < 1e-6);
    doc.bridge_sls[0].basic_wind_speed = 30.0;
    assert_eq!(wind(&doc), None, "a basic wind speed below the cap speed needs no cap");
    doc.bridge_sls[0].basic_wind_speed = 0.0;
    assert_eq!(wind(&doc), None, "no declared speed, no cap");
}

/// 🚆️ A rail bridge at 220 km/h whose deck row is complete.
fn fast_rail_document() -> En1990Snapshot {
    let mut rail = bridge_document(semio_s_artifact_norm_en1990_model::StructureKind::RailBridge, semio_s_plugin_norm_compliance::AnnexChoice::En);
    rail.members[0].span = 30.0;
    rail.bridge_sls = vec![semio_s_artifact_norm_en1990_model::BridgeSls { id: "BS".into(), member_id: "beam-B1".into(), deck_acceleration: 1.0, deck_acceleration_limit: 9.0, deck_twist: 0.001, deck_twist_limit: 0.004, bridge_deflection: 0.01, bridge_deflection_limit: 0.1, track_gauge: 1.435, line_speed: 160.0, ballast_depth: 0.0, deck_mass: 20_000.0, natural_frequency: 4.0, end_rotation: 0.004, basic_wind_speed: 0.0, damping_ratio: 0.0 }];
    rail.bridge_sls[0].natural_frequency = 3.0;
    rail.bridge_sls[0].deck_mass = 6000.0;
    rail.bridge_sls[0].line_speed = rail.bridge_sls[0].line_speed.max(220.0);
    rail
}

fn status_of(report: &semio_s_plugin_norm_compliance::CheckReport, id: &str) -> CheckStatus {
    report.checks.iter().find(|c| c.id == id).unwrap_or_else(|| panic!("missing check {id}")).status
}

#[semio_framework_async_macros::async_test]
async fn bridges_use_eq_610_only_and_buildings_keep_610ab_in_en() {
    use semio_s_plugin_norm_compliance::AnnexChoice::En;
    let bridge = evaluate(&bridge_document(semio_s_artifact_norm_en1990_model::StructureKind::RoadBridge, En));
    assert!(bridge.checks.iter().any(|c| c.id == "en1990.str.beam-B1.6.10"));
    assert!(bridge.checks.iter().all(|c| !c.id.ends_with("6.10a") && !c.id.ends_with("6.10b")), "Annex A2.3.1 uses Eq. 6.10 only");
    let building = evaluate(&En1990Snapshot { annex: En, ..En1990Snapshot::example(semio_s_plugin_norm_compliance::AnnexChoice::De) });
    assert!(building.checks.iter().any(|c| c.id == "en1990.str.beam-B1.6.10a") && building.checks.iter().any(|c| c.id == "en1990.str.beam-B1.6.10b"));
}

#[test]
fn strength_checks_name_the_fundamental_equation_and_its_relation_to_the_material_norms() {
    use semio_s_artifact_norm_en1990_model::StructureKind::RoadBridge;
    use semio_s_plugin_norm_compliance::AnnexChoice::{De, En};
    let building = |annex| En1990Snapshot { annex, ..En1990Snapshot::example(De) };
    for (doc, suffixes, en, de) in [
        (building(En), &["6.10a", "6.10b"][..], "their design effect can be larger", "kann daher größer sein"),
        (building(De), &["6.10"][..], "not offered in the NA-DE annex", "im NA-DE nicht angeboten"),
        (bridge_document(RoadBridge, En), &["6.10"][..], "the only one for bridges", "die einzige für Brücken"),
    ] {
        let report = evaluate(&doc);
        for (kind, suffix) in ["str", "geo"].into_iter().flat_map(|kind| suffixes.iter().map(move |suffix| (kind, suffix))) {
            let id = format!("en1990.{kind}.beam-B1.{suffix}");
            let check = report.checks.iter().find(|check| check.id == id).unwrap_or_else(|| panic!("missing check {id}"));
            assert!(check.explanation.en.contains(en) && check.explanation.de.contains(de), "{id}: {:?}", check.explanation);
        }
    }
}

/// 🕳️ A missing effect row leaves the combinations open and names the actions; an entered zero is a statement, not a gap, and changes no utilisation.
#[test]
fn an_action_without_an_effect_row_leaves_the_combinations_open_and_an_entered_zero_does_not() {
    use semio_s_artifact_norm_en1990_model::MemberEffect;
    let id = "en1990.actions.missing.beam-B1";
    let mut complete = En1990Snapshot::example(semio_s_plugin_norm_compliance::AnnexChoice::De);
    complete.seismics.push(SeismicAction { id: "E-1".into(), a_ek: 60_000.0, importance_class: ImportanceClass::II });
    complete.effects.push(MemberEffect { member_id: "beam-B1".into(), action_id: "E-1".into(), influence: 1.0 });
    assert!(evaluate(&complete).checks.iter().all(|check| !check.id.starts_with("en1990.actions.missing.")));
    let mut gap = complete.clone();
    gap.effects.retain(|effect| effect.action_id != "Q-wind" && effect.action_id != "E-1");
    let report = evaluate(&gap);
    let check = report.checks.iter().find(|check| check.id == id).expect("missing effects");
    assert_eq!((check.status, check.utilization, check.evidence_only), (CheckStatus::UnverifiedBasis, 0.0, true));
    assert!(check.explanation.en.contains("for: Q-wind, E-1.") && check.explanation.de.contains("für: Q-wind, E-1."), "{:?}", check.explanation);
    assert!(!check.remedies.is_empty() && check.remedies.iter().all(|remedy| !remedy.applicable), "no one-click zero");
    let mut stated = gap.clone();
    stated.effects.extend(["Q-wind", "E-1"].map(|action| MemberEffect { member_id: "beam-B1".into(), action_id: action.into(), influence: 0.0 }));
    let verdicts = |report: &semio_s_plugin_norm_compliance::CheckReport| report.checks.iter().filter(|check| check.id != id).map(|check| (check.id.clone(), check.utilization)).collect::<Vec<_>>();
    let filled = evaluate(&stated);
    assert!(filled.checks.iter().all(|check| check.id != id));
    assert_eq!(verdicts(&filled), verdicts(&report));
    assert!(report.checks.iter().any(|check| check.id.starts_with("en1990.str.beam-B1") && check.explanation.en.contains("missing or 0 for Q-wind.")));
    assert!(filled.checks.iter().all(|check| !check.explanation.en.contains("missing or 0 for")), "a stated 0 opens nothing");
}

#[semio_framework_async_macros::async_test]
async fn traffic_load_groups_must_be_exclusive_and_the_remedy_names_the_group() {
    use semio_s_plugin_norm_compliance::AnnexChoice::En;
    let mut doc = bridge_document(semio_s_artifact_norm_en1990_model::StructureKind::RoadBridge, En);
    let report = evaluate(&doc);
    let check = report.checks.iter().find(|c| c.id == "en1990.a2.traffic-groups").expect("traffic groups check");
    assert_eq!(check.status, CheckStatus::Warning);
    assert!(!check.remedies.is_empty(), "a warning carries the remedy");
    doc.variables[0].group = "gr1a".into();
    doc.variables[1].group = "gr1b".into();
    assert_eq!(status_of(&evaluate(&doc), "en1990.a2.traffic-groups"), CheckStatus::Pass);
    doc.variables[1].group = "gr1a".into();
    assert_eq!(status_of(&evaluate(&doc), "en1990.a2.traffic-groups"), CheckStatus::Warning, "two groups may not share one group id");
    assert_eq!(status_of(&evaluate(&En1990Snapshot::example(semio_s_plugin_norm_compliance::AnnexChoice::De)), "en1990.annex-b.kfi-applied"), CheckStatus::Info);
}

/// 🚦️ Components of one load group without a common id fail, also when it is the only load group; the message names the ids, the remedies restore the full load, and the smaller load of the split document shows why.
#[semio_framework_async_macros::async_test]
async fn a_split_traffic_load_group_fails_names_its_ids_and_the_remedies_restore_the_load() {
    use semio_s_artifact_norm_en1990_model::{LoadGroup, MemberEffect, StructureKind::RoadBridge, TrafficGroup, VariableAction};
    use semio_s_plugin_norm_compliance::AnnexChoice::En;
    let with = |ts: &str, udl: &str| {
        let mut doc = bridge_document(RoadBridge, En);
        doc.variables.retain(|variable| variable.id != "SA");
        doc.effects.retain(|effect| effect.action_id != "SA");
        doc.variables[0].group = ts.into();
        doc.variables.push(VariableAction { id: "UDL".into(), category: "road_udl".into(), qk: 40_000.0, group: udl.into() });
        doc.effects.push(MemberEffect { member_id: "beam-B1".into(), action_id: "UDL".into(), influence: 1.0 });
        doc
    };
    let groups = |doc: &En1990Snapshot| evaluate(doc).checks.into_iter().find(|c| c.id == "en1990.a2.traffic-groups").expect("traffic groups check");
    let load = |doc: &En1990Snapshot| evaluate(doc).checks.iter().find(|c| c.id == "en1990.str.beam-B1.6.10").expect("6.10").computed.value;
    let whole = with("gr1a", "gr1a");
    assert_eq!(groups(&whole).status, CheckStatus::NotApplicable, "one load group acting as one load");
    for (ts, udl, names, remedies) in [("gr1a", "gr1b", ["TS (gr1a)", "UDL (gr1b)"], 1), ("gr1a", "", ["TS (gr1a)", "UDL (no group)"], 1), ("", "", ["TS (no group)", "UDL (no group)"], 2)] {
        let doc = with(ts, udl);
        let check = groups(&doc);
        assert_eq!(check.status, CheckStatus::Fail, "{ts:?}/{udl:?}");
        assert!(names.iter().all(|name| check.explanation.en.contains(name)), "{}", check.explanation.en);
        assert_eq!(check.remedies.len(), remedies);
        assert!(check.remedies.iter().all(|remedy| remedy.target.path.starts_with("variables[id=") && remedy.target.path.ends_with("].group")));
        assert!(load(&doc) < load(&whole) - 1.0, "{ts:?}/{udl:?}: the split load group is lighter");
        let mut repaired = doc.clone();
        for variable in repaired.variables.iter_mut().filter(|variable| check.remedies.iter().any(|remedy| remedy.target.path == format!("variables[id={}].group", variable.id))) {
            variable.group = "gr1a".into();
        }
        assert_ne!(groups(&repaired).status, CheckStatus::Fail);
        assert!((load(&repaired) - load(&whole)).abs() < 1e-6, "{ts:?}/{udl:?}: the remedies restore the full load");
    }
    let mut tabled = with("", "");
    tabled.traffic_groups = vec![TrafficGroup { id: "TG-ts".into(), group: LoadGroup::GR1A, variable_id: "TS".into() }, TrafficGroup { id: "TG-udl".into(), group: LoadGroup::GR2, variable_id: "UDL".into() }];
    let check = groups(&tabled);
    assert_eq!((check.status, check.remedies.len()), (CheckStatus::Fail, 1));
    assert_eq!(check.remedies[0].target.path, "trafficGroups[id=TG-udl].group", "the table row wins over the group text, so the remedy edits the row");
    tabled.traffic_groups[1].group = LoadGroup::GR1A;
    tabled.variables.push(VariableAction { id: "TS-2".into(), category: "road_traffic".into(), qk: 30_000.0, group: String::new() });
    tabled.traffic_groups.push(TrafficGroup { id: "TG-ts-2".into(), group: LoadGroup::GR2, variable_id: "TS-2".into() });
    assert_ne!(groups(&tabled).status, CheckStatus::Fail, "LM1 accompanies gr2 by Table 4.4a while gr1a keeps its own");
}

/// ↕️ Uplift by wind, impact, earthquake and construction load: every combination check verifies the reversed effect against the same resistance or criterion, 6.11b and 6.12b also against R_d,GEO, and each remedy of a failing reversed row clears it.
#[semio_framework_async_macros::async_test]
async fn a_reversed_effect_is_verified_in_every_combination_check() {
    let doc: En1990Snapshot = serde_json::from_str(include_str!("../../../../🧪️tests/🧫️fixtures/🚦️check-outcome/effect-reversal-fail/🔣️.json")).expect("fixture");
    let report = evaluate(&doc);
    let find = |id: &str| report.checks.iter().find(|c| c.id == format!("en1990.{id}")).unwrap_or_else(|| panic!("{id}"));
    for (id, effect, resistance) in [
        ("geo.beam-B1.set-c.min", 16_000.0, 15_000.0),
        ("6.11b.beam-B1.min", 54_000.0, 45_000.0),
        ("6.11b.beam-B1.geo.min", 54_000.0, 15_000.0),
        ("6.12b.beam-B1", 71_500.0, 45_000.0),
        ("6.12b.beam-B1.min", 50_000.0, 45_000.0),
        ("a2.transient.beam-B1.min", 65_000.0, 45_000.0),
        ("sls.beam-B1.6.14b.min", 10_000.0, 8_000.0),
    ] {
        let check = find(id);
        assert_eq!(check.status, CheckStatus::Fail, "{id}");
        assert!((check.computed.value - effect).abs() < 1e-6 && (check.limit.value - resistance).abs() < 1e-6, "{id}: {} / {}", check.computed.value, check.limit.value);
        assert_eq!(check.remedies.len(), 1, "{id}");
    }
    assert!((find("fat.beam-B1").computed.value - 6_500.0).abs() < 1e-6, "range 12.5 − 6.0 kN");
    let deflection = find("a14.deflection-w3.beam-B1");
    assert_eq!(deflection.status, CheckStatus::Fail, "an upward movement is limited like a downward one");
    assert!((deflection.utilization - 1.25).abs() < 1e-9);
    assert!(report.checks.iter().all(|c| !c.id.ends_with("6.15b.min")), "the frequent effect does not reverse");
    let mut repaired = doc.clone();
    (repaired.members[0].rd_str, repaired.members[0].rd_geo, repaired.members[0].sls_limit_char, repaired.members[0].deflection_w3) = (72_500.0, 72_500.0, 15_000.0, -0.02);
    let failing: Vec<String> = evaluate(&repaired).checks.into_iter().filter(|c| c.status == CheckStatus::Fail).map(|c| c.id).collect();
    assert!(failing.is_empty(), "{failing:?}");
}

/// 🛡️ The accidental and seismic checks use the resistance entered for their situation; without one they use the persistent value, never as a plain pass, and one warning per situation names the assumption.
#[semio_framework_async_macros::async_test]
async fn a_situation_resistance_is_used_when_entered_and_named_as_an_assumption_when_missing() {
    let assumed: En1990Snapshot = serde_json::from_str(include_str!("../../../../🧪️tests/🧫️fixtures/🚦️check-outcome/effect-reversal-pass/🔣️.json")).expect("fixture");
    let entered: En1990Snapshot = serde_json::from_str(include_str!("../../../../🧪️tests/🧫️fixtures/🚦️check-outcome/situation-resistance-pass/🔣️.json")).expect("fixture");
    let failing: En1990Snapshot = serde_json::from_str(include_str!("../../../../🧪️tests/🧫️fixtures/🚦️check-outcome/situation-resistance-fail/🔣️.json")).expect("fixture");
    let warnings = |doc: &En1990Snapshot| evaluate(doc).checks.into_iter().filter(|c| c.id.starts_with("en1990.resistance.assumed.")).collect::<Vec<_>>();
    let find = |doc: &En1990Snapshot, id: &str| evaluate(doc).checks.into_iter().find(|c| c.id == id).unwrap_or_else(|| panic!("{id}"));
    let rows = warnings(&assumed);
    assert_eq!(rows.iter().map(|c| c.id.as_str()).collect::<Vec<_>>(), ["en1990.resistance.assumed.beam-B1.6.11b", "en1990.resistance.assumed.beam-B1.6.12b"]);
    for (check, fields, en, de) in [(&rows[0], ["rdStrAccidental", "rdGeoAccidental"], "accidental situation", "außergewöhnliche Situation"), (&rows[1], ["rdStrSeismic", "rdGeoSeismic"], "seismic situation", "Erdbebensituation")] {
        assert!(check.status == CheckStatus::Warning && check.evidence_only, "{}", check.id);
        assert!(check.explanation.en.contains(en) && check.explanation.de.contains(de), "{}", check.explanation.en);
        assert!(["R_d,STR", "R_d,GEO"].iter().all(|name| check.explanation.en.contains(name) && check.explanation.de.contains(name)), "{}", check.explanation.de);
        assert_eq!(check.remedies.iter().map(|r| r.target.path.clone()).collect::<Vec<_>>(), fields.map(|field| format!("members[id=beam-B1].{field}")));
    }
    let relying = find(&assumed, "en1990.6.12b.beam-B1");
    assert!(!matches!(relying.status, CheckStatus::Pass | CheckStatus::Fail), "{:?}", relying.status);
    assert!(relying.subject.path.ends_with(".rdStr") && relying.explanation.en.contains("persistent situation, assumed") && relying.explanation.de.contains("ständigen Situation, angenommen"));
    assert!(warnings(&entered).is_empty() && warnings(&failing).is_empty());
    let own = find(&entered, "en1990.6.12b.beam-B1");
    assert!(own.subject.path.ends_with(".rdStrSeismic") && (own.limit.value - 150_000.0).abs() < 1e-6 && own.explanation.en.contains("entered for the seismic situation"));
    let failed: Vec<_> = evaluate(&failing).checks.into_iter().filter(|c| c.status == CheckStatus::Fail).collect();
    assert_eq!(failed.iter().map(|c| c.id.as_str()).collect::<std::collections::BTreeSet<_>>(), std::collections::BTreeSet::from(["en1990.6.11b.beam-B1", "en1990.6.11b.beam-B1.min", "en1990.6.12b.beam-B1.geo"]));
    assert!(failed.iter().all(|c| c.remedies.len() == 1 && (c.remedies[0].target.path.ends_with(".rdStrAccidental") || c.remedies[0].target.path.ends_with(".rdGeoSeismic"))));
    let mut partial = entered.clone();
    partial.members[0].rd_geo_seismic = 0.0;
    let rows = warnings(&partial);
    assert_eq!(rows.len(), 1);
    assert!(rows[0].explanation.en.contains("R_d,GEO") && !rows[0].explanation.en.contains("R_d,STR") && rows[0].remedies.len() == 1);
    let mut short = assumed.clone();
    short.members[0].rd_str = 1.0;
    assert_eq!(find(&short, "en1990.6.12b.beam-B1").status, CheckStatus::Fail, "an assumption never softens a fail");
}

/// 📳️ A fatigue range above its resistance fails while nothing else verifies the member, and is no failure once a determinate spectrum does; it never passes.
#[semio_framework_async_macros::async_test]
async fn an_exceeded_fatigue_range_fails_unless_a_spectrum_verifies_the_member() {
    let alone: En1990Snapshot = serde_json::from_str(include_str!("../../../../🧪️tests/🧫️fixtures/🚦️check-outcome/fatigue-range-alone-fail/🔣️.json")).expect("fixture");
    let within: En1990Snapshot = serde_json::from_str(include_str!("../../../../🧪️tests/🧫️fixtures/🚦️check-outcome/fatigue-range-alone-pass/🔣️.json")).expect("fixture");
    let verified: En1990Snapshot = serde_json::from_str(include_str!("../../../../🧪️tests/🧫️fixtures/🚦️check-outcome/effect-reversal-fail/🔣️.json")).expect("fixture");
    let mut indeterminate = verified.clone();
    indeterminate.fatigue_spectra[0].detail_category = 0.0;
    for (name, doc, status, utilization) in [("alone", &alone, CheckStatus::Fail, 1.3), ("within", &within, CheckStatus::UnverifiedBasis, 0.65), ("verified", &verified, CheckStatus::UnverifiedBasis, 1.3), ("indeterminate", &indeterminate, CheckStatus::Fail, 1.3)] {
        let report = evaluate(doc);
        let range = report.checks.iter().find(|c| c.id == "en1990.fat.beam-B1").expect("fatigue range");
        assert_eq!(range.status, status, "{name}");
        assert!((range.utilization - utilization).abs() < 1e-9, "{name}: {}", range.utilization);
        assert_eq!(range.remedies.is_empty(), utilization <= 1.0, "{name}");
    }
}

#[semio_framework_async_macros::async_test]
async fn execution_actions_act_in_the_transient_situation_only() {
    use semio_s_artifact_norm_en1990_model::{MemberEffect, VariableAction};
    use semio_s_plugin_norm_compliance::AnnexChoice::En;
    let mut doc = bridge_document(semio_s_artifact_norm_en1990_model::StructureKind::RoadBridge, En);
    doc.variables.push(VariableAction { id: "QC".into(), category: "construction_load".into(), qk: 90_000.0, group: String::new() });
    doc.effects.push(MemberEffect { member_id: "beam-B1".into(), action_id: "QC".into(), influence: 1.0 });
    let persistent = evaluate(&bridge_document(semio_s_artifact_norm_en1990_model::StructureKind::RoadBridge, En));
    let with_execution = evaluate(&doc);
    let effect = |report: &semio_s_plugin_norm_compliance::CheckReport| report.checks.iter().find(|c| c.id == "en1990.str.beam-B1.6.10").expect("str").computed.value;
    assert!((effect(&persistent) - effect(&with_execution)).abs() < 1e-9, "construction loads never enter the persistent combination");
    let transient = with_execution.checks.iter().find(|c| c.id == "en1990.a2.transient.beam-B1").expect("transient check");
    let ctx = context_for(&doc, FactorSet::StrB).expect("context");
    let expected = 1.35 * 80_000.0 - 1.0 * 20_000.0 + 1.5 * 90_000.0;
    let own = combinations(&ctx.transient(), &member_actions(&doc, "beam-B1"), Equation::E610).expect("combinations");
    assert!((governing(&own, false).expect("governing").total() - expected).abs() < 1e-6 && (transient.computed.value - expected).abs() < 1e-6, "transient E_d {} vs {expected}", transient.computed.value);
    assert!(persistent.checks.iter().all(|c| c.id != "en1990.a2.transient.beam-B1"));
}

#[semio_framework_async_macros::async_test]
async fn declared_limits_more_lenient_than_the_recommendation_warn_with_a_remedy() {
    let mut doc = En1990Snapshot::example(semio_s_plugin_norm_compliance::AnnexChoice::De);
    doc.members[0].deflection_limit_ratio = 150.0;
    doc.members[0].vibration_frequency_min = 2.0;
    let report = evaluate(&doc);
    for id in ["en1990.a14.basis.net-ratio.beam-B1", "en1990.a14.basis.vibration.beam-B1"] {
        let check = report.checks.iter().find(|c| c.id == id).unwrap_or_else(|| panic!("missing {id}"));
        assert!(matches!(check.status, CheckStatus::Warning | CheckStatus::UnverifiedBasis) && !check.remedies.is_empty(), "{id}: {:?}", check.status);
    }
    assert!(report.checks.iter().all(|c| c.id != "en1990.a14.basis.w3-ratio.beam-B1" || c.status != CheckStatus::Fail));
    let rail = fast_rail_document();
    let report = evaluate(&rail);
    for key in ["acceleration", "twist", "deflection"] {
        let check = report.checks.iter().find(|c| c.id == format!("en1990.a2.basis.{key}.beam-B1.BS")).unwrap_or_else(|| panic!("missing {key}"));
        assert!(!check.remedies.is_empty() && check.explanation.en.contains("more lenient"), "{key}: lenient declared limit exceeds the recommendation");
        assert_eq!(check.rated_utilisation(), None, "{key}: a limit against a limit is no utilisation");
    }
}

#[semio_framework_async_macros::async_test]
async fn every_traced_verification_id_is_realised_by_a_document_check() {
    use semio_s_artifact_norm_en1990_model::{MemberEffect, VariableAction};
    use semio_s_plugin_norm_compliance::AnnexChoice::En;
    let empty = En1990Snapshot { members: Vec::new(), ..En1990Snapshot::example(semio_s_plugin_norm_compliance::AnnexChoice::De) };
    let mut execution = bridge_document(semio_s_artifact_norm_en1990_model::StructureKind::RoadBridge, En);
    execution.variables.push(VariableAction { id: "QC".into(), category: "construction_load".into(), qk: 90_000.0, group: String::new() });
    execution.effects.push(MemberEffect { member_id: "beam-B1".into(), action_id: "QC".into(), influence: 1.0 });
    let rail = fast_rail_document();
    let mut extended = En1990Snapshot::example(semio_s_plugin_norm_compliance::AnnexChoice::De);
    extended.annex = En;
    extended.members[0].material_strength_k = 355.0e6;
    extended.members[0].material_partial_factor = 1.1;
    extended.members[0].nominal_dimension = 0.3;
    extended.members[0].dimension_tolerance = 0.005;
    extended.members[0].member_alpha_cr = 12.0;
    extended.factor_overrides = vec![override_row("O1", FactorKind::Psi0, "Q-wind", 0.4, "wind tunnel study")];
    let documents = [
        En1990Snapshot::example(semio_s_plugin_norm_compliance::AnnexChoice::De),
        extended,
        En1990Snapshot { design_working_life_category: 9, ..En1990Snapshot::example(semio_s_plugin_norm_compliance::AnnexChoice::De) },
        empty,
        analysed(),
        execution,
        rail,
        semio_s_artifact_norm_en1990_examples::fatigue_compliant::reference_snapshot(),
        semio_s_artifact_norm_en1990_examples::accidental_seismic_compliant::reference_snapshot(),
        missing_input_document("effect-reversal-pass"),
        missing_input_document("road-bridge-showcase-pass"),
    ];
    let ids: Vec<String> = documents.iter().flat_map(|document| evaluate(document).checks.into_iter().map(|check| check.id)).collect();
    let missing: Vec<&str> = semio_s_artifact_norm_en1990_checks::spec_trace::TABLE
        .items
        .iter()
        .filter_map(|item| match &item.realisation {
            semio_s_plugin_norm_compliance::spec_trace::Realisation::Check(fragments) => Some(fragments.iter().copied()),
            _ => None,
        })
        .flatten()
        .filter(|fragment| !ids.iter().any(|id| id.contains(fragment)))
        .collect();
    assert!(missing.is_empty(), "spec-trace fragments no document emits (catalogue keys must follow the clause spelling 6.11b, 6.12b): {missing:?}");
    let emitted = documents
        .iter()
        .fold(semio_s_plugin_norm_compliance::spec_trace::Emitted::default(), |emitted, document| emitted.with_checks(evaluate(document).checks.into_iter().map(|check| check.id)))
        .with_case_catalogue::<semio_s_artifact_norm_en1990_checks::catalogue::En1990Cases>(En);
    semio_s_plugin_norm_compliance::spec_trace::assert_traced(&semio_s_artifact_norm_en1990_checks::spec_trace::TABLE, &emitted);
}

fn override_row(id: &str, factor: FactorKind, target: &str, value: f64, justification: &str) -> semio_s_artifact_norm_en1990_model::FactorOverride {
    semio_s_artifact_norm_en1990_model::FactorOverride { id: id.into(), factor, target: target.into(), value, justification: justification.into() }
}

fn term_factor(doc: &En1990Snapshot, action: &str) -> (f64, bool) {
    let ctx = context_for(doc, FactorSet::StrB).expect("context");
    let all = combinations(&ctx, &member_actions(doc, "beam-B1"), Equation::E610).expect("combinations");
    let combination = all.iter().find(|c| c.leading == "Q-office").expect("office leading");
    let term = combination.terms.iter().find(|t| t.action == action).expect("term");
    (term.factor, term.deviates)
}

#[test]
fn an_allowed_psi_override_changes_the_combination_and_warns_with_the_annex_value() {
    use semio_s_plugin_norm_compliance::AnnexChoice::De;
    let mut doc = En1990Snapshot::example(semio_s_plugin_norm_compliance::AnnexChoice::De);
    doc.annex = De;
    let (annex_factor, annex_deviates) = term_factor(&doc, "Q-wind");
    assert!(!annex_deviates);
    doc.factor_overrides = vec![override_row("O1", FactorKind::Psi0, "Q-wind", 0.5, "wind tunnel study")];
    let (factor, deviates) = term_factor(&doc, "Q-wind");
    assert!(deviates && (factor - annex_factor / psi_lookup(De, "wind").unwrap().psi_0 * 0.5).abs() < 1e-9, "factor {factor}");
    let report = evaluate(&doc);
    let check = report.checks.iter().find(|c| c.id == "en1990.override.O1").expect("override check");
    assert_eq!(check.status, CheckStatus::UnverifiedBasis, "the deviation rests on an unverified permission of the National Annex");
    assert!(check.explanation.en.contains("Deviates from the National Annex") && check.explanation.de.contains("Weicht vom Nationalen Anhang ab"));
    assert!(!check.remedies.is_empty());
    assert!(report.checks.iter().any(|c| c.id.starts_with("en1990.str.beam-B1") && c.explanation.en.contains("deviates from NA")));
}

#[test]
fn a_row_reset_to_the_annex_value_is_applied_without_deviating() {
    use semio_s_plugin_norm_compliance::AnnexChoice::De;
    let mut doc = En1990Snapshot::example(semio_s_plugin_norm_compliance::AnnexChoice::De);
    doc.annex = De;
    let annex = factor_overrides::annex_for_action(&doc, FactorKind::Psi0, "Q-wind").expect("annex psi0");
    doc.factor_overrides = vec![override_row("O1", FactorKind::Psi0, "Q-wind", annex, "reset")];
    assert_eq!(factor_overrides::verdicts(&doc), vec![factor_overrides::Verdict::Applied]);
    assert_eq!(factor_overrides::deviations(&doc), vec![false]);
    assert!(factor_overrides::action_override(&doc, "Q-wind").is_empty());
    assert!(!term_factor(&doc, "Q-wind").1);
    let report = evaluate(&doc);
    let check = report.checks.iter().find(|c| c.id == "en1990.override.O1").expect("override check");
    assert_eq!(check.status, CheckStatus::Info);
    assert!(check.remedies.is_empty() && check.explanation.en.contains("no effect") && check.explanation.de.contains("wirkungslos"));
    doc.factor_overrides = vec![override_row("O0", FactorKind::Psi0, "", 0.3, "brief"), override_row("O1", FactorKind::Psi0, "Q-wind", annex, "reset")];
    assert_eq!(factor_overrides::deviations(&doc), vec![true, false]);
    assert_eq!(factor_overrides::action_override(&doc, "Q-wind").psi[0], None, "the later, more specific reset wins over the general row");
    assert_eq!(factor_overrides::action_override(&doc, "Q-office").psi[0], Some(0.3));
    assert_eq!(factor_overrides::rows_for(&doc, "Q-wind").len(), 2);
}

#[test]
fn a_gamma_override_applies_only_where_the_annex_allows_it() {
    use semio_s_plugin_norm_compliance::AnnexChoice::{De, En};
    let mut doc = En1990Snapshot::example(semio_s_plugin_norm_compliance::AnnexChoice::De);
    doc.annex = En;
    let (base, _) = term_factor(&doc, "Q-office");
    doc.factor_overrides = vec![override_row("G1", FactorKind::Gamma, "Q-office", 1.2, "controlled use")];
    let (factor, deviates) = term_factor(&doc, "Q-office");
    assert!(deviates && (factor - 1.2).abs() < 1e-9 && factor < base);
    doc.annex = De;
    let (factor_de, deviates_de) = term_factor(&doc, "Q-office");
    assert!(!deviates_de && factor_de > 1.2, "the National Annex fixes gamma: the row is ignored");
    let report = evaluate(&doc);
    let check = report.checks.iter().find(|c| c.id == "en1990.override.G1").expect("override check");
    assert_eq!(check.status, CheckStatus::Fail);
    assert!(!check.remedies.is_empty());
}

#[test]
fn invalid_unjustified_unknown_and_superseded_override_rows_never_reach_the_generator() {
    use semio_s_plugin_norm_compliance::AnnexChoice::De;
    let mut doc = En1990Snapshot::example(semio_s_plugin_norm_compliance::AnnexChoice::De);
    doc.annex = De;
    doc.factor_overrides = vec![
        override_row("A", FactorKind::Psi0, "Q-wind", 1.7, "too large"),
        override_row("B", FactorKind::Psi0, "Q-wind", 0.4, ""),
        override_row("C", FactorKind::Psi1, "nothing", 0.4, "x"),
        override_row("E", FactorKind::Psi2, "Q-snow", 0.1, "first"),
        override_row("F", FactorKind::Psi2, "Q-snow", 0.3, "second"),
    ];
    let verdicts = factor_overrides::verdicts(&doc);
    use factor_overrides::Verdict::*;
    assert_eq!(verdicts, vec![InvalidValue, MissingJustification, UnknownTarget, Superseded, Applied]);
    assert_eq!(factor_overrides::action_override(&doc, "Q-snow").psi[2], Some(0.3));
    assert!(factor_overrides::action_override(&doc, "Q-wind").is_empty());
    let report = evaluate(&doc);
    assert_eq!(report.checks.iter().filter(|c| c.id.starts_with("en1990.override.") && c.status == CheckStatus::Fail).count(), 3);
    assert!(report.checks.iter().filter(|c| c.id.starts_with("en1990.override.") && c.status == CheckStatus::Fail).all(|c| !c.remedies.is_empty()));
}

#[test]
fn the_xi_and_k_fi_overrides_reach_the_context() {
    use semio_s_plugin_norm_compliance::AnnexChoice::En;
    let mut doc = En1990Snapshot::example(semio_s_plugin_norm_compliance::AnnexChoice::De);
    doc.annex = En;
    doc.factor_overrides = vec![override_row("X", FactorKind::Xi, "", 0.8, "client brief"), override_row("K", FactorKind::KFi, "", 1.0, "client brief")];
    let ctx = context_for(&doc, FactorSet::StrB).expect("context");
    assert_eq!(ctx.xi, Some(0.8));
    assert!(!ctx.k_fi_overridden, "K_FI is not overridable in the registry default");
    assert_eq!(factor_overrides::verdicts(&doc), vec![factor_overrides::Verdict::Applied, factor_overrides::Verdict::NotAllowed]);
}

#[test]
fn material_geometry_and_analysis_rows_follow_e90_10_to_e90_12() {
    let mut doc = En1990Snapshot::example(semio_s_plugin_norm_compliance::AnnexChoice::De);
    let member = &mut doc.members[0];
    member.material_strength_k = 355.0e6;
    member.material_partial_factor = 1.1;
    member.material_conversion_factor = 0.9;
    member.material_design_strength = 300.0e6;
    member.nominal_dimension = 0.3;
    member.dimension_tolerance = 0.005;
    member.design_dimension = 0.302;
    member.member_alpha_cr = 7.0;
    let report = evaluate(&doc);
    let xd = 0.9 * 355.0e6 / 1.1;
    assert!((utilization_of(&report, "en1990.e10.material.beam-B1") - 300.0e6 / xd).abs() < 1e-9);
    assert_eq!(status_of(&report, "en1990.e10.material.beam-B1"), CheckStatus::Fail);
    assert!(!report.checks.iter().find(|c| c.id == "en1990.e10.material.beam-B1").unwrap().remedies.is_empty());
    assert_eq!(status_of(&report, "en1990.e11.geometry.beam-B1"), CheckStatus::Fail, "0.002 m is less than the tolerance 0.005 m");
    assert_eq!(status_of(&report, "en1990.e12.analysis.beam-B1"), CheckStatus::Fail, "first order needs alpha_cr >= 10 even with elastic analysis");
    let member = &mut doc.members[0];
    member.material_design_strength = 280.0e6;
    member.design_dimension = 0.306;
    member.second_order_analysis = 1.0;
    let ok = evaluate(&doc);
    assert_eq!(status_of(&ok, "en1990.e10.material.beam-B1"), CheckStatus::Pass);
    assert_eq!(status_of(&ok, "en1990.e11.geometry.beam-B1"), CheckStatus::UnverifiedBasis, "the document does not say which side is unfavourable");
    assert_eq!(status_of(&ok, "en1990.e12.analysis.beam-B1"), CheckStatus::Info);
}

#[test]
fn first_order_analysis_is_judged_by_the_elastic_and_the_plastic_limit() {
    let row = |alpha: f64| {
        let mut doc = En1990Snapshot::example(semio_s_plugin_norm_compliance::AnnexChoice::De);
        doc.members[0].member_alpha_cr = alpha;
        evaluate(&doc).checks.into_iter().find(|check| check.id == "en1990.e12.analysis.beam-B1").expect("analysis row")
    };
    for (alpha, status, elastic_only) in [(9.99, CheckStatus::Fail, false), (10.0, CheckStatus::UnverifiedBasis, true), (14.99, CheckStatus::UnverifiedBasis, true), (15.0, CheckStatus::UnverifiedBasis, false)] {
        let check = row(alpha);
        assert_eq!(check.status, status, "alpha_cr {alpha}");
        assert_eq!(check.explanation.en.contains("elastic analysis only"), elastic_only, "alpha_cr {alpha}: {}", check.explanation.en);
        assert_eq!(check.explanation.de.contains("nur bei elastischer Berechnung"), elastic_only, "alpha_cr {alpha}: {}", check.explanation.de);
        assert!((check.utilization - 15.0 / alpha).abs() < 1e-9, "alpha_cr {alpha}");
        assert_eq!(*check.ndps(), ["ndp.en1993.1-1.alpha-cr-first-order.elastic", "ndp.en1993.1-1.alpha-cr-first-order.plastic"]);
    }
}

#[test]
fn a_reliability_check_cites_the_target_it_reads_and_nothing_a_neighbour_left() {
    let report = evaluate(&analysed());
    for id in ["en1990.annex-c.beta", "en1990.annex-c.form.RA-1"] {
        let check = report.checks.iter().find(|check| check.id == id).unwrap_or_else(|| panic!("missing {id}"));
        assert_eq!(*check.ndps(), ["ndp.en1990.e90-28.1", "ndp.en1990.beta1.2", "ndp.en1990.beta50.2"], "{id}");
    }
    let sensitivity = report.checks.iter().find(|check| check.id == "en1990.annex-c.alpha.RA-1").expect("alpha check");
    assert!(sensitivity.ndps().iter().all(|cited| cited.starts_with("ndp.en1990.form.")), "{:?}", sensitivity.ndps());
}

#[test]
fn the_figure_6_10_limits_and_the_dynamic_flag_follow_span_and_speed() {
    use semio_s_plugin_norm_compliance::AnnexChoice::En;
    let (lower, upper) = rail_dynamics::frequency_limits(En, 10.0).expect("limits");
    assert!((lower - 8.0).abs() < 1e-12 && (upper - 94.76 * 10f64.powf(-0.748)).abs() < 1e-12);
    let (lower_long, _) = rail_dynamics::frequency_limits(En, 40.0).expect("limits");
    assert!((lower_long - 23.58 * 40f64.powf(-0.592)).abs() < 1e-12);
    assert!(rail_dynamics::frequency_limits(En, 120.0).is_none());
    use rail_dynamics::DynamicReason::*;
    assert_eq!(rail_dynamics::dynamic_need(En, 10.0, 10.0, 160.0), (false, NotRequired));
    assert_eq!(rail_dynamics::dynamic_need(En, 10.0, 6.0, 160.0), (true, BelowLowerLimit));
    assert_eq!(rail_dynamics::dynamic_need(En, 10.0, 30.0, 160.0), (true, AboveUpperLimit));
    assert_eq!(rail_dynamics::dynamic_need(En, 10.0, 10.0, 250.0), (true, FastLine));
    assert_eq!(rail_dynamics::dynamic_need(En, 150.0, 10.0, 100.0), (true, SpanOutOfRange));
}

#[test]
fn the_kernel_deck_modes_and_the_modal_superposition_show_resonance_and_damping() {
    use semio_s_plugin_norm_compliance::AnnexChoice::En;
    let modes = rail_dynamics::DeckModes::compute(20.0, 5000.0, 4.0).expect("modes");
    assert!((modes.frequencies[0] - 4.0).abs() / 4.0 < 5.0e-3, "f1 = {}", modes.frequencies[0]);
    assert!((modes.frequencies[1] - 16.0).abs() / 16.0 < 0.02 && (modes.frequencies[2] - 36.0).abs() / 36.0 < 0.03);
    let train = rail_dynamics::Train::hslm(En, 1);
    assert_eq!(train.axles().len(), 2 * (train.coaches + 1));
    let resonant = train.resonance_speeds(modes.frequencies[0], 1)[0].1;
    let on = modes.peak_acceleration(&train, resonant, 0.01);
    let off = modes.peak_acceleration(&train, resonant * 0.75, 0.01);
    assert!(on > 2.0 * off, "on {on} off {off}");
    let damped = modes.peak_acceleration(&train, resonant, 0.02);
    assert!(damped / on > 0.4 && damped / on < 0.8, "doubling the damping roughly halves the resonant response: {}", damped / on);
}

#[test]
fn a_fast_rail_bridge_reports_the_dynamic_flag_and_a_resonance_estimate_with_remedy() {
    use semio_s_artifact_norm_en1990_model::BridgeSls;
    use semio_s_plugin_norm_compliance::AnnexChoice::En;
    let mut rail = bridge_document(semio_s_artifact_norm_en1990_model::StructureKind::RailBridge, En);
    rail.members[0].span = 20.0;
    rail.bridge_sls = vec![BridgeSls { id: "BS".into(), member_id: "beam-B1".into(), deck_acceleration: 0.0, deck_acceleration_limit: 0.0, deck_twist: 0.0, deck_twist_limit: 0.0, bridge_deflection: 0.0, bridge_deflection_limit: 0.0, track_gauge: 0.0, line_speed: 250.0, ballast_depth: 0.35, deck_mass: 5000.0, natural_frequency: 4.0, end_rotation: 0.0, basic_wind_speed: 0.0, damping_ratio: 0.005 }];
    let report = evaluate(&rail);
    let flag = report.checks.iter().find(|c| c.id == "en1990.a2.rail-dynamic.beam-B1.BS").expect("flag");
    assert!(flag.explanation.en.contains("dynamic analysis required") && flag.explanation.de.contains("dynamische Berechnung erforderlich"));
    let resonance = report.checks.iter().find(|c| c.id == "en1990.a2.rail-resonance.beam-B1.BS").expect("resonance");
    assert!(resonance.utilization > 0.0 && resonance.explanation.en.contains("HSLM"));
    assert!(resonance.status != CheckStatus::Fail || !resonance.remedies.is_empty());
    for id in ["ndp.en1990.a2.rail.acc_ballast", "ndp.en1990.a2.rail.speed_margin", "ndp.en1990.a2.rail.hslm.a1.axle_load"] {
        assert!(resonance.ndps().iter().any(|cited| cited == id), "the resonance estimate rests on {id}");
    }
}

#[test]
fn the_modal_superposition_matches_the_scipy_oracle() {
    use semio_s_plugin_norm_compliance::AnnexChoice::En;
    let modes = rail_dynamics::DeckModes::compute(20.0, 5000.0, 4.0).expect("modes");
    let train = rail_dynamics::Train::hslm(En, 1);
    let resonant = 4.0 * train.coach_length;
    assert!((resonant - 72.0).abs() < 1e-12);
    for (speed, zeta, reference) in [(resonant, 0.01, 74.9358808371768), (resonant, 0.02, 49.1885636247798), (0.75 * resonant, 0.01, 3.8894305414716124)] {
        let computed = modes.peak_acceleration(&train, speed, zeta);
        assert!((computed - reference).abs() / reference < 0.06, "v {speed} zeta {zeta}: computed {computed} oracle {reference}");
    }
    let (lower, upper) = rail_dynamics::frequency_limits(En, 40.0).expect("limits");
    assert!((lower - 2.6553653626415885).abs() < 1e-9 && (upper - 6.001836751392443).abs() < 1e-9);
}

#[test]
fn every_emitted_check_family_is_traced_or_an_infrastructure_family() {
    use semio_s_plugin_norm_compliance::spec_trace::Realisation;
    let invalid = En1990Snapshot::example(semio_s_plugin_norm_compliance::AnnexChoice::De);
    let mut dangling = En1990Snapshot::example(semio_s_plugin_norm_compliance::AnnexChoice::De);
    dangling.effects.push(semio_s_artifact_norm_en1990_model::MemberEffect { member_id: "ghost".into(), action_id: "ghost".into(), influence: 1.0 });
    let fragments: Vec<&str> = semio_s_artifact_norm_en1990_checks::spec_trace::TABLE.items.iter().filter_map(|item| match &item.realisation { Realisation::Check(f) => Some(f.iter().copied()), _ => None }).flatten().collect();
    let infrastructure = ["en1990.input.", "en1990.integrity.", "en1990.actions.", "en1990.resistance.", "en1990.e90."];
    let untraced: Vec<String> = [En1990Snapshot::example(semio_s_plugin_norm_compliance::AnnexChoice::De), invalid, dangling, En1990Snapshot { members: Vec::new(), ..En1990Snapshot::example(semio_s_plugin_norm_compliance::AnnexChoice::De) }]
        .iter()
        .flat_map(|document| evaluate(document).checks.into_iter().map(|check| check.id))
        .filter(|id| !fragments.iter().any(|f| id.contains(f)) && !infrastructure.iter().any(|p| id.starts_with(p)))
        .collect();
    assert!(untraced.is_empty(), "check families without a spec-trace row: {untraced:?}");
}

#[semio_framework_async_macros::async_test]
async fn the_reliability_class_is_an_enum_and_k_fi_follows_it_from_the_registry() {
    use semio_s_artifact_norm_en1990_model::ReliabilityClass;
    let applied = |class: ReliabilityClass| {
        let report = evaluate(&En1990Snapshot { reliability_class: class, ..En1990Snapshot::example(semio_s_plugin_norm_compliance::AnnexChoice::De) });
        report.checks.iter().find(|c| c.id == "en1990.annex-b.kfi-applied").expect("kfi applied").computed.value
    };
    for (class, k_fi) in [(ReliabilityClass::RC1, 1.0), (ReliabilityClass::RC2, 1.0), (ReliabilityClass::RC3, 1.1)] {
        assert_eq!(ReliabilityClass::from_number(class.number()), Some(class));
        assert!((k_fi_for_rc(AnnexChoice::De, class.number()).expect("registry row") - k_fi).abs() < 1e-12, "K_FI of {class:?} under NA-DE");
        assert!((applied(class) / applied(ReliabilityClass::RC2) - k_fi).abs() < 1e-9, "the applied gamma scales with K_FI of {class:?}");
    }
    assert!((k_fi_for_rc(AnnexChoice::En, 1).expect("registry row") - 0.9).abs() < 1e-12, "Table B3 without an annex");
    assert_eq!(ReliabilityClass::from_number(0), None);
    assert!(evaluate(&En1990Snapshot::example(semio_s_plugin_norm_compliance::AnnexChoice::De)).checks.iter().all(|c| c.id != "en1990.annex-b.kfi"), "no declared K_FI is stored or checked any more");
}

#[semio_framework_async_macros::async_test]
async fn the_traffic_group_table_drives_exclusive_groups_rows_and_group_combinations() {
    use semio_s_artifact_norm_en1990_model::{LoadGroup, TrafficGroup};
    use semio_s_plugin_norm_compliance::AnnexChoice::En;
    let mut doc = bridge_document(semio_s_artifact_norm_en1990_model::StructureKind::RoadBridge, En);
    doc.traffic_groups = vec![
        TrafficGroup { id: "TG-ts".into(), group: LoadGroup::GR1A, variable_id: "TS".into() },
        TrafficGroup { id: "TG-sa".into(), group: LoadGroup::GR1B, variable_id: "SA".into() },
    ];
    let report = evaluate(&doc);
    assert_eq!(status_of(&report, "en1990.a2.traffic-groups"), CheckStatus::Pass, "the table replaces the free group text");
    let row = report.checks.iter().find(|c| c.id == "en1990.a2.traffic-group.TG-ts").expect("row check");
    assert_eq!(row.status, CheckStatus::UnverifiedBasis, "every registry coefficient is unverified");
    assert_eq!(row.utilization, 0.0, "a coefficient is no utilisation");
    let total = |id: &str| report.checks.iter().find(|c| c.id == id).unwrap_or_else(|| panic!("missing {id}")).computed.value;
    let (a, b) = (total("en1990.a2.traffic-group-combination.gr1a.beam-B1"), total("en1990.a2.traffic-group-combination.gr1b.beam-B1"));
    assert!((a - b - 1.35 * (60_000.0 - 50_000.0)).abs() < 1e-6, "hand value: the groups differ by gamma_Q (Q_TS - Q_SA), got {a} and {b}");
    assert!(report.checks.iter().find(|c| c.id == "en1990.a2.traffic-group-governing.beam-B1").expect("governing").explanation.en.starts_with("gr1a"));
    doc.traffic_groups[1].group = LoadGroup::GR1A;
    let mixed = evaluate(&doc);
    assert_eq!(status_of(&mixed, "en1990.a2.traffic-group.TG-sa"), CheckStatus::Warning, "single axle belongs to gr1b by its category");
    assert_eq!(status_of(&mixed, "en1990.a2.traffic-groups"), CheckStatus::Warning);
    doc.traffic_groups[1].variable_id = "missing".into();
    assert_eq!(status_of(&evaluate(&doc), "en1990.a2.traffic-group.TG-sa"), CheckStatus::Fail, "a dangling component fails with the variable ids as remedy");
}

#[semio_framework_async_macros::async_test]
async fn the_unset_accompanying_lm1_cells_of_gr2_and_gr5_report_an_awaiting_value_visibly() {
    use semio_s_artifact_norm_en1990_model::{LoadGroup, TrafficGroup};
    use semio_s_plugin_norm_compliance::AnnexChoice::En;
    assert!(semio_s_artifact_norm_en1990_checks::ndp_awaits_value(En, "ndp.en1990.a2.group.gr2.road_traffic") && semio_s_artifact_norm_en1990_checks::ndp_awaits_value(En, "ndp.en1990.a2.group.gr5.road_traffic"));
    assert!(!semio_s_artifact_norm_en1990_checks::ndp_awaits_value(En, "ndp.en1990.a2.group.gr1a.road_traffic") && !semio_s_artifact_norm_en1990_checks::ndp_awaits_value(En, "ndp.en1990.a2.group.gr9.road_traffic"), "a filled cell and an unknown id are not awaiting");
    assert_eq!(semio_s_plugin_norm_compliance::ndp_number_opt("ndp.en1990.a2.group.gr2.road_traffic", En), None, "an Unset row is no number");
    for group in [LoadGroup::GR2, LoadGroup::GR5] {
        let mut doc = bridge_document(semio_s_artifact_norm_en1990_model::StructureKind::RoadBridge, En);
        doc.traffic_groups = vec![TrafficGroup { id: "TG-lm1".into(), group, variable_id: "TS".into() }];
        let row = evaluate(&doc).checks.into_iter().find(|c| c.id == "en1990.a2.traffic-group.TG-lm1").expect("row check");
        assert_eq!(row.status, CheckStatus::UnverifiedBasis, "{group:?}: the missing cell is a visible unverified basis, never a silent skip");
        assert!(row.explanation.en.starts_with("Awaiting value") && row.explanation.de.starts_with("Wert ausstehend"), "{group:?}: {:?}", row.explanation);
        assert!(row.ndps().iter().any(|id| id.ends_with(&format!("{}.road_traffic", group.as_str()))));
    }
}

fn unassessable_ids(doc: &En1990Snapshot) -> Vec<String> {
    evaluate(doc).checks.iter().filter(|c| c.id.ends_with(".unassessable")).map(|c| c.id.clone()).collect()
}

#[semio_framework_async_macros::async_test]
async fn only_a_member_without_a_wired_effect_is_unassessable() {
    let doc = En1990Snapshot::example(semio_s_plugin_norm_compliance::AnnexChoice::De);
    assert!(unassessable_ids(&doc).is_empty(), "every member of the example is wired");
    let mut lonely = doc.clone();
    let mut extra = lonely.members[0].clone();
    extra.id = "lonely".into();
    lonely.members.push(extra);
    assert_eq!(unassessable_ids(&lonely), ["en1990.integrity.member.lonely.unassessable"], "a member no effect names is unassessable, the others are not");
    let mut unwired = doc.clone();
    let id = unwired.members[0].id.clone();
    for effect in unwired.effects.iter_mut().filter(|effect| effect.member_id == id) {
        effect.action_id = format!("{}-x", effect.action_id);
    }
    assert_eq!(unassessable_ids(&unwired), [format!("en1990.integrity.member.{id}.unassessable")], "effects that name an unknown action wire nothing");
}

/// 🧵️ The example with a thousand more members, each wired like its first one.
fn thousand_wired_members() -> En1990Snapshot {
    let mut doc = En1990Snapshot::example(semio_s_plugin_norm_compliance::AnnexChoice::De);
    let template = doc.members[0].clone();
    let wiring: Vec<MemberEffect> = doc.effects.iter().filter(|effect| effect.member_id == template.id).cloned().collect();
    for index in 0..1000 {
        let mut member = template.clone();
        member.id = format!("scaled-{index}");
        doc.effects.extend(wiring.iter().map(|effect| MemberEffect { member_id: member.id.clone(), ..effect.clone() }));
        doc.members.push(member);
    }
    doc
}

#[semio_framework_async_macros::async_test]
async fn a_row_unit_of_a_thousand_wired_members_reports_its_own_member_alone() {
    let doc = thousand_wired_members();
    let first = doc.members.len() - 1000;
    for index in [0, 499, 999] {
        let report = evaluate_scoped(&doc, semio_s_plugin_norm_compliance::incremental_evaluation::Scope::Row("members", first + index));
        let named: Vec<String> = report.checks.iter().filter_map(|check| check.id.split_once("scaled-")).map(|(_, rest)| rest.chars().take_while(char::is_ascii_digit).collect()).collect();
        assert!(!named.is_empty() && named.iter().all(|id| *id == index.to_string()), "row {index} reports {named:?}");
        assert!(report.checks.iter().all(|check| !check.id.ends_with(".unassessable")), "row {index} is wired");
    }
}

#[semio_framework_async_macros::async_test]
async fn a_row_takes_the_verdict_of_the_shared_gate_and_computes_none_of_its_own() {
    use semio_s_plugin_norm_compliance::incremental_evaluation::{Gate, Scope};
    let doc = En1990Snapshot::example(semio_s_plugin_norm_compliance::AnnexChoice::De);
    let id = doc.members[0].id.clone();
    let mut invalid = doc.clone();
    invalid.consequence_class = 9;
    let mut unwired = doc.clone();
    for effect in unwired.effects.iter_mut().filter(|effect| effect.member_id == id) {
        effect.action_id = format!("{}-x", effect.action_id);
    }
    let row = |source: &En1990Snapshot| {
        let gate = Gate::new();
        gate.get(|| RowGate::of(source));
        evaluate_gated(&doc, Scope::Row("members", 0), &gate).checks
    };
    assert!(row(&doc).len() > 1, "the gate of the document itself admits the row");
    assert!(row(&invalid).is_empty(), "a refusing gate refuses the row although the document is valid");
    assert!(row(&unwired).iter().any(|check| check.id == format!("en1990.integrity.member.{id}.unassessable")), "the wiring verdict comes from the gate too");
}

#[semio_framework_async_macros::async_test]
#[cfg_attr(debug_assertions, ignore = "latency gate: the 400 ms commit budget of a member row holds for a release build; run it there by name")]
async fn a_member_row_unit_of_a_thousand_wired_members_stays_within_the_commit_budget() {
    let doc = thousand_wired_members();
    let first = doc.members.len() - 1000;
    let mut times: Vec<f64> = (0..9)
        .map(|round| {
            let started = std::time::Instant::now();
            let report = evaluate_scoped(&doc, semio_s_plugin_norm_compliance::incremental_evaluation::Scope::Row("members", first + round * 100));
            assert!(!report.checks.is_empty());
            started.elapsed().as_secs_f64() * 1000.0
        })
        .collect();
    times.sort_by(f64::total_cmp);
    let (p50, p95, budget) = (times[4], times[8], 400.0);
    eprintln!("[latency] en1990-member-row-unit-1000-members/commit p50_ms={p50:.1} p95_ms={p95:.1} budget_ms={budget:.1}");
    assert!(p95 <= budget, "a member row unit took {p95:.1} ms against {budget:.1} ms");
}

#[semio_framework_async_macros::async_test]
async fn a_shared_row_gate_answers_every_row_like_a_gate_computed_per_row() {
    use semio_s_plugin_norm_compliance::incremental_evaluation::{Gate, Scope};
    let example = En1990Snapshot::example(semio_s_plugin_norm_compliance::AnnexChoice::De);
    let mut invalid = example.clone();
    invalid.consequence_class = 9;
    let mut unwired = example.clone();
    let id = unwired.members[0].id.clone();
    for effect in unwired.effects.iter_mut().filter(|effect| effect.member_id == id) {
        effect.action_id = format!("{}-x", effect.action_id);
    }
    let mut empty = example.clone();
    empty.members.clear();
    for doc in [example, invalid, unwired, empty] {
        let gate = Gate::new();
        let rows = [("members", doc.members.len()), ("reliabilityAnalyses", doc.reliability_analyses.len()), ("testSeries", doc.test_series.len()), ("cases", doc.cases.len())];
        for (tag, count) in rows {
            for index in 0..count {
                assert_eq!(evaluate_gated(&doc, Scope::Row(tag, index), &gate), evaluate_scoped(&doc, Scope::Row(tag, index)), "{tag}[{index}]");
            }
        }
        for scope in [Scope::All, Scope::Globals] {
            assert_eq!(evaluate_gated(&doc, scope, &gate), evaluate_scoped(&doc, scope), "{scope:?} never reads the gate of the rows");
        }
    }
}

#[semio_framework_async_macros::async_test]
async fn the_row_gate_reads_nothing_the_member_units_do_not_declare() {
    use semio_s_plugin_norm_compliance::incremental_evaluation::{audit_reads, with_every_collection, CheckUnit, CostTier, UnitId, UnitSource};
    use semio_s_plugin_norm_compliance::{CheckResult, ClauseId, LocalizedCopy, SubjectRef};
    let example = En1990Snapshot::example(semio_s_plugin_norm_compliance::AnnexChoice::De);
    let reads = En1990Units::units(&example).into_iter().find(|unit| unit.id.0.starts_with("members:")).expect("a member unit").reads;
    let marker = |id: String| CheckResult::assess(id, "EN 1990", ClauseId::new("EN 1990", "§2", "gate"), SubjectRef::whole(LocalizedCopy::new("Gate", "Tor")), LocalizedCopy::new("Gate", "Tor")).build();
    let probe = CheckUnit::new(UnitId::new("gate", "rows"), Vec::new(), reads, CostTier::T0, move |document: &En1990Snapshot| {
        let gate = RowGate::of(document);
        std::iter::once(marker(format!("gate.admitted.{}", gate.admitted()))).chain(gate.broken().iter().map(|member| marker(format!("gate.broken.{member}")))).collect()
    });
    for document in with_every_collection(vec![example]) {
        assert_eq!(audit_reads(&probe, &document), Vec::<String>::new(), "the gate of the member units depends on something their read set leaves out");
    }
}

#[semio_framework_async_macros::async_test]
#[cfg_attr(debug_assertions, ignore = "latency gate: the 100 ms cold budget of a thousand rows holds for a release build; run it there by name")]
async fn a_thousand_member_rows_share_one_gate_evaluation_within_the_cold_budget() {
    use semio_s_plugin_norm_compliance::incremental_evaluation::{Gate, Scope};
    let doc = thousand_wired_members();
    let gate = Gate::new();
    let started = std::time::Instant::now();
    for _ in 0..1000 {
        assert!(evaluate_gated(&doc, Scope::Row("reliabilityAnalyses", usize::MAX), &gate).checks.is_empty());
    }
    let total = started.elapsed().as_secs_f64() * 1000.0;
    let budget = 100.0;
    eprintln!("[latency] en1990-gate-1000-rows-1000-members/cold p50_ms={total:.1} p95_ms={total:.1} budget_ms={budget:.1}");
    assert!(total <= budget, "1000 row units took {total:.1} ms against {budget:.1} ms, the gate must be evaluated once");
}

/// 🩹 The fatigue remedies write the numeric fields of the governing bin (FS-1 carries the largest damage share), never the cycle count with a stress; applying either clears the damage sum.
#[semio_framework_async_macros::async_test]
async fn fatigue_remedies_target_the_governing_bin_and_clear_the_damage_sum() {
    use semio_s_plugin_norm_app_surface::apply_remedy_edit;
    let doc = analysed();
    let report = evaluate(&doc);
    let damage = report.checks.iter().find(|c| c.id == "en1990.fat.damage.beam-B1").expect("damage check");
    let paths: Vec<&str> = damage.remedies.iter().map(|r| r.target.path.as_str()).collect();
    assert_eq!(paths, ["fatigueSpectra[id=FS-1].detailCategory", "fatigueSpectra[id=FS-1].cycles"]);
    for index in 0..damage.remedies.len() {
        let mut tree = semio_framework_value::ToValue::to_value(&doc);
        apply_remedy_edit(&report, &damage.id, index, 0, &mut tree).expect("apply the fatigue remedy");
        let fixed: En1990Snapshot = semio_framework_value::FromValue::from_value(tree).expect("the document decodes after the remedy");
        let again = evaluate(&fixed);
        let after = again.checks.iter().find(|c| c.id == damage.id).expect("damage check after the remedy");
        assert!(after.status != CheckStatus::Fail && after.computed.value <= 1.0 + 1e-6, "remedy {index}: D = {}", after.computed.value);
    }
}

/// 🩹 The Annex D standard evaluation never writes into the text field `pairs`: its typed remedy lowers the numeric `required`, the second remedy is an advisory.
#[semio_framework_async_macros::async_test]
async fn test_standard_remedy_targets_the_numeric_required_value() {
    use semio_s_plugin_norm_app_surface::apply_remedy_edit;
    let mut doc = analysed();
    doc.test_series[0].pairs = "10:9;11:10.5;9.5:9.8;12:11".into();
    doc.test_series[0].required = 1.0e6;
    doc.test_series[0].theory_mean = 30.0;
    doc.test_series[0].theory_variation = 0.1;
    doc.test_series[0].conversion_factor = 1.0;
    let report = evaluate(&doc);
    let check = report.checks.iter().find(|c| c.id == "en1990.annex-d.TS-1.standard").expect("standard evaluation check");
    assert_eq!(check.status, CheckStatus::Fail);
    assert!(check.remedies.iter().all(|r| !r.target.path.ends_with(".pairs")), "{:?}", check.remedies.iter().map(|r| &r.target.path).collect::<Vec<_>>());
    let typed = check.remedies.iter().position(|r| r.applicable).expect("a typed remedy");
    assert!(check.remedies[typed].target.path.ends_with(".required"));
    let mut tree = semio_framework_value::ToValue::to_value(&doc);
    apply_remedy_edit(&report, &check.id, typed, 0, &mut tree).expect("apply the remedy");
    let fixed: En1990Snapshot = semio_framework_value::FromValue::from_value(tree).expect("decode");
    assert_eq!(fixed.test_series[0].pairs, doc.test_series[0].pairs);
    let again = evaluate(&fixed);
    assert_ne!(again.checks.iter().find(|c| c.id == check.id).expect("check after").status, CheckStatus::Fail);
}

/// 🩹 The spectrum solvers return the smallest category and the largest cycle count of the governing bin that give D ≤ 1, and nothing when the other bins alone exceed 1.
#[test]
fn spectrum_solvers_hold_their_bounds() {
    let bins = [(80.0e6, 2.0e6, 71.0e6), (40.0e6, 2.0e6, 71.0e6), (20.0e6, 1.0e7, 71.0e6)];
    assert_eq!(governing_spectrum_bin(&bins), Some(0));
    let category = required_detail_category(&bins, 0).expect("the category is reachable");
    let with_category = |c: f64| spectrum_damage(&[(bins[0].0, bins[0].1, c), bins[1], bins[2]]).expect("damage");
    assert!(with_category(category) <= 1.0 && with_category(category * 0.999) > 1.0, "{category}");
    let cycles = allowed_spectrum_cycles(&bins, 0).expect("the cycle count is reachable");
    let with_cycles = |n: f64| spectrum_damage(&[(bins[0].0, n, bins[0].2), bins[1], bins[2]]).expect("damage");
    assert!(with_cycles(cycles) <= 1.0 && with_cycles(cycles * 1.001) > 1.0, "{cycles}");
    let crowded = [(80.0e6, 0.86e6, 71.0e6); 3];
    assert!(spectrum_damage(&crowded).expect("damage") > 1.0);
    assert!(required_detail_category(&crowded, 0).is_none() && allowed_spectrum_cycles(&crowded, 0).is_none());
}

fn missing_input_document(name: &str) -> En1990Snapshot {
    let path = fixture_path!("../../🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🚦️check-outcome").join(name).join("🔣️.json");
    serde_json::from_str(&std::fs::read_to_string(&path).expect("fixture")).expect("document")
}

fn assert_reported(doc: &En1990Snapshot, id: &str, status: CheckStatus, fields: &[&str]) {
    let report = evaluate(doc);
    let rows: Vec<_> = report.checks.iter().filter(|check| check.id == id).collect();
    assert_eq!(rows.len(), 1, "{id} must be reported exactly once");
    assert_eq!(rows[0].status, status, "{id}");
    assert!(!rows[0].explanation.en.is_empty() && !rows[0].explanation.de.is_empty() && rows[0].explanation.en != rows[0].explanation.de, "{id} explains itself in both languages");
    let named: Vec<&str> = rows[0].remedies.iter().map(|remedy| remedy.target.path.rsplit('.').next().unwrap_or_default()).collect();
    assert_eq!(named, fields, "{id} names the missing fields");
    assert!(rows[0].remedies.iter().all(|remedy| !remedy.action.en.is_empty() && remedy.action.en != remedy.action.de), "{id} has a remedy in both languages");
}

#[test]
fn a_rail_bridge_without_a_line_speed_says_so() {
    assert_reported(&missing_input_document("bridge-sls-pass"), "en1990.a2.rail-speed.beam-B1.bri-1", CheckStatus::UnverifiedBasis, &["lineSpeed"]);
}

#[test]
fn a_required_resonance_estimate_without_its_inputs_is_reported() {
    let mut doc = missing_input_document("missing-inputs-rail");
    let id = "en1990.a2.rail-resonance.beam-B1.bri-1";
    assert_reported(&doc, id, CheckStatus::UnverifiedBasis, &["deckMass"]);
    doc.bridge_sls[0].natural_frequency = 0.0;
    doc.members[0].span = 0.0;
    assert_reported(&doc, id, CheckStatus::UnverifiedBasis, &["naturalFrequency", "deckMass", "span"]);
}

/// ⏳️ A crawling train or an absurd span would need millions of time steps: the row is open, names both entries and the seconds, and a realistic deck is still estimated.
#[test]
fn a_crossing_longer_than_the_model_covers_is_reported_without_an_estimate() {
    let id = "en1990.a2.rail-resonance.beam-B1.bri-1";
    let slow = missing_input_document("rail-crossing-too-long");
    let changed = |speed: f64, span: f64| {
        let mut doc = slow.clone();
        doc.bridge_sls[0].line_speed = speed;
        doc.members[0].span = span;
        doc
    };
    for doc in [slow.clone(), changed(1.0e-9, 20.0), changed(250.0, 1.0e12)] {
        assert_reported(&doc, id, CheckStatus::UnverifiedBasis, &["lineSpeed", "span"]);
        let check = evaluate(&doc).checks.into_iter().find(|check| check.id == id).expect("resonance");
        assert!(check.explanation.en.contains("more than 300 s") && check.explanation.de.contains("mehr als 300 s"), "{:?}", check.explanation);
    }
    let check = evaluate(&changed(250.0, 20.0)).checks.into_iter().find(|check| check.id == id).expect("resonance");
    assert!(check.utilization > 0.0 && check.explanation.en.contains("HSLM"), "{:?}", check.explanation);
}

/// 📏️ The bounds of the working life are ordered in every category, so that a life outside them is moved to the nearer one.
#[test]
fn the_working_life_range_of_every_category_is_ordered() {
    let mut doc = En1990Snapshot::example(semio_s_plugin_norm_compliance::AnnexChoice::De);
    for (category, low, high) in [(1, 10.0, 10.0), (2, 10.0, 30.0), (3, 15.0, 30.0), (4, 50.0, 50.0), (5, 100.0, 100.0)] {
        for (years, nearest) in [(1.0e-6, low), (1.0e12, high)] {
            (doc.design_working_life_category, doc.design_working_life_years) = (category, years);
            let check = evaluate(&doc).checks.into_iter().find(|check| check.id == "en1990.table-2.1.design-working-life").expect("working life");
            assert_eq!(check.remedies[0].required.value, nearest, "category {category}, {years} years");
        }
        doc.design_working_life_years = -1.0e12;
        assert_reported(&doc, "en1990.table-2.1.design-working-life", CheckStatus::Fail, &["designWorkingLifeYears"]);
    }
}

#[test]
fn rail_values_without_a_gauge_or_with_zero_are_reported() {
    let doc = missing_input_document("missing-inputs-rail");
    assert_reported(&doc, "en1990.a2.rail-twist.beam-B1.bri-1", CheckStatus::UnverifiedBasis, &["trackGauge"]);
    for (key, field) in [("acceleration", "deckAcceleration"), ("end-rotation", "endRotation")] {
        assert_reported(&doc, &format!("en1990.a2.rail-{key}.beam-B1.bri-1"), CheckStatus::UnverifiedBasis, &[field]);
    }
}

#[test]
fn a_bridge_deflection_without_a_limit_is_reported() {
    assert_reported(&missing_input_document("missing-inputs-rail"), "en1990.a2.deflection.beam-B1.bri-1", CheckStatus::UnverifiedBasis, &["bridgeDeflectionLimit"]);
}

#[test]
fn a_declared_design_strength_without_its_basis_fails() {
    let mut doc = missing_input_document("missing-inputs-building");
    let id = "en1990.e10.material.beam-B1";
    assert_reported(&doc, id, CheckStatus::Fail, &["materialPartialFactor"]);
    doc.members[0].material_strength_k = 0.0;
    assert_reported(&doc, id, CheckStatus::Fail, &["materialStrengthK", "materialPartialFactor"]);
    doc.members[0].material_design_strength = 0.0;
    assert_reported(&doc, id, CheckStatus::NotApplicable, &[]);
    doc.members[0].material_strength_k = 355.0e6;
    assert_reported(&doc, id, CheckStatus::UnverifiedBasis, &["materialPartialFactor"]);
}

#[test]
fn a_design_dimension_without_a_nominal_one_fails() {
    let mut doc = missing_input_document("missing-inputs-building");
    assert_reported(&doc, "en1990.e11.geometry.beam-B1", CheckStatus::Fail, &["nominalDimension"]);
    doc.members[0].nominal_dimension = 0.3;
    doc.members[0].dimension_tolerance = 0.0;
    assert_reported(&doc, "en1990.e11.geometry.beam-B1", CheckStatus::UnverifiedBasis, &["dimensionTolerance"]);
    doc.members[0].nominal_dimension = 0.0;
    doc.members[0].design_dimension = 0.0;
    assert_reported(&doc, "en1990.e11.geometry.beam-B1", CheckStatus::NotApplicable, &[]);
}

#[test]
fn a_drift_without_its_height_fails_and_a_height_without_drift_stays_open() {
    let mut doc = missing_input_document("missing-inputs-building");
    assert_reported(&doc, "en1990.a14.frame-drift.beam-B1", CheckStatus::Fail, &["frameHeight"]);
    assert_reported(&doc, "en1990.a14.storey-drift.beam-B1", CheckStatus::UnverifiedBasis, &["storeyDrift"]);
    doc.members[0].storey_height = 0.0;
    assert_reported(&doc, "en1990.a14.storey-drift.beam-B1", CheckStatus::NotApplicable, &[]);
}

#[test]
fn a_deflection_without_a_span_fails() {
    let doc = missing_input_document("missing-inputs-building");
    assert_reported(&doc, "en1990.a14.deflection.beam-B1", CheckStatus::Fail, &["span"]);
    assert_reported(&doc, "en1990.a14.deflection-w3.beam-B1", CheckStatus::UnverifiedBasis, &["span"]);
}

#[test]
fn a_second_action_without_scatter_fails() {
    let doc = missing_input_document("missing-inputs-building");
    assert_reported(&doc, &format!("en1990.annex-c.form.{}", doc.reliability_analyses[0].id), CheckStatus::Fail, &["secondActionSd"]);
}

#[test]
fn a_second_order_analysis_without_alpha_cr_stays_open_and_neither_is_not_applicable() {
    let mut doc = missing_input_document("missing-inputs-building");
    assert_reported(&doc, "en1990.e12.analysis.beam-B1", CheckStatus::UnverifiedBasis, &["memberAlphaCr"]);
    doc.members[0].second_order_analysis = 0.0;
    assert_reported(&doc, "en1990.e12.analysis.beam-B1", CheckStatus::NotApplicable, &[]);
}

#[test]
fn an_action_that_reaches_the_member_with_the_magnitude_zero_is_named() {
    let mut doc = missing_input_document("missing-inputs-building");
    assert_reported(&doc, "en1990.actions.zero.beam-B1", CheckStatus::UnverifiedBasis, &["qk"]);
    doc.effects.iter_mut().for_each(|effect| effect.influence = 0.0);
    assert!(evaluate(&doc).checks.iter().all(|check| check.id != "en1990.actions.zero.beam-B1"), "an influence of 0 states that the action does not reach the member");
}

#[test]
fn a_test_series_without_a_required_value_stays_open_and_shows_the_design_value() {
    let doc = missing_input_document("missing-inputs-building");
    let id = format!("en1990.annex-d.{}", doc.test_series[0].id);
    assert_reported(&doc, &id, CheckStatus::UnverifiedBasis, &["required"]);
    assert!(evaluate(&doc).checks.iter().find(|check| check.id == id).expect("series").explanation.en.contains("X_d ="));
}

#[test]
fn a_footbridge_without_an_acceleration_stays_open() {
    let mut doc = missing_input_document("bridge-sls-pass");
    doc.structure_kind = StructureKind::Footbridge;
    doc.bridge_sls[0].deck_acceleration = 0.0;
    doc.bridge_sls[0].deck_acceleration_limit = 0.0;
    assert_reported(&doc, "en1990.a2.acceleration.beam-B1.bri-1", CheckStatus::UnverifiedBasis, &["deckAcceleration", "deckAccelerationLimit"]);
}

#[test]
fn a_repeated_effect_or_deck_row_fails() {
    let mut doc = missing_input_document("repeated-rows");
    let effect = format!("en1990.integrity.effects.{}.repeated", doc.effects.len() - 1);
    assert_reported(&doc, &effect, CheckStatus::Fail, &["actionId"]);
    assert_reported(&doc, "en1990.integrity.bridgeSls.bri-2.repeated", CheckStatus::Fail, &["memberId"]);
    doc.structure_kind = StructureKind::Building;
    assert!(evaluate(&doc).checks.iter().all(|check| check.id != "en1990.integrity.bridgeSls.bri-2.repeated"), "a building does not read bridge rows");
}

/// ➖️ The size of a movement or an effect decides, not its direction: a negative entry has the verdict and the utilisation of the positive one.
#[test]
fn a_negative_entry_fails_a_design_case_like_a_positive_one() {
    let rows = |id: &str, case: &Case| evaluate_case(id, case).into_iter().filter(|check| check.limit.value > 0.0 && check.utilization > 0.0).map(|check| (check.id, check.status, check.utilization)).collect::<Vec<_>>();
    for (id, fixed, signed) in [
        ("E90.10", &[("x_k", 355.0), ("eta", 1.0), ("gamma_m", 1.0)][..], &[("e_d", 400.0)][..]),
        ("E90.20", &[("gamma_f", 1.35), ("gamma_sd", 1.0), ("gamma_m", 1.1), ("gamma_rd", 1.0), ("x_k", 355.0), ("eta", 1.0), ("a_d", 1.0)][..], &[("f_rep", 300.0)][..]),
        ("E90.24", &[("span", 6.0), ("cantilever", 0.0), ("w_c", 0.0), ("h_total", 5.0), ("h_storey", 3.0)][..], &[("w1", 10.0), ("w2", 5.0), ("w3", 25.0), ("u", 20.0), ("u_storey", 15.0)][..]),
        ("E90.27", &[("v_kmh", 160.0), ("span", 15.0), ("crowd", 0.0)][..], &[("acc_v", 0.9), ("acc_h", 0.3), ("deck_acc", 4.0), ("twist", 5.0), ("deflection", 40.0)][..]),
    ] {
        let case = |sign: f64| signed.iter().fold(fixed.iter().fold(Case::new("c", AnnexChoice::De).with_s("track", "ballasted"), |case, (key, value)| case.with_n(key, *value)), |case, (key, value)| case.with_n(key, sign * value));
        let (up, down) = (rows(id, &case(1.0)), rows(id, &case(-1.0)));
        assert_eq!(up, down, "{id}");
        assert_eq!(down.iter().filter(|row| row.1 == CheckStatus::Fail).count(), if id == "E90.24" { 4 } else { signed.len() }, "{id}: {down:?}");
    }
}

/// 🔃️ An uplift is compared with the same resistance as the effect along the main direction.
#[test]
fn an_uplift_beyond_the_resistance_fails_the_combination_cases() {
    let status = |id: &str, extra: &str, key: &str, r_d: f64| {
        let case = Case::new("c", AnnexChoice::De).with_s("structure", "building").with_s("set", "B").with_s("lead_psi", "psi1").with_n("rc", 2.0).with_s("actions", &format!("G1|G|50;W|Q|-200|wind{extra}")).with_n(key, r_d);
        evaluate_case(id, &case).into_iter().filter(|check| check.id.contains("-min.")).map(|check| check.status).collect::<Vec<_>>()
    };
    for (id, extra, key) in [("E90.16", "", "r_d"), ("E90.17", ";A1|A|-120", "r_d"), ("E90.18", ";E1|E|150", "r_d"), ("E90.19", "", "cd_char")] {
        assert_eq!(status(id, extra, key, 20.0), [CheckStatus::Fail], "{id}");
        assert!(status(id, extra, key, 1000.0).iter().all(|status| *status != CheckStatus::Fail), "{id}");
    }
}

/// 🚫️ A negative stress range, cycle number or coefficient of variation is refused: it would lower the damage or raise the design value. A bound that is not positive leaves its own row open and hides no failure.
#[test]
fn negative_scatter_and_spectrum_entries_are_refused() {
    let refused = |id: &str, case: Case| evaluate_outcomes(id, &case).err().unwrap_or_else(|| panic!("{id} accepts a negative entry"));
    let fatigue = |spectrum: &str| Case::new("c", AnnexChoice::De).with_n("delta_sigma_c", 80.0).with_n("gamma_mf", 1.0).with_n("gamma_ff", 1.0).with_s("spectrum", spectrum);
    assert_eq!(refused("E90.21", fatigue("-100:1000000")).fields, ["spectrum"]);
    assert_eq!(refused("E90.21", fatigue("100:2000000;100:-2000000")).fields, ["spectrum"]);
    assert_eq!(refused("E90.30", Case::new("c", AnnexChoice::De).with_n("n", 5.0).with_n("mean", 50.0).with_n("v", -0.1).with_n("v_known", 0.0).with_s("dist", "normal").with_n("eta_d", 1.0).with_n("gamma_m", 1.0)).fields, ["v"]);
    let deflected = Case::new("c", AnnexChoice::De).with_n("span", 6.0).with_n("cantilever", 0.0).with_n("w_c", 0.0).with_n("w1", 40.0).with_n("w2", 0.0).with_n("w3", 1.0).with_n("f1", 5.0).with_n("f_min", 0.0);
    let status = |key: &str| evaluate_case("E90.24", &deflected).into_iter().find(|check| check.id == format!("en1990.e90.24.{key}.c")).expect("row").status;
    assert_eq!((status("w-net-fin"), status("vibration")), (CheckStatus::Fail, CheckStatus::UnverifiedBasis));
}

/// 🕳️ Every catalogue case is evaluated once without each of its inputs, next to the oracle: the case asks for the input by a name its entry offers, or only the rows of that input disappear. A row that falls back to a limit of the annex names the registry row.
#[test]
fn no_design_case_hides_a_default() {
    const ANNEX_LIMITS: [&str; 8] = ["ratio_net", "ratio_w3", "f_min", "drift_ratio", "storey_ratio", "acc_v_limit", "acc_h_limit", "deflection_ratio"];
    let oracle = fixture_path!("../../🏅️standards/🔖️1/🪆️subsets/✳️any/🔮️oracles/⚖️compliance/🐍️.py");
    let fixture = fixture_path!("../../🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/📇️catalogue/🔣️.json");
    let cases: Vec<serde_json::Value> = serde_json::from_str(&std::fs::read_to_string(&fixture).expect("fixture")).expect("fixture json");
    let output = semio_s_plugin_norm_compliance::python_oracle::run_ok(&oracle, &[std::ffi::OsStr::new("without-each-input"), fixture.as_os_str()], None);
    let expected: serde_json::Value = serde_json::from_slice(&output.stdout).expect("oracle json");
    let (mut asked, mut gone) = (0usize, 0usize);
    for case in &cases {
        let (id, entry_id) = (case["id"].as_str().expect("id"), case["entry"].as_str().expect("entry"));
        let offered = catalogue::entry(entry_id).expect("entry").inputs;
        let mut full = Case::new(id, if case["annex"] == "De" { AnnexChoice::De } else { AnnexChoice::En });
        full.num.extend(case["num"].as_object().expect("num").iter().map(|(key, value)| (key.clone(), value.as_f64().expect("number"))));
        full.text.extend(case["text"].as_object().expect("text").iter().map(|(key, value)| (key.clone(), value.as_str().expect("text").to_owned())));
        let complete = evaluate_outcomes(entry_id, &full).unwrap_or_else(|reason| panic!("{entry_id} {id}: {reason}"));
        for key in full.num.keys().chain(full.text.keys()) {
            assert!(offered.contains(&key.as_str()), "{entry_id} {id}: {key} is not offered");
            let mut reduced = full.clone();
            reduced.num.remove(key);
            reduced.text.remove(key);
            let wanted = &expected[id][key];
            match evaluate_outcomes(entry_id, &reduced) {
                Err(reason) => {
                    assert!(reason.code.starts_with("input.missing"), "{entry_id} {id} without {key}: {reason}");
                    let names: std::collections::BTreeSet<&str> = reason.fields.iter().map(String::as_str).collect();
                    let oracle_names: std::collections::BTreeSet<&str> = wanted["missing"].as_array().unwrap_or_else(|| panic!("{entry_id} {id} without {key}: the oracle asks for nothing, the kernel: {reason}")).iter().map(|name| name.as_str().expect("name")).collect();
                    assert_eq!(names, oracle_names, "{entry_id} {id} without {key}");
                    assert!(names.contains(key.as_str()) && names.iter().all(|name| offered.contains(name)), "{entry_id} {id} without {key}: {reason}");
                    asked += 1;
                }
                Ok(rows) => {
                    let values = wanted["values"].as_object().unwrap_or_else(|| panic!("{entry_id} {id} without {key}: the oracle asks for {wanted}"));
                    assert_eq!(rows.iter().map(|row| row.key.as_str()).collect::<std::collections::BTreeSet<_>>(), values.keys().map(String::as_str).filter(|name| !name.starts_with('_')).collect::<std::collections::BTreeSet<_>>(), "{entry_id} {id} without {key}");
                    for row in &rows {
                        let before = complete.iter().find(|before| before.key == row.key);
                        let kept = before.is_some_and(|before| (before.demand, before.capacity) == (row.demand, row.capacity) || before.mode != row.mode && [before.demand, before.capacity].contains(&row.capacity) || key == "r_d" && row.capacity < 0.0 && before.demand == 0.0);
                        assert!(kept || ANNEX_LIMITS.contains(&key.as_str()) && row.steps.contains("ndp.en1990.") && row.steps_de.contains("ndp.en1990."), "{entry_id} {id} without {key} changes {}", row.key);
                    }
                    gone += 1;
                }
            }
        }
    }
    assert_eq!((asked, gone), (365, 65));
}

/// 🔽️ Every picker offers exactly the choices its entry accepts: the oracle names the choices the clause knows, every offered one is accepted in a stored case, and a word another picker or the document knows is refused.
#[test]
fn every_picker_offers_exactly_what_its_entry_accepts() {
    use catalogue::En1990Cases;
    use semio_s_plugin_norm_compliance::design_case::{declared, CaseCatalogue, InputKind};
    let oracle = fixture_path!("../../🏅️standards/🔖️1/🪆️subsets/✳️any/🔮️oracles/⚖️compliance/🐍️.py");
    let output = semio_s_plugin_norm_compliance::python_oracle::run_ok(&oracle, &[std::ffi::OsStr::new("choices")], None);
    let expected: std::collections::BTreeMap<String, Vec<String>> = serde_json::from_slice(&output.stdout).expect("oracle json");
    let stored: Vec<serde_json::Value> = serde_json::from_str(include_str!("../../../../🧪️tests/🧫️fixtures/📇️catalogue/🔣️.json")).expect("fixture json");
    let words: std::collections::BTreeSet<&str> = expected.values().flatten().map(String::as_str).chain(["A", "road_bridge", "footbridge", "rail_bridge", "unknown", ""]).collect();
    let mut seen = std::collections::BTreeSet::new();
    for entry in En1990Cases::entries() {
        for row in declared::<En1990Cases>(&entry).into_iter().filter(|row| row.kind == InputKind::Choice) {
            let offered: Vec<&str> = row.choices.iter().map(|choice| choice.value).collect();
            assert_eq!(offered, expected[row.key].iter().map(String::as_str).collect::<Vec<_>>(), "{} {}", entry.id, row.key);
            assert!(row.example_text.is_none_or(|example| offered.contains(&example)), "{} {}", entry.id, row.key);
            let stored = stored.iter().find(|case| case["entry"] == entry.id && case["text"].get(row.key).is_some()).unwrap_or_else(|| panic!("{}: no stored case enters {}", entry.id, row.key));
            for word in &words {
                let mut case = Case::new("picker", AnnexChoice::De);
                case.num.extend(stored["num"].as_object().expect("num").iter().map(|(key, value)| (key.clone(), value.as_f64().expect("number"))));
                case.text.extend(stored["text"].as_object().expect("text").iter().map(|(key, value)| (key.clone(), value.as_str().expect("text").to_owned())));
                let result = evaluate_outcomes(entry.id, &case.with_s(row.key, word));
                let refused = result.as_ref().is_err_and(|reason| reason.code == "input.not-offered" && reason.fields == [row.key]);
                assert_eq!(refused, !offered.contains(word), "{} {} = {word:?}: {result:?}", entry.id, row.key);
                assert!(refused || result.as_ref().map_or_else(|reason| reason.code.starts_with("input.missing"), |rows| !rows.is_empty()), "{} {} = {word:?}: {result:?}", entry.id, row.key);
            }
            seen.insert(row.key);
        }
    }
    assert_eq!(seen, expected.keys().map(String::as_str).collect::<std::collections::BTreeSet<_>>());
}

/// 🧊️ The accidental, seismic and serviceability combinations contain no K_FI, so none is cited. Their rows still rest on the unverified γ_G of the generator: even permanent actions alone stay open, and a value beyond the limit fails.
#[test]
fn the_combinations_without_k_fi_stay_open() {
    for (id, key, actions, limit_key, limit, effect) in [
        ("E90.17", "6.11b", "G|G|50;Ad|A|100", "r_d", 300.0, 150.0),
        ("E90.18", "6.12b", "G|G|50;E1|E|40", "r_d", 300.0, 90.0),
        ("E90.19", "6.16b", "G|G|50", "cd_qp", 60.0, 50.0),
    ] {
        let row = |limit: f64| {
            let case = Case::new("c", AnnexChoice::De).with_s("structure", "building").with_s("lead_psi", "psi1").with_s("actions", actions).with_n(limit_key, limit);
            evaluate_case(id, &case).into_iter().find(|check| check.id == format!("en1990.{}.{key}.c", id.to_ascii_lowercase())).expect("row")
        };
        let open = row(limit);
        assert_eq!((open.status, open.computed.value, open.limit.value), (CheckStatus::UnverifiedBasis, effect, limit), "{id}");
        assert!(open.ndps().iter().any(|id| id == "ndp.en1990.gG_sup.str.A1") && !open.ndps().iter().any(|id| id.contains(".kfi.")), "{id}: {:?}", open.ndps());
        assert_eq!(row(effect - 1.0).status, CheckStatus::Fail, "{id}");
    }
}

#[test]
fn a_catalogue_case_names_the_input_it_lacks() {
    let lacks = |id: &str, case: Case, key: &str| evaluate_outcomes(id, &case).err().expect("incomplete case").fields.iter().any(|field| field == key);
    let bridge = || Case::new("E90.27", AnnexChoice::En);
    assert!(lacks("E90.27", bridge().with_n("twist", 1.0), "v_kmh"));
    assert!(lacks("E90.27", bridge().with_n("deflection", 1.0), "span"));
    let building = || Case::new("E90.24", AnnexChoice::En).with_n("span", 6.0);
    assert!(lacks("E90.24", building().with_n("u", 1.0), "h_total"));
    assert!(lacks("E90.24", building().with_n("u_storey", 1.0), "h_storey"));
}

#[test]
fn an_entered_zero_beside_a_limit_stays_open_and_is_named_in_both_languages() {
    let mut doc = missing_input_document("bridge-sls-pass");
    doc.bridge_sls[0].bridge_deflection = 0.0;
    doc.bridge_sls[0].bridge_deflection_limit = 0.05;
    let member = &mut doc.members[0];
    (member.span, member.deflection_limit_ratio_w3, member.deflection_w3) = (10.0, 300.0, 0.0);
    let report = evaluate(&doc);
    for (id, field) in [("en1990.a2.deflection.beam-B1.bri-1", "bridgeDeflection"), ("en1990.a14.deflection-w3.beam-B1", "deflectionW3")] {
        let check = report.checks.iter().find(|check| check.id == id).expect(id);
        assert_eq!(check.status, CheckStatus::UnverifiedBasis, "{id}");
        assert!(check.explanation.en.contains(&format!("missing or 0 for “{}”.", field_names::field_name(field).en)) && check.explanation.de.contains(&format!("oder ist 0 für „{}“.", field_names::field_name(field).de)), "{id}: {:?}", check.explanation);
    }
}

#[test]
fn a_deflection_or_frequency_without_its_limit_is_unverified_and_names_the_limit_field() {
    let mut doc = missing_input_document("bridge-sls-pass");
    let member = &mut doc.members[0];
    (member.deflection_limit_ratio, member.deflection_limit_ratio_w3, member.deflection_w3) = (0.0, 0.0, 0.005);
    (member.vibration_frequency, member.vibration_frequency_min) = (5.5, 0.0);
    let report = evaluate(&doc);
    for (key, field) in [("deflection", "deflectionLimitRatio"), ("deflection-w3", "deflectionLimitRatioW3"), ("vibration", "vibrationFrequencyMin")] {
        let id = format!("en1990.a14.{key}.beam-B1");
        let check = report.checks.iter().find(|check| check.id == id).expect(&id);
        assert_eq!(check.status, CheckStatus::UnverifiedBasis, "{id}");
        assert!(format!("{:?}", check.remedies).contains(field), "{id}: {:?}", check.remedies);
    }
}

/// 📏️ The documents that together hold a row of every definition with a bounded number.
fn bounded_documents() -> Vec<En1990Snapshot> {
    vec![missing_input_document("missing-inputs-building"), missing_input_document("bridge-sls-pass"), serde_json::from_str(include_str!("../../../../🧪️tests/🧫️fixtures/🚄️rail-and-overrides/override-psi0-de/🔣️.json")).expect("document")]
}

/// 📏️ The bounds the report enforces are the lower bounds of the snapshot schema. The fixed count keeps two empty lists from agreeing.
#[test]
fn the_input_bounds_are_the_lower_bounds_of_the_snapshot_schema() {
    use std::collections::BTreeSet;
    let schema: serde_json::Value = serde_json::from_str(include_str!("../../../📸️snapshot/🔣️.json")).expect("snapshot schema");
    let definitions = schema["$defs"].as_object().expect("definitions").iter().map(|(name, body)| (name.as_str(), body)).chain([("", &schema)]);
    let declared: BTreeSet<(String, String)> = definitions
        .flat_map(|(name, body)| body["properties"].as_object().into_iter().flatten().filter(|(_, rule)| rule["type"] == "number" && rule["minimum"].as_f64() == Some(0.0)).map(move |(field, _)| (name.to_owned(), field.clone())))
        .collect();
    let enforced: BTreeSet<(String, String)> = bounded_documents().iter().flat_map(input_bounds::input_bounds).map(|bound| (bound.definition.to_owned(), bound.field.to_owned())).collect();
    assert_eq!(declared.len(), 54);
    assert_eq!(enforced, declared);
}

/// ✏️ The document with the bounded number at `path` set to `number`.
fn with_bounded_number(document: &En1990Snapshot, path: &str, number: f64) -> En1990Snapshot {
    let mut value = serde_json::to_value(document).expect("document");
    let (target, field) = match path.rsplit_once("].") {
        Some((row, field)) => {
            let (table, id) = row.split_once("[id=").expect("row path");
            (value[table].as_array_mut().expect("table").iter_mut().find(|row| row["id"] == id).expect("row"), field)
        }
        None => (&mut value, path),
    };
    target[field] = number.into();
    serde_json::from_value(value).expect("changed document")
}

#[test]
fn every_bounded_number_below_zero_fails_under_the_label_of_its_field() {
    for document in bounded_documents() {
        for bound in input_bounds::input_bounds(&document) {
            let name = field_names::field_name(bound.field);
            let report = evaluate(&with_bounded_number(&document, &bound.path, -1.0));
            let check = report.checks.iter().find(|check| check.id == bound.id).unwrap_or_else(|| panic!("{} is missing", bound.id));
            assert_eq!(check.status, CheckStatus::Fail, "{}", bound.id);
            assert!(check.explanation.en.contains(&name.en) && check.explanation.de.contains(&name.de), "{}: {:?}", bound.id, check.explanation);
        }
    }
}

/// 🔁️ A bounded number edited below zero and corrected again, for every bounded number: the retained evaluation shows and withdraws the failure like a full evaluation does.
#[test]
fn an_edit_of_a_bounded_number_updates_its_failure_in_the_retained_evaluation() {
    use semio_s_plugin_norm_compliance::incremental_evaluation::{owned, CancelToken, ChangedSet, SharedEvaluation};
    for document in bounded_documents() {
        let shared = SharedEvaluation::<En1990Units>::new(document.clone());
        let full = |document: &En1990Snapshot| owned::<En1990Units>(document, evaluate(document));
        assert_eq!(*shared.report_for(&document, &CancelToken::never()), full(&document));
        for bound in input_bounds::input_bounds(&document) {
            let edited = with_bounded_number(&document, &bound.path, -1.0);
            let report = shared.commit(edited.clone(), &ChangedSet::all(), &[], &CancelToken::never());
            assert!(report.checks.iter().any(|check| check.id == bound.id && check.status == CheckStatus::Fail), "{} is missing", bound.id);
            assert_eq!(*report, full(&edited), "{}", bound.id);
            let corrected = with_bounded_number(&document, &bound.path, 1.0);
            let report = shared.commit(corrected.clone(), &ChangedSet::all(), &[], &CancelToken::never());
            assert!(report.checks.iter().all(|check| check.id != bound.id), "{} stays", bound.id);
            assert_eq!(*report, full(&corrected), "{}", bound.id);
        }
    }
}

#[test]
fn a_lenient_entered_deflection_limit_hides_no_failure_of_a_rail_deck() {
    let id = "en1990.a2.deflection.beam-B1.bri-1";
    let row = |doc: &En1990Snapshot| evaluate(doc).checks.into_iter().find(|check| check.id == id).expect("deflection");
    let lenient = missing_input_document("bridge-sls-declared-limit-fail");
    let check = row(&lenient);
    assert_eq!(check.status, CheckStatus::Fail);
    assert!((check.utilization - 1.6).abs() < 1e-9 && check.explanation.en.contains("L/600 = 10.0 mm") && check.explanation.de.contains("L/600 = 10,0 mm"), "{:?}", check.explanation);
    let mut strict = lenient.clone();
    strict.bridge_sls[0].bridge_deflection_limit = 0.008;
    assert!((row(&strict).utilization - 2.0).abs() < 1e-9, "a stricter entry governs");
    let mut road = lenient;
    road.structure_kind = StructureKind::RoadBridge;
    assert!((row(&road).utilization - 0.8).abs() < 1e-9, "the span ratio is a rail rule");
}

#[test]
fn a_spectrum_bin_without_cycles_or_range_verifies_no_member() {
    let idle = missing_input_document("fatigue-spectrum-idle-fail");
    assert_reported(&idle, "en1990.fat.damage.beam-B1", CheckStatus::UnverifiedBasis, &["cycles"]);
    let range = |doc: &En1990Snapshot| evaluate(doc).checks.into_iter().find(|check| check.id == "en1990.fat.beam-B1").expect("fatigue range").status;
    assert_eq!(range(&idle), CheckStatus::Fail);
    let mut flat = missing_input_document("effect-reversal-fail");
    assert_eq!(range(&flat), CheckStatus::UnverifiedBasis);
    flat.fatigue_spectra[0].stress_range = 0.0;
    assert_reported(&flat, "en1990.fat.damage.beam-B1", CheckStatus::UnverifiedBasis, &["stressRange"]);
    assert_eq!(range(&flat), CheckStatus::Fail);
}

/// 🚄️ A lenient entry for acceleration or twist hides no failure of a rail deck: the limit of the standard governs, a footbridge keeps its entered acceleration limit and a road deck has neither criterion.
#[test]
fn a_lenient_entered_acceleration_or_twist_limit_hides_no_failure_of_a_rail_deck() {
    let ids = ["en1990.a2.acceleration.beam-B1.bri-1", "en1990.a2.twist.beam-B1.bri-1"];
    for (name, status, wanted) in [("rail-entered-limit-lenient-fail", CheckStatus::Fail, [4.0 / 3.5, 1.2 * 1.435 / 1.5]), ("rail-entered-limit-lenient-pass", CheckStatus::UnverifiedBasis, [4.0 / 5.0, 0.8 * 1.435 / 1.5])] {
        let mut doc = missing_input_document(name);
        let report = evaluate(&doc);
        for (id, wanted) in ids.iter().zip(wanted) {
            assert_eq!(status_of(&report, id), status, "{name}: {id}");
            assert!((utilization_of(&report, id) - wanted).abs() < 1e-9, "{name}: {id}");
        }
        doc.structure_kind = StructureKind::Footbridge;
        let foot = evaluate(&doc);
        assert!((utilization_of(&foot, ids[0]) - 4.0 / 6.0).abs() < 1e-9 && foot.checks.iter().all(|check| check.id != ids[1]), "{name}: the limits of the standard are rail rules");
        doc.structure_kind = StructureKind::RoadBridge;
        assert!(evaluate(&doc).checks.iter().all(|check| !ids.contains(&check.id.as_str())), "{name}: Annex A2 has no acceleration or twist criterion for a road deck");
    }
}

/// 🧭️ The twist limit of the standard needs line speed and gauge: without them the comparison of the entered limit stays open and names both.
#[test]
fn the_twist_limit_of_the_standard_needs_speed_and_gauge() {
    let mut doc = fast_rail_document();
    (doc.bridge_sls[0].line_speed, doc.bridge_sls[0].track_gauge) = (0.0, 0.0);
    assert_reported(&doc, "en1990.a2.basis.twist.beam-B1.BS", CheckStatus::UnverifiedBasis, &["lineSpeed", "trackGauge"]);
}

/// 📜️ A met check on an unverified registry row stays open and names the row in both languages.
#[test]
fn a_met_check_on_an_unverified_row_stays_open() {
    let mut doc = analysed();
    doc.structure_kind = StructureKind::RoadBridge;
    (doc.design_working_life_category, doc.design_working_life_years) = (5, 100.0);
    let report = evaluate(&doc);
    for id in ["en1990.table-2.1.design-working-life", "en1990.a2.working-life", "en1990.annex-b.dsl", "en1990.annex-b.il", "en1990.annex-b.rc-vs-cc", "en1990.annex-d.TS-1"] {
        let check = report.checks.iter().find(|check| check.id == id).unwrap_or_else(|| panic!("missing {id}"));
        assert_eq!(check.status, CheckStatus::UnverifiedBasis, "{id}");
        assert!(!check.ndps().is_empty() && check.ndps().iter().all(|row| check.explanation.en.contains(row.as_str()) && check.explanation.de.contains(row.as_str())), "{id}: {:?}", check.explanation);
    }
}

/// 📇️ The rows of the tables the program once held as numbers.
fn table_rows() -> Vec<&'static semio_s_plugin_norm_compliance::NdpEntry> {
    let tables = ["ndp.en1990.working-life.", "ndp.en1990.a2.working-life", "ndp.en1990.annex-b.", "ndp.en1990.annex-d.", "ndp.en1990.form.alpha_dominant", "ndp.en1990.form.alpha_other"];
    semio_s_plugin_norm_compliance::NDP_TABLE.iter().filter(|entry| tables.iter().any(|table| entry.id.starts_with(table))).collect()
}

/// 🔖️ Every row of these tables is cited by the check that compares with it, and by no neighbour.
#[test]
fn every_row_of_the_coded_tables_is_cited_by_its_check() {
    use semio_s_artifact_norm_en1990_model::ReliabilityClass;
    let mut seen = std::collections::BTreeSet::new();
    let mut cites = |doc: &En1990Snapshot, id: &str, expected: &[String]| {
        let report = evaluate(doc);
        let check = report.checks.iter().find(|check| check.id == id).unwrap_or_else(|| panic!("missing {id}"));
        let own: std::collections::BTreeSet<String> = check.ndps().iter().filter(|row| table_rows().iter().any(|entry| entry.id == row.as_str())).cloned().collect();
        assert_eq!(own, expected.iter().cloned().collect(), "{id}");
        seen.extend(own);
    };
    let mut doc = analysed();
    doc.structure_kind = StructureKind::RoadBridge;
    for category in 1..=5 {
        doc.design_working_life_category = category;
        cites(&doc, "en1990.table-2.1.design-working-life", &["min", "max"].map(|side| format!("ndp.en1990.working-life.category-{category}.{side}")));
        cites(&doc, "en1990.a2.working-life", &["ndp.en1990.a2.working-life".into()]);
    }
    for (number, class) in [ReliabilityClass::RC1, ReliabilityClass::RC2, ReliabilityClass::RC3].map(|class| (class.number(), class)) {
        (doc.reliability_class, doc.consequence_class) = (class, number);
        for (id, table) in [("en1990.annex-b.dsl", "dsl"), ("en1990.annex-b.il", "il"), ("en1990.annex-b.rc-vs-cc", "rc-of-cc")] {
            cites(&doc, id, &[format!("ndp.en1990.annex-b.{table}.rc{number}")]);
        }
    }
    let columns = |table: &str, names: &[&str]| names.iter().map(|name| format!("ndp.en1990.annex-d.{table}.n-{name}")).collect::<Vec<_>>();
    let samples: [(u32, &[&str]); 12] = [(1, &["1"]), (2, &["2"]), (3, &["3"]), (4, &["4"]), (5, &["5"]), (6, &["6"]), (7, &["6", "8"]), (8, &["8"]), (10, &["10"]), (20, &["20"]), (30, &["30"]), (50, &["30", "inf"])];
    for (count, names) in samples {
        doc.test_series[0].sample_size = count;
        doc.test_series[0].variation_known = 0.1;
        cites(&doc, "en1990.annex-d.TS-1", &columns("k-n.v-known", names));
        cites(&doc, "en1990.annex-d.TS-1.direct", &columns("k-d-n.v-known", names));
        if count >= 3 {
            doc.test_series[0].variation_known = 0.0;
            cites(&doc, "en1990.annex-d.TS-1", &columns("k-n.v-unknown", names));
        } else {
            cites(&doc, "en1990.annex-d.TS-1.sample", &[]);
        }
    }
    (doc.test_series[0].pairs, doc.test_series[0].theory_mean) = ("412:400;388:380;455:430".into(), 400.0);
    cites(&doc, "en1990.annex-d.TS-1.standard", &columns("k-n.v-unknown", &["3", "inf"]));
    doc.reliability_analyses[1].action_sd = 0.1 * doc.reliability_analyses[1].resistance_sd;
    cites(&doc, "en1990.annex-c.alpha.RA-2", &["ndp.en1990.form.alpha_dominant".into(), "ndp.en1990.form.alpha_other".into()]);
    assert_eq!(seen, table_rows().iter().map(|entry| entry.id.to_string()).collect());
    assert_eq!(seen.len(), 53);
}

/// 🔖️ The catalogue entries cite the same rows; the notice on fewer than three tests compares with none and stays a warning.
#[test]
fn the_catalogue_cites_the_rows_of_the_coded_tables() {
    let case = Case::new("rows", AnnexChoice::En);
    let cites = |entry: &str, case: &Case, key: &str, row: &str| {
        let checks = evaluate_case(entry, case);
        let check = checks.iter().find(|check| check.id.contains(&format!(".{key}."))).unwrap_or_else(|| panic!("missing {entry} {key}"));
        assert!(check.ndps().iter().any(|id| id == row), "{entry} {key}: {:?}", check.ndps());
    };
    cites("E90.02", &case.clone().with_n("cc", 3.0).with_n("rc", 3.0), "rc-vs-cc", "ndp.en1990.annex-b.rc-of-cc.rc3");
    cites("E90.03", &case.clone().with_n("category", 4.0).with_n("years", 50.0), "years-max", "ndp.en1990.working-life.category-4.max");
    for (key, row) in [("dsl", "ndp.en1990.annex-b.dsl.rc2"), ("il", "ndp.en1990.annex-b.il.rc2")] {
        cites("E90.05", &case.clone().with_n("rc", 2.0).with_n("dsl", 2.0).with_n("il", 2.0), key, row);
    }
    let few = case.with_n("n", 2.0).with_n("mean", 100.0).with_n("v", 0.1).with_n("v_known", 1.0).with_n("eta_d", 1.0).with_n("gamma_m", 1.0).with_s("dist", "normal");
    cites("E90.30", &few, "k-n", "ndp.en1990.annex-d.k-n.v-known.n-2");
    cites("E90.30", &few, "k-d-n", "ndp.en1990.annex-d.k-d-n.v-known.n-2");
    let notice = evaluate_case("E90.30", &few).into_iter().find(|check| check.id.contains(".few-tests.")).expect("few tests");
    assert!(notice.status == CheckStatus::Warning && notice.ndps().is_empty(), "{:?}", notice.ndps());
}

/// 📏️ A recommendation that is not met on an unverified row is open, and its text still names the deviation, both values and the action in both languages; the utilisation and the remedy stay.
#[test]
fn an_unmet_recommendation_on_an_unverified_row_says_so() {
    let mut doc = analysed();
    doc.structure_kind = StructureKind::RoadBridge;
    (doc.design_working_life_category, doc.design_working_life_years) = (5, 60.0);
    (doc.consequence_class, doc.reliability_class) = (2, semio_s_artifact_norm_en1990_model::ReliabilityClass::RC3);
    (doc.supervision_level, doc.inspection_level) = (SupervisionLevel::Dsl1, InspectionLevel::Il1);
    let report = evaluate(&doc);
    for (id, declared, recommended, utilization) in [
        ("en1990.table-2.1.design-working-life", "60 a", "[100; 100] a", 0.6),
        ("en1990.a2.working-life", "60 a", "100 a", 0.6),
        ("en1990.annex-b.dsl", "DSL1", "DSL3", 3.0),
        ("en1990.annex-b.il", "IL1", "IL3", 3.0),
        ("en1990.annex-b.rc-vs-cc", "RC3", "RC2", 0.0),
    ] {
        let check = report.checks.iter().find(|check| check.id == id).unwrap_or_else(|| panic!("missing {id}"));
        assert_eq!(check.status, CheckStatus::UnverifiedBasis, "{id}");
        assert!((check.utilization - utilization).abs() < 1e-12, "{id}: {}", check.utilization);
        assert!(check.explanation.en.contains(&format!("The recommended value is not met: declared {declared}, recommended {recommended}.")), "{id}: {}", check.explanation.en);
        assert!(check.explanation.de.contains(&format!("Der empfohlene Wert ist nicht eingehalten: angegeben {declared}, empfohlen {recommended}.")), "{id}: {}", check.explanation.de);
        let remedy = check.remedies.first().unwrap_or_else(|| panic!("{id} has no remedy"));
        assert!(check.explanation.en.contains(&remedy.action.en) && check.explanation.de.contains(&remedy.action.de), "{id}");
    }
}

/// 🔢️ The numbers written in the body of `function`, with those in texts only if `texts`.
fn written_numbers(source: &str, function: &str, texts: bool) -> Vec<f64> {
    let start = source.find(&format!("fn {function}(")).unwrap_or_else(|| panic!("no function {function}"));
    let body = &source[start..start + source[start..].find("\n}\n").expect("end of the function")];
    let read = body.split('"').enumerate().filter(|(index, _)| texts || index % 2 == 0).map(|(_, part)| part).collect::<Vec<_>>().join(" ");
    read.split(|sign: char| !(sign.is_alphanumeric() || sign == '.' || sign == '_')).filter_map(|word| word.trim_end_matches('.').parse().ok()).collect()
}

/// 🚫️ No function that reads or compares these rows holds one of their numbers itself, neither in the code nor, for the working life, in a text.
#[test]
fn no_check_holds_a_number_of_the_coded_tables() {
    let tables = include_str!("../../⚖️checks/📜️ndp-tables/🦀️.rs");
    let maths = include_str!("../../⚖️checks/📈️reliability-math/🦀️.rs");
    let bridge = include_str!("../../🌍️working-life-and-bridge-annexes/🦀️.rs");
    let factors = include_str!("../../🧮️partial-factor-sets/🦀️.rs");
    let analyses = include_str!("../../📊️annex-analyses/🦀️.rs");
    let catalogue = include_str!("../../⚖️checks/📇️catalogue/🦀️.rs");
    let scanned: &[(&str, &str, &[&str], bool)] = &[
        (tables, "design_working_life_indicative", &["ndp.en1990.working-life."], true),
        (tables, "bridge_working_life", &["ndp.en1990.a2.working-life"], true),
        (tables, "annex_b_level", &["ndp.en1990.annex-b."], false),
        (tables, "reliability_class_of", &["ndp.en1990.annex-b."], false),
        (maths, "annex_c_alphas", &["ndp.en1990.form.alpha_dominant", "ndp.en1990.form.alpha_other"], true),
        (maths, "fractile_factor", &["ndp.en1990.annex-d."], true),
        (maths, "k_n", &["ndp.en1990.annex-d.k-n.v-known."], true),
        (maths, "k_d_n", &["ndp.en1990.annex-d.k-d-n."], true),
        (maths, "standard_evaluation", &["ndp.en1990.annex-d.k-n.v-known.", "ndp.en1990.annex-d.k-n.v-unknown.n-3", "ndp.en1990.annex-d.k-n.v-unknown.n-inf"], true),
        (maths, "test_design_value", &["ndp.en1990.annex-d."], true),
        (bridge, "push_design_working_life", &["ndp.en1990.working-life.", "ndp.en1990.a2.working-life"], true),
        (bridge, "push_annex_b_dsl_il", &["ndp.en1990.annex-b."], false),
        (factors, "push_rc_vs_cc", &["ndp.en1990.annex-b."], false),
        (analyses, "push_test_series", &["ndp.en1990.annex-d."], true),
        (analyses, "push_test_details", &["ndp.en1990.annex-d."], true),
        (analyses, "push_test_standard", &["ndp.en1990.annex-d."], true),
        (catalogue, "e90_03", &["ndp.en1990.working-life."], true),
        (catalogue, "e90_30", &["ndp.en1990.annex-d."], true),
    ];
    for (source, function, prefixes, texts) in scanned {
        let rows: Vec<_> = table_rows().into_iter().filter(|entry| prefixes.iter().any(|prefix| entry.id.starts_with(prefix))).collect();
        assert!(!rows.is_empty(), "{function}");
        let numbers = written_numbers(source, function, *texts);
        for entry in rows {
            let value = semio_s_plugin_norm_compliance::ndp_number_opt(entry.id, AnnexChoice::En).expect("a number");
            assert!(!numbers.contains(&value), "{function} holds {value} of {} itself", entry.id);
        }
    }
}

/// 🕳️ Every check that rests on a forgotten entry stays open, explains itself in both languages and names the field.
#[test]
fn forgotten_entries_leave_the_checks_open_and_name_the_field() {
    let building = [
        ("en1990.str.beam-B1.6.10a", "effects"),
        ("en1990.str.beam-B1.6.10a", "altitudeM"),
        ("en1990.geo.beam-B1.set-c", "effects"),
        ("en1990.equ.stab.beam-B1", "effects"),
        ("en1990.6.11b.beam-B1", "effects"),
        ("en1990.6.12b.beam-B1.geo", "effects"),
        ("en1990.a2.transient.beam-B1", "effects"),
        ("en1990.actions.missing.beam-B1", "effects"),
        ("en1990.sls.beam-B1.6.15b", "slsLimitFreq"),
        ("en1990.a14.deflection.beam-B1", "deflectionW1"),
        ("en1990.a14.deflection-w3.beam-B1", "deflectionW3"),
        ("en1990.table-2.1.design-working-life", "designWorkingLifeYears"),
        ("en1990.annex-c.form.rel-1", "actionMean"),
        ("en1990.annex-d.tes-1", "stdDev"),
        ("en1990.e90.24.w-net-fin.case-e90-24", "w1"),
    ];
    let rail = [
        ("en1990.actions.beam-B1", "effects"),
        ("en1990.table-2.1.design-working-life", "designWorkingLifeYears"),
        ("en1990.a2.working-life", "designWorkingLifeYears"),
        ("en1990.a2.acceleration.beam-B1.bri-1", "deckAcceleration"),
        ("en1990.a2.twist.beam-B1.bri-1", "deckTwist"),
        ("en1990.a2.deflection.beam-B1.bri-1", "bridgeDeflection"),
        ("en1990.override.ov-psi0-wind", "factorOverrides"),
    ];
    for (name, rows) in [("forgotten-entries-building", &building[..]), ("forgotten-entries-rail", &rail[..])] {
        let report = evaluate(&missing_input_document(name));
        for (id, field) in rows {
            let check = report.checks.iter().find(|check| check.id == *id).unwrap_or_else(|| panic!("{name}: {id} is missing"));
            assert_eq!(check.status, CheckStatus::UnverifiedBasis, "{name}: {id}");
            assert!(check.remedies.iter().any(|remedy| remedy.target.path.contains(field)), "{name}: {id} names {field}: {:?}", check.remedies);
            assert!(check.explanation.en != check.explanation.de && !check.explanation.de.is_empty(), "{name}: {id}");
        }
    }
}

/// ⚖️ A forgotten entry softens no failure that the entered values prove alone.
#[test]
fn a_proven_failure_stays_a_failure_beside_a_forgotten_entry() {
    let mut doc = missing_input_document("forgotten-entries-building");
    let member = &mut doc.members[0];
    (member.rd_str, member.rd_geo, member.rd_equ_stab, member.deflection_w2) = (1.0e4, 1.0e4, 0.0, 0.5);
    doc.reliability_analyses[0].resistance_mean = 1.0e4;
    doc.test_series[0].required = 100.0;
    doc.cases[0].numbers.iter_mut().find(|number| number.id == "w2").expect("w2").value = 300.0;
    let report = evaluate(&doc);
    for id in ["en1990.str.beam-B1.6.10a", "en1990.geo.beam-B1.set-c", "en1990.equ.stab.beam-B1", "en1990.6.11b.beam-B1", "en1990.sls.beam-B1.6.14b", "en1990.a14.deflection.beam-B1", "en1990.annex-c.form.rel-1", "en1990.annex-d.tes-1", "en1990.e90.24.w-net-fin.case-e90-24"] {
        assert_eq!(status_of(&report, id), CheckStatus::Fail, "{id}");
    }
}

/// 🌨️ The altitude decides the ψ factors of snow: 0 leaves the combinations with snow open, a stated altitude and an influence of 0 do not.
#[test]
fn snow_without_an_altitude_leaves_the_combinations_open() {
    let mut doc = missing_input_document("forgotten-entries-building");
    let named = |doc: &En1990Snapshot| evaluate(doc).checks.iter().any(|check| check.id == "en1990.str.beam-B1.6.10a" && check.remedies.iter().any(|remedy| remedy.target.path == "altitudeM"));
    assert!(named(&doc));
    doc.altitude_m = 120.0;
    assert!(!named(&doc));
    doc.altitude_m = 0.0;
    doc.effects.iter_mut().filter(|effect| effect.action_id == "S-roof").for_each(|effect| effect.influence = 0.0);
    assert!(!named(&doc));
}

/// 🏷️ A document named `-pass` or `-compliant` has no failing check and one named `-fail` or `-failing` has at least one.
#[test]
fn every_document_keeps_the_promise_of_its_name() {
    use semio_s_artifact_norm_en1990_examples as examples;
    let root = fixture_path!("../../🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures");
    let mut documents = vec![
        ("accidental-seismic-compliant".to_string(), examples::accidental_seismic_compliant::reference_snapshot()),
        ("accidental-seismic-failing".to_string(), examples::accidental_seismic_failing::reference_snapshot()),
        ("fatigue-compliant".to_string(), examples::fatigue_compliant::reference_snapshot()),
        ("fatigue-failing".to_string(), examples::fatigue_failing::reference_snapshot()),
        ("road-bridge-compliant".to_string(), examples::road_bridge_compliant::reference_snapshot()),
        ("road-bridge-failing".to_string(), examples::road_bridge_failing::reference_snapshot()),
    ];
    for group in ["🚦️check-outcome", "🚄️rail-and-overrides"] {
        for entry in std::fs::read_dir(root.join(group)).expect("fixtures") {
            let folder = entry.expect("entry").path();
            let name = folder.file_name().expect("name").to_string_lossy().into_owned();
            if name.ends_with("-pass") || name.ends_with("-fail") {
                let text = std::fs::read_to_string(folder.join("🔣️.json")).expect("fixture");
                documents.push((name, serde_json::from_str(&text).expect("document")));
            }
        }
    }
    let mut broken = Vec::new();
    let (mut passing, mut failing) = (0, 0);
    for (name, document) in &documents {
        let fails: Vec<_> = evaluate(document).checks.into_iter().filter(|check| check.status == CheckStatus::Fail).map(|check| check.id).collect();
        let promised = name.ends_with("-fail") || name.ends_with("-failing");
        *(if promised { &mut failing } else { &mut passing }) += 1;
        if promised == fails.is_empty() {
            broken.push((name, fails));
        }
    }
    assert!(passing >= 12 && failing >= 12, "{passing} passing and {failing} failing documents");
    assert!(broken.is_empty(), "{broken:?}");
}

/// 🇩🇪️ No German text of a stored document writes a quantity with a decimal point: every number before a unit or after an equals sign has the comma, in explanations and remedies; the English text keeps the point.
#[test]
fn german_reports_write_the_decimal_comma() {
    const UNITS: [&str; 8] = ["N", "kN", "mm", "m", "MPa", "Hz", "rad", "m/s²"];
    let folder = fixture_path!("../../🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🚦️check-outcome");
    let point = |text: &str| {
        let words: Vec<&str> = text.split_whitespace().map(|word| word.trim_matches(|c: char| matches!(c, '(' | ')' | ';' | ',' | '.' | '|'))).collect();
        let number = |word: &str| word.contains('.') && word.trim_start_matches(['−', '-']).parse::<f64>().is_ok();
        words.windows(2).any(|pair| (number(pair[0]) && UNITS.contains(&pair[1])) || (matches!(pair[0], "=" | "≥" | "≤") && number(pair[1])))
    };
    let (mut found, mut english) = (Vec::new(), 0usize);
    for entry in std::fs::read_dir(&folder).expect("fixtures") {
        let path = entry.expect("fixture").path().join("🔣️.json");
        let Ok(doc) = std::fs::read_to_string(&path).map_err(drop).and_then(|text| serde_json::from_str::<En1990Snapshot>(&text).map_err(drop)) else { continue };
        for check in evaluate(&doc).checks {
            english += usize::from(point(&check.explanation.en));
            found.extend(std::iter::once(&check.explanation.de).chain(check.remedies.iter().map(|remedy| &remedy.action.de)).filter(|text| point(text)).map(|text| format!("{}: {text}", check.id)));
        }
    }
    assert!(english > 50, "only {english} English texts hold a number");
    found.sort();
    found.dedup();
    assert!(found.is_empty(), "{found:#?}");
}

/// 🛟️ The document of ordinary entries that passed on the unsafe side: a floor and a wind load in groups of their own act together, a wind that lifts verifies the equilibrium in both senses, an uplifting w3 is no relief, and a member that buckles below its design load fails by second-order theory.
#[test]
fn ordinary_entries_never_pass_on_the_unsafe_side() {
    let report = evaluate(&missing_input_document("unsafe-side-fail"));
    let row = |id: &str| report.checks.iter().find(|check| check.id == format!("en1990.{id}.beam-B1")).or_else(|| report.checks.iter().find(|check| check.id == format!("en1990.{id}"))).unwrap_or_else(|| panic!("{id}"));
    for (id, computed, limit, status) in [
        ("str.beam-B1.6.10", 1.35 * 100e3 + 1.5 * 100e3 + 1.5 * 0.7 * 100e3, 350e3, CheckStatus::Fail),
        ("equ.destab.beam-B1.min", 1.5 * 80e3 - 0.9 * 100e3, 400e3, CheckStatus::UnverifiedBasis),
        ("equ.stab.beam-B1.min", 1.5 * 80e3, 400e3 + 0.9 * 100e3, CheckStatus::UnverifiedBasis),
        ("a14.deflection", 0.04, 0.03, CheckStatus::Fail),
        ("e12.analysis", 0.8, 1.0, CheckStatus::Fail),
    ] {
        let check = row(id);
        assert_eq!(check.status, status, "{id}");
        assert!((check.computed.value - computed).abs() < 1e-6 * computed && (check.limit.value - limit).abs() < 1e-6 * limit, "{id}: {} / {}", check.computed.value, check.limit.value);
    }
    assert!(row("a14.deflection").explanation.en.contains("before the variable load governs") && row("a14.deflection").explanation.de.contains("nicht angesetzt"));
    let wind = evaluate(&missing_input_document("wind-without-traffic-fail"));
    let str_row = wind.checks.iter().find(|check| check.id == "en1990.str.beam-B1.6.10").expect("STR");
    assert!((str_row.computed.value - (1.35 * 80e3 - 20e3 + 1.5 * 1000e3)).abs() < 1e-3 && str_row.explanation.en.contains("without=traffic"), "{}", str_row.explanation.en);
}

/// 🎯️ A negative β misses every target: the row fails, also where the target is interpolated.
#[test]
fn a_negative_reliability_index_always_fails() {
    for years in [1.0, 25.0, 50.0, 100.0] {
        let mut doc = missing_input_document("annex-all-pass");
        (doc.reference_period_years, doc.beta_computed) = (years, -1.0);
        (doc.reliability_analyses[0].resistance_mean, doc.reliability_analyses[0].action_mean) = (100e3, 150e3);
        let report = evaluate(&doc);
        for id in ["en1990.annex-c.beta", "en1990.annex-c.form.rel-1"] {
            assert_eq!(status_of(&report, id), CheckStatus::Fail, "{id} at {years} years");
        }
    }
}

/// 🧾️ A test result that is met stays open and names γ_m, one that is not met fails.
#[test]
fn a_met_test_result_names_the_missing_partial_factor() {
    let mut doc = missing_input_document("annex-all-pass");
    let find = |doc: &En1990Snapshot| evaluate(doc).checks.into_iter().find(|check| check.id == "en1990.annex-d.tes-1").expect("the test row");
    let met = find(&doc);
    assert!(met.status == CheckStatus::UnverifiedBasis && met.explanation.en.contains("γ_m") && met.explanation.de.contains("γ_m"), "{}", met.explanation.en);
    doc.test_series[0].required = 1.0e3;
    assert_eq!(find(&doc).status, CheckStatus::Fail);
}

/// ➖️ No number of the showcase or of the design cases, made ten thousand times larger or smaller, cut to a tenth or turned negative, gives a row with a negative or endless utilisation: such a row would count as met.
#[test]
fn no_extreme_number_makes_a_utilisation_negative_or_endless() {
    use semio_s_plugin_norm_compliance::incremental_evaluation::UnitSource;
    fn numbers(at: &str, value: &serde_json::Value, out: &mut Vec<(String, f64)>) {
        match value {
            serde_json::Value::Object(map) => map.iter().for_each(|(key, child)| numbers(&format!("{at}/{key}"), child, out)),
            serde_json::Value::Array(items) => items.iter().enumerate().for_each(|(index, child)| numbers(&format!("{at}/{index}"), child, out)),
            serde_json::Value::Number(number) => out.push((at.to_owned(), number.as_f64().expect("a number"))),
            _ => {}
        }
    }
    let (mut tried, mut found) = (0, Vec::new());
    for text in [include_str!("../../../../🧪️tests/🧫️fixtures/🎪️showcase/🔣️.json"), include_str!("../../../../🧪️tests/🧫️fixtures/📇️catalogue/📚️demo-document/🔣️.json"), include_str!("../../../../🧪️tests/🧫️fixtures/🚦️check-outcome/unsafe-side-fail/🔣️.json")] {
        let tree: serde_json::Value = serde_json::from_str(text).expect("JSON");
        let units = En1990Units::units(&serde_json::from_value::<En1990Snapshot>(tree.clone()).expect("a document"));
        let mut leaves = Vec::new();
        numbers("", &tree, &mut leaves);
        for (at, value) in leaves {
            let path = at[1..].replace('/', ".");
            for factor in [1e4, 0.1, 1e-4, -1.0] {
                let mut changed = tree.clone();
                let leaf = changed.pointer_mut(&at).expect("the number");
                *leaf = if leaf.is_u64() { serde_json::json!((value * factor).round().max(0.0) as u64) } else { serde_json::json!(value * factor) };
                let Ok(changed) = serde_json::from_value::<En1990Snapshot>(changed) else { continue };
                tried += 1;
                let rows = units.iter().filter(|unit| unit.reads.covers(&path)).flat_map(|unit| unit.execute(&changed));
                found.extend(rows.filter(|check| !check.utilization.is_finite() || check.utilization < 0.0).map(|check| format!("{path} = {}: {} {} {:?}", value * factor, check.id, check.utilization, check.status)));
            }
        }
    }
    assert!(tried > 1000, "{tried} documents");
    assert!(found.is_empty(), "{} of {tried}:\n{}", found.len(), found.iter().take(60).cloned().collect::<Vec<_>>().join("\n"));
}

/// 🔁️ An impact entered as uplift also presses down, an upward camber is checked before the variable load comes, RC1 gives no reduction under NA-DE, and a strength without its conversion factor stays open.
#[test]
fn both_senses_camber_class_and_conversion_factor_stay_on_the_safe_side() {
    let mut doc = missing_input_document("both-senses-fail");
    let find = |doc: &En1990Snapshot, id: &str| evaluate(doc).checks.into_iter().find(|check| check.id == format!("en1990.{id}")).unwrap_or_else(|| panic!("{id}"));
    for (id, computed, limit, status) in [
        ("6.11b.beam-B1", 50e3 + 100e3 + 0.5 * 100e3, 180e3, CheckStatus::Fail),
        ("6.11b.beam-B1.min", 100e3 - 50e3, 180e3, CheckStatus::UnverifiedBasis),
        ("str.beam-B1.6.10", 1.35 * 50e3 + 1.5 * 100e3, 210e3, CheckStatus::Fail),
        ("a14.deflection.beam-B1", 0.02, 0.018, CheckStatus::Fail),
        ("e10.material.beam-B1", 14e6, 20e6, CheckStatus::UnverifiedBasis),
    ] {
        let check = find(&doc, id);
        assert_eq!(check.status, status, "{id}");
        assert!((check.computed.value - computed).abs() < 1e-6 * computed && (check.limit.value - limit).abs() < 1e-6 * limit, "{id}: {} / {}", check.computed.value, check.limit.value);
    }
    assert!(find(&doc, "annex-b.kfi-applied").explanation.en.contains("not confirmed in print"));
    assert!(find(&doc, "e10.material.beam-B1").remedies.iter().any(|remedy| remedy.target.path.ends_with(".materialConversionFactor")));
    doc.members[0].material_design_strength = 21e6;
    assert_eq!(find(&doc, "e10.material.beam-B1").status, CheckStatus::Fail, "a strength above X_k/γ_m fails with every η up to 1");
    (doc.members[0].material_design_strength, doc.members[0].material_conversion_factor) = (14e6, 1.0);
    assert_eq!(find(&doc, "e10.material.beam-B1").status, CheckStatus::Pass);
}

/// 🔎️ Every number of a JSON tree that `change` returns a value for, replaced.
fn with_numbers(tree: &mut serde_json::Value, change: &impl Fn(&serde_json::Number) -> Option<serde_json::Value>) {
    match tree {
        serde_json::Value::Number(number) => if let Some(changed) = change(number) { *tree = changed },
        serde_json::Value::Array(items) => items.iter_mut().for_each(|item| with_numbers(item, change)),
        serde_json::Value::Object(fields) => fields.values_mut().for_each(|field| with_numbers(field, change)),
        _ => {}
    }
}

/// 🔎️ Every key of a JSON tree.
fn keys_of(tree: &serde_json::Value, found: &mut std::collections::BTreeSet<String>) {
    match tree {
        serde_json::Value::Array(items) => items.iter().for_each(|item| keys_of(item, found)),
        serde_json::Value::Object(fields) => fields.iter().for_each(|(key, field)| { found.insert(key.clone()); keys_of(field, found); }),
        _ => {}
    }
}

/// 🙈️ Titles, explanations, remedies and labels call a table, a field or an input of a design case as the editor does, in both languages. Read are the stored documents as they are, with links that point nowhere, with every row twice, with every number 0 or -1, in both annexes, and every stored design case, complete and with each input missing or 0.
#[test]
fn no_text_of_a_check_names_an_internal_field() {
    use semio_s_plugin_norm_compliance::{design_case::InputSpec, CheckResult};
    let folder = fixture_path!("../../🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🚦️check-outcome");
    let mut trees: Vec<serde_json::Value> = std::fs::read_dir(&folder).expect("fixtures").map(|entry| entry.expect("entry").path().join("🔣️.json")).filter(|path| path.is_file()).map(|path| serde_json::from_str(&std::fs::read_to_string(path).expect("fixture")).expect("json")).collect();
    trees.push(serde_json::from_str(include_str!("../../../../🧪️tests/🧫️fixtures/🎪️showcase/🔣️.json")).expect("showcase"));
    trees.push(serde_json::to_value(En1990Snapshot::example(AnnexChoice::De)).expect("example"));
    let mut names = std::collections::BTreeSet::new();
    trees.iter().for_each(|tree| keys_of(tree, &mut names));
    names.retain(|name| name.contains(char::is_uppercase) || ["permanents", "accidentals", "seismics"].contains(&name.as_str()));
    let coded = |row: &InputSpec| row.key.contains('_') && row.key.split('_').any(|part| part.len() > 3);
    names.extend(catalogue::case_inputs::VOCABULARY.iter().filter(|row| coded(row)).map(|row| row.key.to_owned()));
    assert!(names.len() > 90, "{}", names.len());
    let internal = |text: &str| text.contains("[id=") || text.contains("[]") || text.split(|letter: char| !letter.is_alphanumeric() && letter != '_').any(|word| names.contains(word));
    assert!(internal("Enter lineSpeed.") && internal("on bridgeSls[].") && internal("for drift_ratio:") && !internal("R_d = 5 kN for “Track gauge”"));
    let mut found = std::collections::BTreeSet::new();
    let mut read = |checks: &[CheckResult]| {
        for check in checks {
            let copies = [&check.title, &check.explanation, &check.subject.label].into_iter().chain(check.remedies.iter().flat_map(|remedy| [&remedy.action, &remedy.target.label]));
            found.extend(copies.flat_map(|copy| [&copy.en, &copy.de]).filter(|text| internal(text)).map(|text| format!("{}: {text}", check.id)));
        }
    };
    let number = |value: f64| move |old: &serde_json::Number| old.is_f64().then(|| serde_json::json!(value));
    for tree in &trees {
        let mut changed = vec![tree.clone(); 5];
        for row in changed[1].as_object_mut().expect("document").values_mut().filter_map(serde_json::Value::as_array_mut).flatten().filter_map(serde_json::Value::as_object_mut) {
            row.iter_mut().filter(|(name, value)| name.ends_with("Id") && value.is_string()).for_each(|(_, value)| *value = "gone".into());
        }
        changed[2].as_object_mut().expect("document").values_mut().filter_map(serde_json::Value::as_array_mut).for_each(|rows| rows.extend(rows.clone()));
        with_numbers(&mut changed[3], &number(0.0));
        with_numbers(&mut changed[4], &number(-1.0));
        for (at, tree) in changed.into_iter().enumerate() {
            let mut document: En1990Snapshot = serde_json::from_value(tree).unwrap_or_else(|error| panic!("change {at}: {error}"));
            for annex in [AnnexChoice::En, AnnexChoice::De] {
                document.annex = annex;
                read(&evaluate(&document).checks);
            }
        }
    }
    let stored: Vec<serde_json::Value> = serde_json::from_str(include_str!("../../../../🧪️tests/🧫️fixtures/📇️catalogue/🔣️.json")).expect("fixture json");
    for item in &stored {
        let entry = item["entry"].as_str().expect("entry");
        let mut case = Case::new("stored", if item["annex"] == "De" { AnnexChoice::De } else { AnnexChoice::En });
        case.num.extend(item["num"].as_object().expect("num").iter().map(|(key, value)| (key.clone(), value.as_f64().expect("number"))));
        case.text.extend(item["text"].as_object().expect("text").iter().map(|(key, value)| (key.clone(), value.as_str().expect("text").to_owned())));
        read(&evaluate_case(entry, &case));
        for key in case.num.keys() {
            read(&evaluate_case(entry, &case.clone().with_n(key, 0.0)));
            let mut without = case.clone();
            without.num.remove(key);
            read(&evaluate_case(entry, &without));
        }
    }
    assert!(found.is_empty(), "{} texts:\n{}", found.len(), found.iter().take(60).cloned().collect::<Vec<_>>().join("\n"));
}
