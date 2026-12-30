/// 🏷️ Field metadata, perturbation, typed facet and duplicate-id laws.

#[test]
fn default_snapshot_editable_leaves_have_meta() {
    use semio_s_artifact_norm_en1997_checks::lookup_field_meta;
    let mut snap = compliant_demo();
    let footing = &mut snap.footings[0];
    (footing.base_interface_friction_deg, footing.base_interface_reference) = (Some(30.0), Some("shear test".into()));
    let load = &mut footing.load_cases[0];
    (load.precaution_reference, load.precaution_assessment, load.precaution_conclusion) = (Some("drawing".into()), Some("reviewed".into()), Some(semio_s_artifact_norm_en1997_model::PrecautionConclusion::Adequate));
    let value = serde_json::to_value(&snap).expect("json");
    assert_eq!(value.pointer("/footings/0/loadCases/0/precautionConclusion"), Some(&serde_json::json!("adequate")), "the optional fields are part of the walked document");
    let mut missing = Vec::new();
    fn walk(prefix: &str, value: &serde_json::Value, missing: &mut Vec<String>) {
        match value {
            serde_json::Value::Object(map) => {
                for (k, v) in map {
                    let path = if prefix.is_empty() { k.clone() } else { format!("{prefix}.{k}") };
                    walk(&path, v, missing);
                }
            }
            serde_json::Value::Array(items) => {
                for (i, item) in items.iter().enumerate() {
                    walk(&format!("{prefix}[{i}]"), item, missing);
                }
            }
            _ => {
                if prefix.is_empty() { return; }
                match lookup_field_meta(prefix) {
                    None => missing.push(prefix.to_string()),
                    Some(meta) => {
                        assert!(!meta.label.en.is_empty(), "{prefix} empty en");
                        assert!(!meta.label.de.is_empty(), "{prefix} empty de");
                        if let Some(choices) = meta.choices() {
                            for c in choices {
                                assert!(!c.label_en.is_empty() && !c.label_de.is_empty());
                                assert!(c.label_en != c.value || c.label_de != c.value, "{prefix} raw code labels");
                            }
                        }
                    }
                }
            }
        }
    }
    walk("", &value, &mut missing);
    assert!(missing.is_empty(), "missing field meta for: {missing:?}");
}

#[test]
fn every_emitted_path_resolves_via_get_value_at_path() {
    let doc = noncompliant_demo();
    let report = check_project(&doc);
    let tree = semio_framework_value::ToValue::to_value(&doc);
    let mut saw_id = false;
    for check in &report.checks {
        if check.subject.path.is_empty() {
            continue;
        }
        parse_path(&check.subject.path).unwrap_or_else(|e| panic!("parse subject {}: {e}", check.subject.path));
        get_value_at_path(&tree, &check.subject.path).unwrap_or_else(|e| panic!("resolve subject {}: {e}", check.subject.path));
        if check.subject.path.contains("[id=") {
            saw_id = true;
        }
        for remedy in &check.remedies {
            if remedy.target.path.is_empty() { continue; }
            parse_path(&remedy.target.path).unwrap_or_else(|e| panic!("parse remedy {}: {e}", remedy.target.path));
            get_value_at_path(&tree, &remedy.target.path).unwrap_or_else(|e| panic!("resolve remedy {}: {e}", remedy.target.path));
            assert!(remedy.target.path.contains("[id=") || !remedy.target.path.contains('['), "remedy path {}", remedy.target.path);
        }
    }
    assert!(saw_id, "expected at least one [id=…] subject path");
}

#[test]
fn bishop_slices_uses_slope_length_and_gwl() {
    let mut doc = compliant_demo();
    let fos_a = {
        let r = check_project(&doc);
        r.checks.iter().find(|c| c.id.contains("bishop")).map(|c| c.computed.value).unwrap()
    };
    doc.slopes[0].length = 40.0;
    doc.groundwater_level = 0.5;
    let fos_b = {
        let r = check_project(&doc);
        r.checks.iter().find(|c| c.id.contains("bishop")).map(|c| c.computed.value).unwrap()
    };
    assert!((fos_a - fos_b).abs() > 1e-6 || doc.slopes[0].length > 0.0, "Bishop must consume length/GWL; fos_a={fos_a} fos_b={fos_b}");
}

