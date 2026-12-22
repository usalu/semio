//! 🔢️ Numeric worked examples + Wave D DoD tests for DIN 4108.

use semio_framework_test_fixtures::fixture_path;
use semio_s_plugin_norm_compliance::CheckStatus;
use semio_s_artifact_norm_din4108_editor::field_meta::din4108_field_meta;
use semio_s_artifact_norm_din4108_inferences::evaluate;
use semio_s_artifact_norm_din4108_io::text::snapshot::encode_din4108_dsl;
use semio_s_artifact_norm_din4108_checks::{layer_resistance, part_2, part_3, part_4, part_6, part_7, total_resistance, u_value, F_RSI_MINIMUM, R_SE, R_SI_WALL};
use semio_s_artifact_norm_din4108_model::{Din4108Snapshot, EnvelopeElement, LayerDocument, LayerSegment};
use semio_framework_value::FromValue;
use semio_framework_value::ToValue;
use std::path::PathBuf;

fn family_any_dir() -> PathBuf {
    fixture_path!("../../🏅️standards/🔖️1/🪆️subsets/✳️any")
}

fn ticket_generated() -> PathBuf {
    std::env::temp_dir().join("semio-norm-din4108-oracle")
}

#[semio_framework_async_macros::async_test]
async fn iso6946_u_for_etics_wall_matches_hand_calc() {
    let layers = [
        LayerDocument { id: "a".into(), material_id: "brick".into(), thickness_m: 0.24, lambda: 0.81, mu: 10.0, density: 1800.0, application_type: String::new(), compressive_class: String::new(), water_class: String::new(), tensile_class: String::new(), acoustic_class: String::new(), segments: vec![] },
        LayerDocument { id: "b".into(), material_id: "eps".into(), thickness_m: 0.14, lambda: 0.035, mu: 40.0, density: 20.0, application_type: String::new(), compressive_class: String::new(), water_class: String::new(), tensile_class: String::new(), acoustic_class: String::new(), segments: vec![] },
    ];
    let r = total_resistance(&layers, R_SI_WALL, R_SE);
    let u = u_value(r);
    assert!((r - 4.466296).abs() < 1e-4, "r={r}");
    assert!((u - 0.2239).abs() < 1e-3, "u={u}");
    let _ = layer_resistance(&layers[0]);
}

#[semio_framework_async_macros::async_test]
async fn table3_r_min_and_f_rsi_for_wall() {
    let snap = Din4108Snapshot::compliant_etics_dwelling();
    let wall = snap.elements.iter().find(|e| e.id == "wall-north").unwrap();
    let check = part_2::check_minimum_r(wall, &snap.usage, snap.t_int_c);
    assert_eq!(check.status, CheckStatus::Pass);
    let frsi = part_2::check_f_rsi(wall, snap.t_int_c, snap.rh_int);
    assert!(frsi.computed.value >= F_RSI_MINIMUM - 1e-9);
    assert_eq!(frsi.status, CheckStatus::Pass);
}

#[semio_framework_async_macros::async_test]
async fn thin_insulation_fails_table3_and_frsi() {
    let snap = Din4108Snapshot::failing_thin_insulation();
    let wall = snap.elements.iter().find(|e| e.id == "wall-north").unwrap();
    let check = part_2::check_minimum_r(wall, &snap.usage, snap.t_int_c);
    assert_eq!(check.status, CheckStatus::Fail);
    assert!(!check.remedies.is_empty());
    assert!(check.remedies[0].applicable);
    let frsi = part_2::check_f_rsi(wall, snap.t_int_c, snap.rh_int);
    assert_eq!(
        frsi.status,
        CheckStatus::Fail,
        "failing example must fail f_Rsi, got {:?} f={}",
        frsi.status,
        frsi.computed.value
    );
}

#[semio_framework_async_macros::async_test]
async fn summer_heat_s_vorh_includes_orientation_and_inclination() {
    let snap = Din4108Snapshot::compliant_etics_dwelling();
    let zone = &snap.zones[0];
    let s = part_2::s_vorhanden(zone);
    assert!((s - 0.04075).abs() < 1e-6, "s={s}");
    let table = part_2::s_x_climate_construction_night('B', "heavy", "moderate");
    assert!((table - 0.10).abs() < 1e-12);
    let s_zul = part_2::s_zul_full('B', "heavy", "moderate", false, false);
    assert!((s_zul - table).abs() < 1e-12);
    let with_extras = part_2::s_zul_full('B', "heavy", "moderate", true, true);
    assert!((with_extras - (table + 0.03 + 0.04)).abs() < 1e-12);
    let check = part_2::check_summer_heat(zone, semio_s_plugin_norm_compliance::ClimateZoneDe::Zone2, &snap.elements, &snap.usage);
    assert_eq!(check.status, CheckStatus::Pass);
}

#[semio_framework_async_macros::async_test]
async fn airtightness_n50_limits() {
    assert!((part_7::n50_limit(true) - 1.5).abs() < 1e-12);
    assert!((part_7::n50_limit(false) - 3.0).abs() < 1e-12);
    assert_eq!(part_7::check_airtightness(4.5, false).status, CheckStatus::Fail);
    assert_eq!(part_7::check_airtightness(1.5, true).status, CheckStatus::Pass);
}

#[semio_framework_async_macros::async_test]
async fn magnus_saturation_pressure_at_20c() {
    let p = part_3::saturation_vapor_pressure_pa(20.0);
    assert!((p - 2338.0).abs() < 30.0, "p={p}");
}

