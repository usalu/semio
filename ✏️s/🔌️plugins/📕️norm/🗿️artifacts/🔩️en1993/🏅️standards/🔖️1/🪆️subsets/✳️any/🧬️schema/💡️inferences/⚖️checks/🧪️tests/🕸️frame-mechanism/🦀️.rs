//! 🕸️ Mechanism vectors: every case replaces the frame of the full showcase; a mechanism fails, names the moving joint and its direction, and each offered change removes it.

use crate::check_full_steel_structure;
use semio_s_artifact_norm_en1993_model::En1993Snapshot;
use semio_s_artifact_norm_en1993_showcase::full_showcase;
use semio_s_plugin_norm_compliance::{CheckResult, CheckStatus};
use serde_json::{json, Value};

const VECTORS: &str = include_str!("🔣️.json");

fn rows(case: &Value, key: &str) -> Vec<Value> {
    case[key].as_array().unwrap_or_else(|| panic!("{key} of {case}")).clone()
}

fn frame(base: &Value, case: &Value) -> Value {
    let mut tree = base.clone();
    tree["frameActions"] = json!([]);
    tree["frameNodes"] = rows(case, "nodes").iter().map(|n| json!({"id": n[0], "label": n[0], "x": n[1], "z": n[2], "support": n[3], "loadX": 0.0, "loadZ": if n[3] == "Free" { -1000.0 } else { 0.0 }})).collect();
    tree["frameBars"] = rows(case, "bars").iter().map(|b| json!({"id": b[0], "memberId": "member-b1", "label": b[0], "startNodeId": b[1], "endNodeId": b[2], "releaseStart": b[3], "releaseEnd": b[4]})).collect();
    tree
}

fn verdict(tree: &Value) -> CheckResult {
    let document: En1993Snapshot = serde_json::from_value(tree.clone()).unwrap_or_else(|e| panic!("{e}"));
    check_full_steel_structure(&document).checks.into_iter().find(|c| c.id == "en1993.1-1.5.2.frame.1").expect("the frame row")
}

fn is_mechanism(check: &CheckResult) -> bool {
    check.explanation.en.contains("The frame is a mechanism")
}

#[test]
fn a_mechanism_fails_and_every_offered_change_removes_it() {
    let vectors: Value = serde_json::from_str(VECTORS).expect("vectors");
    let base = serde_json::to_value(full_showcase()).expect("showcase");
    let cases = rows(&vectors, "cases");
    assert_eq!(cases.len(), 10);
    for case in &cases {
        let tree = frame(&base, case);
        let check = verdict(&tree);
        let moves = rows(case, "moves");
        assert_eq!(is_mechanism(&check), !moves.is_empty(), "{case}: {check:?}");
        if moves.is_empty() {
            continue;
        }
        assert_eq!(check.status, CheckStatus::Fail, "{case}");
        assert!(moves.iter().any(|n| check.explanation.en.contains(&format!("joint '{}'", n.as_str().expect("id")))), "{case}: {check:?}");
        if let Some(direction) = case["direction"].as_str() {
            assert!(check.explanation.en.contains(&format!("moves {direction}ly")), "{case}: {check:?}");
        }
        assert!(!check.remedies.is_empty(), "{case}");
        for remedy in &check.remedies {
            let (collection, rest) = remedy.target.path.split_once("[id=").expect("row path");
            let (id, leaf) = rest.split_once("].").expect("leaf");
            assert!(!remedy.options.is_empty(), "{case}: {remedy:?}");
            for option in &remedy.options {
                let mut changed = tree.clone();
                let row = changed[collection].as_array_mut().and_then(|r| r.iter_mut().find(|r| r["id"] == id)).expect("row");
                row[leaf] = json!(option);
                assert!(!is_mechanism(&verdict(&changed)), "{case}: {option} at {}", remedy.target.path);
            }
        }
    }
}