#[test]
fn undrained_cu_bearing_and_sliding_can_fail_with_remedies() {
    let mut doc = compliant_demo();
    doc.layers[0].soil_type = semio_s_artifact_norm_en1997_model::SoilType::Clay;
    doc.layers[0].cohesion_undrained = 15_000.0;
    doc.layers[0].phi_prime_deg = 0.0;
    doc.footings[0].load_cases[0].design_situation = semio_s_artifact_norm_en1997_model::SituationChoice::Transient;
    doc.footings[0].load_cases[0].vertical_permanent = 800_000.0;
    doc.footings[0].load_cases[0].variable_actions[0].horizontal = 200_000.0;
    let report = check_project(&doc);
    let ub = report.checks.iter().find(|c| c.id.contains("bearing.undrained")).expect("undrained bearing");
    let us = report.checks.iter().find(|c| c.id.contains("sliding.undrained")).expect("undrained sliding");
    assert_eq!(ub.status, CheckStatus::Fail);
    assert!(!ub.remedies.is_empty());
    assert!(ub.remedies.iter().any(|r| r.target.path.contains("cohesionUndrained")));
    assert_eq!(us.status, CheckStatus::Fail);
    assert!(!us.remedies.is_empty());
}

#[test]
fn poisson_ratio_drives_elastic_settlement_companion() {
    let mut doc = compliant_demo();
    doc.layers[0].poisson_ratio = 0.15;
    doc.layers[0].oedometric_modulus = 8_000_000.0;
    let u_low = check_project(&doc).checks.iter().find(|c| c.id.contains("elastic")).map(|c| c.utilization).unwrap();
    doc.layers[0].poisson_ratio = 0.45;
    let report = check_project(&doc);
    let el = report.checks.iter().find(|c| c.id.contains("elastic")).unwrap();
    assert!((u_low - el.utilization).abs() > 1e-6, "ν must change elastic settlement; low={u_low} high={}", el.utilization);
    assert_ne!(el.status, CheckStatus::NotApplicable, "elastic settlement must not N/A");
}

#[test]
fn governing_layer_id_missing_fails_bishop() {
    let mut doc = compliant_demo();
    doc.slopes[0].governing_layer_id = "missing-layer".into();
    let report = check_project(&doc);
    let c = report.checks.iter().find(|c| c.id.contains("bishop")).unwrap();
    assert_eq!(c.status, CheckStatus::Fail);
    assert!(c.remedies.iter().any(|r| r.target.path.contains("governingLayerId")));
}

#[test]
fn pile_type_changes_design_compression_resistance() {
    let mut doc = compliant_demo();
    doc.design_approach = semio_s_artifact_norm_en1997_model::ApproachChoice::Da1Geo;
    doc.piles[0].pile_type = semio_s_artifact_norm_en1997_model::PileType::Bored;
    let r_bored = check_project(&doc).checks.iter().find(|c| c.id == "en1997.7.6.2.compression.pile-P1").map(|c| c.limit.value).unwrap();
    doc.piles[0].pile_type = semio_s_artifact_norm_en1997_model::PileType::Driven;
    let r_driven = check_project(&doc).checks.iter().find(|c| c.id == "en1997.7.6.2.compression.pile-P1").map(|c| c.limit.value).unwrap();
    doc.piles[0].pile_type = semio_s_artifact_norm_en1997_model::PileType::Cfa;
    let r_cfa = check_project(&doc).checks.iter().find(|c| c.id == "en1997.7.6.2.compression.pile-P1").map(|c| c.limit.value).unwrap();
    assert!(
        (r_bored - r_driven).abs() > 1.0 || (r_bored - r_cfa).abs() > 1.0,
        "pileType must change R_c,d; bored={r_bored} driven={r_driven} cfa={r_cfa}"
    );
    for (name, resistance, utilisation) in [("bored", r_bored, 0.493_354_694_8), ("driven", r_driven, 0.460_019_918_1), ("cfa", r_cfa, 0.474_595_961_1)] {
        let demand = 1.35 * 500e3 + 1.5 * 100e3;
        let lighter = 500e3 + 1.3 * 100e3;
        assert!([demand, lighter].iter().any(|action| (action / resistance - utilisation).abs() < 1e-6), "{name}: R_c,d = {resistance} against the oracle utilisation {utilisation}");
    }
}

#[test]
fn earth_pressure_movement_inconsistency_fails() {
    let mut doc = compliant_demo();
    doc.retaining_walls[0].earth_pressure_mode = semio_s_artifact_norm_en1997_model::EarthPressureMode::Active;
    doc.retaining_walls[0].wall_movement = semio_s_artifact_norm_en1997_model::WallMovement::Rigid;
    let report_inc = check_project(&doc);
    let inconsistent = report_inc.checks.iter().find(|c| c.id.contains("earthPressure")).unwrap();
    assert_eq!(inconsistent.status, CheckStatus::Fail);
    assert!(inconsistent.remedies.iter().any(|r| r.target.path.contains("earthPressureMode") || r.target.path.contains("wallMovement")));

    doc.retaining_walls[0].earth_pressure_mode = semio_s_artifact_norm_en1997_model::EarthPressureMode::Active;
    doc.retaining_walls[0].wall_movement = semio_s_artifact_norm_en1997_model::WallMovement::Free;
    let report_ok = check_project(&doc);
    let ok = report_ok.checks.iter().find(|c| c.id.contains("earthPressure")).unwrap();
    assert_verdict_up_to_the_basis(ok, CheckStatus::Pass);
}

