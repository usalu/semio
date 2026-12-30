//! ⚖️ Numeric worked examples + path/remedy/perturb laws for EN 1996 masonry checks.

use semio_framework_test_fixtures::manifest_dir;
use semio_s_plugin_norm_app_surface::{get_value_at_path, parse_path, set_value_at_path, PathSegment};
use semio_s_artifact_norm_en1996_schema::checks::masonry::{AnnexParams, Bound, CombinationFactors, VerticalAction, WallActions, combination_factors, combine, compression_stations, design_effects, chase_input_bounds, field_label, field_labels, wall_input_bounds, evaluate_building, f_k_pa, fire_force_n, governing_compression, fire_min_thickness_m, fk_factors, phi_m, phi_s, rho_n};
use semio_s_artifact_norm_en1996_inferences::evaluate;
use semio_s_artifact_norm_en1996_io::text::snapshot::parse_dsl;
use semio_s_plugin_norm_compliance::{AnnexChoice, CheckReport, CheckStatus, DesignSituation, ReliabilityClass};
use semio_s_artifact_norm_en1996_model::{BarKind, ConcentratedAction, En1996Snapshot, ImposedCategory, LoadCaseSituation, MasonryClass, MasonryWall, UnitMaterial, WallBar, WallType};
use semio_s_artifact_norm_en1996_editor::field_meta::en1996_field_meta;

#[path = "../🔟️decimal-comma/🦀️.rs"]
mod decimal_comma;

#[path = "../🙈️field-names/🦀️.rs"]
mod field_names;

#[path = "../🌍️web-page/🦀️.rs"]
mod web_page;

fn family_any_dir() -> std::path::PathBuf {
    manifest_dir!().ancestors().map(|path| path.join("🏅️standards/🔖️1/🪆️subsets/✳️any"))
        .find(|path| path.is_dir()).expect("EN 1996 family dialect root")
}

#[test]
fn de_na_fk_clay_group1_m10() {
    let doc = En1996Snapshot::compliant_clay_wall();
    let w = &doc.walls[0];
    let f = fk_factors(AnnexChoice::De, w.unit_material, w.unit_group, w.mortar_type);
    assert!((f.k - 0.60).abs() < 1e-9);
    assert!((f.alpha - 0.65).abs() < 1e-9);
    assert!((f.beta - 0.25).abs() < 1e-9);
    let got = f_k_pa(AnnexChoice::De, w) / 1e6;
    assert!(got > 5.0 && got < 12.0, "f_k got {got}");
}

#[test]
fn en_vs_de_fk_divergence() {
    let doc = En1996Snapshot::compliant_clay_wall();
    let w = &doc.walls[0];
    assert!((f_k_pa(AnnexChoice::De, w) - f_k_pa(AnnexChoice::En, w)).abs() > 1e5);
}

#[test]
fn de_na_gamma_m_by_category_and_execution_class() {
    assert!((MasonryClass::Class1.gamma_m_de(false) - 1.5).abs() < 1e-12);
    assert!((MasonryClass::Class2.gamma_m_de(false) - 1.7).abs() < 1e-12);
    assert!((MasonryClass::Class3.gamma_m_de(false) - 1.7).abs() < 1e-12);
    assert!((MasonryClass::Class4.gamma_m_de(false) - 2.0).abs() < 1e-12);
    assert!((MasonryClass::Class1.gamma_m_de(true) - 1.3).abs() < 1e-12);
}

#[test]
fn phi_s_follows_the_en_1996_3_form_in_both_annexes() {
    assert!((phi_s(10.0) - (0.85 - 0.0011 * 100.0)).abs() < 1e-9);
    assert!((phi_s(8.594) - 0.7688).abs() < 1e-3, "spec example X10");
}

#[test]
fn annex_g_phi_m_midheight_na_method() {
    let phi = phi_m(5.65, 0.018422, 0.365, 1000.0);
    assert!((phi - 0.88579).abs() < 2e-4, "spec example X4 with e_mk = e_m + e_k, phi_m={phi}");
}

#[test]
fn fire_min_thickness_rei90_clay_and_aac_tabulated() {
    assert!((fire_min_thickness_m(90, UnitMaterial::Clay) - 0.150).abs() < 1e-9);
    assert!((fire_min_thickness_m(90, UnitMaterial::Aerated) - 0.175).abs() < 1e-9);
}

#[test]
fn simplified_method_height_limit() {
    let mut doc = En1996Snapshot::compliant_clay_wall();
    doc.storeys = 8;
    let report = evaluate_building(doc.annex, doc.masonry_class, doc.design_situation, doc.reliability_class, doc.storeys, &doc.walls);
    let simp = report.checks.iter().find(|c| c.id.contains("simplified")).expect("simplified check");
    assert!(matches!(simp.status, CheckStatus::NotApplicable), "building height 22 m must be NotApplicable, got {:?}", simp.status);
}

#[test]
fn compliant_evaluate_passes() {
    let doc = En1996Snapshot::compliant_clay_wall();
    let report = evaluate_building(doc.annex, doc.masonry_class, doc.design_situation, doc.reliability_class, doc.storeys, &doc.walls);
    let failures: Vec<_> = report.failing().map(|c| c.id.as_str()).collect();
    assert!(failures.is_empty(), "negative resistance verdicts: {failures:?}");
    assert_eq!(report.complies(), report.unverified().next().is_none());
}

#[test]
fn every_emitted_path_parses_and_resolves_with_id_selectors() {
    let doc = En1996Snapshot::noncompliant_multi_fail();
    let report = evaluate_building(doc.annex, doc.masonry_class, doc.design_situation, doc.reliability_class, doc.storeys, &doc.walls);
    let snap_val = semio_framework_value::ToValue::to_value(&doc);
    let assert_path = |path: &str| {
        let segments = parse_path(path).unwrap_or_else(|e| panic!("path {path}: {e}"));
        assert!(segments.iter().all(|segment| !matches!(segment, PathSegment::Index(_))), "row path lacks an id selector: {path}");
        get_value_at_path(&snap_val, path).unwrap_or_else(|e| panic!("resolve {path}: {e}"));
    };
    for check in &report.checks {
        if !check.subject.path.is_empty() {
            assert_path(&check.subject.path);
        }
        for remedy in &check.remedies {
            if remedy.target.path.is_empty() { continue; }
            assert_path(&remedy.target.path);
        }
    }
}

#[test]
fn remedy_law_clears_at_least_two_distinct_failed_checks() {
    let doc = En1996Snapshot::noncompliant_multi_fail();
    let before = evaluate_building(doc.annex, doc.masonry_class, doc.design_situation, doc.reliability_class, doc.storeys, &doc.walls);
    assert!(!before.complies());
    let fails: Vec<_> = before.failing().cloned().collect();
    assert!(fails.len() >= 2);
    let mut cleared = Vec::new();
    for fail in &fails {
        for remedy in fail.remedies.iter().filter(|r| r.applicable && !r.target.path.is_empty() && r.options.is_empty()) {
            let mut tree = semio_framework_value::ToValue::to_value(&doc);
            if set_value_at_path(&mut tree, &remedy.target.path, semio_framework_value::DslValue::float(remedy.required.value)).is_err() { continue; }
            let Ok(trial) = <En1996Snapshot as semio_framework_value::FromValue>::from_value(tree) else { continue; };
            let after = evaluate_building(trial.annex, trial.masonry_class, trial.design_situation, trial.reliability_class, trial.storeys, &trial.walls);
            if after.checks.iter().find(|c| c.id == fail.id).is_none_or(|c| c.status != CheckStatus::Fail && c.utilization <= 1.0 + 1e-9) {
                cleared.push(fail.id.as_str());
                break;
            }
        }
    }
    assert!(cleared.len() >= 2, "cleared failures: {cleared:?}");
}

#[test]
fn gate_blocking_fails_clear_via_remedy_bounds() {
    let doc = En1996Snapshot::noncompliant_multi_fail();
    let before = evaluate_building(doc.annex, doc.masonry_class, doc.design_situation, doc.reliability_class, doc.storeys, &doc.walls);
    let blocking = [
        "en1996.3.1.material.wall-weak",
        "en1996.6.3.flexure.wall-weak.uls-bad",
        "en1996.6.1.3.concentrated.wall-weak.uls-bad.beam-A",
    ];
    for id in blocking {
        let fail = before
            .checks
            .iter()
            .find(|c| c.id == id)
            .unwrap_or_else(|| panic!("missing blocking check {id}"));
        assert!(matches!(fail.status, CheckStatus::Fail), "{id} should start Fail");
        assert!(!fail.remedies.is_empty(), "{id} needs remedies");
        let applicables: Vec<_> = fail
            .remedies
            .iter()
            .enumerate()
            .filter(|(_, r)| r.applicable && !r.target.path.is_empty() && r.options.is_empty())
            .collect();
        assert!(!applicables.is_empty(), "{id} needs applicable scalar remedies");
        let mut cleared = false;
        for (_, remedy) in &applicables {
            let mut tree = semio_framework_value::ToValue::to_value(&doc);
            set_value_at_path(&mut tree, &remedy.target.path, semio_framework_value::DslValue::float(remedy.required.value)).expect("apply");
            let trial: En1996Snapshot = semio_framework_value::FromValue::from_value(tree).expect("decode");
            let after = evaluate_building(trial.annex, trial.masonry_class, trial.design_situation, trial.reliability_class, trial.storeys, &trial.walls);
            if let Some(c) = after.checks.iter().find(|c| c.id == id) {
                if !matches!(c.status, CheckStatus::Fail) {
                    cleared = true;
                    break;
                }
            } else {
                cleared = true;
                break;
            }
        }
        if !cleared && applicables.len() > 1 {
            let mut tree = semio_framework_value::ToValue::to_value(&doc);
            for (_, remedy) in &applicables {
                set_value_at_path(&mut tree, &remedy.target.path, semio_framework_value::DslValue::float(remedy.required.value)).expect("seq apply");
            }
            let trial: En1996Snapshot = semio_framework_value::FromValue::from_value(tree).expect("seq decode");
            let after = evaluate_building(trial.annex, trial.masonry_class, trial.design_situation, trial.reliability_class, trial.storeys, &trial.walls);
            match after.checks.iter().find(|c| c.id == id) {
                None => cleared = true,
                Some(c) if !matches!(c.status, CheckStatus::Fail) => cleared = true,
                Some(c) => panic!("{id} sequential still Fail u={:.4}", c.utilization),
            }
        }
        assert!(cleared, "{id}: no applicable remedy cleared the Fail");
    }
}

/// 🔧️ Every failing row names a way out, also when no thickness helps, and a load that is too large for its bearing passes with the force the remedy names.
#[test]
fn every_failing_row_names_a_way_out() {
    let stored = std::fs::read_dir(family_any_dir().join("🧪️tests/🧫️fixtures/🚦️check-outcome")).expect("stored documents").map(|entry| {
        let path = entry.expect("a document").path().join("🔣️.json");
        serde_json::from_str::<En1996Snapshot>(&std::fs::read_to_string(&path).unwrap_or_else(|error| panic!("{path:?}: {error}"))).expect("document")
    });
    let mut failing = 0;
    for doc in [En1996Snapshot::noncompliant_multi_fail(), En1996Snapshot::full_showcase()].into_iter().chain(stored) {
        for check in evaluate(&doc).checks.iter().filter(|check| check.status == CheckStatus::Fail) {
            assert!(!check.remedies.is_empty() && check.remedies.iter().all(|remedy| !remedy.action.en.is_empty() && !remedy.action.de.is_empty()), "{}", check.id);
            failing += 1;
        }
    }
    assert!(failing > 10, "{failing} failing rows");
}

#[test]
fn every_editable_leaf_has_en_de_field_meta() {
    let wildcards = [
        "annex", "reliabilityClass", "masonryClass", "designSituation", "storeys",
        "walls[].thicknessM", "walls[].mortarStrengthPa", "walls[].densityKgM3", "walls[].phiInfinity", "walls[].isBasement", "walls[].mu",
        "walls[].slabBearingDepthM", "walls[].unitHeightM", "walls[].asHorizontalM2",
        "walls[].openings[].heightM", "walls[].openings[].sillHeightM",
        "walls[].loadCases[].designSituation", "walls[].loadCases[].imposedCategory",
        "walls[].loadCases[].gKSlabN", "walls[].loadCases[].qKImposedPa", "walls[].loadCases[].tributaryAreaM2",
        "walls[].loadCases[].slabSpanM", "walls[].loadCases[].qKSnowPa", "walls[].loadCases[].qPWindPa",
        "walls[].loadCases[].cPe", "walls[].loadCases[].hKEarthN",
    ];
    for path in wildcards {
        let meta = en1996_field_meta(path).unwrap_or_else(|| panic!("missing field meta for {path}"));
        assert!(!meta.label.en.is_empty());
        assert!(!meta.label.de.is_empty());
        if path.ends_with("designSituation") || path.ends_with("imposedCategory") {
            assert!(meta.choices().is_some(), "choices required for {path}");
        }
    }
}

#[test]
fn perturbing_active_check_inputs_changes_the_report() {
    fn sig(report: &CheckReport) -> Vec<(String, String, i64, i64, i64)> {
        report
            .checks
            .iter()
            .map(|c| {
                (
                    c.id.clone(),
                    format!("{:?}", c.status),
                    (c.utilization * 1e9).round() as i64,
                    (c.computed.value * 1e3).round() as i64,
                    (c.limit.value * 1e3).round() as i64,
                )
            })
            .collect()
    }
    fn walk(prefix: &str, value: &serde_json::Value, leaves: &mut Vec<(String, serde_json::Value)>) {
        match value {
            serde_json::Value::Object(map) => {
                for (k, v) in map {
                    let path = if prefix.is_empty() { k.clone() } else { format!("{prefix}.{k}") };
                    match v {
                        serde_json::Value::Object(_) | serde_json::Value::Array(_) => walk(&path, v, leaves),
                        _ => {
                            if matches!(k.as_str(), "id" | "labelEn" | "labelDe") {
                                continue;
                            }
                            leaves.push((path, v.clone()));
                        }
                    }
                }
            }
            serde_json::Value::Array(items) => {
                for (i, item) in items.iter().enumerate() {
                    walk(&format!("{prefix}[{i}]"), item, leaves);
                }
            }
            _ => {}
        }
    }

    fn active_in_example(doc: &En1996Snapshot, path: &str) -> bool {
        let Some((index, field)) = path.strip_prefix("walls[").and_then(|path| path.split_once("].")) else { return true; };
        let wall = &doc.walls[index.parse::<usize>().expect("wall index")];
        match field {
            "coverM" => wall.reinforced && wall.as_vertical_m2 > 0.0,
            "deflectionLimit" => !wall.lintels.is_empty(),
            "planAngleDeg" | "planXM" | "planYM" => doc.walls.len() > 1,
            "soilHeightM" => wall.is_basement,
            "webSpacingM" => !wall.flanges.is_empty(),
            field if field.starts_with("bars[") && field.ends_with(".spacingM") => false,
            "soilDensityKgM3" => false,
            field => !(field.contains(".concentrated[") && field.ends_with(".positionM")),
        }
    }

    fn perturb_doc(base: &En1996Snapshot) -> Vec<String> {
        let base_report = evaluate(base);
        let base_sig = sig(&base_report);
        let value = serde_json::to_value(base).expect("json");
        let mut leaves: Vec<(String, serde_json::Value)> = Vec::new();
        walk("", &value, &mut leaves);
        assert!(!leaves.is_empty(), "expected editable leaves");
        let mut unchanged = Vec::new();
        for (path, cur) in leaves.iter().filter(|(path, _)| active_in_example(base, path)) {
            let mut tree = value.clone();
            let next = match cur {
                serde_json::Value::Bool(b) => serde_json::Value::Bool(!b),
                serde_json::Value::Number(n) => {
                    let v = n.as_f64().unwrap_or(0.0);
                    let bumped = if path.ends_with("inPlaneMomentNm") {
                        v + 2_000_000.0
                    } else if v.abs() < 1e-12 {
                        1.0
                    } else if path.contains("bedJoint") {
                        v * 2.0 + 0.01
                    } else if path.contains("mu") {
                        (v * 0.1).max(0.01)
                    } else if path.contains("slabSpan") {
                        (v * 1.35).min(6.0).max(v + 0.5)
                    } else if path.contains("deflectionLimit") {
                        v * 3.0
                    } else if path.contains("phiInfinity") {
                        v * 3.0 + 1.0
                    } else if path.contains("slabBearing") {
                        (v * 0.25).max(0.02)
                    } else {
                        v * 1.5 + (if v.abs() < 1.0 { 0.05 } else { 0.0 })
                    };
                    serde_json::json!(bumped)
                }
                serde_json::Value::String(s) => {
                    let alt = if path.ends_with("annex") {
                        if s.eq_ignore_ascii_case("de") { "En" } else { "De" }.to_string()
                    } else if path.ends_with("masonryClass") {
                        if s == "Class1" { "Class3" } else { "Class1" }.to_string()
                    } else if path.ends_with("designSituation") {
                        if s == "Persistent" { "Accidental" } else if s == "persistent" { "accidental" } else { "Persistent" }.to_string()
                    } else if path.ends_with("wallType") {
                        if s == "LoadBearing" { "Shear" } else { "LoadBearing" }.to_string()
                    } else if path.ends_with("unitMaterial") {
                        if s == "Clay" { "Concrete" } else { "Clay" }.to_string()
                    } else if path.ends_with("unitGroup") {
                        if s == "Group1" { "Group2" } else { "Group1" }.to_string()
                    } else if path.ends_with("mortarType") {
                        if s == "GeneralPurpose" { "ThinLayer" } else { "GeneralPurpose" }.to_string()
                    } else if path.ends_with("mortarClass") {
                        if s == "M10" { "M5" } else { "M10" }.to_string()
                    } else if path.ends_with("exposure") {
                        if s == "Mx1" { "Mx3" } else { "Mx1" }.to_string()
                    } else if path.ends_with("imposedCategory") {
                        if s == "A" { "E" } else { "A" }.to_string()
                    } else if path.ends_with(".action") {
                        if s == "Permanent" { "Imposed" } else { "Permanent" }.to_string()
                    } else {
                        format!("{s}-x")
                    };
                    serde_json::Value::String(alt)
                }
                _ => continue,
            };
            if !set_json_at_path(&mut tree, path, next) {
                continue;
            }
            let Ok(trial) = serde_json::from_value::<En1996Snapshot>(tree) else { continue };
            let report = evaluate(&trial);
            if sig(&report) == base_sig {
                unchanged.push(path.clone());
            }
        }
        unchanged
    }
    let scopes = [
        ("compliant", En1996Snapshot::compliant_clay_wall()),
        ("openings", En1996Snapshot::opening_wall_example()),
        ("basement", En1996Snapshot::basement_wall_example()),
        ("concentrated", En1996Snapshot::concentrated_load_example()),
        ("reinforced", En1996Snapshot::reinforced_wall_example()),
    ];
    let unchanged: Vec<_> = scopes.iter().map(|(name, doc)| (*name, perturb_doc(doc))).filter(|(_, leaves)| !leaves.is_empty()).collect();
    assert!(unchanged.is_empty(), "perturbations with no check change: {unchanged:?}");
}

