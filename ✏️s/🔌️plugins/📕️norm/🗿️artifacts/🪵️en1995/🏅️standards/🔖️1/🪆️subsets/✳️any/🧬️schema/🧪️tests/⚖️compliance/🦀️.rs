use semio_s_artifact_norm_en1995_schema::checks::timber::*;
use semio_framework_test_fixtures::fixture_path;
use semio_s_plugin_norm_app_surface::{apply_remedy_edit, get_value_at_path, parse_path};
use semio_s_plugin_norm_compliance::{CheckReport, CheckStatus, Refusal, RemedyBound};
use std::collections::BTreeSet;
use std::path::PathBuf;
use std::process::Command;
use semio_s_artifact_norm_en1995_model::{En1995Snapshot, LayerOrientation as LO};
use semio_s_plugin_norm_compliance::{drain_ndp_reads, AnnexChoice, ReliabilityClass};

fn report_of(snap: &En1995Snapshot) -> CheckReport {
    evaluate_structure(&snap)
}

fn bundled_examples() -> Vec<(String, En1995Snapshot)> {
    semio_s_artifact_norm_en1995_examples::examples()
        .into_iter()
        .map(|example| {
            let snap = semio_s_artifact_norm_en1995_io::text::snapshot::decode_en1995_dsl(&example.document()).unwrap_or_else(|e| panic!("{}: {e}", example.id()));
            (example.id().to_string(), snap)
        })
        .collect()
}

fn check<'a>(report: &'a CheckReport, id: &str) -> &'a semio_s_plugin_norm_compliance::CheckResult {
    report.checks.iter().find(|c| c.id == id).unwrap_or_else(|| panic!("missing check {id} in {:?}", report.checks.iter().map(|c| c.id.clone()).collect::<Vec<_>>()))
}

fn apply_remedy(snap: &En1995Snapshot, report: &CheckReport, check_id: &str, remedy_index: usize) -> En1995Snapshot {
    let mut tree = semio_framework_value::ToValue::to_value(snap);
    apply_remedy_edit(report, check_id, remedy_index, 0, &mut tree).unwrap_or_else(|f| panic!("{check_id}[{remedy_index}]: {f:?}"));
    semio_framework_value::FromValue::from_value(tree).unwrap_or_else(|e| panic!("{check_id}[{remedy_index}] decode: {e}"))
}

#[semio_framework_async_macros::async_test]
async fn k_mod_sc1_permanent() {
    assert!((k_mod(ServiceClass::Sc1, LoadDuration::Permanent) - 0.6).abs() < 1e-9);
}

#[semio_framework_async_macros::async_test]
async fn k_def_depends_on_service_class_only() {
    use semio_s_artifact_norm_en1995_model::TimberProduct::Solid;
    assert!((k_def(ServiceClass::Sc1, Solid) - 0.60).abs() < 1e-9);
    assert!((k_def(ServiceClass::Sc2, Solid) - 0.80).abs() < 1e-9);
    assert!((k_def(ServiceClass::Sc3, Solid) - 2.00).abs() < 1e-9);
}

#[semio_framework_async_macros::async_test]
async fn strength_class_c24_and_gl28h_tables() {
    let c24 = properties_for_class("C24").unwrap();
    assert!((c24.f_m_k / 1e6 - 24.0).abs() < 1e-9);
    assert!((c24.f_v_k / 1e6 - 4.0).abs() < 1e-9);
    let gl = properties_for_class("GL28h").unwrap();
    assert!((gl.f_m_k / 1e6 - 28.0).abs() < 1e-9);
    assert_eq!(gl.product, semio_s_artifact_norm_en1995_model::TimberProduct::Glulam);
}

#[semio_framework_async_macros::async_test]
async fn k_cr_diverges_between_en_and_de_for_c24() {
    let f_v = 4.0e6;
    use semio_s_artifact_norm_en1995_model::TimberProduct::Solid;
    let k_cr_en = AnnexParams::en().k_cr(Solid, f_v);
    let k_cr_de = AnnexParams::de().k_cr(Solid, f_v);
    assert!((k_cr_en - 0.67).abs() < 1e-9);
    assert!((k_cr_de - 0.625).abs() < 1e-9);
}

#[semio_framework_async_macros::async_test]
async fn shear_utilization_diverges_between_annexes_for_c24() {
    let mut m = En1995Snapshot::compliant_building_beam().members.remove(0);
    m.strength_class = semio_s_artifact_norm_en1995_model::StrengthClass::C24;
    m.b_m = 0.20;
    m.h_m = 0.30;
    m.actions = vec![semio_s_artifact_norm_en1995_model::CharacteristicAction {
        id: "g".into(),
        kind: semio_s_artifact_norm_en1995_model::ActionKind::Permanent,
        category: semio_s_artifact_norm_en1995_model::ImposedCategory::NotImposed,
        load_duration: semio_s_artifact_norm_en1995_model::LoadDurationClass::Medium,
        q_line_n_per_m: 0.0,
        f_point_n: 0.0,
        m_k_nm: 1.0,
        v_k_n: 15_000.0,
        n_k_n: 0.0,
        n_t_k_n: 0.0,
        f_c90_k_n: 0.0,
    }];
    let en = evaluate_structure(&En1995Snapshot { members: vec![m.clone()], ..En1995Snapshot::empty(AnnexChoice::En) });
    let de = evaluate_structure(&En1995Snapshot { members: vec![m], ..En1995Snapshot::empty(AnnexChoice::De) });
    let shear_en = en.checks.iter().find(|c| c.id.contains("shear")).unwrap();
    let shear_de = de.checks.iter().find(|c| c.id.contains("shear")).unwrap();
    assert!((shear_en.utilization - shear_de.utilization).abs() > 1e-3);
    assert!(shear_de.utilization > shear_en.utilization);
    let k_cr_ratio = AnnexParams::en().k_cr(semio_s_artifact_norm_en1995_model::TimberProduct::Solid, 4.0e6) / AnnexParams::de().k_cr(semio_s_artifact_norm_en1995_model::TimberProduct::Solid, 4.0e6);
    assert!((shear_de.utilization / shear_en.utilization - k_cr_ratio).abs() < 1e-6, "shear utilization must scale with 1/k_cr: de={} en={} ratio={}", shear_de.utilization, shear_en.utilization, k_cr_ratio);
}

/// 🪜️ EN 1990 A1.3.1 on a two-span timber member 4.5 m + 4.5 m (g 1.5, q 2.5 kN/m): the governing ULS moment of `ContinuousTwoSpan` is the support moment, where the permanent load of both spans takes γG,sup, and equals the hogging of the shared load arrangement envelope (14 617.97 N·m, PyNite and anastruct); the span moment with γG,inf on the neighbouring span (10 376.73 N·m) stays below it, so the closed forms of `action_internals` need no span split.
#[test]
fn the_two_span_support_moment_is_the_hogging_of_the_shared_arrangement_envelope() {
    use semio_s_artifact_norm_en1995_model::{ActionKind, CharacteristicAction, ImposedCategory, LoadDurationClass, SupportType};
    let action = |id: &str, kind: ActionKind, category: ImposedCategory, duration: LoadDurationClass, q: f64| CharacteristicAction { id: id.into(), kind, category, load_duration: duration, q_line_n_per_m: q, f_point_n: 0.0, m_k_nm: 0.0, v_k_n: 0.0, n_k_n: 0.0, n_t_k_n: 0.0, f_c90_k_n: 0.0 };
    let mut member = En1995Snapshot::compliant_building_beam().members.remove(0);
    member.support = SupportType::ContinuousTwoSpan;
    member.span_m = 4.5;
    member.actions = vec![action("g", ActionKind::Permanent, ImposedCategory::NotImposed, LoadDurationClass::Permanent, 1500.0), action("q", ActionKind::Imposed, ImposedCategory::B, LoadDurationClass::Medium, 2500.0)];
    let params = AnnexParams::de();
    let combos = enumerate_combos(&member, &params);
    let m_ed = governing_uls(&combos).expect("uls").m_ed_nm.abs();
    let factors = semio_s_plugin_norm_mechanics::SpanFactors { gamma_g: params.factors.gamma_g_sup(), gamma_g_inf: params.factors.gamma_g_inf(), gamma_q: params.factors.gamma_q_building() };
    let beam = semio_s_plugin_norm_mechanics::SpanBeam { spans: &[4.5, 4.5], e: 11.0e9, area: 0.03, inertia: 2.25e-4 };
    let envelope = semio_s_plugin_norm_mechanics::continuous_beam_envelope(&beam, 1500.0, 2500.0, &factors).expect("envelope");
    assert!((envelope.hogging - 14_617.97).abs() < 1e-3 * 14_617.97, "{}", envelope.hogging);
    assert!((m_ed - envelope.hogging).abs() < 1e-3 * envelope.hogging, "{m_ed} {}", envelope.hogging);
    assert!(envelope.sagging.iter().all(|sagging| (sagging - 10_376.73).abs() < 1e-3 * 10_376.73 && *sagging < m_ed), "{:?}", envelope.sagging);
}

#[semio_framework_async_macros::async_test]
async fn column_buckling_kc_from_lambda_rel() {
    let kc = kc_factor(1.2, 0.2);
    assert!(kc < 1.0 && kc > 0.3);
}

#[semio_framework_async_macros::async_test]
async fn johansen_mode_capacity_positive() {
    let fh = embedment_fh("bolt", "timber", 350.0, 12.0, 0.0, "softwood", 0.0);
    let my = yield_moment("bolt", 400.0, 12.0, 0.0);
    let f = modes_tt_single(200.0, 200.0, 12.0, fh, fh, my, 0.0, 0.25).iter().map(|m| m.1).fold(f64::INFINITY, f64::min);
    assert!(f > 0.0);
}

#[semio_framework_async_macros::async_test]
async fn yield_moment_is_si_for_an_m12_bolt() {
    let expected_nmm = 0.3 * 400.0 * 12.0_f64.powf(2.6);
    assert!((yield_moment("bolt", 400.0, 12.0, 0.0) - expected_nmm).abs() < 1e-9);
}

#[semio_framework_async_macros::async_test]
async fn fire_def_r60() {
    let beta_n = AnnexParams::en().beta_n(semio_s_artifact_norm_en1995_model::TimberProduct::Glulam) * 1e3 * 60.0;
    let d = d_ef_mm(beta_n * 60.0, 60.0);
    assert!((d - 49.0).abs() < 0.5);
}

#[semio_framework_async_macros::async_test]
async fn compliant_examples_pass() {
    for snap in [En1995Snapshot::compliant_building_beam(), En1995Snapshot::compliant_bridge()] {
        let report = report_of(&snap);
        assert!(report.failing().next().is_none(), "compliant example must not fail: {:?}", report.failing().map(|c| c.id.clone()).collect::<Vec<_>>());
        assert_eq!(report.complies(), report.unverified().next().is_none(), "complies only without an unverified basis");
    }
}

#[semio_framework_async_macros::async_test]
async fn noncompliant_example_has_failures_with_remedies() {
    let report = report_of(&En1995Snapshot::noncompliant_building());
    assert!(!report.complies());
    let fails: Vec<_> = report.failing().collect();
    assert!(fails.len() >= 3);
    for f in fails {
        assert!(!f.remedies.is_empty(), "fail {} missing remedies", f.id);
    }
}

#[semio_framework_async_macros::async_test]
async fn remedy_increasing_height_flips_bending() {
    let snap = En1995Snapshot::noncompliant_building();
    let report = report_of(&snap);
    let id = "en1995.6.1.6.bending.beam-B2";
    let bending = check(&report, id);
    assert_eq!(bending.status, CheckStatus::Fail);
    let index = bending.remedies.iter().position(|r| r.target.path == "members[id=beam-B2].hM" && r.applicable).expect("height remedy");
    let after = report_of(&apply_remedy(&snap, &report, id, index));
    assert!(check(&after, id).utilization <= 1.0, "u={}", check(&after, id).utilization);
}

#[semio_framework_async_macros::async_test]
async fn remedy_spacing_or_compression_flips_fail() {
    let snap = En1995Snapshot::noncompliant_building();
    let report = report_of(&snap);
    for id in ["en1995.8.spacing.a1.conn-C2", "en1995.6.3.2.compression.col-C1"] {
        let failing = check(&report, id);
        assert_eq!(failing.status, CheckStatus::Fail, "{id}");
        let index = failing.remedies.iter().position(|r| r.applicable).unwrap_or_else(|| panic!("{id} has no applicable remedy"));
        let after = report_of(&apply_remedy(&snap, &report, id, index));
        let flipped = check(&after, id);
        assert_ne!(flipped.status, CheckStatus::Fail, "{id} still fails with u={}", flipped.utilization);
    }
    let spacing = check(&report, "en1995.8.spacing.a1.conn-C2");
    assert_eq!(spacing.remedies[0].target.path, "connections[id=conn-C2].spacingM");
    assert!((spacing.remedies[0].required.value - spacing.computed.value).abs() < 1e-3 + 1e-9, "a1 remedy must land on the tabulated minimum rounded up to a millimetre");
}

#[semio_framework_async_macros::async_test]
async fn every_emitted_path_resolves_on_examples() {
    for (name, snap) in bundled_examples() {
        let root = semio_framework_value::ToValue::to_value(&snap);
        for annex in [AnnexChoice::En, AnnexChoice::De] {
            let report = evaluate_structure(&En1995Snapshot { annex, ..snap.clone() });
            assert!(!report.checks.is_empty(), "{name}");
            for c in &report.checks {
                let paths = std::iter::once(&c.subject.path).chain(c.remedies.iter().map(|r| &r.target.path));
                for path in paths.filter(|p| !p.is_empty()) {
                    assert!(["members[id=", "connections[id=", "cases[id="].iter().any(|start| path.starts_with(start)), "{name} {}: '{path}' must address an entity by id", c.id);
                    parse_path(path).unwrap_or_else(|e| panic!("{name} {}: parse '{path}': {e}", c.id));
                    get_value_at_path(&root, path).unwrap_or_else(|e| panic!("{name} {}: resolve '{path}': {e}", c.id));
                }
            }
        }
    }
}

#[semio_framework_async_macros::async_test]
async fn every_applicable_remedy_alone_flips_its_fail_on_examples() {
    let mut applied = 0usize;
    for (name, snap) in bundled_examples() {
        let report = report_of(&snap);
        for c in report.failing() {
            assert!(!c.remedies.is_empty(), "{name} {} has no remedy", c.id);
            for (index, remedy) in c.remedies.iter().enumerate().filter(|(_, r)| r.applicable) {
                let after = report_of(&apply_remedy(&snap, &report, &c.id, index));
                let updated = check(&after, &c.id);
                assert_ne!(updated.status, CheckStatus::Fail, "{name} {} remedy[{index}] '{}' left u={}", c.id, remedy.target.path, updated.utilization);
                applied += 1;
            }
        }
    }
    assert!(applied >= 8, "expected at least eight applicable remedies across the examples, got {applied}");
}

#[semio_framework_async_macros::async_test]
async fn annex_changes_results_on_every_example_with_timber_resistance() {
    for (name, snap) in bundled_examples() {
        let en = evaluate_structure(&En1995Snapshot { annex: AnnexChoice::En, ..snap.clone() });
        let de = evaluate_structure(&En1995Snapshot { annex: AnnexChoice::De, ..snap.clone() });
        let differs = en.checks.iter().zip(&de.checks).any(|(a, b)| a.id == b.id && (a.utilization - b.utilization).abs() > 1e-9);
        assert!(differs, "{name}: EN and DE must diverge on at least one check");
    }
}

fn leaf_paths(prefix: &str, value: &semio_framework_value::DslValue, out: &mut Vec<String>) {
    match value {
        semio_framework_value::DslValue::Object(fields) => {
            for (key, child) in fields {
                let path = if prefix.is_empty() { key.clone() } else { format!("{prefix}.{key}") };
                leaf_paths(&path, child, out);
            }
        }
        semio_framework_value::DslValue::Array(items) => {
            for (index, child) in items.iter().enumerate() {
                leaf_paths(&format!("{prefix}[{index}]"), child, out);
            }
        }
        _ => out.push(prefix.to_string()),
    }
}

#[semio_framework_async_macros::async_test]
async fn default_snapshot_every_editable_leaf_has_en_de_meta() {
    let mut leaves = Vec::new();
    for snap in [En1995Snapshot::example(semio_s_plugin_norm_compliance::AnnexChoice::De), En1995Snapshot::noncompliant_building(), En1995Snapshot::compliant_bridge()] {
        leaf_paths("", &semio_framework_value::ToValue::to_value(&snap), &mut leaves);
    }
    assert!(leaves.len() > 60, "expected every member, action and connection leaf, got {}", leaves.len());
    for path in &leaves {
        let meta = semio_s_artifact_norm_en1995_editor::field_meta::en1995_field_meta(path).unwrap_or_else(|| panic!("{path} has no field meta"));
        assert!(!meta.label.en.trim().is_empty() && !meta.label.de.trim().is_empty(), "{path}");
        assert_ne!(meta.label.en, meta.label.de, "{path} must carry a German label distinct from English");
        let parent = &path[..path.rfind(['.', '[']).unwrap_or(0)];
        if !parent.is_empty() {
            let parent_meta = semio_s_artifact_norm_en1995_editor::field_meta::en1995_field_meta(parent);
            assert!(parent_meta.map_or(true, |p| p.label.en != meta.label.en), "{path} resolves only to its parent's meta '{}'", meta.label.en);
        }
    }
}

#[semio_framework_async_macros::async_test]
async fn steel_plate_changes_capacity_and_can_make_the_check_fail() {
    let mut c = En1995Snapshot::compliant_building_beam().connections.remove(0);
    c.t1_m = 0.04;
    c.t2_m = 0.04;
    c.load_direction = semio_s_artifact_norm_en1995_model::LoadDirection::AlongGrain;
    let annex = AnnexChoice::De;
    let run = |c: &semio_s_artifact_norm_en1995_model::TimberConnection| evaluate_structure(&En1995Snapshot { connections: vec![c.clone()], ..En1995Snapshot::empty(annex) });
    let timber = run(&c);
    let timber_check = check(&timber, "en1995.8.2.2.johansen.conn-C1");
    let scale = 0.99 / timber_check.utilization;
    for action in &mut c.actions {
        action.f_k_n *= scale;
    }
    let timber = run(&c);
    let timber_check = check(&timber, "en1995.8.2.2.johansen.conn-C1");
    assert!((timber_check.utilization - 0.99).abs() < 1e-9 && timber_check.status == CheckStatus::UnverifiedBasis && timber_check.ndps().iter().any(|id| id.starts_with("ndp.en1995.kmod.")));
    let mut thick = c.clone();
    thick.steel_plate = true;
    thick.steel_plate_thickness_m = c.diameter_m;
    let thick_report = run(&thick);
    assert!(thick_report.checks.iter().all(|x| !x.id.starts_with("en1995.8.2.2.")), "steel plate must switch to clause 8.2.3");
    let thick_check = check(&thick_report, "en1995.8.2.3.johansen.conn-C1");
    assert!(thick_check.limit.value > timber_check.limit.value * 1.05, "thick plate F_v,Rd {} must exceed timber-timber {}", thick_check.limit.value, timber_check.limit.value);
    assert_eq!(thick_check.status, CheckStatus::UnverifiedBasis);
    let mut thin = c.clone();
    thin.steel_plate = true;
    thin.steel_plate_thickness_m = 0.0;
    let thin_report = run(&thin);
    let thin_check = check(&thin_report, "en1995.8.2.3.johansen.conn-C1");
    assert!((thin_check.limit.value - timber_check.limit.value).abs() > 1e-6, "thin plate must change F_v,Rd");
    assert_eq!(thin_check.status, CheckStatus::Fail, "thin plate F_v,Rd {} must fall below F_Ed {}", thin_check.limit.value, thin_check.computed.value);
    assert!(!thin_check.remedies.is_empty());
}

fn family_any_dir() -> PathBuf {
    fixture_path!("../../../../..")
}

fn oracle_script() -> PathBuf {
    family_any_dir().join("🔮️oracles").join("⚖️compliance").join("🐍️.py")
}

fn snapshot_schema_path() -> PathBuf {
    family_any_dir().join("🧬️schema").join("📸️snapshot").join("🔣️.json")
}

fn python_oracle(input: &str, label: &str) -> serde_json::Value {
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
    serde_json::from_slice(&output.stdout).expect("oracle json")
}

fn connection_variants() -> Vec<(String, En1995Snapshot)> {
    [("thin-plate", true, 0.0, 1), ("interpolated-plate", true, 0.75, 1), ("thick-plate", true, 1.0, 1), ("central-plate", true, 0.5, 2), ("double-shear", false, 0.0, 2)]
        .into_iter()
        .map(|(name, steel_plate, plate_ratio, shear_planes)| {
            let mut snap = En1995Snapshot::compliant_building_beam();
            for c in &mut snap.connections {
                c.steel_plate = steel_plate;
                c.steel_plate_thickness_m = plate_ratio * c.diameter_m;
                c.shear_planes = shear_planes;
            }
            (name.to_string(), snap)
        })
        .collect()
}

/// 📇️ The design cases of a document in the shape of the catalogue fixture.
fn document_catalogue(snap: &En1995Snapshot) -> serde_json::Value {
    let case = |c: &semio_s_artifact_norm_en1995_model::CaseRow| {
        let num: serde_json::Map<String, serde_json::Value> = c.numbers.iter().map(|n| (n.id.clone(), serde_json::json!(n.value))).collect();
        let text: serde_json::Map<String, serde_json::Value> = c.texts.iter().map(|t| (t.id.clone(), serde_json::json!(t.value))).collect();
        serde_json::json!({ "entry": c.entry_id, "case": { "annex": if snap.annex == AnnexChoice::De { "De" } else { "En" }, "num": num, "text": text } })
    };
    serde_json::json!({ "cases": snap.cases.iter().map(case).collect::<Vec<_>>() })
}

/// 🧫️ The committed documents whose governing combination an evaluation easily misses.
const EFFECT_DOCUMENTS: [&str; 14] = ["effects-duration-fail", "effects-uplift-fail", "effects-accidental-fail", "effects-two-span-fail", "effects-footbridge-fail", "effects-footbridge-wind-fail", "effects-deflection-fail", "effects-panel-duration-fail", "effects-storage-fail", "effects-self-weight-fail", "effects-free-span-fail", "effects-accidental-leading-fail", "effects-column-lifting-fail", "input-gaps-fail"];

fn effect_document(name: &str) -> En1995Snapshot {
    let path = family_any_dir().join("🧪️tests").join("🧫️fixtures").join("🚦️check-outcome").join(name).join("🔣️.json");
    serde_json::from_str(&std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{name}: {e}"))).unwrap_or_else(|e| panic!("{name}: {e}"))
}

#[test]
fn python_oracle_matches_rust_utilizations_within_half_percent() {
    let effects = EFFECT_DOCUMENTS.map(|name| (name.to_string(), En1995Snapshot { cutouts: Vec::new(), panels: Vec::new(), ..effect_document(name) }));
    for (label, base) in bundled_examples().into_iter().chain(connection_variants()).chain(effects) {
        for annex in [AnnexChoice::En, AnnexChoice::De] {
            let snap = En1995Snapshot { annex, ..base.clone() };
            let rust = report_of(&snap);
            let py = python_oracle(&serde_json::to_string(&snap).expect("json"), &label);
            let py_checks = py.get("checks").and_then(|c| c.as_array()).expect("checks array");
            let py_ids: BTreeSet<&str> = py_checks.iter().filter_map(|c| c.get("id").and_then(|v| v.as_str())).collect();
            let rust_ids: BTreeSet<&str> = rust.checks.iter().filter(|c| !c.subject.path.starts_with("cases[id=")).map(|c| c.id.as_str()).collect();
            assert!(snap.cases.is_empty() || compared_outcomes(&document_catalogue(&snap)) >= snap.cases.len(), "{label}/{annex:?}: every design case is compared");
            assert_eq!(py_ids, rust_ids, "{label}/{annex:?}: python and rust must emit the same check ids");
            for pc in py_checks {
                let id = pc.get("id").and_then(|v| v.as_str()).unwrap_or("");
                let pu = pc.get("utilization").and_then(|v| v.as_f64()).unwrap_or_else(|| panic!("{label} {id}: python utilization missing"));
                let rc = check(&rust, id);
                let rel = (pu - rc.utilization).abs() / pu.abs().max(rc.utilization.abs()).max(1e-9);
                assert!(rel <= 0.005, "{label}/{annex:?} check {id}: python={pu} rust={} rel={rel}", rc.utilization);
                if let Some(value) = pc.get("value").and_then(|v| v.as_f64()) {
                    assert!((value - rc.computed.value).abs() <= 0.005 * value.abs().max(1e-9), "{label}/{annex:?} value {id}: python={value} rust={}", rc.computed.value);
                }
            }
        }
    }
}

#[test]
fn example_snapshots_validate_against_json_schema() {
    let schema_path = snapshot_schema_path();
    for (name, snap) in bundled_examples() {
        semio_s_plugin_norm_compliance::python_oracle::assert_serde_snapshot_law(&schema_path, &format!("en1995-{name}"), &snap);
    }
}

fn check_signature(report: &CheckReport) -> Vec<(String, String, i64, i64, i64)> {
    let mut sig: Vec<_> = report
        .checks
        .iter()
        .map(|c| {
            (
                c.id.clone(),
                format!("{:?}", c.status),
                (c.computed.value * 1e6).round() as i64,
                (c.limit.value * 1e6).round() as i64,
                (c.utilization * 1e6).round() as i64,
            )
        })
        .collect();
    sig.sort_by(|a, b| a.0.cmp(&b.0));
    sig
}

fn walk_json_leaves(prefix: &str, value: &serde_json::Value, out: &mut Vec<String>) {
    match value {
        serde_json::Value::Object(map) => {
            for (k, v) in map {
                let path = if prefix.is_empty() { k.clone() } else { format!("{prefix}.{k}") };
                match v {
                    serde_json::Value::Object(_) | serde_json::Value::Array(_) => walk_json_leaves(&path, v, out),
                    _ => out.push(path),
                }
            }
        }
        serde_json::Value::Array(items) => {
            for (i, v) in items.iter().enumerate() {
                let path = format!("{prefix}[{i}]");
                match v {
                    serde_json::Value::Object(_) | serde_json::Value::Array(_) => walk_json_leaves(&path, v, out),
                    _ => out.push(path),
                }
            }
        }
        _ => {}
    }
}

fn json_at<'a>(tree: &'a serde_json::Value, path: &str) -> Option<&'a serde_json::Value> {
    let mut cur = tree;
    let mut buf = String::new();
    let mut chars = path.chars().peekable();
    let mut segs = Vec::new();
    while let Some(c) = chars.next() {
        if c == '.' {
            segs.push(buf.clone());
            buf.clear();
        } else if c == '[' {
            if !buf.is_empty() {
                segs.push(buf.clone());
                buf.clear();
            }
            let mut idx = String::new();
            while let Some(x) = chars.next() {
                if x == ']' {
                    break;
                }
                idx.push(x);
            }
            segs.push(idx);
        } else {
            buf.push(c);
        }
    }
    if !buf.is_empty() {
        segs.push(buf);
    }
    for seg in segs {
        if let Ok(i) = seg.parse::<usize>() {
            cur = cur.as_array()?.get(i)?;
        } else {
            cur = cur.as_object()?.get(&seg)?;
        }
    }
    Some(cur)
}

fn json_at_mut<'a>(tree: &'a mut serde_json::Value, path: &str) -> Option<&'a mut serde_json::Value> {
    let mut segs = Vec::new();
    let mut buf = String::new();
    let mut chars = path.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '.' {
            segs.push(buf.clone());
            buf.clear();
        } else if c == '[' {
            if !buf.is_empty() {
                segs.push(buf.clone());
                buf.clear();
            }
            let mut idx = String::new();
            while let Some(x) = chars.next() {
                if x == ']' {
                    break;
                }
                idx.push(x);
            }
            segs.push(idx);
        } else {
            buf.push(c);
        }
    }
    if !buf.is_empty() {
        segs.push(buf);
    }
    if segs.is_empty() {
        return None;
    }
    let mut cur = tree;
    let last = segs.len() - 1;
    for (i, seg) in segs.iter().enumerate() {
        if i == last {
            if let Ok(idx) = seg.parse::<usize>() {
                return cur.as_array_mut()?.get_mut(idx);
            }
            return cur.as_object_mut()?.get_mut(seg);
        }
        if let Ok(idx) = seg.parse::<usize>() {
            cur = cur.as_array_mut()?.get_mut(idx)?;
        } else {
            cur = cur.as_object_mut()?.get_mut(seg)?;
        }
    }
    None
}

fn leaf_name(path: &str) -> &str {
    path.rsplit(['.', ']']).next().unwrap_or(path).trim_start_matches('[')
}

fn entity_prefix<'a>(path: &'a str, key: &str) -> Option<&'a str> {
    let start = path.find(key)?;
    let after = &path[start..];
    let end = after.find(']')? + start + 1;
    Some(&path[start..end])
}

/// 🪨️ Whether the bending of every member is governed by the combination of its permanent actions alone (smallest k_mod), where Expression 6.10 and 6.10a give the same 1.35 G.
fn permanent_actions_govern(tree: &serde_json::Value) -> bool {
    let document: En1995Snapshot = serde_json::from_value(tree.clone()).expect("document");
    let params = AnnexParams::new(document.annex, document.reliability_class);
    document.connections.is_empty()
        && document.members.iter().all(|m| {
            let ratio = |c: &LoadCombo| c.m_ed_nm.abs() / k_mod(parse_service_class(m.service_class).expect("service class"), c.duration);
            enumerate_combos(m, &params).iter().filter(|c| c.kind == ComboKind::Uls).max_by(|a, b| ratio(a).total_cmp(&ratio(b))).is_some_and(|c| c.duration == LoadDuration::Permanent)
        })
}

fn scope_skips(tree: &serde_json::Value, path: &str) -> bool {
    let leaf = leaf_name(path);
    if matches!(leaf, "id" | "name" | "title" | "label" | "labelEn" | "labelDe") {
        return true;
    }
    if let Some(mem) = entity_prefix(path, "members[") {
        if let Some(role) = json_at(tree, &format!("{mem}.role")).and_then(|v| v.as_str()) {
            if role != "bridge" && leaf.starts_with("bridge") {
                return true;
            }
        }
    }
    if leaf == "ulsEquation" && permanent_actions_govern(tree) {
        return true;
    }
    if leaf == "steelPlateThicknessM" {
        if let Some(conn) = entity_prefix(path, "connections[") {
            if json_at(tree, &format!("{conn}.steelPlate")).and_then(|v| v.as_bool()) != Some(true) {
                return true;
            }
        }
    }
    false
}

fn perturb_json(tree: &mut serde_json::Value, path: &str) -> bool {
    let Some(v) = json_at_mut(tree, path) else {
        return false;
    };
    match v {
        serde_json::Value::Number(n) => {
            let f = n.as_f64().unwrap_or(0.0);
            *v = serde_json::json!(if f.abs() < 1e-15 { 1.0 } else { f * 1.15 });
            true
        }
        serde_json::Value::Bool(b) => {
            *v = serde_json::json!(!*b);
            true
        }
        serde_json::Value::String(s) => {
            let leaf = leaf_name(path);
            let ns = if s == "en" || s == "En" {
                "de".into()
            } else if s == "de" || s == "De" {
                "en".into()
            } else if leaf == "role" {
                match s.as_str() {
                    "floor" => "beam".into(),
                    "beam" => "column".into(),
                    "column" => "floor".into(),
                    "bridge" => "beam".into(),
                    _ => format!("{s}-x"),
                }
            } else if leaf == "support" {
                match s.as_str() {
                    "simplySupported" => "cantilever".into(),
                    "cantilever" => "continuousTwoSpan".into(),
                    _ => "simplySupported".into(),
                }
            } else if leaf == "strengthClass" {
                if s.starts_with("gl") { "c24".into() } else { "gl28h".into() }
            } else if leaf == "loadDuration" {
                match s.as_str() {
                    "permanent" => "medium".into(),
                    "medium" => "short".into(),
                    "short" => "long".into(),
                    "long" => "instantaneous".into(),
                    _ => "permanent".into(),
                }
            } else if leaf == "kind" {
                match s.as_str() {
                    "permanent" => "imposed".into(),
                    "imposed" => "snow".into(),
                    "snow" => "wind".into(),
                    _ => "permanent".into(),
                }
            } else if leaf == "fastenerType" {
                match s.as_str() {
                    "bolt" => "dowel".into(),
                    "dowel" => "screw".into(),
                    "screw" => "nail".into(),
                    _ => "bolt".into(),
                }
            } else if leaf == "category" {
                match s.as_str() {
                    "a" => "c".into(),
                    "c" => "e".into(),
                    "snowHigh" => "notImposed".into(),
                    _ => "a".into(),
                }
            } else if leaf == "ulsEquation" {
                if s == "eq610" { "eq610ab".into() } else { "eq610".into() }
            } else {
                format!("{s}-x")
            };
            *v = serde_json::json!(ns);
            true
        }
        _ => false,
    }
}

#[test]
fn perturb_every_editable_leaf_in_committed_examples_changes_a_check() {
    for (name, snap) in bundled_examples() {
        let base_sig = check_signature(&report_of(&snap));
        let value = serde_json::to_value(&snap).expect("json");
        let mut paths = Vec::new();
        walk_json_leaves("", &value, &mut paths);
        let mut unchanged = Vec::new();
        for path in &paths {
            if scope_skips(&value, path) {
                continue;
            }
            let mut tree = value.clone();
            if !perturb_json(&mut tree, path) {
                continue;
            }
            let Ok(perturbed) = serde_json::from_value::<En1995Snapshot>(tree) else {
                continue;
            };
            let sig = check_signature(&report_of(&perturbed));
            if sig == base_sig {
                unchanged.push(path.clone());
            }
        }
        assert!(unchanged.is_empty(), "{name}: editable leaves without check influence: {unchanged:?}");
    }
}

#[test]
fn duplicate_member_and_connection_ids_fail_with_one_of() {
    let mut snap = En1995Snapshot::compliant_building_beam();
    let dup_m = snap.members[0].clone();
    snap.members.push(dup_m);
    let report = report_of(&snap);
    let fail = report
        .checks
        .iter()
        .find(|c| c.id.contains("integrity.duplicate.members") && c.status == CheckStatus::Fail)
        .expect("duplicate member Fail");
    assert!(fail.explanation.en.contains("appears 2 times in “Members”") && fail.explanation.de.contains("kommt in „Bauteile“ 2-mal vor"), "{:?}", fail.explanation);
    assert!(!fail.remedies.is_empty());
    assert!(fail.remedies.iter().any(|r| !r.options.is_empty() || r.applicable));

    let mut snap = En1995Snapshot::compliant_building_beam();
    let dup_c = snap.connections[0].clone();
    snap.connections.push(dup_c);
    let report = report_of(&snap);
    assert!(report.checks.iter().any(|c| c.id.contains("integrity.duplicate.connections") && c.status == CheckStatus::Fail));
}

#[test]
fn reference_table_k_mod_cell_equals_evaluated_modification_factor() {
    use semio_s_plugin_norm_app_surface::CatalogueCell;
    use semio_s_artifact_norm_en1995_editor::panels::catalogue::reference_tables;
    use semio_ui_locale::Locale;
    let snap = En1995Snapshot::compliant_building_beam();
    let km_table = reference_tables(Locale::En).into_iter().find(|t| t.id == "k-mod").expect("k-mod table");
    let sc1 = km_table.rows.iter().find(|r| r.id == "sc1").expect("sc1");
    let CatalogueCell::Number { value: expected, .. } = sc1.cells[3] else {
        panic!("k-mod sc1 medium cell must be numeric");
    };
    let member = &snap.members[0];
    let combos = enumerate_combos(member, &AnnexParams::de());
    let uls = governing_uls(&combos).expect("uls");
    let km = k_mod(parse_service_class(member.service_class).expect("service class"), uls.duration);
    assert!((km - expected).abs() < 1e-9, "evaluate k_mod={km} vs table cell={expected}");
}

#[test]
fn lateral_restraint_spacing_changes_bending_utilization() {
    let mut snap = En1995Snapshot::compliant_building_beam();
    snap.members[0].b_m = 0.08;
    snap.members[0].lateral_restraint_spacing_m = snap.members[0].span_m;
    let loose = check(&report_of(&snap), "en1995.6.1.6.bending.beam-B1").utilization;
    snap.members[0].lateral_restraint_spacing_m = snap.members[0].span_m * 0.25;
    let tight = check(&report_of(&snap), "en1995.6.1.6.bending.beam-B1").utilization;
    assert!(tight < loose - 1e-6, "closer lateral restraints must raise M_crit and lower bending utilization ({tight} vs {loose})");
}

#[test]
fn connection_rows_change_johansen_capacity() {
    let mut snap = En1995Snapshot::compliant_building_beam();
    snap.connections[0].number = 4;
    snap.connections[0].rows = 1;
    let one_row = check(&report_of(&snap), "en1995.8.2.2.johansen.conn-C1").limit.value;
    snap.connections[0].rows = 2;
    let two_rows = check(&report_of(&snap), "en1995.8.2.2.johansen.conn-C1").limit.value;
    assert!((two_rows - one_row).abs() > 1e-6, "rows must change F_v,Rd ({one_row} vs {two_rows})");
}