#[semio_framework_async_macros::async_test]
async fn table3_light_construction_and_frame_kinds() {
    let light_wall = part_2::table3_r_min("wall", "exterior", "residential", 20.0, 80.0);
    let heavy_wall = part_2::table3_r_min("wall", "exterior", "residential", 20.0, 450.0);
    assert!((light_wall - 1.75).abs() < 1e-12, "light={light_wall}");
    assert!((heavy_wall - 1.2).abs() < 1e-12, "heavy={heavy_wall}");
    let low_temp = part_2::table3_r_min("wall", "exterior", "nonResidential", 15.0, 450.0);
    assert!((low_temp - 0.55).abs() < 1e-12, "low_temp={low_temp}");
    assert!((part_2::table3_r_min("frameOpaque", "exterior", "residential", 20.0, 450.0) - 1.0).abs() < 1e-12);
    assert!((part_2::table3_r_min("frameOpaque", "exterior", "residential", 20.0, 80.0) - 1.4).abs() < 1e-12);
    assert!((part_2::table3_r_min("rollerShutterBox", "exterior", "residential", 20.0, 450.0) - 1.0).abs() < 1e-12);
    let layers = vec![
        LayerDocument { id: "wood".into(), material_id: "softwood".into(), thickness_m: 0.12, lambda: 0.13, mu: 50.0, density: 500.0, application_type: String::new(), compressive_class: String::new(), water_class: String::new(), tensile_class: String::new(), acoustic_class: String::new(), segments: vec![] },
        LayerDocument { id: "wool".into(), material_id: "mineral_wool".into(), thickness_m: 0.01, lambda: 0.035, mu: 1.0, density: 30.0, application_type: String::new(), compressive_class: String::new(), water_class: String::new(), tensile_class: String::new(), acoustic_class: String::new(), segments: vec![] },
    ];
    let mass = part_2::surface_mass_kg_m2(&layers);
    assert!((mass - (0.12 * 500.0 + 0.01 * 30.0)).abs() < 1e-9);
    assert!(mass <= 100.0);
    let mut el = EnvelopeElement {
        id: "light-wall".into(),
        kind: "wall".into(),
        zone_id: "z".into(),
        orientation_deg: 0.0,
        inclination_deg: 90.0,
        adjacent: "exterior".into(),
        area_m2: 10.0,
        delta_u_g: 0.0,
        delta_u_f: 0.0,
        delta_u_r: 0.0,
        layers,
    };
    assert_eq!(part_2::check_minimum_r(&el, "residential", 20.0).status, CheckStatus::Fail);
    el.layers[1].thickness_m = 0.08;
    let pass = part_2::check_minimum_r(&el, "residential", 20.0);
    assert_eq!(pass.status, CheckStatus::Pass, "util={}", pass.utilization);
}

#[semio_framework_async_macros::async_test]
async fn iso6946_67_timber_stud_upper_lower_bound_matches_hand_calc() {
    use semio_s_artifact_norm_din4108_checks::{total_resistance, total_resistance_lower, total_resistance_upper, u_value, R_SE, R_SI_WALL};
    let layers = [
        LayerDocument { id: "plaster".into(), material_id: "gypsum".into(), thickness_m: 0.015, lambda: 0.70, mu: 10.0, density: 1400.0, application_type: String::new(), compressive_class: String::new(), water_class: String::new(), tensile_class: String::new(), acoustic_class: String::new(), segments: vec![] },
        LayerDocument {
            id: "stud-bay".into(),
            material_id: "mineral_wool".into(),
            thickness_m: 0.16,
            lambda: 0.035,
            mu: 1.3,
            density: 30.0,
            application_type: String::new(), compressive_class: String::new(), water_class: String::new(), tensile_class: String::new(), acoustic_class: String::new(), segments: vec![
                LayerSegment { id: "bay".into(), material_id: "mineral_wool".into(), fraction: 0.85, lambda: 0.035, mu: 1.3, density: 30.0 },
                LayerSegment { id: "stud".into(), material_id: "softwood".into(), fraction: 0.15, lambda: 0.13, mu: 50.0, density: 500.0 },
            ],
        },
        LayerDocument { id: "osb".into(), material_id: "osb".into(), thickness_m: 0.015, lambda: 0.13, mu: 50.0, density: 650.0, application_type: String::new(), compressive_class: String::new(), water_class: String::new(), tensile_class: String::new(), acoustic_class: String::new(), segments: vec![] },
    ];
    let r_u = total_resistance_upper(&layers, R_SI_WALL, R_SE);
    let r_l = total_resistance_lower(&layers, R_SI_WALL, R_SE);
    let r = total_resistance(&layers, R_SI_WALL, R_SE);
    let u = u_value(r);
    assert!((r - 0.5 * (r_u + r_l)).abs() < 1e-12);
    assert!((r - 3.617367771).abs() < 1e-6, "r={r} upper={r_u} lower={r_l}");
    assert!((u - 0.276444).abs() < 1e-4, "u={u}");
    let snap = Din4108Snapshot::compliant_etics_dwelling().with_timber_frame_wall();
    let timber = snap.elements.iter().find(|e| e.id == "wall-timber-east").expect("timber wall");
    let check = part_6::check_u_value(timber, &snap.usage, snap.t_int_c);
    assert_eq!(check.clause.section.as_str(), "6.7");
    assert_eq!(check.status, CheckStatus::Pass);
}

#[semio_framework_async_macros::async_test]
async fn committed_demo_and_failing_assets_match_regenerated_dsl() {
    let demo_path = family_any_dir().join("🖼️assets/🎬️demo/🗣️.dsl.semio");
    let fail_path = family_any_dir().join("🖼️assets/🎬️failing-thin-insulation/🗣️.dsl.semio");
    let demo_committed = std::fs::read_to_string(&demo_path).expect("demo dsl");
    let fail_committed = std::fs::read_to_string(&fail_path).expect("failing dsl");
    let demo_regen = encode_din4108_dsl(&Din4108Snapshot::compliant_etics_dwelling());
    let fail_regen = encode_din4108_dsl(&Din4108Snapshot::failing_thin_insulation());
    assert_eq!(demo_committed, demo_regen, "demo DSL drifted from compliant_etics_dwelling()");
    assert_eq!(fail_committed, fail_regen, "failing DSL drifted from failing_thin_insulation()");
}