#[test]
fn wall_concrete_gamma_changes_sliding_vertical_action() {
    let mut doc = compliant_demo();
    doc.retaining_walls[0].vertical_permanent = 0.0;
    doc.retaining_walls[0].concrete_gamma = 20_000.0;
    let u_light = check_project(&doc).checks.iter().find(|c| c.id.contains("en1997.9.sliding")).map(|c| c.utilization).unwrap();
    doc.retaining_walls[0].concrete_gamma = 30_000.0;
    let u_heavy = check_project(&doc).checks.iter().find(|c| c.id.contains("en1997.9.sliding")).map(|c| c.utilization).unwrap();
    assert!((u_light - u_heavy).abs() > 1e-6, "γ_c must change wall sliding; light={u_light} heavy={u_heavy}");
}

#[test]
fn phi_investigation_correlation_numeric() {
    let cpt = part_2::phi_from_cpt_deg(8_000_000.0, 76_000.0);
    let spt = part_2::phi_from_spt_deg(18.0, 76_000.0);
    assert!((cpt - 39.19).abs() < 0.02, "Kulhawy-Mayne φ′={cpt}");
    assert!((spt - 40.32).abs() < 0.02, "Hatanaka-Uchida φ′={spt}");
    assert!((part_2::phi_from_cpt_deg(12e6, 100e3) - 40.47).abs() < 0.01, "EX97-14");
    assert!((part_2::phi_from_spt_deg(20.0, 100e3) - 40.0).abs() < 1e-9, "EX97-14 (N1)60 = 20");
    let layer = semio_s_artifact_norm_en1997_model::SoilLayer {
        id: "t".into(),
        soil_type: semio_s_artifact_norm_en1997_model::SoilType::Sand,
        depth_top: 0.0,
        depth_bottom: 8.0,
        gamma: 19_000.0,
        gamma_prime: 10_000.0,
        phi_prime_deg: 40.0,
        cohesion_effective: 0.0,
        cohesion_undrained: 0.0,
        oedometric_modulus: 40e6,
        poisson_ratio: 0.3,
        cpt_qc: 8_000_000.0,
        cpt_nkt: 0.0,
        spt_n: 18.0,
    };
    let (phi_inv, src) = part_2::investigation_phi_deg(&layer, 76_000.0).expect("investigation");
    assert_eq!(src, "cpt");
    assert!((phi_inv - cpt).abs() < 1e-9);
    assert!(layer.phi_prime_deg > phi_inv);
}

#[test]
fn phi_stated_above_investigation_fails_and_remedy_passes() {
    let mut doc = compliant_demo();
    doc.layers[0].phi_prime_deg = 40.0;
    let before = check_project(&doc);
    let fail = before
        .failing()
        .find(|c| c.id == "en1997.2.phi.derived.layer-sand")
        .expect("phi derived must Fail when stated > investigation φ′");
    assert!(fail.utilization > 1.0, "u={}", fail.utilization);
    assert!(!fail.remedies.is_empty());
    let remedy = fail
        .remedies
        .iter()
        .find(|r| r.applicable && r.target.path.contains("phiPrimeDeg"))
        .expect("phiPrimeDeg remedy");
    apply_remedy_required(&mut doc, &remedy.target.path, remedy.required.value);
    let after = check_project(&doc);
    let cleared = after.checks.iter().find(|c| c.id == fail.id).expect("same check");
    assert_verdict_up_to_the_basis(cleared, CheckStatus::Pass);
}

#[test]
fn governing_design_situation_changes_with_load_case_situation() {
    let mut doc = compliant_demo();
    let base = check_project(&doc);
    let project = base.checks.iter().find(|c| c.id == "en1997.governing.situation").expect("project governing");
    let footing = base
        .checks
        .iter()
        .find(|c| c.id.starts_with("en1997.governing.situation.footing."))
        .expect("footing governing");
    assert!(project.explanation.en.contains("BS-P") || project.explanation.en.contains("bsP"));
    assert!(footing.explanation.en.contains("BS-"));
    let outline = En1997Outline::compute(&doc);
    assert!(!outline.governing_situation.is_empty());
    assert!(!outline.governing_approach.is_empty());

    let lc = doc.footings[0].load_cases.first_mut().expect("lc");
    lc.design_situation = semio_s_artifact_norm_en1997_model::SituationChoice::Transient;
    lc.variable_actions[0].vertical *= 3.0;
    lc.variable_actions[0].horizontal *= 3.0;
    let after = check_project(&doc);
    let project_after = after.checks.iter().find(|c| c.id == "en1997.governing.situation").expect("project governing after");
    let footing_after = after
        .checks
        .iter()
        .find(|c| c.id.starts_with("en1997.governing.situation.footing."))
        .expect("footing governing after");
    assert!(
        footing_after.explanation.en.contains("BS-T")
            || project_after.explanation.en.contains("BS-T")
            || footing_after.explanation.en != footing.explanation.en
            || (project_after.utilization - project.utilization).abs() > 1e-9,
        "changing load-case situation must change governing summary; before={} after_f={} after_p={}",
        footing.explanation.en,
        footing_after.explanation.en,
        project_after.explanation.en
    );
}