#[test]
fn snow_high_category_reads_its_own_table_a1_1_row() {
    use semio_s_artifact_norm_en1995_model::{ActionKind as K, ImposedCategory as C};
    for annex in [AnnexParams::de(), AnnexParams::en()] {
        let factors = annex.factors;
        assert_eq!(psi_factors(&factors, K::Snow, C::SnowHigh), (0.7, 0.5, 0.2));
        assert_eq!(psi_factors(&factors, K::Snow, C::NotImposed), (0.5, 0.2, 0.0));
        assert_eq!(psi_factors(&factors, K::Imposed, C::SnowHigh), psi_factors(&factors, K::Imposed, C::NotImposed));
        assert_eq!(psi_factors(&factors, K::Permanent, C::SnowHigh), (1.0, 1.0, 1.0));
    }
    let mut snap = En1995Snapshot::compliant_building_beam();
    let snow = semio_s_artifact_norm_en1995_model::CharacteristicAction { id: "s".into(), kind: K::Snow, category: C::NotImposed, load_duration: semio_s_artifact_norm_en1995_model::LoadDurationClass::Short, q_line_n_per_m: 1500.0, ..snap.members[0].actions[0].clone() };
    snap.members[0].actions.push(snow);
    let wfreq = |snap: &En1995Snapshot| evaluate_structure(snap).checks.iter().find(|c| c.id.contains("7.2.wfreq")).expect("SLS frequent deflection check").computed.value;
    let low = wfreq(&snap);
    snap.members[0].actions.last_mut().expect("snow").category = C::SnowHigh;
    let high = wfreq(&snap);
    assert!(high > low, "snow above 1000 m a.s.l. carries psi1 0.5 instead of 0.2 ({low} vs {high})");
}

#[test]
fn sls_frequent_uses_psi1_and_de_snow_high_diverges() {
    let factors = AnnexParams::de().factors;
    use semio_s_artifact_norm_en1995_model::{ActionKind as K, ImposedCategory as C};
    let (_, psi1_a, _) = psi_factors(&factors, K::Imposed, C::A);
    let (_, psi1_e, _) = psi_factors(&factors, K::Imposed, C::E);
    let (_, psi1_snow, _) = psi_factors(&factors, K::Snow, C::NotImposed);
    let (_, psi1_snow_high, _) = psi_factors(&factors, K::Snow, C::SnowHigh);
    assert!((psi1_a - 0.5).abs() < 1e-12);
    assert!((psi1_e - 0.9).abs() < 1e-12);
    assert!((psi1_snow - 0.2).abs() < 1e-12);
    assert!((psi1_snow_high - 0.5).abs() < 1e-12, "DE NA snow >1000 m ψ₁ must diverge from EN snow ψ₁");

    let mut snap = En1995Snapshot::compliant_building_beam();
    let combos = enumerate_combos(&snap.members[0], &AnnexParams::de());
    assert!(combos.iter().any(|c| c.kind == ComboKind::SlsFrequent));
    assert!(combos.iter().any(|c| c.kind == ComboKind::SlsCharacteristic));
    assert!(combos.iter().any(|c| c.kind == ComboKind::SlsQuasiPermanent));
    assert!(combos.iter().any(|c| c.kind == ComboKind::Uls));
    let freq = combos
        .iter()
        .filter(|c| c.kind == ComboKind::SlsFrequent)
        .max_by(|a, b| a.q_ed_line.abs().partial_cmp(&b.q_ed_line.abs()).unwrap_or(std::cmp::Ordering::Equal))
        .expect("SLS frequent combo");
    let char = combos
        .iter()
        .filter(|c| c.kind == ComboKind::SlsCharacteristic)
        .max_by(|a, b| a.q_ed_line.abs().partial_cmp(&b.q_ed_line.abs()).unwrap_or(std::cmp::Ordering::Equal))
        .expect("SLS characteristic combo");
    let qp = combos.iter().find(|c| c.kind == ComboKind::SlsQuasiPermanent).expect("SLS QP combo");
    assert!(
        freq.q_ed_line.abs() + 1e-9 < char.q_ed_line.abs(),
        "frequent (ψ₁) line load must be below characteristic (q_freq={}, q_char={})",
        freq.q_ed_line,
        char.q_ed_line
    );
    assert!((freq.q_ed_line - qp.q_ed_line).abs() > 1e-6, "frequent must differ from quasi-permanent");

    let report = evaluate_structure(&En1995Snapshot { annex: AnnexChoice::De, ..snap.clone() });
    let wfreq = report.checks.iter().find(|c| c.id.contains("7.2.wfreq")).expect("SLS frequent deflection check");
    assert!(wfreq.computed.value > 0.0);
    assert_eq!((wfreq.status, wfreq.utilization, wfreq.limit.value), (CheckStatus::Info, 0.0, 0.0), "7.2 gives no limit for the frequent combination");
    let id = wfreq.id.clone();
    let deflection_a = wfreq.computed.value;

    snap.members[0].actions.iter_mut().find(|a| a.kind == semio_s_artifact_norm_en1995_model::ActionKind::Imposed).expect("imposed").category = semio_s_artifact_norm_en1995_model::ImposedCategory::E;
    let deflection_e = check(&evaluate_structure(&En1995Snapshot { annex: AnnexChoice::De, ..snap.clone() }), &id).computed.value;
    assert!(deflection_e > deflection_a, "ψ₁ category A→E raises the frequent deflection");

}


fn catalogue_fixture() -> serde_json::Value {
    let path = family_any_dir().join("🧪️tests").join("🧫️fixtures").join("📇️catalogue").join("🔣️.json");
    serde_json::from_str(&std::fs::read_to_string(path).expect("catalogue fixture")).expect("catalogue json")
}

fn case_of(entry: &serde_json::Value) -> Case {
    let c = &entry["case"];
    let annex = if c["annex"].as_str() == Some("De") { AnnexChoice::De } else { AnnexChoice::En };
    let mut case = Case::new("fixture", annex);
    for (k, v) in c["num"].as_object().unwrap() {
        case = case.with_n(k, v.as_f64().unwrap());
    }
    for (k, v) in c["text"].as_object().unwrap() {
        case = case.with_s(k, v.as_str().unwrap());
    }
    case
}

fn oracle_catalogue(input: &serde_json::Value) -> serde_json::Value {
    oracle_mode("--catalogue", input)
}

fn oracle_mode(flag: &str, input: &serde_json::Value) -> serde_json::Value {
    use std::io::Write;
    let mut child = semio_s_plugin_norm_compliance::python_oracle::command()
        .arg(oracle_script())
        .arg(flag)
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .spawn()
        .unwrap_or_else(|e| panic!("oracle spawn failed: {e}"));
    child.stdin.as_mut().unwrap().write_all(input.to_string().as_bytes()).unwrap();
    let output = child.wait_with_output().unwrap();
    assert!(output.status.success(), "catalogue oracle stderr={}", String::from_utf8_lossy(&output.stderr));
    serde_json::from_slice(&output.stdout).expect("oracle json")
}

/// 🔮️ Compares every outcome the oracle gives for the cases of a catalogue with ours to 1 % and returns their number.
fn compared_outcomes(fixture: &serde_json::Value) -> usize {
    let oracle = oracle_catalogue(fixture);
    let rows = fixture["cases"].as_array().unwrap();
    let expected = oracle["cases"].as_array().unwrap();
    assert_eq!(rows.len(), expected.len());
    let mut compared = 0;
    for (row, exp) in rows.iter().zip(expected) {
        let id = row["entry"].as_str().unwrap();
        let outcomes = evaluate_outcomes(id, &case_of(row)).unwrap_or_else(|e| panic!("{id}: {e}"));
        for (key, value) in exp["values"].as_object().unwrap() {
            let o = outcomes.iter().find(|o| &o.key == key).unwrap_or_else(|| panic!("{id}: outcome {key} missing"));
            let rust = if o.mode == Mode::Info { o.capacity } else { o.utilization() };
            let py = value.as_f64().unwrap();
            let rel = (rust - py).abs() / py.abs().max(rust.abs()).max(1e-12);
            assert!(rel <= 0.01, "{id}/{key}: rust={rust} python={py} rel={rel}");
            compared += 1;
        }
    }
    compared
}

#[test]
fn catalogue_matches_independent_python_oracle_within_one_percent() {
    let compared = compared_outcomes(&catalogue_fixture());
    assert!(compared >= 30, "only {compared} values compared");
}

#[test]
fn the_stabilising_load_and_force_of_t_95_follow_en_1995_1_1_expressions_9_35_and_9_37() {
    let value = |case: Case, key: &str| evaluate_outcomes("T-95", &case).expect("T-95").iter().find(|o| o.key == key).map(|o| o.capacity).expect("outcome");
    for annex in [AnnexChoice::En, AnnexChoice::De] {
        let glulam = Case::new("t95", annex).with_n("l_m", 6.0).with_n("n_braced", 4.0).with_n("n_d", 5_000.0).with_s("product", "glulam");
        assert!((value(glulam.clone(), "q_d") - 4.0 * 5_000.0 / (30.0 * 6.0)).abs() < 1e-9);
        assert!((value(glulam, "f_d") - 5_000.0 / 80.0).abs() < 1e-9, "F_d belongs to one member, not to the sum");
        let solid = Case::new("t95", annex).with_n("l_m", 20.0).with_n("n_braced", 4.0).with_n("n_d", 5_000.0).with_s("product", "solid");
        assert!((value(solid.clone(), "q_d") - (15.0_f64 / 20.0).sqrt() * 4.0 * 5_000.0 / (30.0 * 20.0)).abs() < 1e-9);
        assert!((value(solid.clone(), "f_d") - 5_000.0 / 50.0).abs() < 1e-9);
        let single = Case::new("t95", annex).with_n("l_m", 20.0).with_n("n_braced", 1.0).with_n("n_d", 20_000.0).with_s("product", "solid");
        assert!((value(single, "q_d") - value(solid.clone(), "q_d")).abs() < 1e-9, "n N_d decides q_d");
        assert!(evaluate_outcomes("T-95", &Case::new("t95", annex).with_n("l_m", 20.0).with_n("n_d", 5_000.0)).is_err(), "the number of braced members is a required input");
    }
}

#[test]
fn the_size_factor_of_solid_timber_follows_the_density_limit_of_en_1995_1_1_3_2_3_and_not_the_wood_type() {
    let kh = |class: &str| evaluate_outcomes("T-05", &Case::new("kh", AnnexChoice::En).with_s("class", class).with_n("h", 100.0)).expect("T-05").iter().find(|o| o.key == "k_h").map(|o| o.capacity).expect("k_h");
    assert!((kh("C24") - 1.5_f64.powf(0.2)).abs() < 1e-12);
    assert!((kh("D35") - 1.5_f64.powf(0.2)).abs() < 1e-12, "a hardwood class with a characteristic density up to 700 kg/m3 has the size factor");
    assert!((kh("D60") - 1.5_f64.powf(0.2)).abs() < 1e-12, "700 kg/m3 itself is inside the limit");
    assert_eq!(kh("D70"), 1.0, "D70 (800 kg/m3) is above the limit");
}

#[test]
fn the_size_factor_flips_at_the_registry_density_limit_of_700_kg_per_m3_without_any_flag() {
    use semio_s_artifact_norm_en1995_model::TimberProduct;
    let limit = semio_s_plugin_norm_compliance::ndp_common("ndp.en1995.kh.density-limit");
    assert_eq!(limit, 700.0);
    let inside = (150.0_f64 / 100.0).powf(0.2);
    assert!((size_factor_kh(TimberProduct::Solid, 350.0, 100.0, 0.12) - inside).abs() < 1e-12);
    assert!((size_factor_kh(TimberProduct::Solid, limit, 100.0, 0.12) - inside).abs() < 1e-12, "exactly 700 kg/m3 is inside the limit");
    assert_eq!(size_factor_kh(TimberProduct::Solid, limit + 0.1, 100.0, 0.12), 1.0, "just above 700 kg/m3 has no size factor");
    assert_eq!(size_factor_kh(TimberProduct::Solid, 800.0, 100.0, 0.12), 1.0);
    assert!((size_factor_kh(TimberProduct::Glulam, 800.0, 300.0, 0.12) - 2.0_f64.powf(0.1)).abs() < 1e-12, "the limit only concerns solid timber");
}

#[test]
fn registry_covers_every_catalogue_id() {
    let ids: BTreeSet<&str> = registry().iter().map(|e| e.id).collect();
    let expected = [
        "T-01", "T-02", "T-03", "T-04", "T-05", "T-06", "T-10", "T-11", "T-12", "T-13", "T-14", "T-15", "T-16", "T-17", "T-18", "T-20", "T-21", "T-22", "T-23", "T-24", "T-30", "T-31", "T-32", "T-33", "T-45", "T-46", "T-50", "T-60", "T-61", "T-62", "T-63", "T-64", "T-65", "T-66", "T-70", "T-71", "T-72", "T-73", "T-74", "T-75", "T-76", "T-77", "T-78", "T-79", "T-80", "T-81", "T-82", "T-83", "T-90", "T-91", "T-92", "T-93", "T-94", "T-95", "T-96", "T-97", "T-98", "T-100", "T-101", "T-102", "T-103", "T-104", "T-105", "T-120", "T-121", "T-122", "T-123", "T-124",
    ];
    for id in expected {
        assert!(ids.contains(id), "catalogue entry {id} missing");
    }
}

#[test]
fn every_entry_reports_missing_inputs_instead_of_panicking() {
    for e in registry() {
        let results = evaluate_case(e.id, &Case::new("empty", AnnexChoice::De));
        assert_eq!(results.len(), 1, "{}", e.id);
        assert_eq!(results[0].status, CheckStatus::UnverifiedBasis, "{}", e.id);
        assert!(results[0].remedies.iter().any(|remedy| remedy.target.path.starts_with("cases[id=empty].")), "{}", e.id);
    }
}

#[test]
fn spec_example_e2_column_buckling_kc_is_0_28457() {
    let case = Case::new("e2", AnnexChoice::De).with_s("situation", "persistent").with_s("class", "C24").with_s("duration", "medium").with_n("sc", 2.0).with_n("b", 100.0).with_n("h", 100.0).with_n("lef_y", 3000.0).with_n("lef_z", 3000.0).with_n("n_c", 36_770.0).with_n("m_y", 0.0).with_n("m_z", 0.0);
    let out = evaluate_outcomes("T-20", &case).unwrap();
    assert!((out[0].utilization() - 1.0).abs() < 2e-3, "N_Rd must be 36.77 kN, got {}", out[0].utilization());
    assert!((kc_factor(1.7622, 0.2) - 0.28457).abs() < 1e-4);
}

#[test]
fn spec_example_e6_johansen_mode_c_governs_for_m12_in_c24() {
    let case = Case::new("e6", AnnexChoice::En).with_s("class", "C24").with_s("duration", "medium").with_s("kind", "bolt").with_n("d", 12.0).with_n("t1", 60.0).with_n("t2", 60.0).with_n("f_u", 400.0).with_n("sc", 1.0).with_n("alpha1_deg", 0.0).with_n("alpha2_deg", 0.0).with_s("class_2", "C24").with_s("panel", "timber").with_s("panel_2", "timber").with_s("wood", "softwood").with_n("f_ax_rk", 0.0).with_n("n_ef", 1.0);
    let out = evaluate_outcomes("T-71", &case).unwrap();
    let rk = out.iter().find(|o| o.key == "f_v_rk").unwrap().capacity;
    let rd = out.iter().find(|o| o.key == "f_v_rd").unwrap().capacity;
    assert!((rk - 7532.0).abs() < 2.0 && (rd - 4635.0).abs() < 2.0, "rk={rk} rd={rd}");
}

#[test]
fn johansen_mode_c_uses_t2_over_t1_for_unequal_thicknesses() {
    let fh = 25.0;
    let thin_main = modes_tt_single(40.0, 100.0, 12.0, fh, fh, 76_745.0, 0.0, 0.25);
    let c = thin_main.iter().find(|m| m.0 == "c").unwrap().1;
    let r = 100.0_f64 / 40.0;
    let expected = fh * 40.0 * 12.0 / 2.0 * ((1.0 + 2.0 * (1.0 + r + r * r) + r * r).sqrt() - (1.0 + r));
    assert!((c - expected).abs() < 1e-6, "mode c {c} vs {expected}");
}

#[test]
fn every_nail_and_a_screw_across_its_axis_take_the_spacings_of_a_nail_that_is_not_predrilled() {
    let nail = spacing_table("nail", 6.0, 30.0, 350.0);
    for kind in ["nail_square", "nail_other", "screw"] {
        assert_eq!(spacing_table(kind, 6.0, 30.0, 350.0), nail, "{kind}");
    }
    assert!(nail.iter().zip(spacing_table("dowel", 6.0, 30.0, 350.0)).any(|(nail, dowel)| nail.1 > dowel.1));
}

#[test]
fn nail_end_distance_at_zero_degrees_is_fifteen_diameters() {
    let table = spacing_table("nail", 4.0, 0.0, 350.0);
    let a3t = table.iter().find(|r| r.0 == "a3t").unwrap().1;
    assert!((a3t - 60.0).abs() < 1e-9);
}

#[test]
fn gamma_m_is_1_3_in_the_german_annex_and_per_product_in_en_and_k_cr_is_one_for_lvl() {
    use semio_s_artifact_norm_en1995_model::TimberProduct::{Glulam, Lvl, Solid};
    let de = AnnexParams::de();
    assert!((de.gamma_m(Solid) - 1.3).abs() < 1e-12 && (de.gamma_m(Glulam) - 1.3).abs() < 1e-12 && (de.gamma_m(Lvl) - 1.3).abs() < 1e-12);
    let en = AnnexParams::en();
    assert!((en.gamma_m(Glulam) - 1.25).abs() < 1e-12 && (en.gamma_m(Lvl) - 1.2).abs() < 1e-12);
    assert!((de.k_cr(Lvl, 4.5e6) - 1.0).abs() < 1e-12);
}

#[test]
fn final_deflection_applies_psi2_to_the_variable_part_only() {
    let case = Case::new("w", AnnexChoice::De).with_s("class", "C24").with_n("sc", 1.0).with_n("l", 4000.0).with_n("b", 100.0).with_n("h", 200.0).with_n("load_g", 1.0).with_n("load_q", 1.0).with_n("psi_2", 0.3).with_n("w_q2", 0.0).with_n("w_c", 0.0).with_n("limit_divisor", 300.0).with_s("load_case", "udl_ss").with_n("limit_fin_divisor", 150.0).with_n("limit_net_divisor", 200.0);
    let inst = evaluate_outcomes("T-60", &case).unwrap();
    let wg = inst[0].capacity * 1e3;
    let wq = inst[1].demand * 1e3;
    let fin = evaluate_outcomes("T-61", &case).unwrap();
    let expected = wg * 1.6 + wq * (1.0 + 0.3 * 0.6);
    assert!((fin[0].demand * 1e3 - expected).abs() < 1e-9);
}

#[test]
fn unverified_strength_rows_are_flagged_and_pinned_fixtures_are_exact() {
    assert!(strength_row("C24").unwrap().verified);
    for name in ["C16", "C30"] {
        assert!(strength_row(name).unwrap().verified, "{name} is the row of EN 338:2016 Table 1 of the library");
    }
    for name in ["GL24H", "GL28H", "GL32H"] {
        assert!(!strength_row(name).unwrap().verified, "{name} has no independent source and awaits the print");
    }
    let c24 = strength_row("C24").unwrap();
    assert!((c24.f_t_0_k - 14.5).abs() < 1e-12 && (c24.f_t_90_k - 0.4).abs() < 1e-12 && (c24.e_90_mean - 370.0).abs() < 1e-12);
    let gl24 = strength_row("GL24h").unwrap();
    assert!((gl24.f_t_0_k - 19.2).abs() < 1e-12 && (gl24.f_c_90_k - 2.5).abs() < 1e-12 && (gl24.g_mean - 650.0).abs() < 1e-12);
    let c30 = strength_row("C30").unwrap();
    assert!((c30.f_t_0_k - 19.0).abs() < 1e-12 && (c30.f_c_0_k - 24.0).abs() < 1e-12);
    assert!((strength_row("C16").unwrap().f_t_0_k - 8.5).abs() < 1e-12);
}

#[test]
fn strength_kmod_and_kdef_tables_come_from_the_shared_registry() {
    drain_ndp_reads();
    let c24 = strength_row("C24").unwrap();
    let reads = drain_ndp_reads();
    assert_eq!(reads.len(), 12);
    assert!(reads.iter().all(|id| id.starts_with("ndp.en1995.strength.c24.")));
    assert!(c24.verified && strength_row("C20").unwrap().verified && strength_row("D30").unwrap().verified && !strength_row("GL20h").unwrap().verified);
    assert_eq!(k_mod_for("solid", 1, LoadDuration::Permanent), Some(0.6));
    assert_eq!(k_mod_for("osb3", 2, LoadDuration::Long), Some(0.4));
    assert_eq!(k_mod_for("osb3", 3, LoadDuration::Long), None);
    assert_eq!(k_mod_for("unknown", 1, LoadDuration::Long), None);
    assert_eq!(k_def_for("plywood-636-3", 3), Some(2.5));
    assert_eq!(k_def_for("plywood-636-1", 2), None);
    assert!(drain_ndp_reads().iter().any(|id| id.starts_with("ndp.en1995.kdef.")));
    assert!(!semio_s_plugin_norm_compliance::ndp_is_verified("ndp.en1995.kmod.solid.sc1.permanent") && !semio_s_plugin_norm_compliance::ndp_is_verified("ndp.en1995.kdef.solid.sc1"), "k_mod and k_def have no independent source yet");
}

#[test]
fn clt_gamma_method_equals_shear_analogy_for_three_layers() {
    let (ei, gamma, _) = clt_gamma(&[(30.0, true), (40.0, false), (30.0, true)], 11_000.0, 50.0, 4000.0);
    assert!(gamma[0] > 0.0 && gamma[0] < 1.0 && gamma[1] == 0.0);
    let (z, e) = (70.0_f64, 11_000.0_f64);
    let b = e * 30.0 * z * z / 2.0;
    let s = 50.0 * z * z / 40.0;
    let analogy = 2.0 * e * 30.0_f64.powi(3) / 12.0 + b / (1.0 + b * std::f64::consts::PI.powi(2) / (s * 4000.0 * 4000.0));
    assert!((ei - analogy).abs() / analogy < 1e-9);
}

#[semio_framework_async_macros::async_test]
async fn member_checks_emit_stations_along_the_length_that_follow_the_closed_forms() {
    let report = report_of(&En1995Snapshot::compliant_building_beam());
    for id in ["en1995.6.1.6.bending.beam-B1", "en1995.6.1.7.shear.beam-B1", "en1995.7.2.wfin.beam-B1"] {
        let c = check(&report, id);
        assert!(c.stations_consistent(), "{id}");
        assert_eq!(c.stations.len(), 11, "{id}");
        assert!(c.station_field.is_empty());
    }
    let bending = check(&report, "en1995.6.1.6.bending.beam-B1");
    let mid = bending.stations.iter().find(|s| (s.at[0] - 0.5).abs() < 1e-12).expect("mid");
    assert!((mid.utilization - bending.utilization).abs() < 1e-9);
    let quarter = bending.stations.iter().find(|s| (s.at[0] - 0.2).abs() < 1e-12).expect("fifth");
    assert!(quarter.utilization < mid.utilization && quarter.utilization > 0.5 * mid.utilization);
    let shear = check(&report, "en1995.6.1.7.shear.beam-B1");
    assert!((shear.stations[0].utilization - shear.utilization).abs() < 1e-9);
}

#[semio_framework_async_macros::async_test]
async fn row_shares_sum_to_one_and_peak_at_the_inverse_effective_number() {
    for (n, n_ef) in [(3, 2.4), (5, 3.2), (10, 6.0)] {
        let shares = row_shares(n, n_ef);
        assert!((shares.iter().sum::<f64>() - 1.0).abs() < 1e-12);
        let peak = shares.iter().copied().fold(0.0, f64::max);
        assert!((peak - 1.0 / n_ef).abs() < 1e-9, "n={n}");
        assert!((shares[0] - shares[n - 1]).abs() < 1e-12);
    }
    assert!(row_shares(2, 1.7).iter().all(|w| (w - 0.5).abs() < 1e-12), "two fasteners share by symmetry");
    assert!(row_shares(4, 4.0).iter().all(|w| (w - 0.25).abs() < 1e-9));
}

#[semio_framework_async_macros::async_test]
async fn fire_and_fastener_stations_have_their_own_fields() {
    for (name, snap) in bundled_examples() {
        let report = report_of(&snap);
        for c in &report.checks {
            assert!(c.stations_consistent(), "{name}: {}", c.id);
            if c.id.starts_with("en1995.1-2.4.fire.") {
                assert_eq!(c.station_field, "fire-time");
                assert!(c.stations.windows(2).all(|w| w[1].utilization >= w[0].utilization - 1e-12));
            }
            if c.id.contains(".johansen.") {
                assert_eq!(c.station_field, "fastener-force");
                assert!(c.stations.iter().all(|s| s.at.len() == 2));
            }
        }
    }
}

/// 🔮️ EN 1995 third-party oracle cases: the shared harness recomputes every blessed case in `🧪️tests/🧫️fixtures/🔮️oracle-cases` with the registered libraries and fails on any mismatch beyond the tolerance profile or between libraries.
#[test]
fn third_party_libraries_reproduce_the_blessed_oracle_cases() {
    let verified = semio_s_plugin_norm_compliance::python_oracle::verify_cases_above(env!("CARGO_MANIFEST_DIR"));
    assert!(verified >= 24, "expected at least 24 verified oracle cases, got {verified}");
}

/// 📇️ A document case is evaluated through its catalogue entry, listed under `cases[id=…]` and follows an edit of its numeric input.
#[test]
fn document_cases_are_checked_and_follow_their_inputs() {
    let mut snap = En1995Snapshot::compliant_building_beam();
    let k_ser = |snap: &En1995Snapshot| {
        let report = report_of(snap);
        let check = report.checks.iter().find(|c| c.id == "en1995.t-83.k_ser.case-kser").expect("k_ser of case-kser");
        assert_eq!((check.subject.path.as_str(), check.status), ("cases[id=case-kser]", CheckStatus::Info));
        check.computed.value
    };
    let before = k_ser(&snap);
    assert!((before - 420.0_f64.powf(1.5) * 12.0 / 23.0).abs() / before < 1e-9, "K_ser = rho_m^1.5 d / 23 (N/mm) = {before}");
    snap.cases[0].numbers[0].value = 16.0;
    assert!((k_ser(&snap) / before - 16.0 / 12.0).abs() < 1e-9, "K_ser is proportional to the dowel diameter");
}

/// 🧮️ Incomplete case inputs yield one result without a verdict naming the missing key, never a panic.
#[test]
fn a_case_without_its_inputs_reports_the_missing_key() {
    let mut snap = En1995Snapshot::compliant_building_beam();
    snap.cases[0].numbers.clear();
    let report = report_of(&snap);
    let check = report.checks.iter().find(|c| c.id.ends_with(".input.case-kser")).expect("input result");
    assert_eq!(check.status, CheckStatus::UnverifiedBasis);
}

/// 🧩️ Equations 6.10a and 6.10b (ξ = 0.85) are selectable and never govern more than 6.10 for the building example.
#[test]
fn uls_equations_6_10_a_and_b_are_selectable() {
    let plain = En1995Snapshot::compliant_building_beam();
    let mut ab = plain.clone();
    ab.uls_equation = semio_s_artifact_norm_en1995_model::UlsEquation::Eq610ab;
    let combos = enumerate_combos(&plain.members[0], &AnnexParams::de().with_uls_equation(semio_s_artifact_norm_en1995_model::UlsEquation::Eq610ab)).into_iter().map(|c| c.id).collect::<Vec<_>>();
    assert!(combos.contains(&"uls.6.10a".to_string()) && combos.contains(&"uls.6.10b.lead.q".to_string()), "{combos:?}");
    assert!(!enumerate_combos(&plain.members[0], &AnnexParams::de()).iter().any(|c| c.id == "uls.6.10a"));
    let util = |s: &En1995Snapshot| check(&report_of(s), "en1995.6.1.6.bending.beam-B1").utilization;
    assert!(util(&ab) <= util(&plain) + 1e-12, "6.10a/b {} vs 6.10 {}", util(&ab), util(&plain));
    assert!(util(&ab) < util(&plain), "xi < 1 must lower the permanent part of the leading combination");
}

/// 🪢 M_crit is computed from the section, the span and the restraint spacing: halving the spacing doubles it and the exact 6.31 stress matches the independent closed form with G_0,05 = 650 · 10.5/12.6 N/mm² of GL28h.
#[test]
fn critical_moment_is_computed_from_geometry() {
    let mut member = En1995Snapshot::compliant_building_beam().members.remove(0);
    let props = properties_for_class("GL28h").expect("class");
    let (e, g) = (10.5e9, 650.0e6 * 10.5 / 12.6);
    member.lateral_restraint_spacing_m = 2.0;
    let full = effective_m_crit_nm(&member, &props);
    member.lateral_restraint_spacing_m = 1.0;
    assert!((effective_m_crit_nm(&member, &props) / full - 2.0).abs() < 1e-9);
    let (b, h, lef) = (member.b_m, member.h_m, 1.0);
    let itor = h * b.powi(3) * (1.0 / 3.0 - 0.21 * b / h * (1.0 - b.powi(4) / (12.0 * h.powi(4))));
    let sigma = std::f64::consts::PI * (e * (h * b.powi(3) / 12.0) * g * itor).sqrt() / (lef * b * h * h / 6.0);
    assert!((effective_m_crit_nm(&member, &props) / (sigma * b * h * h / 6.0) - 1.0).abs() < 1e-9);
}

mod design_case_bridge {
    use super::*;
    use semio_s_artifact_norm_en1995_model::{CaseNumber, CaseRow, CaseText};
    use semio_s_plugin_norm_compliance::design_case::{declared, issues, search, seed, CaseCatalogue, DesignCase};

    fn bending(id: &str, m_y: f64) -> CaseRow {
        CaseRow {
            id: id.into(),
            label_en: "Girder bending".into(),
            label_de: "Trägerbiegung".into(),
            entry_id: "T-14".into(),
            numbers: [("m_y", m_y), ("m_z", 0.0), ("b", 200.0), ("h", 400.0), ("sc", 1.0)].into_iter().map(|(id, value)| CaseNumber { id: id.into(), value }).collect(),
            texts: vec![CaseText { id: "class".into(), value: "GL24h".into() }, CaseText { id: "duration".into(), value: "medium".into() }, CaseText { id: "situation".into(), value: "persistent".into() }],
        }
    }

    #[test]
    fn the_truss_and_bracing_detail_inputs_are_declared_and_the_demo_cases_carry_them_without_issues() {
        for (id, keys) in [("T-95", ["n_braced", "kind", "span", "height", "bays", "chord_b", "chord_h", "web_b", "web_h"].as_slice()), ("T-96", ["n_braced", "kind", "spacing", "member_b", "member_h", "brace_b", "brace_h"].as_slice())] {
            let entry = En1995Cases::entries().into_iter().find(|e| e.id == id).expect("entry");
            for key in keys {
                assert!(entry.inputs.contains(key), "{id} declares {key}");
            }
            let row = catalogue_demo_cases().into_iter().find(|c| c.entry_id == id).expect("demo case");
            let case = DesignCase::from(&row);
            assert!(issues::<En1995Cases>(&entry, &case.values).is_empty(), "{id}");
            assert!(keys.iter().filter(|k| **k != "kind").all(|k| case.values.numbers.contains_key(*k)), "{id}: every detail number has a demo value");
        }
    }

    #[test]
    fn a_duplicate_case_number_is_filed_under_its_case_and_two_cases_may_repeat_a_key() {
        let mut snap = En1995Snapshot::compliant_building_beam();
        let mut first = bending("c1", 40e6);
        first.numbers.push(CaseNumber { id: "b".into(), value: 200.0 });
        snap.cases = vec![first, bending("c2", 40e6)];
        snap.cases[1].numbers.push(CaseNumber { id: "b".into(), value: 200.0 });
        let report = report_of(&snap);
        let fails: Vec<_> = report.checks.iter().filter(|c| c.id.contains("integrity.duplicate.caseNumbers") && c.status == CheckStatus::Fail).collect();
        assert_eq!(fails.iter().map(|c| (c.id.as_str(), c.subject.entity_id.as_str())).collect::<Vec<_>>(), vec![("en1995.integrity.duplicate.caseNumbers.c1.b", "c1"), ("en1995.integrity.duplicate.caseNumbers.c2.b", "c2")]);
        assert!(fails[0].explanation.en.contains("“Width b” is entered 2 times in case 'c1'") && fails[0].explanation.de.contains("„Breite b“ ist im Fall 'c1' 2-mal eingegeben"), "{:?}", fails[0].explanation);
    }

    #[test]
    fn every_declared_input_of_every_entry_has_a_typed_vocabulary_row() {
        for entry in En1995Cases::entries() {
            assert_eq!(declared::<En1995Cases>(&entry).len(), entry.inputs.len(), "{}", entry.id);
        }
        let mut seen = BTreeSet::new();
        for row in case_inputs::VOCABULARY {
            assert!(seen.insert((row.key, row.scope)), "duplicate vocabulary row {} {}", row.key, row.scope);
            assert!(!row.en.is_empty() && !row.de.is_empty(), "{}", row.key);
            assert!(row.kind != semio_s_plugin_norm_compliance::design_case::InputKind::Choice || !row.choices.is_empty(), "{}", row.key);
        }
    }

    #[test]
    fn strength_class_choices_are_exactly_the_tabulated_classes() {
        let class = semio_s_plugin_norm_compliance::design_case::spec::<En1995Cases>("T-14", "class").expect("class row");
        let values: Vec<&str> = class.choices.iter().map(|c| c.value).collect();
        assert_eq!(values, strength_class_options());
        assert!(["T14", "T22", "T30"].iter().all(|name| values.contains(name) && !strength_row(name).expect(name).verified && semio_s_artifact_norm_en1995_model::StrengthClass::from_id(name).is_some_and(|class| class.id() == *name)));
    }

    #[test]
    fn seeded_cases_of_all_entries_have_no_input_issue() {
        for entry in En1995Cases::entries() {
            let case = seed::<En1995Cases>(&entry, "seed");
            assert!(issues::<En1995Cases>(&entry, &case.values).is_empty(), "{}", entry.id);
            assert!(evaluate_design_case(&case, AnnexChoice::De).iter().all(|r| !r.id.starts_with("case.")), "{}", entry.id);
        }
    }

    #[test]
    fn search_finds_entries_by_clause_part_and_both_languages() {
        let all = En1995Cases::entries();
        let ids = |query: &str| search(&all, query).iter().map(|e| e.id).collect::<Vec<_>>();
        assert_eq!(ids("t-14"), ["T-14"]);
        assert!(ids("6.1.6").contains(&"T-14"));
        assert!(ids("biegung").contains(&"T-14"));
        assert!(ids("bending").contains(&"T-14"));
        assert!(ids("fire").iter().any(|id| id.starts_with("T-10")));
        assert_eq!(ids("").len(), all.len());
    }

    #[test]
    fn a_failing_document_case_reports_clause_utilisation_and_a_sizing_remedy_on_its_row() {
        let mut snap = En1995Snapshot::empty(AnnexChoice::De);
        snap.cases = vec![bending("ok", 20.0e6), bending("over", 900.0e6)];
        let report = evaluate_structure(&snap);
        let over: Vec<_> = report.checks.iter().filter(|c| c.subject.entity_id == "over").collect();
        assert!(!over.is_empty());
        assert!(over.iter().all(|c| c.subject.path == "cases[id=over]" && c.clause.to_string().contains("6.1.6")));
        let worst = over.iter().max_by(|a, b| a.utilization.total_cmp(&b.utilization)).unwrap();
        assert_eq!(worst.status, CheckStatus::Fail);
        let remedy = worst.remedies.first().expect("sizing remedy");
        assert_eq!((remedy.bound, remedy.target.path.as_str()), (RemedyBound::AtLeast, "cases[id=over].numbers[id=b].value"));
        assert!((remedy.required.value / remedy.current.value - worst.utilization).abs() < 1e-9);
        assert!(report.checks.iter().filter(|c| c.subject.entity_id == "ok").all(|c| c.status != CheckStatus::Fail));
    }

    #[test]
    fn invalid_inputs_of_a_document_case_fail_with_a_remedy() {
        let mut bad = bending("bad", 20.0e6);
        bad.texts[0].value = "GL99z".into();
        bad.numbers.push(CaseNumber { id: "not_in_the_vocabulary".into(), value: 1.0 });
        let results = evaluate_case_row(AnnexChoice::De, &bad);
        let class = results.iter().find(|r| r.id.ends_with(".class")).expect("choice issue");
        assert_eq!((class.status, class.remedies[0].bound), (CheckStatus::Fail, RemedyBound::OneOf));
        assert!(class.remedies[0].options.iter().any(|o| o == "GL24h"));
        assert!(results.iter().any(|r| r.id.ends_with(".not_in_the_vocabulary") && r.status == CheckStatus::Fail));
    }

    #[test]
    fn the_neutral_case_roundtrips_the_document_rows() {
        let case: DesignCase = DesignCase::from(&bending("c", 1.0));
        assert_eq!(case.values.numbers.get("b"), Some(&200.0));
        assert_eq!(case.values.texts.get("class").map(String::as_str), Some("GL24h"));
        assert_eq!((case.label_en.as_str(), case.entry_id.as_str()), ("Girder bending", "T-14"));
    }
}

#[test]
fn independent_oracle_accepts_the_design_case_vocabulary_and_registry() {
    let script = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../../../🔮️oracles/🗂️design-case/🐍️.py");
    let output = semio_s_plugin_norm_compliance::python_oracle::run_ok(&script, &[], None);
    let answer: serde_json::Value = serde_json::from_slice(&output.stdout).expect("oracle json");
    assert!(answer["entries"].as_u64().unwrap_or(0) >= 67);
    assert_eq!(answer["rows"].as_u64(), Some(semio_s_artifact_norm_en1995_schema::checks::timber::case_inputs::VOCABULARY.len() as u64));
}