fn collect_leaf_paths(value: &semio_framework_value::DslValue, prefix: &str, out: &mut Vec<String>) {
    match value {
        semio_framework_value::DslValue::Object(fields) => {
            for (key, child) in fields {
                let next = if prefix.is_empty() { key.clone() } else { format!("{prefix}.{key}") };
                match child {
                    semio_framework_value::DslValue::Object(_) | semio_framework_value::DslValue::Array(_) => collect_leaf_paths(child, &next, out),
                    _ => out.push(next),
                }
            }
        }
        semio_framework_value::DslValue::Array(items) => {
            if items.is_empty() {
                out.push(format!("{prefix}[]"));
                return;
            }
            for (i, item) in items.iter().enumerate() {
                let selector = match item {
                    semio_framework_value::DslValue::Object(fields) => fields
                        .iter()
                        .find(|(k, _)| k == "id")
                        .and_then(|(_, v)| match v {
                            semio_framework_value::DslValue::String(s) => Some(format!("[id={s}]")),
                            _ => None,
                        })
                        .unwrap_or_else(|| format!("[{i}]")),
                    _ => format!("[{i}]"),
                };
                let next = format!("{prefix}{selector}");
                match item {
                    semio_framework_value::DslValue::Object(_) | semio_framework_value::DslValue::Array(_) => collect_leaf_paths(item, &next, out),
                    _ => out.push(next),
                }
            }
        }
        _ => out.push(prefix.to_string()),
    }
}

fn meta_path_for_leaf(path: &str) -> String {
    let mut out = String::new();
    let mut chars = path.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '[' {
            out.push_str("[]");
            while let Some(x) = chars.next() {
                if x == ']' {
                    break;
                }
            }
        } else {
            out.push(c);
        }
    }
    out
}

#[semio_framework_async_macros::async_test]
async fn field_meta_covers_every_editable_leaf_on_default_snapshot() {
    let doc = Din4108Snapshot::default();
    let root = semio_framework_value::ToValue::to_value(&doc);
    let mut paths = Vec::new();
    collect_leaf_paths(&root, "", &mut paths);
    assert!(!paths.is_empty());
    for path in &paths {
        let wild = meta_path_for_leaf(path);
        let meta = din4108_field_meta(&wild)
            .or_else(|| din4108_field_meta(path))
            .unwrap_or_else(|| panic!("missing field meta for editable leaf '{path}' (wild='{wild}')"));
        assert!(!meta.label.en.trim().is_empty(), "{path} missing label_en");
        assert!(!meta.label.de.trim().is_empty(), "{path} missing label_de");
        let leaf = path.rsplit(['.', '[']).next().unwrap_or(path).trim_end_matches(']');
        let needs_unit = matches!(
            leaf,
            "tIntC"
                | "rhInt"
                | "airtightnessN50"
                | "floorAreaM2"
                | "inclinationDeg"
                | "areaM2"
                | "gValue"
                | "shadingFc"
                | "orientationDeg"
                | "deltaUG"
                | "deltaUF"
                | "deltaUR"
                | "thicknessM"
                | "lambda"
                | "mu"
                | "density"
                | "fraction"
                | "psi"
                | "lengthM"
        );
        if needs_unit {
            assert!(meta.unit().is_some(), "{path} requires SI unit");
        }
        if let Some(choices) = meta.choices() {
            for choice in choices.iter() {
                assert!(!choice.label_en.is_empty() && !choice.label_de.is_empty(), "{path} choice missing labels");
                assert!(
                    choice.label_en != choice.value || choice.value.len() <= 2,
                    "{path} choice label_en must not be bare wire token '{}'",
                    choice.value
                );
            }
        }
    }
}

#[semio_framework_async_macros::async_test]
async fn every_emitted_subject_path_resolves_on_default_and_failing() {
    for (label, doc) in [("default", Din4108Snapshot::default()), ("failing", Din4108Snapshot::failing_thin_insulation())] {
        let report = evaluate(&doc);
        let root = semio_framework_value::ToValue::to_value(&doc);
        let mut seen = 0usize;
        for check in &report.checks {
            for path in std::iter::once(check.subject.path.as_str()).chain(check.remedies.iter().map(|r| r.target.path.as_str())) {
                if path.is_empty() {
                    continue;
                }
                semio_s_plugin_norm_app_surface::parse_path(path).unwrap_or_else(|e| panic!("{label} parse '{path}': {e}"));
                semio_s_plugin_norm_app_surface::get_value_at_path(&root, path).unwrap_or_else(|e| panic!("{label} resolve '{path}': {e}"));
                seen += 1;
                if path.contains('[') && !path.contains("[]") {
                    assert!(path.contains("[id="), "{label} entity path must use [id=…]: {path}");
                }
            }
        }
        assert!(seen > 0, "{label}: expected subject/remedy paths");
    }
}

fn apply_numeric_remedy(snap: &mut Din4108Snapshot, path: &str, value: f64) {
    let mut root = semio_framework_value::ToValue::to_value(&*snap);
    semio_s_plugin_norm_app_surface::set_value_at_path(&mut root, path, semio_framework_value::DslValue::float(value)).unwrap_or_else(|e| panic!("set {path}: {e}"));
    *snap = semio_framework_value::FromValue::from_value(root).unwrap_or_else(|e| panic!("from_value: {e:?}"));
}

