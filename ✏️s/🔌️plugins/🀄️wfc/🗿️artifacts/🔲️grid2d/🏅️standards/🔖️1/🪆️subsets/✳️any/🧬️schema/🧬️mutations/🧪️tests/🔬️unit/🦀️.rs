//! 🧪️ `Grid2dMutation` laws — the kind roster, the canonical-position helpers, the text/binary op
//! round trip, and the cascade every collection mutation owes its own inverse.

use crate::schema::snapshot::Grid2dSnapshot;
use protocol::{ColdMutation, Mutation};
use crate::standards::v1::subsets::any::schema::mutations::*;
use crate::schema::snapshot::{WfcAdjacencyRule2d, WfcCell2d, WfcDirection2d, WfcHeuristic2d, WfcPinnedCell2d, WfcRestart2d, WfcRestartKind2d, WfcSolver2d, WfcTile2d};

fn tile(id: &str) -> WfcTile2d {
    WfcTile2d { id: id.into(), weight: 1.0, ..Default::default() }
}

fn tuned_solver() -> WfcSolver2d {
    WfcSolver2d { heuristic: WfcHeuristic2d::Mrv, max_backtracks: Some(0), restart: WfcRestart2d { kind: WfcRestartKind2d::Geometric, base: Some(4), factor: Some(1.5) }, max_attempts: 3 }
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
        change_tile_label("a".into(), Some("A".into())),
        change_rule("r-a-c".into(), WfcDirection2d::Left, false),
        change_solver(tuned_solver()),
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
    let mutations: [Grid2dMutation; 11] = [change_seed(42), resize_grid(4, 4), pin_cell(1, 1, "a".into()), delete_rule("r-a-c".into()), unmask_cell(2, 1), create_tile(tile("tile-with-media")), change_tile_label("a".into(), Some("Alpha".into())), change_tile_label("a".into(), None), change_rule("r-a-c".into(), WfcDirection2d::Bottom, false), change_solver(tuned_solver()), change_solver(WfcSolver2d::default())];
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
fn a_pin_on_a_masked_cell_is_refused_outright() {
    let outcome = <Grid2dMutation as ColdMutation<Grid2dSnapshot>>::diff(&pin_cell(2, 1, "a".into()), &scene());
    assert!(outcome.messages().iter().any(|message| message.code.0 == "mutation.invariant"));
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

/// 🔀 A rule edit may not collide with another rule of the same pair and direction, and it inverts exactly.
#[test]
fn change_rule_refuses_a_direction_collision_and_inverts_exactly() {
    let mut base = scene();
    base.rules.push(WfcAdjacencyRule2d { id: "r-a-c-left".into(), tile_a_id: "a".into(), tile_b_id: "c".into(), direction: WfcDirection2d::Left, allowed: true });
    let refused = <Grid2dMutation as ColdMutation<Grid2dSnapshot>>::diff(&change_rule("r-a-c".into(), WfcDirection2d::Left, true), &base);
    assert!(refused.messages().iter().any(|message| message.code.0 == "mutation.invariant"));
    let edit = change_rule("r-a-c".into(), WfcDirection2d::Top, false);
    let applied = protocol::apply_diff_cold(<Grid2dMutation as ColdMutation<Grid2dSnapshot>>::diff(&edit, &base).diff(), &base).expect("edit applies");
    assert_eq!((applied.rules[0].direction, applied.rules[0].allowed), (WfcDirection2d::Top, false));
    let undone = inverse_grid2d_mutation(&base, &edit).expect("inverse");
    let mut state = applied;
    for step in &undone {
        state = protocol::apply_diff_cold(<Grid2dMutation as ColdMutation<Grid2dSnapshot>>::diff(step, &state).diff(), &state).expect("inverse applies");
    }
    assert_eq!(state, base);
}

/// 📛 A tile label is renamed and cleared in place, a blank label is refused, and each edit inverts exactly.
#[test]
fn change_tile_label_renames_clears_and_inverts() {
    let base = scene();
    let refused = <Grid2dMutation as ColdMutation<Grid2dSnapshot>>::diff(&change_tile_label("a".into(), Some("  ".into())), &base);
    assert!(refused.messages().iter().any(|message| message.code.0 == "mutation.invariant"));
    let renamed = protocol::apply_diff_cold(<Grid2dMutation as ColdMutation<Grid2dSnapshot>>::diff(&change_tile_label("a".into(), Some("Alpha".into())), &base).diff(), &base).expect("rename applies");
    assert_eq!(renamed.tiles[0].label.as_deref(), Some("Alpha"));
    let cleared = protocol::apply_diff_cold(<Grid2dMutation as ColdMutation<Grid2dSnapshot>>::diff(&change_tile_label("a".into(), None), &renamed).diff(), &renamed).expect("clear applies");
    assert_eq!(cleared, base);
    let undone = inverse_grid2d_mutation(&renamed, &change_tile_label("a".into(), None)).expect("inverse");
    assert_eq!(undone, vec![change_tile_label("a".into(), Some("Alpha".into()))]);
}

/// 📏️ The shared limits fixture decides which grid extents `resize-grid` accepts — the same JSON a second implementation replays.
#[test]
fn resize_grid_obeys_the_language_neutral_extent_limits() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../../../../../../../🧪️tests/🧫️grid2d-limits/🔣️.json")).expect("limits fixture");
    assert_eq!(fixture["maxExtent"].as_u64(), Some(u64::from(crate::schema::snapshot::WFC_GRID2D_MAX_EXTENT)));
    for case in fixture["cases"].as_array().expect("cases") {
        let (width, height) = (case["width"].as_u64().unwrap() as u32, case["height"].as_u64().unwrap() as u32);
        let outcome = <Grid2dMutation as ColdMutation<Grid2dSnapshot>>::diff(&resize_grid(width, height), &scene());
        let refused = outcome.messages().iter().any(|message| message.code.0 == "mutation.invariant");
        assert_eq!(!refused, case["accepted"].as_bool().unwrap(), "{}", case["id"]);
    }
}

/// 🎛️ A solver change installs the new settings as one scalar lane, refuses inadmissible settings, is a no-op for identical settings and inverts exactly.
#[test]
fn change_solver_validates_installs_and_inverts_exactly() {
    let base = scene();
    let diff = |solver: WfcSolver2d| <Grid2dMutation as ColdMutation<Grid2dSnapshot>>::diff(&change_solver(solver), &base);
    let invalid = [
        WfcSolver2d { max_attempts: 0, ..WfcSolver2d::default() },
        WfcSolver2d { restart: WfcRestart2d { kind: WfcRestartKind2d::Never, base: Some(1), factor: None }, ..WfcSolver2d::default() },
        WfcSolver2d { restart: WfcRestart2d { kind: WfcRestartKind2d::Fixed, base: Some(0), factor: None }, ..WfcSolver2d::default() },
        WfcSolver2d { restart: WfcRestart2d { kind: WfcRestartKind2d::Luby, base: None, factor: None }, ..WfcSolver2d::default() },
        WfcSolver2d { restart: WfcRestart2d { kind: WfcRestartKind2d::Fixed, base: Some(2), factor: Some(2.0) }, ..WfcSolver2d::default() },
        WfcSolver2d { restart: WfcRestart2d { kind: WfcRestartKind2d::Geometric, base: Some(2), factor: Some(1.0) }, ..WfcSolver2d::default() },
        WfcSolver2d { restart: WfcRestart2d { kind: WfcRestartKind2d::Geometric, base: Some(2), factor: Some(f64::NAN) }, ..WfcSolver2d::default() },
        WfcSolver2d { restart: WfcRestart2d { kind: WfcRestartKind2d::Geometric, base: Some(0), factor: Some(2.0) }, ..WfcSolver2d::default() },
    ];
    for solver in invalid {
        assert!(diff(solver).messages().iter().any(|message| message.code.0 == "mutation.invariant"), "{solver:?}");
    }
    assert!(diff(WfcSolver2d::default()).messages().iter().any(|message| message.code.0 == "mutation.no-op"));
    let edit = change_solver(tuned_solver());
    let applied = protocol::apply_diff_cold(<Grid2dMutation as ColdMutation<Grid2dSnapshot>>::diff(&edit, &base).diff(), &base).expect("edit applies");
    assert_eq!(applied.solver, tuned_solver());
    assert_eq!(applied.seed, base.seed);
    let undone = inverse_grid2d_mutation(&base, &edit).expect("inverse");
    assert_eq!(undone, vec![change_solver(WfcSolver2d::default())]);
    let mut state = applied;
    for step in &undone {
        state = protocol::apply_diff_cold(<Grid2dMutation as ColdMutation<Grid2dSnapshot>>::diff(step, &state).diff(), &state).expect("inverse applies");
    }
    assert_eq!(state, base);
}

/// 🔌️ The mapping from the document's settings to the engine's job configuration: the default equals `WfcJobConfig::default()`, every field is carried and inadmissible values clamp.
#[test]
fn solver_maps_onto_the_engine_job_config() {
    use semio_s_plugin_wfc_engine::job::{ObserveHeuristic, RestartSchedule, WfcJobConfig};
    assert_eq!(WfcSolver2d::default().job_config(), WfcJobConfig::default());
    let config = tuned_solver().job_config();
    assert_eq!((config.heuristic, config.max_backtracks, config.restart, config.max_attempts), (ObserveHeuristic::Mrv, Some(0), RestartSchedule::Geometric { base: 4, factor: 1.5 }, 3));
    let kinds = [(WfcRestartKind2d::Fixed, RestartSchedule::Fixed(7)), (WfcRestartKind2d::Luby, RestartSchedule::Luby(7)), (WfcRestartKind2d::Never, RestartSchedule::Never)];
    for (kind, schedule) in kinds {
        assert_eq!(WfcSolver2d { restart: WfcRestart2d { kind, base: Some(7), factor: None }, ..WfcSolver2d::default() }.job_config().restart, schedule);
    }
    let clamped = WfcSolver2d { heuristic: WfcHeuristic2d::Scanline, max_attempts: 0, restart: WfcRestart2d { kind: WfcRestartKind2d::Geometric, base: Some(0), factor: Some(0.5) }, ..WfcSolver2d::default() }.job_config();
    assert_eq!((clamped.heuristic, clamped.max_attempts, clamped.restart), (ObserveHeuristic::Scanline, 1, RestartSchedule::Geometric { base: 1, factor: 2.0 }));
}