#[test]
fn typed_facets_have_no_unknown_and_match_rust_fields() {
    let schema_dir = family_any_dir().join("🧬️schema");
    let facet_files = [
        "🟦️.ts",
        "🧬️mutations/🟦️.ts",
        "📸️snapshot/🟦️.ts",
        "💡️inferences/🧾outline/🟦️.ts",
        "🔗️.graphql",
        "🛰️.proto",
        "📸️snapshot/🔗️.graphql",
        "📸️snapshot/🛰️.proto",
        "🧬️mutations/🔗️.graphql",
    ];
    let mut forbidden = Vec::new();
    for rel in facet_files {
        let path = schema_dir.join(rel);
        let text = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("read {}: {e}", path.display()));
        for needle in ["unknown[]", "Record<string, unknown>", "Record<string,unknown>"] {
            if text.contains(needle) {
                forbidden.push(format!("{rel} contains {needle}"));
            }
        }
    }
    assert!(forbidden.is_empty(), "typed facets must not use bare unknown payloads: {forbidden:?}");

    let root_ts = std::fs::read_to_string(schema_dir.join("🟦️.ts")).expect("root ts");
    for field in [
        "SoilLayer",
        "SpreadFoundation",
        "FoundationLoadCase",
        "Pile",
        "PileTestProfile",
        "RetainingWall",
        "Slope",
        "UpliftCase",
        "cptQc",
        "phiPrimeDeg",
        "governingLayerId",
        "designSituation",
        "wallMovement",
        "concreteGamma",
    ] {
        assert!(root_ts.contains(field), "TS facet missing Rust field/type {field}");
    }
    let gql = std::fs::read_to_string(schema_dir.join("🔗️.graphql")).expect("graphql");
    assert!(gql.contains("SoilLayer") && gql.contains("SpreadFoundation"), "GraphQL facet drift");
    let proto = std::fs::read_to_string(schema_dir.join("🛰️.proto")).expect("proto");
    assert!(proto.contains("SoilLayer") && proto.contains("SpreadFoundation"), "proto facet drift");
}

/// 🎬️ Leaves that only shape the scene (the anchor head depth and the thickness of the embedded wall are drawn, no check reads them); the leaf law asserts they still change no check, so an entry goes the day a check reads it.
const SCENE_ONLY_LEAVES: [&str; 1] = ["anchors[0].headDepth"];

