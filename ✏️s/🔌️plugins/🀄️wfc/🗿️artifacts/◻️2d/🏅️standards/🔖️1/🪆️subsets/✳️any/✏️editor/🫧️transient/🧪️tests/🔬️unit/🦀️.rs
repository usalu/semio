//! 🧪️ The app transient — the solve lane, and the law that it never reaches the document.

use crate::editor::wfc2d::transient::{packed_cells, SetSolve, Wfc2dTransient, Wfc2dTransientMutation};

#[test]
fn a_fresh_transient_holds_no_solve() {
    let transient = Wfc2dTransient::default();
    assert!(transient.cells.is_empty());
    assert!(!transient.contradiction);
}

/// 🏁️ `set-solve` replaces the lane wholesale and inverts back to what was there before.
#[test]
fn set_solve_replaces_and_inverts() {
    use protocol::ColdMutationKind;
    let base = Wfc2dTransient { source_revision: Vec::new(), cells: "AAA=".into(), contradiction: false };
    let next = SetSolve { source_revision: Vec::new(), cells: String::new(), contradiction: true };
    let produced = <SetSolve as ColdMutationKind<Wfc2dTransient, Wfc2dTransientMutation>>::diff(&next, &base).diff().clone();
    assert_eq!(produced.contradiction, Some(true));
    assert_eq!(produced.cells, Some(String::new()));
    let inverse = <SetSolve as ColdMutationKind<Wfc2dTransient, Wfc2dTransientMutation>>::inverse(&next, &base).expect("valid retained mutation inverse fixture");
    assert_eq!(inverse, vec![Wfc2dTransientMutation::SetSolve(SetSolve { source_revision: Vec::new(), cells: base.cells, contradiction: false })]);
}

/// 🗜️ One little-endian word per slot in slot order, 0xFFFF for an open one, and nothing at all when no slot has a tile.
#[test]
fn packed_cells_hold_one_word_per_slot() {
    assert_eq!(packed_cells(["a", "b"].into_iter(), ["room"].into_iter(), |slot| (slot == "a").then_some("room")), "AAD//w==");
    assert_eq!(packed_cells(["a", "b"].into_iter(), ["room"].into_iter(), |_| None), "");
}

/// 🪪️ Portable revision cases fence cached solves even when authored slot and tile identities survive.
#[test]
fn cached_solve_requires_the_exact_render_revision() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../../../../../../../🧪️tests/🧫️preview-revisions/🔣️.json")).unwrap();
    for case in fixture["cases"].as_array().unwrap() {
        let source: Vec<u8> = serde_json::from_value(case["sourceRevision"].clone()).unwrap();
        let revision: Option<[u8;32]> = serde_json::from_value(case["currentRevision"].clone()).unwrap();
        assert_eq!(crate::editor::wfc2d::transient::source_matches(&source, revision.as_ref()), case["visible"].as_bool().unwrap(), "{}", case["id"]);
    }
}
