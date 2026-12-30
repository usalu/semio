use semio_s_artifact_norm_vdi3805_inferences::*;
use semio_s_plugin_norm_compliance::CheckStatus;
use std::collections::BTreeSet;
use semio_s_artifact_norm_vdi3805_model::{all_conforming_blatt_examples, conforming_blatt_dataset, conforming_valve_dataset, nonconforming_blatt_dataset, nonconforming_valve_dataset, AccessoryLink, CompositionLink, EditionProfileChoice, GenericAttributes, RadiatorAttributes, RecordFamilyId, SheetAttributes, SheetId, Vdi3805Snapshot, ASSESSED_BLATT_SHEETS};

#[semio_framework_async_macros::async_test]
async fn evaluate_valve_dataset_fails_no_check() {
    let report = evaluate(&conforming_valve_dataset());
    assert_eq!(report.failing().count(), 0);
    assert!(report.unverified().any(|check| check.id.starts_with("vdi3805.2.recordSchema.")));
    assert!(report.checks.iter().any(|c| c.id == "vdi3805.2.sync.VLV-50-001" && c.status == CheckStatus::Pass));
    assert!(!report.checks.iter().any(|c| c.clause.part == "io" || c.clause.part == "registry" || c.clause.part == "catalog"));
}

#[semio_framework_async_macros::async_test]
async fn evaluate_nonconforming_dataset_has_multiple_fails_with_remedies() {
    let report = evaluate(&nonconforming_valve_dataset());
    let fails: Vec<_> = report.failing().collect();
    for fail in &fails {
        assert!(!fail.remedies.is_empty(), "fail {} must carry a remedy", fail.id);
        assert!(!fail.title.en.is_empty() && !fail.title.de.is_empty());
        assert!(!fail.explanation.en.is_empty() && !fail.explanation.de.is_empty());
    }
    let ids: Vec<&str> = fails.iter().map(|check| check.id.as_str()).collect();
    assert_eq!(ids, ["vdi3805.1.structure.catalog-file-recordCount", "vdi3805.1.structure.catalog-products-0-configuration-geometryRef", "vdi3805.2.authority.VLV-50-001", "vdi3805.12.historical.HIST-12"]);
}

#[semio_framework_async_macros::async_test]
async fn valve_min_kvs_worked_example_dn50() {
    let mut doc = conforming_valve_dataset();
    if let SheetAttributes::ValveHeating(ref mut a) = doc.catalog.products[0].configuration.attributes {
        a.kvs_m3_s = 0.5 / 3600.0;
    }
    semio_s_artifact_norm_vdi3805_model::sync_typed_attributes_into_records(&mut doc.catalog.products[0]);
    let report = evaluate(&doc);
    let kvs = report.checks.iter().find(|c| c.id.contains("vdi3805.2.kvs")).expect("kvs check");
    assert_eq!(kvs.status, CheckStatus::UnverifiedBasis);
    assert!((kvs.utilization - 5.0).abs() < 1e-9);
    let remedy = &kvs.remedies[0];
    assert!((remedy.required.value - 2.5 / 3600.0).abs() < 1e-12);
    assert!(remedy.applicable);
}

#[semio_framework_async_macros::async_test]
async fn remedy_law_applicable_writes_improve_or_pass() {
    let mut doc = nonconforming_valve_dataset();
    let report = evaluate(&doc);
    for fail in report.failing() {
        for remedy in fail.remedies.iter() {
            if !remedy.applicable {
                continue;
            }
            if remedy.target.path.ends_with("kvsM3S") {
                if let SheetAttributes::ValveHeating(ref mut a) = doc.catalog.products[0].configuration.attributes {
                    a.kvs_m3_s = remedy.required.value;
                }
                semio_s_artifact_norm_vdi3805_model::sync_typed_attributes_into_records(&mut doc.catalog.products[0]);
                let next = evaluate(&doc);
                let again = next.checks.iter().find(|c| c.id == fail.id);
                assert!(again.is_none_or(|c| c.status == CheckStatus::Pass || c.utilization <= 1.0), "kvs remedy on {} did not fix", fail.id);
            }
            if remedy.target.path.ends_with(".dn") || remedy.target.path.ends_with("attributes.dn") {
                if let SheetAttributes::ValveHeating(ref mut a) = doc.catalog.products[0].configuration.attributes {
                    a.dn = remedy.required.value as u16;
                }
                semio_s_artifact_norm_vdi3805_model::sync_typed_attributes_into_records(&mut doc.catalog.products[0]);
                let next = evaluate(&doc);
                let again = next.checks.iter().find(|c| c.id == fail.id);
                assert!(again.is_none_or(|c| c.status == CheckStatus::Pass || c.utilization <= 1.0), "dn remedy on {} did not fix", fail.id);
            }
            if remedy.target.path.contains("recordCount") {
                doc.catalog.file.record_count = remedy.required.value as u32;
                doc.catalog.file.record_count = remedy.required.value as u32;
                let next = evaluate(&doc);
                assert!(next.checks.iter().find(|c| c.id == fail.id).is_none_or(|c| c.status != CheckStatus::Fail));
            }
        }
    }
}

#[semio_framework_async_macros::async_test]
async fn reserved_sheet_returns_not_applicable() {
    let doc = Vdi3805Snapshot::default();
    let result = part_15::check(&doc);
    assert_eq!(result.status, CheckStatus::NotApplicable);
    let result = part_67::check(&doc);
    assert_eq!(result.status, CheckStatus::NotApplicable);
}

#[semio_framework_async_macros::async_test]
async fn historical_part_check_respects_strict_mode() {
    let mut doc = nonconforming_valve_dataset();
    let result = part_12::check(&doc);
    assert_eq!(result.status, CheckStatus::Fail);
    doc.strict_mode = false;
    let result = part_12::check(&doc);
    assert_eq!(result.status, CheckStatus::UnverifiedBasis);
}

#[semio_framework_async_macros::async_test]
async fn multi_profile_part_check_not_applicable_without_product() {
    let doc = Vdi3805Snapshot::default();
    let result = part_08::check(&doc);
    assert_eq!(result.status, CheckStatus::NotApplicable);
}

#[semio_framework_async_macros::async_test]
async fn radiator_heat_exponent_bounds() {
    let mut doc = conforming_valve_dataset();
    doc.catalog.products[0].sheet = SheetId(6);
    doc.catalog.products[0].configuration.attributes = SheetAttributes::Radiator(RadiatorAttributes {
        standard_output_w: 1200.0,
        heat_exponent_n: 0.5,
        length_m: 1.0,
        height_m: 0.6,
        depth_m: 0.1,
        connection_type: "side".into(),
    });
    let report = evaluate(&doc);
    let n = report.checks.iter().find(|c| c.id.contains("vdi3805.6.n")).expect("n check");
    assert_eq!((n.status, n.remedies.len()), (CheckStatus::UnverifiedBasis, 1));
}

#[semio_framework_async_macros::async_test]
async fn evaluate_reaches_claimed_product_sheets_when_present() {
    let report = evaluate(&conforming_valve_dataset());
    let parts: BTreeSet<_> = report.checks.iter().map(|c| c.part.clone()).collect();
    assert!(parts.iter().any(|p| p.contains("Blatt 1")));
    assert!(parts.iter().any(|p| p.contains("Blatt 2")));
}

#[semio_framework_async_macros::async_test]
async fn unsupported_sheet_profile_is_unverified() {
    let mut doc = conforming_valve_dataset();
    doc.catalog.products[0].sheet = SheetId(8);
    doc.catalog.products[0].configuration.attributes = SheetAttributes::Generic(GenericAttributes::default());
    doc.catalog.products[0].records.retain(|r| r.family.0 == RecordFamilyId::R100);
    doc.edition_profile.cold_insert("8".into(), EditionProfileChoice::Current);
    let report = evaluate(&doc);
    assert!(report.unverified().any(|c| c.id == "vdi3805.8.recordSchema.VLV-50-001"));
    assert!(!report.checks.iter().any(|c| c.id.starts_with("vdi3805.8.mandatory") || c.id == "vdi3805.8.edition_profile"));
}

#[semio_framework_async_macros::async_test]
async fn curve_monotonicity_remedy_path_is_scalar_point_y() {
    let mut doc = conforming_valve_dataset();
    let curve = doc.curves.get_mut("curve-kvs").expect("curve");
    curve.points = vec![semio_s_artifact_norm_vdi3805_model::CurvePoint { x: 0.0, y: 1.0 }, semio_s_artifact_norm_vdi3805_model::CurvePoint { x: 50.0, y: 0.5 }, semio_s_artifact_norm_vdi3805_model::CurvePoint { x: 100.0, y: 4.5 }];
    let report = evaluate(&doc);
    let fail = report.checks.iter().find(|c| c.id.contains(".curve.") && c.status == CheckStatus::UnverifiedBasis && !c.remedies.is_empty()).expect("curve fail");
    let remedy = &fail.remedies[0];
    assert!(remedy.applicable);
    assert!(remedy.target.path.contains("points[") && remedy.target.path.ends_with(".y"), "path={}", remedy.target.path);
}

#[semio_framework_async_macros::async_test]
async fn apply_remedy_repairs_a_curve_that_runs_back() {
    use semio_s_plugin_norm_app_surface::set_value_at_path;
    use semio_framework_value::FromValue;
use semio_framework_value::ToValue;

    let mut doc = conforming_valve_dataset();
    let curve = doc.curves.get_mut("curve-kvs").expect("curve");
    curve.points = vec![semio_s_artifact_norm_vdi3805_model::CurvePoint { x: 0.0, y: 1.0 }, semio_s_artifact_norm_vdi3805_model::CurvePoint { x: 50.0, y: 0.5 }, semio_s_artifact_norm_vdi3805_model::CurvePoint { x: 100.0, y: 4.5 }];
    let before = evaluate(&doc);
    let fail = before.checks.iter().find(|c| c.id.contains(".curve.") && c.status == CheckStatus::UnverifiedBasis && !c.remedies.is_empty()).expect("curve fail");
    let remedy = &fail.remedies[0];
    assert!(remedy.applicable);
    let mut tree = doc.to_value();
    set_value_at_path(&mut tree, &remedy.target.path, semio_framework_value::DslValue::float(remedy.required.value)).expect("set_value_at_path");
    let fixed = Vdi3805Snapshot::from_value(tree).expect("decode");
    let after = evaluate(&fixed);
    let again = after.checks.iter().find(|c| c.id == fail.id);
    assert_eq!(again.map(|c| (c.status, c.remedies.len())), Some((CheckStatus::UnverifiedBasis, 0)), "curve after the path write");
}

