//! 🧪️ Runs every language-agnostic tree case in `../🧫️cases/*.json`: `scene + cursor` evaluated through the kernel must match the case's
//! expected tree (ids, states, kinds, outputs, leaves, detached steps; numbers within `volumeTolerance`). Expected objects are partial: only
//! the keys a case states are compared. `🌳tree/tree-oracle.py` evaluates the same files with an independent mesh boolean library.

use semio_framework_value::{DslValue, FromValue, Number, ToValue};
use semio_s_artifact_process_process3d_inferences::{process_tree, processed_pieces, processed_volume, ProcessPreviewReplay};
use semio_s_artifact_process_process3d_model::snapshot::ProcessWorkingScene;
use serde_json::Value;

fn json_of(value: &DslValue) -> Value {
    match value {
        DslValue::Null => Value::Null,
        DslValue::Bool(value) => Value::Bool(*value),
        DslValue::Number(Number::UInt(value)) => Value::from(*value),
        DslValue::Number(Number::Int(value)) => Value::from(*value),
        DslValue::Number(Number::Float(value)) => Value::from(*value),
        DslValue::String(value) => Value::String(value.clone()),
        DslValue::Bytes(_) => panic!("a tree has no bytes"),
        DslValue::Array(values) => Value::Array(values.iter().map(json_of).collect()),
        DslValue::Object(values) => Value::Object(values.iter().map(|(key, value)| (key.clone(), json_of(value))).collect()),
    }
}

fn check(path: &str, expected: &Value, actual: &Value, tolerance: f64, errors: &mut Vec<String>) {
    match (expected, actual) {
        (Value::Object(expected), Value::Object(actual)) => {
            for (key, expected) in expected {
                match actual.get(key) {
                    Some(actual) => check(&format!("{path}.{key}"), expected, actual, tolerance, errors),
                    None => errors.push(format!("{path}.{key}: missing")),
                }
            }
        }
        (Value::Array(expected), Value::Array(actual)) => {
            if expected.len() != actual.len() {
                errors.push(format!("{path}: expected {} items, found {}", expected.len(), actual.len()));
                return;
            }
            for (index, (expected, actual)) in expected.iter().zip(actual).enumerate() {
                check(&format!("{path}[{index}]"), expected, actual, tolerance, errors);
            }
        }
        (Value::Number(expected), Value::Number(actual)) => {
            let (expected, actual) = (expected.as_f64().unwrap(), actual.as_f64().unwrap());
            if (expected - actual).abs() > tolerance {
                errors.push(format!("{path}: expected {expected}, found {actual}"));
            }
        }
        (expected, actual) => {
            if expected != actual {
                errors.push(format!("{path}: expected {expected}, found {actual}"));
            }
        }
    }
}

fn leaf_ids(tree: &Value) -> Vec<String> {
    tree["leaves"].as_array().unwrap().iter().map(|id| id.as_str().unwrap().to_owned()).collect()
}

#[test]
fn every_case_evaluates_to_its_expected_tree() {
    let directory = concat!(env!("CARGO_MANIFEST_DIR"), "/../../🌳tree/🧪️tests/🧫️cases");
    let mut files: Vec<_> = std::fs::read_dir(directory).expect("tree cases directory").map(|entry| entry.unwrap().path()).filter(|path| path.extension().is_some_and(|extension| extension == "json")).collect();
    files.sort();
    assert!(files.len() >= 8, "the tree cases are missing: {files:?}");
    for file in files {
        let text = std::fs::read_to_string(&file).unwrap();
        let case: Value = serde_json::from_str(&text).unwrap();
        let name = case["name"].as_str().unwrap();
        let exact: DslValue = semio_framework_pack_json::from_json_str(&text, semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
        let DslValue::Object(members) = exact else { panic!("{name}: a case is an object") };
        let scene = ProcessWorkingScene::from_value(members.iter().find(|(key, _)| key == "scene").unwrap().1.clone()).unwrap_or_else(|error| panic!("{name}: scene: {error:?}"));
        let cursor = case["cursor"].as_u64().map(|cursor| cursor as usize);
        let tolerance = case["volumeTolerance"].as_f64().unwrap();
        let tree = process_tree(&scene, cursor).unwrap_or_else(|error| panic!("{name}: {error:?}"));
        let fresh = ProcessPreviewReplay::default().tree(&scene, cursor).unwrap();
        let actual = json_of(&tree.to_value());
        let mut errors = Vec::new();
        check("shared-vs-fresh", &json_of(&fresh.to_value()), &actual, tolerance, &mut errors);
        check("tree", &case["expected"], &actual, tolerance, &mut errors);
        assert!(errors.is_empty(), "{name}:\n{}", errors.join("\n"));
        let pieces = processed_pieces(&scene, cursor).unwrap_or_else(|error| panic!("{name}: pieces {error:?}"));
        let shown: Vec<&str> = pieces.iter().filter(|piece| !piece.attachment).map(|piece| piece.id.as_str()).collect();
        assert_eq!(shown, leaf_ids(&actual), "{name}: every leaf is shown as its own piece");
        let total: f64 = pieces.iter().filter(|piece| !piece.attachment).map(|piece| piece.volume).sum();
        assert!((processed_volume(&scene, cursor).unwrap() - total).abs() < tolerance, "{name}: the workpiece volume is the sum of its leaves");
        assert!(pieces.iter().all(|piece| !piece.mesh.indices.is_empty()), "{name}: every piece tessellates");
    }
}