#[test]
fn reduced_properties_follow_the_perimeter_over_area_of_the_residual_section() {
    let r = reduced_properties(200.0, 400.0, [1.0, 1.0, 0.0, 1.0], 0.7, 60.0);
    assert!((r.b - 116.0).abs() < 1e-9 && (r.h - 358.0).abs() < 1e-9);
    assert!((r.ratio - 832.0 / 41528.0 * 1e3).abs() < 1e-9);
    assert!((r.k_bend - (1.0 - r.ratio / 200.0)).abs() < 1e-12 && (r.k_comp - (1.0 - r.ratio / 125.0)).abs() < 1e-12 && (r.k_ten - (1.0 - r.ratio / 330.0)).abs() < 1e-12);
    let early = reduced_properties(200.0, 400.0, [1.0, 1.0, 0.0, 1.0], 0.7, 10.0);
    assert!(early.k_bend > r.k_bend && early.k_bend < 1.0, "linear in time below 20 min");
    assert_eq!(reduced_properties(100.0, 100.0, [1.0; 4], 0.7, 120.0).area, 0.0);
}

#[test]
fn clt_char_accelerates_after_fall_off_and_matches_the_hand_integration() {
    let layers = [30.0; 5];
    let (plain, _) = clt_char_depth(&layers, 0.65, 90.0, false, 2.0, 25.0);
    assert!((plain - 58.5).abs() < 1e-9);
    let (depth, times) = clt_char_depth(&layers, 0.65, 90.0, true, 2.0, 25.0);
    assert!((times[0] - 30.0 / 0.65).abs() < 1e-9, "first glue line");
    assert!((times[1] - (30.0 / 0.65 + 25.0 / 1.3 + 5.0 / 0.65)).abs() < 1e-9, "second glue line after 25 mm at twice the rate");
    assert!((depth - (60.0 + 1.3 * (90.0 - times[1]))).abs() < 1e-9, "{depth}");
    assert!(depth > plain);
    let (same, _) = clt_char_depth(&layers, 0.65, 40.0, true, 2.0, 25.0);
    assert!((same - 26.0).abs() < 1e-9, "before the first glue line fall-off changes nothing");
}

#[test]
fn clt_char_ends_for_thicknesses_whose_protected_depth_is_rounded() {
    let layers = [35.1, 20.0, 33.4, 35.1, 33.4];
    let (depth, times) = clt_char_depth(&layers, 0.7, 120.0, true, 2.0, 25.0);
    let first = 35.1 / 0.7;
    let second = first + 20.0 / 1.4;
    let third = second + 25.0 / 1.4 + 8.4 / 0.7;
    assert!([first, second, third].iter().zip(&times).all(|(hand, time)| (hand - time).abs() < 1e-9) && times.len() == 3, "{times:?}");
    assert!((depth - (88.5 + 25.0 + 0.7 * (120.0 - third - 25.0 / 1.4))).abs() < 1e-9, "{depth}");
    for step in 0..2000 {
        let layers = [20.0 + 0.01 * f64::from(step), 33.3, 20.0 + 0.013 * f64::from(step), 42.7, 35.1];
        let (depth, times) = clt_char_depth(&layers, 0.65, 240.0, true, 2.0, 25.0);
        assert!(depth <= layers.iter().sum::<f64>() && times.windows(2).all(|pair| pair[0] < pair[1]), "{layers:?}");
    }
}

#[test]
fn bridge_helpers_reproduce_miner_and_crowd_hand_values() {
    assert!((miner_damage(12.0, 4.0, 10.0, 5e7) - 0.5).abs() < 1e-12);
    assert_eq!((crowd_psi(0.4), crowd_psi(1.2), crowd_psi(2.2)), (0.0, 1.0, 0.0));
    assert!((crowd_psi(1.9) - 0.5).abs() < 1e-12 && (crowd_psi(0.75) - 0.5).abs() < 1e-12);
    let a = crowd_acceleration(30.0, 3.0, 0.8, 1.8, 800.0, 0.03);
    let p = 0.8 * 280.0 * 10.8 * (0.03_f64 / 72.0).sqrt() * 0.75;
    assert!((a - 2.0 * p * 3.0 / (std::f64::consts::PI * 0.03 * 800.0)).abs() < 1e-12);
}

#[test]
fn fire_connection_and_deck_entries_report_the_reduced_load_time_and_staged_losses() {
    let fire = Case::new("c", AnnexChoice::En).with_n("f_v_rk", 8000.0).with_n("t_req", 30.0).with_n("f_fi_d", 3000.0).with_n("f_rd_20", 9000.0).with_n("k_fire", 0.05).with_n("beta_n", 0.8).with_s("side_members", "timber").with_n("n_ef", 1.0).with_n("shear_planes", 1.0);
    let out = evaluate_outcomes("T-104", &fire).unwrap();
    let time = out.iter().find(|o| o.key == "connection_fire_time").unwrap();
    assert!((time.capacity - (3.0_f64).ln() / 0.05).abs() < 1e-9 && time.utilization() > 1.0);
    let deck = Case::new("d", AnnexChoice::En).with_n("sigma_p_0", 1.0).with_n("loss_relax", 0.15).with_n("loss_creep", 0.25).with_n("loss_mc", 0.1);
    let kept = 0.85 * 0.75 * 0.9;
    let out = evaluate_outcomes("T-122", &deck).unwrap();
    assert!((out[0].capacity / 1e6 - kept).abs() < 1e-9);
}

#[test]
fn annex_switch_reads_the_registry_and_changes_only_the_expected_values() {
    use semio_s_artifact_norm_en1995_model::TimberProduct;
    let (en, de) = (AnnexParams::en(), AnnexParams::de());
    assert_eq!((en.w_fin_limit_divisor(), de.w_fin_limit_divisor()), (250.0, 200.0));
    assert_eq!(en.w_inst_limit_divisor(), de.w_inst_limit_divisor());
    assert_eq!((en.gamma_m(TimberProduct::Glulam), de.gamma_m(TimberProduct::Glulam)), (1.25, 1.3));
    assert_eq!(en.gamma_m(TimberProduct::Solid), de.gamma_m(TimberProduct::Solid));
    assert_eq!(en.k_fi(TimberProduct::Solid), de.k_fi(TimberProduct::Solid));
}

#[test]
fn sectionproperties_and_pynite_agree_with_the_gamma_method_the_residual_section_and_the_dynamics() {
    let script = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../../../🔮️oracles/📐️third-party/🐍️.py");
    let output = semio_s_plugin_norm_compliance::python_oracle::run_ok(&script, &[std::ffi::OsStr::new("--check")], None);
    let answer: serde_json::Value = serde_json::from_slice(&output.stdout).expect("third-party json");
    let item = |label: &str| answer["cases"].as_array().unwrap().iter().find(|c| c["label"] == label).unwrap_or_else(|| panic!("case {label}")).clone();
    let num = |c: &serde_json::Value, key: &str| c["case"]["num"][key].as_f64().unwrap_or_else(|| panic!("number {key}"));
    let val = |c: &serde_json::Value, key: &str| c["values"][key].as_f64().unwrap_or_else(|| panic!("value {key}"));
    let close = |ours: f64, theirs: f64, tolerance: f64, what: &str| assert!((ours - theirs).abs() <= tolerance * theirs.abs(), "{what}: ours {ours} library {theirs}");
    for label in ["t-beam", "box-three-parts"] {
        let c = item(label);
        let parts: Vec<Part> = (1..=3)
            .filter(|k| c["case"]["num"].get(format!("b{k}")).is_some())
            .map(|k| {
                let (b, h) = (num(&c, &format!("b{k}")), num(&c, &format!("h{k}")));
                Part { a: num(&c, &format!("a{k}")), i: b * h.powi(3) / 12.0, e: num(&c, &format!("e{k}")), h, s: if k == 2 { 1.0 } else { num(&c, &format!("s{k}")) } }
            })
            .collect();
        let g = gamma_beam(&parts, num(&c, "k"), num(&c, "l"));
        close(g.ei_ef, val(&c, "ei_ef"), 1e-9, label);
        close(g.ei_rigid, val(&c, "ei_rigid"), 1e-9, label);
        close(g.gamma[0], val(&c, "gamma_1"), 1e-12, label);
        assert!((g.a[1] - val(&c, "a_2")).abs() < 1e-9, "{label}: a_2");
    }
    let c = item("t-beam");
    close(5.0 * num(&c, "q_d") * num(&c, "l").powi(4) / (384.0 * val(&c, "ei_ef")), val(&c, "deflection"), 5e-3, "t-beam deflection");
    for label in ["clt-three-layer", "clt-five-layer"] {
        let c = item(label);
        let layers: Vec<(f64, bool)> = (1..=num(&c, "n_layers") as usize).map(|k| (num(&c, &format!("t{k}")), num(&c, &format!("o{k}")) > 0.5)).collect();
        let (rigid, _, _) = clt_gamma(&layers, num(&c, "e"), 1.0e12, num(&c, "l"));
        close(rigid, val(&c, "ei_rigid"), 1e-6, &format!("{label}: a rigid shear layer is the sectionproperties composite"));
        let (flexible, gamma, _) = clt_gamma(&layers, num(&c, "e"), num(&c, "g_r"), num(&c, "l"));
        assert!(val(&c, "ei_separate") < flexible && flexible < val(&c, "ei_rigid"), "{label}: the γ-method lies between the own second moments and the rigid composite");
        assert!(gamma.iter().all(|g| (0.0..=1.0).contains(g)), "{label}: γ_i within [0, 1]");
        let (own, _, _) = clt_gamma(&layers, num(&c, "e"), 1.0e-12, num(&c, "l"));
        close(own, val(&c, "ei_separate"), 1e-5, &format!("{label}: no shear transfer leaves the own second moments"));
    }
    for label in ["three-sided", "early"] {
        let c = item(label);
        let r = reduced_properties(num(&c, "b"), num(&c, "h"), [1.0, 1.0, 0.0, 1.0], num(&c, "beta_n"), num(&c, "t_req"));
        close(r.b, val(&c, "b_r"), 1e-12, label);
        close(r.h, val(&c, "h_r"), 1e-12, label);
        close(r.area, val(&c, "area"), 1e-9, label);
        close(r.b * r.h.powi(3) / 12.0, val(&c, "i_y"), 1e-9, label);
        close(r.ratio, val(&c, "ratio"), 1e-9, label);
        close(r.k_bend, val(&c, "k_mod_fi_bending"), 1e-9, label);
        close(r.k_comp, val(&c, "k_mod_fi_compression"), 1e-9, label);
        close(r.k_ten, val(&c, "k_mod_fi_tension"), 1e-9, label);
    }
    let c = item("strip");
    close(floor_f1(num(&c, "span_m"), num(&c, "ei_l"), num(&c, "mass_kg_m2")), val(&c, "f1"), 1e-3, "strip f1");
    let c = item("girder");
    let f1 = bridge_f1(num(&c, "span_m"), num(&c, "ei_nm2"), num(&c, "mass_kg_m"));
    close(f1, val(&c, "f1"), 1e-3, "girder f1");
    close(single_pedestrian_acceleration(f1, num(&c, "mass_kg_m") * num(&c, "span_m") / 2.0, num(&c, "zeta"), true), val(&c, "a_single"), 1e-9, "girder a");
    let c = item("floor-mode");
    let (lx, ly, ei_l, ei_b, m) = (num(&c, "span_m"), num(&c, "width_m"), num(&c, "ei_l"), num(&c, "ei_b"), num(&c, "mass_kg_m2"));
    close(floor_plate_f1(lx, ly, ei_l, ei_b, m), val(&c, "f1"), 1e-3, "orthotropic floor f1");
    close(m * lx * ly / 4.0, val(&c, "modal_mass"), 1e-3, "modal mass of the first plate mode");
    let zeta = num(&c, "zeta");
    let (v, _) = velocity_response(floor_f1(lx, ei_l, m), lx, ly, m, ei_l, ei_b);
    close(floor_plate_peak_acceleration(lx, ly, ei_l, ei_b, m), 2.0 * std::f64::consts::PI * floor_plate_f1(lx, ly, ei_l, ei_b, m) * v, 1e-12, "heat map peak");
    close(num(&c, "force_n") / (2.0 * zeta * val(&c, "modal_mass")), val(&c, "a_peak"), 1e-9, "resonant footfall acceleration from the library modal mass");
    let shape = c["values"]["phi"].as_array().expect("mode shape grid");
    for (i, row) in shape.iter().enumerate() {
        for (j, library) in row.as_array().expect("row").iter().enumerate() {
            let ours = floor_plate_mode(lx * i as f64 / (shape.len() - 1) as f64, ly * j as f64 / (row.as_array().unwrap().len() - 1) as f64, lx, ly);
            assert!((library.as_f64().unwrap() - ours).abs() < 0.01, "mode shape at node ({i}, {j})");
        }
    }
}

#[test]
fn constants_flagged_from_memory_are_registry_values_cited_by_the_checks_that_use_them() {
    let cited = |entry: &str, case: &Case| evaluate_case(entry, case).into_iter().flat_map(|r| r.ndps().clone()).collect::<BTreeSet<String>>();
    let fire = Case::new("c", AnnexChoice::En).with_s("class", "GL28h").with_n("b", 200.0).with_n("h", 400.0).with_n("t_req", 30.0).with_n("m_fi", 60e6).with_n("face_top", 0.0).with_n("face_left", 1.0).with_n("face_right", 1.0).with_n("face_bottom", 1.0);
    let reduced = cited("T-106", &fire);
    for id in ["bending", "compression", "tension"] {
        assert!(reduced.contains(&format!("ndp.en1995.fire.reduced-{id}-divisor")), "{id}");
    }
    assert!(reduced.contains("ndp.en1995.fire.reduced-time-limit") && reduced.contains("ndp.en1995.k-fi.glulam"));
    let clt = Case::new("c", AnnexChoice::En).with_s("class", "CLT100").with_n("n_layers", 3.0).with_n("t1", 30.0).with_n("o1", 1.0).with_n("t2", 30.0).with_n("o2", 0.0).with_n("t3", 30.0).with_n("o3", 1.0).with_n("t_req", 60.0).with_n("m_fi", 1e6).with_n("fall_off", 1.0);
    let clt_cited = cited("T-107", &clt);
    assert!(clt_cited.contains("ndp.en1995.fire.clt-fall-off-factor") && clt_cited.contains("ndp.en1995.fire.clt-fall-off-protect"));
    let crowd = Case::new("c", AnnexChoice::En).with_s("crowd_model", "setra").with_n("span_m", 24.0).with_n("ei_nm2", 3.0e8).with_n("mass_kg_m", 450.0).with_n("crowd_density", 0.8).with_n("deck_width_m", 3.0).with_n("zeta", 0.015).with_s("comfort", "normal");
    let crowd_cited = cited("T-120", &crowd);
    for id in ["crowd-force", "crowd-factor", "crowd-psi-start", "crowd-psi-full-from", "crowd-psi-full-to", "crowd-psi-end"] {
        assert!(crowd_cited.contains(&format!("ndp.en1995.bridge.{id}")), "{id}");
    }
    let column = Case::new("c", AnnexChoice::En).with_s("class", "C24").with_s("joint", "bolted").with_n("lef", 3000.0).with_n("i_tot", 40.0).with_n("l1", 500.0).with_n("i1", 12.0).with_n("n_parts", 3.0).with_n("n_c", 1e4).with_n("area", 30000.0).with_n("sc", 1.0).with_s("duration", "medium").with_s("situation", "persistent");
    assert!(cited("T-93", &column).contains("ndp.en1995.annex-c.eta.bolted"));
    let connection = Case::new("c", AnnexChoice::En).with_n("f_v_rk", 8000.0).with_n("t_req", 30.0).with_n("f_fi_d", 3000.0).with_n("f_rd_20", 9000.0).with_n("beta_n", 0.8).with_s("side_members", "timber").with_n("n_ef", 1.0).with_n("shear_planes", 1.0);
    assert!(cited("T-104", &connection).contains("ndp.en1995.fire.connection-reduced-load-k"));
    let time = outcome_of("T-104", &connection, "connection_fire_time");
    assert!(time.status == CheckStatus::UnverifiedBasis && time.explanation.en.contains("is not entered") && time.explanation.de.contains("ist nicht eingegeben"), "the open constant is never defaulted: {time:?}");
    for id in ["ndp.en1995.fire.reduced-bending-divisor", "ndp.en1995.bridge.crowd-force", "ndp.en1995.annex-c.eta.nailed", "ndp.en1995.fire.clt-fall-off-factor"] {
        assert!(!semio_s_plugin_norm_compliance::ndp_is_verified(id), "{id} stays unverified until a human checks the print");
    }
}

fn entity_document() -> En1995Snapshot {
    entity_demo_document()
}

#[test]
fn typed_entities_are_checked_through_the_case_bridge_and_re_homed_onto_their_fields() {
    let d = entity_document();
    let report = evaluate_structure(&d);
    for (entity, collection) in [("taper-1", "tapers"), ("taper-2", "tapers"), ("cutout-1", "cutouts"), ("cutout-2", "cutouts"), ("fastener-1", "fasteners"), ("panel-1", "panels"), ("floor-1", "floors")] {
        let own: Vec<_> = report.checks.iter().filter(|c| c.subject.entity_id == entity).collect();
        assert!(!own.is_empty(), "{entity} has checks");
        assert!(own.iter().all(|c| c.subject.path.starts_with(&format!("{collection}[id={entity}]")) || c.subject.path.starts_with("members[") || c.subject.path.starts_with("connections[")), "{entity}: {:?}", own.iter().map(|c| c.subject.path.clone()).collect::<Vec<_>>());
    }
    assert!(report.checks.iter().all(|c| !c.subject.path.contains(":T-") && c.remedies.iter().all(|r| !r.target.path.contains(":T-"))), "no check addresses a synthetic case row");
    assert_eq!(entity_ids(&d, "floors"), ["floor-1"]);
    assert!(report.checks.iter().any(|c| c.id.starts_with("en1995.7.2.floor-creep.")), "the creep check exists");
    let scoped: usize = ENTITY_TABLES.iter().map(|table| (0..entity_ids(&d, table).len()).map(|i| evaluate_scoped(&d, semio_s_plugin_norm_compliance::incremental_evaluation::Scope::Row(table, i)).checks.len()).sum::<usize>()).sum();
    assert!(scoped > 0 && scoped <= report.checks.len(), "the entity rows are separately evaluable");
}

#[test]
fn a_remedy_on_a_re_homed_taper_input_names_the_entity_field() {
    let mut d = entity_document();
    d.tapers[0].lamella_thickness_m = 0.0;
    let report = evaluate_structure(&d);
    let paths: Vec<String> = report.checks.iter().filter(|c| c.subject.entity_id == "taper-1").flat_map(|c| c.remedies.iter().map(|r| r.target.path.clone())).collect();
    assert!(paths.iter().all(|p| p.starts_with("tapers[id=taper-1]") || p.starts_with("members[id=beam-B1]")), "{paths:?}");
}

#[test]
fn entities_with_missing_references_fail_with_a_one_of_remedy() {
    let mut d = entity_document();
    d.tapers[0].member_id = "ghost".into();
    d.fasteners[0].connection_id = "ghost".into();
    d.floors[0].member_id = "ghost".into();
    let report = evaluate_structure(&d);
    for id in ["en1995.integrity.dangling.tapers.memberId.taper-1", "en1995.integrity.dangling.fasteners.connectionId.fastener-1", "en1995.integrity.dangling.floors.memberId.floor-1"] {
        let c = check(&report, id);
        assert_eq!(c.status, CheckStatus::Fail);
        assert!(!c.remedies[0].options.is_empty() && c.remedies[0].options.iter().all(|o| o != "ghost"), "{id}");
    }
}

#[test]
fn the_fastener_pattern_must_hold_the_declared_number_of_fasteners() {
    let mut d = entity_document();
    d.fasteners[0].columns = 3;
    let report = evaluate_structure(&d);
    let c = check(&report, "en1995.integrity.pattern-count.fastener-1");
    assert_eq!(c.status, CheckStatus::Fail);
    assert_eq!(c.remedies[0].target.path, "connections[id=conn-C1].number");
}

#[test]
fn the_creep_curve_starts_at_the_instantaneous_deflection_and_ends_at_the_final_deflection_of_7_2() {
    let d = entity_document();
    let floor = &d.floors[0];
    let k_def = floor_k_def(&d, floor);
    assert!(k_def > 0.0, "k_def of the joist is registered");
    let (w_g, w_q) = (floor_strip_deflection(floor.permanent_load_pa, floor.span_m, floor.ei_l_n_m2_per_m), floor_strip_deflection(floor.imposed_load_pa, floor.span_m, floor.ei_l_n_m2_per_m));
    assert!((floor_creep_at(&d, floor, 0.0) - (w_g + w_q)).abs() < 1e-15);
    let end = w_g * (1.0 + k_def) + w_q * (1.0 + floor.psi_2 * k_def);
    assert!((creep_deflection(w_g, w_q, floor.psi_2, k_def, f64::INFINITY) - end).abs() < 1e-15);
    let samples: Vec<f64> = (0..=50).map(|years| floor_creep_at(&d, floor, f64::from(years))).collect();
    assert!(samples.windows(2).all(|pair| pair[1] >= pair[0]), "the deflection grows monotonically with the age");
    assert!((floor_strip_deflection(1000.0, 4.0, 1.0e6) - 5.0 * 1000.0 * 256.0 / (384.0 * 1.0e6)).abs() < 1e-15);
    let check = report_of(&d).checks.into_iter().find(|c| c.id == "en1995.7.2.floor-creep.floor-1").expect("creep check");
    assert_eq!(check.station_field, "creep-time");
    assert!(check.stations_consistent());
    assert!(check.ndps().iter().any(|id| id == "ndp.en1995.creep.time-constant-years"), "the assumed time constant is cited");
}

#[test]
fn the_german_floor_vibration_variant_reads_the_unverified_registry_limits() {
    let mut d = entity_document();
    d.annex = AnnexChoice::De;
    let report = evaluate_structure(&d);
    let f1 = report.checks.iter().find(|c| c.subject.entity_id == "floor-1" && c.id.contains("t-63") && c.id.contains("f1")).expect("T-63 frequency check");
    assert!(f1.ndps().iter().any(|id| id == "ndp.en1995.floor.f1-limit") && f1.unverified_basis(), "the limit is cited and unverified");
    assert!((semio_s_plugin_norm_compliance::ndp_number("ndp.en1995.floor.f1-limit", AnnexChoice::De) - 6.0).abs() < 1e-12);
    assert!((semio_s_plugin_norm_compliance::ndp_number("ndp.en1995.floor.f1-limit", AnnexChoice::En) - 8.0).abs() < 1e-12);
    assert!((semio_s_plugin_norm_compliance::ndp_number("ndp.en1995.floor.unit-load-a", AnnexChoice::De) - 0.5).abs() < 1e-12);
}

fn layer(id: &str, thickness_m: f64, orientation: semio_s_artifact_norm_en1995_model::LayerOrientation) -> semio_s_artifact_norm_en1995_model::PanelLayer {
    semio_s_artifact_norm_en1995_model::PanelLayer { id: id.into(), thickness_m, orientation, grade: "C24".into() }
}

#[test]
fn clt_layers_are_read_bottom_to_top_and_malformed_layers_are_rejected() {
    let mut panel = entity_document().panels[0].clone();
    panel.layers = vec![layer("a", 0.04, LO::Longitudinal), layer("b", 0.03, LO::Transverse), layer("c", 0.04, LO::Longitudinal)];
    assert_eq!(layers_mm(&panel), Some(vec![(40.0, true), (30.0, false), (40.0, true)]));
    panel.layers[1].thickness_m = -0.01;
    assert_eq!(layers_mm(&panel), None, "a negative thickness");
    panel.layers[1].thickness_m = 0.03;
    panel.layers.clear();
    assert_eq!(layers_mm(&panel), None, "a panel without layers");
}

#[semio_framework_async_macros::async_test]
async fn a_panel_without_layers_fails_with_a_check_on_the_layers_and_a_foreign_grade_warns() {
    let mut d = entity_document();
    d.panels[0].layers.clear();
    let report = report_of(&d);
    let failed = report.checks.iter().find(|c| c.id == "en1995.clt.layers.panel-1").expect("layers check");
    assert_eq!(failed.status, CheckStatus::Fail);
    assert_eq!(failed.subject.path, "panels[id=panel-1].layers");
    let mut d = entity_document();
    d.panels[0].layers[2].grade = "C16".into();
    let report = report_of(&d);
    assert_eq!(report.checks.iter().find(|c| c.id == "en1995.clt.mixed-grade.panel-1").map(|c| c.status), Some(CheckStatus::Warning));
}

#[semio_framework_async_macros::async_test]
async fn the_section_follows_the_layer_thicknesses_and_orientations() {
    let thin = report_of(&entity_document());
    let mut d = entity_document();
    for layer in &mut d.panels[0].layers {
        layer.thickness_m *= 2.0;
    }
    let thick = report_of(&d);
    let utilisation = |report: &CheckReport| report.checks.iter().filter(|c| c.id.contains("t-97") && c.subject.entity_id == "panel-1").map(|c| c.utilization).fold(0.0_f64, f64::max);
    assert!(utilisation(&thick) < utilisation(&thin), "thicker layers lower the utilisation");
}

#[test]
fn irregular_fastener_positions_replace_the_regular_pattern_and_give_the_actual_minima() {
    let mut d = entity_document();
    let f = &mut d.fasteners[0];
    f.positions = vec![
        semio_s_artifact_norm_en1995_model::FastenerPosition { id: "p1".into(), x_m: 0.10, y_m: 0.04 },
        semio_s_artifact_norm_en1995_model::FastenerPosition { id: "p2".into(), x_m: 0.17, y_m: 0.04 },
        semio_s_artifact_norm_en1995_model::FastenerPosition { id: "p3".into(), x_m: 0.30, y_m: 0.0805 },
    ];
    let points = pattern_mm(f);
    assert_eq!(points, vec![(100.0, 40.0), (170.0, 40.0), (300.0, 80.5)]);
    let facts = pattern_facts(f, 4000.0, 200.0);
    assert_eq!(facts.count, 3);
    assert_eq!(facts.per_row, 2, "two fasteners share the row at y = 40 mm");
    assert!((facts.a1 - 70.0).abs() < 1e-9, "a1 is the nearest neighbour inside one row");
    assert!((facts.a2 - 40.5).abs() < 1e-9, "a2 is the distance between the two rows");
    assert!((facts.a3t - 100.0).abs() < 1e-9 && (facts.a4c - 40.0).abs() < 1e-9);
    let regular = pattern_facts(&entity_document().fasteners[0], 4000.0, 200.0);
    assert_eq!(regular.count, 8);
    assert!((regular.a1 - 80.0).abs() < 1e-9 && (regular.a2 - 40.0).abs() < 1e-9);
    let (row, homes) = drawing_row(&d, "fasteners", 0).expect("fastener drawing row");
    assert!(row.numbers.iter().any(|n| n.id == "explicit" && n.value == 1.0));
    assert!(homes.iter().any(|h| h.key == "px3" && h.path == "fasteners[id=fastener-1].positions[id=p3].xM"));
    assert!(!homes.iter().any(|h| h.key == "a1"), "an irregular pattern has no spacing field to write");
}

#[test]
fn libraries_agree_with_the_taper_net_section_creep_and_strip_functions_of_the_typed_entities() {
    let script = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../../../🔮️oracles/📐️third-party/🐍️.py");
    let output = semio_s_plugin_norm_compliance::python_oracle::run_ok(&script, &[std::ffi::OsStr::new("--check")], None);
    let answer: serde_json::Value = serde_json::from_slice(&output.stdout).expect("third-party json");
    let item = |label: &str| answer["cases"].as_array().unwrap().iter().find(|c| c["label"] == label).unwrap_or_else(|| panic!("case {label}")).clone();
    let num = |c: &serde_json::Value, key: &str| c["case"]["num"][key].as_f64().unwrap_or_else(|| panic!("number {key}"));
    let val = |c: &serde_json::Value, key: &str| c["values"][key].as_f64().unwrap_or_else(|| panic!("value {key}"));
    let close = |ours: f64, theirs: f64, tolerance: f64, what: &str| assert!((ours - theirs).abs() <= tolerance * theirs.abs(), "{what}: ours {ours} library {theirs}");

    let c = item("taper");
    close(deflection_tapered_udl(num(&c, "q"), num(&c, "l"), num(&c, "b"), num(&c, "h_a"), num(&c, "h_b"), num(&c, "e"), 1.0e15, 1.2), val(&c, "deflection"), 5e-3, "tapered beam deflection (PyNite segments with sectionproperties I)");

    let c = item("hole");
    let utilisation = |hole_d: f64| {
        let mut case = Case::new("hole", AnnexChoice::En);
        for (key, value) in [("n_t", 1.0e4), ("b", num(&c, "b")), ("h", num(&c, "h")), ("hole_d", hole_d), ("hole_count", 1.0), ("sc", 1.0)] {
            case.num.insert(key.to_string(), value);
        }
        case.text.insert("class".into(), "C24".into());
        case.text.insert("duration".into(), "medium".into());
        case.text.insert("situation".into(), "persistent".into());
        evaluate_case("T-18", &case).into_iter().find(|r| r.id.contains(".net_section.")).expect("net section check").utilization
    };
    close(utilisation(num(&c, "hole_d")) / utilisation(0.0), val(&c, "a_gross") / val(&c, "a_net"), 1e-9, "net section ratio A/A_net");

    let c = item("creep");
    assert!((semio_s_plugin_norm_compliance::ndp_common("ndp.en1995.creep.time-constant-years") - num(&c, "tau")).abs() < 1e-12, "the oracle runs with the registry time constant");
    for ((age, phi), w) in c["values"]["ages"].as_array().unwrap().iter().zip(c["values"]["phi"].as_array().unwrap()).zip(c["values"]["w"].as_array().unwrap()) {
        let age = age.as_f64().unwrap();
        assert!((creep_factor(num(&c, "k_def"), age) - phi.as_f64().unwrap()).abs() < 1e-7, "creep factor at {age} a");
        close(creep_deflection(val(&c, "w_g"), val(&c, "w_q"), num(&c, "psi_2"), num(&c, "k_def"), age), w.as_f64().unwrap(), 1e-6, "creep deflection");
    }
    close(floor_strip_deflection(num(&c, "g"), num(&c, "span_m"), num(&c, "ei_l")), val(&c, "w_g"), 1e-9, "permanent strip deflection");

    let c = item("strip-deflection");
    close(floor_strip_deflection(num(&c, "q"), num(&c, "span_m"), num(&c, "ei_l")), val(&c, "deflection"), 1e-9, "floor strip deflection");
}

#[test]
fn the_homes_convert_case_units_into_the_stored_units_of_the_entity_fields() {
    let d = entity_document();
    let (row, homes) = drawing_row(&d, "cutouts", 0).expect("notch drawing row");
    let home = |key: &str| homes.iter().find(|h| h.key == key).unwrap_or_else(|| panic!("home {key}"));
    let depth = home("h_ef");
    assert_eq!(depth.path, "cutouts[id=cutout-1].depthM");
    let h_mm = row.numbers.iter().find(|n| n.id == "h").expect("h").value;
    assert!((depth.offset - h_mm).abs() < 1e-9 && depth.scale < 0.0, "h_ef = h − depth is a mirrored field counted from h");
    assert!((depth.stored(h_mm - 60.0, 0.0).0 - 0.06).abs() < 1e-12, "an effective depth of h − 60 mm is a notch depth of 0.06 m");
    assert_eq!(depth.unit(), Some("m"));
    assert_eq!(home("x").unit(), Some("m"));
    let (_, taper) = drawing_row(&d, "tapers", 0).expect("taper drawing row");
    let angle = taper.iter().find(|h| h.key == "alpha_ap_deg").expect("apex angle");
    assert_eq!(angle.unit(), Some("rad"));
    assert!((angle.stored(0.0, 180.0 / std::f64::consts::PI).1 - 1.0).abs() < 1e-9, "one degree of the case is one degree per degree, one radian of the field");
    let (_, fastener) = drawing_row(&d, "fasteners", 0).expect("fastener drawing row");
    assert_eq!(fastener.iter().find(|h| h.key == "n").and_then(Home::unit), None, "a count keeps its unit");
    let (row, _) = drawing_row(&d, "fasteners", 0).expect("fastener drawing row");
    let points = pattern_mm(&d.fasteners[0]);
    assert_eq!(points.len() as u32, d.fasteners[0].columns * d.fasteners[0].lines);
    assert!(row.numbers.iter().filter(|n| n.id.starts_with("px")).count() == points.len());
    assert!((points[0].0 - d.fasteners[0].end_distance_m * 1000.0).abs() < 1e-9 && (points[0].1 - d.fasteners[0].edge_distance_m * 1000.0).abs() < 1e-9, "the first fastener stands at a₃ and a₄");
}

/// ✂️ The notch of the demo beam (b = 200 mm, h = 400 mm): at 250 mm only the NA-DE limit h_ef ≥ 0.5·h fails and the width cannot help; at 300 mm the notch shear (6.60) fails as well and the width, the height or the notch depth satisfies it.
#[semio_framework_async_macros::async_test]
async fn a_remedy_on_a_unit_converted_entity_input_is_one_click_and_lands_in_the_stored_unit() {
    const WIDTH: &str = "members[id=beam-B1].bM";
    const HEIGHT: &str = "members[id=beam-B1].hM";
    const DEPTH: &str = "cutouts[id=cutout-1].depthM";
    let size = |d: &En1995Snapshot, path: &str| match path {
        WIDTH => d.members[0].b_m,
        HEIGHT => d.members[0].h_m,
        _ => d.cutouts[0].depth_m,
    };
    for (depth_m, expected) in [(0.25, vec![("notch_depth_na", vec![HEIGHT, DEPTH])]), (0.30, vec![("notch_depth_na", vec![HEIGHT, DEPTH]), ("notch_shear", vec![WIDTH, HEIGHT, DEPTH])])] {
        let mut d = entity_document();
        d.cutouts[0].depth_m = depth_m;
        let report = report_of(&d);
        let failing: Vec<_> = report.checks.iter().filter(|c| c.subject.entity_id == "cutout-1" && c.status == CheckStatus::Fail).collect();
        assert_eq!(failing.len(), expected.len(), "{depth_m}: {:?}", failing.iter().map(|c| c.id.clone()).collect::<Vec<_>>());
        for (outcome, targets) in expected {
            let c = failing.iter().find(|c| c.id.contains(&format!(".{outcome}."))).unwrap_or_else(|| panic!("{depth_m}: {outcome} fails"));
            assert_eq!(c.remedies.iter().map(|r| r.target.path.as_str()).collect::<Vec<_>>(), targets, "{}", c.id);
            for (index, r) in c.remedies.iter().enumerate() {
                let path = r.target.path.as_str();
                let after = apply_remedy(&d, &report, &c.id, index);
                let reached = check(&report_of(&after), &c.id).utilization;
                assert!(r.applicable, "{}: remedy on {path} is one click", c.id);
                assert_eq!(r.bound, if path == DEPTH { RemedyBound::AtMost } else { RemedyBound::AtLeast }, "{}: {path}", c.id);
                assert!((r.current.value - size(&d, path)).abs() < 1e-12, "current is the stored size in metres, not millimetres: {}", r.current.value);
                assert!((size(&after, path) - r.required.value).abs() < 1e-12, "the click writes the converted value");
                assert!(semio_s_plugin_norm_compliance::within_limit(reached) && reached > 0.998, "{}: the click on {path} just satisfies the check: {reached}", c.id);
                if path == WIDTH {
                    assert!((r.required.value - d.members[0].b_m * c.utilization).abs() < 1e-9, "the shear stress falls linearly with the width: {} m", r.required.value);
                }
                if path == DEPTH && outcome == "notch_depth_na" {
                    assert!((r.required.value - 0.5 * d.members[0].h_m).abs() < 1e-9, "h_ef = 0.5·h leaves half the height: {} m", r.required.value);
                }
            }
        }
    }
}

/// 🔢️ A notch or a taper is sized for its governing combination only: the search costs the same bound for one imposed action as for four, the results take one evaluation per combination, the confirmation of a size three at most, and every one-click size satisfies its check in all combinations.
#[test]
fn an_entity_is_sized_once_however_many_combinations_its_member_has() {
    const LEVERS: usize = 3;
    const ROUNDS: usize = 3;
    const ROWS: usize = 3;
    let mut combinations = Vec::new();
    for actions in [1usize, 4] {
        for (table, factor) in [("cutouts", 1.0), ("tapers", 8.0)] {
            let mut d = entity_document();
            d.cutouts.truncate(1);
            d.cutouts[0].depth_m = 0.30;
            d.tapers.truncate(1);
            let imposed = d.members[0].actions.pop().expect("the imposed action");
            d.members[0].actions[0].q_line_n_per_m *= factor;
            let share = factor * imposed.q_line_n_per_m / actions as f64;
            d.members[0].actions.extend((0..actions).map(|k| { let mut action = imposed.clone(); action.id = format!("q{k}"); action.q_line_n_per_m = share; action }));
            let combos = enumerate_combos(&d.members[0], &AnnexParams::de()).iter().filter(|c| c.kind.ultimate()).count();
            drain_case_evaluations();
            let row = evaluate_scoped(&d, semio_s_plugin_norm_compliance::incremental_evaluation::Scope::Row(table, 0));
            let spent = drain_case_evaluations();
            let failing: Vec<_> = row.checks.iter().filter(|c| c.status == CheckStatus::Fail).collect();
            assert!(!failing.is_empty(), "{table} with {actions} actions fails");
            assert!(spent.probed > 0 && spent.probed <= failing.len() * LEVERS * SEARCH_EVALUATIONS, "{table} with {combos} combinations: {spent:?} for {} failing checks", failing.len());
            assert!(spent.measured <= ROWS * (combos + spent.probed + failing.len() * LEVERS * ROUNDS * combos), "{table} with {combos} combinations: {spent:?}");
            let report = report_of(&d);
            let mut clicked = 0;
            for c in failing {
                assert!(!c.remedies.is_empty(), "{} has a remedy", c.id);
                for (index, r) in check(&report, &c.id).remedies.iter().enumerate().filter(|(_, r)| r.applicable && r.options.is_empty()) {
                    let after = check(&report_of(&apply_remedy(&d, &report, &c.id, index)), &c.id).utilization;
                    assert!(semio_s_plugin_norm_compliance::within_limit(after), "{} with {combos} combinations: {} leaves {after}", c.id, r.target.path);
                    clicked += 1;
                }
            }
            assert!(clicked > 0, "{table} with {actions} actions offers a size");
            combinations.push(combos);
        }
    }
    assert!(combinations[2] > combinations[0], "four actions make more combinations than one: {combinations:?}");
}