#[semio_framework_async_macros::async_test]
async fn product_paths_use_id_selectors() {
    let report = evaluate(&nonconforming_valve_dataset());
    let with_path = report.failing().flat_map(|c| c.remedies.iter()).find(|r| r.target.path.contains("catalog.products"));
    assert!(with_path.is_some_and(|r| r.target.path.contains("[id=")), "expected [id=] selector, got {:?}", with_path.map(|r| &r.target.path));
}

#[semio_framework_async_macros::async_test]
async fn operative_sheets_without_product_are_not_applicable() {
    let doc = conforming_valve_dataset();
    assert_eq!(part_04::check(&doc).status, CheckStatus::NotApplicable);
    assert_eq!(part_60::check(&doc).status, CheckStatus::NotApplicable);
    assert_eq!(part_17::check(&doc).status, CheckStatus::NotApplicable);
}

#[semio_framework_async_macros::async_test]
async fn every_emitted_path_resolves() {
    use semio_s_plugin_norm_app_surface::{get_value_at_path, parse_path};
    use semio_framework_value::ToValue;

    for doc in [conforming_valve_dataset(), nonconforming_valve_dataset()] {
        let tree = doc.to_value();
        let report = evaluate(&doc);
        for check in &report.checks {
            if !check.subject.path.is_empty() {
                parse_path(&check.subject.path).unwrap_or_else(|e| panic!("subject path {} parse: {e}", check.subject.path));
                let _ = get_value_at_path(&tree, &check.subject.path);
            }
            for remedy in &check.remedies {
                parse_path(&remedy.target.path).unwrap_or_else(|e| panic!("remedy path {} parse: {e}", remedy.target.path));
                let _ = get_value_at_path(&tree, &remedy.target.path);
            }
        }
    }
}

#[semio_framework_async_macros::async_test]
async fn every_editable_leaf_has_en_de_field_meta() {
    use semio_s_artifact_norm_vdi3805_editor::field_meta::vdi3805_field_meta;
    use semio_framework_value::DslValue;
use semio_framework_value::ToValue;

    fn walk(value: &DslValue, prefix: &str, out: &mut Vec<String>) {
        match value {
            semio_framework_value::DslValue::Object(map) => {
                for (k, v) in map {
                    let path = if prefix.is_empty() { k.clone() } else { format!("{prefix}.{k}") };
                    match v {
                        semio_framework_value::DslValue::Object(_) | semio_framework_value::DslValue::Array(_) => walk(v, &path, out),
                        _ => out.push(path),
                    }
                }
            }
            semio_framework_value::DslValue::Array(items) => {
                for (i, v) in items.iter().enumerate() {
                    let path = format!("{prefix}[{i}]");
                    match v {
                        semio_framework_value::DslValue::Object(_) | semio_framework_value::DslValue::Array(_) => walk(v, &path, out),
                        _ => out.push(path),
                    }
                }
            }
            _ => out.push(prefix.to_string()),
        }
    }

    let doc = conforming_valve_dataset();
    let tree = doc.to_value();
    let mut leaves = Vec::new();
    walk(&tree, "", &mut leaves);
    assert!(!leaves.is_empty(), "expected editable leaves");
    let mut missing = Vec::new();
    for path in &leaves {
        match vdi3805_field_meta(path) {
            Some(spec) if !spec.label.en.is_empty() && !spec.label.de.is_empty() => {}
            other => missing.push((path.clone(), other.map(|m| (m.label.en.to_string(), m.label.de.to_string())))),
        }
    }
    assert!(missing.is_empty(), "missing en+de field meta for leaves ({}) : {missing:?}", missing.len());
}

#[semio_framework_async_macros::async_test]
async fn sync_fail_remedy_targets_writable_attribute_leaf() {
    use semio_s_plugin_norm_app_surface::set_value_at_path;
    use semio_framework_value::FromValue;
use semio_framework_value::ToValue;

    let mut doc = conforming_valve_dataset();
    if let SheetAttributes::ValveHeating(ref mut a) = doc.catalog.products[0].configuration.attributes {
        a.kvs_m3_s = 9.0 / 3600.0;
    }
    let before = evaluate(&doc);
    let fail = before.checks.iter().find(|c| c.id.contains(".sync.") && c.status == CheckStatus::Fail).expect("sync fail");
    let remedy = fail.remedies.iter().find(|r| r.applicable).expect("applicable sync remedy");
    assert!(!remedy.target.path.ends_with(".records"), "sync remedy must not target records root: {}", remedy.target.path);
    assert!(remedy.target.path.contains("attributes"), "path={}", remedy.target.path);
    let mut tree = doc.to_value();
    set_value_at_path(&mut tree, &remedy.target.path, semio_framework_value::DslValue::float(remedy.required.value)).expect("set");
    let fixed = Vdi3805Snapshot::from_value(tree).expect("decode");
    let after = evaluate(&fixed);
    assert!(after.checks.iter().find(|c| c.id == fail.id).is_none_or(|c| c.status == CheckStatus::Pass));
}

#[semio_framework_async_macros::async_test]
async fn unsupported_sheet_profile_has_no_invented_remedy() {
    let mut doc = conforming_valve_dataset();
    doc.catalog.products[0].sheet = SheetId(8);
    doc.catalog.products[0].configuration.attributes = SheetAttributes::Generic(GenericAttributes::default());
    doc.catalog.products[0].records.retain(|r| r.family.0 == RecordFamilyId::R100);
    doc.edition_profile.cold_insert("8".into(), EditionProfileChoice::Current);
    let report = evaluate(&doc);
    let check = report.unverified().find(|c| c.id == "vdi3805.8.recordSchema.VLV-50-001").expect("unverified record schema");
    assert!(check.remedies.is_empty());
}

#[semio_framework_async_macros::async_test]
async fn sheet_routing_uses_product_sheet_even_when_attributes_generic() {
    let mut doc = conforming_valve_dataset();
    doc.catalog.products[0].sheet = SheetId(4);
    doc.catalog.products[0].configuration.attributes = SheetAttributes::Generic(GenericAttributes::default());
    doc.catalog.products[0].records = vec![
        semio_s_artifact_norm_vdi3805_model::NativeRecord {
            family: RecordFamilyId(RecordFamilyId::R210.to_string()),
            fields: vec![
                "210".into(),
                "dn_suction".into(),
                "50".into(),
                "dn_discharge".into(),
                "50".into(),
                "nominal_flow_m3_s".into(),
                "0.0025".into(),
                "nominal_head_m".into(),
                "6".into(),
                "motor_power_w".into(),
                "750".into(),
                "hydraulic_efficiency".into(),
                "0.45".into(),
            ],
            extensions: Default::default(),
        },
    ];
    let report = evaluate(&doc);
    assert!(report.checks.iter().any(|c| c.id.contains("vdi3805.4.") && (c.id.contains(".q.") || c.id.contains(".eta.") || c.id.contains(".sync."))));
    assert!(report.checks.iter().any(|c| c.id.contains(".sync.") && c.status == CheckStatus::Fail), "Generic config vs pump 210 must sync-fail");
}

fn walk_dsl_leaves(prefix: &str, value: &semio_framework_value::DslValue, visit: &mut dyn FnMut(&str, &semio_framework_value::DslValue)) {
    match value {
        semio_framework_value::DslValue::Object(map) => {
            for (k, v) in map.iter() {
                let path = if prefix.is_empty() {
                    if k.contains('.') { format!("[id={k}]") } else { k.clone() }
                } else if k.contains('.') {
                    format!("{prefix}[id={k}]")
                } else {
                    format!("{prefix}.{k}")
                };
                match v {
                    semio_framework_value::DslValue::Object(_) | semio_framework_value::DslValue::Array(_) => walk_dsl_leaves(&path, v, visit),
                    _ => visit(&path, v),
                }
            }
        }
        semio_framework_value::DslValue::Array(items) => {
            for (i, item) in items.iter().enumerate() {
                let id = match item {
                    semio_framework_value::DslValue::Object(map) => map.iter().find(|(k, _)| *k == "id").and_then(|(_, v)| match v {
                        semio_framework_value::DslValue::String(s) => Some(s.clone()),
                        _ => None,
                    }),
                    _ => None,
                };
                let seg = id.map(|id| format!("[id={id}]")).unwrap_or_else(|| format!("[{i}]"));
                let path = format!("{prefix}{seg}");
                match item {
                    semio_framework_value::DslValue::Object(_) | semio_framework_value::DslValue::Array(_) => walk_dsl_leaves(&path, item, visit),
                    _ => visit(&path, item),
                }
            }
        }
        _ => visit(prefix, value),
    }
}

fn is_descriptive_name_or_title_leaf(path: &str) -> bool {
    if path.ends_with(".text") || path.ends_with(".title") || path.ends_with(".shortName") || path.ends_with(".label") {
        return true;
    }
    if path.ends_with(".locale") && path.contains(".title") {
        return true;
    }
    let leaf = path.rsplit(['.', '[']).next().unwrap_or(path);
    matches!(leaf, "name" | "title" | "labelEn" | "labelDe")
}

fn is_reference_or_entity_id_leaf(path: &str) -> bool {
    let leaf = path.rsplit(['.', '[']).next().unwrap_or(path);
    matches!(
        leaf,
        "id" | "accessoryId" | "componentId" | "productId" | "geometryRef"
    ) || leaf.ends_with("Id")
        || leaf.ends_with("Ref")
}

fn report_signature(report: &semio_s_plugin_norm_compliance::CheckReport) -> Vec<(String, String, i64, i64, i64)> {
    report
        .checks
        .iter()
        .map(|c| {
            (
                c.id.clone(),
                if c.status == CheckStatus::Info { c.explanation.en.clone() } else { format!("{:?}", c.status) },
                (c.computed.value * 1e6).round() as i64,
                (c.limit.value * 1e6).round() as i64,
                (c.utilization * 1e6).round() as i64,
            )
        })
        .collect()
}

fn perturb_dsl_leaf(path: &str, value: &semio_framework_value::DslValue) -> Option<semio_framework_value::DslValue> {
    match value {
        semio_framework_value::DslValue::Number(n) => {
            let v = n.as_f64();
            Some(if n.is_integer() {
                let base = if v < 0.0 { (v as i64).saturating_sub(1) as u64 } else { (v as u64).saturating_add(1) };
                semio_framework_value::DslValue::uint(base.max(0))
            } else if path.contains(".points[") || path.contains("si_factor") || path.contains("siFactor") {
                let next = if v.abs() < 1e-12 { -1.0 } else { -v.abs() * 1.5 - 0.5 };
                semio_framework_value::DslValue::float(next)
            } else {
                let next = if v.abs() < 1e-12 { 1.0 } else { v * 1.35 + 0.01 };
                semio_framework_value::DslValue::float(next)
            })
        }
        semio_framework_value::DslValue::Bool(b) => Some(semio_framework_value::DslValue::Bool(!*b)),
        semio_framework_value::DslValue::String(s) => {
            use semio_s_artifact_norm_vdi3805_editor::field_meta::vdi3805_field_meta;
            if is_reference_or_entity_id_leaf(path) {
                return Some(semio_framework_value::DslValue::String("__dangling__".into()));
            }
            if let Some(choices) = vdi3805_field_meta(path).and_then(|m| m.choices()) {
                let alt = choices.iter().map(|c| c.value).find(|c| *c != s.as_str()).unwrap_or("x");
                return Some(semio_framework_value::DslValue::String(alt.to_string()));
            }
            let next = if s.is_empty() { "x".into() } else { format!("{s}__pert") };
            Some(semio_framework_value::DslValue::String(next))
        }
        _ => None,
    }
}

