//! 🧪️ `Grid2dMutation` laws — the kind roster, the canonical-position helpers, the text/binary op
//! round trip, and the cascade every collection mutation owes its own inverse.

use crate::schema::snapshot::Grid2dSnapshot;
use protocol::{ColdMutation, Mutation};
use crate::standards::v1::subsets::any::schema::mutations::*;
use crate::schema::snapshot::{WfcAdjacencyRule2d, WfcCell2d, WfcCellAssignment2d, WfcDirection2d, WfcPinnedCell2d, WfcRestrictedCell2d, WfcSolver2d, WfcTile2d, WfcTileSymmetry2d};

fn tile(id: &str) -> WfcTile2d {
    WfcTile2d { id: id.into(), weight: 1.0, ..Default::default() }
}

fn pin(x: u32, y: u32, id: &str) -> WfcCellAssignment2d {
    WfcCellAssignment2d { x, y, pinned: Some(id.into()), allowed: Vec::new(), masked: None }
}

fn allow(x: u32, y: u32, ids: &[&str]) -> WfcCellAssignment2d {
    WfcCellAssignment2d { x, y, pinned: None, allowed: ids.iter().map(|id| (*id).into()).collect(), masked: None }
}

fn restriction(x: u32, y: u32, ids: &[&str]) -> WfcRestrictedCell2d {
    WfcRestrictedCell2d { x, y, tile_ids: ids.iter().map(|id| (*id).into()).collect() }
}

/// 🔁️ Applies `mutation` to `base`, checks the result with `after`, then requires the inverse to restore `base`.
fn round_trip(base: &Grid2dSnapshot, mutation: Grid2dMutation, after: impl FnOnce(&Grid2dSnapshot)) {
    let mut applied = base.clone();
    vcs::apply_mutation(&applied, &mutation).map(|(applied_state, _)| { applied = applied_state; }).expect("forward applies");
    after(&applied);
    for step in inverse_grid2d_mutation(base, &mutation).expect("inverse builds").into_iter().rev() {
        vcs::apply_mutation(&applied, &step).map(|(applied_state, _)| { applied = applied_state; }).expect("inverse step applies");
    }
    assert_eq!(&applied, base);
}

fn narrowed_scene() -> Grid2dSnapshot {
    Grid2dSnapshot { restricted: vec![restriction(1, 0, &["a", "c"]), restriction(2, 0, &["c"])], ..scene() }
}

#[test]
fn assigning_cells_replaces_each_hand_state_and_inverts() {
    round_trip(&narrowed_scene(), assign_cells(vec![allow(0, 0, &["c", "a", "c"]), pin(1, 0, "a"), allow(2, 0, &[]), allow(0, 1, &["a"])]), |after| {
        assert_eq!(after.pinned, vec![WfcPinnedCell2d { x: 1, y: 0, tile_id: "a".into() }]);
        assert_eq!(after.restricted, vec![restriction(0, 0, &["a", "c"]), restriction(0, 1, &["a"])]);
    });
}

#[test]
fn assigning_every_cell_of_the_largest_grid_inverts() {
    let extent = crate::schema::snapshot::WFC_GRID2D_MAX_EXTENT;
    let base = Grid2dSnapshot { width: extent, height: extent, masked: Vec::new(), ..scene() };
    let cells: Vec<WfcCellAssignment2d> = (0..extent).flat_map(|y| (0..extent).map(move |x| if x % 2 == 0 { pin(x, y, "a") } else { allow(x, y, &["c"]) })).collect();
    round_trip(&base, assign_cells(cells), |after| assert_eq!(after.pinned.len() + after.restricted.len(), (extent * extent) as usize));
}