#[test]
fn a_diaphragm_a_truss_and_a_bracing_are_checked_through_the_case_bridge_and_re_homed_onto_their_fields() {
    let report = report_of(&entity_document());
    for (entity, prefix, collection) in [("diaphragm-1", "en1995.t-94.", "diaphragms"), ("truss-1", "en1995.t-95.", "trusses"), ("bracing-1", "en1995.t-96.", "bracings")] {
        let checks: Vec<_> = report.checks.iter().filter(|c| c.subject.entity_id == entity && c.id.starts_with(prefix)).collect();
        assert!(!checks.is_empty(), "{entity} is checked");
        assert!(checks.iter().all(|c| c.subject.path.starts_with(&format!("{collection}[id={entity}]"))), "{entity}: the verdicts address the entity fields");
    }
    let bracing = report.checks.iter().find(|c| c.id.starts_with("en1995.t-96.bracing_force")).expect("bracing force");
    assert!(bracing.ndps().iter().any(|read| read == "ndp.en1995.bracing.stabilising-divisor"), "the unverified stabilising divisor is recorded as read");
}

#[test]
fn a_bracing_on_a_missing_member_and_a_degenerate_truss_fail_with_a_check_on_the_entity() {
    let mut d = entity_document();
    d.bracings[0].member_id = "nowhere".into();
    d.trusses[0].bays = 1;
    let report = report_of(&d);
    let dangling = report.checks.iter().find(|c| c.id == "en1995.integrity.dangling.bracings.memberId.bracing-1").expect("dangling member");
    assert_eq!(dangling.status, CheckStatus::Fail);
    let layout = report.checks.iter().find(|c| c.id == "en1995.trusses.layout.truss-1").expect("truss layout");
    assert_eq!(layout.status, CheckStatus::Fail);
    assert_eq!(layout.subject.path, "trusses[id=truss-1].spanM");
}

#[test]
fn pynite_agrees_with_the_jacking_force_and_the_bar_stress_of_the_typed_deck() {
    let script = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../../../🔮️oracles/📐️third-party/🐍️.py");
    let output = semio_s_plugin_norm_compliance::python_oracle::run_ok(&script, &[std::ffi::OsStr::new("--check")], None);
    let answer: serde_json::Value = serde_json::from_slice(&output.stdout).expect("third-party json");
    let c = answer["cases"].as_array().unwrap().iter().find(|c| c["label"] == "deck-bar").expect("deck-bar").clone();
    let num = |key: &str| c["case"]["num"][key].as_f64().unwrap_or_else(|| panic!("number {key}"));
    let val = |key: &str| c["values"][key].as_f64().unwrap_or_else(|| panic!("value {key}"));
    let d = entity_document();
    let deck = &d.decks[0];
    assert!((num("sigma_p_0") - deck.initial_prestress_pa / 1e6).abs() < 1e-12 && (num("bar_spacing") - deck.bar_spacing_m * 1e3).abs() < 1e-9 && (num("deck_depth") - deck.deck_depth_m * 1e3).abs() < 1e-9, "the library case is the demo deck");
    assert!((num("bar_area") - std::f64::consts::FRAC_PI_4 * (deck.bar_diameter_m * 1e3).powi(2)).abs() < 1e-9, "the bar area is that of the bar diameter");
    let report = report_of(&d);
    let bar = report.checks.iter().find(|r| r.id.starts_with("en1995.t-122.bar_force")).expect("bar force");
    let resistance = deck.bar_resistance_pa / 1e6;
    assert!((bar.utilization * num("bar_area") * resistance - val("axial")).abs() < 1e-6 * val("axial"), "the jacking force P = σ_p,0 s h is the axial force of the library");
    assert!((bar.utilization * resistance - val("stress")).abs() < 1e-6 * val("stress"), "the bar stress of the library over the bar resistance is the utilisation");
}

#[test]
fn a_stress_laminated_deck_reproduces_the_hand_values_of_t_122_and_is_re_homed_onto_its_fields() {
    let report = report_of(&entity_document());
    let of = |key: &str| report.checks.iter().find(|c| c.subject.entity_id == "deck-1" && c.id.starts_with(&format!("en1995.t-122.{key}"))).unwrap_or_else(|| panic!("{key} is checked"));
    let kept = 0.85 * 0.75 * 0.9;
    let (force, area) = (1.0 * 800.0 * 250.0, std::f64::consts::FRAC_PI_4 * 32.0 * 32.0);
    assert!((of("prestress_min").utilization - 0.35 / kept).abs() < 1e-9);
    assert!((of("friction").utilization - 0.1 / (0.3 * kept)).abs() < 1e-9);
    assert!((of("bar_force").utilization - force / (area * 700.0)).abs() < 1e-9);
    assert!((of("plate_bearing").utilization - force / (300.0 * 300.0) / (1.5 * 1.54)).abs() < 1e-9);
    assert!((of("wheel_spread").utilization - 100_000.0 / ((400.0 + 2.0 * 250.0) * 400.0) / 1.54).abs() < 1e-9);
    assert!(report.checks.iter().filter(|c| c.subject.entity_id == "deck-1").all(|c| c.subject.path.starts_with("decks[id=deck-1]")), "the verdicts address the deck fields");
    for id in ["ndp.en1995.deck.min-prestress", "ndp.en1995.deck.friction-coefficient", "ndp.en1995.deck.k-c90"] {
        assert!(report.checks.iter().any(|c| c.id.starts_with("en1995.t-122.") && c.ndps().iter().any(|read| read == id)), "{id} is recorded as read");
        assert!(!semio_s_plugin_norm_compliance::ndp_is_verified(id), "{id} stays unverified until a human checks the print");
    }
}

#[test]
fn a_weak_deck_fails_with_remedies_on_the_deck_fields_and_the_remedies_fix_it() {
    let mut d = entity_document();
    d.decks[0].loss_creep = 0.6;
    d.decks[0].plate_side_m = 0.1;
    d.decks[0].bar_resistance_pa = 200.0e6;
    let report = report_of(&d);
    for (key, leaf) in [("prestress_min", "initialPrestressPa"), ("bar_force", "barResistancePa"), ("plate_bearing", "plateSideM")] {
        let check = report.checks.iter().find(|c| c.subject.entity_id == "deck-1" && c.id.starts_with(&format!("en1995.t-122.{key}"))).unwrap_or_else(|| panic!("{key}"));
        assert_eq!(check.status, CheckStatus::Fail, "{key}");
        let remedy = check.remedies.iter().find(|r| r.target.path == format!("decks[id=deck-1].{leaf}")).unwrap_or_else(|| panic!("{key}: {:?}", check.remedies.iter().map(|r| r.target.path.clone()).collect::<Vec<_>>()));
        assert!(remedy.applicable && remedy.required.value > remedy.current.value, "{key}");
    }
    let wheel = report.checks.iter().find(|c| c.id.starts_with("en1995.t-122.wheel_spread")).expect("wheel spread");
    assert!(wheel.remedies.is_empty(), "no sizing on the prestress for the wheel spread");
    let check = report.checks.iter().find(|c| c.id.starts_with("en1995.t-122.plate_bearing")).expect("plate");
    let fixed = apply_remedy(&d, &report, &check.id, 0);
    assert!(fixed.decks[0].plate_side_m > 0.1);
    let again = report_of(&fixed);
    assert!(again.checks.iter().find(|c| c.id.starts_with("en1995.t-122.plate_bearing")).expect("plate").utilization <= 1.0 + 1e-9, "the click satisfies the bearing check");
}

#[test]
fn a_degenerate_deck_fails_with_a_layout_check_on_the_entity() {
    let mut d = entity_document();
    d.decks[0].loss_moisture = 1.0;
    let report = report_of(&d);
    let layout = report.checks.iter().find(|c| c.id == "en1995.decks.layout.deck-1").expect("deck layout");
    assert_eq!(layout.status, CheckStatus::Fail);
    assert_eq!(layout.subject.path, "decks[id=deck-1].spanM");
    assert!(!report.checks.iter().any(|c| c.id.starts_with("en1995.t-122.") && c.subject.entity_id == "deck-1"), "no verdict is drawn from a degenerate deck");
}

#[test]
fn a_wall_and_a_floor_diaphragm_read_their_own_inputs() {
    let mut d = entity_document();
    let wall = report_of(&d);
    assert!(wall.checks.iter().any(|c| c.id.starts_with("en1995.t-94.racking")) && !wall.checks.iter().any(|c| c.id.starts_with("en1995.t-94.diaphragm_shear")));
    d.diaphragms[0].kind = semio_s_artifact_norm_en1995_model::DiaphragmKind::Floor;
    let floor = report_of(&d);
    assert!(floor.checks.iter().any(|c| c.id.starts_with("en1995.t-94.diaphragm_shear")) && !floor.checks.iter().any(|c| c.id.starts_with("en1995.t-94.racking")));
}

#[test]
fn every_truss_layout_is_a_statically_determinate_pin_jointed_frame() {
    use semio_s_artifact_norm_en1995_model::TrussKind;
    for kind in [TrussKind::Warren, TrussKind::Pratt, TrussKind::Howe] {
        for bays in 2..=12 {
            let (joints, members) = truss_layout(kind, 12.0, 1.5, bays);
            assert_eq!(members.len() + 3, 2 * joints.len(), "{kind:?} with {bays} bays: 2j - 3 = m");
            assert!(members.iter().all(|(a, b, _)| a != b && *a < joints.len() && *b < joints.len()));
        }
    }
    let (joints, members) = truss_layout(TrussKind::KingPost, 8.0, 2.0, 6);
    assert_eq!((joints.len(), members.len()), (4, 5));
}

#[test]
fn an_unknown_strength_class_of_a_panel_or_a_layer_fails_against_the_catalogue_and_offers_the_catalogue() {
    let mut d = entity_document();
    d.panels[0].layers[0].grade = "C99".into();
    let report = report_of(&d);
    let check = report.checks.iter().find(|c| c.id == "en1995.catalogue.strength-class.panels.panel-1").expect("catalogue reference check");
    assert_eq!(check.status, CheckStatus::Fail);
    assert_eq!(check.subject.path, "panels[id=panel-1].layers[id=layer-1].grade");
    assert!(check.remedies.iter().any(|r| r.options.iter().any(|o| o == "C24")), "the remedy lists the catalogue ids");
}

#[test]
fn pynite_agrees_with_the_truss_layouts_the_chord_forces_and_the_bracing_force_of_the_typed_entities() {
    use semio_s_artifact_norm_en1995_model::TrussKind;
    let script = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../../../🔮️oracles/📐️third-party/🐍️.py");
    let output = semio_s_plugin_norm_compliance::python_oracle::run_ok(&script, &[std::ffi::OsStr::new("--check")], None);
    let answer: serde_json::Value = serde_json::from_slice(&output.stdout).expect("third-party json");
    let item = |label: &str| answer["cases"].as_array().unwrap().iter().find(|c| c["label"] == label).unwrap_or_else(|| panic!("case {label}")).clone();
    let num = |c: &serde_json::Value, key: &str| c["case"]["num"][key].as_f64().unwrap_or_else(|| panic!("number {key}"));
    let val = |c: &serde_json::Value, key: &str| c["values"][key].as_f64().unwrap_or_else(|| panic!("value {key}"));
    for (label, kind) in [("warren-truss", TrussKind::Warren), ("pratt-truss", TrussKind::Pratt)] {
        let c = item(label);
        let (joints, members) = truss_layout(kind, num(&c, "span_m"), num(&c, "height_m"), num(&c, "bays") as u32);
        assert_eq!((joints.len() as f64, members.len() as f64), (val(&c, "joints"), val(&c, "members")), "{label}: the layout has the joints and members the library solved");
        let closed = num(&c, "q") * num(&c, "span_m").powi(2) / 8.0 / num(&c, "height_m");
        assert!((val(&c, "n_chord") - closed).abs() < 1e-6 * closed, "{label}: the chord force of the library is M/H = q l²/(8 h)");
    }
    let c = item("bracing-spring");
    let mut d = entity_document();
    let b = &mut d.bracings[0];
    (b.stabilised_count, b.compression_force_n, b.length_m, b.resistance_n, b.stiffness_n_per_m) = (num(&c, "n_braced") as u32, num(&c, "n_d"), num(&c, "l_m"), 2000.0, num(&c, "k_br") * 1000.0);
    let report = report_of(&d);
    let force = report.checks.iter().find(|r| r.id.starts_with("en1995.t-96.bracing_force")).expect("bracing force");
    assert!((force.utilization * 2000.0 - val(&c, "f_d")).abs() < 1e-6 * val(&c, "f_d"), "ΣF_d = q_d l equals the sum of the spring reactions of the library");
    let deflection = report.checks.iter().find(|r| r.id.starts_with("en1995.t-96.bracing_deflection")).expect("bracing deflection");
    assert!((deflection.utilization * val(&c, "limit_mm") - val(&c, "delta_mm")).abs() < 1e-6 * val(&c, "delta_mm"), "the kernel deflection F/k_br of the bracing system equals the end deflection of the library with the system stiffness split over the two end springs");
}

#[test]
fn reliability_class_rc3_raises_the_governing_design_effect_by_k_fi() {
    for annex in [AnnexChoice::De, AnnexChoice::En] {
        let member = En1995Snapshot::compliant_building_beam().members[0].clone();
        let governing = |class| {
            let combo = governing_uls(&enumerate_combos(&member, &AnnexParams::new(annex, class))).expect("uls combination").clone();
            combo.q_ed_line.abs() + combo.f_ed_point.abs()
        };
        let k_fi = ReliabilityClass::RC3.k_fi(annex);
        assert!((k_fi - 1.1).abs() < 1e-9, "registry K_FI of RC3 (unverified) is {k_fi}");
        let ratio = governing(ReliabilityClass::RC3) / governing(ReliabilityClass::RC2);
        assert!((ratio - k_fi / ReliabilityClass::RC2.k_fi(annex)).abs() < 1e-9, "governing design effect ratio {ratio}");
    }
}

#[test]
fn reliability_class_of_the_document_reaches_the_evaluation() {
    let rc2 = En1995Snapshot::compliant_building_beam();
    let rc3 = En1995Snapshot { reliability_class: ReliabilityClass::RC3, ..rc2.clone() };
    let load_effect = |document: &En1995Snapshot| report_of(document).checks.iter().map(|c| c.utilization).sum::<f64>();
    assert!(load_effect(&rc3) > load_effect(&rc2));
}

#[test]
fn the_buckling_probe_reproduces_the_spec_example_for_both_axes() {
    let case = Case::new("col", AnnexChoice::De).with_s("situation", "persistent").with_s("class", "C24").with_s("duration", "medium").with_n("sc", 2.0).with_n("b", 100.0).with_n("h", 100.0).with_n("lef_y", 3000.0).with_n("lef_z", 4500.0).with_n("n_c", 10_000.0).with_n("m_y", 0.0).with_n("m_z", 0.0);
    let p = column_probe(&case).unwrap();
    assert!((p.beta_c - 0.2).abs() < 1e-12);
    assert!((p.y.lambda_rel - 1.7622).abs() < 1e-3 && (p.y.kc - 0.28457).abs() < 1e-4, "{p:?}");
    assert!((p.z.lambda_rel - 1.5 * p.y.lambda_rel).abs() < 1e-9 && (p.z.kc - 0.1328).abs() < 5e-4, "{p:?}");
    assert!((p.y.kc - kc_factor(p.y.lambda_rel, p.beta_c)).abs() < 1e-15 && (p.z.lef - 4500.0).abs() < 1e-12);
    let util = |key: &str| evaluate_outcomes("T-20", &case).unwrap().into_iter().find(|o| o.key == key).unwrap().utilization();
    assert!(util("buckling_z") > util("buckling_y"), "the longer axis governs");
}

#[test]
fn the_lateral_buckling_probe_follows_the_simplified_critical_stress_and_the_restraint() {
    let case = Case::new("ltb", AnnexChoice::En).with_s("class", "C24").with_n("b", 120.0).with_n("h", 400.0).with_n("lef", 9000.0).with_n("restrained", 0.0);
    let p = ltb_probe(&case).unwrap();
    let (rel, kcrit) = p.at(9000.0);
    assert!((rel - 1.01956).abs() < 1e-4 && (kcrit - 0.79533).abs() < 1e-4, "{rel} {kcrit}");
    let (short, free) = p.at(2250.0);
    assert!((short - 0.50978).abs() < 1e-4 && (free - 1.0).abs() < 1e-12, "a short span does not buckle laterally");
    assert!(p.at(18_000.0).1 < kcrit, "a longer span buckles earlier");
    let restrained = ltb_probe(&case.clone().with_n("restrained", 1.0)).unwrap();
    assert!((restrained.at(9000.0).1 - 1.0).abs() < 1e-12 && (restrained.at(9000.0).0 - rel).abs() < 1e-12);
    let span = ltb_probe(&Case::new("ltb", AnnexChoice::En).with_s("class", "C24").with_n("b", 120.0).with_n("h", 400.0).with_n("l", 10_000.0).with_s("load_case", "udl").with_s("load_pos", "centroid").with_n("restrained", 0.0)).unwrap();
    assert!((span.lef - lef_ltb(10_000.0, 400.0, "udl", "centroid")).abs() < 1e-9, "Table 6.1 without lef");
}

#[test]
fn the_deflection_probe_is_the_final_deflection_of_t61_at_every_k_def() {
    let case = Case::new("defl", AnnexChoice::En).with_s("class", "C24").with_n("b", 100.0).with_n("h", 200.0).with_n("l", 4000.0).with_n("load_g", 1.5).with_n("load_q", 2.0).with_n("k_def", 0.6).with_n("psi_2", 0.3).with_n("w_c", 5.0).with_n("w_q2", 0.0).with_s("load_case", "udl_ss").with_n("limit_fin_divisor", 150.0).with_n("limit_net_divisor", 250.0);
    let row = strength_row("C24").unwrap();
    let one = |q: f64| deflection_case("udl_ss", q, 4000.0, row.e_0_mean, 100.0 * 200.0_f64.powi(3) / 12.0, row.g_mean, 100.0 * 200.0, 1.2);
    let p = deflection_probe(&case).unwrap();
    assert!((p.w_g - one(1.5)).abs() < 1e-12 && (p.w_q - one(2.0)).abs() < 1e-12);
    let (fin, net) = p.at(0.6);
    assert!((fin - (one(1.5) * 1.6 + one(2.0) * 1.18)).abs() < 1e-9 && (net - (fin - 5.0)).abs() < 1e-12);
    let outcomes = evaluate_outcomes("T-61", &case).unwrap();
    let w_fin = outcomes.iter().find(|o| o.key == "w_fin").unwrap();
    assert!((w_fin.demand * 1e3 - fin).abs() < 1e-9 && (w_fin.capacity * 1e3 - p.limit_fin).abs() < 1e-9, "the probe and the check agree");
    assert!((p.at(0.0).0 - (p.w_g + p.w_q)).abs() < 1e-12, "no creep, the instantaneous sum");
    assert!((p.at(2.0).0 - p.at(1.0).0 - (p.w_g + 0.3 * p.w_q)).abs() < 1e-9, "linear in k_def with the slope w_G + ψ₂ w_Q");
}

#[test]
fn the_embedment_probe_reproduces_the_angle_law_of_bolts_and_the_constancy_of_nails() {
    let bolt = Case::new("bolt", AnnexChoice::En).with_s("panel", "timber").with_s("wood", "softwood").with_s("kind", "bolt").with_n("d", 12.0).with_n("rho_k1", 350.0).with_n("f_u", 400.0).with_n("alpha_deg", 30.0);
    let p = embedment_probe(&bolt).unwrap();
    let f0 = 0.082 * (1.0 - 0.12) * 350.0;
    assert!((p.at(0.0) - f0).abs() < 1e-9 && (p.at(90.0) - f0 / 1.53).abs() < 1e-9 && p.angle_dependent());
    let a = 30.0_f64.to_radians();
    assert!((p.at(30.0) - f0 / (1.53 * a.sin().powi(2) + a.cos().powi(2))).abs() < 1e-9);
    let out = evaluate_outcomes("T-70", &bolt).unwrap();
    assert!((out.iter().find(|o| o.key == "f_h_k").unwrap().capacity / 1e6 - p.at(30.0)).abs() < 1e-9, "the check reads the probe");
    let nail = Case::new("nail", AnnexChoice::En).with_s("panel", "timber").with_s("kind", "nail").with_n("d", 3.0).with_n("rho_k1", 350.0).with_n("f_u", 600.0);
    let q = embedment_probe(&nail).unwrap();
    assert!(!q.angle_dependent() && (q.at(0.0) - 0.082 * 350.0 * 3.0_f64.powf(-0.3)).abs() < 1e-9);
}

#[test]
fn the_protected_probe_starts_charring_behind_the_cladding_and_doubles_the_rate_after_its_failure() {
    let case = Case::new("clad", AnnexChoice::En).with_s("board", "F").with_s("class", "C24").with_n("h_p", 20.0).with_n("t_min", 60.0);
    let p = protected_probe(&case).unwrap();
    assert!((p.t_ch - 42.0).abs() < 1e-12 && (p.t_f - 42.0).abs() < 1e-12 && (p.b0 - 0.65).abs() < 1e-12);
    assert!(p.depth_at(30.0).abs() < 1e-12 && p.depth_at(42.0).abs() < 1e-12);
    assert!((p.depth_at(60.0) - 2.0 * 0.65 * 18.0).abs() < 1e-9, "a type F board fails when charring starts");
    let out = evaluate_outcomes("T-103", &case).unwrap();
    assert!((out.iter().find(|o| o.key == "d_char_protected").unwrap().capacity * 1e3 - p.depth_at(60.0)).abs() < 1e-9, "the check reads the probe");
    let late = protected_probe(&case.clone().with_s("board", "A").with_n("h_p", 30.0)).unwrap();
    assert!((late.t_ch - 70.0).abs() < 1e-12 && (late.t_f - 56.0).abs() < 1e-12 && late.depth_at(60.0).abs() < 1e-12, "charring has not started at 60 min");
}

#[test]
fn the_response_curves_of_the_diagrams_match_the_numpy_oracle_at_every_abscissa() {
    let row = |entry: &str, num: serde_json::Value, text: serde_json::Value, at: Vec<f64>| serde_json::json!({"entry": entry, "case": {"annex": "En", "num": num, "text": text}, "at": at});
    let rows = vec![
        row("T-20", serde_json::json!({"b": 100.0, "h": 100.0, "lef_y": 3000.0, "lef_z": 3000.0}), serde_json::json!({"class": "C24"}), vec![0.0, 0.2, 0.3, 0.31, 0.8, 1.7622, 2.6433, 3.3]),
        row("T-22", serde_json::json!({"b": 120.0, "h": 400.0, "lef": 9000.0, "restrained": 0.0}), serde_json::json!({"class": "C24"}), vec![1500.0, 2250.0, 4500.0, 6000.0, 9000.0, 18_000.0, 27_000.0]),
        row("T-61", serde_json::json!({"b": 100.0, "h": 200.0, "l": 4000.0, "load_g": 1.5, "load_q": 2.0, "k_def": 0.6, "w_q2": 0.0, "psi_2": 0.3, "w_c": 0.0, "limit_fin_divisor": 150.0, "limit_net_divisor": 250.0}), serde_json::json!({"class": "C24", "load_case": "udl_ss"}), vec![0.0, 0.25, 0.6, 1.0, 2.0, 2.5]),
        row("T-70", serde_json::json!({"d": 12.0, "rho_k1": 350.0, "f_u": 400.0, "alpha_deg": 0.0}), serde_json::json!({"kind": "bolt", "panel": "timber", "wood": "softwood"}), vec![0.0, 15.0, 30.0, 45.0, 60.0, 90.0]),
        row("T-103", serde_json::json!({"h_p": 20.0, "t_min": 60.0}), serde_json::json!({"class": "C24", "board": "F"}), vec![0.0, 30.0, 42.0, 50.0, 60.0, 90.0]),
        row("T-103", serde_json::json!({"h_p": 30.0, "t_min": 90.0}), serde_json::json!({"class": "GL28h", "board": "A"}), vec![0.0, 56.0, 70.0, 80.0, 120.0]),
    ];
    let oracle = oracle_mode("--curves", &serde_json::json!({"cases": rows}));
    let mut compared = 0;
    for (item, expected) in rows.iter().zip(oracle["cases"].as_array().unwrap()) {
        let entry = item["entry"].as_str().unwrap();
        let case = case_of(item);
        let at: Vec<f64> = item["at"].as_array().unwrap().iter().map(|v| v.as_f64().unwrap()).collect();
        let rust: Vec<f64> = match entry {
            "T-20" => { let beta = column_probe(&case.clone().with_n("n_c", 1.0).with_n("lef_z", 3000.0)).unwrap().beta_c; at.iter().map(|x| kc_factor(*x, beta)).collect() }
            "T-22" => { let p = ltb_probe(&case).unwrap(); at.iter().map(|x| p.at(*x).1).collect() }
            "T-61" => { let p = deflection_probe(&case).unwrap(); at.iter().map(|x| p.at(*x).0).collect() }
            "T-70" => { let p = embedment_probe(&case).unwrap(); at.iter().map(|x| p.at(*x)).collect() }
            _ => { let p = protected_probe(&case).unwrap(); at.iter().map(|x| p.depth_at(*x)).collect() }
        };
        let values = expected["values"].as_array().unwrap();
        assert_eq!(values.len(), rust.len(), "{entry}");
        for ((x, r), v) in at.iter().zip(&rust).zip(values) {
            let py = v.as_f64().unwrap();
            assert!((r - py).abs() <= 1e-9 * py.abs().max(1.0), "{entry} at {x}: rust={r} numpy={py}");
            compared += 1;
        }
    }
    assert!(compared >= 38, "only {compared} values compared");
}

#[test]
fn the_entity_curves_of_the_tapers_and_cutouts_match_hand_values_and_the_numpy_oracle() {
    let notch = serde_json::json!({"b": 140.0, "h": 400.0, "h_ef": 300.0, "x": 100.0, "incl": 0.5, "v_d": 0.0, "sc": 1.0});
    let row = |entry: &str, num: serde_json::Value, text: serde_json::Value, at: Vec<f64>| serde_json::json!({"entry": entry, "case": {"annex": "En", "num": num, "text": text}, "at": at});
    let apex = serde_json::json!({"h_ap": 900.0, "alpha_ap_deg": 10.0});
    let radii = vec![3000.0, 12_000.0, 30_000.0];
    let rows = vec![
        row("T-45", notch, serde_json::json!({"class": "GL28h", "side": "support", "duration": "medium", "situation": "persistent"}), vec![0.0, 40.0, 100.0, 200.0, 280.0]),
        row("T-46", serde_json::json!({"h": 400.0}), serde_json::json!({"class": "GL28h"}), vec![0.0, 40.0, 100.0, 200.0]),
        row("T-31", apex.clone(), serde_json::json!({"class": "GL28h"}), radii.clone()),
        row("T-32", apex, serde_json::json!({"class": "GL28h"}), radii),
        row("T-33", serde_json::json!({"t_lam": 33.0}), serde_json::json!({"class": "GL28h"}), vec![3000.0, 7920.0, 8000.0, 30_000.0]),
    ];
    let oracle = oracle_mode("--curves", &serde_json::json!({"cases": rows}));
    let mut compared = 0;
    for (item, expected) in rows.iter().zip(oracle["cases"].as_array().unwrap()) {
        let entry = item["entry"].as_str().unwrap();
        let at: Vec<f64> = item["at"].as_array().unwrap().iter().map(|v| v.as_f64().unwrap()).collect();
        let num = |key: &str| item["case"]["num"][key].as_f64().unwrap_or(0.0);
        let alpha = num("alpha_ap_deg").to_radians();
        let rust: Vec<f64> = match entry {
            "T-45" => { let p = notch_probe(&case_of(item)).unwrap(); at.iter().map(|d| p.kv(1.0 - d / p.h)).collect() }
            "T-46" => at.iter().map(|d| notch_ft90(1.0, 1.0 - d / num("h"))).collect(),
            "T-31" => at.iter().map(|r| apex_kl(alpha, num("h_ap") / (r + 0.5 * num("h_ap")))).collect(),
            "T-32" => at.iter().map(|r| apex_kp(alpha, num("h_ap") / (r + 0.5 * num("h_ap")))).collect(),
            _ => at.iter().map(|r| apex_kr(*r, num("t_lam"))).collect(),
        };
        let values = expected["values"].as_array().unwrap();
        assert_eq!(values.len(), rust.len(), "{entry}");
        for ((x, r), v) in at.iter().zip(&rust).zip(values) {
            let py = v.as_f64().unwrap();
            assert!((r - py).abs() <= 1e-9 * py.abs().max(1.0), "{entry} at {x}: rust={r} numpy={py}");
            compared += 1;
        }
    }
    assert!(compared >= 19, "only {compared} values compared");
    assert!((notch_ft90(1.0, 0.9) - 0.0364).abs() < 1e-12 && (notch_ft90(1.0, 0.75) - 0.203_125).abs() < 1e-12, "F_t,90,d / V_d = 1.3 (3·0.1² − 2·0.1³) and 1.3 (3·0.25² − 2·0.25³)");
    assert!((apex_kr(3000.0, 33.0) - (0.76 + 0.001 * 3000.0 / 33.0)).abs() < 1e-12 && apex_kr(7920.0, 33.0) == 1.0, "k_r is 1 from r_in / t = 240");
    assert_eq!((hole_limit_ratio(), notch_na_min_ratio(), notch_na_max_distance_ratio()), (0.15, 0.5, 0.4));
}

#[test]
fn a_timber_concrete_composite_beam_matches_the_hand_values_and_the_newmark_oracle() {
    let case = Case::new("tcc", AnnexChoice::En).with_n("a1", 48_000.0).with_n("i1", 25.6e6).with_n("e1", 33_000.0).with_n("h1", 80.0).with_n("s1", 150.0).with_n("a2", 28_800.0).with_n("i2", 138.24e6).with_n("e2", 11_500.0).with_n("h2", 240.0).with_n("k", 15_000.0).with_n("l", 6000.0).with_n("m_d", 20e6).with_n("v_d", 10_000.0);
    let parts = vec![Part { a: 48_000.0, i: 25.6e6, e: 33_000.0, h: 80.0, s: 150.0 }, Part { a: 28_800.0, i: 138.24e6, e: 11_500.0, h: 240.0, s: 1.0 }];
    let service = joint_profile(&parts, 15_000.0, 6000.0, 20e6, 10_000.0, false);
    let rigid = joint_profile(&parts, 15_000.0, 6000.0, 20e6, 10_000.0, true);
    let ultimate = gamma_beam(&parts, ultimate_slip_modulus(15_000.0), 6000.0);
    assert!((service.gamma[0] - 0.187_174).abs() < 1e-6 && (service.ei_ef - 6.439_445e12).abs() < 1e7 && (rigid.ei_ef - 9.447_035e12).abs() < 1e7 && (ultimate.ei_ef - 5.732_267e12).abs() < 1e7);
    assert!((service.fibres[0].top + 5.7193).abs() < 1e-4 && (service.fibres[0].bottom - 2.4801).abs() < 1e-4 && (service.fibres[1].top + 1.5867).abs() < 1e-4 && (service.fibres[1].bottom - 6.9854).abs() < 1e-4, "slab on top is compressed, the timber carries tension at its bottom");
    assert!((service.fastener[0] - 5830.6).abs() < 0.1 && (service.slip[0] - 0.388_71).abs() < 1e-4 && service.slip_at(0, 3000.0, 6000.0) < 1e-9 && (service.slip_at(0, 0.0, 6000.0) - service.slip[0]).abs() < 1e-12, "the slip is largest at the support and zero at midspan");
    assert!(rigid.slip[0] == 0.0 && rigid.fibres[1].top > service.fibres[1].top, "a rigid composite takes less compression into the timber web");
    assert!(is_mineral_part(33_000.0) && !is_mineral_part(11_500.0) && !is_mineral_part(13_000.0));
    let out = evaluate_outcomes("T-90", &case).unwrap();
    let get = |key: &str| out.iter().find(|o| o.key == key).unwrap_or_else(|| panic!("outcome {key}")).capacity;
    assert!((get("ei_ef_u") - ultimate.ei_ef).abs() < 1.0 && (get("slip_support") * 1e3 - service.slip[0]).abs() < 1e-9);
    let oracle = oracle_mode("--joint", &serde_json::json!({"cases": [{"num": {"a1": 48000.0, "i1": 25.6e6, "e1": 33000.0, "h1": 80.0, "s1": 150.0, "a2": 28800.0, "i2": 138.24e6, "e2": 11500.0, "h2": 240.0, "k": 15000.0, "l": 6000.0, "m_d": 20e6, "v_d": 10000.0}}]}));
    let py = &oracle["cases"][0];
    let near = |a: f64, b: serde_json::Value| (a - b.as_f64().unwrap()).abs() <= 1e-9 * b.as_f64().unwrap().abs().max(1.0);
    for (rust, name) in [(&service, "service"), (&rigid, "rigid")] {
        assert!(near(rust.ei_ef, py[name]["ei"].clone()), "{name} EI");
        assert!(near(rust.fibres[0].top, py[name]["part1"][0].clone()) && near(rust.fibres[0].bottom, py[name]["part1"][1].clone()) && near(rust.fibres[1].top, py[name]["part2"][0].clone()) && near(rust.fibres[1].bottom, py[name]["part2"][1].clone()), "{name} fibres");
    }
    assert!(near(service.fastener[0], py["service"]["fastener"].clone()) && near(service.slip[0], py["service"]["slip"].clone()) && near(ultimate.ei_ef, py["ultimate"]["ei"].clone()));
}

#[test]
fn imposed_categories_f_and_g_read_their_table_a1_1_rows_through_the_shared_action_factors() {
    use semio_s_artifact_norm_en1995_model::{ActionKind as K, ImposedCategory as C};
    for annex in [AnnexParams::de(), AnnexParams::en()] {
        let factors = annex.factors;
        assert_eq!(psi_factors(&factors, K::Imposed, C::F), (0.7, 0.7, 0.6), "traffic area up to 30 kN");
        assert_eq!(psi_factors(&factors, K::Imposed, C::G), (0.7, 0.5, 0.3), "traffic area 30 to 160 kN");
        assert_eq!(psi_factors(&factors, K::Imposed, C::H), (0.0, 0.0, 0.0), "roofs");
        assert_eq!(psi_factors(&factors, K::Imposed, C::F), (factors.psi("F").psi_0, factors.psi("F").psi_1, factors.psi("F").psi_2), "the timber crate adds no table of its own");
    }
}

#[test]
fn bolts_in_plywood_state_that_the_nail_formula_is_unverified() {
    let case = |kind: &str| Case::new("ply", AnnexChoice::En).with_s("kind", kind).with_s("panel", "plywood").with_n("d", 12.0).with_n("rho_k1", 350.0).with_n("f_u", 400.0);
    let flagged = |kind: &str| evaluate_outcomes("T-70", &case(kind)).unwrap().iter().any(|o| o.key == "plywood_bolt_unverified");
    assert!(flagged("bolt") && flagged("dowel") && !flagged("nail"));
    let fh = embedment_probe(&case("bolt")).unwrap().at(0.0);
    assert!((fh - 0.11 * 350.0 * 12.0_f64.powf(-0.3)).abs() < 1e-12, "the nail value stays as the stand-in");
}

#[test]
fn the_de_floor_band_between_6_and_8_hz_requires_the_unit_load_criterion_and_nothing_else_is_invented() {
    let floor = |ei: f64, annex| Case::new("floor", annex).with_n("span_m", 4.0).with_n("ei_l", ei).with_n("mass_kg_m2", 150.0);
    let f1 = |ei: f64| floor_f1(4.0, ei, 150.0);
    let (low, high) = (0.8e6, 3.0e6);
    assert!(f1(low) > 6.0 && f1(low) < 8.0 && f1(high) > 8.0, "{} {}", f1(low), f1(high));
    let band = |ei: f64, annex| evaluate_outcomes("T-63", &floor(ei, annex)).unwrap().iter().any(|o| o.key == "additional_criterion");
    assert!(band(low, AnnexChoice::De) && !band(high, AnnexChoice::De) && !band(low, AnnexChoice::En));
}

