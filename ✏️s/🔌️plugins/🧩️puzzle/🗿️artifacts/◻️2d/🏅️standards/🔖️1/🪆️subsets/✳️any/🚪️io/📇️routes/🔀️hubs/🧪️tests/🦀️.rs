//! 🔬️ puzzle2d hub and block2d routes through the registry, on an asymmetric two-node board.
use super::*;
use crate::standards::v1::subsets::any::io::routes::entries;
use semio_framework::io_schema::IoPayload;
use semio_framework_artifact_reference::{ArtifactDialect, Dialect, StandardId, SubsetId};
use semio_framework_test_original_snapshot_owners::io_run;
use semio_os_kernel::io::io_mechanism::{io_register, io_route};
use semio_os_kernel::sqlite_snapshot::SqliteDatabaseLimits;
use semio_s_plugin_puzzle_hub_conversions::ArtifactPack;

const fn hub(subset: &'static str) -> Dialect {
    Dialect { artifact_kind: "s.stdio.semio", standard: StandardId("v1"), subset: SubsetId(subset) }
}

const BLOCK: Dialect = Dialect { artifact_kind: "s.block.block2d", standard: StandardId("1"), subset: SubsetId("*") };

async fn run<From: ArtifactPack, Into: ArtifactPack>(from: Dialect, into: Dialect, value: &From) -> (Into, Vec<String>) {
    io_register(entries()).expect("puzzle2d io registration");
    let route = io_route(&ArtifactDialect::from(from), &ArtifactDialect::from(into), 1).await.expect("registered edge").value;
    let outcome = io_run(&route, IoPayload::Binary(value.encode_pack()), SqliteDatabaseLimits::default(), &mut |_| true).await.expect("hop");
    let IoPayload::Binary(bytes) = outcome.value else { panic!("binary payload") };
    (Into::decode_pack(&bytes).expect("snapshot pack"), outcome.diagnostics.iter().map(|diagnostic| diagnostic.code.0.clone()).collect())
}

fn source() -> Snapshot {
    let node = |id: &str, x: f64, y: f64| Piece { id: id.into(), kind: "cell".into(), label: id.to_uppercase(), at: [x, y], ..Piece::default() };
    let mut a = node("a", 30.0, 40.0);
    (a.width, a.height) = (20.0, 20.0);
    a.ports = vec![Port { id: "a:east".into(), kind: "h".into(), angle: 0.5, ..Port::default() }];
    let mut b = node("b", 130.0, 60.0);
    (b.width, b.height, b.round) = (40.0, 24.0, false);
    b.ports = vec![Port { id: "b:west".into(), kind: "h".into(), angle: 3.0, ..Port::default() }];
    snapshot(&Assembly { kinds: Vec::new(), pieces: vec![a, b], links: vec![Link { id: "ab".into(), from_port: "a:east".into(), to_port: "b:west".into(), params: [1.0, 2.0, 0.0, 90.0, 0.0, 0.0, 3.0, 4.0], ..Link::default() }] })
}

fn centres(assembly: &Assembly) -> Vec<[f64; 2]> {
    assembly.pieces.iter().map(|piece| piece.at).collect()
}

#[semio_framework_async_macros::async_test]
async fn drawing_keeps_each_node_outline_and_the_connecting_line() {
    let (drawing, diagnostics): (SemioDrawingSnapshot, _) = run(NATIVE, hub("drawing"), &source()).await;
    assert!(diagnostics.contains(&"puzzle2d.drawing.picture-only".to_string()));
    let (back, diagnostics): (Snapshot, _) = run(hub("drawing"), NATIVE, &drawing).await;
    let back = assembly(&back);
    assert_eq!(back.pieces.iter().map(|piece| (piece.width, piece.height, piece.round)).collect::<Vec<_>>(), [(20.0, 20.0, true), (40.0, 24.0, false)]);
    let [first, second] = [centres(&back)[0], centres(&back)[1]];
    assert_eq!([second[0] - first[0], second[1] - first[1]], [100.0, 20.0]);
    assert!(diagnostics.contains(&"puzzle.drawing.content-dropped".to_string()), "the link line is reported, not guessed");
}

#[semio_framework_async_macros::async_test]
async fn kit_and_graph_return_nodes_handles_and_edges() {
    let source = source();
    let (graph, _): (SemioGraphSnapshot, _) = run(NATIVE, hub("graph"), &source).await;
    let (back, _): (Snapshot, _) = run(hub("graph"), NATIVE, &graph).await;
    assert_eq!(assembly(&back), assembly(&source));
    let (kit, _): (SemioKitSnapshot, _) = run(NATIVE, hub("kit"), &source).await;
    let (back, _): (Snapshot, _) = run(hub("kit"), NATIVE, &kit).await;
    assert_eq!(centres(&assembly(&back)), centres(&assembly(&source)));
    assert_eq!((back.nodes.len(), back.edges.len()), (2, 1));
    let (table, _): (SemioTableSnapshot, _) = run(NATIVE, hub("table"), &source).await;
    assert_eq!(table.rows.len(), 2);
}

#[semio_framework_async_macros::async_test]
async fn a_block_becomes_a_catalog_and_returns_unchanged() {
    let mut block = Block2dSnapshot::default();
    block.node_kind.id = "cell".into();
    block.node_kind.name = "Cell".into();
    block.node_kind.label = "Cell".into();
    block.handles = vec![Block2dHandleTemplate { id: "east".into(), handle_kind: "h".into(), angle: 0.25, radius: 3.0 }];
    block.handle_kinds = vec![Block2dHandleKind { id: "h".into(), name: "Hook".into(), label: "Hook".into(), color: "#f00".into(), default_wire_kind: "w".into() }];
    let (puzzle, _): (Snapshot, _) = run(BLOCK, NATIVE, &block).await;
    assert!(puzzle.nodes.is_empty());
    let (back, diagnostics): (Block2dSnapshot, _) = run(NATIVE, BLOCK, &puzzle).await;
    assert!(diagnostics.is_empty());
    assert_eq!((back.node_kind, back.handles, back.handle_kinds), (block.node_kind, block.handles, block.handle_kinds));
}