#[test]
fn a_refused_assignment_changes_nothing() {
    let code = |cells| <Grid2dMutation as ColdMutation<Grid2dSnapshot>>::diff(&assign_cells(cells), &scene()).messages().iter().map(|message| message.code.0.clone()).collect::<Vec<_>>();
    for cells in [vec![pin(1, 0, "a"), pin(1, 0, "c")], vec![WfcCellAssignment2d { x: 1, y: 0, pinned: Some("a".into()), allowed: vec!["c".into()], masked: None }]] {
        assert_eq!(code(cells), ["mutation.invariant"]);
    }
    for cells in [vec![allow(3, 0, &["a"])], vec![allow(1, 0, &["ghost"])], vec![pin(2, 1, "a")]] {
        assert_eq!(code(cells), ["mutation.partial"]);
    }
}

#[test]
fn pinning_a_restricted_cell_keeps_the_restriction_and_inverts() {
    round_trip(&narrowed_scene(), pin_cell(1, 0, "a".into()), |after| assert_eq!(after.restricted, narrowed_scene().restricted));
}

#[test]
fn a_pin_the_restriction_excludes_is_skipped_with_a_warning() {
    let outcome = <Grid2dMutation as ColdMutation<Grid2dSnapshot>>::diff(&pin_cell(2, 0, "a".into()), &narrowed_scene());
    assert_eq!(outcome.messages().iter().map(|message| message.code.0.as_str()).collect::<Vec<_>>(), ["mutation.partial"]);
}

#[test]
fn keeping_the_largest_restricted_grid_is_one_step_that_undoes_and_redoes() {
    let extent = crate::schema::snapshot::WFC_GRID2D_MAX_EXTENT;
    let every = || (0..extent).flat_map(move |y| (0..extent).map(move |x| (x, y)));
    let base = Grid2dSnapshot { width: extent, height: extent, masked: Vec::new(), pinned: Vec::new(), restricted: every().map(|(x, y)| restriction(x, y, &["a", "c"])).collect(), ..scene() };
    let keep = assign_cells(every().map(|(x, y)| WfcCellAssignment2d { x, y, pinned: Some("a".into()), allowed: vec!["a".into(), "c".into()], masked: None }).collect());
    for _ in 0..2 {
        round_trip(&base, keep.clone(), |after| {
            assert_eq!(after.pinned.len(), (extent * extent) as usize);
            assert_eq!(after.restricted, base.restricted);
        });
    }
    let kept = vcs::apply_mutation(&base, &keep).expect("keep applies").0;
    round_trip(&kept, delete_tile("a".into()), |after| assert!(after.pinned.is_empty()));
    round_trip(&kept, resize_grid(2, 2), |after| assert_eq!(after.pinned.len(), 4));
}

#[test]
fn shrinking_a_fully_masked_largest_grid_undoes_in_two_rows_and_redoes() {
    let case: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🎞️largest-shrink.json")).expect("largest shrink case parses");
    let number = |key: &str| u32::try_from(case[key].as_u64().expect("number")).expect("u32");
    let (width, height) = (number("width"), number("height"));
    assert_eq!((width, height), (crate::schema::snapshot::WFC_GRID2D_MAX_EXTENT, crate::schema::snapshot::WFC_GRID2D_MAX_EXTENT));
    let base = Grid2dSnapshot { width, height, pinned: Vec::new(), restricted: Vec::new(), masked: (0..height).flat_map(|y| (0..width).map(move |x| WfcCell2d { x, y })).collect(), ..scene() };
    let shrink = resize_grid(number("shrunkWidth"), number("shrunkHeight"));
    assert_eq!(base.masked.len() as u64, case["maskedBefore"].as_u64().expect("count"));
    assert_eq!(inverse_grid2d_mutation(&base, &shrink).expect("inverse builds").len() as u64, case["inverseRows"].as_u64().expect("count"));
    for _ in 0..2 {
        round_trip(&base, shrink.clone(), |after| assert_eq!(after.masked.len() as u64, case["maskedAfter"].as_u64().expect("count")));
    }
}