#[semio_framework_async_macros::async_test]
async fn every_editable_leaf_perturbation_changes_a_check() {
    use semio_framework_value::FromValue;
use semio_framework_value::ToValue;
    let subjects: Vec<(String, Vdi3805Snapshot)> = all_conforming_blatt_examples()
        .into_iter()
        .map(|(sheet, doc)| (format!("blatt-{sheet}"), doc))
        .collect();
    let mut inert = Vec::new();
    for (label, base) in subjects {
        let base_report = evaluate(&base);
        let base_sig = report_signature(&base_report);
        let value0 = semio_framework_value::ToValue::to_value(&base);
        let mut leaves = Vec::new();
        walk_dsl_leaves("", &value0, &mut |path, leaf| {
            if path.is_empty() || is_descriptive_name_or_title_leaf(path) {
                return;
            }
            leaves.push((path.to_string(), leaf.clone()));
        });
        for (path, leaf) in leaves {
            let Some(next) = perturb_dsl_leaf(&path, &leaf) else { continue };
            let mut tree = semio_framework_value::ToValue::to_value(&base);
            if semio_s_plugin_norm_app_surface::set_value_at_path(&mut tree, &path, next).is_err() {
                inert.push(format!("{label}:{path} (set failed)"));
                continue;
            }
            let Ok(perturbed) = <Vdi3805Snapshot as FromValue>::from_value(tree) else { continue };
            let refuses_other_text = || {
                let mut tree = semio_framework_value::ToValue::to_value(&base);
                matches!(leaf, semio_framework_value::DslValue::String(_))
                    && semio_s_plugin_norm_app_surface::set_value_at_path(&mut tree, &path, semio_framework_value::DslValue::String("__not_admitted__".into())).is_ok()
                    && <Vdi3805Snapshot as FromValue>::from_value(tree).is_ok_and(|document| report_signature(&evaluate(&document)) != base_sig)
            };
            if report_signature(&evaluate(&perturbed)) == base_sig && !refuses_other_text() {
                inert.push(format!("{label}:{path}"));
            }
        }
    }
    assert!(
        inert.is_empty(),
        "editable leaves that do not influence any check (must wire into prescribed checks, never hide):\n{}",
        inert.join("\n")
    );
}

#[semio_framework_async_macros::async_test]
async fn assessed_blatt_examples_decode_and_evaluate() {
    for sheet in ASSESSED_BLATT_SHEETS {
        let ok = conforming_blatt_dataset(*sheet);
        let report = evaluate(&ok);
        assert!(report.complies() || report.failing().count() == 0, "blatt {sheet} conforming must comply: fails {:?}", report.failing().map(|c| &c.id).collect::<Vec<_>>());
        let bad = nonconforming_blatt_dataset(*sheet);
        let bad_report = evaluate(&bad);
        let fails: Vec<_> = bad_report.failing().collect();
        assert!(!fails.is_empty(), "blatt {sheet} nonconforming has no failure");
        for fail in &fails {
            assert!(!fail.remedies.is_empty(), "blatt {sheet} fail {} needs remedies", fail.id);
            assert!(fail.remedies.iter().any(|r| r.applicable), "blatt {sheet} fail {} needs applicable remedy", fail.id);
        }
    }
}

#[semio_framework_async_macros::async_test]
async fn facet_parity_accessories_components_generic_product_id() {
    let snapshot_graphql = semio_s_artifact_norm_vdi3805_model::SNAPSHOT_LEAVES.graphql;
    let root_graphql = semio_s_artifact_norm_vdi3805_schema::vdi3805_artifact_schema_descriptor().artifact.graphql;
    let snapshot_json = semio_s_artifact_norm_vdi3805_model::SNAPSHOT_LEAVES.json_schema;
    let root_json = semio_s_artifact_norm_vdi3805_schema::vdi3805_artifact_schema_descriptor().artifact.json_schema;
    for (label, text) in [
        ("snapshot.graphql", snapshot_graphql),
        ("root.graphql", root_graphql),
    ] {
        assert!(text.contains("accessories: [AccessoryLink!]!"), "{label} accessories must be AccessoryLink");
        assert!(text.contains("components: [CompositionLink!]!"), "{label} components must be CompositionLink");
        assert!(text.contains("entries: [GenericAttribute!]!"), "{label} GenericAttributes.entries");
        assert!(!text.contains("_placeholder"), "{label} must not stub GenericAttributes");
        assert!(!text.contains("accessories: [String!]!"), "{label} must not use string[] accessories");
    }
    assert!(root_graphql.contains("type CatalogueProduct") && root_graphql.contains("id: String!"), "root CatalogueProduct.id");
    for (label, text) in [("snapshot.json", snapshot_json), ("root.json", root_json)] {
        assert!(text.contains("AccessoryLink"), "{label} AccessoryLink def");
        assert!(text.contains("CompositionLink"), "{label} CompositionLink def");
        assert!(text.contains("GenericAttributes"), "{label} GenericAttributes def");
        let schema: serde_json::Value = serde_json::from_str(text).unwrap_or_else(|error| panic!("{label} parses: {error}"));
        assert_eq!(schema["required"], serde_json::json!(["catalog", "editionProfile", "correctionAsOf", "strictMode", "geometry", "curves", "limits"]), "{label} requires exactly the stored members");
    }
}

#[semio_framework_async_macros::async_test]
async fn dangling_accessory_and_component_ids_fail_with_one_of_existing_product_ids() {
    let mut doc = conforming_valve_dataset();
    let existing: Vec<String> = doc.catalog.products.iter().map(|p| p.id.clone()).collect();
    assert!(existing.len() >= 2, "fixture must expose catalogue product ids for one_of choices");
    doc.catalog.products[0].accessories = vec![AccessoryLink {
        accessory_id: "__dangling__".into(),
        required: true,
        quantity: 1,
    }];
    doc.catalog.products[0].components = vec![CompositionLink {
        component_id: "__dangling__".into(),
        quantity: 1,
    }];
    let article = doc.catalog.products[0].id.clone();
    let report = evaluate(&doc);
    let acc = report
        .checks
        .iter()
        .find(|c| c.id == format!("vdi3805.1.accessories.{article}"))
        .expect("dangling accessory check");
    assert_eq!(acc.status, CheckStatus::Fail);
    assert!(acc.explanation.en != acc.explanation.de, "en/de explanations must differ");
    let acc_remedy = acc.remedies.iter().find(|r| !r.options.is_empty()).expect("accessory remedy must be one_of with options");
    assert!(
        existing.iter().any(|id| acc_remedy.options.contains(id)),
        "accessory one_of must enumerate an existing product id; options={:?} existing={:?}",
        acc_remedy.options,
        existing
    );
    let comp = report
        .checks
        .iter()
        .find(|c| c.id == format!("vdi3805.1.components.{article}"))
        .expect("dangling component check");
    assert_eq!(comp.status, CheckStatus::Fail);
    assert!(comp.explanation.en != comp.explanation.de, "en/de explanations must differ");
    let comp_remedy = comp.remedies.iter().find(|r| !r.options.is_empty()).expect("component remedy must be one_of with options");
    assert!(
        existing.iter().any(|id| comp_remedy.options.contains(id)),
        "component one_of must enumerate an existing product id; options={:?} existing={:?}",
        comp_remedy.options,
        existing
    );
}

#[test]
fn check_sources_contain_no_fingerprint_gaming_patterns() {
    let inf = semio_s_artifact_norm_vdi3805_inferences::vdi3805_artifact_inference_descriptor().inference.rust;
    let hits: Vec<_> = ["param_metric", "pos_metric", "point_metric + unit_metric", "field_fingerprint", "(k.len() as f64) * 1e-", "let _ = actual_records", "let _ = curve_id", "let _ = document"]
        .into_iter()
        .filter(|p| inf.contains(p))
        .collect();
    assert!(hits.is_empty(), "perturbation gaming patterns must not fold string fingerprints into computed/limit (CORRECTION 14:37): {hits:?}");
}

#[semio_framework_async_macros::async_test]
async fn technical_700_records_do_not_create_title_or_blank_field_checks() {
    for sheet in [2, 27, 29] {
        let mut doc = if sheet == 2 { conforming_valve_dataset() } else { conforming_blatt_dataset(sheet) };
        let product = &mut doc.catalog.products[0];
        let article = product.identity.article_number.clone();
        let index = product.records.iter().position(|record| record.family.0 == "700").unwrap();
        let fields = &mut product.records[index].fields;
        fields.resize(match sheet { 2 => 42, 27 => 18, _ => 14 }, String::new());
        fields[0] = "700".into();
        fields[1] = "1".into();
        if sheet == 2 { fields[35] = "2".into(); fields[41] = "45".into(); }
        else if sheet == 27 { fields[17] = "125".into(); }
        else { fields[12] = "1.5".into(); fields[13] = "technical text".into(); }
        let report = evaluate(&doc);
        assert!(!report.checks.iter().any(|check| check.id.starts_with(&format!("vdi3805.1.title.700.{article}."))));
        assert!(!report.checks.iter().any(|check| check.id.starts_with(&format!("vdi3805.1.records.field.{article}.{index}."))));
    }
}

#[semio_framework_async_macros::async_test]
async fn a_curve_far_above_the_flow_coefficient_shows_in_its_endpoint_check() {
    let mut doc = conforming_valve_dataset();
    doc.curves.get_mut("curve-kvs").expect("curve").points[1].y = 45.0;
    let report = evaluate(&doc);
    let check = report.checks.iter().find(|check| check.id.starts_with("vdi3805.2.curve.kvsMatch.")).expect("endpoint check");
    assert_eq!(check.status, CheckStatus::UnverifiedBasis);
    assert!((check.utilization - 45.0 / 4.725).abs() < 1e-9);
    assert!((check.remedies[0].required.value - 4.5).abs() < 1e-12);
}