/// 🔢️ A class or count with a fraction that an evaluator reads is refused by name and never cut to the lower class or count; the shared case rules refuse the ones it does not read.
#[test]
fn a_fraction_in_a_class_or_count_is_refused_and_named() {
    let mut tried = std::collections::BTreeSet::new();
    for (entry, case) in complete_cases() {
        for input in case_inputs::VOCABULARY.iter().filter(|input| input.whole && input.applies_to(&entry) && case.num.contains_key(input.key)) {
            let broken = case.clone().with_n(input.key, case.num[input.key] + 0.9);
            let Some(refusal) = evaluate_outcomes(&entry, &broken).err() else { continue };
            assert_eq!(refusal, Refusal::whole_number(input.key), "{entry}");
            let rows = evaluate_case(&entry, &broken);
            assert_eq!((rows.len(), rows[0].status, rows[0].remedies.len()), (1, CheckStatus::UnverifiedBasis, 1), "{entry} {}", input.key);
            let action = &rows[0].remedies[0].action;
            assert!(action.en.contains(input.en) && action.de.contains(input.de) && rows[0].explanation.de.contains("ganze Zahl"), "{entry} {}: {action:?}", input.key);
            tried.insert(input.key);
        }
    }
    assert!(tried.contains("sc") && tried.contains("n_layers") && tried.contains("n_members"), "{tried:?}");
    let deflection = complete_cases().into_iter().find(|(entry, _)| entry == "T-61").expect("T-61").1.with_n("k_def", 0.6).with_n("sc", 1.9);
    assert_eq!(deflection_probe(&deflection).err(), Some(Refusal::whole_number("sc")), "an entered k_def does not hide the fraction");
}

/// ⚖️ Whatever single input a case lacks or gets wrong, its refusal reads in both languages and names an input.
#[test]
fn every_refusal_is_bilingual_and_names_an_input() {
    semio_s_plugin_norm_compliance::refusal::law::assert_refusals_are_bilingual_and_name_an_input::<En1995Cases>();
}

/// 🪶️ A member without an action passes no check of a load effect on its own weight and names its actions, and so does an action of zero; a crowd on a footbridge is a load, and a failure under the own weight stays.
#[test]
fn a_member_without_an_action_passes_no_check_of_a_load_effect() {
    let row = |report: &CheckReport, id: &str| report.checks.iter().find(|c| c.id == id).cloned().unwrap_or_else(|| panic!("{id}"));
    let mut document = En1995Snapshot::compliant_building_beam();
    let id = document.members[0].id.clone();
    let loaded = report_of(&document);
    assert!(loaded.checks.iter().all(|c| c.id != format!("en1995.scope.actions.{id}")), "an entered load needs no note");
    let zero = {
        let mut action = document.members[0].actions[0].clone();
        (action.q_line_n_per_m, action.f_point_n, action.m_k_nm, action.v_k_n, action.n_k_n, action.n_t_k_n, action.f_c90_k_n) = (0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0);
        action
    };
    for actions in [Vec::new(), vec![zero]] {
        document.members[0].actions = actions;
        let report = report_of(&document);
        let named = row(&report, &format!("en1995.scope.actions.{id}"));
        assert_eq!((named.status, named.subject.path.as_str()), (CheckStatus::UnverifiedBasis, format!("members[id={id}].actions").as_str()));
        for check in ["6.1.6.bending", "6.1.7.shear", "7.2.winst", "7.2.wfin"] {
            let held = row(&report, &format!("en1995.{check}.{id}"));
            assert_eq!(held.status, CheckStatus::UnverifiedBasis, "{check}");
            assert!(held.explanation.en.contains("No pass: the member has no action") && held.explanation.de.contains("Nicht erfüllt: das Bauteil hat keine Einwirkung"), "{check}: {:?}", held.explanation);
        }
        assert!(report.checks.iter().filter(|c| c.id.starts_with("en1995.7.3.")).all(|c| !c.explanation.en.contains("has no action")), "the vibration compares no load effect");
    }
    let heavy = report_of(&effect_document("effects-self-weight-fail"));
    assert_eq!(row(&heavy, "en1995.2.uls.bending.beam-B1").status, CheckStatus::Fail);
    let bridge = report_of(&effect_document("entered-inputs-pass"));
    assert!(bridge.checks.iter().all(|c| c.id != "en1995.scope.actions.girder" && !(c.id.ends_with(".girder") && c.explanation.en.contains("has no action"))));
}

/// 🗣️ A refused case says why in English and German and its remedy names the inputs to correct.
#[test]
fn a_refused_case_is_explained_in_both_languages_and_names_its_inputs() {
    let shear = |v: f64| Case::new("r", AnnexChoice::En).with_s("class", "GL28h").with_s("situation", "persistent").with_s("duration", "medium").with_n("sc", 1.0).with_n("b", 160.0).with_n("h", 400.0).with_n("v", v);
    let board = Case::new("r", AnnexChoice::En).with_s("class", "C24").with_s("duration", "medium").with_s("material", "osb3").with_n("sc", 3.0);
    for (entry, case, code, keys) in [
        ("T-02", board.clone(), "value.k-mod-not-given", vec!["sc"]),
        ("T-04", board, "value.k-def-not-given", vec!["material", "sc"]),
        ("T-15", shear(10_000.0).with_n("v_point", 20_000.0).with_n("a_support", 100.0), "input.inconsistent", vec!["v_point", "v"]),
        ("T-15", shear(-1.0), "input.out-of-range", vec!["v"]),
        ("T-01", Case::new("r", AnnexChoice::En).with_s("class", "C99"), "input.not-offered", vec!["class"]),
        ("T-60", Case::new("r", AnnexChoice::En).with_s("class", "C24").with_n("b", 0.0).with_n("h", 200.0), "input.no-cross-section", vec!["b", "h"]),
        ("T-97", Case::new("r", AnnexChoice::En).with_n("n_layers", 0.0), "input.out-of-range", vec!["n_layers"]),
        ("T-14", shear(1.0).with_s("duration", "weekly"), "input.not-offered", vec!["duration"]),
    ] {
        let refusal = evaluate_outcomes(entry, &case).err().unwrap_or_else(|| panic!("{entry} is not refused"));
        assert_eq!((refusal.code, refusal.fields.iter().map(String::as_str).collect::<Vec<_>>()), (code, keys.clone()), "{entry}: {refusal}");
        let rows = evaluate_case(entry, &case);
        assert_eq!((rows.len(), rows[0].status), (1, CheckStatus::UnverifiedBasis), "{entry}");
        assert_eq!(semio_s_plugin_norm_compliance::german_check_leaks(&rows), Vec::<String>::new(), "{entry}");
        assert_ne!(rows[0].explanation.en, rows[0].explanation.de, "{entry}");
        assert!([&rows[0].explanation.en, &rows[0].explanation.de].into_iter().all(|text| !text.contains(['{', '}'])), "{entry}: {:?}", rows[0].explanation);
        let named: Vec<&str> = rows[0].remedies.iter().map(|remedy| remedy.target.path.rsplit("[id=").next().unwrap_or_default().trim_end_matches("].value")).collect();
        assert_eq!(named, keys, "{entry}");
    }
}

#[test]
fn a_tapered_beam_is_governed_at_the_section_of_its_moment_line_and_not_at_midspan() {
    let alpha = 0.05_f64.atan().to_degrees();
    let case = |load: &str| Case::new("tp", AnnexChoice::En).with_n("point_share", 0.0).with_s("situation", "persistent").with_s("class", "GL28h").with_s("side", "tension").with_s("duration", "medium").with_n("sc", 1.0).with_n("b", 160.0).with_n("h", 800.0).with_n("alpha_deg", alpha).with_n("m_d", 100e6).with_n("l", 8000.0).with_s("load_case", load);
    let p = taper_probe(&case("udl_ss")).unwrap();
    let g = p.governing();
    assert!((g.x - 3200.0).abs() < 1e-3, "x* = l / (2 + c) with c = l tan α / h = 0.5, not midspan: {}", g.x);
    assert!((g.h - 960.0).abs() < 1e-3 && (g.m - 0.96e8).abs() < 1.0, "h(x*) = 960 mm, M(x*) = 4 ξ (1 − ξ) M = 0.96 M: {g:?}");
    assert!((g.sigma - 3.90625).abs() < 1e-9, "σ* = 6 M / (b h² (1 + c)) = 6e8 / (160 · 640000 · 1.5) = 3.90625 N/mm²: {}", g.sigma);
    assert!((g.fmd - 17.92).abs() < 1e-9 && (g.k - 0.875_71).abs() < 1e-4 && (g.tapered - 0.248_925).abs() < 1e-5, "{g:?}");
    let mid = p.section(4000.0);
    assert!(mid.sigma < g.sigma && (mid.sigma - 3.75).abs() < 1e-9 && mid.tapered < g.tapered, "midspan (σ = 3.75 N/mm²) underestimates the governing section by 4 %");
    let bare = Case::new("tp", AnnexChoice::En).with_s("side", "tension").with_s("situation", "persistent").with_s("class", "GL28h").with_s("duration", "medium").with_n("sc", 1.0).with_n("b", 160.0).with_n("h", 800.0).with_n("alpha_deg", alpha).with_n("m_d", 100e6);
    assert!(taper_probe(&bare).is_err(), "a constant moment is no moment line: the fallback is gone");
    assert!(evaluate_outcomes("T-30", &bare).is_err() && evaluate_outcomes("T-30", &bare.clone().with_s("load_case", "udl_ss")).is_err(), "span and load case are both required");
    let refused = evaluate_outcomes("T-30", &bare).err().expect("refusal");
    assert_eq!((refused.code, refused.fields.as_slice()), ("input.moment-line", ["l".to_owned(), "load_case".to_owned()].as_slice()));
    let out = evaluate_outcomes("T-30", &case("udl_ss")).unwrap();
    let get = |key: &str| out.iter().find(|o| o.key == key).unwrap_or_else(|| panic!("outcome {key}"));
    assert!((get("tapered_edge").demand - 3.90625e6).abs() < 1e-3 && (get("governing_section").capacity - 3.2).abs() < 1e-9);
    let mixed = case("udl_ss").with_n("point_share", 0.5);
    let cases = ["udl_ss", "point_mid", "cantilever_udl", "cantilever_point"].map(|load| (load, if load == "udl_ss" { mixed.clone() } else { case(load) }));
    let rows: Vec<serde_json::Value> = cases.iter().map(|(_, c)| serde_json::json!({"entry": "T-30-governing", "case": {"annex": "En", "num": c.num, "text": c.text}, "at": []})).collect();
    let oracle = oracle_mode("--curves", &serde_json::json!({"cases": rows}));
    for ((load, c), expected) in cases.iter().zip(oracle["cases"].as_array().unwrap()) {
        let (x, ratio) = (expected["values"][0].as_f64().unwrap(), expected["values"][1].as_f64().unwrap());
        let g = taper_probe(c).unwrap().governing();
        assert!((g.x - x).abs() <= 0.05 && (g.tapered - ratio).abs() <= 1e-9 * ratio.max(1.0), "{load}: rust x={} u={} numpy x={x} u={ratio}", g.x, g.tapered);
    }
    let grid = serde_json::json!({"cases": [{"entry": "T-30", "case": {"annex": "En", "num": mixed.num, "text": mixed.text}, "at": [0.0, 1000.0, 3200.0, 4000.0, 7000.0, 8000.0]}]});
    let curve = oracle_mode("--curves", &grid);
    let along = taper_probe(&mixed).unwrap();
    for (x, v) in [0.0, 1000.0, 3200.0, 4000.0, 7000.0, 8000.0].iter().zip(curve["cases"][0]["values"].as_array().unwrap()) {
        let py = v.as_f64().unwrap();
        assert!((along.section(*x).tapered - py).abs() <= 1e-9 * py.abs().max(1.0), "section at {x}");
    }
}

#[test]
fn the_moment_shapes_of_the_taper_check_peak_at_one_and_follow_the_load_case() {
    for load in ["udl_ss", "udl", "point_mid", "cantilever_udl", "cantilever_point", "two_span_udl", "two_span_point"] {
        let peak = (0..=100).map(|i| moment_shape(load, 0.3, f64::from(i) / 100.0).unwrap()).fold(0.0_f64, f64::max);
        assert!((peak - 1.0).abs() < 1e-12, "{load} peaks at one");
    }
    assert!((moment_shape("udl_ss", 0.0, 0.25).unwrap() - 0.75).abs() < 1e-12 && (moment_shape("point_mid", 0.0, 0.25).unwrap() - 0.5).abs() < 1e-12);
    assert!((moment_shape("cantilever_udl", 0.0, 0.5).unwrap() - 0.25).abs() < 1e-12 && (moment_shape("cantilever_point", 0.0, 0.5).unwrap() - 0.5).abs() < 1e-12);
    assert!((moment_shape("udl_ss", 0.5, 0.25).unwrap() - 0.625).abs() < 1e-12 && moment_shape("two_span", 0.0, 0.5).is_none());
    let signed = |load: &str, share: f64, xi: f64| moment_signed(load, share, xi).unwrap();
    assert!((signed("two_span_udl", 0.0, 0.5) - 1.0).abs() < 1e-12, "the interior support carries the peak (q L²/8)");
    assert!((signed("two_span_udl", 0.0, 0.1875) + 0.5625).abs() < 1e-12, "the field moment 9/128 q L² is 9/16 of the support moment and turns against it");
    assert!(signed("two_span_udl", 0.0, 0.375).abs() < 1e-12 && signed("two_span_udl", 0.0, 0.0).abs() < 1e-12, "no moment at the end support and at x = 3/4 L");
    assert!((signed("two_span_point", 0.0, 0.5) - 1.0).abs() < 1e-12 && (signed("two_span_point", 0.0, 0.25) + 5.0 / 6.0).abs() < 1e-12, "3 P L / 16 at the support, 5 P L / 32 under the load: 5/6 of it");
    assert!((signed("two_span_udl", 0.4, 0.25) - (0.6 * (4.0 * 0.25 - 3.0 * 0.5) + 0.4 * (16.0 / 3.0 * 0.0 - 5.0 / 3.0 * 0.5))).abs() < 1e-12, "a mixture weights both shapes by the point share");
    assert!((0..=100).all(|i| signed("udl_ss", 0.3, f64::from(i) / 100.0) >= 0.0 && signed("cantilever_udl", 0.0, f64::from(i) / 100.0) >= 0.0), "single members keep the sign of their peak");
}

#[test]
fn the_taper_moment_line_is_the_shared_mechanics_line_for_any_member_configuration() {
    use semio_s_plugin_norm_mechanics::{BeamSupports, MomentLine as Statics, PointLoad, SpanLoad};
    let three = MomentLine::build(BeamSupports::Pinned, 3, 6000.0, 0.0).unwrap();
    assert!((three.span - 18_000.0).abs() < 1e-9, "three spans of 6 m");
    let near = |a: f64, b: f64, what: &str| assert!((a - b).abs() < 1e-9, "{what}: {a} vs {b}");
    near(three.signed(1.0 / 3.0), 1.0, "support B carries the peak q L²/10");
    near(three.signed(0.4 / 3.0), -0.8, "end field 0.08 q L² against 0.1 q L²");
    near(three.signed(0.5), -0.25, "middle field 0.025 q L² against 0.1 q L²");
    near(three.signed(0.0), 0.0, "end support");
    let tip = MomentLine::build(BeamSupports::Cantilever, 1, 3000.0, 1.0).unwrap();
    near(tip.signed(0.0), 1.0, "fixed end");
    near(tip.signed(0.5), 0.5, "tip load: linear");
    near(tip.signed(1.0), 0.0, "free end");
    let mixed = MomentLine::of("two_span_udl", 0.4, 6000.0).unwrap();
    let (l, q, p) = (6000.0, 0.6 * 8.0 / (6000.0 * 6000.0), 0.4 * 16.0 / (3.0 * 6000.0));
    let load = SpanLoad { udl: q, points: vec![PointLoad { at: l / 2.0, force: p }] };
    let direct = Statics::continuous(&[l, l], &[load.clone(), load], false).unwrap();
    for i in 0..=24 {
        let xi = f64::from(i) / 24.0;
        near(mixed.signed(xi), direct.moment_at(xi * 2.0 * l) / direct.support_moment(1), "mixture equals the mechanics line");
    }
    assert!(MomentLine::of("two_span", 0.0, 6000.0).is_none() && MomentLine::of("udl_ss", 0.0, 0.0).is_none() && MomentLine::build(BeamSupports::Pinned, 0, 1.0, 0.0).is_none());
}

fn continuous_case(load: &str, share: f64) -> Case {
    let alpha = 0.05_f64.atan().to_degrees();
    Case::new("tp", AnnexChoice::En).with_s("situation", "persistent").with_s("class", "GL28h").with_s("side", "tension").with_s("duration", "medium").with_n("sc", 1.0).with_n("b", 160.0).with_n("h", 800.0).with_n("alpha_deg", alpha).with_n("m_d", 100e6).with_n("l", 6000.0).with_s("load_case", load).with_n("point_share", share)
}

#[test]
fn a_continuous_tapered_beam_is_checked_on_both_edge_states_along_both_spans() {
    let udl = taper_probe(&continuous_case("two_span_udl", 0.0)).unwrap();
    assert!((udl.line.span - 12_000.0).abs() < 1e-9, "the sweep runs over both spans of 6 m");
    let g = udl.governing();
    let sigma_support = 6.0 * 1.0e8 / (160.0 * 1100.0 * 1100.0);
    assert!((g.x - 6000.0).abs() < 1e-3 && g.tension && (g.h - 1100.0).abs() < 1e-9 && (g.m - 1.0e8).abs() < 1.0, "hogging support: M = q L²/8 = M_d at h = 800 + 6000 · 0.05 = 1100 mm, tapered edge in tension: {g:?}");
    assert!((g.sigma - sigma_support).abs() < 1e-9 && (sigma_support - 3.099_173_553_7).abs() < 1e-9, "σ = 6 M / (b h²) = 6e8 / (160 · 1.21e6)");
    assert!((g.k - 0.875_71).abs() < 1e-4 && (g.tapered - 0.197_494).abs() < 1e-6, "tension edge k_m,α (6.38) 0.87571: {g:?}");
    let field = udl.section(2250.0);
    assert!(!field.tension && (field.m - 0.5625e8).abs() < 1.0 && (field.h - 912.5).abs() < 1e-9, "x = 3/8 L: M = 9/16 M_d against the support, the tapered edge is in compression: {field:?}");
    assert!((field.sigma - 6.0 * 0.5625e8 / (160.0 * 912.5 * 912.5)).abs() < 1e-9 && (field.k - 0.965_88).abs() < 1e-4 && (field.tapered - 0.146_361).abs() < 1e-6, "compression edge k_m,α (6.39) 0.96588: {field:?}");
    assert!(field.tapered < g.tapered, "under a uniform load the support governs");
    let point = taper_probe(&continuous_case("two_span_point", 0.0)).unwrap().governing();
    assert!((point.x - 3000.0).abs() < 1e-3 && !point.tension && (point.m - 5.0 / 6.0 * 1.0e8).abs() < 1.0 && (point.h - 950.0).abs() < 1e-9, "under midspan loads the field section below the load governs, in compression: {point:?}");
    assert!((point.sigma - 3.462_603_878_1).abs() < 1e-8 && (point.tapered - 0.200_051).abs() < 1e-6 && point.tapered > g.tapered, "σ = 6 · 5/6 M / (b · 950²) = 3.4626 N/mm² on the deeper compression edge exceeds the support: {point:?}");
    let outcomes = evaluate_outcomes("T-30", &continuous_case("two_span_point", 0.0)).unwrap();
    let get = |key: &str| outcomes.iter().find(|o| o.key == key).unwrap_or_else(|| panic!("outcome {key}"));
    assert!((get("governing_section").capacity - 3.0).abs() < 1e-9 && get("tapered_edge").steps.en.contains("compression edge") && get("tapered_edge").steps.de.contains("Druckrand"), "{:?}", get("tapered_edge").steps);
    let cases = [continuous_case("two_span_udl", 0.0), continuous_case("two_span_point", 0.0), continuous_case("two_span_udl", 0.4)];
    let rows: Vec<serde_json::Value> = cases.iter().map(|c| serde_json::json!({"entry": "T-30-governing", "case": {"annex": "En", "num": c.num, "text": c.text}, "at": []})).collect();
    let oracle = oracle_mode("--curves", &serde_json::json!({"cases": rows}));
    for (c, expected) in cases.iter().zip(oracle["cases"].as_array().unwrap()) {
        let (x, ratio) = (expected["values"][0].as_f64().unwrap(), expected["values"][1].as_f64().unwrap());
        let g = taper_probe(c).unwrap().governing();
        assert!((g.x - x).abs() <= 0.05 && (g.tapered - ratio).abs() <= 1e-9 * ratio.max(1.0), "rust x={} u={} numpy x={x} u={ratio}", g.x, g.tapered);
    }
    let at = [0.0, 1500.0, 2250.0, 3000.0, 4500.0, 6000.0, 9000.0, 11_000.0, 12_000.0];
    for c in &cases {
        let curve = oracle_mode("--curves", &serde_json::json!({"cases": [{"entry": "T-30", "case": {"annex": "En", "num": c.num, "text": c.text}, "at": at}]}));
        let probe = taper_probe(c).unwrap();
        for (x, v) in at.iter().zip(curve["cases"][0]["values"].as_array().unwrap()) {
            let py = v.as_f64().unwrap();
            assert!((probe.section(*x).tapered - py).abs() <= 1e-9 * py.abs().max(1.0), "section at {x}: rust {} numpy {py}", probe.section(*x).tapered);
        }
    }
}

#[test]
fn forces_without_loads_are_resolved_to_a_line_and_point_load_by_statics_or_refused() {
    use semio_s_artifact_norm_en1995_model::SupportType;
    let mut member = En1995Snapshot::compliant_building_beam().members.remove(0);
    for (support, name, span, q, p) in [(SupportType::SimplySupported, "simply_supported", 4.0, 10_000.0, 8_000.0), (SupportType::Cantilever, "cantilever", 3.0, 5_000.0, 6_000.0), (SupportType::ContinuousTwoSpan, "continuous_two_span", 4.5, 4_000.0, 10_000.0)] {
        member.support = support;
        member.span_m = span;
        let (wq, wp) = Profile::of(&member, q, p).unwrap().moment_weights();
        let (m, v) = match support {
            SupportType::SimplySupported => (wq + wp, q * span / 2.0 + p / 2.0),
            SupportType::Cantilever => (wq + wp, q * span + p),
            SupportType::ContinuousTwoSpan => (wq + wp, 5.0 * q * span / 8.0 + 11.0 * p / 16.0),
        };
        let back = Profile::from_forces(&member, m, v).unwrap_or_else(|| panic!("{name}"));
        let (bq, bp) = back.moment_weights();
        assert!((bq - wq).abs() < 1e-6 * m && (bp - wp).abs() < 1e-6 * m, "{name}: the line load {q} N/m and the point load {p} N are recovered");
        let oracle = oracle_mode("--curves", &serde_json::json!({"cases": [{"entry": "T-30-statics", "case": {"annex": "En", "num": {"l": span, "m_d": m, "v_d": v}, "text": {"support": name}}, "at": []}]}));
        let values: Vec<f64> = oracle["cases"][0]["values"].as_array().unwrap().iter().map(|x| x.as_f64().unwrap()).collect();
        assert!((values[0] - q).abs() < 1e-6 * q && (values[1] - p).abs() < 1e-6 * p && (values[2] - bp / (bq + bp)).abs() < 1e-9, "{name}: numpy.linalg.solve gives {values:?}");
    }
    member.support = SupportType::SimplySupported;
    member.span_m = 4.0;
    assert!((Profile::from_forces(&member, 28_000.0, 24_000.0).unwrap().moment_weights().0 - 20_000.0).abs() < 1e-6, "q L² / 8 = 20 kN m of 10 kN/m over 4 m");
    assert!(Profile::from_forces(&member, 20_000.0, 0.0).is_none(), "a moment without shear force needs a negative line load");
    assert!(Profile::from_forces(&member, 20_000.0, 50_000.0).is_none(), "V L above 4 M needs a negative point load");
    assert!(Profile::from_forces(&member, 0.0, 10_000.0).is_none(), "no moment, no line");
    let action = |m_k_nm: f64, v_k_n: f64| semio_s_artifact_norm_en1995_model::CharacteristicAction { q_line_n_per_m: 0.0, f_point_n: 0.0, m_k_nm, v_k_n, n_k_n: 0.0, n_t_k_n: 0.0, f_c90_k_n: 0.0, ..member.actions[0].clone() };
    let combined = |m: f64, v: f64| {
        let mut with_own_weight = member.clone();
        with_own_weight.actions = vec![action(m, v)];
        enumerate_combos(&with_own_weight, &AnnexParams::en()).into_iter().filter(|c| c.kind.ultimate() && c.m_ed_nm > m).map(|c| (Profile::of_combo(&with_own_weight, &c), c)).collect::<Vec<_>>()
    };
    let (refused, resolved) = (combined(20_000.0, 0.0), combined(28_000.0, 24_000.0));
    assert!(!refused.is_empty() && refused.iter().all(|(profile, c)| c.q_ed_line > 0.0 && profile.is_none()), "the own weight lends its shape to no moment entered without a shear force");
    assert!(!resolved.is_empty() && resolved.iter().all(|(profile, c)| profile.is_some_and(|p| p.moment_weights().1 > 0.0 && (p.moment_weights().0 + p.moment_weights().1 - c.m_ed_nm).abs() < 1e-6 * c.m_ed_nm)), "entered forces and own weight together keep the midspan load");
}

#[test]
fn the_entities_of_a_continuous_or_force_only_member_are_swept_or_refused_with_a_localized_reason() {
    use semio_s_artifact_norm_en1995_model::{ActionKind, CharacteristicAction, ImposedCategory, LoadDurationClass, SupportType};
    let forces = |m: f64, v: f64| CharacteristicAction { id: "g".into(), kind: ActionKind::Permanent, category: ImposedCategory::NotImposed, load_duration: LoadDurationClass::Permanent, q_line_n_per_m: 0.0, f_point_n: 0.0, m_k_nm: m, v_k_n: v, n_k_n: 0.0, n_t_k_n: 0.0, f_c90_k_n: 0.0 };
    let loads = |q: f64, f: f64| CharacteristicAction { q_line_n_per_m: q, f_point_n: f, ..forces(0.0, 0.0) };
    let check_of = |d: &En1995Snapshot, entity: &str, prefix: &str| {
        let report = evaluate_structure(d);
        report.checks.iter().find(|c| c.subject.entity_id == entity && c.id.starts_with(prefix)).cloned().unwrap_or_else(|| panic!("{entity} {prefix}"))
    };
    let row_of = |d: &En1995Snapshot, index: usize| drawing_row(d, "tapers", index).expect("taper row").0;
    let mut d = entity_demo_document();
    d.members[0].support = SupportType::ContinuousTwoSpan;
    d.members[0].span_m = 4.5;
    d.members[0].actions = vec![loads(4_000.0, 10_000.0)];
    let row = row_of(&d, 1);
    let text = |key: &str| row.texts.iter().find(|t| t.id == key).map(|t| t.value.clone());
    let number = |key: &str| row.numbers.iter().find(|n| n.id == key).map(|n| n.value).expect(key);
    assert_eq!(text("load_case").as_deref(), Some("two_span_udl"), "two spans under a line and midspan loads: the line load names the case, the point share carries the rest");
    let (wq, wp) = Profile::of(&d.members[0], 4_000.0, 10_000.0).unwrap().moment_weights();
    assert!((number("point_share") - wp / (wq + wp)).abs() < 1e-12 && (number("l") - 4500.0).abs() < 1e-9);
    let swept = check_of(&d, "taper-2", "en1995.t-30.governing_section");
    assert_ne!(swept.status, semio_s_plugin_norm_compliance::CheckStatus::NotApplicable);
    assert!(!swept.explanation.en.contains("LVL"), "glulam has no LVL size exponent to assume: {}", swept.explanation.en);
    d.members[0].actions = vec![forces(18_562.5, 18_125.0)];
    let derived = row_of(&d, 1);
    assert_eq!(derived.texts.iter().find(|t| t.id == "load_case").map(|t| t.value.as_str()), Some("two_span_udl"), "forces without loads: q = 4 kN/m and P = 10 kN by statics");
    d.members[0].actions = vec![forces(20_000.0, 0.0)];
    let refused = check_of(&d, "taper-2", "en1995.t-30");
    assert_eq!(refused.status, semio_s_plugin_norm_compliance::CheckStatus::UnverifiedBasis, "forces that are no line plus midspan load are refused, never swept at a constant moment");
    assert!(refused.explanation.en.contains("moment line") && refused.explanation.de.contains("Momentenlinie"), "{:?}", refused.explanation);
    let apex = check_of(&d, "taper-1", "en1995.t-31");
    assert_eq!(apex.status, semio_s_plugin_norm_compliance::CheckStatus::UnverifiedBasis, "the apex moment needs the moment line as well");
    d.members[0].support = SupportType::Cantilever;
    d.members[0].span_m = 3.0;
    d.members[0].actions = vec![loads(5_000.0, 0.0)];
    let cantilever = check_of(&d, "taper-1", "en1995.t-31.apex_bending");
    d.members[0].support = SupportType::SimplySupported;
    d.members[0].actions = vec![loads(5_000.0, 0.0)];
    let simple = check_of(&d, "taper-1", "en1995.t-31.apex_bending");
    assert!(simple.utilization > 0.0 && (cantilever.utilization - simple.utilization).abs() < 1e-9 * simple.utilization, "the apex of a cantilever with q = 5 kN/m over 3 m carries M(l/2) = q (l/2)² / 2 = q l² / 8 = 5.625 kN m, exactly the midspan moment of the simply supported beam with the same load");
}

/// ⚖️ Every combination pairs its own effects with its own load duration: a relieving permanent action takes γ_G,inf = 1.0 (11 · 1.0 − 33 · 1.5 = −38.5 kN/m), an accidental action joins the characteristic permanent one (5 + 60 = 65 kN/m) and the permanent action alone keeps k_mod = 0.6 (1.35 · 20 = 27 kN).
#[test]
fn combinations_carry_relieving_accidental_and_long_lasting_actions() {
    let params = AnnexParams::en();
    let uplift = enumerate_combos(&effect_document("effects-uplift-fail").members[0], &params);
    let line = |id: &str| uplift.iter().find(|c| c.id == id).unwrap_or_else(|| panic!("{id}")).q_ed_line;
    assert!((line("uls.6.10.lead.w") + 34_650.0).abs() < 1e-6, "11 · 1.35 − 33 · 1.5 = −34.65 kN/m");
    assert!((line("uls.6.10.lead.w.fav") + 38_500.0).abs() < 1e-6 && (line("uls.g") - 14_850.0).abs() < 1e-6);
    let accidental = effect_document("effects-accidental-fail");
    let struck = enumerate_combos(&accidental.members[0], &params).into_iter().find(|c| c.kind == ComboKind::Accidental).expect("accidental");
    assert!((struck.q_ed_line - 65_000.0).abs() < 1e-6 && struck.duration == LoadDuration::Instantaneous);
    assert!((params.gamma_m_connection_in(ComboKind::Accidental) - 1.0).abs() < 1e-12 && (params.gamma_m_connection_in(ComboKind::Uls) - 1.3).abs() < 1e-12);
    let lasting = enumerate_connection_combos(&effect_document("effects-duration-fail").connections[0], &params);
    let permanent = lasting.iter().find(|c| c.id == "uls.dur.Permanent.g").expect("permanent subset");
    assert!((permanent.n_ed_n - 27_000.0).abs() < 1e-6 && permanent.duration == LoadDuration::Permanent);
}

/// ↔️ The interior support of two equal spans carries 10/8 q L = 1.25 · 25.8 · 5 = 161.25 kN, both shear forces together.
#[test]
fn the_support_pressure_of_two_spans_is_the_interior_reaction() {
    let document = effect_document("effects-two-span-fail");
    let combos = enumerate_combos(&document.members[0], &AnnexParams::en());
    let governing = governing_uls(&combos).expect("uls");
    assert!((governing.f_c90_ed_n - 161_250.0).abs() < 1e-6 && (governing.v_ed_n - 80_625.0).abs() < 1e-6, "{governing:?}");
}

/// 🔖️ Every check of a member and a connection cites the action factors of its own combination, not only the first one; a serviceability check cites no partial factor.
#[test]
fn every_check_cites_the_factors_of_its_own_combination() {
    let report = report_of(&En1995Snapshot::compliant_building_beam());
    let cites = |id: &str, part: &str| check(&report, id).ndps().iter().any(|read| read.contains(part));
    for id in ["en1995.6.1.6.bending.beam-B1", "en1995.6.1.7.shear.beam-B1", "en1995.6.1.5.c90.beam-B1", "en1995.8.2.2.johansen.conn-C1"] {
        assert!(cites(id, "ndp.en1990.gG_sup.") && cites(id, "ndp.en1990.kfi.") && cites(id, "ndp.en1995.kmod."), "{id}: {:?}", check(&report, id).ndps());
    }
    for id in ["en1995.7.2.winst.beam-B1", "en1995.7.2.wfin.beam-B1"] {
        assert!(!cites(id, "ndp.en1990.gG_sup.") && !cites(id, "ndp.en1995.kmod.") && !check(&report, id).ndps().is_empty(), "{id}: {:?}", check(&report, id).ndps());
    }
    assert!(cites("en1995.7.2.wfin.beam-B1", "ndp.en1995.kdef.") && !cites("en1995.7.2.winst.beam-B1", "ndp.en1995.kdef."));
}

/// 🧮️ The combinations meet the hand-computed vectors of EN 1990 (`📇️registry/🧮️combination-vectors`): every effect, interaction and utilisation of the fundamental, accidental, characteristic, frequent and quasi-permanent situation, with the permanent loads of one source entered as one action and all effects of a case in one set of actions. Not run: the equilibrium set and the seismic situation, which EN 1995 documents do not have.
#[test]
fn combinations_meet_the_shared_vectors_of_en_1990() {
    let path = family_any_dir().join("../../../../../../📇️registry/🧮️combination-vectors/🧫️fixtures/🔣️.json");
    let vectors: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))).expect("vectors");
    let factors = AnnexParams::en().factors;
    let row = |id: &str, family: Family, psi: (f64, f64, f64)| ActionRow { id: id.into(), name: semio_s_plugin_norm_compliance::LocalizedCopy::new(id, id), family, duration: LoadDuration::Medium, gamma_q: factors.gamma_q_building(), gamma_ndps: Vec::new(), psi, psi_ndps: Vec::new(), internals: ActionInternals::default() };
    let mut compared = 0;
    for case in vectors["cases"].as_array().expect("cases") {
        let (effects, loads) = (case["effects"].as_array().expect("effects"), case["loads"].as_array().expect("loads"));
        let mut rows: Vec<ActionRow> = Vec::new();
        for load in loads {
            let psi = |k: usize| load["psi"][k].as_f64().unwrap_or(1.0);
            let (family, name) = match load["class"].as_str().expect("class") {
                "permanent" => (Family::Permanent, "source"),
                "variable" => (Family::Variable, "id"),
                "accidental" => (Family::Accidental, "id"),
                _ => continue,
            };
            let name = load[name].as_str().expect("name");
            let at = rows.iter().position(|r| r.id == name).unwrap_or_else(|| {
                rows.push(row(name, family, (psi(0), psi(1), psi(2))));
                rows.len() - 1
            });
            let share = |k: usize| effects.get(k).map_or(0.0, |e| e["characteristic"][load["id"].as_str().expect("id")].as_f64().expect("share"));
            rows[at].internals.m_k_nm += share(0);
            rows[at].internals.v_k_n += share(1);
            rows[at].internals.n_k_n += share(2);
        }
        let combos = combine_rows(&rows, &factors, false);
        for expected in case["situations"].as_array().expect("situations") {
            let kind = match expected["situation"].as_str().expect("situation") {
                "fundamental" => ComboKind::Uls,
                "accidental" => ComboKind::Accidental,
                "characteristic" => ComboKind::SlsCharacteristic,
                "frequent" => ComboKind::SlsFrequent,
                "quasiPermanent" => ComboKind::SlsQuasiPermanent,
                _ => continue,
            };
            let acting: Vec<[f64; 3]> = combos.iter().filter(|c| c.kind == kind).map(|c| [c.m_ed_nm, c.v_ed_n, c.n_ed_n]).collect();
            let largest = |of: &dyn Fn(&[f64; 3]) -> f64| acting.iter().map(of).fold(f64::MIN, f64::max);
            let mut meets = |what: &str, found: f64, hand: &serde_json::Value| {
                let hand = hand.as_f64().expect("hand value");
                assert!((found - hand).abs() < 1e-6, "{} {kind:?} {what}: {found} instead of {hand}", case["id"]);
                compared += 1;
            };
            for (k, effect) in effects.iter().enumerate() {
                let id = effect["id"].as_str().expect("effect");
                meets(id, largest(&|e| e[k]), &expected["effects"][id]["max"]["value"]);
                meets(id, -largest(&|e| -e[k]), &expected["effects"][id]["min"]["value"]);
                if let Some(utilisation) = expected["utilisations"].get(id) {
                    let limit = |side: &str| expected["resistances"][id][side].as_f64().expect("resistance");
                    meets(id, largest(&|e| (e[k] / limit("positive")).max(-e[k] / limit("negative"))), utilisation);
                }
            }
            for interaction in case["interactions"].as_array().expect("interactions") {
                let id = interaction["id"].as_str().expect("interaction");
                let weight = |k: usize| effects.get(k).and_then(|e| interaction["weights"][e["id"].as_str().expect("effect")].as_f64()).unwrap_or(0.0);
                if let Some(value) = expected["interactions"].get(id) {
                    meets(id, largest(&|e| (0..3).map(|k| weight(k) * e[k]).sum()), &value["value"]);
                }
            }
        }
    }
    assert!(compared >= 60, "only {compared} vector values compared");
}