fn set_json_at_path(root: &mut serde_json::Value, path: &str, value: serde_json::Value) -> bool {
    let mut cur = root;
    let parts: Vec<&str> = path.split('.').collect();
    for (i, part) in parts.iter().enumerate() {
        let last = i + 1 == parts.len();
        if let Some((name, idx_s)) = part.split_once('[') {
            let idx: usize = idx_s.trim_end_matches(']').parse().unwrap_or(usize::MAX);
            if !name.is_empty() {
                cur = match cur.get_mut(name) {
                    Some(v) => v,
                    None => return false,
                };
            }
            cur = match cur.as_array_mut().and_then(|a| a.get_mut(idx)) {
                Some(v) => v,
                None => return false,
            };
            if last {
                *cur = value;
                return true;
            }
        } else if last {
            match cur.as_object_mut() {
                Some(map) => {
                    map.insert((*part).to_string(), value);
                    return true;
                }
                None => return false,
            }
        } else {
            cur = match cur.get_mut(*part) {
                Some(v) => v,
                None => return false,
            };
        }
    }
    false
}

#[test]
fn committed_dsl_pack_assets_parse_and_assert_verdicts() {
    let root = family_any_dir().join("🖼️assets");
    for (folder, expect_failures) in [("🧱️loadbearing-wall", false), ("❌️multi-fail-masonry", true)] {
        let dir = root.join(folder).join(folder);
        let dsl = std::fs::read_to_string(dir.join("🗣️.dsl.semio"))
            .unwrap_or_else(|e| panic!("missing committed DSL at {}: {e}", dir.display()));
        let pack = std::fs::read(dir.join("🎒️.pack.semio"))
            .unwrap_or_else(|e| panic!("missing committed pack at {}: {e}", dir.display()));
        let parsed = parse_dsl(&dsl).expect("parse DSL");
        let from_pack = <En1996Snapshot as pack::snapshot::ArtifactPack>::decode_pack(&pack).expect("decode pack");
        assert_eq!(parsed.walls.len(), from_pack.walls.len(), "{folder}");
        let report = evaluate_building(parsed.annex, parsed.masonry_class, parsed.design_situation, parsed.reliability_class, parsed.storeys, &parsed.walls);
        assert_eq!(report.failing().next().is_some(), expect_failures, "{folder}");
        if expect_failures {
            assert!(report.summary.fail >= 2, "{folder}");
        }
    }
}

#[test]
fn mutation_and_check_labels_differ_en_de() {
    fn numbers_only(s: &str) -> bool {
        !s.is_empty()
            && s.chars().all(|c| {
                c.is_ascii_digit()
                    || c.is_whitespace()
                    || matches!(c, '.' | ',' | '-' | '+' | '=' | '≤' | '≥' | '(' | ')' | '/' | '°' | '×' | '·' | ':' | ';')
            })
    }
    fn assert_pair(en: &str, de: &str, ctx: &str) {
        if en == de && !numbers_only(en) {
            panic!("identical en/de for {ctx}: {en:?}");
        }
    }
    let mut_root = family_any_dir().join("🧬️schema/🧬️mutations");
    let needle = "LocalizedLabel::native(";
    for entry in std::fs::read_dir(&mut_root).expect("mutations dir") {
        let entry = entry.expect("entry");
        let rs = entry.path().join("🦀️.rs");
        if !rs.is_file() {
            continue;
        }
        let text = std::fs::read_to_string(&rs).expect("read mutation");
        let mut from = 0usize;
        while let Some(rel) = text[from..].find(needle) {
            let start = from + rel + needle.len();
            let bytes = text.as_bytes();
            if start >= bytes.len() || bytes[start] != b'"' {
                from = start;
                continue;
            }
            let en_start = start + 1;
            let Some(en_rel) = text[en_start..].find('"') else { break };
            let en = &text[en_start..en_start + en_rel];
            let mid = en_start + en_rel + 1;
            let Some(de_open_rel) = text[mid..].find('"') else { break };
            let de_start = mid + de_open_rel + 1;
            let Some(de_rel) = text[de_start..].find('"') else { break };
            let de = &text[de_start..de_start + de_rel];
            assert_pair(en, de, entry.file_name().to_string_lossy().as_ref());
            from = de_start + de_rel + 1;
        }
    }
    let doc = En1996Snapshot::compliant_clay_wall();
    let report = evaluate_building(doc.annex, doc.masonry_class, doc.design_situation, doc.reliability_class, doc.storeys, &doc.walls);
    for c in &report.checks {
        assert_pair(&c.title.en, &c.title.de, &format!("title {}", c.id));
        let formula = c.explanation.en.split_ascii_whitespace().next().is_some_and(|token| token.contains('_') && token.contains('='));
        if !formula {
            assert_pair(&c.explanation.en, &c.explanation.de, &format!("explanation {}", c.id));
        }
    }
}