#[test]
fn deleting_a_tile_and_shrinking_the_grid_cascade_restrictions_and_invert() {
    round_trip(&narrowed_scene(), delete_tile("c".into()), |after| assert_eq!(after.restricted, vec![restriction(1, 0, &["a"])]));
    round_trip(&narrowed_scene(), resize_grid(2, 2), |after| assert_eq!(after.restricted, vec![restriction(1, 0, &["a", "c"])]));
}

fn scene() -> Grid2dSnapshot {
    Grid2dSnapshot {
        width: 3,
        height: 2,
        tiles: vec![tile("a"), tile("c")],
        rules: vec![WfcAdjacencyRule2d { id: "r-a-c".into(), tile_a_id: "a".into(), tile_b_id: "c".into(), direction: WfcDirection2d::Right, allowed: true }],
        pinned: vec![WfcPinnedCell2d { x: 0, y: 0, tile_id: "c".into() }],
        masked: vec![WfcCell2d { x: 2, y: 1 }],
        ..Default::default()
    }
}

#[test]
fn the_kind_roster_matches_the_enum_in_declaration_order() {
    let scene = scene();
    let every: Vec<Grid2dMutation> = vec![
        change_seed(1),
        resize_grid(2, 2),
        change_cell_size(2.0, 2.0),
        change_periodicity(true, false),
        create_tile(tile("b")),
        delete_tile("a".into()),
        change_tile_weight("a".into(), 3.0),
        change_tile_media("a".into(), Default::default()),
        create_rule(WfcAdjacencyRule2d { id: "r-c-a".into(), tile_a_id: "c".into(), tile_b_id: "a".into(), direction: WfcDirection2d::Right, allowed: true }),
        delete_rule("r-a-c".into()),
        pin_cell(1, 0, "a".into()),
        unpin_cell(0, 0),
        mask_cell(1, 1),
        unmask_cell(2, 1),
        change_tile_label("a".into(), Some("Alpha".into())),
        change_tile_symmetry("a".into(), WfcTileSymmetry2d::X),
        change_rule("r-a-c".into(), WfcDirection2d::Bottom, false),
        change_solver(WfcSolver2d::default()),
        assign_cells(vec![pin(1, 0, "a"), allow(1, 1, &["c", "a"])]),
        crate::mutations::replace_content(crate::standards::v1::subsets::any::schema::mutations::replace_content::Grid2dContent::of(&scene)),
    ];
    assert_eq!(every.len(), KINDS.len());
    for (mutation, kind) in every.iter().zip(KINDS) {
        assert_eq!(<Grid2dMutation as Mutation<Grid2dSnapshot>>::descriptor(mutation).semantic_kind, *kind);
        let _ = <Grid2dMutation as ColdMutation<Grid2dSnapshot>>::diff(mutation, &scene);
        let target: &dyn store::ArtifactOperationTargets = mutation;
        let expected = <Grid2dMutation as Mutation<Grid2dSnapshot>>::conflict_target(mutation);
        assert_eq!(target.len(), expected.len(), "{kind}");
        for (index, text) in expected.iter().enumerate() {
            assert_eq!(target.segment_len(index).unwrap(), text.len(), "{kind}");
            for (offset, byte) in text.bytes().enumerate() {
                let mut output = [0];
                assert_eq!(target.read_segment(index, offset, &mut output).unwrap(), 1, "{kind}");
                assert_eq!(output, [byte], "{kind}");
            }
        }
    }
}

#[test]
fn an_id_keyed_insert_lands_at_its_sorted_position_not_at_the_end() {
    let tiles = [tile("a"), tile("c")];
    assert_eq!(ordered_tile_index(&tiles, "b"), 1);
    assert_eq!(ordered_tile_index(&tiles, "z"), 2);
    assert_eq!(ordered_tile_index(&tiles, "A"), 0);
}

