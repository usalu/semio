//! 🚪️ Native codec and empty foreign-hop declaration for `s.wfc.wfc2d`.

use crate::standards::v1::subsets::any::io::{export_stdio_kinds, import_stdio_kinds, io};
use crate::examples;
use crate::standards::v1::subsets::any::io::text::{mutations, snapshot};
use crate::{Wfc2dMutation, Wfc2dSnapshot};
use protocol::{OpBinary, OpText};
use pack::snapshot::ArtifactDsl;

#[test]
fn io_declares_its_stdio_hops_the_hub_rows_and_a_native_codec() {
    assert_eq!(import_stdio_kinds(), ["stdio.json", "stdio.txt"]);
    assert_eq!(export_stdio_kinds(), ["stdio.dwg", "stdio.dxf", "stdio.json", "stdio.pdf", "stdio.png", "stdio.svg", "stdio.txt"]);
    assert_eq!(crate::artifact_kind().export_stdio_kinds, export_stdio_kinds());
    assert_eq!(crate::artifact_kind().import_stdio_kinds, import_stdio_kinds());
    let declaration = io();
    assert_eq!(declaration.entries.len(), import_stdio_kinds().len() + export_stdio_kinds().len() + 2);
    assert!(declaration.native.snapshot.text.is_some());
    assert!(declaration.native.snapshot.binary.is_some());
    assert!(declaration.native.mutations.text.is_some());
    assert!(declaration.native.mutations.binary.is_some());
    assert!(declaration.native.diff.text.is_some());
    assert!(declaration.native.inferences.is_none());
}

#[test]
fn native_snapshot_text_round_trips_every_example() {
    for document in examples::documents() {
        let printed = crate::standards::v1::subsets::any::io::text::snapshot::print_dsl(&document);
        let parsed = crate::standards::v1::subsets::any::io::text::snapshot::parse_dsl(&printed).unwrap_or_else(|error| panic!("seed {}: {error:?}", document.seed));
        assert_eq!(parsed, document);
        assert_eq!(<Wfc2dSnapshot as ArtifactDsl>::print_dsl(&document), printed);
    }
}

#[test]
fn native_snapshot_pack_round_trips_every_example() {
    for document in examples::documents() {
        let bytes = crate::standards::v1::subsets::any::io::binary::snapshot::encode(&document);
        let parsed = crate::standards::v1::subsets::any::io::binary::snapshot::decode(&bytes).unwrap_or_else(|error| panic!("seed {}: {error:?}", document.seed));
        assert_eq!(parsed, document);
    }
}

#[test]
fn native_mutation_text_and_binary_round_trip_change_seed() {
    let operation = crate::schema::mutations::change_seed::change_seed(99);
    let line = crate::standards::v1::subsets::any::io::text::mutations::print_op(&operation);
    assert_eq!(crate::standards::v1::subsets::any::io::text::mutations::parse_op(&line).expect("op text parses"), operation);
    let bytes = crate::standards::v1::subsets::any::io::binary::mutations::encode_op(&operation).expect("op binary encodes");
    assert_eq!(crate::standards::v1::subsets::any::io::binary::mutations::decode_op(&bytes).expect("op binary decodes"), operation);
    assert_eq!(<Wfc2dMutation as OpText>::print_op(&operation), line);
    assert_eq!(
        <Wfc2dMutation as OpBinary>::decode_op(&<Wfc2dMutation as OpBinary>::encode_op(&operation).expect("encode")).expect("decode"),
        operation
    );
}

fn tuned_solver() -> crate::schema::snapshot::Wfc2dSolver {
    use crate::schema::snapshot::{Wfc2dHeuristic, Wfc2dRestart, Wfc2dRestartKind, Wfc2dSolver};
    Wfc2dSolver { heuristic: Wfc2dHeuristic::Scanline, max_backtracks: Some(0), restart: Wfc2dRestart { kind: Wfc2dRestartKind::Geometric, base: Some(2), factor: Some(1.5) }, max_attempts: 3 }
}

#[test]
fn native_mutation_text_and_binary_round_trip_change_solver() {
    for solver in [tuned_solver(), crate::schema::snapshot::Wfc2dSolver::default()] {
        let operation = crate::schema::mutations::change_solver::change_solver(solver);
        let line = crate::standards::v1::subsets::any::io::text::mutations::print_op(&operation);
        assert!(line.starts_with("change-solver "), "{line}");
        assert_eq!(crate::standards::v1::subsets::any::io::text::mutations::parse_op(&line).expect("op text parses"), operation);
        let bytes = crate::standards::v1::subsets::any::io::binary::mutations::encode_op(&operation).expect("op binary encodes");
        assert_eq!(crate::standards::v1::subsets::any::io::binary::mutations::decode_op(&bytes).expect("op binary decodes"), operation);
    }
}

#[test]
fn invalid_solver_settings_are_refused_by_the_text_codec() {
    for line in [
        "change-solver heuristic=\"mrv\" restart-kind=\"never\" max-attempts=0",
        "change-solver heuristic=\"bogus\" restart-kind=\"never\" max-attempts=1",
        "change-solver heuristic=\"mrv\" restart-kind=\"fixed\" max-attempts=1",
    ] {
        assert!(crate::standards::v1::subsets::any::io::text::mutations::parse_op(line).is_err(), "{line}");
    }
}

#[test]
fn solver_settings_round_trip_through_every_snapshot_carrier() {
    let mut document = examples::two_room_corridor::document();
    document.solver = tuned_solver();
    let printed = <Wfc2dSnapshot as ArtifactDsl>::print_dsl(&document);
    assert_eq!(<Wfc2dSnapshot as ArtifactDsl>::parse_dsl(&printed).expect("snapshot text parses"), document);
    let bytes = crate::standards::v1::subsets::any::io::binary::snapshot::encode(&document);
    assert_eq!(crate::standards::v1::subsets::any::io::binary::snapshot::decode(&bytes).expect("snapshot pack decodes"), document);
}