#[semio_framework_async_macros::async_test]
async fn remedy_law_insulation_thickness_fixes_min_r() {
    let mut snap = Din4108Snapshot::failing_thin_insulation();
    let report = evaluate(&snap);
    let fail = report.failing().find(|c| c.id.contains("table3") && c.id.contains("wall-north")).expect("wall table3 fail");
    let remedy = fail.remedies.iter().find(|r| r.applicable && r.target.path.contains("thicknessM")).expect("thickness remedy");
    assert!(remedy.target.path.contains("[id="), "path={}", remedy.target.path);
    apply_numeric_remedy(&mut snap, &remedy.target.path, remedy.required.value.max(remedy.current.value));
    let after = evaluate(&snap);
    let again = after.checks.iter().find(|c| c.id == fail.id).unwrap();
    assert_ne!(again.status, CheckStatus::Fail, "after remedy util={}", again.utilization);
}

#[semio_framework_async_macros::async_test]
async fn remedy_law_airtightness_n50_fixes_n50() {
    let mut snap = Din4108Snapshot::failing_thin_insulation();
    let report = evaluate(&snap);
    let fail = report.failing().find(|c| c.id == "din4108-7.n50").expect("n50 fail");
    let remedy = fail.remedies.iter().find(|r| r.applicable).expect("n50 remedy");
    assert_eq!(remedy.target.path, "airtightnessN50");
    apply_numeric_remedy(&mut snap, &remedy.target.path, remedy.required.value);
    let after = evaluate(&snap);
    let again = after.checks.iter().find(|c| c.id == fail.id).unwrap();
    assert_eq!(again.status, CheckStatus::Pass, "n50 remedy must flip to Pass");
}

#[semio_framework_async_macros::async_test]
async fn remedy_law_shading_fc_fixes_summer() {
    let mut snap = Din4108Snapshot::failing_thin_insulation();
    let report = evaluate(&snap);
    let fail = report.failing().find(|c| c.id.contains("summer") && c.id.contains("zone-living")).expect("summer fail");
    let mut root = semio_framework_value::ToValue::to_value(&snap);
    for (index, remedy) in fail.remedies.iter().enumerate() {
        if !remedy.applicable {
            continue;
        }
        let path = &remedy.target.path;
        if !(path.contains("shadingFc") || path.contains("areaM2") || path.contains("floorAreaM2") || path.contains("gValue")) {
            continue;
        }
        semio_s_plugin_norm_app_surface::apply_remedy_edit(&report, &fail.id, index, 0, &mut root)
            .unwrap_or_else(|e| panic!("apply summer remedy[{index}] {path}: {e:?}"));
    }
    snap = semio_framework_value::FromValue::from_value(root).unwrap_or_else(|e| panic!("from_value: {e:?}"));
    let after = evaluate(&snap);
    let again = after.checks.iter().find(|c| c.id == fail.id).unwrap();
    assert_ne!(again.status, CheckStatus::Fail, "summer remedies must clear Fail, got {:?} util={}", again.status, again.utilization);
}

#[semio_framework_async_macros::async_test]
async fn python_oracle_matches_rust_u_s_r_frsi_glaser_within_half_percent() {
    let tmp = ticket_generated();
    let _ = std::fs::create_dir_all(&tmp);
    let oracle = family_any_dir().join("🔮️oracles/⚖️compliance/🐍️.py");
    for (name, doc) in [("default", Din4108Snapshot::default()), ("failing", Din4108Snapshot::failing_thin_insulation())] {
        let report = evaluate(&doc);
        let inferred = <semio_s_plugin_norm_compliance::NormReport<semio_s_artifact_norm_din4108_editor::Din4108Family> as semio_s_plugin_norm_compliance::__kernel::Inference<Din4108Snapshot>>::infer(&doc).expect("report inference");
        assert_eq!(inferred.report, semio_s_plugin_norm_compliance::incremental_evaluation::owned::<semio_s_artifact_norm_din4108_editor::Din4108Family>(&doc, report.clone()), "{name}: the report inference is the report the editor files");
        let snap_path = tmp.join(format!("{name}.snap.json"));
        let report_path = tmp.join(format!("{name}.report.json"));
        std::fs::write(&snap_path, serde_json::to_string_pretty(&doc).expect("snap")).unwrap();
        std::fs::write(&report_path, serde_json::to_string_pretty(&report).expect("report")).unwrap();
        let output = semio_s_plugin_norm_compliance::python_oracle::command()
            .arg(&oracle)
            .arg("--report")
            .arg(&snap_path)
            .stdin(std::fs::File::open(&report_path).unwrap())
            .output()
            .unwrap_or_else(|e| panic!("oracle spawn: {e}"));
        assert!(
            output.status.success(),
            "{name} oracle failed: {}",
            format!("{}{}", String::from_utf8_lossy(&output.stderr), String::from_utf8_lossy(&output.stdout))
        );
        let body: serde_json::Value = serde_json::from_slice(&output.stdout).expect("oracle json");
        assert_eq!(body["ok"], true, "{name} oracle body={body}");
    }
}

#[semio_framework_async_macros::async_test]
async fn jsonschema_validates_default_and_failing_snapshots() {
    let schema = family_any_dir().join("🧬️schema/📸️snapshot/🔣️.json");
    assert!(schema.exists(), "{}", schema.display());
    let tmp = ticket_generated();
    let _ = std::fs::create_dir_all(&tmp);
    let validate = family_any_dir().join("🔮️oracles/🧬️snapshot-schema/🐍️.py");
    for (name, doc) in [("default", Din4108Snapshot::default()), ("failing", Din4108Snapshot::failing_thin_insulation())] {
        let snap = tmp.join(format!("{name}.schema.snap.json"));
        let json = serde_json::to_string_pretty(&doc).unwrap();
        std::fs::write(&snap, &json).unwrap();
        let output = semio_s_plugin_norm_compliance::python_oracle::command().arg(&validate).arg(&schema).arg(&snap).output().expect("jsonschema spawn");
        assert!(
            output.status.success(),
            "{name} jsonschema: {}",
            format!("{}{}", String::from_utf8_lossy(&output.stderr), String::from_utf8_lossy(&output.stdout))
        );
        let body: serde_json::Value = serde_json::from_str(&json).unwrap();
        assert_eq!(body["usage"], if name == "default" { "residential" } else { "residential" });
        assert!(body["elements"].as_array().unwrap().iter().any(|e| e["id"] == "wall-north"));
        if name == "failing" {
            assert!((body["airtightnessN50"].as_f64().unwrap() - 4.5).abs() < 1e-9);
        } else {
            assert!((body["airtightnessN50"].as_f64().unwrap() - 1.5).abs() < 1e-9);
        }
    }
}