/// 🔟️ Every title, reason and remedy of the example reports writes the comma in German and the point in English.
#[test]
fn the_numbers_of_every_check_have_the_decimal_sign_of_their_language() {
    let documents = [En1996Snapshot::compliant_clay_wall(), En1996Snapshot::noncompliant_multi_fail(), En1996Snapshot::opening_wall_example(), En1996Snapshot::basement_wall_example(), En1996Snapshot::concentrated_load_example(), En1996Snapshot::reinforced_wall_example(), En1996Snapshot::members_wall_example(), En1996Snapshot::bracing_walls_example(), En1996Snapshot::full_showcase()];
    let mut wrong = Vec::new();
    for check in documents.iter().flat_map(|document| evaluate(document).checks) {
        for text in [&check.title, &check.explanation].into_iter().chain(check.remedies.iter().map(|remedy| &remedy.action)) {
            wrong.extend(decimal_comma::misprint(&check.id, &text.en, &text.de));
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// 🧮️ A unit whose declared reads leave out a document-wide choice keeps its rows when that choice changes, so no edit of one leaves an old verdict standing.
#[test]
fn every_unit_declares_the_document_choices_it_reads() {
    use semio_s_artifact_norm_en1996_schema::checks::masonry::En1996Units;
    use semio_s_plugin_norm_compliance::incremental_evaluation::UnitSource;
    let changes: [(&str, Vec<fn(&mut En1996Snapshot)>); 5] = [
        ("annex", vec![|d| d.annex = AnnexChoice::En, |d| d.annex = AnnexChoice::De]),
        ("masonryClass", vec![|d| d.masonry_class = MasonryClass::Class1, |d| d.masonry_class = MasonryClass::Class5]),
        ("designSituation", vec![|d| d.design_situation = DesignSituation::Persistent, |d| d.design_situation = DesignSituation::Accidental]),
        ("storeys", vec![|d| d.storeys = 1, |d| d.storeys = 9]),
        ("reliabilityClass", vec![|d| d.reliability_class = ReliabilityClass::RC1, |d| d.reliability_class = ReliabilityClass::RC3]),
    ];
    let (mut undeclared, mut moved) = (std::collections::BTreeSet::new(), std::collections::BTreeSet::new());
    for document in [En1996Snapshot::noncompliant_multi_fail(), En1996Snapshot::bracing_walls_example(), En1996Snapshot::full_showcase()] {
        for unit in En1996Units::units(&document) {
            let rows = unit.execute(&document);
            for (path, edits) in &changes {
                for edit in edits {
                    let mut changed = document.clone();
                    edit(&mut changed);
                    if unit.execute(&changed) != rows {
                        moved.insert(*path);
                        if !unit.reads.covers(path) {
                            undeclared.insert(format!("{:?} reads {path}", unit.id));
                        }
                    }
                }
            }
        }
    }
    assert!(undeclared.is_empty(), "{undeclared:#?}");
    assert!(moved.contains("reliabilityClass") && moved.contains("masonryClass"), "{moved:?}");
}

/// 🪨️ A reason says once that its basis is unverified, and never prints a stored choice instead of its label.
#[test]
fn a_reason_names_its_open_basis_once_and_every_choice_by_its_label() {
    use semio_s_artifact_norm_en1996_model::{ExposureClass, MortarType};
    let mut documents = vec![En1996Snapshot::compliant_clay_wall(), En1996Snapshot::noncompliant_multi_fail(), En1996Snapshot::members_wall_example(), En1996Snapshot::reinforced_wall_example(), En1996Snapshot::full_showcase()];
    for exposure in [ExposureClass::Mx1, ExposureClass::Mx2, ExposureClass::Mx3, ExposureClass::Mx4, ExposureClass::Mx5] {
        documents.push(En1996Snapshot::compliant_clay_wall());
        documents.last_mut().expect("document").walls[0].exposure = exposure;
    }
    for mortar in [MortarType::GeneralPurpose, MortarType::ThinLayer, MortarType::Lightweight] {
        documents.push(En1996Snapshot::compliant_clay_wall());
        documents.last_mut().expect("document").walls[0].mortar_type = mortar;
    }
    let (mut named, mut wrong) = (std::collections::BTreeSet::new(), Vec::new());
    for check in documents.iter().flat_map(|document| evaluate(document).checks) {
        let (en, de) = (&check.explanation.en, &check.explanation.de);
        if en.matches("Unverified").count() > 1 || de.matches("Ungeprüfte").count() > 1 || ["Mx1", "Mx2", "Mx3", "Mx4", "Mx5", "GeneralPurpose", "ThinLayer", "Lightweight."].iter().any(|raw| en.contains(raw) || de.contains(raw)) {
            wrong.push(format!("{}: {en} / {de}", check.id));
        }
        named.extend(["MX1 trocken", "MX3 nass und Frost-Tau", "Normalmörtel", "Dünnbettmörtel", "Leichtmörtel"].into_iter().filter(|label| de.contains(label)));
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
    assert_eq!(named.len(), 5, "{named:?}");
}

#[test]
fn typed_diff_and_snapshot_facets_have_no_unknown() {
    let schema = family_any_dir().join("🧬️schema");
    let files = [
        "🔺️diff/🟦️.ts",
        "📸️snapshot/🟦️.ts",
        "🧬️mutations/🟦️.ts",
        "🟦️.ts",
    ];
    let mut bad = Vec::new();
    for rel in files {
        let path = schema.join(rel);
        let text = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("read {}: {e}", path.display()));
        for needle in ["unknown[]", "Record<string, unknown>", "Record<string,unknown>", "_placeholder"] {
            if text.contains(needle) {
                bad.push(format!("{rel} contains {needle}"));
            }
        }
        if rel.ends_with("🔺️diff/🟦️.ts") || rel.ends_with("📸️snapshot/🟦️.ts") {
            for line in text.lines() {
                let trimmed = line.trim();
                if trimmed.starts_with("//") || trimmed.starts_with("*") || trimmed.starts_with("import") {
                    continue;
                }
                if trimmed.contains(": unknown") || trimmed.contains("?: unknown") {
                    bad.push(format!("{rel} line uses bare unknown: {trimmed}"));
                }
            }
        }
    }
    let snap = std::fs::read_to_string(schema.join("📸️snapshot/🟦️.ts")).expect("snapshot ts");
    for field in [
        "MasonryWall",
        "WallOpening",
        "WallLoadCase",
        "ConcentratedLoad",
        "slabSpanM",
        "mortarStrengthPa",
        "isBasement",
        "openings",
        "concentrated",
    ] {
        assert!(snap.contains(field), "snapshot TS missing {field}");
    }
    let diff = std::fs::read_to_string(schema.join("🔺️diff/🟦️.ts")).expect("diff ts");
    assert!(diff.contains("MasonryWall"), "diff TS must type walls via MasonryWall");
    assert!(!diff.contains("unknown[]"), "diff TS still has unknown[]");
    assert!(bad.is_empty(), "facet parity failures: {bad:?}");
}

#[test]
fn rho_n_four_sided_less_than_two() {
    assert!(rho_n(4, 0.75, 2.75, 5.0) < rho_n(2, 0.75, 2.75, 5.0));
}

#[test]
fn duplicate_wall_id_fails_integrity() {
    let mut doc = En1996Snapshot::compliant_clay_wall();
    let mut dup = doc.walls[0].clone();
    dup.id = doc.walls[0].id.clone();
    dup.label_en = "Duplicate wall".into();
    dup.label_de = "Doppelte Wand".into();
    doc.walls.push(dup);
    let report = evaluate_building(doc.annex, doc.masonry_class, doc.design_situation, doc.reliability_class, doc.storeys, &doc.walls);
    let c = report
        .checks
        .iter()
        .find(|c| c.id.contains("integrity.duplicate.walls"))
        .expect("duplicate wall integrity check");
    assert!(matches!(c.status, CheckStatus::Fail), "expected Fail, got {:?}", c.status);
    assert_ne!(c.explanation.en, c.explanation.de);
    assert!(c.explanation.en.contains("Duplicate") || c.explanation.en.contains("duplicate"));
    assert!(c.explanation.de.contains("Doppelte") || c.explanation.de.contains("eindeutig"));
    assert!(c.remedies.iter().any(|r| !r.options.is_empty()));
}

#[test]
fn duplicate_load_case_opening_and_concentrated_ids_fail_integrity() {
    let mut doc = En1996Snapshot::opening_wall_example();
    let wall = &mut doc.walls[0];
    let mut dup_lc = wall.load_cases[0].clone();
    dup_lc.id = wall.load_cases[0].id.clone();
    wall.load_cases.push(dup_lc);
    let mut dup_op = wall.openings[0].clone();
    dup_op.id = wall.openings[0].id.clone();
    wall.openings.push(dup_op);
    wall.load_cases[0].concentrated = vec![
        semio_s_artifact_norm_en1996_model::ConcentratedLoad {
            id: "point-a".into(),
            force_n: 10_000.0,
            bearing_area_m2: 0.04,
            bearing_length_m: 0.20,
            distance_a1_m: 0.0,
            position_m: 1.0,
            action: semio_s_artifact_norm_en1996_model::ConcentratedAction::Permanent,
        },
        semio_s_artifact_norm_en1996_model::ConcentratedLoad {
            id: "point-a".into(),
            force_n: 5_000.0,
            bearing_area_m2: 0.02,
            bearing_length_m: 0.15,
            distance_a1_m: 0.0,
            position_m: 2.0,
            action: semio_s_artifact_norm_en1996_model::ConcentratedAction::Permanent,
        },
    ];
    let report = evaluate_building(doc.annex, doc.masonry_class, doc.design_situation, doc.reliability_class, doc.storeys, &doc.walls);
    for needle in ["integrity.duplicate.loadCases", "integrity.duplicate.openings", "integrity.duplicate.concentrated"] {
        let c = report.checks.iter().find(|c| c.id.contains(needle)).unwrap_or_else(|| panic!("missing {needle}"));
        assert!(matches!(c.status, CheckStatus::Fail), "{needle} status {:?}", c.status);
        assert_ne!(c.explanation.en, c.explanation.de);
    }
}

#[test]
fn perturb_wall_id_to_duplicate_changes_integrity_signature() {
    fn sig(report: &CheckReport) -> Vec<(String, String, i64, i64, i64)> {
        report
            .checks
            .iter()
            .map(|c| {
                (
                    c.id.clone(),
                    format!("{:?}", c.status),
                    (c.computed.value * 1e3).round() as i64,
                    (c.limit.value * 1e3).round() as i64,
                    (c.utilization * 1e9).round() as i64,
                )
            })
            .collect()
    }
    let base = En1996Snapshot::compliant_clay_wall();
    let base_report = evaluate_building(base.annex, base.masonry_class, base.design_situation, base.reliability_class, base.storeys, &base.walls);
    let base_sig = sig(&base_report);
    let mut perturbed = base.clone();
    let mut dup = perturbed.walls[0].clone();
    dup.id = perturbed.walls[0].id.clone();
    dup.label_en = "Perturbed duplicate".into();
    dup.label_de = "Gestörtes Duplikat".into();
    perturbed.walls.push(dup);
    let after = evaluate_building(
        perturbed.annex,
        perturbed.masonry_class,
        perturbed.design_situation,
        perturbed.reliability_class, perturbed.storeys,
        &perturbed.walls,
    );
    let after_sig = sig(&after);
    assert_ne!(base_sig, after_sig, "duplicating wall id must change (id, status, computed, limit, utilization)");
    let integrity = after
        .checks
        .iter()
        .find(|c| c.id.contains("integrity.duplicate.walls"))
        .expect("integrity check after duplicate");
    assert!(matches!(integrity.status, CheckStatus::Fail));
    let before_has = base_report.checks.iter().any(|c| c.id.contains("integrity.duplicate.walls"));
    assert!(!before_has, "compliant snapshot must not emit duplicate-wall integrity fail");
}

#[test]
fn annex_switch_reads_the_registry_and_changes_only_the_expected_values() {
    assert_eq!((MasonryClass::Class3.gamma_m_en(), MasonryClass::Class3.gamma_m_de(false)), (2.0, 1.7));
    assert_eq!((MasonryClass::Class5.gamma_m_en(), MasonryClass::Class5.gamma_m_de(false)), (2.5, 2.0));
    assert_eq!(MasonryClass::Class1.gamma_m_en(), MasonryClass::Class1.gamma_m_de(false));
    assert_eq!(MasonryClass::Class4.gamma_m_de(true), 1.3);
}

#[test]
fn the_in_plane_shear_and_moment_of_the_wall_enter_the_shear_check() {
    let mut doc = semio_s_artifact_norm_en1996_model::En1996Snapshot::compliant_clay_wall();
    let utilisation = |doc: &semio_s_artifact_norm_en1996_model::En1996Snapshot| {
        let report = evaluate_building(doc.annex, doc.masonry_class, doc.design_situation, doc.reliability_class, doc.storeys, &doc.walls);
        report.checks.iter().find(|c| c.id.starts_with("en1996.6.2.shear.")).unwrap().utilization
    };
    let base = utilisation(&doc);
    doc.walls[0].in_plane_shear_n = 15_000.0;
    let with_shear = utilisation(&doc);
    assert!(with_shear > base, "{with_shear} {base}");
    doc.walls[0].in_plane_moment_nm = 2_000_000.0;
    assert!(utilisation(&doc) > with_shear);
}

#[test]
fn reliability_class_rc3_raises_the_governing_design_effect_by_k_fi() {
    for annex in [AnnexChoice::De, AnnexChoice::En] {
        let doc = En1996Snapshot { annex, ..En1996Snapshot::compliant_clay_wall() };
        let wall = &doc.walls[0];
        let lc = &wall.load_cases[0];
        let k_fi = ReliabilityClass::RC3.k_fi(annex);
        assert!((k_fi - 1.1).abs() < 1e-9, "registry K_FI of RC3 (unverified) is {k_fi}");
        let rc2 = design_effects(annex, wall, lc, doc.design_situation, ReliabilityClass::RC2);
        let rc3 = design_effects(annex, wall, lc, doc.design_situation, ReliabilityClass::RC3);
        let ratio = governing_compression(annex, wall, lc, &rc3).n_bot / governing_compression(annex, wall, lc, &rc2).n_bot;
        assert!((ratio - k_fi / ReliabilityClass::RC2.k_fi(annex)).abs() < 1e-9, "N_bot ratio {ratio}");
    }
}

#[test]
fn reliability_class_of_the_document_reaches_the_evaluation() {
    let rc2 = En1996Snapshot::compliant_clay_wall();
    let rc3 = En1996Snapshot { reliability_class: ReliabilityClass::RC3, ..rc2.clone() };
    let utilisation = |doc: &En1996Snapshot| {
        evaluate_building(doc.annex, doc.masonry_class, doc.design_situation, doc.reliability_class, doc.storeys, &doc.walls)
            .checks
            .iter()
            .find(|c| c.id.starts_with("en1996.6.1.2.compression."))
            .expect("wall compression check")
            .utilization
    };
    assert!(utilisation(&rc3) > utilisation(&rc2));
}

/// 🏗️ Only an accidental situation takes the smaller partial factor of the German annex: a transient or seismic one, for which no smaller factor is confirmed in the standard, takes the factor of the masonry class, for the document and for a load case.
#[test]
fn only_an_accidental_situation_takes_the_smaller_partial_factor() {
    for annex in [AnnexChoice::En, AnnexChoice::De] {
        for class in [MasonryClass::Class1, MasonryClass::Class2, MasonryClass::Class3, MasonryClass::Class4, MasonryClass::Class5] {
            let factor = |situation| {
                let params = AnnexParams::for_document(annex, class, situation);
                (params.gamma_m().to_bits(), params.gamma_m_ndp())
            };
            let persistent = factor(DesignSituation::Persistent);
            assert_eq!(persistent.1, class.gamma_m_id());
            assert_eq!((factor(DesignSituation::Transient), factor(DesignSituation::Seismic)), (persistent, persistent));
        }
        let accidental = AnnexParams::for_document(annex, MasonryClass::Class4, DesignSituation::Accidental).gamma_m();
        assert!((accidental - if annex == AnnexChoice::De { 1.3 } else { 2.2 }).abs() < 1e-12, "{accidental}");
    }
    let rows = |document: DesignSituation, load_case: LoadCaseSituation| {
        let mut doc = En1996Snapshot::compliant_clay_wall();
        doc.annex = AnnexChoice::De;
        doc.design_situation = document;
        doc.walls[0].load_cases.iter_mut().for_each(|lc| lc.design_situation = load_case);
        evaluate(&doc).checks.iter().filter(|check| check.id.starts_with("en1996.6.") || check.id.starts_with("en1996.3.")).map(|check| (check.id.clone(), check.utilization.to_bits())).collect::<Vec<_>>()
    };
    let persistent = rows(DesignSituation::Persistent, LoadCaseSituation::Persistent);
    assert!(!persistent.is_empty());
    assert_eq!(rows(DesignSituation::Transient, LoadCaseSituation::Persistent), persistent);
    assert_eq!(rows(DesignSituation::Persistent, LoadCaseSituation::Transient), persistent);
    assert_eq!(rows(DesignSituation::Seismic, LoadCaseSituation::Persistent), persistent);
    assert_ne!(rows(DesignSituation::Accidental, LoadCaseSituation::Persistent), persistent);
}

/// 🌍️ A seismic load case with a concentrated load: the resistance takes the class factor 1.5 instead of 1.3, so the utilisation is that of the accidental situation times 1.5/1.3; both are short, so neither takes the factor for long-term loads.
#[test]
fn a_seismic_load_case_takes_the_class_factor_in_the_wall_check() {
    let utilisation = |situation: LoadCaseSituation| {
        let mut doc = wall_with_beam(100_000.0, ConcentratedAction::Permanent);
        doc.annex = AnnexChoice::De;
        doc.masonry_class = MasonryClass::Class1;
        doc.walls[0].load_cases[0].design_situation = situation;
        first_check(&evaluate(&doc), "en1996.6.1.3.concentrated.").utilization
    };
    assert!((utilisation(LoadCaseSituation::Seismic) / utilisation(LoadCaseSituation::Accidental) - 1.5 / 1.3).abs() < 1e-9);
}

fn wall_with_beam(force_n: f64, action: ConcentratedAction) -> En1996Snapshot {
    let mut doc = En1996Snapshot::concentrated_load_example();
    let lc = &mut doc.walls[0].load_cases[0];
    lc.concentrated.truncate(1);
    lc.concentrated[0].force_n = force_n;
    lc.concentrated[0].action = action;
    doc
}

fn first_check<'a>(report: &'a CheckReport, prefix: &str) -> &'a semio_s_plugin_norm_compliance::CheckResult {
    report.checks.iter().find(|c| c.id.starts_with(prefix)).unwrap_or_else(|| panic!("missing {prefix}"))
}

#[test]
fn the_action_type_of_a_concentrated_load_sets_its_design_factor() {
    let situations = [(LoadCaseSituation::Persistent, [1.35, 1.5, 1.5]), (LoadCaseSituation::Accidental, [1.0, 0.5, 0.2]), (LoadCaseSituation::Seismic, [1.0, 0.3, 0.0])];
    for (situation, factors) in situations {
        for (action, factor) in [ConcentratedAction::Permanent, ConcentratedAction::Imposed, ConcentratedAction::Snow].into_iter().zip(factors) {
            let mut doc = wall_with_beam(10_000.0, action);
            doc.walls[0].load_cases[0].design_situation = situation;
            doc.walls[0].load_cases[0].imposed_category = ImposedCategory::A;
            let demand = first_check(&evaluate(&doc), "en1996.6.1.3.concentrated.").computed.value;
            assert!((demand - factor * 10_000.0).abs() < 1e-6, "{situation:?} {action:?}: {demand}");
        }
    }
}

#[test]
fn a_lifting_beam_fails_the_bearing_and_the_compression_of_the_wall() {
    let mut doc = wall_with_beam(-50_000.0, ConcentratedAction::Imposed);
    doc.walls[0].load_cases[0].g_k_slab_n = 10_000.0;
    let effects = design_effects(doc.annex, &doc.walls[0], &doc.walls[0].load_cases[0], doc.design_situation, doc.reliability_class);
    for (n_top, set) in [(10_000.0 - 1.5 * 50_000.0, "strength"), (0.9 * 10_000.0 - 1.5 * 50_000.0, "equilibrium")] {
        assert!(effects.iter().any(|e| (e.n_top - n_top).abs() < 1e-6), "{set}: {effects:?}");
    }
    let report = evaluate(&doc);
    for prefix in ["en1996.6.1.3.concentrated.", "en1996.6.1.2.compression."] {
        let check = first_check(&report, prefix);
        assert_eq!(check.status, CheckStatus::Fail, "{prefix}");
        assert!(!check.remedies.is_empty(), "{prefix}");
    }
}

#[test]
fn variable_actions_take_the_combination_factors_of_their_own_category() {
    let mut doc = En1996Snapshot::compliant_clay_wall();
    let lc = &mut doc.walls[0].load_cases[0];
    (lc.g_k_slab_n, lc.q_k_imposed_pa, lc.q_k_snow_pa, lc.tributary_area_m2, lc.q_p_wind_pa, lc.h_k_earth_n) = (100_000.0, 2_000.0, 1_000.0, 10.0, 0.0, 8_000.0);
    lc.imposed_category = ImposedCategory::E;
    for (situation, imposed_leading, snow_leading, v) in [
        (LoadCaseSituation::Persistent, 135_000.0 + 1.5 * (20_000.0 + 0.5 * 10_000.0), 135_000.0 + 1.5 * (20_000.0 + 10_000.0), 12_000.0),
        (LoadCaseSituation::Accidental, 100_000.0 + 0.9 * 20_000.0, 100_000.0 + 0.2 * 10_000.0 + 0.8 * 20_000.0, 8_000.0),
        (LoadCaseSituation::Seismic, 100_000.0 + 0.8 * 20_000.0, 100_000.0 + 0.8 * 20_000.0, 8_000.0),
    ] {
        doc.walls[0].load_cases[0].design_situation = situation;
        let effects = design_effects(doc.annex, &doc.walls[0], &doc.walls[0].load_cases[0], doc.design_situation, ReliabilityClass::RC2);
        for (effect, n_top) in effects.iter().zip([imposed_leading, snow_leading, 100_000.0]) {
            assert!((effect.n_top - n_top).abs() < 1e-6, "{situation:?}: {} against {n_top}", effect.n_top);
            assert!((effect.v - v).abs() < 1e-6, "{situation:?}: earth pressure stays in every combination, {}", effect.v);
        }
    }
}

#[test]
fn the_sign_of_the_in_plane_actions_and_of_the_wind_coefficient_does_not_change_the_verdict() {
    let mut doc = En1996Snapshot::compliant_clay_wall();
    let wall = &mut doc.walls[0];
    wall.wall_type = WallType::Shear;
    (wall.in_plane_shear_n, wall.in_plane_moment_nm) = (40_000.0, 60_000.0);
    (wall.load_cases[0].q_p_wind_pa, wall.load_cases[0].c_pe, wall.load_cases[0].h_k_earth_n) = (900.0, 0.8, 5_000.0);
    let mut mirrored = doc.clone();
    let wall = &mut mirrored.walls[0];
    (wall.in_plane_shear_n, wall.in_plane_moment_nm) = (-40_000.0, -60_000.0);
    wall.load_cases[0].c_pe = -0.8;
    let verdicts = |doc: &En1996Snapshot| evaluate(doc).checks.iter().map(|c| (c.id.clone(), c.status, c.utilization)).collect::<Vec<_>>();
    assert_eq!(verdicts(&doc), verdicts(&mirrored));
    assert!(verdicts(&mirrored).iter().any(|(id, ..)| id.starts_with("en1996.m-20.")));
}

#[test]
fn the_fire_situation_takes_snow_with_the_leading_or_the_accompanying_factor() {
    let mut doc = En1996Snapshot::compliant_clay_wall();
    let lc = &mut doc.walls[0].load_cases[0];
    (lc.g_k_slab_n, lc.q_k_imposed_pa, lc.q_k_snow_pa, lc.tributary_area_m2) = (100_000.0, 500.0, 4_000.0, 10.0);
    lc.imposed_category = ImposedCategory::A;
    let snow_leading = 0.2 * 40_000.0 + 0.3 * 5_000.0;
    let bare = fire_force_n(doc.annex, &doc.walls[0]) - snow_leading;
    doc.walls[0].load_cases[0].q_k_snow_pa = 0.0;
    assert!((fire_force_n(doc.annex, &doc.walls[0]) - (bare + 0.5 * 5_000.0)).abs() < 1e-6);
}

#[test]
fn the_deep_beam_interaction_is_checked_at_the_least_and_the_largest_normal_force() {
    let mut doc = En1996Snapshot::reinforced_wall_example();
    let wall = &mut doc.walls[0];
    wall.in_plane_moment_nm = -50_000.0;
    wall.f_yd_pa = 435e6;
    wall.bars = vec![WallBar { id: "deep-1".into(), kind: BarKind::DeepBeam, diameter_m: 0.012, length_m: 3.0, spacing_m: 0.15 }];
    let report = evaluate(&doc);
    assert!(report.checks.iter().filter(|c| c.id.contains(".deep")).any(|c| c.id.contains(".deep.max-n")));
}

/// 🧮️ Runs the combination of the wall on the shared EN 1990 combination vectors: vertical effects as the force at the wall head, the uniform lateral load of a column as the wind. Left out are the serviceability situations and the accidental and seismic actions, which the wall model does not hold, and the least wind effect, which is always zero.
#[test]
fn the_wall_combination_reproduces_the_shared_combination_vectors() {
    use serde_json::Value;
    const VECTORS: &str = "📇️registry/🧮️combination-vectors/🧫️fixtures/🔣️.json";
    let path = manifest_dir!().ancestors().map(|dir| dir.join(VECTORS)).find(|path| path.is_file()).expect("combination vectors of the norm registry");
    let document: Value = serde_json::from_str(&std::fs::read_to_string(path).expect("readable vectors")).expect("JSON vectors");
    let list = |value: &Value| value.as_array().expect("list").clone();
    let text = |value: &Value| value.as_str().expect("text").to_owned();
    let number = |value: &Value| value.as_f64().unwrap_or(0.0);
    let mut compared = 0;
    let mut compare = |name: String, own: f64, wanted: &Value| {
        compared += 1;
        let wanted = wanted.as_f64().expect("expected value");
        assert!((own - wanted).abs() < 1e-6, "{name}: {own} against {wanted}");
    };
    for case in list(&document["cases"]) {
        let loads = list(&case["loads"]);
        let is_lateral = |load: &Value| case["system"]["kind"] == "column" && load["shape"]["kind"] == "uniform";
        let is_foreign = |load: &Value| load["class"] == "accidental" || load["class"] == "seismic";
        let mut sources: Vec<String> = Vec::new();
        for load in loads.iter().filter(|load| load["class"] == "variable" && !is_lateral(load)) {
            if !sources.contains(&text(&load["source"])) {
                sources.push(text(&load["source"]));
            }
        }
        assert!(sources.len() <= 2, "a wall holds two vertical variable actions");
        let psi_of = |load: Option<&Value>| load.map_or((0.0, 0.0, 0.0), |load| (number(&load["psi"][0]), number(&load["psi"][1]), number(&load["psi"][2])));
        for expected in list(&case["situations"]) {
            let key = text(&expected["situation"]);
            let situation = match key.as_str() {
                "fundamental" | "equilibrium" => DesignSituation::Persistent,
                "accidental" => DesignSituation::Accidental,
                "seismic" => DesignSituation::Seismic,
                _ => continue,
            };
            let exceptional = !matches!(situation, DesignSituation::Persistent);
            let partial = |name: &str| if exceptional { 1.0 } else { number(&document["factors"][key.as_str()][name]) };
            let by_source = |index: usize| combination_factors(psi_of(sources.get(index).and_then(|source| loads.iter().find(|load| load["source"] == source.as_str()))), situation);
            let factors = CombinationFactors {
                permanent_sup: partial("permanentSup"),
                permanent_inf: partial("permanentInf"),
                variable: partial("variable"),
                imposed: by_source(0),
                snow: by_source(1),
                wind: combination_factors(psi_of(loads.iter().find(|load| is_lateral(load))), situation),
            };
            let share = |effect: &Value, load: &Value| number(&effect["characteristic"][text(&load["id"]).as_str()]);
            let wind = |effect: &Value| loads.iter().filter(|load| is_lateral(load)).map(|load| share(effect, load)).sum::<f64>();
            let rows = |effect: &Value, wind_pa: f64| {
                let action = |chosen: &dyn Fn(&Value) -> bool, netted: bool| {
                    let mut parts: Vec<(String, f64)> = Vec::new();
                    for load in loads.iter().filter(|load| chosen(load)) {
                        let source = text(&load["source"]);
                        match parts.iter_mut().find(|(name, _)| netted && *name == source) {
                            Some((_, sum)) => *sum += share(effect, load),
                            None => parts.push((source, share(effect, load))),
                        }
                    }
                    VerticalAction { down: parts.iter().map(|(_, value)| value.max(0.0)).sum(), floor: 0.0, up: parts.iter().map(|(_, value)| (-value).max(0.0)).sum() }
                };
                let variable = |index: usize| action(&|load| load["class"] == "variable" && !is_lateral(load) && sources.get(index).is_some_and(|source| load["source"] == source.as_str()), false);
                let permanent = action(&|load| load["class"] == "permanent", key != "equilibrium");
                combine(&WallActions { permanent, imposed: variable(0), snow: variable(1), wind_pa, ..WallActions::default() }, &factors)
            };
            let held: Vec<Value> = list(&case["effects"]).into_iter().filter(|effect| !exceptional || loads.iter().filter(|load| is_foreign(load)).all(|load| share(effect, load) == 0.0)).collect();
            for effect in &held {
                let id = text(&effect["id"]);
                let name = format!("{}.{key}.{id}", text(&case["id"]));
                let wanted = &expected["effects"][id.as_str()];
                let lateral = wind(effect);
                let (largest, least) = if lateral != 0.0 {
                    (rows(effect, lateral).iter().map(|e| e.w_pa).fold(0.0, f64::max), 0.0)
                } else {
                    let forces: Vec<f64> = rows(effect, 0.0).iter().map(|e| e.n_top).collect();
                    (forces.iter().copied().fold(f64::NEG_INFINITY, f64::max), forces.iter().copied().fold(f64::INFINITY, f64::min))
                };
                compare(format!("{name}.max"), largest, &wanted["max"]["value"]);
                if lateral == 0.0 {
                    compare(format!("{name}.min"), least, &wanted["min"]["value"]);
                }
                if expected["utilisations"][id.as_str()].is_number() {
                    let resistance = &expected["resistances"][id.as_str()];
                    compare(format!("{name}.utilisation"), (largest / number(&resistance["positive"])).max(-least / number(&resistance["negative"])), &expected["utilisations"][id.as_str()]);
                }
            }
            for interaction in list(&case["interactions"]) {
                let id = text(&interaction["id"]);
                let weight = |effect: &Value| number(&interaction["weights"][text(&effect["id"]).as_str()]);
                let weighted: Vec<&Value> = held.iter().filter(|effect| weight(effect) != 0.0).collect();
                let (Some(axial), Some(bending)) = (weighted.iter().find(|effect| wind(effect) == 0.0), weighted.iter().find(|effect| wind(effect) != 0.0)) else { continue };
                let value = rows(axial, wind(bending)).iter().map(|e| weight(axial) * e.n_top + weight(bending) * e.w_pa).fold(f64::NEG_INFINITY, f64::max);
                compare(format!("{}.{key}.{id}", text(&case["id"])), value, &expected["interactions"][id.as_str()]["value"]);
            }
        }
    }
    assert_eq!(compared, 39, "values of the vectors that a wall holds");
}

#[test]
fn the_vertical_force_and_its_eccentricity_come_from_one_combination() {
    let mut doc = En1996Snapshot::compliant_clay_wall();
    let lc = &mut doc.walls[0].load_cases[0];
    (lc.g_k_slab_n, lc.q_k_imposed_pa, lc.q_k_snow_pa, lc.tributary_area_m2, lc.q_p_wind_pa, lc.c_pe, lc.h_k_earth_n) = (100_000.0, 2_000.0, 0.0, 10.0, 800.0, 1.0, 0.0);
    lc.imposed_category = ImposedCategory::A;
    let effects = design_effects(doc.annex, &doc.walls[0], &doc.walls[0].load_cases[0], doc.design_situation, ReliabilityClass::RC2);
    let pairs: Vec<(f64, f64)> = effects.iter().map(|e| (e.n_top, e.w_pa)).collect();
    let expected = [(135_000.0 + 1.5 * 20_000.0, 1.5 * 0.6 * 800.0), (135_000.0 + 1.5 * 0.7 * 20_000.0, 1.5 * 800.0), (100_000.0, 1.5 * 800.0)];
    assert_eq!(pairs.len(), expected.len(), "{pairs:?}");
    for (own, wanted) in pairs.iter().zip(expected) {
        assert!((own.0 - wanted.0).abs() < 1e-6 && (own.1 - wanted.1).abs() < 1e-6, "{own:?} against {wanted:?}");
    }
}

/// 📏️ The lower bounds and the upper bound of a count that the evaluation enforces are the bounds the snapshot schema declares, so a new bounded field cannot stay unguarded.
#[test]
fn the_input_bounds_are_the_bounds_of_the_snapshot_schema() {
    use std::collections::BTreeSet;
    let schema: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(family_any_dir().join("🧬️schema/📸️snapshot/🔣️.json")).expect("readable schema")).expect("JSON schema");
    let mut declared = BTreeSet::new();
    for (definition, body) in schema["$defs"].as_object().expect("definitions") {
        for (field, rule) in body["properties"].as_object().into_iter().flatten() {
            let bound = match (rule["type"].as_str(), rule["exclusiveMinimum"].as_f64(), rule["minimum"].as_f64(), rule["maximum"].as_f64()) {
                (Some("number"), Some(0.0), _, _) => Bound::AboveZero,
                (Some("number"), _, Some(0.0), _) => Bound::NotNegative,
                (Some("integer"), _, _, Some(limit)) if limit < f64::from(u8::MAX) => Bound::AtMost(limit),
                _ => continue,
            };
            declared.insert((definition.clone(), field.clone(), format!("{bound:?}")));
        }
    }
    let examples = [En1996Snapshot::members_wall_example(), En1996Snapshot::concentrated_load_example(), En1996Snapshot::opening_wall_example()];
    let enforced: BTreeSet<_> = examples
        .iter()
        .flat_map(|doc| doc.walls.iter().flat_map(wall_input_bounds).chain(doc.chases.iter().flat_map(chase_input_bounds)))
        .map(|bound| (bound.definition.to_owned(), bound.field.to_owned(), format!("{:?}", bound.bound)))
        .collect();
    assert_eq!(enforced, declared);
    assert_eq!(declared.len(), 66);
}

