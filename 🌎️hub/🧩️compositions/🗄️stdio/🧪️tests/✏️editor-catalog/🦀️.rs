//! ✏️ The neutral editor catalog contract: every edit operation is required once and the composition ships exactly the fixture's editors; the per-owner law crates (`editor_catalog_*`) replay the contract on each editor.

use semio_s_artifact_stdio_contract::editing::SNAPSHOT_EDIT_ACTION_IDS;
use std::collections::BTreeSet;

include!("../../🤖️generated/🧪️editor-laws/🦀️.rs");

#[test]
fn neutral_catalog_requires_each_edit_operation_once() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/✏️editor-catalog/🔣️.json")).expect("neutral editor acceptance fixture");
    let expected = SNAPSHOT_EDIT_ACTION_IDS.iter().copied().collect::<BTreeSet<_>>();
    let actual = fixture["actions"].as_array().unwrap().iter().map(|row| row["id"].as_str().unwrap()).collect::<BTreeSet<_>>();
    assert_eq!(actual, expected);
    assert_eq!(actual.len(), fixture["actions"].as_array().unwrap().len());
    assert_eq!(fixture["editorCount"].as_u64().unwrap() as usize, EDITOR_COUNT);
}