#[semio_framework_async_macros::async_test]
async fn every_applicable_remedy_of_an_altered_document_decodes_and_improves_its_check() {
    use semio_framework_value::{DslValue, FromValue, ToValue};
    use semio_s_plugin_norm_app_surface::{apply_remedy_edit, parse_path, set_value_at_path};
    use semio_s_plugin_norm_compliance::RemedyBound;
    let mut findings = BTreeSet::new();
    for (sheet, base) in all_conforming_blatt_examples() {
        let tree = base.to_value();
        let mut altered = Vec::new();
        walk_dsl_leaves("", &tree, &mut |path, leaf| {
            let emptied = match leaf {
                DslValue::Number(number) if number.is_integer() => Some(DslValue::uint(0)),
                DslValue::Number(_) => Some(DslValue::float(0.0)),
                DslValue::String(_) => Some(DslValue::String(String::new())),
                _ => None,
            };
            altered.extend(perturb_dsl_leaf(path, leaf).into_iter().chain(emptied).map(|value| (path.to_owned(), value)));
        });
        for (path, value) in altered {
            let mut tree = base.to_value();
            if set_value_at_path(&mut tree, &path, value).is_err() {
                continue;
            }
            let Ok(document) = Vdi3805Snapshot::from_value(tree) else { continue };
            if document.catalog.products.iter().any(|product| parse_path(&format!("products[id={}]", product.id)).is_err()) {
                continue;
            }
            let (tree, report) = (document.to_value(), evaluate(&document));
            for check in report.failing() {
                for (index, remedy) in check.remedies.iter().enumerate().filter(|(_, remedy)| remedy.applicable) {
                    let options = if remedy.bound == RemedyBound::OneOf { remedy.options.len() } else { 1 };
                    for option in 0..options {
                        let mut repaired = tree.clone();
                        let after = apply_remedy_edit(&report, &check.id, index, option, &mut repaired).ok().and_then(|()| Vdi3805Snapshot::from_value(repaired).ok()).map(|document| evaluate(&document));
                        let improves = after.is_some_and(|after| after.checks.iter().find(|again| again.id == check.id).is_none_or(|again| again.status != CheckStatus::Fail || again.utilization < check.utilization - 1e-12));
                        if !improves {
                            findings.insert(format!("blatt-{sheet} {path}: {} -> {} [{option}]", check.id, remedy.target.path));
                        }
                    }
                }
            }
        }
    }
    assert!(findings.is_empty(), "{} remedies do not help:\n{}", findings.len(), findings.iter().take(40).cloned().collect::<Vec<_>>().join("\n"));
}

/// 🧭️ A product id that repeats or that no path can write must not send a remedy to another row or to no row.
#[test]
fn every_remedy_reaches_its_row_when_product_ids_cannot_be_written() {
    use semio_framework_value::ToValue;
    use semio_s_plugin_norm_app_surface::{get_value_at_path, remedy_resolutions, set_value_at_path, RemedyEdit};
    for id in ["", "A.1", "A]1", "A=1", "HIST-12"] {
        let mut document = nonconforming_valve_dataset();
        document.catalog.products[0].id = id.into();
        let report = evaluate(&document);
        let tree = document.to_value();
        let ids: BTreeSet<&str> = report.checks.iter().map(|check| check.id.as_str()).collect();
        assert_eq!(ids.len(), report.checks.len(), "product {id:?}: a check id repeats");
        let mut written = 0;
        for check in &report.checks {
            for (index, remedy) in check.remedies.iter().enumerate() {
                assert!(get_value_at_path(&tree, &remedy.target.path).is_ok(), "product {id:?}: {} names {}", check.id, remedy.target.path);
                if !remedy.applicable { continue }
                for edit in remedy_resolutions(&report, &check.id, index, 0, &tree).unwrap_or_else(|fault| panic!("{}: {fault:?}", check.id)) {
                    if let RemedyEdit::Set { path, value } = edit {
                        set_value_at_path(&mut tree.clone(), &path, value).expect("writes");
                        written += 1;
                    }
                }
            }
        }
        assert!(written > 0, "product {id:?} keeps applicable remedies");
    }
}

#[test]
fn a_geometry_or_curve_key_without_a_path_leaves_its_key_check_open() {
    for key in ["", "g.1", "g]1", "g=1"] {
        let mut document = conforming_valve_dataset();
        let mut geometry = document.geometry.get("geom-valve-50").expect("geometry").clone();
        geometry.id = key.into();
        document.geometry.cold_insert(key.into(), geometry);
        assert!(document.import_refusal().is_some_and(|reason| reason.en.contains("must not") && reason.de.contains("darf nicht")), "{key:?}");
        let report = evaluate(&document);
        assert!(report.unverified().any(|check| check.id.contains(".idKey.") && check.explanation.de.contains("darf nicht")), "{key:?} stays open with its reason");
    }
    assert!(conforming_valve_dataset().import_refusal().is_none());
}

#[test]
fn an_empty_extension_field_stays_open_at_a_path_that_exists() {
    use semio_framework_value::ToValue;
    let mut document = conforming_valve_dataset();
    document.catalog.products[0].id = "A.1".into();
    for name in ["note", "supplier.region"] {
        document.catalog.extensions.fields.cold_insert(name.into(), String::new());
        document.catalog.products[0].records[0].extensions.fields.cold_insert(name.into(), String::new());
    }
    let report = evaluate(&document);
    let empty: Vec<_> = report.unverified().filter(|check| check.id.starts_with("vdi3805.1.extensions.")).collect();
    assert_eq!(empty.len(), 4);
    let tree = document.to_value();
    for check in empty {
        assert!(semio_s_plugin_norm_app_surface::get_value_at_path(&tree, &check.remedies[0].target.path).is_ok(), "{}", check.id);
    }
}

/// 🚫️ A sheet VDI 3805 has not published cannot carry a product, whether the registry reserves it or does not know it.
#[test]
fn a_product_on_an_unpublished_sheet_fails() {
    for sheet in [15, 150] {
        let mut doc = conforming_blatt_dataset(7);
        doc.catalog.products[0].sheet = SheetId(sheet);
        let report = evaluate(&doc);
        assert!(report.failing().any(|check| check.id == format!("vdi3805.{sheet}.reserved.FAN-01")), "{sheet}");
    }
}

/// 📈️ A kvs curve that disagrees with kvs shows it under any name; a curve the units do not identify either is reported as not compared.
#[test]
fn a_new_curve_name_does_not_hide_a_disagreement_with_kvs() {
    let mut doc = conforming_valve_dataset();
    let mut curve = doc.curves.get("curve-kvs").expect("curve").clone();
    curve.id = "curve-1".into();
    curve.points.iter_mut().for_each(|point| point.y *= 0.5);
    doc.curves.cold_remove("curve-kvs");
    doc.curves.cold_insert("curve-1".into(), curve.clone());
    doc.catalog.products.iter_mut().flat_map(|product| product.configuration.function_refs.iter_mut()).filter(|name| *name == "curve-kvs").for_each(|name| *name = "curve-1".into());
    let status = |doc: &Vdi3805Snapshot| evaluate(doc).checks.iter().find(|check| check.id == "vdi3805.2.curve.kvsMatch.VLV-50-001.curve-1").map(|check| (check.status, check.utilization > 1.5));
    assert_eq!(status(&doc), Some((CheckStatus::UnverifiedBasis, true)));
    curve.x_unit.symbol = "m".into();
    doc.curves.cold_insert("curve-1".into(), curve);
    assert_eq!(status(&doc), Some((CheckStatus::NotApplicable, false)));
}

/// 🔢️ Text in place of a nominal diameter shows up instead of leaving the range unchecked.
#[test]
fn text_as_a_nominal_diameter_is_not_admitted() {
    let mut doc = conforming_blatt_dataset(7);
    doc.catalog.products[0].sheet = SheetId(14);
    doc.catalog.products[0].configuration.attributes = SheetAttributes::Generic(GenericAttributes { entries: vec![semio_s_artifact_norm_vdi3805_model::GenericAttribute { key: "dn".into(), value: "fifty".into(), unit: None }] });
    assert!(evaluate(&doc).unverified().any(|check| check.id == "vdi3805.14.generic.value.FAN-01.0" && !check.remedies.is_empty()));
}

/// 📭️ No sheet, whatever its attribute lists say, reports a product as fully verified while its record definitions are not.
#[test]
fn every_published_sheet_states_that_its_record_definitions_are_unverified() {
    let silent: Vec<u16> = semio_s_artifact_norm_vdi3805_model::SHEET_ENTRIES
        .iter()
        .filter(|entry| entry.id.0 > 1 && !matches!(entry.status, semio_s_artifact_norm_vdi3805_model::SchemaStatus::Reserved | semio_s_artifact_norm_vdi3805_model::SchemaStatus::HistoricalProposal))
        .map(|entry| entry.id.0)
        .filter(|sheet| {
            let mut doc = conforming_blatt_dataset(2);
            doc.catalog.products[0].sheet = semio_s_artifact_norm_vdi3805_model::SheetId(*sheet);
            !evaluate(&doc).checks.iter().any(|check| check.id.starts_with(&format!("vdi3805.{sheet}.recordSchema.")) && check.status == CheckStatus::UnverifiedBasis)
        })
        .collect();
    assert_eq!(silent, Vec::<u16>::new());
}

/// 🔎️ The status of one check and the paths its remedies name.
fn outcome(doc: &Vdi3805Snapshot, id: &str) -> (CheckStatus, Vec<String>) {
    let report = evaluate(doc);
    let check = report.checks.iter().find(|check| check.id == id).unwrap_or_else(|| panic!("no check {id}"));
    (check.status, check.remedies.iter().map(|remedy| remedy.target.path.clone()).collect())
}

/// 🕳️ Asserts that a check is open and names the field that is still missing.
fn assert_open(doc: &Vdi3805Snapshot, id: &str, field: &str) {
    let (status, paths) = outcome(doc, id);
    assert_eq!(status, CheckStatus::UnverifiedBasis, "{id}");
    assert!(paths.iter().any(|path| path.ends_with(field)), "{id}: {paths:?} do not name {field}");
}

/// 📖️ Asserts that a check is complete and open only because no source for its limit has been read.
fn assert_waits_for_a_source(doc: &Vdi3805Snapshot, id: &str) {
    let report = evaluate(doc);
    let check = report.checks.iter().find(|check| check.id == id).unwrap_or_else(|| panic!("no check {id}"));
    assert_eq!((check.status, check.remedies.len()), (CheckStatus::UnverifiedBasis, 0), "{id}");
    let (en, de) = if check.ndps().is_empty() { ("No source read so far gives", "Keine bisher gelesene Quelle nennt") } else { ("Unverified basis, not a compliant verdict: ndp.vdi3805-", "Ungeprüfte Grundlage, kein Konformitätsnachweis: ndp.vdi3805-") };
    assert!(check.explanation.en.contains(en) && check.explanation.de.contains(de), "{id}: {}", check.explanation.en);
}

fn valve_mut(doc: &mut Vdi3805Snapshot) -> &mut semio_s_artifact_norm_vdi3805_model::ValveHeatingAttributes {
    let SheetAttributes::ValveHeating(attributes) = &mut doc.catalog.products[0].configuration.attributes else { panic!("valve") };
    attributes
}