/// 📐️ A mutation bounds a field the way the snapshot schema does; fields that rows bound differently (`forceN`, `positionM`) are covered by [`every_mutation_refuses_a_value_outside_its_bound`].
#[test]
fn the_mutation_schemas_keep_the_bounds_of_the_snapshot_schema() {
    use std::collections::{BTreeMap, BTreeSet};
    let snapshot = json_at(&family_any_dir().join("🧬️schema/📸️snapshot/🔣️.json"));
    let bounds = |rule: &serde_json::Value| (rule["exclusiveMinimum"].as_f64() == Some(0.0), rule["minimum"].as_f64() == Some(0.0));
    let mut stated: BTreeMap<&str, BTreeSet<(bool, bool)>> = BTreeMap::new();
    for (field, rule) in snapshot["$defs"].as_object().expect("definitions").values().flat_map(|body| body["properties"].as_object().into_iter().flatten()) {
        stated.entry(field).or_default().insert(bounds(rule));
    }
    let mut compared = 0;
    for (kind, schema) in mutation_schemas() {
        for (name, rule) in schema["properties"].as_object().expect("payload fields").iter().filter(|(_, rule)| rule["type"] == "number") {
            let Some(tail) = name.strip_prefix("new").filter(|tail| !tail.is_empty()) else { continue };
            let field = format!("{}{}", tail[..1].to_lowercase(), &tail[1..]);
            if let Some(expected) = stated.get(field.as_str()).filter(|expected| expected.len() == 1) {
                compared += 1;
                assert_eq!(expected.first(), Some(&bounds(rule)), "{kind}: {name}");
            }
        }
    }
    assert_eq!(compared, 71);
}

/// 📄️ A committed JSON file.
fn json_at(path: &std::path::Path) -> serde_json::Value {
    serde_json::from_str(&std::fs::read_to_string(path).expect("readable file")).expect("JSON")
}

/// 🗂️ The committed payload schema of every mutation kind under its folder name.
fn mutation_schemas() -> Vec<(String, serde_json::Value)> {
    let folders = std::fs::read_dir(family_any_dir().join("🧬️schema/🧬️mutations")).expect("mutation folder").map(|entry| entry.expect("mutation entry"));
    let kinds = folders.map(|entry| (entry.file_name().to_string_lossy().into_owned(), entry.path().join("🧬️schema/🔣️.json"))).filter(|(_, path)| path.is_file());
    kinds.map(|(kind, path)| (kind, json_at(&path))).collect()
}

/// 🏷️ A bounded number is named as the editor names it; the remark on what 0 means stays with the editor.
#[test]
fn the_names_of_the_numbers_are_those_of_the_editor() {
    let lists = [("MasonryWall", "walls[]"), ("WallLoadCase", "walls[].loadCases[]"), ("ConcentratedLoad", "walls[].loadCases[].concentrated[]"), ("WallOpening", "walls[].openings[]"), ("WallPier", "walls[].piers[]"), ("WallLintel", "walls[].lintels[]"), ("WallTie", "walls[].ties[]"), ("WallPrestress", "walls[].prestress[]"), ("ConfinedElement", "walls[].confined[]"), ("ShearFlange", "walls[].flanges[]"), ("WallBar", "walls[].bars[]"), ("WallChase", "chases[]")];
    for (definition, field, en, de) in field_labels() {
        let (_, list) = lists.iter().find(|(name, _)| name == definition).unwrap_or_else(|| panic!("{definition}"));
        let shown = en1996_field_meta(&format!("{list}.{field}")).unwrap_or_else(|| panic!("{definition}.{field}")).label;
        let plain = |label: &str| label.split(" (0 = ").next().unwrap_or_default().to_owned();
        assert_eq!((plain(&shown.en), plain(&shown.de)), ((*en).to_owned(), (*de).to_owned()), "{definition}.{field}");
    }
    let showcase = En1996Snapshot::full_showcase();
    for bound in showcase.walls.iter().flat_map(wall_input_bounds).chain(showcase.chases.iter().flat_map(chase_input_bounds)) {
        assert_ne!(field_label(bound.definition, bound.field).0, "Value", "{}.{}", bound.definition, bound.field);
    }
}