#[test]
fn a_cell_insert_lands_at_its_row_major_position() {
    let cells = [WfcCell2d { x: 2, y: 0 }, WfcCell2d { x: 1, y: 1 }];
    assert_eq!(ordered_cell_index(&cells, 0, 0, |cell| (cell.y, cell.x)), 0);
    assert_eq!(ordered_cell_index(&cells, 0, 1, |cell| (cell.y, cell.x)), 1);
    assert_eq!(ordered_cell_index(&cells, 2, 1, |cell| (cell.y, cell.x)), 2);
}

#[test]
fn every_mutation_round_trips_through_its_text_and_binary_op_form() {
    let mutations: [Grid2dMutation; 11] = [assign_cells(vec![pin(1, 0, "a"), allow(1, 1, &["a", "c"]), allow(0, 0, &[])]), change_seed(42), resize_grid(4, 4), pin_cell(1, 1, "a".into()), delete_rule("r-a-c".into()), unmask_cell(2, 1), create_tile(tile("tile-with-media")), change_tile_label("a".into(), Some("Alpha".into())), change_tile_label("a".into(), None), change_rule("r-a-c".into(), WfcDirection2d::Bottom, false), change_solver(crate::schema::snapshot::WfcSolver2d { heuristic: crate::schema::snapshot::WfcHeuristic2d::Mrv, max_backtracks: Some(1000), restart: crate::schema::snapshot::WfcRestart2d { kind: crate::schema::snapshot::WfcRestartKind2d::Geometric, base: Some(10), factor: Some(1.5) }, max_attempts: 4 })];
    for mutation in &mutations {
        let line = protocol::OpText::print_op(mutation);
        assert_eq!(&<Grid2dMutation as protocol::OpText>::parse_op(&line).expect("op text parses"), mutation, "text round trip for {line}");
        let bytes = protocol::OpBinary::encode_op(mutation).expect("op binary encodes");
        assert_eq!(&<Grid2dMutation as protocol::OpBinary>::decode_op(&bytes).expect("op binary decodes"), mutation);
    }
    semio_os_kernel::os_dsl::original_receiving::check_receiving_round_trip(&mutations).expect("original history receives authored mutation bytes");
}

#[test]
fn deleting_a_tile_cascades_every_rule_and_pin_that_named_it() {
    let base = scene();
    let mut applied = base.clone();
    vcs::apply_mutation(&applied, &delete_tile("c".into())).map(|(applied_state, _)| { applied = applied_state; }).expect("delete applies");
    assert!(applied.tiles.iter().all(|tile| tile.id != "c"));
    assert!(applied.rules.is_empty(), "the rule naming the tile must be gone");
    assert!(applied.pinned.is_empty(), "the pin naming the tile must be gone");
    for step in inverse_grid2d_mutation(&base, &delete_tile("c".into())).expect("valid retained mutation inverse fixture").into_iter().rev() {
        vcs::apply_mutation(&applied, &step).map(|(applied_state, _)| { applied = applied_state; }).expect("inverse step applies");
    }
    assert_eq!(applied, base, "the cascade's inverse must restore value AND position");
}

#[test]
fn masking_a_pinned_cell_cascades_its_pin_and_the_inverse_restores_it() {
    let base = scene();
    let mutation = mask_cell(0, 0);
    let mut applied = base.clone();
    vcs::apply_mutation(&applied, &mutation).map(|(applied_state, _)| { applied = applied_state; }).expect("mask applies");
    assert!(applied.pinned.is_empty());
    for step in inverse_grid2d_mutation(&base, &mutation).expect("valid retained mutation inverse fixture").into_iter().rev() {
        vcs::apply_mutation(&applied, &step).map(|(applied_state, _)| { applied = applied_state; }).expect("inverse step applies");
    }
    assert_eq!(applied, base);
}

#[test]
fn a_pin_on_a_masked_cell_is_skipped_with_a_warning() {
    let outcome = <Grid2dMutation as ColdMutation<Grid2dSnapshot>>::diff(&pin_cell(2, 1, "a".into()), &scene());
    assert_eq!(outcome.messages().iter().map(|message| message.code.0.as_str()).collect::<Vec<_>>(), ["mutation.partial"]);
}