/// 🚰️ A valve without a size or a lower authority limit stays open, and entries that already prove a failure still fail.
#[test]
fn forgotten_valve_entries_do_not_pass() {
    let mut doc = conforming_valve_dataset();
    valve_mut(&mut doc).dn = 0;
    assert_open(&doc, "vdi3805.2.kvs.VLV-50-001", "attributes.dn");
    valve_mut(&mut doc).kvs_m3_s = 0.1 / 3600.0;
    assert_open(&doc, "vdi3805.2.kvs.VLV-50-001", "attributes.kvsM3S");
    valve_mut(&mut doc).kvs_m3_s = -0.1 / 3600.0;
    assert_eq!(outcome(&doc, "vdi3805.2.kvs.VLV-50-001").0, CheckStatus::Fail);
    let mut doc = conforming_valve_dataset();
    valve_mut(&mut doc).authority_min = 0.0;
    assert_open(&doc, "vdi3805.2.authority.VLV-50-001", "attributes.authorityMin");
    valve_mut(&mut doc).authority_max = 1.5;
    assert_eq!(outcome(&doc, "vdi3805.2.authority.VLV-50-001").0, CheckStatus::Fail);
}

/// 0️⃣ A stated 0 counts and its reason is quoted; it clears no other entry, softens no failure, and fails by itself when the document contradicts it.
#[test]
fn a_stated_zero_clears_its_own_entry_only() {
    let row = "vdi3805.2.authority.VLV-50-001";
    let stating = |paths: &[&str]| Some(paths.iter().map(|path| semio_s_plugin_norm_compliance::StatedZero { path: (*path).into(), reason: "Data sheet 4711".into() }).collect::<Vec<_>>());
    let (authority, gone) = ("catalog.products[id=VLV-50-001].configuration.attributes.authorityMin", "curves[id=gone].points");
    let mut doc = conforming_valve_dataset();
    valve_mut(&mut doc).authority_min = 0.0;
    doc.stated_zeros = stating(&[gone]);
    assert_eq!((outcome(&doc, row).0, outcome(&doc, "vdi3805.1.statedZero.1").0), (CheckStatus::UnverifiedBasis, CheckStatus::Fail));
    doc.stated_zeros = stating(&[authority]);
    let report = evaluate(&doc);
    let check = report.checks.iter().find(|check| check.id == row).expect("authority");
    assert_eq!(check.status, CheckStatus::Pass);
    assert!(check.explanation.en.contains("Data sheet 4711") && check.explanation.de.contains("Data sheet 4711"));
    assert!(report.checks.iter().all(|check| !check.id.starts_with("vdi3805.1.statedZero")));
    valve_mut(&mut doc).authority_max = 1.5;
    assert_eq!(outcome(&doc, row).0, CheckStatus::Fail);
    doc.stated_zeros = stating(&["catalog.products[id=VLV-50-001].configuration.attributes.dn"]);
    assert_eq!(outcome(&doc, "vdi3805.1.statedZero.1").0, CheckStatus::Fail);
}

/// 📈️ A kvs curve with a forgotten stroke or flow stays open; its closed start at (0, 0) misses no entry.
#[test]
fn forgotten_kvs_curve_entries_do_not_pass() {
    let point = |x: f64, y: f64| semio_s_artifact_norm_vdi3805_model::CurvePoint { x, y };
    let with = |points: Vec<semio_s_artifact_norm_vdi3805_model::CurvePoint>| {
        let mut doc = conforming_valve_dataset();
        doc.curves.get_mut("curve-kvs").expect("curve").points = points;
        doc
    };
    let (shape, third) = ("vdi3805.2.curve.VLV-50-001.curve-kvs", "vdi3805.2.curve.point.VLV-50-001.curve-kvs.1");
    let complete = with(vec![point(0.0, 0.0), point(50.0, 2.25), point(100.0, 4.5)]);
    assert_waits_for_a_source(&complete, shape);
    assert_waits_for_a_source(&complete, "vdi3805.2.curve.point.VLV-50-001.curve-kvs.0");
    let stroke = with(vec![point(0.0, 0.0), point(0.0, 2.25), point(100.0, 4.5)]);
    assert_open(&stroke, shape, "points[1].x");
    assert_open(&stroke, third, "points[1].x");
    let flow = with(vec![point(0.0, 0.0), point(50.0, 0.0), point(100.0, 4.5)]);
    assert_open(&flow, shape, "points[1].y");
    assert_open(&flow, third, "points[1].y");
    assert_open(&with(vec![point(100.0, 4.5)]), shape, "points");
    assert_open(&with(vec![point(0.0, 0.0), point(0.0, 5.0), point(100.0, 4.5)]), shape, "points[2].y");
    assert_eq!(outcome(&with(vec![point(0.0, 0.0), point(50.0, -1.0), point(100.0, 4.5)]), third).0, CheckStatus::Fail);
}

/// 💧️ A Q-H curve without points, or with a forgotten flow or head, stays open; the shut-off point at Q = 0 passes.
#[test]
fn forgotten_pump_curve_entries_do_not_pass() {
    let point = |x: f64, y: f64| semio_s_artifact_norm_vdi3805_model::CurvePoint { x, y };
    let base = conforming_blatt_dataset(4);
    let article = base.catalog.products[0].id.clone();
    let SheetAttributes::PumpHeating(attributes) = &base.catalog.products[0].configuration.attributes else { panic!("pump") };
    let curve = attributes.qh_curve_ref.clone().or_else(|| base.catalog.products[0].configuration.function_refs.first().cloned()).expect("curve name");
    let with = |points: Vec<semio_s_artifact_norm_vdi3805_model::CurvePoint>| {
        let mut doc = base.clone();
        doc.curves.get_mut(&curve).expect("curve").points = points;
        doc
    };
    let (shape, row) = (format!("vdi3805.4.qh.{article}"), |index: usize| format!("vdi3805.4.qh.point.{article}.{curve}.{index}"));
    let complete = with(vec![point(0.0, 8.0), point(10.0, 6.0)]);
    assert_waits_for_a_source(&complete, &shape);
    assert_eq!(outcome(&complete, &row(0)).0, CheckStatus::Pass);
    assert_open(&with(Vec::new()), &shape, "points");
    let flow = with(vec![point(0.0, 8.0), point(0.0, 6.0)]);
    assert_open(&flow, &shape, "points[1].x");
    assert_open(&flow, &row(1), "points[1].x");
    assert_open(&with(vec![point(0.0, 8.0), point(10.0, 0.0)]), &row(1), "points[1].y");
    assert_open(&with(vec![point(0.0, 6.0), point(10.0, 8.0)]), &shape, "points[1].y");
    assert_eq!(outcome(&with(vec![point(0.0, 6.0), point(10.0, -1.0)]), &row(1)).0, CheckStatus::Fail);
}

/// 🧊️ A bounding box without an extent stays open, also for the connections in it, and a parameter of 0 says what it means.
#[test]
fn forgotten_geometry_entries_do_not_pass() {
    let base = conforming_blatt_dataset(4);
    let product = &base.catalog.products[0];
    let (article, name) = (product.id.clone(), product.configuration.geometry_ref.clone().expect("geometry"));
    let mut doc = base.clone();
    let geometry = doc.geometry.get_mut(&name).expect("geometry");
    geometry.bbox.max_x = 0.0;
    geometry.connections.iter_mut().for_each(|connection| connection.position[0] = 0.0);
    geometry.parameters.cold_insert("scale".into(), 0.0);
    geometry.parameters.cold_insert("clearance".into(), 0.0);
    assert_open(&doc, &format!("vdi3805.1.geometry.bbox.{article}"), "bbox.maxX");
    assert_open(&doc, &format!("vdi3805.1.geometry.connection.position.{article}.0.x"), "bbox.maxX");
    assert_open(&doc, &format!("vdi3805.1.geometry.parameter.{article}.scale"), "parameters.scale");
    let clearance = evaluate(&doc).checks.into_iter().find(|check| check.id == format!("vdi3805.1.geometry.parameter.{article}.clearance")).expect("clearance");
    assert_eq!(clearance.status, CheckStatus::Pass);
    assert!(clearance.explanation.en.contains("(0 = none)"));
    doc.geometry.get_mut(&name).expect("geometry").connections[0].position[1] = 9.0;
    assert_eq!(outcome(&doc, &format!("vdi3805.1.geometry.bbox.{article}")).0, CheckStatus::Fail);
}

/// ⚔️ The committed document of blank and contradicting entries gives every row of the cross-check table its status and utilisation.
#[test]
fn blank_and_contradicting_entries_do_not_pass() {
    let document: Vdi3805Snapshot = serde_json::from_str(include_str!("../../../../🧪️tests/🧫️fixtures/📄️blank-and-contradicting/🔣️.json")).expect("document");
    let report = evaluate(&document);
    let rows = include_str!("../../../../🧪️tests/🚦️check-outcome-vdi3805-1/🥒️.feature").lines().filter(|line| line.contains("shared://📄️blank-and-contradicting/"));
    let mut read = 0;
    for line in rows {
        let cells: Vec<&str> = line.split('|').map(str::trim).collect();
        let (id, status, utilisation) = (cells[3], cells[4], cells[5].parse::<f64>().expect("a number"));
        let check = report.checks.iter().find(|check| check.id == id).unwrap_or_else(|| panic!("no check {id}"));
        let expected = match status {
            "pass" => CheckStatus::Pass,
            "fail" => CheckStatus::Fail,
            "notApplicable" => CheckStatus::NotApplicable,
            _ => CheckStatus::UnverifiedBasis,
        };
        assert_eq!(check.status, expected, "{id}: {}", check.explanation.en);
        assert!((check.utilization - utilisation).abs() <= 1e-6 * utilisation.max(1.0), "{id}: {} instead of {utilisation}", check.utilization);
        let waits = check.status == CheckStatus::UnverifiedBasis && check.utilization <= 1.0 && check.explanation.en.contains("No source read so far gives");
        assert!(matches!(check.status, CheckStatus::Pass | CheckStatus::NotApplicable) || !check.remedies.is_empty() || waits, "{id} names no field");
        read += 1;
    }
    assert_eq!(read, 27);
    let shape = report.checks.iter().find(|check| check.id == "vdi3805.4.qh.PMP-A").expect("the course of the curve");
    assert!(shape.explanation.en.contains("Curve `curve-qh`") && shape.explanation.de.contains("Kennlinie `curve-qh`"), "{}", shape.explanation.en);
}

