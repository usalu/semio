//! 📏️ The bounds the checks enforce are the bounds the snapshot schema declares, and every number outside its bound fails under its field.

use crate::{declared_bounds, push_input_domain};
use semio_s_artifact_norm_en1993_model::En1993Snapshot;
use semio_s_artifact_norm_en1993_showcase::full_showcase;
use semio_s_plugin_norm_compliance::{CheckReport, CheckStatus};
use serde_json::{json, Value};
use std::collections::BTreeMap;

const SCHEMA: &str = include_str!("../../../../📸️snapshot/🔣️.json");

fn schema() -> Value {
    serde_json::from_str(SCHEMA).expect("JSON schema")
}

fn definition(rule: &Value) -> Option<String> {
    rule["items"]["$ref"].as_str().or(rule["$ref"].as_str()).and_then(|r| r.rsplit('/').next()).map(str::to_owned)
}

fn showcase() -> Value {
    let mut tree = serde_json::to_value(full_showcase()).expect("showcase");
    if tree["frameActions"].as_array().is_some_and(Vec::is_empty) {
        tree["frameActions"] = serde_json::to_value(En1993Snapshot::frame_cases_showcase().frame_actions).expect("frame actions");
    }
    tree
}

fn failures(tree: Value) -> Vec<(String, Vec<String>)> {
    let document: En1993Snapshot = serde_json::from_value(tree).expect("document");
    let mut report = CheckReport::default();
    push_input_domain(&mut report, &document);
    report.checks.into_iter().filter(|c| c.id.starts_with("en1993.input.") && c.status == CheckStatus::Fail).map(|c| (c.id, c.remedies.into_iter().map(|r| r.target.path).collect())).collect()
}

#[test]
fn the_input_bounds_are_the_bounds_of_the_snapshot_schema() {
    let schema = schema();
    let mut declared = BTreeMap::new();
    for (definition, body) in schema["$defs"].as_object().expect("definitions") {
        for (field, rule) in body["properties"].as_object().into_iter().flatten().filter(|(_, rule)| rule["type"] == "number") {
            let lower = rule["exclusiveMinimum"].as_f64().or(rule["minimum"].as_f64());
            if lower.is_some() || rule["maximum"].is_number() {
                assert_eq!(lower, Some(0.0), "{definition}.{field}");
                let label = |language: &str| rule["x-semio-ui"]["label"][language].as_str().expect("label").to_owned();
                declared.insert(format!("{definition}.{field}"), (rule["exclusiveMinimum"].is_number(), rule["maximum"].as_f64(), label("en"), label("de")));
            }
        }
    }
    let enforced: BTreeMap<_, _> = declared_bounds().into_iter().map(|b| (format!("{}.{}", b.definition, b.field), (b.positive, b.maximum, b.name.0.to_owned(), b.name.1.to_owned()))).collect();
    assert_eq!(enforced, declared);
    assert_eq!((declared_bounds().len(), enforced.len()), (377, 377));
}

#[test]
fn every_number_outside_its_bound_fails_under_its_field() {
    let (schema, base) = (schema(), showcase());
    let before = failures(base.clone());
    let mut wrong = Vec::new();
    let mut tried = 0;
    for (collection, rule) in schema["properties"].as_object().expect("collections") {
        let Some(name) = definition(rule) else { continue };
        for bound in declared_bounds() {
            let (pointer, path) = if bound.definition == name {
                (format!("/{collection}/0/{}", bound.field), bound.field.to_owned())
            } else if bound.definition == "FatigueBand" && name == "FatigueDetail" {
                let row = base[collection].as_array().and_then(|rows| rows.iter().position(|r| r["spectrum"].as_array().is_some_and(|s| !s.is_empty()))).expect("a detail with a spectrum");
                (format!("/{collection}/{row}/spectrum/0/{}", bound.field), format!("spectrum[id={}].{}", base[collection][row]["spectrum"][0]["id"].as_str().expect("band"), bound.field))
            } else {
                continue;
            };
            let row = pointer.split('/').nth(2).and_then(|i| i.parse::<usize>().ok()).expect("row");
            let path = format!("{collection}[id={}].{path}", base[collection][row]["id"].as_str().unwrap_or_else(|| panic!("no row in {collection}")));
            for value in std::iter::once(-1.0).chain(bound.positive.then_some(0.0)).chain(bound.maximum.map(|m| m + 0.5)) {
                let mut tree = base.clone();
                *tree.pointer_mut(&pointer).unwrap_or_else(|| panic!("{pointer}")) = json!(value);
                let named: Vec<String> = failures(tree).into_iter().filter(|(id, paths)| !before.iter().any(|(b, _)| b == id) && paths.contains(&path)).map(|(id, _)| id).collect();
                let bounds = named.iter().filter(|id| id.contains(".bound.")).count();
                tried += 1;
                if named.is_empty() || bounds > 1 || (bounds == 1 && named.len() > 1) {
                    wrong.push(format!("{path} = {value}: {named:?}"));
                }
            }
        }
    }
    assert_eq!(wrong, Vec::<String>::new());
    assert_eq!(tried, 377 + 71 + 3);
}

#[test]
fn numbers_inside_their_bounds_add_no_failure() {
    for document in [full_showcase(), En1993Snapshot::compliant_heb240_frame()] {
        assert_eq!(failures(serde_json::to_value(document).expect("document")), Vec::new());
    }
}

#[test]
fn a_count_beyond_the_range_of_the_model_leaves_the_row_open_and_names_its_field() {
    use crate::model_range::{BENDS, BOLTS_PER_ROW, BOLT_ROWS, FASTENERS};

    let mut base = showcase();
    for joint in base["joints"].as_array_mut().expect("joints") {
        joint["kind"] = json!("EndPlate");
    }
    let open = |tree: Value| {
        let document: En1993Snapshot = serde_json::from_value(tree).expect("document");
        let rows = crate::check_full_steel_structure(&document).checks.into_iter().filter(|c| c.id.contains(".model-range."));
        rows.map(|c| (c.status, c.subject.path, c.explanation.en, c.explanation.de)).collect::<Vec<_>>()
    };
    assert_eq!(open(base.clone()), Vec::new());
    let counts = [("joints", "boltRows", BOLT_ROWS), ("joints", "boltsPerRow", BOLTS_PER_ROW), ("jointPlates", "boltRows", BOLT_ROWS), ("jointPlates", "boltsPerRow", BOLTS_PER_ROW), ("jointRows", "bolts", BOLTS_PER_ROW), ("fastenedJoints", "count", FASTENERS), ("formingGains", "bends", BENDS)];
    for (collection, field, most) in counts {
        let id = base[collection][0]["id"].as_str().unwrap_or_else(|| panic!("no row in {collection}")).to_owned();
        for (count, beyond) in [(most, false), (most + 1, true), (u32::MAX, true)] {
            let mut tree = base.clone();
            tree[collection][0][field] = json!(count);
            let rows = open(tree);
            assert_eq!(rows.len(), usize::from(beyond), "{collection}.{field} = {count}");
            for (status, path, en, de) in rows {
                assert_eq!((status, path), (CheckStatus::UnverifiedBasis, format!("{collection}[id={id}].{field}")));
                assert!(en.contains("outside the range of our model") && de.contains("außerhalb des Bereichs unseres Modells"), "{en} {de}");
            }
        }
    }
}
