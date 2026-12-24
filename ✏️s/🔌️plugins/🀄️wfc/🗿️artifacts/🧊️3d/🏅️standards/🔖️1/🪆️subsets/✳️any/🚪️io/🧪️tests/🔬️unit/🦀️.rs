//! 🚪️ Native codec, stdio.txt hop declaration, and txt leaf for `s.wfc.wfc3d`.

use crate::standards::v1::subsets::any::io::{export_stdio_kinds, import_stdio_kinds, io};
use crate::examples::{tower_stack, two_room_corridor, wall_roof_facade_strip};
use crate::mutations::{self as mutation_builders, Wfc3dMutation};
use crate::schema::snapshot::Wfc3dSnapshot;
use crate::standards::v1::subsets::any::io::{binary::mutations as mutation_binary,text::mutations as mutation_text};

use crate::standards::v1::subsets::any::io::{binary::snapshot as snapshot_binary, text::snapshot as snapshot_text};
use protocol::{OpBinary, OpText};
use pack::snapshot::ArtifactDsl;

fn documents() -> [Wfc3dSnapshot; 3] {
    [two_room_corridor::snapshot(), wall_roof_facade_strip::snapshot(), tower_stack::snapshot()]
}

#[test]
fn io_declares_its_stdio_kinds_and_a_native_codec() {
    assert_eq!(import_stdio_kinds(), &["stdio.json", "stdio.txt"]);
    assert_eq!(export_stdio_kinds(), &["stdio.gltf", "stdio.json", "stdio.obj", "stdio.ply", "stdio.png", "stdio.stl", "stdio.txt"]);
    let declaration = io();
    assert!(declaration.entries.is_empty(), "foreign hops ride the composer registry, not IoDeclaration.entries");
    assert!(declaration.native.snapshot.text.is_some());
    assert!(declaration.native.snapshot.binary.is_some());
    assert!(declaration.native.mutations.text.is_some());
    assert!(declaration.native.mutations.binary.is_some());
    assert!(declaration.native.diff.text.is_none());
    assert!(declaration.native.inferences.is_none());
}

#[test]
fn native_snapshot_text_round_trips_every_example() {
    for document in documents() {
        let printed = snapshot_text::print_dsl(&document);
        let parsed = snapshot_text::parse_dsl(&printed).unwrap_or_else(|error| panic!("seed {}: {error:?}", document.seed));
        assert_eq!(parsed, document);
        assert_eq!(<Wfc3dSnapshot as ArtifactDsl>::print_dsl(&document), printed);
    }
}

#[test]
fn native_snapshot_pack_round_trips_every_example() {
    for document in documents() {
        let bytes = snapshot_binary::encode(&document);
        let parsed = snapshot_binary::decode(&bytes).unwrap_or_else(|error| panic!("seed {}: {error:?}", document.seed));
        assert_eq!(parsed, document);
    }
}

#[test]
fn native_mutation_text_and_binary_round_trip_change_seed() {
    let operation = mutation_builders::change_seed(99);
    let line = mutation_text::print_op(&operation);
    assert_eq!(mutation_text::parse_op(&line).expect("op text parses"), operation);
    let bytes = mutation_binary::encode_op(&operation).expect("op binary encodes");
    assert_eq!(mutation_binary::decode_op(&bytes).expect("op binary decodes"), operation);
    assert_eq!(<Wfc3dMutation as OpText>::print_op(&operation), line);
    assert_eq!(
        <Wfc3dMutation as OpBinary>::decode_op(&<Wfc3dMutation as OpBinary>::encode_op(&operation).expect("encode")).expect("decode"),
        operation
    );
}

fn tuned_solver() -> crate::schema::snapshot::Wfc3dSolver {
    use crate::schema::snapshot::{Wfc3dHeuristic, Wfc3dRestart, Wfc3dRestartKind, Wfc3dSolver};
    Wfc3dSolver { heuristic: Wfc3dHeuristic::Mrv, max_backtracks: Some(1000), restart: Wfc3dRestart { kind: Wfc3dRestartKind::Geometric, base: Some(8), factor: Some(1.5) }, max_attempts: 3 }
}

#[test]
fn native_mutation_text_and_binary_round_trip_change_solver() {
    for solver in [tuned_solver(), crate::schema::snapshot::Wfc3dSolver::default()] {
        let operation = mutation_builders::change_solver(solver);
        let line = mutation_text::print_op(&operation);
        assert!(line.starts_with("change-solver "), "{line}");
        assert_eq!(mutation_text::parse_op(&line).expect("op text parses"), operation);
        let bytes = mutation_binary::encode_op(&operation).expect("op binary encodes");
        assert_eq!(mutation_binary::decode_op(&bytes).expect("op binary decodes"), operation);
    }
}