/// ⚡️ A motor with less power than the water takes is impossible and fails; its remedy ends that, and a larger motor or a missing entry leaves the check open. The row names physics and no clause.
#[test]
fn a_pump_never_gives_more_power_than_its_motor() {
    let base = conforming_blatt_dataset(4);
    let id = format!("vdi3805.4.hydraulicPower.{}", base.catalog.products[0].id);
    let row = |flow: f64, head: f64, motor: f64| {
        let mut doc = base.clone();
        let SheetAttributes::PumpHeating(attributes) = &mut doc.catalog.products[0].configuration.attributes else { panic!("pump") };
        (attributes.nominal_flow_m3_s, attributes.nominal_head_m, attributes.motor_power_w) = (flow, head, motor);
        evaluate(&doc).checks.into_iter().find(|check| check.id == id).expect("the power balance")
    };
    for (motor, status, ratio) in [(750.0, CheckStatus::UnverifiedBasis, 0.1962), (148.0, CheckStatus::UnverifiedBasis, 147.15 / 148.0), (147.0, CheckStatus::Fail, 147.15 / 147.0), (50.0, CheckStatus::Fail, 2.943)] {
        let check = row(0.0025, 6.0, motor);
        assert_eq!(check.status, status, "{motor}: {}", check.explanation.en);
        assert!((check.utilization - ratio).abs() < 1e-9, "{motor}: {}", check.utilization);
        assert!(check.explanation.en.contains("147.15 W") && check.explanation.de.contains("147,15 W"), "{}", check.explanation.de);
        assert!(check.explanation.en.contains("physics, not a clause") && check.explanation.de.contains("Physik, keine Bestimmung"), "{}", check.explanation.de);
        assert!(!check.clause.family.contains("VDI") && check.clause.part.is_empty() && check.clause.section.is_empty());
        let offered: Vec<_> = check.remedies.iter().map(|remedy| (remedy.target.path.ends_with("attributes.motorPowerW"), remedy.required.value)).collect();
        assert_eq!(offered, if status == CheckStatus::Fail { vec![(true, 148.0)] } else { Vec::new() });
    }
    for (flow, head, motor, field) in [(0.0, 6.0, 50.0, "nominalFlowM3S"), (0.0025, 0.0, 50.0, "nominalHeadM"), (0.0025, 6.0, 0.0, "motorPowerW"), (-0.0025, 6.0, 50.0, "nominalFlowM3S"), (-0.0025, -6.0, 50.0, "nominalHeadM")] {
        let check = row(flow, head, motor);
        assert_eq!((check.status, check.utilization), (CheckStatus::UnverifiedBasis, 0.0), "{flow} {head} {motor}");
        assert!(check.remedies.iter().any(|remedy| remedy.target.path.ends_with(field)), "{field}");
    }
    assert_eq!(row(0.0025, 6.0, -50.0).status, CheckStatus::Fail);
}

/// 🔁️ A product that is its own accessory or component can drop that link, and dropping it repairs the row.
#[test]
fn a_link_to_the_product_itself_can_be_removed() {
    let mut doc = conforming_valve_dataset();
    let article = doc.catalog.products[0].id.clone();
    doc.catalog.products[0].accessories[0].accessory_id = article.clone();
    doc.catalog.products[0].components[0].component_id = article.clone();
    for (list, row) in ["accessories", "components"].map(|list| (list, format!("vdi3805.1.{list}.{article}"))) {
        assert_eq!(outcome(&doc, &row), (CheckStatus::Fail, vec![format!("catalog.products[id={article}].{list}[0]")]));
    }
    doc.catalog.products[0].accessories.clear();
    doc.catalog.products[0].components.clear();
    for list in ["accessories", "components"] {
        assert_eq!(outcome(&doc, &format!("vdi3805.1.{list}.{article}")).0, CheckStatus::Pass);
    }
}

/// 📐️ A kvs curve in m³/h with the factor 1 to SI contradicts its own unit and fails; the offered factor ends that.
#[test]
fn a_wrong_factor_to_si_of_the_kvs_curve_fails() {
    let mut doc = conforming_valve_dataset();
    let row = |doc: &Vdi3805Snapshot| evaluate(doc).checks.into_iter().find(|check| check.id == "vdi3805.2.curve.units.VLV-50-001.curve-kvs").expect("the units of the curve");
    assert_eq!(row(&doc).status, CheckStatus::UnverifiedBasis);
    doc.curves.get_mut("curve-kvs").expect("curve").y_unit.si_factor = 1.0;
    let check = row(&doc);
    assert_eq!(check.status, CheckStatus::Fail, "{}", check.explanation.en);
    assert!((check.utilization - 1.2).abs() < 1e-9, "{}", check.utilization);
    assert_eq!(check.remedies.iter().map(|remedy| remedy.target.path.as_str()).collect::<Vec<_>>(), ["curves[id=curve-kvs].yUnit.siFactor"]);
    doc.curves.get_mut("curve-kvs").expect("curve").y_unit.si_factor = check.remedies[0].required.value;
    assert_eq!(row(&doc).status, CheckStatus::UnverifiedBasis);
}

/// 📭️ Without products there is nothing to compare: no row about ids or manufacturer codes passes.
#[test]
fn an_empty_catalogue_passes_no_comparison() {
    let mut doc = conforming_valve_dataset();
    doc.catalog.products.clear();
    for row in ["vdi3805.1.products.uniqueId", "vdi3805.1.manufacturer"] {
        assert_eq!(outcome(&doc, row).0, CheckStatus::NotApplicable, "{row}");
    }
    doc.catalog.file.manufacturer = " ".into();
    assert_eq!(outcome(&doc, "vdi3805.1.manufacturer").0, CheckStatus::UnverifiedBasis);
}

/// 🪞️ Two missing values are no match, a 0 both sides state is one, and the short key of an attribute counts as its name.
#[test]
fn attributes_match_the_records_only_where_both_hold_a_value() {
    let row = "vdi3805.2.sync.VLV-50-001";
    let mut doc = conforming_valve_dataset();
    valve_mut(&mut doc).authority_min = 0.0;
    semio_s_artifact_norm_vdi3805_model::sync_typed_attributes_into_records(&mut doc.catalog.products[0]);
    assert_eq!(outcome(&doc, row).0, CheckStatus::Pass);
    valve_mut(&mut doc).pressure_class.clear();
    semio_s_artifact_norm_vdi3805_model::sync_typed_attributes_into_records(&mut doc.catalog.products[0]);
    assert_open(&doc, row, "attributes.pressureClass");
    let mut doc = conforming_blatt_dataset(6);
    let row = format!("vdi3805.6.sync.{}", doc.catalog.products[0].id);
    let record = doc.catalog.products[0].records.iter().position(|record| record.family.0 == RecordFamilyId::R210).expect("record 210");
    doc.catalog.products[0].records[record].fields.extend(["l".into(), "0,6".into()]);
    assert_eq!(outcome(&doc, &row).0, CheckStatus::Pass);
    *doc.catalog.products[0].records[record].fields.last_mut().expect("a value") = "0.8".into();
    assert_eq!(outcome(&doc, &row).0, CheckStatus::Fail);
}

/// 🔢️ An attribute value of 0 where the sheet needs a size stays open.
#[test]
fn a_nominal_diameter_of_zero_is_not_admitted() {
    let mut doc = conforming_blatt_dataset(7);
    doc.catalog.products[0].sheet = SheetId(14);
    doc.catalog.products[0].configuration.attributes = SheetAttributes::Generic(GenericAttributes { entries: vec![semio_s_artifact_norm_vdi3805_model::GenericAttribute { key: "dn".into(), value: "0".into(), unit: None }] });
    assert_open(&doc, "vdi3805.14.generic.value.FAN-01.0", "entries[0].value");
}

/// 📖️ Checks against limits, lists and formats that only this program holds keep their utilisation and never pass; checks that compare entries of the document with each other do.
#[test]
fn a_check_against_a_value_without_a_source_never_passes() {
    let own = ["dn", "kvs", "pn", "connectionType", "qn", "fuel", "flowTempMaxC", "returnTempMinC", "q", "dnSuction", "dnDischarge", "nominalHeadM", "motorPowerW", "phi", "n", "lengthM", "heightM", "depthM", "mandatory", "range", "domain", "edition_profile", "structure", "limits", "headerVersion", "buildingSystemNumber", "charset", "strictMode"];
    let documents: Vec<Vdi3805Snapshot> = all_conforming_blatt_examples().into_iter().map(|(_, doc)| doc).chain([2, 3, 4, 6].map(conforming_blatt_dataset)).collect();
    let mut seen = BTreeSet::new();
    for doc in &documents {
        let report = evaluate(doc);
        for check in &report.checks {
            let row = check.id.split('.').nth(2).unwrap_or_default();
            if own.contains(&row) && check.status != CheckStatus::NotApplicable {
                assert_waits_for_a_source(doc, &check.id);
                seen.insert(row.to_owned());
            }
        }
        assert!(report.checks.iter().any(|check| check.status == CheckStatus::Pass && check.id.contains(".sync.")), "a comparison of two entries still passes");
    }
    for row in ["dn", "kvs", "qn", "q", "phi", "n", "structure", "limits", "headerVersion"] {
        assert!(seen.contains(row), "{row}");
    }
    let report = evaluate(&conforming_valve_dataset());
    let ratio = |id: &str| report.checks.iter().find(|check| check.id == id).expect("row").utilization;
    assert!((ratio("vdi3805.2.kvs.VLV-50-001") - 2.5 / 4.5).abs() < 1e-12);
    assert!((ratio("vdi3805.2.curve.kvsMatch.VLV-50-001.curve-kvs") - 0.95).abs() < 1e-12);
}