/// 🧭️ Relief belongs to the interaction, not to the action. With N/200 + M/100, a permanent action of 100 kN and -5 kN m counts 0.45, an imposed one of -50 kN and 10 kN m counts -0.15 and a wind of 30 kN m counts 0.30: 1.35 · 0.45 + 1.5 · 0.30 = 1.0575 without the imposed action, where keeping it because it adds moment gives 0.90.
#[test]
fn relief_is_decided_per_effect_and_per_interaction() {
    let factors = AnnexParams::en().factors;
    let row = |id: &str, family: Family, n: f64, m: f64| ActionRow { id: id.into(), name: semio_s_plugin_norm_compliance::LocalizedCopy::new(id, id), family, duration: LoadDuration::Medium, gamma_q: 1.5, gamma_ndps: Vec::new(), psi: (0.7, 0.5, 0.3), psi_ndps: Vec::new(), internals: ActionInternals { n_k_n: n, m_k_nm: m, ..ActionInternals::default() } };
    let combos = combine_rows(&[row("g", Family::Permanent, 100.0, -5.0), row("q", Family::Variable, -50.0, 10.0), row("w", Family::Variable, 0.0, 30.0)], &factors, false);
    let largest = |of: &dyn Fn(&LoadCombo) -> f64| combos.iter().filter(|c| c.kind == ComboKind::Uls).map(of).fold(f64::MIN, f64::max);
    for (found, hand) in [(largest(&|c| c.n_ed_n / 200.0 + c.m_ed_nm / 100.0), 1.0575), (largest(&|c| c.n_ed_n), 135.0), (largest(&|c| c.m_ed_nm), 50.5)] {
        assert!((found - hand).abs() < 1e-9, "{found} instead of {hand}");
    }
    assert_eq!(combos.iter().map(|c| c.id.as_str()).collect::<BTreeSet<_>>().len(), combos.len(), "every combination has its own identifier");
}

/// 🗂️ A stored load on a connection keeps ψ₀ = 1.0 next to the leading wind: 1.35 · 5 + 1.5 · 10 + 1.5 · 8 = 33.75 kN; without a category every ψ is 1 and a warning says so.
#[test]
fn a_connection_reads_the_load_category_of_its_imposed_actions() {
    use semio_s_artifact_norm_en1995_model::ImposedCategory;
    let mut document = effect_document("effects-storage-fail");
    let largest = |d: &En1995Snapshot| enumerate_connection_combos(&d.connections[0], &AnnexParams::en()).iter().filter(|c| c.kind == ComboKind::Uls).map(|c| c.n_ed_n).fold(0.0, f64::max);
    let warned = |d: &En1995Snapshot| report_of(d).checks.iter().any(|c| c.id == "en1995.input.category.conn-C1.q" && c.status == CheckStatus::Warning && !c.remedies.is_empty());
    assert!((largest(&document) - 33_750.0).abs() < 1e-6 && !warned(&document));
    document.connections[0].actions[2].category = ImposedCategory::B;
    assert!((largest(&document) - 30_150.0).abs() < 1e-6, "1.35 · 5 + 1.5 · 10 + 1.5 · 0.7 · 8");
    document.connections[0].actions[2].category = ImposedCategory::NotImposed;
    assert!((largest(&document) - 33_750.0).abs() < 1e-6 && warned(&document));
}

/// ⏳️ The k_mod of a panel follows its load duration and service class (Table 3.1: 0.6 permanent, 0.8 medium), so the same panel is used 4/3 as much under a permanent load.
#[test]
fn a_panel_reads_its_load_duration_and_service_class() {
    use semio_s_artifact_norm_en1995_model::LoadDurationClass;
    let mut document = effect_document("effects-panel-duration-fail");
    let bending = |d: &En1995Snapshot| report_of(d).checks.iter().find(|c| c.id.starts_with("en1995.t-97.bending.")).expect("panel bending").clone();
    let permanent = bending(&document);
    assert!(permanent.status == CheckStatus::Fail && permanent.ndps().iter().any(|id| id == "ndp.en1995.kmod.clt.sc2.permanent"), "{permanent:?}");
    document.panels[0].load_duration = LoadDurationClass::Medium;
    assert!((permanent.utilization / bending(&document).utilization - 4.0 / 3.0).abs() < 1e-9);
}

/// ⚖️ The weight no permanent action carries joins the combinations: 180 kg/m · 9.81 = 1765.8 N/m of the footbridge girder beside its crowd of 800 N/m² · 0.24 m = 192 N/m, M_d = 1.35 · (1.7658 + 0.192) · 12² / 8 = 47.57 kN m; an action that carries it adds nothing.
#[test]
fn the_own_weight_of_a_member_is_never_missing() {
    let carried = En1995Snapshot::compliant_bridge();
    assert_eq!(missing_self_weight(&carried.members[0]), None);
    let mut bare = carried.clone();
    bare.members[0].actions.clear();
    assert!((missing_self_weight(&bare.members[0]).expect("weight") - 1765.8).abs() < 1e-9);
    for document in [&carried, &bare] {
        let m_ed = governing_uls(&enumerate_combos(&document.members[0], &AnnexParams::en())).expect("uls").m_ed_nm;
        assert!((m_ed - 47_574.54).abs() < 1e-2, "{m_ed}");
    }
    assert!(report_of(&bare).checks.iter().any(|c| c.id == "en1995.input.self-weight.bridge-G1" && c.status == CheckStatus::Info));
    assert!(!report_of(&carried).checks.iter().any(|c| c.id.starts_with("en1995.input.")));
}

/// ⚖️ Permanent forces carry the weight only as far as their moment and shear force reach, and the forces of a variable action carry none (EN 1990 4.1.2(5)): the girder of 1765.8 N/m over 12 m has 31.78 kN m and 10.59 kN.
#[test]
fn entered_forces_carry_the_own_weight_only_as_far_as_they_reach() {
    use semio_s_artifact_norm_en1995_model::ActionKind;
    let bridge = En1995Snapshot::compliant_bridge();
    let missing = |kind: ActionKind, share: f64| {
        let mut m = bridge.members[0].clone();
        m.actions.truncate(1);
        let a = &mut m.actions[0];
        (a.kind, a.q_line_n_per_m, a.f_point_n, a.m_k_nm, a.v_k_n) = (kind, 0.0, 0.0, share * 31_784.4, share * 10_594.8);
        missing_self_weight(&m).unwrap_or(0.0)
    };
    for (kind, share, expected) in [(ActionKind::Permanent, 1.0, 0.0), (ActionKind::Permanent, 2.0, 0.0), (ActionKind::Permanent, 0.25, 1324.35), (ActionKind::Imposed, 2.0, 1765.8)] {
        assert!((missing(kind, share) - expected).abs() < 1e-6, "{kind:?} {share}: {}", missing(kind, share));
    }
}

/// ➕️ A normal force entered next to a line load acts in addition: 1.35 · 10 = 13.5 kN of tension and of compression; a larger moment next to the load stays without a verdict and is said.
#[test]
fn a_force_entered_next_to_a_load_is_never_dropped() {
    let plain = En1995Snapshot::compliant_building_beam();
    let of = |edit: &dyn Fn(&mut semio_s_artifact_norm_en1995_model::CharacteristicAction)| {
        let mut document = plain.clone();
        edit(&mut document.members[0].actions[0]);
        document
    };
    let most = |d: &En1995Snapshot, force: fn(&LoadCombo) -> f64| enumerate_combos(&d.members[0], &AnnexParams::en()).iter().filter(|c| c.kind.ultimate()).map(force).fold(0.0, f64::max);
    let holds = |d: &En1995Snapshot, start: &str| report_of(d).checks.iter().any(|c| c.id.starts_with(start));
    assert!(plain.members[0].actions[0].q_line_n_per_m > 0.0 && !holds(&plain, "en1995.6.2.3.tension.") && !holds(&plain, "en1995.scope.forces."));
    let (tie, strut) = (of(&|a| a.n_t_k_n = 10_000.0), of(&|a| a.n_k_n = 10_000.0));
    assert!((most(&tie, |c| c.tension()) - 13_500.0).abs() < 1e-6 && holds(&tie, "en1995.6.2.3.tension."));
    assert!((most(&strut, |c| c.compression()) - 13_500.0).abs() < 1e-6 && holds(&strut, "en1995.6.3.2.c.combined."));
    let larger = of(&|a| a.m_k_nm = 1.0e6);
    assert_eq!(check(&report_of(&larger), "en1995.scope.forces.beam-B1").status, CheckStatus::UnverifiedBasis);
}

/// 🏷️ A committed example whose name ends in `-pass` has no failing row, one that ends in `-fail` has at least one; every example says which.
#[test]
fn every_example_keeps_the_promise_of_its_name() {
    let folder = family_any_dir().join("🧪️tests").join("🧫️fixtures").join("🚦️check-outcome");
    let names: Vec<String> = std::fs::read_dir(&folder).expect("examples").map(|entry| entry.expect("example").path()).filter(|path| path.is_dir()).map(|path| path.file_name().expect("name").to_string_lossy().into_owned()).collect();
    assert!(names.len() >= 37, "{names:?}");
    for name in names {
        let failing: Vec<String> = report_of(&effect_document(&name)).checks.iter().filter(|c| c.status == CheckStatus::Fail).map(|c| c.id.clone()).collect();
        assert!(name.ends_with("-pass") || name.ends_with("-fail"), "{name}");
        assert_eq!(!failing.is_empty(), name.ends_with("-fail"), "{name}: {failing:?}");
    }
}

/// ⚖️ An entry that would beat the value the standard gives for the same case changes nothing and is said; a safer entry governs.
#[test]
fn an_entry_less_safe_than_the_standard_never_governs() {
    type Row = (&'static str, &'static [(&'static str, f64)], &'static [(&'static str, &'static str)], &'static [(&'static str, f64, f64)]);
    const TIMBER: &[(&str, &str)] = &[("class", "GL28h"), ("duration", "medium"), ("situation", "persistent"), ("support", "discrete"), ("load_pos", "centroid"), ("load_case", "udl_ss")];
    const ROWS: &[Row] = &[
        ("T-10", &[("b", 200.0), ("h", 400.0), ("sc", 1.0), ("n_t", 200e3), ("area_net", 80e3)], TIMBER, &[("area_net", 1e6, 4e4), ("kmod", 1.1, 0.5)]),
        ("T-13", &[("b", 200.0), ("h", 400.0), ("sc", 1.0), ("l", 150.0), ("f_c90", 40e3), ("l1", 1000.0), ("a_left", 1000.0), ("a_right", 1000.0)], TIMBER, &[("k_c90", 3.0, 0.5)]),
        ("T-14", &[("b", 200.0), ("h", 400.0), ("sc", 1.0), ("m_y", 60e6), ("m_z", 10e6)], TIMBER, &[("kmod", 1.1, 0.5), ("gamma_m", 1.0, 1.5), ("kh", 1.3, 1.0), ("kh_dim", 100.0, 900.0), ("w_y", 8e6, 4e6), ("km", 0.1, 1.0)]),
        ("T-15", &[("b", 200.0), ("h", 400.0), ("sc", 1.0), ("v", 40e3)], TIMBER, &[("k_cr", 1.0, 0.4), ("s_first", 1e6, 6e6)]),
        ("T-20", &[("b", 200.0), ("h", 200.0), ("sc", 1.0), ("n_c", 100e3), ("lef_y", 4000.0), ("lef_z", 4000.0), ("m_y", 0.0), ("m_z", 0.0)], TIMBER, &[("beta_c", 0.01, 0.5)]),
        ("T-22", &[("b", 120.0), ("h", 400.0), ("sc", 1.0), ("m_y", 30e6), ("l", 5000.0), ("restrained", 0.0)], TIMBER, &[("lef", 1000.0, 20000.0)]),
        ("T-60", &[("b", 200.0), ("h", 400.0), ("l", 6000.0), ("load_g", 5.0), ("load_q", 2.0), ("limit_divisor", 300.0)], TIMBER, &[("limit_divisor", 100.0, 500.0)]),
        ("T-61", &[("b", 200.0), ("h", 400.0), ("l", 6000.0), ("load_g", 5.0), ("load_q", 2.0), ("psi_2", 0.3), ("w_q2", 0.0), ("w_c", 0.0), ("limit_fin_divisor", 150.0), ("limit_net_divisor", 250.0), ("sc", 1.0)], TIMBER, &[("k_def", 0.1, 2.0), ("limit_net_divisor", 100.0, 500.0), ("limit_fin_divisor", 100.0, 500.0)]),
        ("T-63", &[("span_m", 5.0), ("ei_l", 2e6), ("mass_kg_m2", 100.0)], &[], &[("f1_limit", 3.0, 12.0)]),
        ("T-93", &[("area", 30000.0), ("i1", 14.0), ("i_tot", 40.0), ("l1", 600.0), ("lef", 3000.0), ("n_c", 60e3), ("n_parts", 2.0), ("sc", 1.0)], &[("class", "GL24h"), ("duration", "medium"), ("situation", "persistent"), ("joint", "bolted")], &[("eta", 1.0, 12.0)]),
    ];
    for &(entry, numbers, texts, entries) in ROWS {
        let case = |extra: Option<(&str, f64)>| {
            let mut case = numbers.iter().fold(Case::new("entered", AnnexChoice::En), |case, (key, value)| case.with_n(key, *value));
            case = texts.iter().fold(case, |case, (key, value)| case.with_s(key, value));
            extra.into_iter().fold(case, |case, (key, value)| case.with_n(key, value))
        };
        let ratios = |case: &Case| -> Vec<f64> { evaluate_outcomes(entry, case).unwrap_or_else(|e| panic!("{entry}: {e}")).iter().filter(|o| o.mode != Mode::Info).map(|o| o.utilization()).collect() };
        let said = |case: &Case| evaluate_case(entry, case).iter().any(|c| c.explanation.en.contains("less safe than the value of the standard") && c.explanation.de.contains("weniger sicher als der Normwert"));
        let standard = ratios(&case(None));
        for &(key, unsafe_value, safe_value) in entries {
            let (beaten, governing) = (case(Some((key, unsafe_value))), case(Some((key, safe_value))));
            let same = ratios(&beaten).iter().zip(&standard).all(|(now, before)| (now - before).abs() <= 1e-12 * before.abs().max(1.0));
            assert!(same && ratios(&beaten).len() == standard.len(), "{entry} {key} = {unsafe_value}: {:?} {standard:?}", ratios(&beaten));
            assert!(said(&beaten) && !said(&governing), "{entry} {key}");
            assert!(ratios(&governing).iter().zip(&standard).any(|(now, before)| now > before), "{entry} {key} = {safe_value}");
        }
    }
}

/// 🗜️ A bracing takes the force the loads of its member give when that exceeds the entered one, and says both.
#[test]
fn a_bracing_never_takes_less_than_the_force_of_its_member() {
    let document = effect_document("entered-values-fail");
    let force = |d: &En1995Snapshot| check(&report_of(d), "en1995.t-96.bracing_force.bracings:bracing-1:T-96").utilization;
    let note = check(&report_of(&document), "en1995.input.member-force.bracing-1").clone();
    assert!(note.status == CheckStatus::Info && note.explanation.en.contains("beam-B2") && note.explanation.en.contains("1.00 kN"), "{note:?}");
    let mut larger = document.clone();
    larger.bracings[0].compression_force_n = 1e6;
    assert!(force(&larger) > force(&document) && force(&document) > 1.0);
    assert!(!holds(&larger, "en1995.input.member-force."));
}

/// 🪂️ Lifting supports are reported: the beam with 11 and -33 kN/m over 5 m gives 1.0 · 27.5 - 1.5 · 82.5 = -96.25 kN, the column 60 - 1.5 · 1000 = -1440 kN; the end support of two spans keeps 3/8 · 15 - 1.5 · 55 / 16 = 0.469 kN.
#[test]
fn a_lifting_support_is_reported_with_its_reaction() {
    let params = AnnexParams::en();
    for (name, reaction) in [("effects-uplift-fail", -96_250.0), ("effects-column-lifting-fail", -1_440_000.0), ("effects-free-span-fail", 468.75)] {
        let document = effect_document(name);
        assert!((least_reaction_n(&document.members[0], &params) - reaction).abs() < 1e-6, "{name}: {}", least_reaction_n(&document.members[0], &params));
        let reported = report_of(&document).checks.iter().any(|c| c.id == "en1995.input.anchorage.beam-B1" && c.status == CheckStatus::Warning);
        assert_eq!(reported, reaction < 0.0, "{name}");
    }
}

/// 🕳️ The gap rows of `document`: the ids below `en1995.input.<collection>.` with their status, each naming the field in its subject and carrying a remedy in both languages.
fn gaps_of(document: &En1995Snapshot) -> Vec<String> {
    let report = report_of(document);
    let gaps: Vec<_> = report.checks.iter().filter(|c| c.id.starts_with("en1995.input.") && c.id.split('.').nth(2).is_some_and(|part| part.ends_with('s')) && c.status == CheckStatus::Fail).collect();
    for gap in &gaps {
        let leaf = gap.id.split('.').nth(3).expect("leaf");
        assert!(gap.subject.path.ends_with(&format!("].{leaf}")), "{}: {}", gap.id, gap.subject.path);
        assert!(gap.remedies.iter().any(|r| !r.applicable && !r.action.en.is_empty() && !r.action.de.is_empty() && r.action.en != r.action.de), "{}", gap.id);
        assert!(!gap.explanation.en.is_empty() && gap.explanation.en != gap.explanation.de, "{}", gap.id);
    }
    gaps.iter().map(|c| c.id["en1995.input.".len()..].to_string()).collect()
}

fn holds(document: &En1995Snapshot, prefix: &str) -> bool {
    report_of(document).checks.iter().any(|c| c.id.starts_with(prefix))
}

/// 🕳️ The compliant beam after `change` on its member.
fn beam_with(change: impl FnOnce(&mut semio_s_artifact_norm_en1995_model::TimberMember)) -> En1995Snapshot {
    let mut document = En1995Snapshot::compliant_building_beam();
    change(&mut document.members[0]);
    document
}

/// 🕳️ The compliant beam after `change` on its connection.
fn joint_with(change: impl FnOnce(&mut semio_s_artifact_norm_en1995_model::TimberConnection)) -> En1995Snapshot {
    let mut document = En1995Snapshot::compliant_building_beam();
    change(&mut document.connections[0]);
    document
}

#[test]
fn complete_documents_have_no_input_gap() {
    for (name, document) in bundled_examples() {
        assert!(gaps_of(&document).is_empty(), "{name}: {:?}", gaps_of(&document));
    }
    assert!(gaps_of(&entity_demo_document()).is_empty(), "{:?}", gaps_of(&entity_demo_document()));
}

#[test]
fn a_pressing_support_without_a_bearing_length_fails() {
    let document = beam_with(|m| m.bearing_length_m = 0.0);
    assert_eq!(gaps_of(&document), ["members.bearingLengthM.beam-B1"]);
    assert!(!holds(&document, "en1995.6.1.5."));
}

#[test]
fn a_compressed_member_without_a_buckling_length_fails_instead_of_k_c_1() {
    for (axis, leaf) in ["bucklingLengthYM", "bucklingLengthZM"].into_iter().enumerate() {
        let document = beam_with(|m| {
            m.role = semio_s_artifact_norm_en1995_model::MemberRole::Column;
            m.fire_duration_s = 1800.0;
            m.actions.iter_mut().for_each(|a| (a.q_line_n_per_m, a.f_point_n) = (0.0, 60_000.0));
            *(if axis == 0 { &mut m.buckling_length_y_m } else { &mut m.buckling_length_z_m }) = 0.0;
        });
        assert_eq!(gaps_of(&document), [format!("members.{leaf}.beam-B1")]);
        assert!(!holds(&document, "en1995.6.3.2.") && !holds(&document, "en1995.1-2.4.fire-axial."));
    }
}

#[test]
fn a_member_without_a_section_or_a_span_draws_no_verdict_but_a_failed_input() {
    for (leaf, document) in [("spanM", beam_with(|m| m.span_m = 0.0)), ("bM", beam_with(|m| m.b_m = 0.0)), ("hM", beam_with(|m| m.h_m = -0.1))] {
        assert_eq!(gaps_of(&document), [format!("members.{leaf}.beam-B1")]);
        assert!(!holds(&document, "en1995.6.") && !holds(&document, "en1995.7."), "{leaf}");
    }
}

#[test]
fn a_footbridge_without_a_crowd_or_without_load_cycles_fails() {
    let girder = |change: fn(&mut semio_s_artifact_norm_en1995_model::TimberMember)| {
        let mut document = En1995Snapshot::compliant_bridge();
        change(&mut document.members[0]);
        document
    };
    let empty = girder(|m| m.bridge_crowd_per_m2 = 0.0);
    assert_eq!(gaps_of(&empty), ["members.bridgeCrowdPerM2.bridge-G1"]);
    assert!(["en1995.2.a.fatigue.", "en1995.2.b.", "en1995.2.sls."].iter().all(|prefix| !holds(&empty, prefix)) && holds(&empty, "en1995.2.uls.bending."));
    for (leaf, idle) in [("bridgeNObs", girder(|m| m.bridge_n_obs = 0.0)), ("bridgeTLYears", girder(|m| m.bridge_t_l_years = 0.0))] {
        assert_eq!(gaps_of(&idle), [format!("members.{leaf}.bridge-G1")]);
        assert!(!holds(&idle, "en1995.2.a.fatigue.") && holds(&idle, "en1995.2.b."));
    }
}

#[test]
fn fatigue_without_entered_s_n_parameters_rests_on_the_registered_assumption_and_says_so() {
    let fatigue = |a: f64, b: f64, cycles: f64| {
        let mut document = En1995Snapshot::compliant_bridge();
        (document.members[0].bridge_a, document.members[0].bridge_b, document.members[0].bridge_n_obs) = (a, b, cycles);
        check(&report_of(&document), "en1995.2.a.fatigue.bridge-G1").clone()
    };
    let (entered, assumed) = (fatigue(15.0, 4.0, 1.0), fatigue(0.0, 0.0, 1.0));
    assert_eq!((entered.status, assumed.status), (CheckStatus::UnverifiedBasis, CheckStatus::UnverifiedBasis), "the rows of the Miner limit and the crowd share are unverified");
    assert_eq!(entered.utilization, assumed.utilization);
    for row in ["ndp.en1995.fatigue.sn-a", "ndp.en1995.fatigue.sn-b"] {
        assert!(assumed.ndps().iter().any(|id| id == row) && !entered.ndps().iter().any(|id| id == row), "{row}");
        assert!(!semio_s_plugin_norm_compliance::ndp_is_verified(row));
    }
    assert!(assumed.explanation.en.contains("a = 15") && assumed.explanation.de.contains("a = 15"), "{:?}", assumed.explanation);
    assert_eq!(fatigue(0.0, 0.0, 1e30).status, CheckStatus::Fail, "an assumption never softens a fail");
    let case = [("ds1", 10.0), ("n1", 1.0), ("sn_a", 15.0), ("sn_b", 4.0), ("years", 1.0), ("ds_cut", 0.0)].iter().fold(Case::new("sn", AnnexChoice::En), |case, (key, value)| case.with_n(key, *value));
    assert!(evaluate_case("T-121", &case).iter().all(|r| r.status != CheckStatus::Pass));
}

/// 🔎️ The result of one outcome of a design case.
fn outcome_of(entry: &str, case: &Case, key: &str) -> semio_s_plugin_norm_compliance::CheckResult {
    let id = format!("en1995.{}.{key}.", entry.to_ascii_lowercase());
    evaluate_case(entry, case).into_iter().find(|r| r.id.starts_with(&id)).unwrap_or_else(|| panic!("{id}"))
}

#[test]
fn a_check_on_an_unverified_registry_row_never_passes_still_fails_and_names_the_row() {
    let case = |numbers: &[(&str, f64)]| numbers.iter().fold(Case::new("coded", AnnexChoice::En), |case, (key, value)| case.with_n(key, *value));
    let bolt = |a1: f64| case(&[("d", 12.0), ("alpha_deg", 0.0), ("a1", a1)]).with_s("kind", "bolt");
    let floor = |mass: f64| case(&[("span_m", 4.5), ("width_m", 4.0), ("ei_l", 12.5e6), ("ei_b", 1e6), ("mass_kg_m2", mass), ("zeta", 0.02)]);
    let fire = |force: f64| case(&[("f_v_rk", 8000.0), ("t_req", 30.0), ("beta_n", 0.8), ("n_ef", 1.0), ("shear_planes", 1.0), ("f_fi_d", force)]).with_s("side_members", "timber");
    let edge = |provided: f64| case(&[("f_v_rk", 8000.0), ("t_req", 30.0), ("beta_n", 0.8), ("a_required", 40.0), ("a_provided", provided)]);
    let board = |minutes: f64| case(&[("n_layers", 1.0), ("h1", 18.0), ("t_req", minutes)]).with_s("kind1", "gypsum_f");
    let blocks = |cycles: f64| case(&[("sn_a", 12.0), ("sn_b", 4.0), ("years", 1.0), ("ds_cut", 0.0), ("ds1", 1.0), ("n1", cycles)]);
    let wall = |force: f64| case(&[("f_f_rd", 1000.0), ("b_i", 1200.0), ("h", 2400.0), ("s", 75.0), ("n_panels", 1.0), ("f_v_ed", force)]).with_s("method", "A");
    for (entry, key, row, small, large) in [
        ("T-74", "a1", "spacing.bolt.a1-base", bolt(100.0), bolt(20.0)),
        ("T-65", "velocity", "floor.velocity-b", floor(150.0), floor(150.0).with_n("b_vel", 1e9)),
        ("T-104", "connection_fire", "fire.connection-k-fi.timber", fire(100.0), fire(1e6)),
        ("T-104", "edge_distance_fire", "fire.k-flux", edge(200.0), edge(10.0)),
        ("T-105", "separating_function", "fire.cladding-slope", board(1.0), board(1e4)),
        ("T-121", "miner", "fatigue.miner-limit", blocks(1.0), blocks(1e15)),
        ("T-94", "racking", "racking.b0-divisor", wall(1.0), wall(1e9)),
    ] {
        let (open, failed) = (outcome_of(entry, &small, key), outcome_of(entry, &large, key));
        assert!(open.utilization <= 1.0 && failed.utilization > 1.0, "{entry} {key}: {} {}", open.utilization, failed.utilization);
        assert_eq!((open.status, failed.status), (CheckStatus::UnverifiedBasis, CheckStatus::Fail), "{entry} {key}");
        assert!(open.ndps().iter().any(|id| *id == format!("ndp.en1995.{row}")), "{entry} {key}: {:?}", open.ndps());
    }
    let bridge = report_of(&En1995Snapshot::compliant_bridge());
    for id in ["en1995.2.a.fatigue.", "en1995.2.b.avert.", "en1995.2.b.ahor.", "en1995.2.sls.deflection."] {
        assert!(check(&bridge, &format!("{id}bridge-G1")).status != CheckStatus::Pass, "{id}");
    }
}

#[test]
fn a_registered_limit_is_read_from_the_registry_and_an_entry_never_replaces_a_stricter_one() {
    let floor = |entry: Option<f64>| {
        let case = [("span_m", 4.5), ("width_m", 4.0), ("ei_l", 12.5e6), ("ei_b", 1e6)].iter().fold(Case::new("floor", AnnexChoice::En), |case, (key, value)| case.with_n(key, *value));
        outcome_of("T-64", &entry.map_or(case.clone(), |a| case.with_n("a_mm_per_kn", a)), "w_unit").limit.value
    };
    assert_eq!((floor(None), floor(Some(9.0)), floor(Some(1.0))), (1.5, 1.5, 1.0));
    let plate = [("a_net", 400.0), ("d", 12.0), ("d0", 14.0), ("e1", 50.0), ("e2", 30.0), ("f_ed", 20000.0), ("f_u_bolt", 800.0), ("f_u_plate", 360.0), ("t_plate", 5.0), ("n_bolts", 1.0)].iter().fold(Case::new("plate", AnnexChoice::En), |case, (key, value)| case.with_n(key, *value));
    let net = outcome_of("T-79", &plate, "plate_net");
    assert!(net.status == CheckStatus::UnverifiedBasis && net.ndps().iter().any(|id| id == "ndp.en1993.gamma-m2"), "{net:?}");
}

#[test]
fn a_value_without_a_limit_in_the_standard_is_information_and_a_model_limit_is_no_verdict() {
    let fixture = catalogue_fixture();
    let complete = |entry: &str| case_of(fixture["cases"].as_array().unwrap().iter().find(|c| c["entry"] == entry).unwrap_or_else(|| panic!("{entry}")));
    for (entry, key) in [("T-20", "slenderness"), ("T-30", "taper_angle"), ("T-62", "slip_stiffness_ratio"), ("T-92", "b_ef")] {
        let row = outcome_of(entry, &complete(entry), key);
        assert_eq!((row.status, row.utilization), (CheckStatus::Info, 0.0), "{entry} {key}");
        assert!(row.computed.value > 0.0, "{entry} {key}");
    }
    assert_eq!(outcome_of("T-20", &complete("T-20").with_n("lambda_max", 1.0), "slenderness").status, CheckStatus::Fail, "an entered limit is compared");
    let steep = complete("T-30").with_n("alpha_deg", 1.5 * TAPER_MODEL_DEG);
    assert_eq!(outcome_of("T-30", &steep, "taper_angle").status, CheckStatus::UnverifiedBasis);
    assert!(["tapered_edge", "parallel_edge"].iter().all(|key| outcome_of("T-30", &steep, key).explanation.en.contains("steeper than 10°")));
}

#[test]
fn a_connection_in_fire_asks_for_the_charring_rate_and_takes_the_entered_one() {
    let fire = Case::new("fire", AnnexChoice::En).with_n("f_v_rk", 8000.0).with_n("t_req", 30.0);
    let depth = |rate: f64| outcome_of("T-104", &fire.clone().with_n("beta_n", rate), "a_fi").computed.value;
    let missing = evaluate_case("T-104", &fire);
    assert_eq!((missing.len(), missing[0].status), (1, CheckStatus::UnverifiedBasis));
    assert_eq!(evaluate_outcomes("T-104", &fire).err(), Some(Refusal::missing("beta_n")));
    assert!([0.8, 0.7].into_iter().all(|rate| (depth(rate) - rate * 1e-3 * 30.0 * 1.5).abs() < 1e-12));
}

#[test]
fn the_horizontal_check_of_a_footbridge_needs_the_lateral_frequency() {
    let bridge = |lateral: Option<f64>| {
        let case = [("span_m", 30.0), ("ei_nm2", 8.5e8), ("mass_kg_m", 800.0), ("n_peds", 200.0), ("zeta", 0.015)].iter().fold(Case::new("bridge", AnnexChoice::En), |case, (key, value)| case.with_n(key, *value)).with_s("comfort", "normal").with_s("crowd_model", "en1995-2");
        outcome_of("T-120", &lateral.map_or(case.clone(), |f| case.with_n("f_lat_hz", f)), "a_hor")
    };
    let (unknown, inside, above) = (bridge(None), bridge(Some(1.0)), bridge(Some(3.0)));
    assert!(unknown.utilization > 1.0 && unknown.status == CheckStatus::UnverifiedBasis && unknown.explanation.en.contains("not entered"), "{unknown:?}");
    assert_eq!((inside.status, inside.utilization), (CheckStatus::Fail, unknown.utilization));
    assert_eq!((above.status, above.utilization), (CheckStatus::UnverifiedBasis, 0.0));
}

#[test]
fn fasteners_that_do_not_fill_a_row_are_not_counted_and_the_explanation_says_so() {
    let johansen = |number: u32| {
        let report = report_of(&joint_with(|c| (c.number, c.rows) = (number, 2)));
        report.checks.iter().find(|c| c.id.starts_with("en1995.8.2.") && c.id.contains(".johansen.")).expect("capacity").clone()
    };
    let (six, seven, eight) = (johansen(6), johansen(7), johansen(8));
    assert_eq!(seven.utilization, six.utilization, "7 fasteners in 2 rows are 3 per row");
    assert!(eight.utilization < seven.utilization);
    assert!(seven.explanation.en.contains("1 of the 7 fasteners do not fill the rows") && seven.explanation.de.contains("1 der 7 Verbindungsmittel"), "{:?}", seven.explanation);
    assert!(!six.explanation.en.contains("do not fill"));
    let counted = check(&report_of(&effect_document("omitted-inputs-fail")), "en1995.8.2.2.johansen.conn-C1").clone();
    assert_eq!(counted.status, CheckStatus::Fail, "counting 4 per row would pass");
}

#[test]
fn a_case_without_an_input_that_hides_a_demand_or_raises_a_resistance_has_no_verdict() {
    let fixture = catalogue_fixture();
    let complete = |entry: &str| case_of(fixture["cases"].as_array().unwrap().iter().find(|c| c["entry"] == entry).unwrap_or_else(|| panic!("{entry}")));
    for (entry, key) in [("T-14", "m_y"), ("T-14", "m_z"), ("T-14", "sc"), ("T-14", "duration"), ("T-18", "hole_d"), ("T-20", "m_y"), ("T-30", "m_d"), ("T-31", "alpha_ap_deg"), ("T-45", "x"), ("T-45", "v_d"), ("T-61", "w_q2"), ("T-61", "load_q"), ("T-61", "psi_2"), ("T-04", "psi_2"), ("T-71", "alpha1_deg"), ("T-71", "t2"), ("T-90", "v_d"), ("T-97", "m_d"), ("T-97", "v_d"), ("T-101", "m_fi"), ("T-101", "face_top"), ("T-102", "m_fi"), ("T-107", "m_fi"), ("T-50", "distributing"), ("T-79", "f_u_bolt")] {
        let mut case = complete(entry);
        assert!(!evaluate_case(entry, &case).iter().any(|r| r.id.contains(".input.")), "{entry} is complete");
        assert!(case.num.remove(key).is_some() || case.text.remove(key).is_some(), "{entry} {key}");
        let results = evaluate_case(entry, &case);
        assert_eq!(results.len(), 1, "{entry} {key}");
        assert_eq!(results[0].status, CheckStatus::UnverifiedBasis, "{entry} {key}");
        assert!(!results[0].remedies.is_empty() && results[0].explanation.en != results[0].explanation.de, "{entry} {key}");
    }
}

#[test]
fn an_unknown_load_duration_is_refused_and_never_read_as_medium() {
    assert!(["permanent", "long", "medium", "short", "instantaneous"].into_iter().all(|name| parse_load_duration(name).is_ok()));
    assert!(["", "weekly"].into_iter().all(|name| parse_load_duration(name).is_err()));
}

#[test]
fn a_default_that_an_evaluator_takes_is_said_with_its_label_and_an_entered_value_is_not() {
    let case = [("span_m", 4.5), ("width_m", 4.0), ("ei_l", 12.5e6), ("ei_b", 1e6), ("mass_kg_m2", 150.0), ("zeta", 0.02)].iter().fold(Case::new("floor", AnnexChoice::En), |case, (key, value)| case.with_n(key, *value));
    let said = |case: &Case| evaluate_case("T-65", case).into_iter().next().expect("result").explanation;
    let silent = said(&case);
    let label = case_inputs::VOCABULARY.iter().find(|row| row.key == "b_vel").expect("b_vel");
    assert!(silent.en.contains("Not entered, taken as:") && silent.en.contains(&format!("{} = 100", label.en)), "{}", silent.en);
    assert!(silent.de.contains("Nicht eingegeben, angesetzt:") && silent.de.contains(&format!("{} = 100", label.de)), "{}", silent.de);
    assert!(!said(&case.with_n("b_vel", 100.0)).en.contains(label.en));
}

/// 📉️ ψ₂ follows the use category of the variable action: storage deflects more than offices, an overridden entry is said, and without a category or a value there is no verdict.
#[test]
fn the_final_deflection_takes_psi2_from_the_use_category_and_never_a_silent_value() {
    let bare = Case::new("defl", AnnexChoice::En).with_s("class", "C24").with_n("b", 100.0).with_n("h", 200.0).with_n("l", 4000.0).with_n("load_g", 1.5).with_n("load_q", 2.0).with_n("k_def", 0.6).with_n("w_q2", 0.0).with_n("w_c", 0.0).with_s("load_case", "udl_ss").with_n("limit_fin_divisor", 150.0).with_n("limit_net_divisor", 250.0);
    let of = |category: &str| bare.clone().with_s("category", category);
    let rows = [("a", "residential"), ("b", "office"), ("c", "congregation"), ("d", "retail"), ("e", "storage"), ("f", "traffic_light"), ("g", "traffic_heavy"), ("h", "roof"), ("snow", "snow"), ("snowHigh", "snow_high"), ("wind", "wind")];
    let choices: Vec<&str> = case_inputs::VOCABULARY.iter().find(|row| row.key == "category" && row.applies_to("T-61")).expect("category").choices.iter().map(|choice| choice.value).collect();
    assert_eq!(choices, rows.map(|row| row.0));
    for (category, row) in rows {
        assert_eq!(deflection_probe(&of(category)).unwrap().psi_2, semio_s_plugin_norm_compliance::ndp_number(&format!("ndp.en1990.psi.{row}.2"), AnnexChoice::En), "{category}");
    }
    let fin = |case: &Case| evaluate_outcomes("T-61", case).unwrap()[0].demand;
    assert!(fin(&of("e")) > fin(&of("b")));
    let missing = evaluate_case("T-61", &bare);
    assert_eq!((missing.len(), missing[0].status), (1, CheckStatus::UnverifiedBasis));
    assert_eq!(missing[0].remedies[0].target.path, "cases[id=defl].texts[id=category].value");
    let both = evaluate_case("T-61", &of("e").with_n("psi_2", 0.3));
    assert!(both[0].explanation.en.contains("E — storage areas; the entered 0.3 is not used") && both[0].explanation.de.contains("E — Lagerflächen; der eingegebene Wert 0,3 wird nicht verwendet"), "{:?}", both[0].explanation);
    assert!(evaluate_outcomes("T-61", &of("garage")).is_err());
    assert_eq!(deflection_probe(&bare.clone().with_n("load_q", 0.0)).unwrap().psi_2, 0.0, "no variable load, no ψ₂");
}

