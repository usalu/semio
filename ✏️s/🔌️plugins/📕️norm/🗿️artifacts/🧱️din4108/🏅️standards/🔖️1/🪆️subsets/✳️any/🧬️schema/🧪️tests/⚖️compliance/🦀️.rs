//! 🔢️ Numeric worked examples + Wave D DoD tests for DIN 4108.

use semio_framework_test_fixtures::fixture_path;
use semio_s_plugin_norm_compliance::CheckStatus;
use semio_s_artifact_norm_din4108_editor::field_meta::din4108_field_meta;
use semio_s_artifact_norm_din4108_inferences::evaluate;
use semio_s_artifact_norm_din4108_io::text::snapshot::encode_din4108_dsl;
use semio_s_artifact_norm_din4108_checks::{bb_2, layer_resistance, part_2, part_3, part_4, part_6, part_7, total_resistance, u_value, F_RSI_MINIMUM, R_SE, R_SI_WALL};
use semio_s_artifact_norm_din4108_model::{Din4108Snapshot, EnvelopeElement, LayerDocument, LayerSegment, ThermalBridge};
use semio_framework_value::FromValue;
use semio_framework_value::ToValue;
use std::path::PathBuf;

#[path = "➖️extreme-numbers/🦀️.rs"]
mod extreme_numbers;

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
    assert_eq!(check.status, CheckStatus::UnverifiedBasis);
    assert!((check.utilization - 1.2 / check.computed.value).abs() < 1e-12);
    let frsi = part_2::check_f_rsi(wall, snap.t_int_c, snap.rh_int);
    assert!(frsi.computed.value >= F_RSI_MINIMUM - 1e-9);
    assert_eq!(frsi.status, CheckStatus::UnverifiedBasis);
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
    assert!((s - 0.0425).abs() < 1e-12, "s={s}");
    let table = part_2::s_x_climate_construction_night('B', "heavy", "moderate").expect("Table 8 value");
    assert!((table - 0.113).abs() < 1e-12);
    let shares = part_2::WindowShares::of(zone, &[]);
    assert_eq!(shares, part_2::WindowShares { floor: 0.15, inclined: 0.0, north: 0.0 });
    let s_zul = part_2::s_zul_residential('B', "heavy", "moderate", false, &shares).expect("S_zul");
    assert!((s_zul - 0.13835).abs() < 1e-12, "s_zul={s_zul}");
    let turned = part_2::WindowShares { floor: 0.5, inclined: 0.5, north: 0.25 };
    let corrected = part_2::s_zul_residential('B', "heavy", "moderate", true, &turned).expect("S_zul");
    assert!((corrected - (table + 0.03 + 0.06 - 0.1155 - 0.0175 + 0.025)).abs() < 1e-12, "corrected={corrected}");
    let check = part_2::check_summer_heat(zone, semio_s_plugin_norm_compliance::ClimateZoneDe::Zone2, &snap.elements, &snap.usage);
    assert_eq!(check.status, CheckStatus::UnverifiedBasis);
    assert!((check.utilization - 0.0425 / 0.13835).abs() < 1e-9, "util={}", check.utilization);
}

#[semio_framework_async_macros::async_test]
async fn airtightness_n50_limits() {
    assert!((part_7::n50_limit(true) - 1.5).abs() < 1e-12);
    assert!((part_7::n50_limit(false) - 3.0).abs() < 1e-12);
    for (n50, ventilation, large, expected) in [
        (2.0, true, false, CheckStatus::Fail),
        (2.0, false, false, CheckStatus::UnverifiedBasis),
        (2.0, true, true, CheckStatus::UnverifiedBasis),
        (1.5, true, false, CheckStatus::UnverifiedBasis),
        (3.0, false, false, CheckStatus::UnverifiedBasis),
        (3.01, false, false, CheckStatus::Fail),
        (-1.0, true, true, CheckStatus::Fail),
        (f64::NAN, false, false, CheckStatus::Fail),
    ] {
        assert_eq!(part_7::check_airtightness(n50, ventilation, large).status, expected, "n50 {n50}, ventilation {ventilation}, judged by its envelope area {large}");
    }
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
    assert!((part_2::table3_r_min("frameOpaque", "exterior", "residential", 20.0, 450.0) - 1.2).abs() < 1e-12);
    assert!((part_2::table3_r_min("frameOpaque", "exterior", "residential", 20.0, 80.0) - 1.2).abs() < 1e-12);
    assert!((part_2::table3_r_min("rollerShutterBox", "exterior", "residential", 20.0, 450.0) - 1.0).abs() < 1e-12);
    for (kind, adjacent, indoor, mass, expected) in [("wall", "unheated", 20.0, 450.0, 1.2), ("wall", "exterior", 15.0, 60.0, 1.75), ("roof", "exterior", 15.0, 450.0, 1.2), ("floor", "exterior", 20.0, 450.0, 1.75), ("floor", "garage", 20.0, 450.0, 1.75), ("floor", "unheated", 20.0, 450.0, 1.75), ("floor", "", 20.0, 450.0, 1.75), ("floor", "cellar", 20.0, 450.0, 0.9), ("floor", "cellar", 20.0, 60.0, 1.75), ("wall", "garage", 20.0, 450.0, 1.2), ("floor", "ground", 20.0, 60.0, 1.75), ("floor", "ground", 15.0, 450.0, 0.9)] {
        assert!((part_2::table3_r_min(kind, adjacent, "nonResidential", indoor, mass) - expected).abs() < 1e-12, "{kind} {adjacent} {indoor} °C {mass} kg/m²");
    }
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
    assert_eq!(pass.status, CheckStatus::UnverifiedBasis, "util={}", pass.utilization);
    assert!(pass.utilization <= 1.0);
}