/// 📇️ Every check that compares with one of the 22 registry rows of this norm cites it, met or not, and reads its number there.
#[test]
fn every_limit_of_the_registry_is_read_and_cited() {
    use semio_s_plugin_norm_compliance::{ndp_number, AnnexChoice, NDP_TABLE};
    let mut cited = BTreeSet::new();
    let mut expect = |doc: &Vdi3805Snapshot, id: String, rows: &[&str]| {
        let report = evaluate(doc);
        let check = report.checks.iter().find(|check| check.id == id).unwrap_or_else(|| panic!("no check {id}"));
        assert_eq!(check.ndps(), rows, "{id}");
        assert_eq!(check.status, CheckStatus::UnverifiedBasis, "{id}");
        assert!(rows.iter().all(|row| check.explanation.en.contains(row) && check.explanation.de.contains(row)), "{id}: {}", check.explanation.en);
        cited.extend(rows.iter().map(|row| (*row).to_owned()));
        check.limit.value
    };
    let value = |row: &str| ndp_number(row, AnnexChoice::De);
    let mut doc = conforming_valve_dataset();
    for (row, dn) in NDP_TABLE.iter().filter_map(|entry| Some((entry.id, entry.id.strip_prefix("ndp.vdi3805-2.kvs-min.dn")?))) {
        valve_mut(&mut doc).dn = dn.parse().expect("nominal diameter");
        let limit = expect(&doc, "vdi3805.2.kvs.VLV-50-001".into(), &[row]);
        assert!((limit - value(row)).abs() < 1e-9, "{row}: {limit} m³/h");
    }
    let band = "ndp.vdi3805-2.kvs-curve-tolerance";
    for kvs in [4.5, 9.0] {
        valve_mut(&mut doc).kvs_m3_s = kvs / 3600.0;
        let limit = expect(&doc, "vdi3805.2.curve.kvsMatch.VLV-50-001.curve-kvs".into(), &[band]);
        assert!((limit - kvs * (1.0 - value(band))).abs() < 1e-9, "{limit} m³/h");
        let limit = expect(&doc, "vdi3805.2.curve.point.VLV-50-001.curve-kvs.1".into(), &[band]);
        assert!((limit - kvs * (1.0 + value(band))).abs() < 1e-6);
    }
    let tolerance = "ndp.vdi3805-1.connection-direction-tolerance";
    for length in [1.0, 0.5] {
        doc.geometry.get_mut("geom-valve-50").expect("geometry").connections[0].direction = [length, 0.0, 0.0];
        let limit = expect(&doc, "vdi3805.1.geometry.connection.direction.VLV-50-001.0".into(), &[tolerance]);
        assert_eq!(limit, 1.0 - value(tolerance));
    }
    let (low, high, back) = ("ndp.vdi3805-3.flow-temperature-min", "ndp.vdi3805-3.flow-temperature-max", "ndp.vdi3805-3.return-temperature-min");
    for (flow, reverse) in [(80.0, 50.0), (115.0, 3.0)] {
        let mut doc = conforming_blatt_dataset(3);
        let article = doc.catalog.products[0].id.clone();
        let SheetAttributes::HeatGenerator(attributes) = &mut doc.catalog.products[0].configuration.attributes else { panic!("heat generator") };
        (attributes.flow_temp_max_c, attributes.return_temp_min_c) = (flow, reverse);
        expect(&doc, format!("vdi3805.3.flowTempMaxC.{article}"), &[low, high]);
        expect(&doc, format!("vdi3805.3.returnTempMinC.{article}"), &[back, low]);
    }
    let (least, most) = ("ndp.vdi3805-6.heat-exponent-min", "ndp.vdi3805-6.heat-exponent-max");
    for exponent in [1.3, 1.8] {
        let mut doc = conforming_blatt_dataset(6);
        let article = doc.catalog.products[0].id.clone();
        let SheetAttributes::Radiator(attributes) = &mut doc.catalog.products[0].configuration.attributes else { panic!("radiator") };
        attributes.heat_exponent_n = exponent;
        assert_eq!(expect(&doc, format!("vdi3805.6.n.{article}"), &[least, most]), value(most));
    }
    let registered: BTreeSet<String> = NDP_TABLE.iter().map(|entry| entry.id.to_owned()).filter(|id| id.starts_with("ndp.vdi3805-")).collect();
    assert_eq!((cited.len(), cited), (22, registered));
}

/// 🔢️ No check source holds a number of a registry row, as code or in a text; only [`semio_s_artifact_norm_vdi3805_checks::registry_limit`] gives it.
#[test]
fn no_check_source_holds_a_number_of_the_registry() {
    let sources = [
        (include_str!("../../⚖️checks/🦀️.rs"), &["0.16", "0.25", "0.4", "0.40", "0.63", "1.6", "1.60", "2.5", "2.50", "6.3", "6.30", "1.1", "1.5"][..]),
        (include_str!("../../🧱️sheet-checks/🚰️valve-radiator-and-pump-checks/🦀️.rs"), &["0.05", "0.95", "1.05", "5 %", "1.1", "1.5"]),
        (include_str!("../../🧱️sheet-checks/🔥️heat-generator-and-operative-sheet-checks/🦀️.rs"), &["5.0", "30.0", "110.0", "5 °C", "30 ", "110 "]),
        (include_str!("../../📚️document-checks/🗃️catalog/🗃️product-index/🔗️links/🦀️.rs"), &["0.05", "0.95", "0,05"]),
    ];
    for (source, numbers) in sources {
        for number in numbers {
            let held = source.match_indices(number).any(|(at, _)| {
                let edge = |other: Option<char>| !other.is_some_and(|other| other.is_ascii_digit() || other == '.');
                edge(source[..at].chars().next_back()) && edge(source[at + number.len()..].chars().next())
            });
            assert!(!held, "a check source still holds {number}");
        }
    }
}

/// 📖️ An entry outside a limit without a source stays open and still shows the limit; one that contradicts physics or another entry fails.
#[test]
fn an_entry_outside_a_limit_without_a_source_stays_open() {
    let mut doc = conforming_valve_dataset();
    valve_mut(&mut doc).dn = 350;
    let report = evaluate(&doc);
    let check = report.checks.iter().find(|check| check.id == "vdi3805.2.dn.VLV-50-001").expect("the size");
    assert_eq!((check.status, check.utilization, check.remedies.len()), (CheckStatus::UnverifiedBasis, 2.0, 1));
    assert!(check.explanation.en.contains("DN 350 is not in the series") && check.explanation.en.contains("No source read so far gives the series of nominal diameters. The check stays open."), "{}", check.explanation.en);
    let generator = |flow: f64, back: f64| {
        let mut doc = conforming_blatt_dataset(3);
        let article = doc.catalog.products[0].id.clone();
        let SheetAttributes::HeatGenerator(attributes) = &mut doc.catalog.products[0].configuration.attributes else { panic!("heat generator") };
        (attributes.flow_temp_max_c, attributes.return_temp_min_c) = (flow, back);
        [outcome(&doc, &format!("vdi3805.3.flowTempMaxC.{article}")).0, outcome(&doc, &format!("vdi3805.3.returnTempMinC.{article}")).0]
    };
    assert_eq!(generator(115.0, 3.0), [CheckStatus::UnverifiedBasis; 2]);
    assert_eq!(generator(80.0, 95.0), [CheckStatus::UnverifiedBasis, CheckStatus::Fail]);
}

/// 🗓️ The order of file date and correction date is stated and not judged; only text that is no date stays open.
#[test]
fn the_order_of_file_date_and_correction_date_is_information() {
    let row = |created: &str, year: u16, month: u8| {
        let mut doc = conforming_valve_dataset();
        doc.catalog.file.created = created.into();
        doc.correction_as_of = semio_s_artifact_norm_vdi3805_model::EditionId::new(year, month);
        let report = evaluate(&doc);
        ["vdi3805.1.created", "vdi3805.1.correctionAsOf"].map(|id| report.checks.iter().find(|check| check.id == id).map(|check| (check.status, check.remedies.len(), check.explanation.en.contains("contradict each other") && check.explanation.de.contains("einander widersprechen"))).expect("row"))
    };
    let information = (CheckStatus::Info, 0, true);
    for created in ["2023-06-01", "2024-12-01", "2030-01-01"] {
        assert_eq!(row(created, 2024, 1), [information; 2], "{created}");
    }
    assert_eq!(row("June 2023", 2024, 1), [(CheckStatus::UnverifiedBasis, 1, false), information]);
    assert_eq!(row("2024-06-01", 2024, 13), [information, (CheckStatus::UnverifiedBasis, 1, false)]);
}

/// 📭️ A product without any native record is not compliant, even when the header declares none.
#[test]
fn a_product_without_records_does_not_comply() {
    let mut doc = conforming_valve_dataset();
    doc.catalog.products.iter_mut().for_each(|product| product.records.clear());
    doc.catalog.file.record_count = 0;
    let report = evaluate(&doc);
    assert!(!report.complies());
    assert!(report.unverified().any(|check| check.id == "vdi3805.1.structure.catalog-products-0-records" && !check.remedies.is_empty()));
}

/// 🗓️ A document without an edition for a sheet says so instead of leaving out the corrections of that sheet.
#[test]
fn a_missing_edition_choice_is_reported() {
    let mut doc = conforming_blatt_dataset(4);
    let row = |doc: &Vdi3805Snapshot| evaluate(doc).checks.iter().find(|check| check.id.starts_with("vdi3805.4.editionBasis.")).map(|check| check.status);
    doc.edition_profile.cold_remove("4");
    assert_eq!(row(&doc), Some(CheckStatus::UnverifiedBasis));
    doc.edition_profile.cold_insert("4".into(), EditionProfileChoice::Legacy);
    assert_eq!(row(&doc), None);
}

/// 📏️ Fills one list, or one text, of a document to a given length.
type Fill = fn(&mut Vdi3805Snapshot, usize);

fn bare_catalogue() -> Vdi3805Snapshot {
    let mut doc = conforming_blatt_dataset(16);
    doc.catalog.products.truncate(1);
    let product = &mut doc.catalog.products[0];
    product.title.clear();
    product.accessories.clear();
    product.components.clear();
    product.configuration.function_refs.clear();
    product.configuration.geometry_ref = None;
    product.configuration.attributes = SheetAttributes::Generic(GenericAttributes::default());
    product.records.truncate(1);
    product.records[0].fields.clear();
    product.records[0].extensions = Default::default();
    product.extensions = Default::default();
    doc.catalog.extensions = Default::default();
    doc.catalog.file.extensions = Default::default();
    let valve = conforming_valve_dataset();
    (doc.geometry, doc.curves) = (valve.geometry, valve.curves);
    for key in doc.geometry.keys().cloned().collect::<Vec<_>>() {
        let row = doc.geometry.get_mut(&key).expect("a held geometry");
        row.connections.truncate(1);
        row.parameters.cold_clear();
    }
    for key in doc.curves.keys().cloned().collect::<Vec<_>>() {
        doc.curves.get_mut(&key).expect("a held curve").points.truncate(1);
    }
    doc.edition_profile.cold_clear();
    doc
}