fn check_signature(report: &semio_s_plugin_norm_compliance::CheckReport) -> Vec<(String, String, u64, u64, u64)> {
    let mut rows: Vec<(String, String, u64, u64, u64)> = report
        .checks
        .iter()
        .map(|c| {
            (
                c.id.clone(),
                format!("{:?}", c.status),
                c.computed.value.to_bits(),
                c.limit.value.to_bits(),
                c.utilization.to_bits(),
            )
        })
        .collect();
    rows.sort_by(|a, b| a.0.cmp(&b.0));
    rows
}

/// 🌫️ A layer's vapour resistance moves a check only once the stack condenses: this snapshot opens the first layer of every element and seals the last.
fn vapour_stressed(snap: &Din4108Snapshot) -> Din4108Snapshot {
    let mut stressed = snap.clone();
    for element in stressed.elements.iter_mut() {
        if let Some(first) = element.layers.first_mut() {
            first.mu = 1.0;
        }
        if let Some(last) = element.layers.last_mut() {
            last.mu = 1.0e5;
        }
    }
    stressed
}

fn is_layer_mu_leaf(path: &str) -> bool {
    path.contains(".layers[") && path.ends_with(".mu") && !path.contains(".segments[")
}

/// 🧭️ The azimuth of an opaque element places it in the 3D scene only; DIN 4108-2 reads it for transparent elements (solar entry).
fn is_opaque_orientation_leaf(snap: &Din4108Snapshot, path: &str) -> bool {
    let Some(id) = path.strip_prefix("elements[id=").and_then(|rest| rest.split_once("].orientationDeg")).map(|(id, _)| id) else {
        return false;
    };
    snap.elements.iter().find(|element| element.id == id).is_some_and(|element| element.kind != "window" && element.kind != "door")
}

fn is_exempt_entity_id_leaf(path: &str) -> bool {
    let leaf = path.rsplit('.').next().unwrap_or(path);
    leaf == "id" || leaf.starts_with("id]")
}

fn perturb_json_leaf(value: &mut serde_json::Value, path: &str) -> bool {
    let wild = meta_path_for_leaf(path);
    let meta = din4108_field_meta(&wild).or_else(|| din4108_field_meta(path));
    let segs: Vec<&str> = path.split('.').collect();
    fn navigate<'a>(v: &'a mut serde_json::Value, segs: &[&str]) -> Option<&'a mut serde_json::Value> {
        if segs.is_empty() {
            return Some(v);
        }
        let head = segs[0];
        if let Some(bracket) = head.find('[') {
            let key = &head[..bracket];
            let inside = head[bracket + 1..].trim_end_matches(']');
            let arr = v.get_mut(key)?.as_array_mut()?;
            let child = if let Some(id) = inside.strip_prefix("id=") {
                arr.iter_mut().find(|x| x.get("id").and_then(|y| y.as_str()) == Some(id))?
            } else {
                let idx: usize = inside.parse().ok()?;
                arr.get_mut(idx)?
            };
            navigate(child, &segs[1..])
        } else {
            navigate(v.get_mut(head)?, &segs[1..])
        }
    }
    let Some(target) = navigate(value, &segs) else {
        return false;
    };
    match target {
        serde_json::Value::Bool(b) => {
            *b = !*b;
            true
        }
        serde_json::Value::Number(n) => {
            let x = n.as_f64().unwrap_or(0.0);
            *target = serde_json::json!(if (x - 0.0).abs() < f64::EPSILON { 1.0 } else { x * 1.10 });
            true
        }
        serde_json::Value::String(s) => {
            if let Some(m) = meta {
                if let Some(choices) = m.choices() {
                    if let Some(alt) = choices.iter().map(|c| c.value).find(|v| *v != s.as_str()) {
                        *s = alt.to_string();
                        return true;
                    }
                }
            }
            s.push_str("-x");
            true
        }
        _ => false,
    }
}

#[semio_framework_async_macros::async_test]
async fn every_editable_leaf_perturbation_changes_some_check_on_default_snapshot() {
    for (label, snap) in [
        ("default", Din4108Snapshot::compliant_etics_dwelling()),
        ("timber", Din4108Snapshot::compliant_etics_dwelling().with_timber_frame_wall()),
    ] {
        let baseline_sig = check_signature(&evaluate(&snap));
        let stressed = vapour_stressed(&snap);
        let stressed_sig = check_signature(&evaluate(&stressed));
        let root = semio_framework_value::ToValue::to_value(&snap);
        let mut paths = Vec::new();
        collect_leaf_paths(&root, "", &mut paths);
        let mut failures = Vec::new();
        for path in &paths {
            if is_exempt_entity_id_leaf(path) || is_opaque_orientation_leaf(&snap, path) {
                continue;
            }
            let (base, base_sig) = if is_layer_mu_leaf(path) { (&stressed, &stressed_sig) } else { (&snap, &baseline_sig) };
            let wild = meta_path_for_leaf(path);
            if din4108_field_meta(&wild).is_none() && din4108_field_meta(path).is_none() {
                continue;
            }
            let mut json = serde_json::to_value(base).expect("json");
            if !perturb_json_leaf(&mut json, path) {
                continue;
            }
            let Ok(clone) = serde_json::from_value::<Din4108Snapshot>(json) else {
                continue;
            };
            let report = evaluate(&clone);
            if check_signature(&report) == *base_sig {
                failures.push(path.clone());
            }
        }
        assert!(
            failures.is_empty(),
            "{label}: editable leaves with no check status/computed change after perturbation: {failures:?}"
        );
    }
}