/// 🙈️ No text of a check and no refusal of a mutation shows a reader the internal name of a field or a document path: titles, explanations, remedies and subjects, in English and German, of the stored documents and of empty, contradictory, unlinked, doubled and senseless ones.
#[test]
fn no_text_of_a_check_names_an_internal_field() {
    let names = field_names::internal_names();
    let base = serde_json::to_value(En1996Snapshot::full_showcase()).expect("showcase");
    let mut numbers = Vec::new();
    number_pointers(&base, String::new(), &mut numbers);
    let filled = |value: f64| {
        let mut document = base.clone();
        for (pointer, _) in numbers.iter().filter(|(pointer, _)| !["storeys", "supportSides", "fireReiMin"].iter().any(|whole| pointer.ends_with(whole))) {
            *document.pointer_mut(pointer).expect("a number") = value.into();
        }
        serde_json::from_value::<En1996Snapshot>(document).expect("document")
    };
    let changed = |change: fn(&mut MasonryWall)| {
        let mut document = En1996Snapshot::full_showcase();
        document.walls.iter_mut().for_each(change);
        document
    };
    let (mut english, mut unlinked, mut twice, mut empty) = (En1996Snapshot::full_showcase(), En1996Snapshot::full_showcase(), En1996Snapshot::full_showcase(), En1996Snapshot::full_showcase());
    english.annex = AnnexChoice::En;
    unlinked.chases.iter_mut().for_each(|chase| chase.wall_id = "gone".into());
    unlinked.movement_joints.iter_mut().for_each(|joint| joint.wall_id = "gone".into());
    twice.walls.push(twice.walls[0].clone());
    twice.walls.iter_mut().for_each(|wall| wall.load_cases.extend(wall.load_cases.first().cloned()));
    empty.walls.clear();
    let mut documents = vec![En1996Snapshot::full_showcase(), En1996Snapshot::noncompliant_multi_fail(), En1996Snapshot::members_wall_example(), En1996Snapshot::basement_wall_example(), english, unlinked, twice, empty, filled(0.0), filled(-1.0), filled(1.0e19)];
    documents.extend([
        changed(|wall| wall.support_sides = 1),
        changed(|wall| wall.support_sides = 9),
        changed(|wall| wall.fire_rei_min = 300),
        changed(|wall| wall.load_cases.clear()),
        changed(|wall| wall.cover_m = 5.0),
        changed(|wall| (wall.reinforced, wall.f_yd_pa) = (true, 0.0)),
        changed(|wall| (wall.is_basement, wall.soil_height_m) = (true, 0.0)),
        changed(|wall| (wall.is_basement, wall.soil_height_m) = (false, 1.0)),
        changed(|wall| wall.load_cases.iter_mut().for_each(|case| (case.c_pe, case.q_p_wind_pa, case.h_k_earth_n) = (0.0, 500.0, 5_000.0))),
        changed(|wall| wall.load_cases.iter_mut().for_each(|case| (case.q_k_imposed_pa, case.q_k_snow_pa, case.h_k_earth_n) = (0.0, 700.0, 0.0))),
    ]);
    for entry in std::fs::read_dir(family_any_dir().join("🧪️tests/🧫️fixtures/🚦️check-outcome")).expect("stored documents") {
        documents.push(serde_json::from_value(json_at(&entry.expect("a document").path().join("🔣️.json"))).expect("document"));
    }
    let (mut found, mut refusals) = (std::collections::BTreeSet::new(), 0);
    for document in &documents {
        for check in evaluate(document).checks {
            let copies = [&check.title, &check.explanation, &check.subject.label].into_iter().chain(check.remedies.iter().flat_map(|remedy| [&remedy.action, &remedy.target.label]));
            for text in copies.flat_map(|copy| [copy.en.as_str(), copy.de.as_str()]) {
                found.extend(field_names::internal_in(text, &names).into_iter().map(|name| format!("{}: {name} in {text}", check.id)));
            }
        }
        for text in document.walls.iter().flat_map(wall_input_bounds).chain(document.chases.iter().flat_map(chase_input_bounds)).filter_map(|bound| bound.refusal()) {
            refusals += 1;
            found.extend(field_names::internal_in(&text, &names).into_iter().map(|name| format!("{name} in {text}")));
        }
    }
    assert!(refusals > 50, "{refusals}");
    assert!(found.is_empty(), "{} texts:\n{}", found.len(), found.into_iter().take(40).collect::<Vec<_>>().join("\n"));
}

/// 🚫️ Every bounded number of every mutation payload, set outside its bound, is refused as `mutation.invariant` and leaves the document as it was.
#[test]
fn every_mutation_refuses_a_value_outside_its_bound() {
    use semio_s_artifact_norm_en1996_io::{apply_en1996_mutation, text::mutations::decode_en1996_mutation_json};
    let snapshot = json_at(&family_any_dir().join("🧬️schema/📸️snapshot/🔣️.json"));
    let refused = |rule: &serde_json::Value| -> &'static [f64] {
        match (rule["type"].as_str(), rule["exclusiveMinimum"].as_f64(), rule["minimum"].as_f64(), rule["maximum"].as_f64()) {
            (Some("number"), Some(0.0), _, _) => &[0.0, -1.0],
            (Some("number"), _, Some(0.0), _) => &[-1.0],
            (Some("integer"), _, _, Some(4.0)) => &[5.0, 255.0],
            _ => &[],
        }
    };
    let mut tried = 0;
    for (kind, schema) in mutation_schemas() {
        let folder = family_any_dir().join("🧪️tests/🧫️fixtures/🧬️mutations").join(&kind).join("✅apply");
        let committed = json_at(&folder.join("🔣️.mutation.json"));
        let base: En1996Snapshot = serde_json::from_value(json_at(&folder.join("🔣️.before.json"))).expect("before document");
        let (tag, payload) = committed.as_object().and_then(|tagged| tagged.iter().next()).expect("tagged mutation");
        let mut cases = Vec::new();
        for (name, rule) in schema["properties"].as_object().expect("payload fields") {
            cases.extend(refused(rule).iter().map(|value| (format!("/{tag}/{name}"), *value)));
            let row = rule["$ref"].as_str().and_then(|target| target.rsplit('/').next()).map(|definition| &snapshot["$defs"][definition]["properties"]);
            for (field, rule) in row.and_then(serde_json::Value::as_object).into_iter().flatten().filter(|(field, _)| payload[name].get(field.as_str()).is_some()) {
                cases.extend(refused(rule).iter().map(|value| (format!("/{tag}/{name}/{field}"), *value)));
            }
        }
        for (pointer, value) in cases {
            tried += 1;
            let mut changed = committed.clone();
            *changed.pointer_mut(&pointer).expect("payload field") = if value.fract() == 0.0 && value > 1.0 { (value as u8).into() } else { value.into() };
            let mutation = decode_en1996_mutation_json(&changed.to_string()).unwrap_or_else(|error| panic!("{pointer} = {value}: {error}"));
            let (after, messages) = apply_en1996_mutation(&base, &mutation).unwrap_or_else(|error| panic!("{pointer} = {value}: {error}"));
            assert_eq!(messages, ["Fatal:mutation.invariant"], "{pointer} = {value}");
            assert_eq!(after, base, "{pointer} = {value}");
        }
    }
    assert_eq!(tried, 202);
}

/// ➖️ A document that already holds a negative entry whose sign has no meaning fails under the name of that entry; the eccentric tendon stays open.
#[test]
fn a_negative_entry_without_a_meaningful_sign_fails_under_its_field_name() {
    let path = family_any_dir().join("🧪️tests/🧫️fixtures/🚦️check-outcome/negative-entries-fail/🔣️.json");
    let doc: En1996Snapshot = serde_json::from_value(json_at(&path)).expect("document");
    let inputs: Vec<_> = evaluate(&doc).checks.into_iter().filter(|check| check.id.starts_with("en1996.input.")).collect();
    let failed: Vec<_> = inputs.iter().filter(|check| check.status == CheckStatus::Fail).collect();
    assert_eq!(failed.len(), 16, "{:?}", failed.iter().map(|check| &check.id).collect::<Vec<_>>());
    for field in ["densityKgM3", "forceN", "hKEarthN", "levelM", "positionM", "qKImposedPa", "qKSnowPa", "qPWindPa", "supportSides"] {
        assert!(failed.iter().any(|check| check.id.split('.').nth(2) == Some(field) && names_field(check, field)), "{field}");
    }
    assert!(inputs.iter().any(|check| check.id == "en1996.input.eccentricityM.wall-confined.prestress.ps-1" && check.status == CheckStatus::UnverifiedBasis));
}

/// 🏷️ Whether the explanation names `field` in both languages, by the label of the editor or by the word or symbol the sentence uses for it.
fn names_field(check: &semio_s_plugin_norm_compliance::CheckResult, field: &str) -> bool {
    let word = match field {
        "fYdPa" => Some(("f_yd", "f_yd")),
        "cPe" => Some(("c_pe", "c_pe")),
        "coverM" => Some(("cover", "überdeckung")),
        "loadCases" => Some(("load case", "lastfall")),
        _ => None,
    };
    let labels = field_labels().iter().filter(|row| row.1 == field).map(|row| (row.2, row.3));
    let (en, de) = (check.explanation.en.to_lowercase(), check.explanation.de.to_lowercase());
    labels.chain(word).any(|(label_en, label_de)| en.contains(&label_en.to_lowercase()) && de.contains(&label_de.to_lowercase()))
}

/// 🚫️ The one result of a document that names a missing input, with the remedy at the field in both languages.
fn assert_missing(doc: &En1996Snapshot, id: &str, field: &str) {
    let report = evaluate(doc);
    let check = report.checks.iter().find(|c| c.id == id).unwrap_or_else(|| panic!("{id} is missing"));
    assert_eq!(check.status, CheckStatus::Fail, "{id}");
    assert!(names_field(check, field), "{id}: {:?}", check.explanation);
    assert!(check.remedies.iter().any(|r| r.target.path.ends_with(field) && !r.action.en.is_empty() && !r.action.de.is_empty() && r.action.en != r.action.de), "{id}: {:?}", check.remedies);
}

/// 🕳️ The check `id` is open and offers a remedy at `path`.
fn assert_open(doc: &En1996Snapshot, id: &str, path: &str) {
    let report = evaluate(doc);
    let row = report.checks.iter().find(|c| c.id == id).unwrap_or_else(|| panic!("{id} is missing"));
    assert_eq!((row.status, row.subject.path.as_str()), (CheckStatus::UnverifiedBasis, path), "{id}");
    assert!(row.explanation.en != row.explanation.de && row.remedies.iter().any(|r| r.target.path == path), "{id}");
}

fn status_of(doc: &En1996Snapshot, id: &str) -> Option<CheckStatus> {
    evaluate(doc).checks.iter().find(|c| c.id == id).map(|c| c.status)
}

#[test]
fn a_value_outside_the_schema_bounds_fails_under_its_field_name() {
    let clean = En1996Snapshot::compliant_clay_wall();
    assert!(evaluate(&clean).checks.iter().all(|c| !c.id.starts_with("en1996.input.")));
    let (wall, case) = (clean.walls[0].id.clone(), clean.walls[0].load_cases[0].id.clone());
    let changed = |change: fn(&mut En1996Snapshot)| {
        let mut doc = clean.clone();
        change(&mut doc);
        doc
    };
    assert_missing(&changed(|d| d.walls[0].load_cases[0].tributary_area_m2 = 0.0), &format!("en1996.input.tributaryAreaM2.{wall}.loadCases.{case}"), "tributaryAreaM2");
    assert_missing(&changed(|d| d.walls[0].load_cases[0].slab_span_m = 0.0), &format!("en1996.input.slabSpanM.{wall}.loadCases.{case}"), "slabSpanM");
    assert_missing(&changed(|d| d.walls[0].density_kg_m3 = 0.0), &format!("en1996.input.densityKgM3.{wall}"), "densityKgM3");
    assert_missing(&changed(|d| d.walls[0].height_m = 0.0), &format!("en1996.input.heightM.{wall}"), "heightM");
    assert_missing(&changed(|d| d.walls[0].cover_m = -0.01), &format!("en1996.input.coverM.{wall}"), "coverM");
    assert_missing(&changed(|d| d.walls[0].support_sides = 5), &format!("en1996.input.supportSides.{wall}"), "supportSides");
    assert_missing(&changed(|d| d.walls[0].support_sides = u8::MAX), &format!("en1996.input.supportSides.{wall}"), "supportSides");
    let mut chased = En1996Snapshot::members_wall_example();
    chased.chases[0].depth_m = 0.0;
    assert_missing(&chased, "en1996.input.depthM.chases.chase-1", "depthM");
}

/// 🧱️ A wall held on fewer than two edges is never proven for a lateral load: the held edges stay open, without a load nothing is asked.
#[test]
fn a_free_standing_wall_is_open_under_lateral_load() {
    let id = |doc: &En1996Snapshot| format!("en1996.input.supportSides.{}", doc.walls[0].id);
    for sides in 0..=4 {
        let mut doc = En1996Snapshot::compliant_clay_wall();
        doc.walls[0].support_sides = sides;
        for lc in &mut doc.walls[0].load_cases {
            (lc.q_p_wind_pa, lc.c_pe, lc.h_k_earth_n) = (0.0, 0.0, 0.0);
        }
        assert_eq!(status_of(&doc, &id(&doc)), None, "{sides}");
        (doc.walls[0].load_cases[0].q_p_wind_pa, doc.walls[0].load_cases[0].c_pe) = (800.0, 0.8);
        assert_eq!(status_of(&doc, &id(&doc)), (sides < 2).then_some(CheckStatus::UnverifiedBasis), "{sides}");
    }
}

#[test]
fn a_basement_wall_without_soil_and_earth_force_fails_and_either_input_carries_the_demand() {
    let by_force = En1996Snapshot::basement_wall_example();
    let mut none = by_force.clone();
    none.walls[0].load_cases[0].h_k_earth_n = 0.0;
    assert_missing(&none, "en1996.3.basement.wall-basement", "soilHeightM");
    assert_eq!(status_of(&by_force, "en1996.m-34.input.wall-basement.soil"), Some(CheckStatus::NotApplicable));
    let mut by_soil = none.clone();
    by_soil.walls[0].soil_height_m = 1.8;
    assert_ne!(status_of(&by_soil, "en1996.3.basement.wall-basement"), Some(CheckStatus::Fail));
    assert!(evaluate(&by_soil).checks.iter().any(|c| c.id == "en1996.m-34.n-min.wall-basement.soil" && c.computed.value > 0.0));
}

#[test]
fn retained_soil_on_a_wall_that_is_not_a_basement_wall_is_never_dropped() {
    let mut doc = En1996Snapshot::compliant_clay_wall();
    doc.walls[0].soil_height_m = 1.2;
    let id = format!("en1996.m-34.input.{}.soil", doc.walls[0].id);
    assert_missing(&doc, &id, "soilHeightM");
    doc.walls[0].load_cases[0].h_k_earth_n = 5_000.0;
    assert_eq!(status_of(&doc, &id), Some(CheckStatus::NotApplicable));
}

#[test]
fn a_wind_pressure_without_its_coefficient_fails() {
    let mut doc = En1996Snapshot::compliant_clay_wall();
    let id = format!("en1996.input.cPe.{}.loadCases.{}", doc.walls[0].id, doc.walls[0].load_cases[0].id);
    (doc.walls[0].load_cases[0].q_p_wind_pa, doc.walls[0].load_cases[0].c_pe) = (800.0, 0.0);
    assert_missing(&doc, &id, "cPe");
    doc.walls[0].load_cases[0].q_p_wind_pa = 0.0;
    assert_eq!(status_of(&doc, &id), None);
}

#[test]
fn reinforcement_without_design_strength_or_effective_depth_fails() {
    let mut members = En1996Snapshot::members_wall_example();
    members.walls[0].f_yd_pa = 0.0;
    assert_missing(&members, "en1996.m-45.input.wall-members.bars.bar-anchor", "fYdPa");
    assert_missing(&members, "en1996.m-41.input.wall-members.bars.bar-shear", "fYdPa");
    let mut bracing = En1996Snapshot::bracing_walls_example();
    bracing.walls[1].f_yd_pa = 0.0;
    assert_missing(&bracing, "en1996.m-42.input.wall-shear-b.bars.bar-deep.deep", "fYdPa");
    let mut covered = En1996Snapshot::reinforced_wall_example();
    covered.walls[0].cover_m = covered.walls[0].thickness_m;
    assert_missing(&covered, "en1996.m-40.input.wall-reinforced", "coverM");
}

/// 📏️ The effective depth of the vertical steel is t − c − Ø/2: without a bar diameter the rows that need it are open, and a moment above the largest possible resistance fails all the same.
#[test]
fn vertical_steel_counts_only_with_the_effective_depth_its_bars_state() {
    let path = family_any_dir().join("🧪️tests/🧫️fixtures/🚦️check-outcome/reinforced-depth/🔣️.json");
    let doc: En1996Snapshot = serde_json::from_str(&std::fs::read_to_string(path).expect("readable document")).expect("document");
    let report = evaluate(&doc);
    let find = |id: &str| report.checks.iter().find(|c| c.id == id).unwrap_or_else(|| panic!("{id} is missing"));
    for id in ["en1996.6.3.flexure.wall-thin-open.uls-snow", "en1996.m-40.input.wall-thin-open"] {
        let open = find(id);
        assert!(open.status == CheckStatus::UnverifiedBasis && open.evidence_only && open.explanation.en.contains("Ø/2"), "{id}: {:?}", open.explanation);
        assert!(open.remedies.iter().any(|r| r.target.path == "walls[id=wall-thin-open].bars"), "{id}");
    }
    let bending = find("en1996.m-40.m-rd.wall-thin-bars");
    let depth = 0.115 - 0.03 - 0.008;
    assert!(find("en1996.m-40.z.wall-thin-bars").computed.value <= 0.95 * depth + 1e-12 && bending.limit.value > 0.0);
    assert_eq!(find("en1996.6.3.flexure.wall-thin-bars.uls-snow").status, CheckStatus::Fail);
    assert!(!find("en1996.6.3.flexure.wall-a.uls-snow").ndps().iter().any(|id| id == "ndp.en1996.m40.flexure"), "the thick wall carries the moment without its steel");
    for id in ["en1996.6.3.flexure.wall-thin-bars.ulsinz", "en1996.m-40.m-rd.wall-thin-bars"] {
        let row = find(id);
        assert!(row.status != CheckStatus::Pass && row.ndps().iter().any(|id| id == "ndp.en1996.m40.tension-side"), "{id}: {:?}", row.ndps());
        assert!(row.explanation.en.contains("all vertical steel lies on the tension side") && row.explanation.de.contains("alle Vertikalbewehrung auf der Zugseite liegt"), "{id}: {:?}", row.explanation);
    }
    let mut loaded = doc.clone();
    loaded.walls[1].load_cases[1].h_k_earth_n = 60_000.0;
    let hopeless = evaluate(&loaded).checks.into_iter().find(|c| c.id == "en1996.6.3.flexure.wall-thin-open.uls-snow").expect("flexure");
    assert!(hopeless.status == CheckStatus::Fail && !hopeless.evidence_only && !hopeless.remedies.is_empty(), "{:?}", hopeless.status);
}