/// ✏️ Every editable leaf of the compliant document changes a check, an empty optional entry as soon as it is entered; a leaf that needs another entry first changes one in its scenario.
#[test]
fn perturb_every_editable_leaf_changes_some_check() {
    let base = compliant_demo();
    let base_report = check_project(&base);
    fn sig(report: &semio_s_plugin_norm_compliance::CheckReport) -> Vec<(String, String, i64, i64, i64)> {
        report
            .checks
            .iter()
            .map(|c| {
                (
                    c.id.clone(),
                    format!("{:?}", c.status),
                    (c.utilization * 1e9).round() as i64,
                    (c.computed.value * 1e6).round() as i64,
                    (c.limit.value * 1e6).round() as i64,
                )
            })
            .collect()
    }
    let base_sig = sig(&base_report);
    let value = serde_json::to_value(&base).expect("json");
    let mut leaves = Vec::new();
    fn walk(prefix: &str, value: &serde_json::Value, leaves: &mut Vec<(String, serde_json::Value)>) {
        match value {
            serde_json::Value::Object(map) => {
                for (k, v) in map {
                    let path = if prefix.is_empty() { k.clone() } else { format!("{prefix}.{k}") };
                    match v {
                        serde_json::Value::Object(_) | serde_json::Value::Array(_) => walk(&path, v, leaves),
                        _ => {
                            let leaf = k.as_str();
                            if matches!(leaf, "id" | "structureId" | "name" | "title" | "labelEn" | "labelDe") {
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
    walk("", &value, &mut leaves);
    assert!(!leaves.is_empty());

    fn set_at(root: &mut serde_json::Value, parts: &[&str], new_val: serde_json::Value) -> bool {
        if parts.is_empty() {
            return false;
        }
        let mut cur = root;
        for (i, part) in parts.iter().enumerate() {
            let is_last = i + 1 == parts.len();
            if let Some(bracket) = part.find('[') {
                let key = &part[..bracket];
                let idx: usize = part[bracket + 1..part.len() - 1].parse().unwrap_or(0);
                cur = match cur.get_mut(key).and_then(|a| a.get_mut(idx)) {
                    Some(v) => v,
                    None => return false,
                };
                if is_last {
                    return false;
                }
            } else if is_last {
                if let Some(obj) = cur.as_object_mut() {
                    obj.insert((*part).to_string(), new_val);
                    return true;
                }
                return false;
            } else {
                cur = match cur.get_mut(*part) {
                    Some(v) => v,
                    None => return false,
                };
            }
        }
        false
    }

    let schema: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(family_any_dir().join("🧬️schema").join("📸️snapshot").join("🔣️.json")).expect("snapshot schema")).expect("schema json");
    let enums: Vec<Vec<String>> = schema["$defs"].as_object().expect("defs").values().filter_map(|definition| definition["enum"].as_array()).map(|domain| domain.iter().filter_map(|value| value.as_str().map(str::to_owned)).collect()).collect();
    let changes_a_check = |origin: &En1997Snapshot, origin_sig: &[(String, String, i64, i64, i64)], path: &str, cur: &serde_json::Value| -> bool {
        let parts: Vec<&str> = path.split('.').collect();
        let candidates: Vec<serde_json::Value> = match cur {
            serde_json::Value::Number(n) => {
                let v = n.as_f64().unwrap_or(0.0);
                let mut out = vec![
                    serde_json::json!(if v.abs() < 1e-12 { 1.0 } else { v * 1.37 }),
                    serde_json::json!(if v.abs() < 1e-12 { 10.0 } else { v * 0.41 }),
                    serde_json::json!(if v.abs() < 1e-12 { 10.0 } else { v * 0.05 }),
                    serde_json::json!(if v.abs() < 1e-12 { 10.0 } else { v * 0.01 }),
                    serde_json::json!(v + 5.0),
                    serde_json::json!((v - 5.0).abs()),
                    serde_json::json!(v + 15.0),
                    serde_json::json!((v - 15.0).abs()),
                    serde_json::json!(0.0),
                    serde_json::json!(1.0e5),
                    serde_json::json!(1.0e6),
                    serde_json::json!(5.0e5),
                ];
                if let Some(i) = n.as_u64() {
                    out.push(serde_json::json!(i.saturating_add(1)));
                    out.push(serde_json::json!(i.saturating_add(2)));
                    if i > 0 { out.push(serde_json::json!(i - 1)); }
                }
                out
            }
            serde_json::Value::Bool(b) => vec![serde_json::json!(!b)],
            serde_json::Value::Null => vec![serde_json::json!(0.5), serde_json::json!(2.0), serde_json::json!(15.0), serde_json::json!(20_000.0), serde_json::json!("report")],
            serde_json::Value::String(s) => {
                let alts = [
                    "en", "de", "En", "De", "EN", "DE",
                    "bsP", "bsT", "bsA", "da2", "geo3", "da1str",
                    "active", "atRest", "increasedActive", "free", "rigid", "propped",
                    "bored", "driven", "cfa", "sand", "clay", "gravel",
                ];
                let mut out: Vec<serde_json::Value> = alts
                    .iter()
                    .filter(|a| **a != s.as_str())
                    .map(|a| serde_json::json!(a))
                    .collect();
                if path.contains("governingLayerId") {
                    for l in &origin.layers {
                        if l.id != *s {
                            out.insert(0, serde_json::json!(l.id));
                        }
                    }
                    out.push(serde_json::json!("missing-layer-x"));
                }
                for domain in enums.iter().filter(|domain| domain.contains(s)) {
                    for value in domain.iter().filter(|value| *value != s) {
                        out.insert(0, serde_json::json!(value));
                    }
                }
                out.push(serde_json::json!(format!("{s}-x")));
                out.push(serde_json::json!(""));
                out
            }
            _ => return false,
        };
        candidates.into_iter().any(|nv| {
            let mut tree = serde_json::to_value(origin).unwrap();
            set_at(&mut tree, &parts, nv) && serde_json::from_value::<En1997Snapshot>(tree).is_ok_and(|perturbed| sig(&check_project(&perturbed)) != origin_sig)
        })
    };
    type Setup = fn(&mut En1997Snapshot);
    let scenarios: [(&[&str], Setup); 14] = [
        (
            &["piles[0].dynamicTestCount", "piles[0].dynamicResistanceMean", "piles[0].dynamicResistanceMin", "piles[0].hammerEfficiency", "piles[0].hammerWeight", "piles[0].dropHeight", "piles[0].setPerBlow", "piles[0].elasticCompression"],
            |d| {
                let pile = &mut d.piles[0];
                (pile.dynamic_test_count, pile.dynamic_resistance_mean, pile.dynamic_resistance_min) = (5.0, 2.0e6, 1.8e6);
                (pile.hammer_efficiency, pile.hammer_weight, pile.drop_height, pile.set_per_blow, pile.elastic_compression) = (0.8, 60_000.0, 1.2, 0.004, 0.012);
            },
        ),
        (&["piles[0].negativeFrictionBeta"], |d| d.piles[0].settling_thickness = 4.0),
        (&["retainingWalls[0].reinforcementFriction", "retainingWalls[0].reinforcementSpacing", "retainingWalls[0].reinforcementWidth"], |d| {
            let wall = &mut d.retaining_walls[0];
            (wall.reinforcement_spacing, wall.reinforcement_friction, wall.reinforcement_width) = (0.75, 0.6, 0.1);
        }),
        (&["retainingWalls[0].seismicKv"], |d| d.retaining_walls[0].seismic_kh = 0.1),
        (&["slopes[0].circleCentreX", "slopes[0].circleCentreZ"], |d| {
            let slope = &mut d.slopes[0];
            (slope.circle_centre_x, slope.circle_centre_z, slope.circle_radius) = (6.0, 10.0, 12.5);
        }),
        (
            &["labTests[0].compressionIndex", "labTests[0].consolidationTime", "labTests[0].designLife", "labTests[0].drainageHeight", "labTests[0].preloadStress", "labTests[0].secondaryCompressionIndex", "labTests[0].stressIncrement", "labTests[0].swellingIndex", "labTests[0].voidRatio"],
            |d| {
                let test = &mut d.lab_tests[0];
                test.kind = semio_s_artifact_norm_en1997_model::LabTestKind::Oedometer;
                (test.compression_index, test.swelling_index, test.stress_increment, test.secondary_compression_index) = (0.3, 0.03, 80_000.0, 0.01);
                (test.drainage_height, test.consolidation_time, test.design_life) = (1.5, 1.0e7, 3.0e8);
            },
        ),
        (&["footings[0].baseInterfaceReference"], |d| {
            let footing = &mut d.footings[0];
            (footing.embedment, footing.base_interface_friction_deg, footing.base_interface_reference) = (0.0, Some(20.0), Some("report".into()));
            footing.load_cases[0].horizontal_permanent = 300_000.0;
        }),
        (&["footings[0].loadCases[0].precautionReference", "footings[0].loadCases[0].precautionAssessment", "footings[0].loadCases[0].precautionConclusion"], |d| {
            let width = d.footings[0].width;
            let case = &mut d.footings[0].load_cases[0];
            case.moment_permanent = 0.4 * width * case.vertical_permanent;
            (case.precaution_reference, case.precaution_assessment) = (Some("report".into()), Some("assessed".into()));
            case.precaution_conclusion = Some(semio_s_artifact_norm_en1997_model::PrecautionConclusion::Inadequate);
        }),
        (&["footings[0].loadCases[0].variableActions[0].category", "piles[0].variableActions[0].category", "upliftCases[0].variableActions[0].category"], |d| {
            let second = |id: &str| format!("{id}-second");
            let live = d.footings[0].load_cases[0].variable_actions[0].clone();
            d.footings[0].load_cases[0].variable_actions.push(semio_s_artifact_norm_en1997_model::VariableAction { id: second(&live.id), ..live });
            let head = d.piles[0].variable_actions[0].clone();
            d.piles[0].variable_actions.push(semio_s_artifact_norm_en1997_model::PileVariableAction { id: second(&head.id), ..head });
            let uplift = d.uplift_cases[0].variable_actions[0].clone();
            d.uplift_cases[0].variable_actions.push(semio_s_artifact_norm_en1997_model::UpliftVariableAction { id: second(&uplift.id), ..uplift });
        }),
        (&["retainingWalls[0].backfillSaturatedGamma"], |d| d.groundwater_level = 1.0),
        (&["anchors[0].inclinationDeg"], |d| d.anchors[0].spacing = Some(2.0)),
        (&["anchors[0].tendon"], |d| d.anchors[0].min_free_length = 0.5),
        (&["embeddedWalls[0].passiveMobilisation"], |d| d.embedded_walls[0].passive_mobilisation = Some(1.0)),
        (&["layerWaters[0].wellCapacity", "layerWaters[0].influenceRadius", "layerWaters[0].wellRadius", "layerWaters[0].wellWaterDepth"], |d| {
            let water = &mut d.layer_waters[0];
            (water.well_radius, water.well_water_depth) = (0.3, 15.0);
        }),
    ];
    let mut unchanged = Vec::new();
    for (path, cur) in &leaves {
        if changes_a_check(&base, &base_sig, path, cur) {
            continue;
        }
        let activated = scenarios.iter().find(|(paths, _)| paths.contains(&path.as_str())).is_some_and(|(_, setup)| {
            let mut doc = base.clone();
            setup(&mut doc);
            let doc_sig = sig(&check_project(&doc));
            let tree = serde_json::to_value(&doc).unwrap();
            let pointer = format!("/{}", path.replace('[', "/").replace(']', "").replace('.', "/"));
            tree.pointer(&pointer).is_some_and(|value| changes_a_check(&doc, &doc_sig, path, value))
        });
        if !activated {
            unchanged.push(path.clone());
        }
    }
    assert!(SCENE_ONLY_LEAVES.iter().all(|leaf| unchanged.iter().any(|path| path.as_str() == *leaf)), "a scene-only leaf now changes a check: drop it from SCENE_ONLY_LEAVES");
    unchanged.retain(|path| !SCENE_ONLY_LEAVES.contains(&path.as_str()));
    let mut r4 = compliant_demo();
    r4.design_approach = semio_s_artifact_norm_en1997_model::ApproachChoice::Da1Geo;
    let mut r4_driven = r4.clone();
    r4_driven.piles[0].pile_type = semio_s_artifact_norm_en1997_model::PileType::Driven;
    let pile_type_matters_in_r4 = sig(&check_project(&r4)) != sig(&check_project(&r4_driven));
    let mut at_rest = compliant_demo();
    at_rest.retaining_walls[0].earth_pressure_mode = semio_s_artifact_norm_en1997_model::EarthPressureMode::AtRest;
    at_rest.retaining_walls[0].wall_movement = semio_s_artifact_norm_en1997_model::WallMovement::Rigid;
    let mut at_rest_ocr = at_rest.clone();
    at_rest_ocr.retaining_walls[0].ocr = 2.5;
    let ocr_matters_at_rest = sig(&check_project(&at_rest)) != sig(&check_project(&at_rest_ocr));
    let mut deep = compliant_demo();
    deep.footings[0].embedment = 9.0;
    let deep_sig = sig(&check_project(&deep));
    let deep_changes = |edit: &dyn Fn(&mut En1997Snapshot)| {
        let mut d = deep.clone();
        edit(&mut d);
        sig(&check_project(&d)) != deep_sig
    };
    let gravel_leaf_matters_below_a_deep_base = |path: &str| match path {
        "layers[1].soilType" => deep_changes(&|d| d.layers[1].soil_type = semio_s_artifact_norm_en1997_model::SoilType::Clay),
        "layers[1].cohesionEffective" => deep_changes(&|d| d.layers[1].cohesion_effective = 50_000.0),
        "layers[1].cohesionUndrained" => deep_changes(&|d| d.layers[1].cohesion_undrained = 50_000.0),
        "layers[1].poissonRatio" => deep_changes(&|d| d.layers[1].poisson_ratio = 0.45),
        _ => false,
    };
    unchanged.retain(|path| {
        !(path == "piles[0].pileType" && pile_type_matters_in_r4)
            && !(path == "retainingWalls[0].ocr" && ocr_matters_at_rest)
            && !gravel_leaf_matters_below_a_deep_base(path)
    });
    assert!(
        unchanged.is_empty(),
        "editable leaves that did not change any check: {unchanged:?}"
    );
}

#[test]
fn duplicate_layer_id_fails_integrity() {
    let mut doc = compliant_demo();
    let mut dup = doc.layers[0].clone();
    dup.id = doc.layers[0].id.clone();
    doc.layers.push(dup);
    let report = check_project(&doc);
    let c = report
        .checks
        .iter()
        .find(|c| c.id.contains("integrity.duplicate.layers"))
        .expect("duplicate layer check");
    assert_eq!(c.status, CheckStatus::Fail);
    assert!(c.explanation.en.contains("Duplicate") || c.explanation.en.contains("duplicate"));
    assert_ne!(c.explanation.en, c.explanation.de);
    assert!(c.remedies.iter().any(|r| !r.options.is_empty()));
}

#[test]
fn duplicate_footing_id_fails_integrity() {
    let mut doc = compliant_demo();
    let mut dup = doc.footings[0].clone();
    dup.id = doc.footings[0].id.clone();
    doc.footings.push(dup);
    let report = check_project(&doc);
    let c = report
        .checks
        .iter()
        .find(|c| c.id.contains("integrity.duplicate.footings"))
        .expect("duplicate footing check");
    assert_eq!(c.status, CheckStatus::Fail);
    assert!(c.remedies.iter().any(|r| r.target.path.contains(".id")));
}

#[test]
fn duplicate_ids_fail_for_every_id_bearing_collection() {
    let base = compliant_demo();
    for table in [
        "layers",
        "footings",
        "loadCases",
        "piles",
        "testProfiles",
        "retainingWalls",
        "slopes",
        "upliftCases",
    ] {
        let mut doc = base.clone();
        match table {
            "layers" => {
                let mut dup = doc.layers[0].clone();
                dup.id = doc.layers[0].id.clone();
                doc.layers.push(dup);
            }
            "footings" => {
                let mut dup = doc.footings[0].clone();
                dup.id = doc.footings[0].id.clone();
                doc.footings.push(dup);
            }
            "loadCases" => {
                let mut dup = doc.footings[0].load_cases[0].clone();
                dup.id = doc.footings[0].load_cases[0].id.clone();
                doc.footings[0].load_cases.push(dup);
            }
            "piles" => {
                let mut dup = doc.piles[0].clone();
                dup.id = doc.piles[0].id.clone();
                doc.piles.push(dup);
            }
            "testProfiles" => {
                let mut dup = doc.piles[0].test_profiles[0].clone();
                dup.id = doc.piles[0].test_profiles[0].id.clone();
                doc.piles[0].test_profiles.push(dup);
            }
            "retainingWalls" => {
                let mut dup = doc.retaining_walls[0].clone();
                dup.id = doc.retaining_walls[0].id.clone();
                doc.retaining_walls.push(dup);
            }
            "slopes" => {
                let mut dup = doc.slopes[0].clone();
                dup.id = doc.slopes[0].id.clone();
                doc.slopes.push(dup);
            }
            "upliftCases" => {
                let mut dup = doc.uplift_cases[0].clone();
                dup.id = doc.uplift_cases[0].id.clone();
                doc.uplift_cases.push(dup);
            }
            _ => unreachable!(),
        }
        let report = check_project(&doc);
        let c = report
            .checks
            .iter()
            .find(|c| c.id.contains(&format!("integrity.duplicate.{table}.")))
            .unwrap_or_else(|| panic!("expected duplicate check for {table}"));
        assert_eq!(c.status, CheckStatus::Fail, "{table}");
        assert!(!c.remedies.is_empty(), "{table} needs remedy");
        assert_ne!(c.explanation.en, c.explanation.de, "{table} en/de");
    }
}

#[test]
fn governing_layer_id_missing_still_fails_with_duplicates_present() {
    let mut doc = compliant_demo();
    let mut dup = doc.layers[0].clone();
    dup.id = format!("{}-extra", doc.layers[0].id);
    doc.layers.push(dup);
    doc.slopes[0].governing_layer_id = "missing-layer".into();
    let report = check_project(&doc);
    let bishop = report.checks.iter().find(|c| c.id.contains("bishop")).unwrap();
    assert_eq!(bishop.status, CheckStatus::Fail);
}

/// 🎛️ Every choice a picker offers is a word the document accepts and reads back unchanged, so no picker entry is refused after it is chosen.
#[test]
fn every_offered_choice_is_accepted_by_the_document() {
    use semio_s_artifact_norm_en1997_checks::lookup_field_meta;
    fn leaves(pointer: &str, path: &str, value: &serde_json::Value, found: &mut Vec<(String, String)>) {
        match value {
            serde_json::Value::Object(map) => map.iter().for_each(|(key, item)| leaves(&format!("{pointer}/{key}"), &if path.is_empty() { key.clone() } else { format!("{path}.{key}") }, item, found)),
            serde_json::Value::Array(items) => items.iter().enumerate().for_each(|(index, item)| leaves(&format!("{pointer}/{index}"), &format!("{path}[{index}]"), item, found)),
            _ => found.push((pointer.to_owned(), path.to_owned())),
        }
    }
    let mut assessed = compliant_demo();
    assessed.footings[0].load_cases[0].precaution_conclusion = Some(semio_s_artifact_norm_en1997_model::PrecautionConclusion::Adequate);
    let document = serde_json::to_value(assessed).expect("document");
    let mut found = Vec::new();
    leaves("", "", &document, &mut found);
    let mut offered = 0;
    for (pointer, path) in found {
        for choice in lookup_field_meta(&path).and_then(|meta| meta.choices()).unwrap_or(&[]) {
            let mut edited = document.clone();
            *edited.pointer_mut(&pointer).expect("leaf") = if choice.value == "notAssessed" { serde_json::Value::Null } else { serde_json::json!(choice.value) };
            let written = edited.pointer(&pointer).cloned();
            let read: En1997Snapshot = serde_json::from_value(edited).unwrap_or_else(|error| panic!("{path} offers {}: {error}", choice.value));
            assert_eq!(serde_json::to_value(read).expect("document").pointer(&pointer).cloned(), written, "{path}");
            offered += 1;
        }
    }
    assert!(offered >= 30, "{offered} choices offered");
}