#[semio_framework_async_macros::async_test]
async fn flipping_bb2_type_on_default_bridge_changes_report() {
    let base = Din4108Snapshot::compliant_etics_dwelling();
    let before = evaluate(&base);
    let mut flipped = base.clone();
    flipped.thermal_bridges[0].bb2_type = "detailed".into();
    flipped.thermal_bridges[0].psi = 0.25;
    let after = evaluate(&flipped);
    assert_ne!(check_signature(&before), check_signature(&after));
}

#[semio_framework_async_macros::async_test]
async fn timber_segment_lambda_and_density_affect_checks() {
    let base = Din4108Snapshot::compliant_etics_dwelling().with_timber_frame_wall();
    let before = evaluate(&base);
    let mut lam = base.clone();
    let seg = lam
        .elements
        .iter_mut()
        .flat_map(|e| e.layers.iter_mut())
        .flat_map(|l| l.segments.iter_mut())
        .next()
        .expect("timber wall must have segments");
    seg.lambda *= 3.0;
    seg.density *= 0.5;
    seg.mu *= 2.0;
    let after = evaluate(&lam);
    assert_ne!(check_signature(&before), check_signature(&after));
}

#[semio_framework_async_macros::async_test]
async fn din4108_10_wrong_application_fails_and_remedy_passes() {
    let mut snap = Din4108Snapshot::compliant_etics_dwelling();
    let wall = snap.elements.iter_mut().find(|e| e.id == "wall-north").unwrap();
    let eps = wall.layers.iter_mut().find(|l| l.id == "eps").unwrap();
    eps.application_type = "DAD".into();
    let report = evaluate(&snap);
    let fail = report
        .checks
        .iter()
        .find(|c| c.id.contains("din4108-10.app.wall-north.eps") && c.status == CheckStatus::Fail)
        .unwrap_or_else(|| {
            let ids: Vec<_> = report.checks.iter().map(|c| format!("{}:{:?}", c.id, c.status)).collect();
            panic!("expected DIN 4108-10 fail; checks={ids:?}");
        });
    let remedy = fail
        .remedies
        .iter()
        .find(|r| r.options.iter().any(|o| matches!(o.as_str(), "WAP" | "WAB" | "WAA" | "WH")))
        .expect("one_of application-type remedy");
    let choice = remedy.options.iter().find(|o| *o == "WAP").cloned().unwrap_or_else(|| remedy.options[0].clone());
    let wall = snap.elements.iter_mut().find(|e| e.id == "wall-north").unwrap();
    let eps = wall.layers.iter_mut().find(|l| l.id == "eps").unwrap();
    eps.application_type = choice;
    let fixed = evaluate(&snap);
    assert!(
        fixed.checks.iter().all(|c| !(c.id.contains("din4108-10.app.wall-north.eps") && c.status == CheckStatus::Fail)),
        "remedy application type should clear the 4108-10 fail"
    );
}

#[semio_framework_async_macros::async_test]
async fn oracle_manifest_fixture_coverage_counts_every_catalog_scenario() {
    let text = std::fs::read_to_string(family_any_dir().join("🔮️oracles/🔣️.json")).expect("oracle manifest");
    let v: serde_json::Value = serde_json::from_str(&text).expect("json");
    let vectors = v["oracles"]
        .as_array()
        .unwrap()
        .iter()
        .find(|o| o["id"] == "din4108-1-python-independent")
        .and_then(|o| o["nativeSecondImplementation"]["fixtureCoverage"]["vectors"].as_u64())
        .expect("vectors");
    let catalog = v["mutationCatalogs"][0]["vectors"].as_array().expect("catalog vectors");
    let scenarios: usize = catalog.iter().map(|vector| vector["scenarios"].as_array().map_or(0, Vec::len)).sum();
    let kinds: Vec<&str> = catalog.iter().filter_map(|vector| vector["mutationId"].as_str()).collect();
    assert_eq!(vectors as usize, scenarios, "oracle fixtureCoverage.vectors must count every committed catalog scenario");
    assert_eq!(kinds, semio_s_artifact_norm_din4108_mutations::KINDS, "the catalog must hold one vector per Din4108Mutation kind, in declaration order");
}

#[semio_framework_async_macros::async_test]
async fn din4108_10_property_classes_affect_status_or_utilization() {
    let base = Din4108Snapshot::compliant_etics_dwelling();
    let before = evaluate(&base);
    let eps_path = |field: &str| {
        let mut s = base.clone();
        let layer = s.elements.iter_mut().flat_map(|e| e.layers.iter_mut()).find(|l| l.id == "eps").expect("eps");
        match field {
            "water" => layer.water_class = "wk".into(),
            "tensile" => layer.tensile_class = "tk".into(),
            "acoustic" => layer.acoustic_class = "sh".into(),
            _ => panic!("unknown"),
        }
        s
    };
    for field in ["water", "tensile", "acoustic"] {
        let after = evaluate(&eps_path(field));
        assert_ne!(
            check_signature(&before),
            check_signature(&after),
            "{field} class perturbation must change status/computed/limit/utilization"
        );
    }
}

#[semio_framework_async_macros::async_test]
async fn dangling_material_id_fails_referential_integrity() {
    let mut snap = Din4108Snapshot::compliant_etics_dwelling();
    snap.elements[0].layers[2].material_id = "not-in-catalogue".into();
    let report = evaluate(&snap);
    assert!(
        report.checks.iter().any(|c| c.id.contains("integrity") && c.id.contains("materialId") && c.status == semio_s_plugin_norm_compliance::CheckStatus::Fail),
        "expected materialId integrity Fail, got {:?}",
        report.checks.iter().map(|c| (&c.id, &c.status)).collect::<Vec<_>>()
    );
}