#[semio_framework_async_macros::async_test]
async fn the_demo_rows_are_complete_and_wait_only_for_confirmed_norm_values() {
    let report = evaluate(&Din4108Snapshot::compliant_etics_dwelling());
    let row = |id: &str| report.checks.iter().find(|check| check.id == id).unwrap_or_else(|| panic!("{id} is missing"));
    for direction in ["pressurisation", "depressurisation"] {
        assert_eq!(row(&format!("gmodg.26.g26-01.{direction}.pressure-building")).status, CheckStatus::Pass, "{direction}");
    }
    for (id, utilisation, open) in [
        ("din4108-2.frsi.wall-north", 0.740053526, "ndp.din4108-2.mould.f_rsi_min"),
        ("din4108-2.summer.zone-living", 0.307191905, "ndp.din4108-2.summer.s-x.b.heavy.night"),
        ("din4108-2.table3.wall-north", 0.277190452, "ndp.din4108-2.table3.wall-exterior.heavy"),
        ("din4108-bb2.delta-u", 0.320000000, "ndp.din4108-bb2.delta-u.category-a"),
    ] {
        let check = row(id);
        assert_eq!(check.status, CheckStatus::UnverifiedBasis, "{id}");
        assert!((check.utilization - utilisation).abs() < 1e-6, "{id}: {}", check.utilization);
        assert!(check.explanation.en.contains(open), "{id}: {}", check.explanation.en);
        assert!(check.remedies.is_empty(), "{id} still asks for an entry");
    }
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
    assert_eq!(check.status, CheckStatus::UnverifiedBasis);
    assert!(check.utilization < 1.0);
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
async fn remedy_law_a_repeated_measurement_at_the_limit_fixes_the_pressure_case() {
    let mut snap = Din4108Snapshot::compliant_etics_dwelling();
    let case = snap.cases.iter_mut().find(|case| case.id == "pressure-building").expect("pressure case");
    case.numbers.iter_mut().find(|number| number.id == "test_depressurisation").expect("measured airflow").value = 460.0;
    let volume = case.numbers.iter().find(|number| number.id == "test_volume").expect("volume").value;
    let report = evaluate(&snap);
    let fail = report.failing().find(|c| c.id == "gmodg.26.g26-01.depressurisation.pressure-building").expect("pressure case fail");
    let remedy = fail.remedies.first().expect("pressure remedy");
    assert!(!remedy.applicable, "a measured airflow is measured again, never overwritten by a remedy");
    apply_numeric_remedy(&mut snap, &remedy.target.path, remedy.required.value * volume);
    let after = evaluate(&snap);
    let again = after.checks.iter().find(|c| c.id == fail.id).unwrap();
    assert_eq!(again.status, CheckStatus::Pass, "a measurement at the limit must pass");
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
    path.contains(".layers[") && path.ends_with(".mu")
}

/// 🪵️ The vapour resistance entered for a layer with segments counts for nothing, because every section takes that of its segment.
fn is_mu_replaced_by_segments(snap: &Din4108Snapshot, path: &str) -> bool {
    snap.elements.iter().any(|element| element.layers.iter().any(|layer| !layer.segments.is_empty() && path == format!("elements[id={}].layers[id={}].mu", element.id, layer.id)))
}

/// 🧭️ The azimuth of an opaque element places it in the 3D scene only; DIN 4108-2 reads it for transparent elements (solar entry).
fn is_opaque_orientation_leaf(snap: &Din4108Snapshot, path: &str) -> bool {
    let Some(id) = path.strip_prefix("elements[id=").and_then(|rest| rest.split_once("].orientationDeg")).map(|(id, _)| id) else {
        return false;
    };
    snap.elements.iter().find(|element| element.id == id).is_some_and(|element| element.kind != "window" && element.kind != "door")
}

/// 💧️ The vapour resistance of a layer decides only where the element adjoins the outside air, because the period method of DIN 4108-3 covers no other element.
fn is_layer_mu_outside_the_period_method(snap: &Din4108Snapshot, path: &str) -> bool {
    is_layer_mu_leaf(path) && snap.elements.iter().any(|element| element.adjacent != "exterior" && path.starts_with(&format!("elements[id={}].", element.id)))
}

/// 🏷️ The property classes of DIN 4108-10 are named in a row that stays open, because their minimums are not read in print.
fn is_class_leaf(path: &str) -> bool {
    path.contains(".layers[") && path.ends_with("Class")
}

fn class_texts(report: &semio_s_plugin_norm_compliance::CheckReport) -> Vec<(String, String, String)> {
    report.checks.iter().filter(|check| check.id.starts_with("din4108-10.")).map(|check| (check.id.clone(), check.explanation.en.clone(), check.explanation.de.clone())).collect()
}

/// 🏷️ The names a case shows to the reader decide no check.
fn is_case_label_leaf(path: &str) -> bool {
    path.starts_with("cases[") && (path.ends_with(".labelEn") || path.ends_with(".labelDe"))
}

fn is_exempt_entity_id_leaf(path: &str) -> bool {
    let leaf = path.rsplit('.').next().unwrap_or(path);
    leaf == "id" || leaf.starts_with("id]")
}

fn leaf_mut<'a>(value: &'a mut serde_json::Value, segments: &[&str]) -> Option<&'a mut serde_json::Value> {
    let Some((head, rest)) = segments.split_first() else { return Some(value) };
    let Some((key, selector)) = head.split_once('[') else { return leaf_mut(value.get_mut(*head)?, rest) };
    let selector = selector.trim_end_matches(']');
    let rows = value.get_mut(key)?.as_array_mut()?;
    let row = match selector.strip_prefix("id=") {
        Some(id) => rows.iter_mut().find(|row| row.get("id").and_then(|known| known.as_str()) == Some(id))?,
        None => rows.get_mut(selector.parse::<usize>().ok()?)?,
    };
    leaf_mut(row, rest)
}