const BOUNDED: [(&str, &str, usize, Fill); 16] = [
    ("products", "catalog.products", model_range::MOST_PRODUCTS, |doc, count| {
        let row = doc.catalog.products[0].clone();
        doc.catalog.products = (0..count).map(|index| { let mut row = row.clone(); row.id = format!("P{index}"); row }).collect();
    }),
    ("records", "catalog.products[0].records", model_range::MOST_RECORDS, |doc, count| {
        let row = doc.catalog.products[0].records[0].clone();
        doc.catalog.products[0].records = vec![row; count];
    }),
    ("fields", "catalog.products[0].records", model_range::MOST_FIELDS, |doc, count| {
        let mut row = doc.catalog.products[0].records[0].clone();
        row.fields = vec!["1".to_string(); 1_000].into();
        doc.catalog.products[0].records = vec![row.clone(); count / 1_000];
        row.fields = vec!["1".to_string(); count % 1_000].into();
        doc.catalog.products[0].records.push(row);
    }),
    ("titles", "catalog.products[0].title", model_range::MOST_TITLES, |doc, count| {
        let row = conforming_valve_dataset().catalog.products[0].title[0].clone();
        doc.catalog.products[0].title = vec![row; count];
    }),
    ("links", "catalog.products[0].accessories", model_range::MOST_LINKS, |doc, count| {
        doc.catalog.products[0].accessories = (0..count).map(|index| AccessoryLink { accessory_id: format!("X{index}"), required: true, quantity: 1 }).collect();
    }),
    ("curveReferences", "catalog.products[0].configuration.functionRefs", model_range::MOST_CURVE_REFERENCES, |doc, count| {
        doc.catalog.products[0].configuration.function_refs = (0..count).map(|index| format!("c{index}")).collect();
    }),
    ("attributes", "catalog.products[0].configuration.attributes", model_range::MOST_ATTRIBUTES, |doc, count| {
        let entries = (0..count).map(|index| (format!("k{index}"), "1".to_string())).collect();
        doc.catalog.products[0].configuration.attributes = SheetAttributes::Generic(GenericAttributes::from_map(&entries));
    }),
    ("extensionFields", "catalog.extensions", model_range::MOST_EXTENSION_FIELDS, |doc, count| {
        (0..count).for_each(|index| drop(doc.catalog.extensions.fields.cold_insert(format!("k{index}"), "v".into())));
    }),
    ("geometries", "geometry", model_range::MOST_GEOMETRIES, |doc, count| {
        let mut row = doc.geometry.values().next().expect("a geometry").clone();
        row.connections.clear();
        doc.geometry.cold_clear();
        (0..count).for_each(|index| { let mut row = row.clone(); row.id = format!("g{index}"); drop(doc.geometry.cold_insert(row.id.clone(), row)) });
    }),
    ("connections", "geometry", model_range::MOST_CONNECTIONS, |doc, count| {
        let mut row = doc.geometry.values().next().expect("a geometry").clone();
        row.connections = (0..count).map(|index| { let mut port = row.connections[0].clone(); port.id = format!("q{index}"); port }).collect();
        doc.geometry.cold_clear();
        doc.geometry.cold_insert(row.id.clone(), row);
    }),
    ("curves", "curves", model_range::MOST_CURVES, |doc, count| {
        let row = doc.curves.values().next().expect("a curve").clone();
        doc.curves.cold_clear();
        (0..count).for_each(|index| { let mut row = row.clone(); row.id = format!("c{index}"); drop(doc.curves.cold_insert(row.id.clone(), row)) });
    }),
    ("curvePoints", "curves", model_range::MOST_CURVE_POINTS, |doc, count| {
        let mut row = doc.curves.values().next().expect("a curve").clone();
        row.points = (0..count).map(|index| semio_s_artifact_norm_vdi3805_model::CurvePoint { x: index as f64, y: index as f64 }).collect();
        doc.curves.cold_clear();
        doc.curves.cold_insert(row.id.clone(), row);
    }),
    ("editionChoices", "editionProfile", model_range::MOST_EDITION_CHOICES, |doc, count| {
        doc.edition_profile.cold_clear();
        (0..count).for_each(|index| drop(doc.edition_profile.cold_insert(index.to_string(), EditionProfileChoice::Current)));
    }),
    ("statedZeros", "statedZeros", model_range::MOST_STATED_ZEROS, |doc, count| {
        doc.stated_zeros = Some((0..count).map(|index| semio_s_plugin_norm_compliance::StatedZero { path: format!("curves[id=c{index}].points"), reason: "test report".into() }).collect());
    }),
    ("idLength", "catalog.products[0].id", model_range::LONGEST_ID, |doc, count| doc.catalog.products[0].id = "x".repeat(count)),
    ("textLength", "catalog", model_range::LONGEST_TEXT, |doc, count| doc.catalog.file.manufacturer = "x".repeat(count)),
];

/// ⏱️ Evaluates `doc` within the time budget of an unoptimised build on a busy machine; the optimised program needs less than a second.
fn evaluate_in_time(doc: &Vdi3805Snapshot, what: &str) -> semio_s_plugin_norm_compliance::CheckReport {
    let start = std::time::Instant::now();
    let report = evaluate(doc);
    assert!(start.elapsed() < std::time::Duration::from_secs(60), "{what} took {:?}", start.elapsed());
    report
}

/// 🧭️ Asserts that the reason names the field of the row in words, in both languages.
fn assert_names_the_field(row: &semio_s_plugin_norm_compliance::CheckResult, told: &str) {
    let field = semio_s_artifact_norm_vdi3805_checks::names::field_name(&row.subject.path);
    assert!(!field.en.contains('`') || row.subject.path.contains("[id=") || row.subject.path.contains(".parameters."), "{told}: {} has no name", row.subject.path);
    assert!(row.explanation.en.contains(&format!("(field: {})", field.en)) && row.explanation.de.contains(&format!("(Feld: {})", field.de)), "{told}: {}", row.explanation.en);
}

/// 📏️ Every list is assessed up to its bound; beyond it only open rows are left, each naming the field in both languages.
#[test]
fn a_list_beyond_the_range_of_the_model_leaves_one_open_row() {
    let ranged = |check: &semio_s_plugin_norm_compliance::CheckResult| check.id.starts_with("vdi3805.1.modelRange.");
    for (name, field, most, fill) in BOUNDED {
        for (count, beyond) in [(0, false), (1, false), (most, false), (most + 1, true), (most.saturating_mul(10), true)] {
            let mut doc = bare_catalogue();
            fill(&mut doc, count);
            let report = evaluate_in_time(&doc, &format!("{name} at {count}"));
            if !beyond {
                assert!(!report.checks.is_empty() && !report.checks.iter().any(ranged), "{name} at {count} is within the range");
                continue;
            }
            let [row] = report.checks.as_slice() else { panic!("{name} at {count}: {:?}", report.checks.iter().map(|check| &check.id).collect::<Vec<_>>()) };
            assert_eq!((row.id.as_str(), row.status, row.subject.path.as_str()), (format!("vdi3805.1.modelRange.{name}").as_str(), CheckStatus::UnverifiedBasis, field));
            assert!(row.explanation.en.contains("Outside the range of our model") && row.explanation.de.contains("Außerhalb des Bereichs unseres Modells"), "{name}");
            for text in [&row.explanation.en, &row.explanation.de] {
                assert!(text.contains(&count.to_string()) && text.contains(&most.to_string()), "{text}");
            }
            assert_names_the_field(row, name);
            assert!(row.remedies.iter().all(|remedy| !remedy.applicable), "{name}: nothing to write");
            assert!(!report.complies(), "{name}");
        }
    }
}

/// 🔢️ No entry of a file sizes a loop: every number, and every text that holds one, at 0, 1, 1e9 and the largest value is refused or evaluated in time, every reported number is finite, and a number no check can compute with leaves one open row that names it.
#[test]
fn every_number_of_a_document_is_evaluated_in_time() {
    use semio_framework_value::{DslValue, FromValue, ToValue};
    let mut named = BTreeSet::new();
    for sheet in ASSESSED_BLATT_SHEETS.iter().copied() {
        let base = conforming_blatt_dataset(sheet);
        let mut leaves = Vec::new();
        walk_dsl_leaves("", &base.to_value(), &mut |path, leaf| match leaf {
            DslValue::Number(number) => leaves.push((path.to_string(), Some(number.is_integer()))),
            DslValue::String(text) if text.parse::<f64>().is_ok() => leaves.push((path.to_string(), None)),
            _ => {}
        });
        assert!(leaves.iter().any(|(path, _)| path == "catalog.file.recordCount"), "sheet {sheet}");
        for (path, whole) in leaves {
            let mut values = Vec::new();
            match whole {
                Some(whole) => {
                    values.extend([0, 1, 65_535, 1_000_000_000, u64::from(u32::MAX), u64::MAX].map(DslValue::uint));
                    if !whole {
                        values.extend([0.0, 1.0, 1e9, 1e15, -1e15, f64::MIN_POSITIVE, f64::MAX, f64::MIN].map(DslValue::float));
                    }
                }
                None => values.extend(["0", "1", "1000000000", "1e15", "1e308", "-1e308", "inf", "NaN"].map(|text| DslValue::String(text.into()))),
            }
            for value in values {
                let mut tree = base.to_value();
                let told = format!("sheet {sheet}, {path} = {value:?}");
                if semio_s_plugin_norm_app_surface::set_value_at_path(&mut tree, &path, value.clone()).is_err() {
                    continue;
                }
                let Ok(doc) = Vdi3805Snapshot::from_value(tree.clone()) else { continue };
                let report = evaluate_in_time(&doc, &told);
                let endless: Vec<_> = report.checks.iter().filter(|check| ![check.utilization, check.computed.value, check.limit.value].iter().all(|number| number.is_finite())).map(|check| &check.id).collect();
                assert!(endless.is_empty(), "{told}: {endless:?}");
                let Some(row) = report.checks.iter().find(|check| check.id == "vdi3805.1.modelRange.number") else { continue };
                assert_eq!((report.checks.len(), row.status), (1, CheckStatus::UnverifiedBasis), "{told}");
                assert_eq!(semio_s_plugin_norm_app_surface::get_value_at_path(&tree, &row.subject.path), Ok(&value), "{told}: {}", row.subject.path);
                assert_names_the_field(row, &told);
                named.insert(row.subject.path.rsplit('.').next().unwrap_or_default().to_owned());
            }
        }
    }
    assert!(["kvsM3S", "standardOutputW", "nominalHeadM", "nominalHeatOutputW", "maxX", "siFactor", "y"].iter().all(|leaf| named.contains(*leaf)), "{named:?}");
}

/// 📚️ A full catalogue of wrong links is assessed in time, and a list of choices stops at its bound and says so in both languages.
#[test]
fn a_full_catalogue_offers_a_bounded_number_of_choices() {
    let mut doc = conforming_valve_dataset();
    let row = doc.catalog.products[0].clone();
    doc.catalog.products = (0..model_range::MOST_PRODUCTS)
        .map(|index| {
            let mut row = row.clone();
            row.id = format!("P{index}");
            row.accessories = vec![AccessoryLink { accessory_id: format!("X{index}"), required: true, quantity: 1 }];
            row
        })
        .collect();
    let report = evaluate_in_time(&doc, "a full catalogue");
    let choices: Vec<_> = report.checks.iter().flat_map(|check| &check.remedies).filter(|remedy| remedy.options.len() > 1).collect();
    assert!(choices.iter().all(|remedy| remedy.options.len() <= 50));
    let full: Vec<_> = choices.into_iter().filter(|remedy| remedy.options.len() == 50).collect();
    assert!(full.len() >= model_range::MOST_PRODUCTS, "every wrong link offers products: {}", full.len());
    assert!(full.iter().all(|remedy| remedy.action.en.contains("Only the first 50 are offered.") && remedy.action.de.contains("Nur die ersten 50 werden angeboten.")));
}
