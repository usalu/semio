//! ⚖️ Numeric worked examples + path/remedy/perturb laws for EN 1996 masonry checks.

use semio_framework_test_fixtures::manifest_dir;
use semio_s_plugin_norm_app_surface::{get_value_at_path, parse_path, set_value_at_path, PathSegment};
use semio_s_artifact_norm_en1996_schema::checks::masonry::{AnnexParams, design_effects, evaluate_building, f_k_pa, governing_compression, fire_min_thickness_m, fk_factors, phi_m, phi_s, rho_n};
use semio_s_artifact_norm_en1996_inferences::evaluate;
use semio_s_artifact_norm_en1996_io::text::snapshot::parse_dsl;
use semio_s_plugin_norm_compliance::{AnnexChoice, CheckReport, CheckStatus, DesignSituation, ReliabilityClass};
use semio_s_artifact_norm_en1996_model::{En1996Snapshot, MasonryClass, UnitMaterial};
use semio_s_artifact_norm_en1996_editor::field_meta::en1996_field_meta;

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
                        if s == "Persistent" { "Transient" } else if s == "persistent" { "transient" } else { "Persistent" }.to_string()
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
        },
        semio_s_artifact_norm_en1996_model::ConcentratedLoad {
            id: "point-a".into(),
            force_n: 5_000.0,
            bearing_area_m2: 0.02,
            bearing_length_m: 0.15,
            distance_a1_m: 0.0,
            position_m: 2.0,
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
        let ratio = governing_compression(&rc3).n_bot / governing_compression(&rc2).n_bot;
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

#[test]
fn seismic_takes_the_accidental_gamma_m_in_the_german_annex_and_the_class_value_in_the_en_annex() {
    for class in [MasonryClass::Class1, MasonryClass::Class4] {
        let seismic = AnnexParams::for_document(AnnexChoice::De, class, DesignSituation::Seismic);
        let accidental = AnnexParams::for_document(AnnexChoice::De, class, DesignSituation::Accidental);
        assert!((seismic.gamma_m() - 1.3).abs() < 1e-12);
        assert_eq!(seismic.gamma_m_ndp(), accidental.gamma_m_ndp());
        let transient = AnnexParams::for_document(AnnexChoice::De, class, DesignSituation::Transient);
        assert!((transient.gamma_m() - 1.3).abs() < 1e-12);
        assert_eq!(transient.gamma_m_ndp(), accidental.gamma_m_ndp());
        let persistent = AnnexParams::for_document(AnnexChoice::En, class, DesignSituation::Persistent);
        assert!((AnnexParams::for_document(AnnexChoice::En, class, DesignSituation::Seismic).gamma_m() - persistent.gamma_m()).abs() < 1e-12);
    }
}