/// ✍️ A new case prefills neither the service class nor the load duration nor ψ₂, so it has no verdict until they are chosen.
#[test]
fn a_new_case_leaves_service_class_load_duration_and_psi2_to_the_user() {
    use semio_s_plugin_norm_compliance::design_case::CaseCatalogue;
    for entry in En1995Cases::entries() {
        let case = En1995Cases::new_document_case(&entry, "new");
        assert!(["sc", "psi_2"].iter().all(|key| !case.values.numbers.contains_key(*key)) && !case.values.texts.contains_key("duration"), "{}", entry.id);
        if entry.inputs.contains(&"sc") {
            assert!(evaluate_design_case(&case, AnnexChoice::De).iter().all(|check| check.status == CheckStatus::UnverifiedBasis), "{}", entry.id);
        }
    }
    let bending = En1995Cases::entries().into_iter().find(|entry| entry.id == "T-14").expect("T-14");
    assert_eq!(En1995Cases::new_document_case(&bending, "new").values.numbers.get("b"), Some(&200.0), "sizes keep their example");
}

#[test]
fn a_connection_without_actions_fails_and_keeps_its_spacing_checks() {
    for document in [joint_with(|c| c.actions.clear()), joint_with(|c| c.actions.iter_mut().for_each(|a| a.f_k_n = 0.0))] {
        assert_eq!(gaps_of(&document), ["connections.actions.conn-C1"]);
        assert!(!holds(&document, "en1995.8.2.") && holds(&document, "en1995.8.spacing.a1.") && holds(&document, "en1995.8.spacing.a3t.") && holds(&document, "en1995.8.spacing.a4t."));
    }
}

#[test]
fn a_connection_without_fasteners_rows_or_shear_planes_has_no_capacity() {
    for (leaf, document) in [("number", joint_with(|c| c.number = 0)), ("rows", joint_with(|c| c.rows = 0)), ("shearPlanes", joint_with(|c| c.shear_planes = 0)), ("number", joint_with(|c| c.rows = c.number + 1)), ("diameterM", joint_with(|c| c.diameter_m = 0.0)), ("t1M", joint_with(|c| c.t1_m = 0.0)), ("t2M", joint_with(|c| c.t2_m = 0.0)), ("fUK", joint_with(|c| c.f_u_k = 0.0))] {
        assert_eq!(gaps_of(&document), [format!("connections.{leaf}.conn-C1")]);
        assert!(!holds(&document, "en1995.8.2."), "{leaf}");
    }
}

#[test]
fn a_service_class_other_than_1_2_or_3_fails_instead_of_reading_class_1() {
    assert!([0, 4, 255].into_iter().all(|v| parse_service_class(v).is_none()));
    let member = beam_with(|m| m.service_class = 0);
    assert_eq!(gaps_of(&member), ["members.serviceClass.beam-B1"]);
    assert!(!holds(&member, "en1995.6."));
    let joint = joint_with(|c| c.service_class = 4);
    assert_eq!(gaps_of(&joint), ["connections.serviceClass.conn-C1"]);
    assert!(!holds(&joint, "en1995.8.2."));
}

#[test]
fn entered_forces_say_which_checks_they_cannot_feed() {
    let document = effect_document("input-gaps-fail");
    let report = report_of(&document);
    assert_eq!(check(&report, "en1995.scope.deflection.beam-forces").status, CheckStatus::UnverifiedBasis);
    assert_eq!(check(&report, "en1995.scope.bearing.beam-forces").status, CheckStatus::UnverifiedBasis);
}

/// 💤️ An entry of zero that may be forgotten leaves its check open and names the field, a failure proven without it stays, and a complete document says none of it.
#[test]
fn a_forgotten_entry_leaves_its_check_open_and_hides_no_proven_failure() {
    let report = report_of(&effect_document("forgotten-entries-fail"));
    let open = [
        ("actions.beam-B1", "members[id=beam-B1].actions"),
        ("internal-forces.beam-moment", "members[id=beam-moment].actions"),
        ("internal-forces.beam-shear", "members[id=beam-shear].actions"),
        ("bearing.beam-shear", "members[id=beam-shear].actions"),
        ("mass.beam-mass", "members[id=beam-mass].massKgPerM"),
        ("actions.conn-C1", "connections[id=conn-C1].actions"),
        ("psi2.floors.floor-1", "floors[id=floor-1].psi2"),
        ("angle.tapers.taper-1", "tapers[id=taper-1].apexAngleRad"),
        ("angle.tapers.taper-2", "tapers[id=taper-2].taperAngleRad"),
        ("losses.decks.deck-1", "decks[id=deck-1].lossCreep"),
        ("wheel.decks.deck-1", "decks[id=deck-1].wheelLoadN"),
    ];
    for (topic, path) in open {
        let row = check(&report, &format!("en1995.scope.{topic}"));
        assert_eq!((row.status, row.subject.path.as_str()), (CheckStatus::UnverifiedBasis, path), "{topic}");
        assert!(!row.remedies.is_empty(), "{topic} says what to enter");
    }
    assert_eq!(check(&report, "en1995.t-122.prestress_min.decks:deck-2:T-122").status, CheckStatus::Fail, "too little prestress even without the missing loss");
    assert!(!report.checks.iter().any(|c| c.id.starts_with("en1995.t-122.wheel_spread")), "no wheel, no verdict on its pressure");
    let complete = report_of(&effect_document("entities-pass"));
    let doubts: Vec<&str> = complete.checks.iter().map(|c| c.id.as_str()).filter(|id| open.iter().any(|(topic, _)| id.starts_with(&format!("en1995.scope.{}.", topic.rsplit_once('.').expect("topic").0)))).collect();
    assert!(doubts.is_empty(), "{doubts:?}");
}

#[test]
fn a_fire_duration_of_zero_is_said() {
    let document = beam_with(|m| m.fire_duration_s = 0.0);
    assert!(gaps_of(&document).is_empty() && !holds(&document, "en1995.1-2."));
    assert_eq!(check(&report_of(&document), "en1995.scope.fire.beam-B1").status, CheckStatus::NotApplicable);
    let mut panel = entity_demo_document();
    panel.panels[0].fire_duration_s = 0.0;
    assert_eq!(check(&report_of(&panel), "en1995.scope.fire.panels.panel-1").status, CheckStatus::NotApplicable);
}

#[test]
fn an_entity_without_a_size_or_a_design_force_fails() {
    let report = report_of(&effect_document("input-gaps-entities-fail"));
    for (gap, verdicts) in [
        ("floors.permanentLoadPa.floor-1", "floors:floor-1:"),
        ("panels.spanM.panel-1", "panels:panel-1:"),
        ("tapers.apexDepthM.taper-1", "tapers:taper-1:"),
        ("cutouts.depthM.cutout-1", "cutouts:cutout-1:"),
        ("cutouts.lengthM.cutout-2", "cutouts:cutout-2:"),
        ("diaphragms.shearEdN.diaphragm-1", "diaphragms:diaphragm-1:"),
        ("diaphragms.diaphragmForceN.diaphragm-2", "diaphragms:diaphragm-2:"),
        ("trusses.chordForceN.truss-1", "trusses:truss-1:"),
        ("bracings.compressionForceN.bracing-1", "bracings:bracing-1:"),
        ("decks.shearStressPa.deck-1", "decks:deck-1:"),
    ] {
        assert_eq!(check(&report, &format!("en1995.input.{gap}")).status, CheckStatus::Fail, "{gap}");
        assert!(!report.checks.iter().any(|c| c.id.contains(verdicts)), "{gap}: no verdict without the input");
    }
}

/// 📏️ The bounds and labels the checks enforce are those the snapshot schema declares, so a new bounded field cannot stay unguarded and an empty list cannot pass.
#[test]
fn the_input_bounds_are_the_bounds_of_the_snapshot_schema() {
    let schema: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(family_any_dir().join("🧬️schema/📸️snapshot/🔣️.json")).expect("readable schema")).expect("JSON schema");
    let key = |definition: &str, field: &str| format!("{definition}.{field}");
    let mut declared = std::collections::BTreeMap::new();
    for (definition, body) in schema["$defs"].as_object().expect("definitions") {
        for (field, rule) in body["properties"].as_object().into_iter().flatten().filter(|(_, rule)| rule["type"] == "number") {
            if rule["minimum"].is_number() || rule["exclusiveMinimum"].is_number() || rule["maximum"].is_number() {
                let label = &rule["x-semio-ui"]["label"];
                assert_eq!(rule["exclusiveMinimum"].as_f64().or(rule["minimum"].as_f64()), Some(0.0), "{definition}.{field}");
                declared.insert(key(definition, field), (rule["exclusiveMinimum"].is_number(), rule["maximum"].as_f64(), label["en"].as_str().expect("en").to_owned(), label["de"].as_str().expect("de").to_owned()));
            }
        }
    }
    let enforced: std::collections::BTreeMap<_, _> = declared_bounds().into_iter().map(|b| (key(b.definition, b.field), (b.positive, b.maximum, b.name.0.to_owned(), b.name.1.to_owned()))).collect();
    assert_eq!(enforced, declared);
    assert!(enforced.len() >= 100, "{}", enforced.len());
}

#[test]
fn a_number_outside_its_schema_bound_fails_under_its_field_name() {
    let gaps = gaps_of(&effect_document("input-bounds-fail"));
    assert_eq!(gaps, ["members.notchDepthM.beam-B1", "connections.steelPlateThicknessM.conn-C1", "cutouts.slope.cutout-1", "floors.imposedLoadPa.floor-1", "floors.psi2.floor-1", "diaphragms.holdDownN.diaphragm-1", "trusses.webWidthM.truss-1", "bracings.stiffnessNPerM.bracing-1", "decks.lossRelaxation.deck-1"]);
    for value in [f64::NAN, f64::INFINITY] {
        assert_eq!(gaps_of(&beam_with(|m| m.notch_distance_m = value)), ["members.notchDistanceM.beam-B1"]);
    }
    let member = check(&report_of(&beam_with(|m| m.damping_xi = 1.5)), "en1995.input.members.dampingXi.beam-B1").clone();
    assert!(member.explanation.en.contains("Modal damping ratio ξ of “beam-B1” must be between 0 and 1, but 1.5 is entered") && member.explanation.de.contains("Modales Dämpfungsmaß ξ von „beam-B1“ muss zwischen 0 und 1 liegen, eingegeben ist aber 1,5"), "{:?}", member.explanation);
}

/// 📏️ A negative demand of a case used to pass with a negative utilisation; it fails under the name of its input.
#[test]
fn a_negative_number_of_a_document_case_fails_under_its_input_name() {
    let report = report_of(&effect_document("input-bounds-fail"));
    let refused = check(&report, "en1995.t-14.input.m_y.bending-negative");
    assert_eq!((refused.status, refused.subject.path.as_str()), (CheckStatus::Fail, "cases[id=bending-negative].numbers[id=m_y].value"));
    assert!(refused.explanation.en.contains("Design moment M_y,Ed must be 0 or greater, but -900000000 is entered") && refused.explanation.de.contains("Bemessungsmoment M_y,Ed muss mindestens 0 sein, eingegeben ist aber -900000000"), "{:?}", refused.explanation);
    assert_eq!(report.checks.iter().filter(|c| c.subject.entity_id == "bending-negative").count(), 1, "no verdict beside the refused input");
}

/// 🔢️ A count above the range of our model leaves the row open under its field name in both languages; the last count inside the range does not.
#[test]
fn a_count_beyond_the_model_is_open_and_names_its_field() {
    let counts: [(&str, &str, fn(&mut En1995Snapshot, u32)); 10] = [
        ("connections", "number", |d, n| d.connections[0].number = n),
        ("connections", "rows", |d, n| d.connections[0].rows = n),
        ("connections", "shearPlanes", |d, n| d.connections[0].shear_planes = n),
        ("tapers", "rods", |d, n| d.tapers[0].rods = n),
        ("cutouts", "rods", |d, n| d.cutouts[0].rods = n),
        ("fasteners", "columns", |d, n| d.fasteners[0].columns = n),
        ("fasteners", "lines", |d, n| d.fasteners[0].lines = n),
        ("diaphragms", "panels", |d, n| d.diaphragms[0].panels = n),
        ("trusses", "bays", |d, n| d.trusses[0].bays = n),
        ("bracings", "stabilisedCount", |d, n| d.bracings[0].stabilised_count = n),
    ];
    for (collection, field, set) in counts {
        let prefix = format!("en1995.scope.counts.{collection}.{field}.");
        for (count, open) in [(MODEL_COUNT_MAX, false), (MODEL_COUNT_MAX + 1, true), (1_000_000_000, true), (u32::MAX, true)] {
            let mut document = entity_demo_document();
            if document.connections.is_empty() {
                document.connections = En1995Snapshot::compliant_building_beam().connections;
            }
            set(&mut document, count);
            let report = report_of(&document);
            let rows: Vec<_> = report.checks.iter().filter(|c| c.id.starts_with(&prefix)).collect();
            assert_eq!(rows.len(), usize::from(open), "{collection}.{field} = {count}");
            for row in rows {
                assert_eq!(row.status, CheckStatus::UnverifiedBasis);
                assert!(row.explanation.en.contains(&format!("”: {count} is outside the range of our model")), "{}", row.explanation.en);
                assert!(row.explanation.de.contains(&format!("“: {count} liegt außerhalb des Bereichs unseres Modells")), "{}", row.explanation.de);
            }
        }
    }
}

/// 🥪️ A layup without layers used to end the evaluation; the case stays open and asks for the number of layers.
#[test]
fn a_panel_case_without_layers_is_open() {
    for entry in ["T-97", "T-107"] {
        let mut document = catalogue_demo_document();
        document.cases.retain(|c| c.entry_id == entry);
        assert!(!document.cases.is_empty(), "{entry}");
        for case in &mut document.cases {
            case.numbers.iter_mut().filter(|n| n.id == "n_layers").for_each(|n| n.value = 0.0);
        }
        let id = format!("en1995.{}.input.{}", entry.to_ascii_lowercase(), document.cases[0].id);
        let row = check(&report_of(&document), &id).clone();
        assert_eq!(row.status, CheckStatus::UnverifiedBasis);
        assert!(row.remedies[0].target.path.ends_with("[id=n_layers].value"), "{:?}", row.remedies);
    }
}

#[path = "../🗣️german-text/🦀️.rs"]
mod german_text;

/// 🗣️ Every calculated case and document explains itself in German with a decimal comma, without an English word of a calculation step and without a stored choice in place of its label.
#[test]
fn every_calculated_check_is_written_in_german() {
    let stored = german_text::stored_words();
    let mut found = BTreeSet::new();
    let cases: Vec<_> = complete_cases().iter().flat_map(|(entry, case)| evaluate_case(entry, case)).collect();
    let documents: Vec<_> = bundled_examples().into_iter().map(|(_, document)| document).chain(EFFECT_DOCUMENTS.map(effect_document)).chain([entity_demo_document()]).collect();
    let reports: Vec<_> = documents.iter().flat_map(|document| report_of(document).checks).collect();
    for check in cases.iter().chain(&reports) {
        for text in [&check.title.de, &check.explanation.de].into_iter().chain(check.remedies.iter().map(|remedy| &remedy.action.de)) {
            found.extend(german_text::leak(text, &stored).map(|leak| format!("{}: {leak}: {text}", check.id)));
        }
    }
    assert!(cases.len() > 200 && reports.len() > 200, "{} and {} checks", cases.len(), reports.len());
    assert!(found.is_empty(), "{found:#?}");
    assert_eq!(["σ = 0.35", "M = 2.5000e6", "w=10.7", "16.7 mm", "a vs b", "(nail_predrilled)"].map(|text| german_text::leak(text, &stored).is_some()), [true; 6]);
    assert_eq!(["nach EN 1995-1-1 6.1.6", "Tabelle 3.1", "Gl. 6.10 mit γ", "[6.23/6.24]", "Grundlage: ndp.en1995.k-fi.glulam."].map(|text| german_text::leak(text, &stored)), [const { None }; 5]);
}

/// 🏛️ A case that takes the full strength of a member that may buckle says so and gives no pass; a failure stays, and lengths or a stocky section lift the reservation.
#[test]
fn a_case_without_a_buckling_length_names_the_assumption_and_never_passes() {
    let base = |b: f64, h: f64| [("b", b), ("h", h), ("sc", 1.0), ("m_z", 0.0), ("t_req", 30.0), ("face_left", 1.0), ("face_right", 1.0), ("face_top", 1.0), ("face_bottom", 1.0)].iter().fold(Case::new("st", AnnexChoice::En).with_s("class", "GL24h").with_s("duration", "medium").with_s("situation", "persistent"), |case, (key, value)| case.with_n(key, *value));
    let of = |entry: &str, case: &Case, key: &str| evaluate_case(entry, case).into_iter().find(|row| row.id.contains(&format!(".{key}."))).unwrap_or_else(|| panic!("{entry} {key}"));
    let reserved = |row: &semio_s_plugin_norm_compliance::CheckResult| row.explanation.en.contains("No pass:") && row.explanation.en.contains("k_c") && row.explanation.de.contains("Nicht erfüllt:") && row.explanation.de.contains("k_c");
    let (tall, flat) = (base(120.0, 400.0), base(400.0, 120.0));
    let pressed = tall.clone().with_n("n_c", 1e4);
    for (entry, case, key) in [
        ("T-12", pressed.clone(), "compression"),
        ("T-12", pressed.clone().with_n("lef_y", 9000.0).with_n("lef_z", 9000.0), "compression"),
        ("T-17", pressed.clone().with_n("m_y", 1e6), "compression_bending_6_19"),
        ("T-17", pressed.clone().with_n("m_y", 1e6), "compression_bending_6_20"),
        ("T-101", tall.clone().with_n("m_fi", 1e5), "fire_resistance"),
        ("T-102", flat.clone().with_n("m_fi", 1e5).with_n("n_c_fi", 1e3), "fire_time"),
        ("T-106", tall.clone().with_n("m_fi", 1e5), "fire_resistance"),
    ] {
        let row = of(entry, &case, key);
        assert!(reserved(&row) && row.utilization <= 1.0 && row.status == CheckStatus::UnverifiedBasis, "{entry} {key}: {row:?}");
    }
    assert_eq!(of("T-12", &tall.clone().with_n("n_c", 1e8), "compression").status, CheckStatus::Fail);
    assert!(!reserved(&of("T-12", &pressed.clone().with_n("lef_y", 100.0).with_n("lef_z", 100.0), "compression")));
    assert!(!reserved(&of("T-101", &flat.with_n("m_fi", 1e5), "fire_resistance")));
}

/// 🧭️ Compression is checked about both axes, each with its own length and slenderness: in members, on the charred section and in the cases that take a force; a case with one axis says so.
#[test]
fn compression_is_checked_about_both_axes_with_their_own_lengths() {
    let ratio = |y: f64, z: f64, id: &str| {
        let mut document = effect_document("column-pass");
        let member = &mut document.members[0];
        (member.buckling_length_y_m, member.buckling_length_z_m, member.fire_duration_s) = (y, z, 1800.0);
        check(&report_of(&document), &format!("en1995.{id}.beam-B1")).utilization
    };
    for id in ["6.3.2.compression", "6.3.2.c.combined", "1-2.4.fire-axial"] {
        let short = ratio(0.5, 0.5, id);
        assert!(ratio(30.0, 0.5, id) > 1.05 * short && ratio(0.5, 30.0, id) > 1.05 * short, "{id}");
    }
    let beam = |y: f64, z: f64| [("sc", 1.0), ("b", 120.0), ("h", 400.0), ("m_y", 1e6), ("m_z", 0.0), ("n_c", 5e4), ("lef", 1000.0), ("lef_y", y), ("lef_z", z), ("restrained", 0.0)].iter().fold(Case::new("ax", AnnexChoice::En).with_s("class", "GL24h").with_s("duration", "medium").with_s("situation", "persistent"), |case, (key, value)| case.with_n(key, *value));
    let of = |entry: &str, case: &Case, key: &str| evaluate_outcomes(entry, case).unwrap().into_iter().find(|row| row.key == key).unwrap_or_else(|| panic!("{entry} {key}")).demand;
    for (y, z) in [(500.0, 500.0), (12_000.0, 500.0), (500.0, 12_000.0)] {
        for key in ["buckling_y", "buckling_z"] {
            assert!((of("T-22", &beam(y, z), key) - of("T-20", &beam(y, z), key)).abs() < 1e-12, "{key} {y} {z}");
        }
    }
    assert!(of("T-22", &beam(12_000.0, 500.0), "buckling_y") > 1.5 * of("T-22", &beam(500.0, 500.0), "buckling_y"));
    let second = evaluate_case("T-24", &beam(4000.0, 500.0)).into_iter().find(|row| row.id.contains(".second_order.")).expect("T-24");
    assert!(second.explanation.en.contains("held about z") && second.explanation.de.contains("um z als gehalten"), "{:?}", second.explanation);
}

/// 🚶️ Without a number of persons a footbridge names both ways to enter it, and either one is enough.
#[test]
fn a_footbridge_takes_the_crowd_density_or_the_number_of_persons() {
    let bridge = [("span_m", 30.0), ("ei_nm2", 8.5e8), ("mass_kg_m", 800.0), ("zeta", 0.015), ("deck_width_m", 3.0)].iter().fold(Case::new("bridge", AnnexChoice::En).with_s("comfort", "normal").with_s("crowd_model", "en1995-2"), |case, (key, value)| case.with_n(key, *value));
    let refused = evaluate_outcomes("T-120", &bridge).expect_err("no persons");
    assert_eq!((refused.code, refused.fields.iter().map(|field| field.to_string()).collect::<Vec<_>>()), ("input.missing-any", vec!["crowd_density".to_string(), "n_peds".to_string()]));
    let entered = |key: &str, value: f64| evaluate_outcomes("T-120", &bridge.clone().with_n(key, value)).expect("result")[1].demand;
    assert!((entered("crowd_density", 0.5) - entered("n_peds", 45.0)).abs() < 1e-12);
}

/// 🧾 Every complete design case of the catalogue fixture and of the demo document.
fn complete_cases() -> Vec<(String, Case)> {
    let fixture = catalogue_fixture();
    let committed = fixture["cases"].as_array().unwrap().iter().map(|row| (row["entry"].as_str().unwrap().to_string(), case_of(row))).collect::<Vec<_>>();
    let demo = catalogue_demo_cases().into_iter().map(|row| {
        let numbers = row.numbers.iter().fold(Case::new("demo", AnnexChoice::De), |case, number| case.with_n(&number.id, number.value));
        (row.entry_id.clone(), row.texts.iter().fold(numbers, |case, text| case.with_s(&text.id, &text.value)))
    });
    committed.into_iter().chain(demo).collect()
}

fn names_input(refusal: &Refusal, key: &str) -> bool {
    refusal.fields.iter().any(|field| field == key)
}

/// 🕳️ Without one input of a complete case the case is open and names it, or the rows that remain keep their values: no evaluator hides a default. An effective length entered without a span stands alone and is the only value that may change.
#[test]
fn no_design_case_hides_a_default() {
    let (mut removed, mut open) = (0usize, 0usize);
    for (entry, case) in complete_cases() {
        let whole = evaluate_case(&entry, &case);
        assert!(whole.iter().all(|row| !row.id.contains(".input.")), "{entry} is complete: {:?}", evaluate_outcomes(&entry, &case).err());
        for key in case.num.keys().chain(case.text.keys()).filter(|key| (entry.as_str(), key.as_str()) != ("T-22", "l")) {
            let mut less = case.clone();
            less.num.remove(key);
            less.text.remove(key);
            removed += 1;
            let rows = evaluate_case(&entry, &less);
            if let Err(reason) = evaluate_outcomes(&entry, &less) {
                assert!(names_input(&reason, key), "{entry} without {key}: {reason}");
                assert!(rows.len() == 1 && rows[0].status == CheckStatus::UnverifiedBasis && !rows[0].remedies.is_empty(), "{entry} without {key}");
                open += 1;
                continue;
            }
            for row in rows.iter().filter(|row| !row.explanation.en.contains("No verdict:")) {
                let before = whole.iter().find(|before| before.id == row.id).unwrap_or_else(|| panic!("{entry} without {key} gains {}", row.id));
                assert!((row.utilization - before.utilization).abs() <= 1e-9 * before.utilization.abs().max(1.0) && row.status == before.status, "{entry} without {key} changes {}: {} {}", row.id, before.utilization, row.utilization);
            }
        }
    }
    assert!(removed > 1200 && open > 1000, "{removed} inputs removed, {open} cases open");
}

/// 🌱️ A case grown from nothing asks for one offered input after the other until it has a result.
#[test]
fn every_input_a_design_case_asks_for_is_offered() {
    let entries = registry();
    for (id, case) in complete_cases() {
        let entry = entries.iter().find(|entry| entry.id == id).expect("entry");
        let mut grown = Case::new("grown", case.annex);
        while let Err(reason) = evaluate_outcomes(&id, &grown) {
            for text in evaluate_case(&id, &grown).iter().flat_map(|row| [&row.explanation, &row.title].into_iter().chain(row.remedies.iter().map(|remedy| &remedy.action))).flat_map(|text| [&text.en, &text.de]) {
                assert!(!text.contains(['{', '}']), "{id}: {text}");
            }
            let missing = |key: &&String| !grown.num.contains_key(*key) && !grown.text.contains_key(*key) && names_input(&reason, key);
            let key = case.num.keys().chain(case.text.keys()).filter(missing).max_by_key(|key| key.len()).unwrap_or_else(|| panic!("{id}: {reason}")).clone();
            assert!(entry.inputs.contains(&key.as_str()), "{id} asks for {key} and does not offer it");
            grown = match case.num.get(&key) {
                Some(value) => grown.with_n(&key, *value),
                None => grown.with_s(&key, &case.text[&key]),
            };
        }
    }
}

/// ☑️ Every choice the input list offers is one the evaluator has a rule for.
#[test]
fn no_offered_choice_is_refused_by_the_evaluator() {
    use semio_s_plugin_norm_compliance::design_case::{declared, CaseCatalogue, InputKind};
    let entries = En1995Cases::entries();
    let mut tried = 0usize;
    for (id, case) in complete_cases() {
        let entry = entries.iter().find(|entry| entry.id == id).expect("entry");
        for input in declared::<En1995Cases>(entry).into_iter().filter(|input| input.kind == InputKind::Choice && !input.key.starts_with("class")) {
            for choice in input.choices {
                let reason = evaluate_outcomes(&id, &case.clone().with_s(input.key, choice.value)).err();
                let unknown = ["input.not-offered", "input.moment-line", "value.gamma-m-not-given", "value.no-charring-rate", "value.lamination-class", "value.class-without-density"];
                assert!(reason.as_ref().is_none_or(|reason| !unknown.contains(&reason.code)), "{id} {} = {}: {reason:?}", input.key, choice.value);
                tried += 1;
            }
        }
    }
    assert!(tried > 300, "{tried} choices");
}

/// 🚫️ A choice without a rule is refused and never counts as another one.
#[test]
fn a_choice_without_a_rule_leaves_the_case_open() {
    for (entry, key, value) in [("T-60", "load_case", "udl"), ("T-61", "load_case", "udl"), ("T-22", "load_case", "two_span_udl"), ("T-22", "load_pos", "tension"), ("T-30", "side", "support"), ("T-45", "side", "tension"), ("T-32", "shape", "rect"), ("T-70", "panel", "fibreboard"), ("T-76", "kind", "dowel"), ("T-105", "kind1", "gypsum")] {
        let (_, case) = complete_cases().into_iter().find(|(id, case)| id == entry && (key != "load_case" && key != "load_pos" || case.num.contains_key("l"))).unwrap_or_else(|| panic!("{entry}"));
        let refused = case.with_s(key, value);
        let reason = evaluate_outcomes(entry, &refused).err().unwrap_or_else(|| panic!("{entry} accepts {key} = {value}"));
        assert_eq!(reason, Refusal::not_offered(key, value), "{entry}");
        let rows = evaluate_case(entry, &refused);
        assert!(rows.len() == 1 && rows[0].status == CheckStatus::UnverifiedBasis && rows[0].explanation.en != rows[0].explanation.de, "{entry} {key}");
    }
}

/// 🧷️ Table 6.1: a load on the top edge of a simply supported beam makes the effective length longer by 2h, one on the bottom edge shorter by 0.5h; a cantilever gets no credit from either edge.
#[test]
fn the_position_of_the_load_changes_the_effective_length_in_the_right_direction() {
    let length = |load: &str, position: &str| lef_ltb(5000.0, 400.0, load, position);
    assert_eq!([length("udl", "centroid"), length("udl", "top"), length("udl", "bottom")], [4500.0, 5300.0, 4300.0]);
    assert_eq!([length("cantilever_udl", "centroid"), length("cantilever_udl", "top"), length("cantilever_udl", "bottom")], [2500.0, 3300.0, 3300.0]);
    let beam = Case::new("ltb", AnnexChoice::En).with_s("class", "GL24h").with_s("duration", "medium").with_s("situation", "persistent").with_s("load_case", "udl").with_n("sc", 1.0).with_n("b", 80.0).with_n("h", 400.0).with_n("l", 8000.0).with_n("m_y", 10e6).with_n("restrained", 0.0);
    let used = |position: &str| outcome_of("T-22", &beam.clone().with_s("load_pos", position), "ltb").utilization;
    assert!(used("top") > used("centroid") && used("centroid") > used("bottom"));
}

/// 🔨️ Square and other nails follow the rules of nails for the effective number, the withdrawal and the embedment, not those of bolts or screws.
#[test]
fn every_nail_shape_follows_the_rules_of_nails() {
    let withdrawal = |kind: &str| outcome_of("T-76", &[("d", 4.0), ("rho_k", 350.0), ("kmod", 0.8), ("t_pen", 60.0), ("d_head", 8.0), ("t_head_side", 30.0), ("f_ax_ed", 100.0)].iter().fold(Case::new("nail", AnnexChoice::En), |case, (key, value)| case.with_n(key, *value)).with_s("kind", kind), "axial").utilization;
    for kind in ["nail_square", "nail_other"] {
        assert_eq!(n_ef_value(kind, 4.0, 40.0, 4.0, 0.0), n_ef_value("nail", 4.0, 40.0, 4.0, 0.0), "{kind}");
        assert_eq!(embedment_fh(kind, "timber", 350.0, 4.0, 90.0, "softwood", 0.0), embedment_fh("nail", "timber", 350.0, 4.0, 90.0, "softwood", 0.0), "{kind}");
        assert_eq!(withdrawal(kind), withdrawal("nail"), "{kind}");
    }
}

/// 🥪️ A panel of up to nine layers is a valid case; layers above the seventh used to be refused as unknown inputs.
#[test]
fn a_panel_case_of_nine_layers_has_no_unknown_input() {
    use semio_s_plugin_norm_compliance::design_case::{issues, CaseCatalogue, DesignCase};
    for id in ["T-97", "T-107"] {
        let entry = En1995Cases::entries().into_iter().find(|entry| entry.id == id).expect("entry");
        let mut case = DesignCase::from(&catalogue_demo_cases().into_iter().find(|row| row.entry_id == id).expect("demo"));
        case.values.numbers.insert("n_layers".into(), 9.0);
        for layer in 1..=9 {
            case.values.numbers.insert(format!("t{layer}"), 30.0);
            case.values.numbers.insert(format!("o{layer}"), f64::from(layer % 2));
        }
        assert!(issues::<En1995Cases>(&entry, &case.values).is_empty(), "{id}");
        assert!(evaluate_design_case(&case, AnnexChoice::De).iter().all(|row| !row.id.contains("input.")), "{id}");
    }
}

/// ➕️ An entered tension and an entered compression force are each checked; the tension used to hide the compression.
#[test]
fn an_axial_case_with_both_forces_checks_both() {
    let (_, case) = complete_cases().into_iter().find(|(id, _)| id == "T-17").expect("T-17");
    let keys = |case: &Case| evaluate_outcomes("T-17", case).unwrap().into_iter().map(|row| row.key).collect::<Vec<_>>();
    assert_eq!(keys(&case), ["tension_bending_6_17", "tension_bending_6_18", "compression_bending_6_19", "compression_bending_6_20"]);
    assert_eq!(keys(&case.with_n("n_c", 0.0)).len(), 2);
}

/// 🧾️ Every value the document checks take for an input nobody entered is said in the row in both languages: a favourable or unsourced one gives no pass, a cautious one names its value.
#[test]
fn every_stand_in_of_a_document_check_is_said_in_its_row() {
    let report = report_of(&effect_document("document-stand-ins-pass"));
    assert!(report.failing().next().is_none(), "{:?}", report.failing().map(|c| c.id.clone()).collect::<Vec<_>>());
    for (id, en, de) in [
        ("6.1.6.bending.beam-free", "Not entered, taken as: no lateral restraint", "Nicht eingegeben, angesetzt: keine seitliche Halterung"),
        ("6.1.6.bending.beam-free", "No pass: the document does not say where the load acts or whether the supports hold the member against twisting", "Nicht erfüllt: das Dokument nennt den Lastangriffspunkt nicht und auch nicht, ob die Auflager das Bauteil gegen Verdrehen halten"),
        ("6.1.5.c90.beam-free", "no part of the member beyond the support", "kein Überstand"),
        ("6.1.7.shear.beam-notch", "No pass: the distance x of the notch from the support is zero", "Nicht erfüllt: der Abstand x der Ausklinkung"),
        ("7.3.stiffness.floor-still", "No verdict: the deck of 22 mm", "Kein Urteil: die Beplankung von 22 mm"),
        ("7.3.velocity.floor-still", "ζ = 0.01 (unverified)", "ζ = 0,01 (ungeprüft)"),
        ("2.a.fatigue.girder", "No pass: the damage consequence factor β is not entered", "Nicht erfüllt: der Beiwert β für die Schadensfolgen ist nicht eingegeben"),
        ("2.a.fatigue.girder", "label and curve do not match", "Bezeichnung und Kurve passen nicht zusammen"),
        ("2.b.avert.girder", "taken as: ζ = 0.01 (unverified)", "angesetzt: ζ = 0,01 (ungeprüft)"),
        ("2.uls.bending.girder", "acts on the width b = 0.24 m of the girder only", "wirkt nur auf die Breite b = 0,24 m des Trägers"),
        ("8.2.3.johansen.conn-steel", "taken as: a thin steel plate", "angesetzt: ein dünnes Stahlblech"),
        ("8.2.3.johansen.conn-steel", "No pass: the steel plate is taken in the centre", "Nicht erfüllt: das Stahlblech ist innenliegend angesetzt"),
        ("8.2.3.johansen.conn-steel", "Not entered, taken as: the load along the grain (α = 0), the worst angle", "Nicht eingegeben, angesetzt: die Kraft in Faserrichtung (α = 0), der ungünstigste Winkel"),
        ("8.spacing.a4t.conn-steel", "No pass: the direction of the load is not entered", "Nicht erfüllt: die Richtung der Kraft ist nicht eingegeben"),
        ("scope.altitude.beam-free.q", "up to 1000 m", "bis 1000 m"),
        ("scope.damping.floors.floor-1", "ζ = 0.01", "ζ = 0,01"),
        ("scope.distance.cutouts.cutout-1", "The distance x is zero", "Der Abstand x ist null"),
        ("scope.bending.cutouts.cutout-2", "at the hole are not verified", "am Loch sind nicht nachgewiesen"),
        ("scope.method-b.diaphragms.diaphragm-1", "all four are taken as 1", "alle vier sind ohne Quelle mit 1 angesetzt"),
        ("scope.count.trusses.truss-1", "this truss alone", "diesen Träger allein"),
        ("scope.bars.trusses.truss-1", "in the plane of the truss and out of it", "in der Fachwerkebene und aus ihr heraus"),
        ("scope.posts.diaphragms.diaphragm-1", "in the plane of the wall and out of it", "in der Wandebene und aus ihr heraus"),
    ] {
        let row = check(&report, &format!("en1995.{id}"));
        assert_eq!(row.status, CheckStatus::UnverifiedBasis, "{id}");
        assert!(row.explanation.en.contains(en) && row.explanation.de.contains(de), "{id}: {:?}", row.explanation);
    }
    let said = |id: &str| report.checks.iter().find(|c| c.id == format!("en1995.{id}")).map(|c| c.explanation.en.clone()).unwrap_or_default();
    assert!(!said("6.1.6.bending.beam-B1").contains("Not entered") && !said("6.1.7.shear.beam-B1").contains("No pass"), "a restrained member without a notch says neither");
}

/// ⚖️ A favourable stand-in never softens a proven failure; one that rests on a value without a source is no proof of a failure either.
#[test]
fn a_stand_in_keeps_a_proven_failure_and_proves_none() {
    let notched = beam_with(|m| (m.notch_depth_m, m.notch_distance_m, m.b_m) = (0.2, 0.0, 0.02));
    assert_eq!(check(&report_of(&notched), "en1995.6.1.7.shear.beam-B1").status, CheckStatus::Fail);
    let soft = check(&report_of(&effect_document("vibration-fail")), "en1995.7.3.velocity.beam-B1").clone();
    assert!(soft.utilization > 1.0 && soft.status == CheckStatus::UnverifiedBasis && soft.remedies.iter().any(|r| !r.applicable && r.action.en.contains("“Timber floors”")), "{soft:?}");
}

/// 🌉️ The factor β multiplies the load cycles of the fatigue check; it used to be read by no check.
#[test]
fn the_damage_consequence_factor_multiplies_the_load_cycles() {
    let fatigue = |beta: f64| {
        let mut document = En1995Snapshot::compliant_bridge();
        document.members[0].bridge_beta = beta;
        check(&report_of(&document), "en1995.2.a.fatigue.bridge-G1").clone()
    };
    let (open, one, three) = (fatigue(0.0), fatigue(1.0), fatigue(3.0));
    assert!((three.utilization - 3.0 * one.utilization).abs() <= 1e-12 * three.utilization && open.utilization == one.utilization);
    assert!(open.explanation.en.contains("β is not entered") && !one.explanation.en.contains("β is not entered"));
}