#[test]
fn native_mutation_text_and_binary_round_trip_restrict_slot() {
    for tile_ids in [vec!["corridor".to_string(), "room".to_string()], Vec::new()] {
        let operation = mutation_builders::restrict_slot("room-a".into(), tile_ids);
        let line = mutation_text::print_op(&operation);
        assert!(line.starts_with("restrict-slot "), "{line}");
        assert_eq!(mutation_text::parse_op(&line).expect("op text parses"), operation);
        let bytes = mutation_binary::encode_op(&operation).expect("op binary encodes");
        assert_eq!(mutation_binary::decode_op(&bytes).expect("op binary decodes"), operation);
    }
}

#[test]
fn the_packed_mutations_of_the_largest_document_round_trip_in_text_and_binary() {
    use crate::standards::v1::subsets::any::schema::mutations::set_slot_restrictions::pack_tile_sets;
    use semio_s_artifact_wfc_3d_snapshot::standards::v1::subsets::any::schema::snapshot::pack_slot_words;
    for count in [3, 65536] {
        let layout = "0".repeat(64);
        let words = pack_slot_words(&vec![0; count]);
        let tiles = vec!["corridor".to_string(), "room".to_string()];
        let named = vec!["room-a".to_string(), "room-b".to_string()];
        for (keyword, tag, operation) in [
            ("set-slot-pins ", 22, mutation_builders::set_slot_pins(Vec::new(), tiles.clone(), words.clone(), layout.clone())),
            ("set-slot-pins ", 22, mutation_builders::set_slot_pins(named.clone(), tiles.clone(), words.clone(), String::new())),
            ("set-slot-restrictions ", 23, mutation_builders::set_slot_restrictions(Vec::new(), tiles.clone(), pack_tile_sets(&[vec![0, 1]]), words.clone(), layout.clone())),
            ("set-slot-restrictions ", 23, mutation_builders::set_slot_restrictions(named.clone(), tiles.clone(), pack_tile_sets(&[vec![0, 1]]), words.clone(), String::new())),
        ] {
            let line = mutation_text::print_op(&operation);
            assert!(line.starts_with(keyword), "{keyword}");
            assert_eq!(mutation_text::parse_op(&line).expect("op text parses"), operation);
            let bytes = mutation_binary::encode_op(&operation).expect("op binary encodes");
            assert_eq!(bytes[..2], [1, tag]);
            assert_eq!(mutation_binary::decode_op(&bytes).expect("op binary decodes"), operation);
            dsl::original_receiving::check_receiving_round_trip(std::slice::from_ref(&operation)).expect("original binary receiving");
        }
    }
}

#[test]
fn slot_restrictions_round_trip_through_every_snapshot_carrier() {
    let mut document = two_room_corridor::snapshot();
    document.slots[1].restricted_tile_ids = vec!["corridor".into(), "room".into()];
    let printed = snapshot_text::print_dsl(&document);
    assert_eq!(snapshot_text::parse_dsl(&printed).expect("text parses"), document);
    assert_eq!(snapshot_binary::decode(&snapshot_binary::encode(&document)).expect("pack decodes"), document);
}

#[test]
fn invalid_solver_settings_are_refused_by_the_text_codec() {
    for line in [
        "change-solver heuristic=\"mrv\" restart-kind=\"never\" max-attempts=0",
        "change-solver heuristic=\"bogus\" restart-kind=\"never\" max-attempts=1",
        "change-solver heuristic=\"mrv\" restart-kind=\"fixed\" max-attempts=1",
    ] {
        assert!(mutation_text::parse_op(line).is_err(), "{line}");
    }
}

#[test]
fn solver_settings_round_trip_through_every_snapshot_carrier() {
    let mut document = two_room_corridor::snapshot();
    document.solver = tuned_solver();
    let printed = snapshot_text::print_dsl(&document);
    assert_eq!(snapshot_text::parse_dsl(&printed).expect("snapshot text parses"), document);
    let bytes = snapshot_binary::encode(&document);
    assert_eq!(snapshot_binary::decode(&bytes).expect("snapshot pack decodes"), document);
}

#[test]
fn default_solver_leaves_the_printed_document_unchanged() {
    assert!(!snapshot_text::print_dsl(&two_room_corridor::snapshot()).contains("solver"));
}

#[test]
fn stdio_txt_leaf_round_trips_tower_stack() {
    let document = tower_stack::snapshot();
    let printed = snapshot_text::print_dsl(&document);
    let parsed = crate::standards::v1::subsets::any::io::import::deserializers::artifacts::txt::v_utf_8::any::deserialize_bytes(printed.as_bytes()).expect("txt leaf parses");
    assert_eq!(parsed, document);
}
