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

fn applied(state: &Grid2dSnapshot, steps: &[Grid2dMutation]) -> Grid2dSnapshot {
    steps.iter().fold(state.clone(), |state, step| semio_os_kernel::os_vcs::apply_mutation(&state, step).map(|(next, _)| next).expect("the step applies"))
}

/// 👥️ A hand edit names only the cells it changes, so what a second user pins elsewhere survives its undo and redo.
#[test]
fn a_second_users_pins_survive_the_undo_and_redo_of_every_hand_edit() {
    let base = Grid2dSnapshot {
        width: 4,
        height: 3,
        cell_width: 1.0,
        cell_height: 1.0,
        tiles: ["a", "b", "c"].map(|id| WfcTile2d { id: id.into(), weight: 1.0, ..Default::default() }).to_vec(),
        pinned: vec![WfcPinnedCell2d { x: 0, y: 0, tile_id: "a".into() }],
        restricted: vec![WfcRestrictedCell2d { x: 1, y: 0, tile_ids: vec!["a".into(), "b".into()] }],
        masked: vec![WfcCell2d { x: 3, y: 2 }],
        ..Default::default()
    };
    let selected: Vec<(u32, u32)> = (0..2).flat_map(|y| (0..4).map(move |x| (x, y))).collect();
    let run = Grid2dFillPayload::decided(&base, &[(0, 0, "a".into()), (1, 1, "b".into())], true);
    let situation = Situation { run: Some(run), revision: Some([7; 32]), ..Default::default() };
    let pin_at = |x, y, tile: &str| crate::mutations::pin_cell(x, y, tile.into());
    let cases = [
        ("pin", pin(&base, &selected, "a", "seed").expect("pins"), vec![pin_at(0, 2, "c"), pin_at(0, 0, "b")]),
        ("restrict", restrict(&base, &selected, "c", "seed").expect("restricts"), vec![pin_at(0, 2, "c"), pin_at(2, 1, "c")]),
        ("release", release(&base, &selected, "seed"), vec![pin_at(0, 2, "c"), pin_at(2, 1, "c")]),
        ("mask", toggle_mask(&base, &selected, "seed"), vec![pin_at(0, 2, "c")]),
        ("keep", keep(&base, &situation, "seed").expect("keeps"), vec![pin_at(2, 1, "c")]),
    ];
    for (name, emit, theirs) in cases {
        let ours = emit.artifact_mutations;
        assert_eq!(ours.len(), 1, "{name}");
        let shared = applied(&applied(&base, &ours), &theirs);
        let inverse: Vec<Grid2dMutation> = crate::mutations::inverse_grid2d_mutation(&base, &ours[0]).expect("inverts").into_iter().rev().collect();
        let undone = applied(&shared, &inverse);
        assert_eq!(undone, applied(&base, &theirs), "undo of {name}");
        assert_eq!(applied(&undone, &ours), shared, "redo of {name}");
    }
}

#[test]
fn the_command_refuses_what_the_mutation_would_only_skip() {
    let document = Grid2dSnapshot {
        width: 2,
        height: 1,
        tiles: ["a", "b"].map(|id| WfcTile2d { id: id.into(), weight: 1.0, ..Default::default() }).to_vec(),
        masked: vec![WfcCell2d { x: 1, y: 0 }],
        ..Default::default()
    };
    let cell = |x, pinned: &str, allowed: &[&str]| WfcCellAssignment2d { x, y: 0, pinned: (!pinned.is_empty()).then(|| pinned.to_string()), allowed: allowed.iter().map(|id| id.to_string()).collect(), masked: None };
    assert!(assignable(&document, vec![cell(0, "a", &[])]).is_ok());
    for stale in [cell(5, "a", &[]), cell(1, "a", &[]), cell(0, "ghost", &[]), cell(0, "", &["a", "ghost"]), cell(0, "a", &["b"])] {
        let fault = assignable(&document, vec![cell(0, "b", &[]), stale.clone()]).expect_err("refused");
        assert_eq!(fault.code.0.as_str(), "wfc.grid2d.cell.unassignable", "{stale:?}");
        assert_eq!(fault.params.as_ref().and_then(|params| params.get("count")), Some("1"), "{stale:?}");
    }
}