#[test]
fn a_rule_naming_an_unknown_tile_is_refused_outright() {
    let rule = WfcAdjacencyRule2d { id: "r-ghost".into(), tile_a_id: "a".into(), tile_b_id: "ghost".into(), direction: WfcDirection2d::Top, allowed: true };
    let outcome = <Grid2dMutation as ColdMutation<Grid2dSnapshot>>::diff(&create_rule(rule), &scene());
    assert!(outcome.messages().iter().any(|message| message.code.0 == "mutation.invariant"));
}

#[test]
fn a_second_rule_on_the_same_pair_and_direction_is_refused() {
    let duplicate = WfcAdjacencyRule2d { id: "r-other".into(), tile_a_id: "a".into(), tile_b_id: "c".into(), direction: WfcDirection2d::Right, allowed: false };
    let outcome = <Grid2dMutation as ColdMutation<Grid2dSnapshot>>::diff(&create_rule(duplicate), &scene());
    assert!(outcome.messages().iter().any(|message| message.code.0 == "mutation.invariant"));
}

#[test]
fn a_non_positive_tile_weight_is_refused() {
    for weight in [0.0, -1.0, f64::NAN] {
        let outcome = <Grid2dMutation as ColdMutation<Grid2dSnapshot>>::diff(&change_tile_weight("a".into(), weight), &scene());
        assert!(outcome.messages().iter().any(|message| message.code.0 == "mutation.invariant"), "weight {weight} must be refused");
    }
}

//#region 🌳️CommittedTree
/// 🌳️ Every declared kind owns exactly one committed vector directory holding at least one vector — the tree the
/// per-kind fixture tests and the `🔲️mutate-grid2d-1` case replay, so a kind cannot drop out of both unnoticed.
mod committed_tree {
    use super::KINDS;

    fn fixtures() -> std::path::PathBuf {
        std::path::Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../../../../../..")).join("🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🧬️mutations")
    }

    #[test]
    fn the_committed_tree_covers_every_declared_kind() {
        let kinds: Vec<std::path::PathBuf> = std::fs::read_dir(fixtures()).expect("fixture root reads").filter_map(Result::ok).map(|entry| entry.path()).filter(|path| path.is_dir()).collect();
        assert_eq!(kinds.len(), KINDS.len());
        for kind in &kinds {
            let vectors = std::fs::read_dir(kind).expect("kind reads").filter_map(Result::ok).filter(|entry| entry.path().is_dir()).count();
            assert!(vectors > 0, "{} holds no committed vector", kind.display());
        }
    }
}
//#endregion 🌳️CommittedTree

/// 📌️ Cells pinned to `a` under a restriction, restriction-only cells and a hole on a 4×4 grid.
fn held_scene() -> Grid2dSnapshot {
    let pinned: Vec<(u32, u32)> = (0..2).flat_map(|y| (0..4).map(move |x| (x, y))).collect();
    let mut restricted: Vec<WfcRestrictedCell2d> = pinned.iter().map(|&(x, y)| restriction(x, y, &["a", "c"])).collect();
    restricted.extend([restriction(0, 2, &["b", "c"]), restriction(2, 2, &["a"])]);
    Grid2dSnapshot {
        width: 4,
        height: 4,
        tiles: vec![tile("a"), tile("b"), tile("c")],
        rules: vec![WfcAdjacencyRule2d { id: "r-a-c".into(), tile_a_id: "a".into(), tile_b_id: "c".into(), direction: WfcDirection2d::Right, allowed: true }],
        pinned: pinned.iter().map(|&(x, y)| WfcPinnedCell2d { x, y, tile_id: "a".into() }).collect(),
        masked: vec![WfcCell2d { x: 3, y: 3 }],
        restricted,
        ..Default::default()
    }
}