#[semio_framework_async_macros::async_test]
async fn dangling_zone_id_fails_referential_integrity() {
    let mut snap = Din4108Snapshot::compliant_etics_dwelling();
    snap.elements[0].zone_id = "zone-missing".into();
    let report = evaluate(&snap);
    assert!(
        report.checks.iter().any(|c| c.id.contains("integrity") && c.id.contains("zoneId") && c.status == semio_s_plugin_norm_compliance::CheckStatus::Fail),
        "expected zoneId integrity Fail"
    );
}

#[semio_framework_async_macros::async_test]
async fn duplicate_element_id_fails_integrity() {
    let mut snap = Din4108Snapshot::compliant_etics_dwelling();
    let dup = snap.elements[0].clone();
    snap.elements.push(dup);
    let report = evaluate(&snap);
    assert!(
        report.checks.iter().any(|c| c.id.contains("integrity.duplicate.elements") && c.status == semio_s_plugin_norm_compliance::CheckStatus::Fail),
        "expected duplicate elements Fail"
    );
}

#[semio_framework_async_macros::async_test]
async fn moving_opaque_zone_id_changes_zone_transmission_loss() {
    let base = Din4108Snapshot::compliant_etics_dwelling();
    assert!(base.zones.len() >= 2, "need ≥2 zones");
    let before = evaluate(&base);
    let mut moved = base.clone();
    let other = moved.zones[1].id.clone();
    moved.elements[0].zone_id = other;
    let after = evaluate(&moved);
    let ht_before: Vec<_> = before.checks.iter().filter(|c| c.id.starts_with("din4108-2.zone-ht.")).map(|c| (c.id.clone(), c.computed.value.to_bits())).collect();
    let ht_after: Vec<_> = after.checks.iter().filter(|c| c.id.starts_with("din4108-2.zone-ht.")).map(|c| (c.id.clone(), c.computed.value.to_bits())).collect();
    assert_ne!(ht_before, ht_after, "zone H_T aggregation must change when opaque zoneId moves");
}

#[semio_framework_async_macros::async_test]
async fn glaser_uses_the_annex_a_climate_independent_of_region_and_orientation() {
    let base = Din4108Snapshot::compliant_etics_dwelling();
    let before = evaluate(&base);
    let mut other = base.clone();
    other.climate_zone = semio_s_plugin_norm_compliance::ClimateZoneDe::Zone1;
    other.t_int_c = 22.0;
    other.rh_int = 0.60;
    for element in &mut other.elements {
        element.orientation_deg = 270.0;
    }
    let after = evaluate(&other);
    let g = |r: &semio_s_plugin_norm_compliance::CheckReport| {
        r.checks.iter().filter(|c| c.id.starts_with("din4108-3.")).map(|c| (c.id.clone(), c.computed.value.to_bits(), c.limit.value.to_bits())).collect::<Vec<_>>()
    };
    assert_eq!(g(&before), g(&after));
}

#[semio_framework_async_macros::async_test]
async fn saturation_pressure_follows_the_ice_branch_below_zero() {
    let ice = part_3::saturation_vapor_pressure_pa(-5.0);
    assert!((ice - 401.18).abs() < 0.5, "p={ice}");
    assert!((part_3::saturation_vapor_pressure_pa(0.0) - 610.5).abs() < 1e-9);
}

#[semio_framework_async_macros::async_test]
async fn the_vapour_flux_is_pressure_difference_over_z_with_z_from_sd() {
    let z = part_3::vapour_diffusion_resistance_z(2.0);
    assert!((z - 1.0e10).abs() < 1.0);
    assert!((part_3::vapour_flux_kg_m2_s(1200.0, 1000.0, z) - 2.0e-8).abs() < 1e-18);
}

#[test]
fn catalogue_design_lambda_matches_evaluated_limit() {
    let cell = part_4::design_lambda("eps").expect("eps λ");
    let snap = Din4108Snapshot::compliant_etics_dwelling();
    let element = snap.elements.iter().find(|e| e.layers.iter().any(|l| l.material_id == "eps")).expect("eps element");
    let li = element.layers.iter().position(|l| l.material_id == "eps").unwrap();
    let check = part_4::check_design_lambda(element, li);
    assert!((check.limit.value - cell).abs() < 1e-12, "evaluated λ limit {} vs catalogue const {}", check.limit.value, cell);
    assert!(part_4::DESIGN_LAMBDA_ROWS.iter().any(|(id, v)| *id == "eps" && (*v - cell).abs() < 1e-12));
}

fn assert_fail_has_clearing_remedy(snap: &Din4108Snapshot, check_id: &str) {
    let report = evaluate(snap);
    let check = report
        .checks
        .iter()
        .find(|c| c.id == check_id)
        .unwrap_or_else(|| panic!("missing check {check_id}"));
    if check.status != CheckStatus::Fail {
        return;
    }
    assert!(
        !check.remedies.is_empty(),
        "{check_id}: Fail must carry ≥1 remedy (gate panic otherwise)"
    );
    let applicables: Vec<(usize, _)> = check
        .remedies
        .iter()
        .enumerate()
        .filter(|(_, r)| r.applicable)
        .collect();
    assert!(
        !applicables.is_empty(),
        "{check_id}: Fail must carry ≥1 applicable remedy"
    );

    let mut cleared = false;
    for &(index, _) in &applicables {
        let mut tree = semio_framework_value::ToValue::to_value(snap);
        if semio_s_plugin_norm_app_surface::apply_remedy_edit(&report, check_id, index, 0, &mut tree).is_err() {
            continue;
        }
        let Ok(fixed) = semio_framework_value::FromValue::from_value(tree) else {
            continue;
        };
        let after = evaluate(&fixed);
        match after.checks.iter().find(|c| c.id == check_id) {
            None => {
                cleared = true;
                break;
            }
            Some(updated) if updated.status != CheckStatus::Fail => {
                cleared = true;
                break;
            }
            _ => {}
        }
    }
    if !cleared && applicables.len() > 1 {
        let mut tree = semio_framework_value::ToValue::to_value(snap);
        let mut ok = true;
        for &(index, _) in &applicables {
            if semio_s_plugin_norm_app_surface::apply_remedy_edit(&report, check_id, index, 0, &mut tree).is_err() {
                ok = false;
                break;
            }
        }
        if ok {
            if let Ok(fixed) = semio_framework_value::FromValue::from_value(tree) {
                let after = evaluate(&fixed);
                match after.checks.iter().find(|c| c.id == check_id) {
                    None => cleared = true,
                    Some(updated) if updated.status != CheckStatus::Fail => cleared = true,
                    _ => {}
                }
            }
        }
    }
    assert!(
        cleared,
        "{check_id}: no option-0 / sequential applicables left status not Fail"
    );
}