/// 🎲️ The document with every other value the leaf at `path` can be given: all other choices, the opposite flag, a number a tenth larger, for a vapour resistance and a density also a tenth and the tenfold and hundredfold (a layer with s_d below 0.1 m and the lower of two masses hide small changes), and for an inclination also 0°, 45° and 90°.
fn perturbed(document: &serde_json::Value, path: &str) -> Vec<serde_json::Value> {
    let segments: Vec<&str> = path.split('.').collect();
    let mut root = document.clone();
    let Some(leaf) = leaf_mut(&mut root, &segments).map(|leaf| leaf.clone()) else { return Vec::new() };
    let others: Vec<serde_json::Value> = match &leaf {
        serde_json::Value::Bool(flag) => vec![serde_json::json!(!flag)],
        serde_json::Value::Number(number) => {
            let number = number.as_f64().unwrap_or(0.0);
            let changed = if number.abs() < f64::EPSILON { 1.0 } else { number * 1.10 };
            let angles: &[f64] = if path.ends_with(".inclinationDeg") { &[0.0, 45.0, 90.0] } else { &[] };
            let factors: &[f64] = if path.ends_with(".mu") || path.ends_with(".density") { &[0.1, 10.0, 100.0] } else { &[] };
            std::iter::once(changed).chain(angles.iter().copied()).chain(factors.iter().map(|factor| number * factor)).map(|value| serde_json::json!(value)).collect()
        }
        serde_json::Value::String(text) => {
            let wild = meta_path_for_leaf(path);
            let choices = din4108_field_meta(&wild).or_else(|| din4108_field_meta(path)).and_then(|meta| meta.choices());
            choices.map_or_else(|| vec![serde_json::json!(format!("{text}-x"))], |choices| choices.iter().filter(|choice| choice.value != text.as_str()).map(|choice| serde_json::json!(choice.value)).collect())
        }
        _ => Vec::new(),
    };
    others
        .into_iter()
        .map(|value| {
            let mut changed = document.clone();
            *leaf_mut(&mut changed, &segments).expect("the leaf was found before") = value;
            changed
        })
        .collect()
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
            if is_exempt_entity_id_leaf(path) || is_opaque_orientation_leaf(&snap, path) || is_layer_mu_outside_the_period_method(&snap, path) || is_mu_replaced_by_segments(&snap, path) || is_case_label_leaf(path) {
                continue;
            }
            let (base, base_sig) = if is_layer_mu_leaf(path) { (&stressed, &stressed_sig) } else { (&snap, &baseline_sig) };
            let wild = meta_path_for_leaf(path);
            if din4108_field_meta(&wild).is_none() && din4108_field_meta(path).is_none() {
                continue;
            }
            let documents: Vec<Din4108Snapshot> = perturbed(&serde_json::to_value(base).expect("json"), path).into_iter().filter_map(|json| serde_json::from_value(json).ok()).collect();
            let named = is_class_leaf(path).then(|| class_texts(&evaluate(base)));
            let changes = documents.iter().any(|document| {
                let report = evaluate(document);
                check_signature(&report) != *base_sig || named.as_ref().is_some_and(|texts| class_texts(&report) != *texts)
            });
            if !documents.is_empty() && !changes {
                failures.push(path.clone());
            }
        }
        assert!(
            failures.is_empty(),
            "{label}: editable leaves no value of which changes a check: {failures:?}"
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
async fn din4108_10_property_classes_are_named_and_stay_open() {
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
        assert_ne!(class_texts(&before), class_texts(&after), "the open row names the {field} class");
        for report in [&before, &after] {
            let row = report.checks.iter().find(|check| check.id == "din4108-10.app.wall-north.eps").expect("application row");
            assert_eq!(row.status, CheckStatus::UnverifiedBasis, "a {field} class whose minimum is not read in print is no verdict");
        }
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
    assert!(part_4::DESIGN_LAMBDA_MATERIALS.contains(&"eps"));
    assert_eq!(check.ndps(), &["ndp.din4108-4.lambda.eps"]);
}

/// ⚖️ Whether a check still asks for a remedy: it fails, or its derived comparison is exceeded.
fn asks_for_a_remedy(check: &semio_s_plugin_norm_compliance::CheckResult) -> bool {
    check.status == CheckStatus::Fail || (check.status == CheckStatus::UnverifiedBasis && check.utilization > 1.0)
}

fn assert_fail_has_clearing_remedy(snap: &Din4108Snapshot, check_id: &str) {
    let report = evaluate(snap);
    let check = report
        .checks
        .iter()
        .find(|c| c.id == check_id)
        .unwrap_or_else(|| panic!("missing check {check_id}"));
    if !asks_for_a_remedy(check) {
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
            Some(updated) if !asks_for_a_remedy(updated) => {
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
                    Some(updated) if !asks_for_a_remedy(updated) => cleared = true,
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
    assert!(ht.status == CheckStatus::UnverifiedBasis && ht.utilization > 1.0, "the exceeded zone comparison is unverified, not failed");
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
    assert!(check.status == CheckStatus::UnverifiedBasis && check.utilization > 1.0, "the exceeded U′ comparison is unverified, not failed");
    assert!(!check.remedies.is_empty(), "an exceeded comparison must carry remedies");
    assert!(check.remedies[0].applicable, "remedy[0] must be applicable");
    let mut tree = semio_framework_value::ToValue::to_value(&snap);
    semio_s_plugin_norm_app_surface::apply_remedy_edit(&report, id, 0, 0, &mut tree).expect("apply remedy[0] option 0");
    let fixed: Din4108Snapshot = semio_framework_value::FromValue::from_value(tree).expect("decode after remedy[0]");
    let after = evaluate(&fixed);
    let updated = after.checks.iter().find(|c| c.id == id).expect("u-prime after");
    assert!(
        !asks_for_a_remedy(updated),
        "remedy[0] must clear the comparison (util was {:.10}, still {:.10})",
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
        assert_eq!(bb_2::delta_u_wb_limit(&bridges, row[1] == "true"), expected, "{line}");
    }
}
