//! 🧪️ Keeps selected pinned inputs bound to their Original selection and addressed records.

use super::*;
use semio_framework_hash::{hex_lower, Sha256};
use std::cell::Cell;

#[test]
fn selected_task_runs_once_over_verified_records() {
    let rows: Value = serde_json::from_str(include_str!("../🧪️tests/pinned-records.json")).unwrap();
    let expected = json!({"kind":"tasks","tasks":[{"project":"beta","target":"build"}],"excludeDependencies":true});
    let mut manifest: Value = serde_json::from_str(rows["closed"]["json"].as_str().unwrap()).unwrap();
    manifest["graph"]["admission"] = json!({"selection":expected});
    let bytes = serde_json::to_vec(&manifest).unwrap();
    let mut sha = Sha256::new();
    sha.update(&bytes);
    let digest = hex_lower(&sha.finalize());
    let task = TaskInputSelection::parse("beta:build").unwrap();
    let reads = Cell::new(0);
    let damaged = Cell::new(false);
    let read = |name: &str, _: u64| {
        reads.set(reads.get() + 1);
        if name == format!("snapshots/{digest}.json") { return Ok(bytes.clone()); }
        let row = rows["records"].as_array().unwrap().iter()
            .find(|row| name == format!("snapshots/{}.gz", row["digest"].as_str().unwrap()))
            .ok_or(75)?;
        let hex = row["hex"].as_str().unwrap();
        let mut bytes: Vec<_> = (0..hex.len()).step_by(2)
            .map(|offset| u8::from_str_radix(&hex[offset..offset+2],16).unwrap()).collect();
        if damaged.get() { bytes[0] ^= 1; }
        Ok(bytes)
    };
    let response: Value = serde_json::from_slice(&task.project(&digest, &read, &|| false).unwrap()).unwrap();
    let answer: Value = serde_json::from_str(response["document"].as_str().unwrap()).unwrap();
    assert_eq!(answer, json!([
        {"kind":"file","pattern":"a","exclude":false},
        {"kind":"file","pattern":"b","exclude":false},
        {"kind":"file","pattern":"c","exclude":false},
    ]));
    assert_eq!(reads.get(), rows["records"].as_array().unwrap().len()+1);
    let foreign = TaskInputSelection::parse("twin:build").unwrap();
    reads.set(0);
    assert_eq!(foreign.project(&digest, &read, &|| false), Err(75));
    assert_eq!(reads.get(), 1);
    damaged.set(true);
    assert_eq!(task.project(&digest, &read, &|| false), Err(75));
}

#[test]
fn task_identity_matches_the_admitted_selection() {
    let rows: Vec<Value> = serde_json::from_str(include_str!("../🧪️tests/input-selection.json")).unwrap();
    for row in rows {
        let selection = TaskInputSelection::parse(row["identity"].as_str().unwrap()).map(|task| task.admission());
        assert_eq!(selection, row.get("task").map(|task| json!({"kind":"tasks","tasks":[task],"excludeDependencies":true})));
    }
}