fn applied(state: &Grid2dSnapshot, mutation: &Grid2dMutation) -> Grid2dSnapshot {
    let next = vcs::apply_mutation(state, mutation).map(|(next, _)| next).expect("the mutation applies");
    for pin in &next.pinned {
        assert!(pin.x < next.width && pin.y < next.height && next.tiles.iter().any(|tile| tile.id == pin.tile_id), "{pin:?}");
        assert!(!next.masked.iter().any(|cell| (cell.x, cell.y) == (pin.x, pin.y)), "{pin:?} lies in a hole");
        assert!(next.restricted.iter().filter(|cell| (cell.x, cell.y) == (pin.x, pin.y)).all(|cell| cell.tile_ids.contains(&pin.tile_id)), "{pin:?} is excluded");
    }
    next
}

fn undone(state: &Grid2dSnapshot, base: &Grid2dSnapshot, mutation: &Grid2dMutation) -> Grid2dSnapshot {
    inverse_grid2d_mutation(base, mutation).expect("inverse builds").iter().rev().fold(state.clone(), |state, step| applied(&state, step))
}

fn reports_cascade(state: &Grid2dSnapshot, mutation: &Grid2dMutation) -> bool {
    <Grid2dMutation as ColdMutation<Grid2dSnapshot>>::diff(mutation, state).messages().iter().any(|message| message.code.0 == "mutation.cascade")
}

/// ✂️ Edits that take pins away: a tile deletion, a shrink, a mask and a restriction over a pinned cell.
fn pin_taking_edits() -> [Grid2dMutation; 4] {
    [delete_tile("a".into()), resize_grid(2, 3), mask_cell(0, 0), assign_cells(vec![allow(1, 0, &["b", "c"])])]
}

#[test]
fn an_edit_that_takes_pins_says_so_and_undoes_and_redoes_the_whole_document() {
    let base = held_scene();
    for edit in pin_taking_edits() {
        assert!(reports_cascade(&base, &edit), "{edit:?}");
        let after = applied(&base, &edit);
        assert!(after.pinned.len() < base.pinned.len(), "{edit:?}");
        for _ in 0..2 {
            assert_eq!(applied(&base, &edit), after, "{edit:?}");
            assert_eq!(undone(&after, &base, &edit), base, "{edit:?}");
        }
    }
    let replacement = Grid2dSnapshot { width: 2, pinned: vec![WfcPinnedCell2d { x: 1, y: 1, tile_id: "c".into() }], restricted: vec![restriction(1, 1, &["c"])], masked: Vec::new(), ..base.clone() };
    let replace = replace_content(crate::standards::v1::subsets::any::schema::mutations::replace_content::Grid2dContent::of(&replacement));
    let after = applied(&base, &replace);
    assert_eq!(after, replacement);
    assert_eq!(undone(&after, &base, &replace), base);
}

#[test]
fn a_chain_of_pin_taking_edits_undoes_and_redoes_step_by_step() {
    let mut states = vec![held_scene()];
    let edits = [assign_cells(vec![allow(1, 0, &["b", "c"])]), mask_cell(0, 0), delete_tile("a".into()), resize_grid(2, 3)];
    for edit in &edits {
        states.push(applied(states.last().expect("a state"), edit));
    }
    for _ in 0..2 {
        for (step, edit) in edits.iter().enumerate().rev() {
            assert_eq!(undone(&states[step + 1], &states[step], edit), states[step], "undo of {edit:?}");
        }
        for (step, edit) in edits.iter().enumerate() {
            assert_eq!(applied(&states[step], edit), states[step + 1], "redo of {edit:?}");
        }
    }
}

#[test]
fn undo_keeps_a_second_users_pin_on_another_cell() {
    let base = held_scene();
    let theirs = pin_cell(1, 2, "c".into());
    for edit in pin_taking_edits() {
        let shared = applied(&applied(&base, &edit), &theirs);
        assert_eq!(undone(&shared, &base, &edit), applied(&base, &theirs), "{edit:?}");
    }
}