/// 🔁 Gate-shaped re-eval: apply zone-ht option-0 and sequential applicables, then assert target Fails still carry clearing remedies.
#[semio_framework_async_macros::async_test]
async fn zone_ht_flip_leaves_u_prime_and_targets_with_clearing_remedies() {
    let snap0 = Din4108Snapshot::failing_thin_insulation();
    let report0 = evaluate(&snap0);
    let ht_id = "din4108-2.zone-ht.zone-living";
    let ht = report0
        .checks
        .iter()
        .find(|c| c.id == ht_id)
        .expect("zone-ht check");
    assert_eq!(ht.status, CheckStatus::Fail, "fixture must fail zone-ht");
    let applicables: Vec<usize> = ht
        .remedies
        .iter()
        .enumerate()
        .filter(|(_, r)| r.applicable)
        .map(|(i, _)| i)
        .collect();
    assert!(!applicables.is_empty(), "zone-ht must expose applicables");

    {
        let mut tree = semio_framework_value::ToValue::to_value(&snap0);
        semio_s_plugin_norm_app_surface::apply_remedy_edit(&report0, ht_id, applicables[0], 0, &mut tree)
            .expect("apply zone-ht first applicable option 0");
        let flipped: Din4108Snapshot = semio_framework_value::FromValue::from_value(tree).expect("decode after zone-ht option0");
        let targets = [
            "din4108-6.u-prime.wall-north",
            "din4108-6.u-prime.roof",
            "din4108-2.summer.zone-living",
            "din4108-2.zone-ht.zone-living",
            "din4108-10.app.wall-north.thin-eps",
        ];
        for id in targets {
            assert_fail_has_clearing_remedy(&flipped, id);
        }
    }

    {
        let mut tree = semio_framework_value::ToValue::to_value(&snap0);
        for index in &applicables {
            semio_s_plugin_norm_app_surface::apply_remedy_edit(&report0, ht_id, *index, 0, &mut tree)
                .unwrap_or_else(|e| panic!("sequential zone-ht remedy[{index}]: {e:?}"));
        }
        let flipped: Din4108Snapshot = semio_framework_value::FromValue::from_value(tree).expect("decode after zone-ht sequential");
        let targets = [
            "din4108-6.u-prime.wall-north",
            "din4108-6.u-prime.roof",
            "din4108-2.summer.zone-living",
            "din4108-2.zone-ht.zone-living",
            "din4108-10.app.wall-north.thin-eps",
        ];
        for id in targets {
            assert_fail_has_clearing_remedy(&flipped, id);
        }
    }
}

/// 🩹 Gate-shaped: option-0 on initial failing_thin_insulation must clear u-prime.wall-north (not a printed-1.0000 Fail).
#[semio_framework_async_macros::async_test]
async fn failing_thin_u_prime_option0_clears_wall_north() {
    let snap = Din4108Snapshot::failing_thin_insulation();
    let report = evaluate(&snap);
    let id = "din4108-6.u-prime.wall-north";
    let check = report.checks.iter().find(|c| c.id == id).expect("u-prime");
    assert_eq!(check.status, CheckStatus::Fail, "fixture must fail u-prime");
    assert!(!check.remedies.is_empty(), "Fail must carry remedies");
    assert!(check.remedies[0].applicable, "remedy[0] must be applicable");
    let mut tree = semio_framework_value::ToValue::to_value(&snap);
    semio_s_plugin_norm_app_surface::apply_remedy_edit(&report, id, 0, 0, &mut tree).expect("apply remedy[0] option 0");
    let fixed: Din4108Snapshot = semio_framework_value::FromValue::from_value(tree).expect("decode after remedy[0]");
    let after = evaluate(&fixed);
    let updated = after.checks.iter().find(|c| c.id == id).expect("u-prime after");
    assert_ne!(
        updated.status,
        CheckStatus::Fail,
        "remedy[0] must clear Fail (util was {:.10}, still {:.10})",
        check.utilization,
        updated.utilization
    );
    assert_fail_has_clearing_remedy(&snap, id);
}

#[test]
fn flat_thermal_bridge_rate_uses_the_worst_documented_category() {
    for line in include_str!("thermal-bridge-flat-rates.tsv").lines().skip(1) {
        let row: Vec<_> = line.split('\t').collect();
        let bridges: Vec<_> = row[0].split(',').filter(|category| !category.is_empty()).map(|category| ThermalBridge {
            id: category.to_owned(),
            psi: 0.01,
            length_m: 1.0,
            bb2_type: category.to_owned(),
        }).collect();
        let expected = row[2].parse::<f64>().unwrap();
        assert_eq!(bb2::delta_u_wb_limit(&bridges, row[1] == "true"), expected, "{line}");
    }
}
