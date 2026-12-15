//! 🧪️ `Wfc2dSnapshot` — default, addressing and relation-universe laws.

use crate::schema::snapshot::{relations, slot_index, tile_index, Wfc2dHeuristic, Wfc2dRestart, Wfc2dRestartKind, Wfc2dSnapshot, Wfc2dSolver, WFC_2D_DEFAULT_RELATION, WFC_2D_DOCUMENT_SCHEMA};

#[test]
fn default_carries_the_schema_and_nothing_else() {
    let document = Wfc2dSnapshot::default();
    assert_eq!(document.schema, WFC_2D_DOCUMENT_SCHEMA);
    assert_eq!(document.seed, 0);
    assert!(document.slots.is_empty() && document.edges.is_empty() && document.tiles.is_empty() && document.rules.is_empty());
}

#[test]
fn addressing_finds_authored_rows() {
    let document = crate::examples::two_room_corridor::document();
    assert_eq!(slot_index(&document, "room-a"), Some(1));
    assert_eq!(slot_index(&document, "nope"), None);
    assert_eq!(tile_index(&document, "room"), Some(1));
}

#[test]
fn relations_are_distinct_and_ascending() {
    let document = crate::examples::wall_roof_facade_strip::document();
    assert_eq!(relations(&document), vec!["above".to_string(), "beside".to_string()]);
    assert_eq!(relations(&crate::examples::two_room_corridor::document()), vec![WFC_2D_DEFAULT_RELATION.to_string()]);
}

/// 🎒️ The native pack envelope round-trips every bundled example byte for byte.
#[test]
fn pack_round_trips_every_example() {
    for document in crate::examples::documents() {
        let bytes = <Wfc2dSnapshot as pack::snapshot::ArtifactPack>::encode_pack(&document);
        let decoded = <Wfc2dSnapshot as pack::snapshot::ArtifactPack>::decode_pack(&bytes).expect("pack decodes");
        assert_eq!(decoded, document);
    }
}

#[test]
fn default_solver_is_the_unbounded_single_attempt_weighted_entropy_search() {
    let solver = Wfc2dSnapshot::default().solver;
    assert_eq!(solver, Wfc2dSolver { heuristic: Wfc2dHeuristic::WeightedEntropy, max_backtracks: None, restart: Wfc2dRestart { kind: Wfc2dRestartKind::Never, base: None, factor: None }, max_attempts: 1 });
    assert_eq!(solver.validate(), Ok(()));
}

#[test]
fn solver_validation_states_the_canonical_shape() {
    let restart = |kind, base, factor| Wfc2dSolver { restart: Wfc2dRestart { kind, base, factor }, ..Default::default() };
    assert!(Wfc2dSolver { max_attempts: 0, ..Default::default() }.validate().is_err());
    assert!(restart(Wfc2dRestartKind::Never, Some(1), None).validate().is_err());
    assert!(restart(Wfc2dRestartKind::Fixed, None, None).validate().is_err());
    assert!(restart(Wfc2dRestartKind::Fixed, Some(0), None).validate().is_err());
    assert!(restart(Wfc2dRestartKind::Luby, Some(3), Some(2.0)).validate().is_err());
    assert!(restart(Wfc2dRestartKind::Geometric, Some(4), Some(1.0)).validate().is_err());
    assert!(restart(Wfc2dRestartKind::Geometric, Some(4), Some(f64::NAN)).validate().is_err());
    assert!(restart(Wfc2dRestartKind::Geometric, Some(4), Some(f64::INFINITY)).validate().is_err());
    assert!(restart(Wfc2dRestartKind::Fixed, Some(5), None).validate().is_ok());
    assert!(restart(Wfc2dRestartKind::Luby, Some(5), None).validate().is_ok());
    assert!(restart(Wfc2dRestartKind::Geometric, Some(2), Some(1.5)).validate().is_ok());
}

#[test]
fn solver_canonical_text_round_trips_and_refuses_the_rest() {
    let solver = Wfc2dSolver { heuristic: Wfc2dHeuristic::Scanline, max_backtracks: Some(0), restart: Wfc2dRestart { kind: Wfc2dRestartKind::Geometric, base: Some(2), factor: Some(1.5) }, max_attempts: 3 };
    assert_eq!(solver.to_canonical_text(), "scanline;0;geometric;2;1.5;3");
    assert_eq!(Wfc2dSolver::from_canonical_text(&solver.to_canonical_text()), Ok(solver));
    assert_eq!(Wfc2dSolver::from_canonical_text(&Wfc2dSolver::default().to_canonical_text()), Ok(Wfc2dSolver::default()));
    for bad in ["", "mrv;;never;;;0", "mrv;;never;;;01", "bogus;;never;;;1", "mrv;;fixed;;;1", "mrv;;never;;;1;"] {
        assert!(Wfc2dSolver::from_canonical_text(bad).is_err(), "{bad:?}");
    }
}
