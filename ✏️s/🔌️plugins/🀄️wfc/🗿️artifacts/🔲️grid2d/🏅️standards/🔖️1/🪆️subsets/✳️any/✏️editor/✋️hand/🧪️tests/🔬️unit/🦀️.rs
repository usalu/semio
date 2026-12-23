//! 🧪️ The restrict fixtures, replayed by `🧮️cells/🧪️tests/🟦️.ts` too, and the laws of the hand verbs.

use super::*;
use crate::schema::snapshot::{WfcCell2d, WfcPinnedCell2d, WfcRestrictedCell2d, WfcTile2d};

fn number(value: &serde_json::Value) -> u32 {
    value.as_u64().expect("a number") as u32
}

fn text(value: &serde_json::Value) -> String {
    value.as_str().expect("a string").to_string()
}

fn list(value: &serde_json::Value) -> &[serde_json::Value] {
    value.as_array().map_or(&[], Vec::as_slice)
}

fn document(tiles: &serde_json::Value, width: u32, case: &serde_json::Value) -> Grid2dSnapshot {
    Grid2dSnapshot {
        width,
        height: 1,
        cell_width: 1.0,
        cell_height: 1.0,
        tiles: list(tiles).iter().map(|id| WfcTile2d { id: text(id), weight: 1.0, ..Default::default() }).collect(),
        pinned: list(&case["pinned"]).iter().map(|cell| WfcPinnedCell2d { x: number(&cell["x"]), y: 0, tile_id: text(&cell["tileId"]) }).collect(),
        restricted: list(&case["restricted"]).iter().map(|cell| WfcRestrictedCell2d { x: number(&cell["x"]), y: 0, tile_ids: list(&cell["tileIds"]).iter().map(text).collect() }).collect(),
        masked: list(&case["masked"]).iter().map(|x| WfcCell2d { x: number(x), y: 0 }).collect(),
        ..Default::default()
    }
}

#[test]
fn toggling_a_candidate_assigns_exactly_the_committed_cells() {
    let fixtures: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🎞️restrict.json")).expect("restrict fixtures parse");
    for case in list(&fixtures["cases"]) {
        let document = document(&fixtures["tiles"], number(&fixtures["width"]), case);
        let cells: Vec<(u32, u32)> = list(&case["cells"]).iter().map(|x| (number(x), 0)).collect();
        let outcome = restriction(&document, &cells, &text(&case["tile"])).map(|assignments| changes(&document, assignments));
        if let Some(refusal) = case["refusal"].as_str() {
            assert_eq!(outcome.expect_err("refused").code.0.as_str(), refusal, "{}", case["id"]);
            continue;
        }
        let expected: Vec<WfcCellAssignment2d> = list(&case["expected"]).iter().map(|cell| WfcCellAssignment2d { x: number(&cell["x"]), y: 0, pinned: cell["pinned"].as_str().map(str::to_string), allowed: list(&cell["allowed"]).iter().map(text).collect(), masked: None }).collect();
        assert_eq!(outcome.expect("assigned"), expected, "{}", case["id"]);
    }
}

#[test]
fn pinning_keeps_the_restriction_and_refuses_an_excluded_tile() {
    let fixtures: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🎞️restrict.json")).expect("restrict fixtures parse");
    for case in list(&fixtures["pins"]) {
        let document = document(&fixtures["tiles"], number(&fixtures["width"]), case);
        let cells: Vec<(u32, u32)> = list(&case["cells"]).iter().map(|x| (number(x), 0)).collect();
        let outcome = pinning(&document, &cells, &text(&case["tile"])).map(|assignments| changes(&document, assignments));
        if let Some(refusal) = case["refusal"].as_str() {
            let fault = outcome.expect_err("refused");
            assert_eq!(fault.code.0.as_str(), refusal, "{}", case["id"]);
            let count = case["excluded"].as_u64().map(|count| count.to_string());
            assert_eq!(fault.params.as_ref().and_then(|params| params.get("count")), count.as_deref(), "{}", case["id"]);
            continue;
        }
        let expected: Vec<WfcCellAssignment2d> = list(&case["expected"]).iter().map(|cell| WfcCellAssignment2d { x: number(&cell["x"]), y: 0, pinned: cell["pinned"].as_str().map(str::to_string), allowed: cell["allowed"].as_array().map(|ids| ids.iter().map(text).collect()).unwrap_or_default(), masked: None }).collect();
        assert_eq!(outcome.expect("assigned"), expected, "{}", case["id"]);
    }
}

#[test]
fn a_scoped_collapse_needs_an_unmasked_selection_and_lists_row_major_indices() {
    let document = Grid2dSnapshot { width: 3, height: 2, masked: vec![WfcCell2d { x: 0, y: 0 }], ..Default::default() };
    let selection = protocol::DomainSelection { anchor_id: None, granularity: "cell".into(), ids: vec!["cell:2:1".into(), "cell:0:0".into(), "cell:1:0".into(), "tile:a".into()] };
    let situation = Situation { selection: Some(&selection), ..Default::default() };
    assert_eq!(scope(&document, &situation).expect("scope"), vec![1, 5]);
    assert_eq!(situation.cursor(&document), Some((1, 0)));
    assert!(scope(&document, &Situation::default()).is_err());
}
