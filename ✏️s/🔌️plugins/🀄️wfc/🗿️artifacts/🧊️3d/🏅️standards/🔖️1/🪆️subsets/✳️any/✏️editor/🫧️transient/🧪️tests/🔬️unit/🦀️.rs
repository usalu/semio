//! 📱️ The app transient — the solve lane, and the law that abort does not invent a solve.

use crate::editor::wfc3d::transient::testing::solved_preview;

use crate::editor::wfc3d::transient::{assignment_index, packed_cells, solved_count, SetSolve, Wfc3dTransient, Wfc3dTransientMutation};

fn solved(document: &crate::Wfc3dSnapshot, slot_id: &str, tile_id: &str) -> Wfc3dTransient {
    let cells = packed_cells(document.slots.iter().map(|slot| slot.id.as_str()), document.tiles.iter().map(|tile| tile.id.as_str()), |slot| (slot == slot_id).then_some(tile_id));
    Wfc3dTransient { source_revision: Vec::new(), cells, contradiction: false }
}

#[test]
fn a_fresh_transient_holds_no_solve() {
    let transient = Wfc3dTransient::default();
    assert!(transient.cells.is_empty());
    assert!(!transient.contradiction);
    assert!(assignment_index(&transient, &crate::examples::two_room_corridor::snapshot()).is_empty());
}

#[test]
fn set_solve_replaces_and_inverts() {
    use protocol::ColdMutationKind;
    let base = solved(&crate::examples::two_room_corridor::snapshot(), "room-a", "room");
    let next = SetSolve { source_revision: Vec::new(), cells: String::new(), contradiction: true };
    let produced = <SetSolve as ColdMutationKind<Wfc3dTransient, Wfc3dTransientMutation>>::diff(&next, &base).diff().clone();
    assert_eq!(produced.contradiction, Some(true));
    assert_eq!(produced.cells, Some(String::new()));
    let inverse = <SetSolve as ColdMutationKind<Wfc3dTransient, Wfc3dTransientMutation>>::inverse(&next, &base).expect("valid retained mutation inverse fixture");
    assert_eq!(inverse, vec![Wfc3dTransientMutation::SetSolve(SetSolve { source_revision: Vec::new(), cells: base.cells, contradiction: false })]);
}

#[test]
fn packed_cells_answer_the_solved_slot_only() {
    let document = crate::examples::two_room_corridor::snapshot();
    let transient = solved(&document, "corridor", "corridor");
    assert_eq!(assignment_index(&transient, &document), std::collections::HashMap::from([("corridor", "corridor")]));
    assert_eq!(solved_count(&transient), 1);
    let mut shorter = document.clone();
    shorter.slots.pop();
    assert!(assignment_index(&transient, &shorter).is_empty(), "cells of another slot list answer nothing");
}

#[test]
fn solved_transient_folds_the_inference_without_touching_the_document() {
    let document = crate::examples::tower_stack::snapshot();
    let transient = solved_preview(&document);
    assert!(!transient.contradiction);
    assert_eq!(solved_count(&transient), document.slots.len());
    assert_eq!(document.seed, crate::examples::tower_stack::SEED, "the document seed is untouched by the solve lane");
}

/// 🪪️ Portable revision cases fence cached solves even when authored slot and tile identities survive.
#[test]
fn cached_solve_requires_the_exact_render_revision() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../../../../../../../🧪️tests/🧫️preview-revisions/🔣️.json")).unwrap();
    for case in fixture["cases"].as_array().unwrap() {
        let source: Vec<u8> = serde_json::from_value(case["sourceRevision"].clone()).unwrap();
        let revision: Option<[u8;32]> = serde_json::from_value(case["currentRevision"].clone()).unwrap();
        assert_eq!(crate::editor::wfc3d::transient::source_matches(&source, revision.as_ref()), case["visible"].as_bool().unwrap(), "{}", case["id"]);
    }
}