/// 🔩️ The proposed steel area of a failing reinforced wall makes the flexure row hold.
#[test]
fn the_proposed_vertical_steel_carries_the_lateral_moment() {
    let mut doc = En1996Snapshot::reinforced_wall_example();
    doc.walls[0].load_cases[0].h_k_earth_n = 300_000.0;
    let row = |doc: &En1996Snapshot| evaluate(doc).checks.into_iter().find(|c| c.id == "en1996.6.3.flexure.wall-reinforced.ulsinz").expect("flexure");
    let failing = row(&doc);
    assert_eq!(failing.status, CheckStatus::Fail);
    let remedy = failing.remedies.iter().find(|r| r.target.path.ends_with("asVerticalM2")).expect("steel remedy");
    doc.walls[0].as_vertical_m2 = remedy.required.value;
    let held = row(&doc);
    assert!(held.status != CheckStatus::Fail && held.utilization <= 1.0 && held.utilization > 0.98, "{}", held.utilization);
}

#[test]
fn anchorage_bars_carry_their_design_strength_in_an_unreinforced_wall() {
    let mut doc = En1996Snapshot::compliant_clay_wall();
    let wall = &mut doc.walls[0];
    wall.f_yd_pa = 435e6;
    wall.bars = vec![WallBar { id: "bar-1".into(), kind: BarKind::Anchorage, diameter_m: 0.01, length_m: 0.5, spacing_m: 0.3 }];
    let (reinforced, anchorage) = (format!("en1996.6.6.reinforced.{}", wall.id), format!("en1996.m-45.anchorage.{}.bars.bar-1", wall.id));
    assert_eq!(status_of(&doc, &reinforced), Some(CheckStatus::NotApplicable));
    let bond = evaluate(&doc).checks.into_iter().find(|c| c.id == anchorage).expect("the anchorage is verified");
    let required = 0.01 * 435e6 / (4.0 * 2.0e6 / 1.5);
    assert!((bond.computed.value - required).abs() < 1e-9 && bond.status == CheckStatus::Fail, "{} against {required}", bond.computed.value);
    doc.walls[0].bars[0].kind = BarKind::Shear;
    assert_eq!(status_of(&doc, &reinforced), Some(CheckStatus::Fail));
}

#[test]
fn the_default_scene_bar_is_anchored_and_the_half_metre_bar_of_the_length_fixture_is_not() {
    let anchorage = |path: &str| {
        let doc: En1996Snapshot = serde_json::from_str(&std::fs::read_to_string(family_any_dir().join(path)).expect("readable document")).expect("document");
        evaluate(&doc).checks.into_iter().filter(|c| c.id.starts_with("en1996.m-45.anchorage.")).collect::<Vec<_>>()
    };
    let sound = anchorage("🎬️scene/🧪️tests/🧫️fixtures/📄️documents/📍️default/🔣️.json");
    assert_eq!(sound.iter().map(|c| c.status).collect::<Vec<_>>(), [CheckStatus::UnverifiedBasis; 2]);
    let short = anchorage("🧪️tests/🧫️fixtures/🧬️mutations/🪢️change-bar-length/✅apply/🔣️.before.json");
    assert!(!short.is_empty() && short.iter().all(|c| c.status == CheckStatus::Fail && c.limit.value == 0.5 && !c.remedies.is_empty()));
    for check in sound.iter().chain(&short) {
        assert!(check.utilization <= 1.0 || check.status == CheckStatus::Fail);
        assert!(check.explanation.en.contains("f_bok=2.0 MPa, which is unverified") && check.explanation.de.contains("dieser Wert ist ungeprüft"), "{:?}", check.explanation);
    }
}

#[test]
fn a_shear_wall_and_its_bars_without_in_plane_action_say_so() {
    let mut doc = En1996Snapshot::members_wall_example();
    let wall = &mut doc.walls[0];
    wall.wall_type = WallType::Shear;
    (wall.in_plane_shear_n, wall.in_plane_moment_nm) = (0.0, 0.0);
    wall.bars.push(WallBar { id: "bar-deep".into(), kind: BarKind::DeepBeam, diameter_m: 0.012, length_m: 3.0, spacing_m: 0.2 });
    assert_eq!(status_of(&doc, "en1996.m-20.input.wall-members.inplane"), Some(CheckStatus::UnverifiedBasis));
    for id in ["en1996.m-41.input.wall-members.bars.bar-shear", "en1996.m-42.input.wall-members.bars.bar-deep.deep"] {
        assert_eq!(status_of(&doc, id), Some(CheckStatus::NotApplicable), "{id}");
    }
}

#[test]
fn a_wall_without_load_cases_keeps_the_checks_that_need_no_load() {
    let mut doc = En1996Snapshot::reinforced_wall_example();
    doc.walls[0].fire_rei_min = 90;
    let loaded = evaluate(&doc);
    doc.walls[0].load_cases.clear();
    let bare = evaluate(&doc);
    let find = |report: &CheckReport, id: &str| report.checks.iter().find(|c| c.id == id).map(|c| (c.status, c.utilization));
    for id in ["en1996.1-2.fire.wall-reinforced", "en1996.2.bedjoint.wall-reinforced", "en1996.6.6.reinforced.wall-reinforced"] {
        assert!(find(&loaded, id).is_some(), "{id}");
        assert_eq!(find(&bare, id), find(&loaded, id), "{id}");
    }
    assert_missing(&doc, "en1996.loads.empty.wall-reinforced", "loadCases");
    let mut partition = doc.clone();
    partition.walls[0].wall_type = WallType::NonLoadBearing;
    assert_open(&partition, "en1996.loads.empty.wall-reinforced", "walls[id=wall-reinforced].loadCases");
    (partition.walls[0].reinforced, partition.walls[0].as_vertical_m2, partition.walls[0].as_horizontal_m2, partition.walls[0].f_yd_pa) = (false, 0.0, 0.0, 0.0);
    partition.walls[0].bars.clear();
    assert_eq!(status_of(&partition, "en1996.loads.empty.wall-reinforced"), Some(CheckStatus::NotApplicable));
    assert_open(&doc, "en1996.3.simplified.wall-reinforced", "walls[id=wall-reinforced].loadCases");
    assert!(bare.checks.iter().all(|c| !c.id.starts_with("en1996.1-2.fire.load.")));
}

/// 🕳️ In-plane shear on a wall without load cases: the axial force is unknown, so M-20 stays open and names `loadCases` instead of failing with a compressed length of 0; with a load case it is calculated.
#[test]
fn in_plane_shear_without_a_load_case_is_open_under_its_field_name() {
    let mut doc = En1996Snapshot::members_wall_example();
    doc.walls[0].in_plane_shear_n = 15_000.0;
    let id = doc.walls[0].id.clone();
    let rows = |doc: &En1996Snapshot| evaluate(doc).checks.into_iter().filter(|check| check.id.starts_with("en1996.m-20.")).map(|check| check.id).collect::<Vec<_>>();
    assert!(rows(&doc).contains(&format!("en1996.m-20.v-rd.{id}.inplane")));
    doc.walls[0].load_cases.clear();
    assert_eq!(rows(&doc), [format!("en1996.m-20.input.{id}.inplane")]);
    assert_open(&doc, &format!("en1996.m-20.input.{id}.inplane"), &format!("walls[id={id}].loadCases"));
}

/// ⏳️ Without load cases every row that rests on a load is open and names `loadCases`, none is met or failed with a load of 0, and the rows beside it keep the value they have with loads; a load case entered as 0 is calculated.
#[test]
fn rows_that_need_a_load_are_open_without_load_cases_and_the_others_stay() {
    let path = family_any_dir().join("🧪️tests/🧫️fixtures/🚦️check-outcome/no-load-case/🔣️.json");
    let bare: En1996Snapshot = serde_json::from_str(&std::fs::read_to_string(path).expect("readable document")).expect("document");
    let mut loaded = bare.clone();
    let zero = bare.walls.iter().find(|wall| wall.id == "partition-zero").expect("wall").load_cases.clone();
    loaded.walls.iter_mut().for_each(|wall| wall.load_cases = zero.clone());
    let (before, after) = (evaluate(&loaded), evaluate(&bare));
    let row = |report: &CheckReport, id: &str| report.checks.iter().find(|check| check.id == id).map(|check| (check.status, check.utilization.to_bits(), check.explanation.en.clone()));
    let needs_load = [
        "en1996.m-15.pier-compression.", "en1996.m-34.n-min.", "en1996.m-34.n-max.", "en1996.m-40.m-rd.", "en1996.m-42.m-rd-n.", "en1996.m-44.compression.", "en1996.m-50.tie-force.",
        "en1996.m-51.anchor.", "en1996.m-80.span.", "en1996.m-80.imposed.", "en1996.m-82.lc-min.", "en1996.m-82.v-rd.", "en1996.m-91.n-rd-fi.", "en1996.3.basement.",
    ];
    for prefix in needs_load {
        let open: Vec<_> = after.checks.iter().filter(|check| check.id.starts_with(prefix) && !check.id.contains("partition-zero")).collect();
        assert!(!open.is_empty(), "{prefix}");
        for check in open {
            assert!(check.status == CheckStatus::UnverifiedBasis && check.explanation.en.contains("No load case is entered") && check.explanation.de.contains("Kein Lastfall ist eingegeben"), "{}: {}", check.id, check.explanation.en);
            assert!(check.remedies.iter().any(|remedy| remedy.target.path.ends_with(".loadCases")), "{}", check.id);
        }
    }
    for id in [
        "en1996.m-15.pier-length.wall-members.piers.pier-1", "en1996.m-34.height.wall-members.soil", "en1996.m-34.thickness.wall-members.soil", "en1996.m-40.as-min.wall-members", "en1996.m-40.as-max.wall-members",
        "en1996.m-44.initial-stress.wall-members.prestress.ps-1", "en1996.m-44.p-eff.wall-members.prestress.ps-1", "en1996.m-50.density.partition-tied.ties.tie-1.cavity", "en1996.m-80.height-limit.wall-bearing.simplified",
        "en1996.m-91.t-red.wall-members.isotherm", "en1996.m-43.shear.wall-members.confined.conf-1",
    ] {
        assert!(row(&before, id).is_some(), "{id}");
        assert_eq!(row(&after, id), row(&before, id), "{id}");
    }
    assert_open(&bare, "en1996.loads.empty.partition-tied", "walls[id=partition-tied].loadCases");
    assert_eq!(status_of(&bare, "en1996.loads.empty.partition-plain"), Some(CheckStatus::NotApplicable));
    assert!(after.checks.iter().any(|check| check.id == "en1996.loads.empty.partition-tied" && check.explanation.en.contains("M-50") && check.explanation.de.contains("M-50")));
    let calculated = after.checks.iter().find(|check| check.id.starts_with("en1996.m-50.tie-force.partition-zero.")).expect("calculated");
    assert!(calculated.utilization == 0.0 && !calculated.explanation.en.contains("No load case is entered"));
    assert_eq!(status_of(&bare, "en1996.loads.empty.partition-zero"), None);
}

/// 👯️ The outcome document `sqlite-example` is the example of the SQLite snapshot, byte for byte.
#[test]
fn the_sqlite_outcome_document_equals_the_sqlite_example() {
    let read = |path: &str| std::fs::read(family_any_dir().join(path)).unwrap_or_else(|error| panic!("{path}: {error}"));
    assert!(read("🧪️tests/🧫️fixtures/🚦️check-outcome/sqlite-example/🔣️.json") == read("🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🧫️fixtures/🔣️.json"), "the SQLite example changed without its outcome document");
}

/// 🔥️ The load level of the tabulated fire case is that of the wall, not an assumed 1 that would govern every wall; without a load case the row is absent and the thickness stays judged.
#[test]
fn the_tabulated_fire_case_takes_the_load_level_of_the_wall() {
    let mut doc = En1996Snapshot::compliant_clay_wall();
    doc.walls[0].fire_rei_min = 90;
    let id = doc.walls[0].id.clone();
    let ratio = |doc: &En1996Snapshot, check: &str| evaluate(doc).checks.into_iter().find(|row| row.id == check).map(|row| row.utilization);
    let (own, case, thickness) = (format!("en1996.1-2.fire.load.{id}"), format!("en1996.m-90.mu-fi.{id}.tabulated-fire"), format!("en1996.m-90.t-min.{id}.tabulated-fire"));
    let level = ratio(&doc, &own).expect("load ratio");
    assert!(level > 0.0 && level < 1.0 && (ratio(&doc, &case).expect("load level") - level).abs() < 1e-12, "{level}");
    doc.walls[0].load_cases.clear();
    assert_eq!(ratio(&doc, &case), None);
    assert!(ratio(&doc, &thickness).is_some());
}

#[test]
fn documents_named_pass_or_fail_keep_the_promise_of_their_name() {
    let mut kinds = [0usize; 2];
    let mut broken = Vec::new();
    for entry in std::fs::read_dir(family_any_dir().join("🧪️tests/🧫️fixtures/🚦️check-outcome")).expect("outcome documents") {
        let folder = entry.expect("outcome document").path();
        let name = folder.file_name().expect("name").to_string_lossy().into_owned();
        let Some(kind) = ["-pass", "-fail"].iter().position(|suffix| name.ends_with(suffix)) else { continue };
        kinds[kind] += 1;
        let doc: En1996Snapshot = serde_json::from_str(&std::fs::read_to_string(folder.join("🔣️.json")).expect("readable document")).expect("document");
        let failing: Vec<String> = evaluate(&doc).checks.into_iter().filter(|c| c.status == CheckStatus::Fail).map(|c| format!("{} {:.3}", c.id, c.utilization)).collect();
        if failing.is_empty() == (kind == 1) {
            broken.push((name, failing));
        }
    }
    assert!(kinds.iter().all(|count| *count > 0), "{kinds:?}");
    assert!(broken.is_empty(), "{broken:#?}");
}