/// 🔩️ A pattern loaded at an angle has a loaded edge: its distance is checked as a₄,t besides a₄,c.
#[test]
fn a_pattern_under_an_angle_checks_the_loaded_edge() {
    let mut document = entity_demo_document();
    let holds_edge = |d: &En1995Snapshot| report_of(d).checks.iter().any(|c| c.id.starts_with("en1995.t-74.a4t."));
    document.fasteners[0].load_angle_rad = 0.0;
    assert!(!holds_edge(&document));
    document.fasteners[0].load_angle_rad = 0.5;
    assert!(holds_edge(&document));
}

/// 🧷️ Table 6.1 is read from secondary sources only: a lateral buckling check that uses it says so and never passes, one with an entered effective length does not use it.
#[test]
fn a_lateral_buckling_case_on_table_6_1_is_marked_unverified_in_its_row() {
    let beam = [("sc", 1.0), ("b", 120.0), ("h", 400.0), ("m_y", 1e6), ("m_z", 0.0), ("n_c", 0.0), ("lef_y", 3000.0), ("lef_z", 3000.0), ("restrained", 0.0)].iter().fold(Case::new("ltb", AnnexChoice::En).with_s("class", "GL24h").with_s("duration", "medium").with_s("situation", "persistent"), |case, (key, value)| case.with_n(key, *value));
    let table = beam.clone().with_n("l", 5000.0).with_s("load_case", "udl").with_s("load_pos", "centroid");
    for (entry, key) in [("T-22", "ltb"), ("T-22", "ltb_compression"), ("T-23", "biaxial_ltb")] {
        let row = outcome_of(entry, &table, key);
        assert_eq!(row.status, CheckStatus::UnverifiedBasis, "{entry}");
        assert!(row.explanation.en.contains("two secondary sources") && row.explanation.de.contains("zwei Sekundärquellen"), "{entry}: {:?}", row.explanation);
        assert!(!outcome_of(entry, &beam.clone().with_n("lef", 4500.0), key).explanation.en.contains("secondary sources"), "{entry}");
    }
    assert_eq!(outcome_of("T-22", &table.with_n("m_y", 1e9), "ltb").status, CheckStatus::Fail, "a failure stays");
}

/// 🧭️ With the direction of the load, the deck width and the altitude entered, the rows no longer name them as missing; an angle that is asked for and not entered still is.
#[test]
fn an_entered_direction_width_and_altitude_end_their_stand_ins() {
    let report = report_of(&effect_document("entered-inputs-pass"));
    let said = |id: &str| check(&report, &format!("en1995.{id}")).explanation.clone();
    for id in ["8.2.2.johansen.conn-along", "8.2.2.johansen.conn-angle", "8.spacing.a4t.conn-angle"] {
        assert!(!said(id).en.contains("not entered") && !said(id).de.contains("nicht eingegeben"), "{id}: {:?}", said(id));
    }
    let (worst, open) = (said("8.2.2.johansen.conn-no-angle"), said("8.spacing.a4t.conn-no-angle"));
    assert!(worst.en.contains("the angle α of the load as 0, the worst one") && worst.de.contains("der Winkel α der Kraft mit 0, der ungünstigste"), "{worst:?}");
    assert!(open.en.contains("the angle α is not entered") && open.de.contains("der Winkel α ist nicht eingegeben"), "{open:?}");
    assert!(["2.uls.bending.girder", "2.sls.deflection.girder", "2.b.avert.girder", "2.b.ahor.girder", "2.a.fatigue.girder"].iter().all(|id| !said(id).en.contains("deck width")));
    assert!(!report.checks.iter().any(|c| c.id.starts_with("en1995.scope.altitude.")));
    for (id, path) in [("scope.splitting.conn-angle", "connections[id=conn-angle].loadAngleRad"), ("scope.angle.fasteners.fastener-1", "fasteners[id=fastener-1].loadAngleRad")] {
        let row = check(&report, &format!("en1995.{id}"));
        assert_eq!((row.status, row.subject.path.as_str()), (CheckStatus::UnverifiedBasis, path), "{id}");
    }
    assert!(!report.checks.iter().any(|c| c.id == "en1995.scope.splitting.conn-along"));
}

/// 🌳️ Across the grain the embedment strength falls with the kind of wood of the strength class; a failure along the grain that holds at another angle is no verdict while the direction is not entered.
#[test]
fn the_load_angle_lowers_the_capacity_and_follows_the_wood() {
    use semio_s_artifact_norm_en1995_model::{LoadDirection, StrengthClass};
    let limit = |direction: LoadDirection, angle: f64| check(&report_of(&joint_with(|c| (c.load_direction, c.load_angle_rad, c.number, c.rows) = (direction, angle, 2, 2))), "en1995.8.2.2.johansen.conn-C1").limit.value;
    let (open, along) = (limit(LoadDirection::NotEntered, 0.0), limit(LoadDirection::AlongGrain, 0.0));
    assert_eq!(open, along);
    assert!(limit(LoadDirection::AtAngle, 0.5) < along && limit(LoadDirection::AtAngle, 1.5) < limit(LoadDirection::AtAngle, 0.5));
    assert_eq!([StrengthClass::C24, StrengthClass::D40, StrengthClass::Gl28h, StrengthClass::Lvl32].map(|class| wood_of(class.id())), ["softwood", "hardwood", "softwood", "lvl"]);
    let spacing = |direction: LoadDirection| check(&report_of(&joint_with(|c| (c.load_direction, c.spacing_m) = (direction, 4.5 * c.diameter_m))), "en1995.8.spacing.a1.conn-C1").clone();
    let (missing, entered) = (spacing(LoadDirection::NotEntered), spacing(LoadDirection::AlongGrain));
    assert_eq!((missing.status, entered.status), (CheckStatus::UnverifiedBasis, CheckStatus::Fail), "5 d along the grain, 4 d across it");
    assert!(missing.utilization > 1.0 && missing.explanation.en.contains("No verdict: the direction of the load is not entered") && missing.remedies.iter().any(|r| r.target.path.ends_with(".loadDirection")), "{missing:?}");
}

/// 🌉️ Fatigue rests on a curve that does not match the label of its coefficients: it never passes, whatever is entered, and a failure stays.
#[test]
fn a_fatigue_check_never_passes_on_coefficients_of_another_curve() {
    let fatigue = |crowd: f64| {
        let mut document = En1995Snapshot::compliant_bridge();
        (document.members[0].bridge_crowd_per_m2, document.members[0].bridge_deck_width_m) = (crowd, 1.5);
        check(&report_of(&document), "en1995.2.a.fatigue.bridge-G1").clone()
    };
    let (low, high) = (fatigue(1.0), fatigue(1e6));
    assert_eq!((low.status, high.status), (CheckStatus::UnverifiedBasis, CheckStatus::Fail));
    assert!([low, high].iter().all(|row| row.explanation.en.contains("unverified: a and b") && row.explanation.de.contains("ungeprüft: a und b")));
}

/// 🎚️ The choices of a document with their JSON pointers: every text leaf but ids and labels; design cases are left out, they read their own row alone.
fn choice_leaves(tree: &serde_json::Value) -> Vec<(String, String)> {
    fn walk(at: &str, value: &serde_json::Value, out: &mut Vec<(String, String)>) {
        match value {
            serde_json::Value::Object(map) => map.iter().filter(|(key, _)| !(at.is_empty() && *key == "cases")).for_each(|(key, child)| walk(&format!("{at}/{key}"), child, out)),
            serde_json::Value::Array(items) => items.iter().enumerate().for_each(|(index, child)| walk(&format!("{at}/{index}"), child, out)),
            serde_json::Value::String(text) => out.push((at.to_owned(), text.clone())),
            _ => {}
        }
    }
    let mut out = Vec::new();
    walk("", tree, &mut out);
    out.retain(|(at, _)| at.rsplit('/').next().is_some_and(|key| key != "id" && !key.ends_with("Id") && !key.starts_with("label")));
    out
}

/// 🧮️ A unit whose declared reads leave out a choice of the document or of another row keeps its rows when that choice changes, so no edit of one leaves an old verdict standing.
#[test]
fn every_unit_declares_the_choices_it_reads() {
    use semio_s_artifact_norm_en1995_model::UlsEquation;
    use semio_s_plugin_norm_compliance::incremental_evaluation::UnitSource;
    const SHARED: [&str; 3] = ["annex", "ulsEquation", "reliabilityClass"];
    let tree = |document: &En1995Snapshot| serde_json::to_value(document).expect("json");
    let column = |at: &str| at.split('/').filter(|part| part.parse::<usize>().is_err()).collect::<Vec<_>>().join("/");
    let bases = [En1995Snapshot::noncompliant_building(), En1995Snapshot::noncompliant_bridge(), entity_demo_document(), catalogue_demo_document(), En1995Snapshot::full_showcase()];
    let documents: Vec<En1995Snapshot> = bases.iter().flat_map(|base| [AnnexChoice::En, AnnexChoice::De].map(|annex| En1995Snapshot { annex, ..base.clone() })).collect();
    let variants = [(UlsEquation::Eq610, ReliabilityClass::RC1), (UlsEquation::Eq610ab, ReliabilityClass::RC3)].map(|(uls_equation, reliability_class)| En1995Snapshot { uls_equation, reliability_class, ..bases[0].clone() });
    let mut offered: std::collections::BTreeMap<String, BTreeSet<String>> = std::collections::BTreeMap::new();
    for (at, choice) in documents.iter().chain(&variants).flat_map(|document| choice_leaves(&tree(document))) {
        offered.entry(column(&at)).or_default().insert(choice);
    }
    let (mut undeclared, mut moved) = (BTreeSet::new(), BTreeSet::new());
    for document in &documents {
        let plain = tree(document);
        let units = En1995Units::units(document);
        let rows: Vec<_> = units.iter().map(|unit| unit.execute(document)).collect();
        for (at, now) in choice_leaves(&plain) {
            let path = at[1..].replace('/', ".");
            let shared = SHARED.iter().copied().find(|shared| *shared == path);
            for choice in offered[&column(&at)].iter().filter(|choice| **choice != now).take(2) {
                let mut changed = plain.clone();
                *changed.pointer_mut(&at).expect("the leaf") = serde_json::json!(choice);
                let changed: En1995Snapshot = serde_json::from_value(changed).expect("a document with another choice");
                for (unit, before) in units.iter().zip(&rows) {
                    let declared = unit.reads.covers(&path);
                    if (declared && shared.is_none_or(|shared| moved.contains(shared))) || unit.execute(&changed) == *before {
                        continue;
                    }
                    moved.extend(shared);
                    if !declared {
                        undeclared.insert(format!("{:?} reads {path}", unit.id));
                    }
                }
            }
        }
    }
    assert!(undeclared.is_empty(), "{undeclared:#?}");
    assert_eq!(moved, BTreeSet::from(SHARED));
}

/// 🛋️ A floor below 8 Hz has no velocity row, and its frequency row says why; from 8 Hz on the row is there and nothing is said.
#[test]
fn a_floor_without_a_velocity_row_says_why() {
    for (span, slow) in [(5.0, false), (9.0, true), (10.0, true)] {
        let mut document = En1995Snapshot::compliant_building_beam();
        document.members[0].span_m = span;
        let report = evaluate_structure(&document);
        let explanation = &report.checks.iter().find(|check| check.id == "en1995.7.3.f1.beam-B1").expect("the frequency row").explanation;
        assert_eq!(report.checks.iter().all(|check| !check.id.starts_with("en1995.7.3.velocity.")), slow, "{span} m");
        assert_eq!((explanation.en.contains("special investigation"), explanation.de.contains("besondere Untersuchung")), (slow, slow), "{explanation:?}");
    }
}

/// ➖️ No number of the showcase or of the design cases, made ten thousand times larger or smaller or cut to a tenth, gives a row with a negative or endless utilisation: such a row would count as met.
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
    for document in [En1995Snapshot::full_showcase(), catalogue_demo_document()] {
        let tree = serde_json::to_value(&document).expect("JSON");
        let units = En1995Units::units(&document);
        let mut leaves = Vec::new();
        numbers("", &tree, &mut leaves);
        for (at, value) in leaves {
            let path = at[1..].replace('/', ".");
            for factor in [1e4, 0.1, 1e-4] {
                let mut changed = tree.clone();
                let leaf = changed.pointer_mut(&at).expect("the number");
                *leaf = if leaf.is_u64() { serde_json::json!((value * factor).round() as u64) } else { serde_json::json!(value * factor) };
                let Ok(changed) = serde_json::from_value::<En1995Snapshot>(changed) else { continue };
                tried += 1;
                let rows = units.iter().filter(|unit| unit.reads.covers(&path)).flat_map(|unit| unit.execute(&changed));
                found.extend(rows.filter(|check| !check.utilization.is_finite() || check.utilization < 0.0).map(|check| format!("{path} = {}: {} {} {:?}", value * factor, check.id, check.utilization, check.status)));
            }
        }
    }
    assert!(tried > 1500, "{tried} documents");
    assert!(found.is_empty(), "{} of {tried}:\n{}", found.len(), found.iter().take(60).cloned().collect::<Vec<_>>().join("\n"));
}

/// 🕳️ Holes that take the whole section fail by name and are not calculated: one hole as deep as the section, too many holes and a hole of a typed cut-out deeper than its beam; the largest net section that is left is still calculated.
#[test]
fn holes_that_leave_no_net_section_fail_and_are_not_calculated() {
    let member = |hole_d: f64, hole_count: f64| Case::new("holes", AnnexChoice::De).with_s("class", "C24").with_s("situation", "persistent").with_s("duration", "medium").with_n("sc", 1.0).with_n("b", 120.0).with_n("h", 240.0).with_n("n_t", 10_000.0).with_n("hole_d", hole_d).with_n("hole_count", hole_count);
    for case in [member(240.0, 1.0), member(18.0, 20_000.0), member(60.0, 4.0)] {
        let rows = evaluate_case("T-18", &case);
        assert_eq!((rows.len(), rows[0].status, rows[0].utilization, rows[0].rated_utilisation()), (1, CheckStatus::Fail, 1.0, None), "a failed row without a calculation reports 1: {rows:?}");
        for (text, names) in [(&rows[0].explanation.en, ["hole diameter", "number of holes", "depth h"]), (&rows[0].explanation.de, ["lochdurchmesser", "anzahl löcher", "höhe h"])] {
            assert!(names.iter().all(|name| text.to_lowercase().contains(name)), "{text}");
        }
    }
    assert!(outcome_of("T-18", &member(239.0, 1.0), "net_section").utilization > 1.0);
    let mut document = entity_demo_document();
    let hole = document.cutouts.iter_mut().find(|cutout| cutout.kind == semio_s_artifact_norm_en1995_model::CutoutKind::Hole).expect("a hole");
    hole.length_m = 1.0;
    let id = hole.id.clone();
    let row = report_of(&document).checks.into_iter().find(|check| check.id.starts_with("en1995.t-18.input.") && check.subject.entity_id == id).expect("the refused hole");
    assert_eq!(row.status, CheckStatus::Fail);
}

/// ➖️ No demand below zero counts as met: a notch deeper than the beam and an apex whose factor k_p is not positive are not calculated, the pressure at a cambered apex takes away no tension (6.54, the recommended expression), and a camber above the deflection is measured by the size of what is left.
#[test]
fn a_demand_below_zero_is_never_a_check_that_is_met() {
    let timber = |entry: &[(&str, f64)]| entry.iter().fold(Case::new("below", AnnexChoice::De).with_s("class", "GL28h").with_s("situation", "persistent").with_s("duration", "medium").with_n("sc", 1.0).with_n("b", 160.0), |case, (key, value)| case.with_n(key, *value));
    for h_ef in [-200.0, 0.0, 401.0] {
        let refused = evaluate_outcomes("T-46", &timber(&[("h", 400.0), ("h_ef", h_ef), ("v_d", 20_000.0), ("n_rods", 2.0), ("r_ax_k", 20_000.0)])).err().unwrap_or_else(|| panic!("h_ef = {h_ef}"));
        assert_eq!((refused.code, refused.fields.as_slice()), ("input.notch", ["h_ef".to_owned(), "h".to_owned()].as_slice()));
    }
    let apex = |alpha: f64, r_in: f64, p_d: f64| timber(&[("m_ap", 5e7), ("h_ap", 1_000.0), ("r_in", r_in), ("alpha_ap_deg", alpha), ("v_beam", 5e9), ("p_d", p_d), ("tau_d", 0.5), ("n_rods", 4.0), ("r_ax_k", 20_000.0)]).with_s("shape", "pitched_cambered");
    assert!(apex_kp(50_f64.to_radians(), 1_000.0 / 700.0) < 0.0);
    for entry in ["T-32", "T-33"] {
        assert_eq!(evaluate_outcomes(entry, &apex(50.0, 200.0, 5.0)).err().map(|refusal| refusal.code), Some("value.no-apex-factor"), "{entry}");
        let rows = evaluate_case(entry, &apex(50.0, 200.0, 5.0));
        assert_eq!((rows.len(), rows[0].status), (1, CheckStatus::UnverifiedBasis), "{entry}");
    }
    for key in ["apex_tension90", "apex_shear_tension"] {
        let [pressed, free] = [1_000.0, 0.0].map(|p_d| outcome_of("T-32", &apex(5.0, 20_000.0, p_d), key));
        assert!(pressed.utilization == free.utilization && free.utilization > 0.0, "{key}");
    }
    let said = outcome_of("T-32", &apex(5.0, 20_000.0, 1_000.0), "apex_tension90").explanation;
    assert!(said.en.contains("of 6.55 is not used") && said.de.contains("nach 6.55 ist nicht angesetzt"), "{said:?}");
    let cambered = |w_c: f64| timber(&[("h", 400.0), ("l", 6_000.0), ("load_g", 2.0), ("load_q", 0.0), ("w_q2", 0.0), ("w_c", w_c), ("limit_fin_divisor", 150.0), ("limit_net_divisor", 200.0)]).with_s("load_case", "udl_ss");
    let net = |w_c: f64| outcome_of("T-61", &cambered(w_c), "w_net_fin").utilization;
    let deflection = net(0.0) * 30.0;
    assert!(deflection > 0.0 && deflection < 30.0, "{deflection} mm against 6000/200");
    assert!((net(2.0 * deflection) - net(0.0)).abs() < 1e-9 && net(1_000.0) > 1.0, "a camber of twice the deflection leaves the same size upwards");
}

/// 📉️ From the largest k_p on an apex passes no check of the transverse tension and says why; before it a steeper roof never lowers k_p by more than the shallow dip, and a failure stays a failure.
#[test]
fn an_apex_beyond_the_largest_k_p_passes_no_check() {
    let kp = |pitch: f64, hr: f64| apex_kp(pitch.to_radians(), hr);
    for (hr, peak) in [(0.8, 19.7), (1.0, 15.9), (1.5, 14.7), (2.0, 14.5)] {
        let falls = |pitch: f64| apex_kp_falls(pitch.to_radians(), hr);
        assert!(!falls(peak - 0.1) && falls(peak + 0.1), "h_ap/r = {hr}");
        assert!(kp(peak, hr) > kp(peak - 2.0, hr) && kp(peak, hr) > kp(peak + 2.0, hr), "h_ap/r = {hr}");
    }
    for hr in (1..=200).map(|step| f64::from(step) / 100.0) {
        let mut highest = 0.0_f64;
        for pitch in (0..=900).map(|step| f64::from(step) / 10.0).take_while(|pitch| !apex_kp_falls(pitch.to_radians(), hr)) {
            assert!(kp(pitch, hr) >= 0.968 * highest, "h_ap/r = {hr}, {pitch}°: {} after {highest}", kp(pitch, hr));
            highest = highest.max(kp(pitch, hr));
        }
    }
    let apex = |pitch: f64, m_ap: f64| {
        let numbers = [("sc", 1.0), ("b", 160.0), ("m_ap", m_ap), ("h_ap", 1_000.0), ("r_in", 500.0), ("alpha_ap_deg", pitch), ("v_beam", 5e9), ("p_d", 0.0), ("tau_d", 0.1), ("n_rods", 4.0), ("r_ax_k", 20_000.0)];
        numbers.iter().fold(Case::new("apex", AnnexChoice::De), |case, (key, value)| case.with_n(key, *value)).with_s("class", "GL28h").with_s("situation", "persistent").with_s("duration", "medium").with_s("shape", "double_tapered")
    };
    for (entry, key) in [("T-32", "apex_tension90"), ("T-32", "apex_shear_tension"), ("T-33", "apex_reinforcement")] {
        let warned = |pitch: f64, m_ap: f64| {
            let row = outcome_of(entry, &apex(pitch, m_ap), key);
            (row.status, row.explanation.en.contains("falls again") && row.explanation.de.contains("fällt bei dieser Dachneigung"))
        };
        assert!(!warned(15.0, 1e5).1, "{key}");
        assert_eq!(warned(17.0, 1e5), (CheckStatus::UnverifiedBasis, true), "{key}");
        assert_eq!(warned(17.0, 1e9), (CheckStatus::Fail, true), "{key}");
    }
}

/// 🔩️ The utilisation of a connection is its force over its resistance for every number of fasteners per row, although the row takes it from the forces of the single fasteners: two of them share by symmetry and cannot show the governing share by themselves.
#[test]
fn a_connection_reports_force_over_resistance_for_every_number_of_fasteners_per_row() {
    use semio_s_artifact_norm_en1995_model::FastenerType;
    for fastener in [FastenerType::Bolt, FastenerType::Dowel, FastenerType::Nail, FastenerType::Screw] {
        for spacing in [0.048, 0.09, 0.2] {
            for (per_row, rows) in [(1, 1), (1, 2), (2, 1), (2, 2), (2, 5), (3, 1), (3, 2), (4, 2), (5, 3), (8, 2), (16, 1), (17, 1), (40, 2)] {
                let mut document = En1995Snapshot::compliant_building_beam();
                let connection = &mut document.connections[0];
                (connection.fastener_type, connection.spacing_m, connection.number, connection.rows) = (fastener, spacing, per_row * rows, rows);
                let report = evaluate_structure(&document);
                let row = report.checks.iter().find(|check| check.id == "en1995.8.2.2.johansen.conn-C1").expect("the row of the connection");
                let ratio = row.computed.value / row.limit.value;
                assert!((row.utilization - ratio).abs() <= 1e-9 * ratio, "{fastener:?}, a1 = {spacing} m, {per_row} per row in {rows}: {} against {ratio}", row.utilization);
            }
        }
    }
}

/// 🚨️ Ordinary inputs that used to pass although the standard refuses them (review of 24 December 2026): each pair is the utilisation of before and of now, the latter by hand from the clause named beside it.
#[test]
fn inputs_that_used_to_pass_by_mistake_no_longer_pass() {
    let of = |entry: &str, numbers: &[(&str, f64)], texts: &[(&str, &str)], key: &str| {
        let case = numbers.iter().fold(Case::new("review", AnnexChoice::En), |case, (id, value)| case.with_n(id, *value));
        outcome_of(entry, &texts.iter().fold(case, |case, (id, value)| case.with_s(id, value)), key)
    };
    let timber = |class: &'static str| [("class", class), ("duration", "medium"), ("situation", "persistent")];
    let raised = [
        ("solid timber gains nothing from a small volume (6.51)", 0.897, 0.35 / (0.8 * 0.4 / 1.3), of("T-11", &[("sigma_t_90", 0.35), ("volume", 1e6), ("sc", 1.0)], &timber("C24"), "tension90")),
        ("a load beyond one depth counts in full (6.1.7 (3))", 0.687, 1.5 * 60e3 / (0.67 * 120.0 * 400.0) / (0.8 * 3.5 / 1.25), of("T-15", &[("b", 120.0), ("h", 400.0), ("v", 60e3), ("v_point", 60e3), ("a_support", 440.0), ("sc", 1.0)], &timber("GL24h"), "shear")),
        ("LVL loses above 300 mm (3.4 (3))", 0.926, 100e6 / (75.0 * 600.0 * 600.0 / 6.0) / (0.5_f64.powf(0.12) * 0.8 * 36.0 / 1.2), of("T-14", &[("b", 75.0), ("h", 600.0), ("m_y", 100e6), ("m_z", 0.0), ("sc", 1.0)], &timber("LVL32"), "bending_6_11")),
        ("a long LVL tie (3.4 (4))", 0.837, 235e3 / 13_500.0 / (0.25_f64.powf(0.06) * 0.8 * 26.0 / 1.2), of("T-10", &[("b", 45.0), ("h", 300.0), ("n_t", 235e3), ("area_net", 13_500.0), ("length", 12_000.0), ("sc", 1.0)], &timber("LVL32"), "tension")),
        ("a nail of 9 d holds a quarter (8.3.2 (7))", 0.921, 200.0 * 1.3 / (0.8 * 0.25 * 20e-6 * 350.0 * 350.0 * 4.0 * 36.0), of("T-76", &[("d", 4.0), ("rho_k", 350.0), ("t_pen", 36.0), ("d_head", 10.0), ("t_head_side", 30.0), ("f_ax_ed", 200.0), ("kmod", 0.8)], &[("kind", "nail")], "axial")),
        ("a corner chars with β_n (EN 1995-1-2 3.4.2)", 0.763, 1.2e6 / ((160.0_f64 - 110.0).powi(3) / 6.0) / (1.25 * 24.0), of("T-102", &[("b", 160.0), ("h", 160.0), ("t_req", 60.0), ("m_fi", 1.2e6), ("face_left", 1.0), ("face_right", 1.0), ("face_top", 1.0), ("face_bottom", 1.0)], &[("class", "C24")], "fire_resistance")),
        ("a board insulates half a minute per mm (EN 1995-1-2 E2.2)", 0.975, 30.0 / 10.0, of("T-105", &[("n_layers", 1.0), ("h1", 20.0), ("t_req", 30.0)], &[("kind1", "timber")], "separating_function")),
        ("50 mm of insulation (EN 1995-1-2 E2.2)", 0.502, 60.0 / 4.5, of("T-105", &[("n_layers", 1.0), ("h1", 50.0), ("t_req", 60.0)], &[("kind1", "insulation")], "separating_function")),
    ];
    for (what, before, now, row) in raised {
        assert!((row.utilization - now).abs() <= 1e-6 * now, "{what}: {} against {now}", row.utilization);
        assert!(before <= 1.0 && row.utilization > before && row.status != CheckStatus::Pass, "{what}: {row:?}");
    }
    let web = |h_w: f64, b_w: f64| of("T-91", &[("b_f", 100.0), ("h_f", 45.0), ("b_w", b_w), ("h_w", h_w), ("e_f", 11_000.0), ("e_w", 4_000.0), ("m_d", 20e6), ("v_d", 12e3), ("f_v_web_d", 4.0), ("sc", 1.0)], &timber("GL24h"), "web_shear").limit.value / 1e6;
    assert!((web(480.0, 8.0) - 4.0 * 35.0 / 60.0).abs() < 1e-9 && (web(280.0, 8.0) - 4.0).abs() < 1e-9, "web buckling from 35 b_w on (9.9)");
    let wall = |b_i: f64| of("T-94", &[("f_f_rd", 600.0), ("b_i", b_i), ("h", 2600.0), ("s", 50.0), ("n_panels", 4.0), ("f_v_ed", 10e3)], &[("method", "A")], "racking");
    assert!(wall(600.0).status == CheckStatus::Fail && wall(600.0).explanation.en.contains("narrower than h/4") && wall(650.0).utilization <= 1.0, "a panel below h/4 does not count (9.2.4.2)");
}

/// 🧵️ The web of a three-part beam carries the shear of its bottom part as well (B.9): τ₂ from the equilibrium of everything below the neutral axis, with K_u = 2/3 K where that is worse.
#[test]
fn the_web_shear_of_a_three_part_beam_counts_the_bottom_part() {
    let (e, k, l, v) = (11_000.0, 3_000.0, 5_000.0, 16e3);
    let (flange, web) = ((5_000.0, 50.0, 5_000.0 * 2_500.0 / 12.0), (9_600.0, 160.0, 60.0 * 160.0_f64.powi(3) / 12.0));
    let case = [("a1", flange.0), ("h1", flange.1), ("i1", flange.2), ("e1", e), ("s1", 60.0), ("a2", web.0), ("h2", web.1), ("i2", web.2), ("e2", e), ("a3", flange.0), ("h3", flange.1), ("i3", flange.2), ("e3", e), ("s3", 60.0), ("k", k), ("l", l), ("m_d", 16e6), ("v_d", v), ("fv_d_2", 1.7)].iter().fold(Case::new("three", AnnexChoice::En), |case, (key, value)| case.with_n(key, *value));
    let arm = (flange.1 + web.1) / 2.0;
    let shear = |slip: f64| {
        let gamma = 1.0 / (1.0 + std::f64::consts::PI.powi(2) * e * flange.0 * 60.0 / (slip * l * l));
        let stiffness = e * (2.0 * flange.2 + web.2 + 2.0 * gamma * flange.0 * arm * arm);
        (gamma * e * flange.0 * arm + 0.5 * e * 60.0 * 80.0 * 80.0) * v / (stiffness * 60.0)
    };
    let hand = shear(k).max(shear(2.0 / 3.0 * k));
    let row = outcome_of("T-90", &case, "web_shear");
    assert!((row.computed.value / 1e6 - hand).abs() < 1e-9 && row.utilization > 0.89, "{} against {hand}", row.computed.value / 1e6);
}

/// 🔨️ The effective number of a row: predrilling changes nothing (Table 8.1), a load against the grain counts like one along it, a screw above 6 mm follows the bolts; nails in OSB have their own embedment strength (8.22).
#[test]
fn a_row_of_fasteners_never_counts_more_than_the_standard_gives() {
    assert!((n_ef_value("nail_predrilled", 10.0, 40.0, 4.0, 0.0) - 10.0_f64.powf(0.85)).abs() < 1e-12);
    let bolts = |angle: f64| n_ef_value("bolt", 6.0, 60.0, 12.0, angle);
    assert!((bolts(180.0) - bolts(0.0)).abs() < 1e-9 && (bolts(270.0) - 6.0).abs() < 1e-9 && (bolts(150.0) - bolts(30.0)).abs() < 1e-9);
    assert_eq!(n_ef_value("screw", 6.0, 112.0, 8.0, 0.0), n_ef_value("bolt", 6.0, 112.0, 8.0, 0.0));
    let osb = |kind: &str| embedment_fh(kind, "osb", 550.0, 3.0, 0.0, "softwood", 12.0);
    assert!((osb("nail") - 65.0 * 3.0_f64.powf(-0.7) * 12.0_f64.powf(0.1)).abs() < 1e-12 && osb("nail") < osb("bolt"));
    assert!((yield_moment("screw", 600.0, 8.0, 5.4) - 0.3 * 600.0 * 5.94_f64.powf(2.6)).abs() < 1e-6, "a threaded shank has 1.1 times the root diameter (8.7.1 (3))");
}

/// 🌈️ An apex over a straight underside has no curvature, a slow floor and bending without a lateral length give no pass, and k_p never lies below its value at pitch 0.
#[test]
fn a_straight_underside_has_no_curvature_and_missing_conditions_stay_open() {
    assert_eq!((apex_curvature(1_200.0, 0.0), apex_kr(0.0, 33.0)), (0.0, 1.0));
    assert!((apex_curvature(1_200.0, 15_000.0) - 1_200.0 / 15_600.0).abs() < 1e-12);
    for hr in (1..=200).map(|step| f64::from(step) / 100.0) {
        for pitch in (0..=20).map(|step| f64::from(step).to_radians()) {
            assert!(apex_kp(pitch, hr) <= 0.0 || apex_kp_design(pitch, hr) >= apex_kp(0.0, hr), "{pitch} {hr}");
        }
    }
    let floor = |ei_l: f64| outcome_of("T-65", &[("span_m", 6.0), ("width_m", 6.0), ("ei_l", ei_l), ("ei_b", 1e5), ("mass_kg_m2", 250.0), ("zeta", 0.01)].iter().fold(Case::new("floor", AnnexChoice::En), |case, (key, value)| case.with_n(key, *value)), "velocity").explanation.en.contains("at most 8 Hz");
    assert!(floor(2.6e6) && !floor(2.6e7));
    let beam = |h: f64, held: Option<f64>| {
        let case = [("b", 100.0), ("h", h), ("sc", 1.0), ("m_y", 1e6), ("m_z", 0.0)].iter().fold(Case::new("beam", AnnexChoice::En).with_s("class", "C24").with_s("duration", "medium").with_s("situation", "persistent"), |case, (key, value)| case.with_n(key, *value));
        outcome_of("T-14", &held.map_or(case.clone(), |held| case.with_n("restrained", held)), "bending_6_11").explanation.en.contains("lateral buckling")
    };
    assert_eq!((beam(300.0, None), beam(300.0, Some(0.0)), beam(300.0, Some(1.0)), beam(100.0, None)), (true, true, false, false));
}

/// 🏷️ The compound names of the fields and lists below `value`, such as `bearingLengthM`.
fn compound_names(value: &serde_json::Value, names: &mut BTreeSet<String>) {
    match value {
        serde_json::Value::Object(map) => map.iter().for_each(|(name, inner)| {
            if name.contains(char::is_uppercase) {
                names.insert(name.clone());
            }
            compound_names(inner, names);
        }),
        serde_json::Value::Array(rows) => rows.iter().for_each(|row| compound_names(row, names)),
        _ => {}
    }
}

/// ✏️ Every object below `value`, changed by `change`, the inner ones first.
fn each_object(value: &mut serde_json::Value, change: &dyn Fn(&mut serde_json::Map<String, serde_json::Value>)) {
    match value {
        serde_json::Value::Object(map) => {
            map.values_mut().for_each(|inner| each_object(inner, change));
            change(map);
        }
        serde_json::Value::Array(rows) => rows.iter_mut().for_each(|row| each_object(row, change)),
        _ => {}
    }
}

/// 🙈️ Titles, explanations, remedies and labels call a list, a field and an input of a design case as the editor does, in both languages, and show no document path and no id of the registry. Read are all check-outcome documents, the showcase and the demo, the last two also with links that point nowhere, with every row twice and with every decimal number 0 and -1, and every stored design case, complete and with each input missing. The symbol k_flux of EN 1995-1-2 6.2 is also the key of its input and stays.
#[test]
fn no_text_of_a_check_names_an_internal_field() {
    use serde_json::Value;
    let bases = [En1995Snapshot::full_showcase(), catalogue_demo_document()];
    let mut names: BTreeSet<String> = ["memberActions", "connectionActions", "caseNumbers", "caseTexts"].map(str::to_owned).into();
    bases.iter().for_each(|base| compound_names(&serde_json::to_value(base).expect("document"), &mut names));
    let coded = |key: &str| key != "k_flux" && key.contains('_') && key.split('_').any(|part| part.len() > 3);
    names.extend(case_inputs::VOCABULARY.iter().map(|row| row.key).filter(|key| coded(key)).map(str::to_owned));
    assert!(names.len() > 120, "{}", names.len());
    let internal = |text: &str| text.contains("[id=") || text.contains("ndp.") || text.split(|letter: char| !letter.is_alphanumeric() && letter != '_').any(|word| names.contains(word));
    assert!(internal("Width b, but bearingLengthM = 0") && internal("members[id=m].b") && internal("the load_case") && internal("row ndp.en1995.floor.damping") && !internal("a_fi = β_n t k_flux, λ_rel,y of “beam-B1”"));
    let changes: [&dyn Fn(&mut serde_json::Map<String, Value>); 4] = [
        &|row| row.iter_mut().filter(|(name, value)| name.ends_with("Id") && *name != "entryId" && value.is_string()).for_each(|(_, value)| *value = "gone".into()),
        &|row| row.values_mut().filter_map(Value::as_array_mut).filter(|rows| rows.iter().all(|row| row.get("id").is_some())).for_each(|rows| rows.extend(rows.clone())),
        &|row| row.values_mut().filter(|value| value.is_f64()).for_each(|value| *value = Value::from(0.0_f64)),
        &|row| row.values_mut().filter(|value| value.is_f64()).for_each(|value| *value = Value::from(-1.0_f64)),
    ];
    let mut documents: Vec<En1995Snapshot> = std::fs::read_dir(family_any_dir().join("🧪️tests/🧫️fixtures/🚦️check-outcome")).expect("fixtures").filter_map(|entry| entry.expect("entry").file_name().into_string().ok()).filter(|name| !name.starts_with('.')).map(|name| effect_document(&name)).collect();
    assert!(documents.len() > 40, "{}", documents.len());
    for base in &bases {
        for change in changes {
            let mut tree = serde_json::to_value(base).expect("document");
            each_object(&mut tree, change);
            documents.push(serde_json::from_value(tree).expect("the changed document decodes"));
        }
    }
    documents.extend(bases);
    let mut found = BTreeSet::new();
    let mut read = |checks: &[semio_s_plugin_norm_compliance::CheckResult]| {
        for check in checks {
            let copies = [&check.title, &check.explanation, &check.subject.label].into_iter().chain(check.remedies.iter().flat_map(|remedy| [&remedy.action, &remedy.target.label]));
            found.extend(copies.flat_map(|copy| [&copy.en, &copy.de]).filter(|text| internal(text)).map(|text| format!("{}: {text}", check.id)));
        }
    };
    documents.iter().for_each(|document| read(&report_of(document).checks));
    for (entry, case) in complete_cases() {
        read(&evaluate_case(&entry, &case));
        for key in case.num.keys().chain(case.text.keys()) {
            let mut less = case.clone();
            less.num.remove(key);
            less.text.remove(key);
            read(&evaluate_case(&entry, &less));
        }
    }
    assert!(found.is_empty(), "{} texts:\n{}", found.len(), found.iter().take(60).cloned().collect::<Vec<_>>().join("\n"));
}