/// ⏭️ One stale target of each kind among good ones: the good ones apply and one warning names the number.
#[test]
fn a_stale_cell_is_skipped_and_counted_and_the_others_apply() {
    let base = held_scene();
    let good = [pin(2, 3, "c"), allow(0, 3, &["b"])];
    for (kind, stale) in [("cut off", pin(9, 0, "a")), ("masked", pin(3, 3, "a")), ("tile gone", pin(1, 3, "ghost")), ("restriction without a tile", allow(1, 3, &["ghost"]))] {
        let all = assign_cells(good.iter().cloned().chain([stale]).collect());
        let outcome = <Grid2dMutation as ColdMutation<Grid2dSnapshot>>::diff(&all, &base);
        let warnings: Vec<_> = outcome.messages().iter().filter(|message| message.code.0 == "mutation.partial").collect();
        assert_eq!(warnings.len(), 1, "{kind}");
        assert!(warnings[0].message.starts_with("1 of 3 cell(s) skipped") && warnings[0].message.contains("1 von 3 Zelle(n) übersprungen"), "{kind}: {}", warnings[0].message);
        assert_eq!(applied(&base, &all), applied(&base, &assign_cells(good.to_vec())), "{kind}");
    }
    let outcome = <Grid2dMutation as ColdMutation<Grid2dSnapshot>>::diff(&assign_cells(good.to_vec()), &base);
    assert!(outcome.messages().iter().all(|message| message.code.0 != "mutation.partial"));
    let nothing = <Grid2dMutation as ColdMutation<Grid2dSnapshot>>::diff(&assign_cells(vec![pin(9, 0, "a"), pin(3, 3, "a")]), &base);
    assert_eq!(nothing.messages().iter().map(|message| message.code.0.as_str()).collect::<Vec<_>>(), ["mutation.partial"], "nothing applies");
    for stale in [pin_cell(9, 0, "a".into()), pin_cell(1, 3, "ghost".into()), pin_cell(3, 3, "a".into()), pin_cell(2, 2, "c".into()), unpin_cell(2, 3), unmask_cell(0, 0), mask_cell(9, 9)] {
        assert_eq!(applied(&base, &stale), base, "{stale:?}");
        assert_eq!(<Grid2dMutation as ColdMutation<Grid2dSnapshot>>::diff(&stale, &base).messages().iter().map(|message| message.code.0.as_str()).collect::<Vec<_>>(), ["mutation.partial"], "{stale:?}");
    }
}

/// 👥️ Undo and merge replay the log: a second user's edit below or above an undone tile delete, then redone.
#[test]
fn replaying_the_log_around_an_undone_step_keeps_the_second_users_edit() {
    let base = held_scene();
    let ours = delete_tile("a".into());
    for theirs in [mask_cell(0, 0), assign_cells(vec![pin(1, 2, "c"), pin(2, 3, "b")]), resize_grid(2, 3)] {
        let undone = applied(&base, &theirs);
        assert_eq!(applied(&applied(&base, &ours), &theirs).tiles, applied(&undone, &ours).tiles);
        let below = applied(&applied(&base, &theirs), &ours);
        assert!(below.pinned.iter().all(|pin| pin.tile_id != "a"), "{theirs:?}");
        let above = applied(&applied(&base, &ours), &theirs);
        assert!(above.tiles.iter().all(|tile| tile.id != "a"), "{theirs:?}");
    }
    let keep = assign_cells(vec![pin(0, 0, "c"), pin(0, 3, "b")]);
    let merged = applied(&applied(&base, &mask_cell(0, 0)), &keep);
    assert!(merged.pinned.iter().any(|pin| (pin.x, pin.y) == (0, 3)) && !merged.pinned.iter().any(|pin| (pin.x, pin.y) == (0, 0)));
}