/// 💤️ An entry of 0 that may be forgotten leaves its check open and names the field, a failure proven without it stays, and a complete wall says none of it.
#[test]
fn a_forgotten_entry_leaves_its_check_open_and_hides_no_proven_failure() {
    let path = family_any_dir().join("🧪️tests/🧫️fixtures/🚦️check-outcome/forgotten-entries-fail/🔣️.json");
    let doc: En1996Snapshot = serde_json::from_str(&std::fs::read_to_string(path).expect("readable document")).expect("document");
    for (id, path) in [
        ("eccentricityBottomM.wall-slender", "walls[id=wall-slender].eccentricityBottomM"),
        ("inPlaneShearN.wall-slender", "walls[id=wall-slender].inPlaneShearN"),
        ("forceN.wall-slender.prestress.tendon-1", "walls[id=wall-slender].prestress[id=tendon-1].forceN"),
        ("gKSlabN.wall-slender.loadCases.uls-snow", "walls[id=wall-slender].loadCases[id=uls-snow].gKSlabN"),
        ("qKImposedPa.wall-slender.loadCases.uls-snow", "walls[id=wall-slender].loadCases[id=uls-snow].qKImposedPa"),
        ("qPWindPa.wall-slender.loadCases.ulsinz", "walls[id=wall-slender].loadCases[id=ulsinz].qPWindPa"),
        ("forceN.wall-slender.loadCases.ulsinz.concentrated.beam-B", "walls[id=wall-slender].loadCases[id=ulsinz].concentrated[id=beam-B].forceN"),
    ] {
        assert_open(&doc, &format!("en1996.input.{id}"), path);
    }
    assert_open(&doc, "en1996.m-20.input.wall-shear.inplane", "walls[id=wall-shear].inPlaneShearN");
    assert_open(&doc, "en1996.input.diaphragmStiffnessNPerM.building", "walls[id=wall-slender].diaphragmStiffnessNPerM");
    for id in ["en1996.6.1.2.eccentricity.wall-slender.ulsinz", "en1996.6.2.shear.wall-slender.uls-snow"] {
        assert_eq!(status_of(&doc, id), Some(CheckStatus::Fail), "{id}");
    }
    let clean = En1996Snapshot::compliant_clay_wall();
    assert!(evaluate(&clean).checks.iter().all(|c| !c.id.starts_with("en1996.input.")));
    let mut centred = clean;
    centred.walls[0].eccentricity_top_m = 0.0;
    let wall = centred.walls[0].id.clone();
    assert_open(&centred, &format!("en1996.input.eccentricityTopM.{wall}"), &format!("walls[id={wall}].eccentricityTopM"));
}

/// 📝️ One action left at 0 beside others is named in the check it feeds; the status stays, and no note stands where nothing is 0.
#[test]
fn one_action_of_zero_beside_others_is_named_without_changing_the_status() {
    let mut doc = En1996Snapshot::compliant_clay_wall();
    (doc.walls[0].load_cases[0].q_k_snow_pa, doc.walls[0].load_cases[0].h_k_earth_n) = (1.0, 1.0);
    let row = |doc: &En1996Snapshot, family: &str| evaluate(doc).checks.into_iter().find(|c| c.id.starts_with(family)).unwrap_or_else(|| panic!("{family}"));
    let set: [(&str, &str, fn(&mut En1996Snapshot)); 5] = [
        ("en1996.6.1.2.compression.", "qKSnowPa", |d| d.walls[0].load_cases[0].q_k_snow_pa = 0.0),
        ("en1996.6.1.2.compression.mid.", "qKImposedPa", |d| d.walls[0].load_cases[0].q_k_imposed_pa = 0.0),
        ("en1996.6.1.2.compression.", "qKImposedPa", |d| d.walls[0].load_cases[0].q_k_imposed_pa = 0.0),
        ("en1996.6.2.shear.", "hKEarthN", |d| d.walls[0].load_cases[0].h_k_earth_n = 0.0),
        ("en1996.6.3.flexure.", "hKEarthN", |d| d.walls[0].load_cases[0].h_k_earth_n = 0.0),
    ];
    for (family, field, forget) in set {
        let before = row(&doc, family);
        let mut left = doc.clone();
        forget(&mut left);
        let after = row(&left, family);
        let note = format!("{field} = 0");
        assert!(!before.explanation.en.contains(&note) && after.explanation.en.contains(&note) && after.explanation.de.contains(&note), "{family} {field}: {:?}", after.explanation);
        assert_eq!(before.status, after.status, "{family} {field}");
    }
}

#[test]
fn a_low_creep_coefficient_does_not_replace_the_table_value() {
    let mid = |phi: f64| {
        let mut doc = En1996Snapshot::compliant_clay_wall();
        doc.walls[0].phi_infinity = phi;
        evaluate(&doc).checks.into_iter().find(|c| c.id.starts_with("en1996.6.1.2.compression.mid.")).expect("mid-height check").utilization
    };
    assert_eq!(mid(0.0), mid(1.5));
    assert!(mid(3.0) > mid(1.5));
}

#[test]
fn a_declared_head_eccentricity_does_not_cancel_the_slab_eccentricity() {
    let stations = |declared: f64| {
        let mut doc = En1996Snapshot::compliant_clay_wall();
        let thickness = doc.walls[0].thickness_m;
        (doc.walls[0].eccentricity_top_m, doc.walls[0].slab_bearing_depth_m) = (declared, 0.5 * thickness);
        let wall = &doc.walls[0];
        let effects = design_effects(doc.annex, wall, &wall.load_cases[0], doc.design_situation, doc.reliability_class);
        compression_stations(doc.annex, wall, &wall.load_cases[0], &effects[0])
    };
    let (none, against, along) = (stations(0.0), stations(-0.05), stations(0.05));
    assert!(none.e_slab > 0.0);
    assert_eq!(against.e_top, none.e_top);
    assert!(along.e_top > none.e_top && along.phi[0] < none.phi[0]);
}

/// 🔖️ A document row shows a pass only with the registry rows its limit rests on, and information carries no utilisation.
#[test]
fn no_document_row_passes_without_a_registry_row() {
    let mut rows = 0;
    for entry in std::fs::read_dir(family_any_dir().join("🧪️tests/🧫️fixtures/🚦️check-outcome")).expect("fixture folder") {
        let path = entry.expect("fixture entry").path().join("🔣️.json");
        let doc: En1996Snapshot = serde_json::from_value(json_at(&path)).expect("document");
        for check in evaluate(&doc).checks {
            rows += 1;
            assert!(check.status != CheckStatus::Pass || !check.ndps().is_empty(), "{}: {} passes without a registry row", path.display(), check.id);
            assert!(check.status != CheckStatus::Info || (check.utilization == 0.0 && check.rated_utilisation().is_none()), "{}: {}", path.display(), check.id);
        }
    }
    assert!(rows > 500, "{rows}");
}

/// 📐️ Entered geometry that does not fit is an input error with a remedy, an opening without a lintel stays open and a lintel has no pier check.
#[test]
fn entered_geometry_that_does_not_fit_is_an_input_error() {
    let doc: En1996Snapshot = serde_json::from_value(json_at(&family_any_dir().join("🧪️tests/🧫️fixtures/🚦️check-outcome/entered-geometry-fail/🔣️.json"))).expect("document");
    let report = evaluate(&doc);
    for id in ["en1996.input.unitWidthM.wall-b", "en1996.5.4.opening.wall-a.win-1", "en1996.5.4.extent.wall-confined.piers.pier-1", "en1996.8.2.bar-layout.wall-a.bar-shear", "en1996.8.5.joint-position.joint-1", "en1996.8.6.chase-extent.chase-1"] {
        let row = report.checks.iter().find(|check| check.id == id).unwrap_or_else(|| panic!("{id} is missing"));
        assert!(row.status == CheckStatus::Fail && row.evidence_only && !row.remedies.is_empty(), "{id}: {:?}", row.status);
    }
    assert_eq!(status_of(&doc, "en1996.5.5.lintel-cover.wall-a.win-1"), Some(CheckStatus::UnverifiedBasis));
    let members = En1996Snapshot::members_wall_example();
    assert!(evaluate(&members).checks.iter().all(|check| !(check.id.starts_with("en1996.m-15.pier-") && check.id.contains(".lintels."))));
}

/// 🧭️ The JSON pointer of every length, count and duration of a document.
fn length_pointers(value: &serde_json::Value, at: String, out: &mut Vec<String>) {
    match value {
        serde_json::Value::Object(fields) => fields.iter().for_each(|(key, field)| {
            if field.is_number() && (key.ends_with('M') || ["storeys", "fireReiMin", "supportSides"].contains(&key.as_str())) {
                out.push(format!("{at}/{key}"));
            } else {
                length_pointers(field, format!("{at}/{key}"), out);
            }
        }),
        serde_json::Value::Array(items) => items.iter().enumerate().for_each(|(index, item)| length_pointers(item, format!("{at}/{index}"), out)),
        _ => {}
    }
}

/// ✏️ The documents in which one length, count or duration is 0, 1, negative, tiny or very large; each field is taken from the first example that holds it, and a value the reader refuses is left out.
fn documents_with_one_extreme_length() -> Vec<(String, En1996Snapshot)> {
    let (mut out, mut seen) = (Vec::new(), std::collections::BTreeSet::new());
    for document in [En1996Snapshot::members_wall_example(), En1996Snapshot::concentrated_load_example(), En1996Snapshot::opening_wall_example()] {
        let json = serde_json::to_value(&document).expect("document as JSON");
        let mut pointers = Vec::new();
        length_pointers(&json, String::new(), &mut pointers);
        assert!(pointers.len() > 20, "{pointers:?}");
        for pointer in pointers {
            if !seen.insert(pointer.split('/').filter(|part| part.parse::<usize>().is_err()).collect::<Vec<_>>().join("/")) {
                continue;
            }
            let values: [serde_json::Value; 6] = if pointer.ends_with('M') { [0.0.into(), (-1.0).into(), 5e-4.into(), 1.0.into(), 1e4.into(), 1e9.into()] } else { [0.into(), 1.into(), 5.into(), 255.into(), 1_000_000_000.into(), u32::MAX.into()] };
            for value in values {
                let mut changed = json.clone();
                *changed.pointer_mut(&pointer).expect("field") = value.clone();
                if let Ok(document) = serde_json::from_value(changed) {
                    out.push((format!("{pointer} = {value}"), document));
                }
            }
        }
    }
    out
}

/// 🚫️ Whatever length is entered, the evaluation ends; a wall with a length outside its bound shows its input rows and no calculated row.
#[test]
fn a_length_outside_its_bound_is_named_and_never_calculated() {
    use semio_s_artifact_norm_en1996_schema::checks::masonry::BoundedRow;
    let mut refused = 0;
    for (name, document) in documents_with_one_extreme_length() {
        let started = std::time::Instant::now();
        let report = evaluate(&document);
        assert!(started.elapsed().as_secs() < 10, "{name} takes {:?}", started.elapsed());
        for wall in &document.walls {
            let violated = wall_input_bounds(wall).iter().filter(|bound| bound.violated()).count();
            assert_eq!(wall.is_sound(), violated == 0, "{name}");
            if violated > 0 {
                refused += 1;
                let of_wall: Vec<_> = report.checks.iter().filter(|check| check.subject.path.starts_with(&format!("walls[id={}]", wall.id))).collect();
                assert_eq!(of_wall.iter().filter(|check| check.id.starts_with("en1996.input.") && check.status == CheckStatus::Fail).count(), violated, "{name}");
                assert!(of_wall.iter().all(|check| check.id.starts_with("en1996.input.") || check.id.starts_with("en1996.integrity.")), "{name}: {:?}", of_wall.iter().map(|check| &check.id).collect::<Vec<_>>());
            }
        }
    }
    assert!(refused > 20, "{refused}");
}

/// 🔥 A duration above the highest tabulated class is open and names its field; a wall too thin for that class fails all the same.
#[test]
fn a_fire_duration_above_the_table_is_never_proven_by_the_highest_class() {
    let path = family_any_dir().join("🧪️tests/🧫️fixtures/🚦️check-outcome/fire-beyond-table/🔣️.json");
    let doc: En1996Snapshot = serde_json::from_str(&std::fs::read_to_string(path).expect("readable document")).expect("document");
    let report = evaluate(&doc);
    let find = |id: &str| report.checks.iter().find(|c| c.id == id).unwrap_or_else(|| panic!("{id} is missing"));
    let input = report.checks.iter().find(|c| c.id.starts_with("en1996.m-90.input.wall-thick")).expect("open case row");
    for open in [find("en1996.1-2.fire.wall-thick"), input] {
        assert!(open.status == CheckStatus::UnverifiedBasis && open.evidence_only, "{}", open.id);
        assert!(open.explanation.en.contains("fire resistance of 300 min") && open.explanation.de.contains("Feuerwiderstand von 300 min") && open.explanation.en.contains("240 min"), "{}: {:?}", open.id, open.explanation);
    }
    assert_eq!(find("en1996.1-2.fire.wall-thin").status, CheckStatus::Fail);
    assert!(report.checks.iter().any(|c| c.id.starts_with("en1996.m-90.t-min.") && c.id.contains("wall-thin") && c.utilization > 1.0 && c.status != CheckStatus::Pass));
}

/// 🇩🇪 The explanation of the wall compression names the governing section in the language of its text, and both languages name the same one.
#[test]
fn the_governing_section_of_the_compression_is_named_in_both_languages() {
    let report = evaluate(&En1996Snapshot::full_showcase());
    let rows: Vec<_> = report.checks.iter().filter(|check| check.id.starts_with("en1996.6.1.2.compression.")).collect();
    assert!(!rows.is_empty());
    for row in rows {
        let named = |text: &str, names: [&str; 3]| names.iter().position(|name| text.contains(&format!("; {name}; ")));
        let section = named(&row.explanation.en, ["top", "mid", "bottom"]);
        assert!(section.is_some() && section == named(&row.explanation.de, ["Kopf", "Mitte", "Fuß"]), "{}: {:?}", row.id, row.explanation);
    }
}

/// 📐️ The spread of a concentrated load ends at the wall end, and the distance to the end is never larger than the position leaves: the effective length is found from the geometry alone.
#[test]
fn the_spread_of_a_concentrated_load_ends_at_the_wall_end() {
    use semio_s_artifact_norm_en1996_schema::checks::masonry::{effective_bearing_length_m, end_distance_m};
    let doc = En1996Snapshot::concentrated_load_example();
    let wall = &doc.walls[0];
    let at = |position: f64, a1: f64| {
        let mut load = wall.load_cases[0].concentrated[0].clone();
        (load.position_m, load.distance_a1_m) = (position, a1);
        (effective_bearing_length_m(wall, &load), end_distance_m(wall, &load))
    };
    let half = 0.5 * wall.load_cases[0].concentrated[0].bearing_length_m;
    let reach = half + 0.5 * wall.height_m / 3f64.sqrt();
    let (middle, near) = (0.5 * wall.length_m, 0.5 * reach);
    assert!(reach < middle);
    for (position, a1, length, distance) in [(middle, 0.5, 2.0 * reach, 0.5), (near, 0.0, near + reach, 0.0), (wall.length_m - near, 9.0, near + reach, near - half), (0.0, 9.0, reach, 0.0), (-1.0, 9.0, reach, 0.0)] {
        let got = at(position, a1);
        assert!((got.0 - length).abs() < 1e-12 && (got.1 - distance).abs() < 1e-12, "{position}: {got:?} instead of {length}, {distance}");
    }
}

/// 🌍️ The example the web page opens is the stored one; per edit of the check list every row that changes, with its titles, the utilisation and the status before and after. The independent oracle has the same numbers.
#[test]
fn the_edits_of_the_web_page_give_the_listed_rows_and_the_oracle_agrees() {
    use semio_s_plugin_norm_compliance::{incremental_evaluation::evaluate_units, CheckResult};
    use std::collections::{BTreeMap, BTreeSet};
    let stored = std::fs::read_to_string(family_any_dir().join("🖼️assets/🧱️loadbearing-wall/🧱️loadbearing-wall/🗣️.dsl.semio")).expect("the stored example");
    assert!(parse_dsl(&stored).expect("the stored example decodes") == web_page::opened(), "the page opens another document");
    let rows = |document: &En1996Snapshot| evaluate_units::<semio_s_artifact_norm_en1996_schema::checks::masonry::En1996Units>(document).checks.into_iter().map(|check| (check.id.clone(), check)).collect::<BTreeMap<_, _>>();
    let number = |check: Option<&CheckResult>| check.map_or("-".to_owned(), |check| check.rated_utilisation().map_or("open".to_owned(), |ratio| format!("{ratio:.4}")));
    let status = |check: Option<&CheckResult>| check.map_or("-".to_owned(), |check| format!("{:?}", check.status));
    let before = rows(&web_page::opened());
    let (mut lines, mut compared) = (vec!["edit\trow\ttitle_en\ttitle_de\tbefore\tafter\tstatus_before\tstatus_after".to_owned()], 0);
    for (edit, document) in std::iter::once(("", web_page::opened())).chain((0..web_page::EDITS.len()).map(|edit| (web_page::EDITS[edit].0, web_page::edited(edit)))) {
        let after = rows(&document);
        let oracle = web_page_oracle(&document);
        for id in before.keys().chain(after.keys()).collect::<BTreeSet<_>>() {
            let (was, is) = (before.get(id), after.get(id));
            if let Some((ratio, own)) = is.and_then(CheckResult::rated_utilisation).zip(oracle.get(id)) {
                assert!((own - ratio).abs() <= 1e-6 * own.abs().max(1.0), "{edit} {id}: {ratio} against {own}");
                compared += 1;
            }
            if edit.is_empty() || number(was) != number(is) || status(was) != status(is) {
                let title = &is.or(was).expect("a row").title;
                lines.push([edit, id.as_str(), &title.en, &title.de, &number(was), &number(is), &status(was), &status(is)].join("\t"));
            }
        }
    }
    let found = lines.join("\n") + "\n";
    assert!(compared >= 40, "{compared} rows compared with the oracle");
    assert!(found == include_str!("../🌍️web-page/🧫️fixtures/🌍️web-edits.tsv"), "the listed rows are not the calculated ones:\n{found}");
}

fn web_page_oracle(document: &En1996Snapshot) -> std::collections::BTreeMap<String, f64> {
    let script = family_any_dir().join("🔮️oracles/🚦️check-outcome/🐍️.py");
    let input = serde_json::to_vec(document).expect("JSON");
    let output = semio_s_plugin_norm_compliance::python_oracle::run_ok(script.to_str().expect("a path"), &[], Some(&input));
    let report: serde_json::Value = serde_json::from_slice(&output.stdout).expect("the report of the oracle");
    report["checks"].as_array().expect("rows").iter().filter_map(|row| Some((row["id"].as_str()?.to_owned(), row["utilization"].as_f64()?))).collect()
}

/// 🔢️ The JSON pointer and the value of every number of a document.
fn number_pointers(value: &serde_json::Value, at: String, out: &mut Vec<(String, f64)>) {
    match value {
        serde_json::Value::Object(fields) => fields.iter().for_each(|(key, field)| number_pointers(field, format!("{at}/{key}"), out)),
        serde_json::Value::Array(items) => items.iter().enumerate().for_each(|(index, item)| number_pointers(item, format!("{at}/{index}"), out)),
        serde_json::Value::Number(number) => out.push((at, number.as_f64().expect("a number"))),
        _ => {}
    }
}

/// ➖️ No number of a wall or of a design case, made zero, negative, tiny or huge, gives a row a negative or infinite utilisation: such a row would count as met.
#[test]
fn no_entered_number_makes_a_utilisation_negative_or_infinite() {
    let mut documents: Vec<(bool, En1996Snapshot)> = [En1996Snapshot::members_wall_example(), En1996Snapshot::concentrated_load_example(), En1996Snapshot::reinforced_wall_example(), En1996Snapshot::basement_wall_example(), En1996Snapshot::bracing_walls_example()].map(|document| (false, document)).into();
    let cases = semio_s_artifact_norm_en1996_schema::checks::masonry::catalogue_demo_cases();
    documents.extend(cases.into_iter().map(|case| (true, En1996Snapshot { walls: vec![], chases: vec![], movement_joints: vec![], placements: vec![], cases: vec![case], ..En1996Snapshot::compliant_clay_wall() })));
    let (mut wrong, mut tried, mut seen) = (std::collections::BTreeMap::new(), 0, std::collections::BTreeSet::new());
    for (is_case, document) in documents {
        let json = serde_json::to_value(&document).expect("JSON");
        let mut numbers = Vec::new();
        number_pointers(&json, String::new(), &mut numbers);
        for (pointer, value) in numbers {
            if !is_case && !seen.insert(pointer.split('/').filter(|part| part.parse::<usize>().is_err()).collect::<Vec<_>>().join("/")) {
                continue;
            }
            for entered in [0.0, -1.0, -value, value * 1e-3, value * 10.0, value * 1e4] {
                let mut changed = json.clone();
                *changed.pointer_mut(&pointer).expect("the number") = serde_json::json!(entered);
                let Ok(changed) = serde_json::from_value::<En1996Snapshot>(changed) else { continue };
                tried += 1;
                for check in evaluate(&changed).checks {
                    if !(check.utilization.is_finite() && check.utilization >= 0.0) {
                        wrong.entry(format!("{} {:?}", check.id, check.status)).or_insert_with(|| format!("{pointer} = {entered}: {}", check.utilization));
                    }
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{} of {tried}: {wrong:#?}", wrong.len());
    assert!(tried > 500, "{tried} documents");
}

/// 🌬️ An opening passes its wind to the wall beside it: wherever a door stands, the lateral rows of the wall rise and never fall; the most loaded strip carries its own width and half of the opening, the whole opening where it reaches the wall end.
#[test]
fn an_opening_never_lowers_the_lateral_load_of_the_wall_beside_it() {
    use semio_s_artifact_norm_en1996_schema::checks::masonry::loaded_strip_m;
    let rows = |document: &En1996Snapshot| evaluate(document).checks.into_iter().filter(|check| ["en1996.6.3.flexure.", "en1996.m-16.n-mid-wind.", "en1996.m-30.m-rd.", "en1996.m-31.w-rd.", "en1996.m-32.q-lat.", "en1996.m-83.wind-panel."].iter().any(|row| check.id.starts_with(row))).map(|check| (check.id.clone(), check.utilization)).collect::<std::collections::BTreeMap<_, _>>();
    let closed = rows(&web_page::opened());
    assert_eq!(closed.len(), 6, "{closed:?}");
    let door = |at: f64| {
        let mut document = web_page::edited(2);
        document.walls[0].openings[0].position_m = at;
        document
    };
    for (at, strip, load) in [(0.5, 0.5, 0.95), (0.0, 4.1, 5.0), (4.1, 4.1, 5.0), (2.05, 2.05, 2.5), (1.5, 1.5, 1.95)] {
        let document = door(at);
        let found = loaded_strip_m(&document.walls[0]);
        assert!((found.0 - strip).abs() < 1e-9 && (found.1 - load).abs() < 1e-9, "{at}: {found:?}");
        for (id, utilization) in rows(&document) {
            assert!(utilization > closed[&id], "{id} with a door at {at} m: {utilization} instead of more than {}", closed[&id]);
        }
        let flexure = evaluate(&document).checks.into_iter().find(|check| check.id.starts_with("en1996.6.3.flexure.")).expect("flexure").explanation;
        assert!(flexure.en.contains("beside the openings governs") && flexure.de.contains("Maßgebend ist der Wandstreifen"), "{flexure:?}");
    }
}

/// ➖️ No number of the showcase, of the walls with a hidden demand or of the design cases, made ten thousand times larger or smaller or cut to a tenth, gives a row with a negative or endless utilisation: such a row would count as met.
#[test]
fn no_extreme_number_makes_a_utilisation_negative_or_endless() {
    let (mut tried, mut found) = (0, Vec::new());
    for document in [En1996Snapshot::full_showcase(), hidden_demand(), En1996Snapshot { walls: vec![], chases: vec![], movement_joints: vec![], placements: vec![], cases: semio_s_artifact_norm_en1996_schema::checks::masonry::catalogue_demo_cases(), ..En1996Snapshot::compliant_clay_wall() }] {
        let tree = serde_json::to_value(&document).expect("JSON");
        let mut leaves = Vec::new();
        number_pointers(&tree, String::new(), &mut leaves);
        for (at, value) in leaves {
            for factor in [1e4, 0.1, 1e-4] {
                let mut changed = tree.clone();
                let leaf = changed.pointer_mut(&at).expect("the number");
                *leaf = if leaf.is_u64() { serde_json::json!((value * factor).round() as u64) } else { serde_json::json!(value * factor) };
                let Ok(changed) = serde_json::from_value::<En1996Snapshot>(changed) else { continue };
                tried += 1;
                let changed = alone(changed, &at);
                found.extend(evaluate(&changed).checks.into_iter().filter(|check| !check.utilization.is_finite() || check.utilization < 0.0).map(|check| format!("{at} = {}: {} {} {:?}", value * factor, check.id, check.utilization, check.status)));
            }
        }
    }
    assert!(found.is_empty(), "{} of {tried}:\n{}", found.len(), found.iter().take(60).cloned().collect::<Vec<_>>().join("\n"));
    assert!(tried > 1500, "{tried} documents");
}

/// 🧱️ The document with only the wall a pointer `/walls/<index>/…` changes, and whole for every other pointer.
fn alone(mut document: En1996Snapshot, at: &str) -> En1996Snapshot {
    if let Some(index) = at.strip_prefix("/walls/").and_then(|rest| rest.split('/').next()).and_then(|index| index.parse::<usize>().ok()) {
        document.walls = vec![document.walls.swap_remove(index)];
        document.chases.retain(|chase| chase.wall_id == document.walls[0].id);
        document.movement_joints.retain(|joint| joint.wall_id == document.walls[0].id);
    }
    document
}

/// 🫥️ The committed document whose walls each hold a demand that an average would hide.
fn hidden_demand() -> En1996Snapshot {
    serde_json::from_value(json_at(&family_any_dir().join("🧪️tests/🧫️fixtures/🚦️check-outcome/hidden-demand-fail/🔣️.json"))).expect("the document")
}

fn row_of(report: &CheckReport, id: &str) -> semio_s_plugin_norm_compliance::CheckResult {
    report.checks.iter().find(|check| check.id == format!("en1996.{id}")).unwrap_or_else(|| panic!("{id}")).clone()
}

/// 🫥️ Every wall of the document fails in the row whose demand an average would hide; the friction at the wall head, the bearing of the hollow units and the slenderness of the long wall agree with a calculation by hand.
#[test]
fn a_demand_that_an_average_hides_fails() {
    let report = evaluate(&hidden_demand());
    let hollow = 1.35 * 190e3 / (0.0576 * 0.85 * f_k_pa(AnnexChoice::De, &hidden_demand().walls[1]) / 1.5);
    for (id, by_hand) in [
        ("6.2.shear.wall-roof.ulsinz", Some((1.5 * 0.5 * 800.0 * 0.8 * 2.75 * 5.0) / (0.4 * 15e3 / 1.5))),
        ("6.1.3.concentrated.wall-hollow.ulsinz.c1", Some(hollow)),
        ("6.1.2.compression.mid.wall-beam.ulsinz", None),
        ("6.1.2.compression.wall-door.ulsinz", None),
        ("m-20.v-rd.wall-shear.inplane", None),
        ("5.5.1.slenderness.wall-long", Some(3.3 / 0.115 / 27.0)),
        ("6.3.flexure.wall-soil.ulsinz", None),
        ("m-44.compression.wall-tendons.prestress.p1", None),
    ] {
        let row = row_of(&report, id);
        assert!(row.status == CheckStatus::Fail && row.utilization > 1.0, "{id}: {:?} {}", row.status, row.utilization);
        if let Some(value) = by_hand {
            assert!((row.utilization - value).abs() < 1e-9 * value, "{id}: {} against {value}", row.utilization);
        }
    }
}

/// 🚪️ An opening never makes a wall stiffer, less compressed or less sheared than the same wall without it.
#[test]
fn an_opening_never_lowers_a_vertical_or_in_plane_row() {
    let families = ["en1996.5.5.1.slenderness.", "en1996.6.1.2.compression.", "en1996.m-20."];
    for wall in hidden_demand().walls {
        let with = |openings: Vec<semio_s_artifact_norm_en1996_model::WallOpening>| {
            let wall = MasonryWall { openings, wall_type: semio_s_artifact_norm_en1996_model::WallType::Shear, in_plane_shear_n: 30e3, ..wall.clone() };
            evaluate(&En1996Snapshot { walls: vec![wall], ..hidden_demand() }).checks.into_iter().filter(|check| families.iter().any(|family| check.id.starts_with(family))).map(|check| (check.id, check.utilization)).collect::<std::collections::BTreeMap<_, _>>()
        };
        let closed = with(vec![]);
        for (position_m, width_m, height_m) in [(0.0, 0.6, 2.1), (0.4, 1.0, 2.1), (1.5, 1.2, 0.5), (wall.length_m - 0.9, 0.9, 1.2)] {
            for (id, utilization) in with(vec![semio_s_artifact_norm_en1996_model::WallOpening { id: "o".into(), width_m, height_m, sill_height_m: 0.0, position_m }]) {
                assert!(utilization >= closed[&id] * (1.0 - 1e-9), "{id} with an opening at {position_m} m: {utilization} instead of at least {}", closed[&id]);
            }
        }
    }
}

/// ↕️ A horizontal chase further from both floors than 0.4 m in the German annex, or one eighth of the wall height in the base text, needs a calculation, whatever its depth; beside a floor the table counts.
#[test]
fn a_horizontal_chase_counts_the_table_only_near_a_floor() {
    use semio_s_artifact_norm_en1996_model::{ChaseKind, WallChase};
    let depth = |annex: AnnexChoice, y_m: f64| {
        let chase = WallChase { id: "c".into(), wall_id: "wall-north".into(), kind: ChaseKind::Horizontal, x_m: 1.0, y_m, width_m: 0.05, length_m: 1.0, depth_m: 0.02 };
        row_of(&evaluate(&En1996Snapshot { annex, chases: vec![chase], ..web_page::opened() }), "8.6.chase-depth.c")
    };
    let height = web_page::opened().walls[0].height_m;
    for (annex, zone) in [(AnnexChoice::De, 0.4), (AnnexChoice::En, height / 8.0)] {
        assert!(depth(annex, zone - 0.05).utilization <= 1.0 && depth(annex, height - zone).utilization <= 1.0, "{annex:?}");
        let beyond = depth(annex, zone - 0.03);
        assert!(beyond.utilization > 1.0 && beyond.explanation.en.contains(&format!("more than {zone:.3} m from both floors")) && beyond.explanation.de.contains("von beiden Decken entfernt"), "{beyond:?}");
    }
}

/// 🇩🇪️ The rules of the German annex reach the wall: f_d with 0.85 for long-term loads, the bending of a load-bearing wall without tension in the masonry and the tables of f_k for lightweight and thin layer mortar; the base text keeps its own.
#[test]
fn the_german_annex_brings_its_own_strength_rules() {
    use semio_s_artifact_norm_en1996_schema::checks::masonry::{bed_joint_tension_counts, f_d_pa, f_k_mpa_from, k_e_buckling, rho_2_of, shear_spread_factor};
    use semio_s_artifact_norm_en1996_model::{MortarType, UnitGroup};
    let wall = En1996Snapshot::compliant_clay_wall().walls.remove(0);
    let ratio = |annex: AnnexChoice| f_d_pa(annex, &wall, 1.5, false) * 1.5 / f_k_pa(annex, &wall);
    assert!((ratio(AnnexChoice::De) - 0.85).abs() < 1e-12 && (ratio(AnnexChoice::En) - 1.0).abs() < 1e-12);
    assert_eq!(f_d_pa(AnnexChoice::De, &wall, 1.3, true) * 1.3, f_k_pa(AnnexChoice::De, &wall));
    assert!(!bed_joint_tension_counts(AnnexChoice::De, &wall) && bed_joint_tension_counts(AnnexChoice::En, &wall));
    assert!(bed_joint_tension_counts(AnnexChoice::De, &MasonryWall { wall_type: WallType::NonLoadBearing, ..wall.clone() }));
    assert_eq!((k_e_buckling(AnnexChoice::De), k_e_buckling(AnnexChoice::En)), (700.0, 1000.0));
    let f_k = |mortar, material, group| f_k_mpa_from(AnnexChoice::De, material, group, mortar, 20.0, 5.0);
    assert!((f_k(MortarType::Lightweight, UnitMaterial::Clay, UnitGroup::Group2) - 0.81 * 15f64.powf(0.495)).abs() < 1e-12);
    assert!((f_k(MortarType::ThinLayer, UnitMaterial::Clay, UnitGroup::Group2) - 0.68 * 20f64.powf(0.7)).abs() < 1e-12);
    let rho = |e: f64| rho_2_of(AnnexChoice::De, 0.24, 0.24, e);
    assert!((rho(0.04) - 0.75).abs() < 1e-12 && (rho(0.06) - 0.875).abs() < 1e-12 && (rho(0.08) - 1.0).abs() < 1e-12 && rho_2_of(AnnexChoice::En, 0.24, 0.24, 0.06) == 0.75);
    assert_eq!((shear_spread_factor(AnnexChoice::De, true, 3.0, 9.0), shear_spread_factor(AnnexChoice::De, false, 3.0, 2.0), shear_spread_factor(AnnexChoice::En, true, 3.0, 2.0)), (1.5, 1.25, 1.0));
}
