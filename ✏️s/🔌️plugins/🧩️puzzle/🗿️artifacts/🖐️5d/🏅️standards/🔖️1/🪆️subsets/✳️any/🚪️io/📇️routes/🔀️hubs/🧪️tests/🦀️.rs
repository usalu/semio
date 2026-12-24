//! 🔬️ puzzle5d hub and block5d routes through the registry, on an asymmetric two-part assembly.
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

const BLOCK: Dialect = Dialect { artifact_kind: "s.block.block5d", standard: StandardId("1"), subset: SubsetId("*") };

async fn run<From: ArtifactPack, Into: ArtifactPack>(from: Dialect, into: Dialect, value: &From) -> (Into, Vec<String>) {
    io_register(entries()).expect("puzzle5d io registration");
    let route = io_route(&ArtifactDialect::from(from), &ArtifactDialect::from(into), 1).await.expect("registered edge").value;
    let outcome = io_run(&route, IoPayload::Binary(value.encode_pack()), SqliteDatabaseLimits::default(), &mut |_| true).await.expect("hop");
    let IoPayload::Binary(bytes) = outcome.value else { panic!("binary payload") };
    (Into::decode_pack(&bytes).expect("snapshot pack"), outcome.diagnostics.iter().map(|diagnostic| diagnostic.code.0.clone()).collect())
}

fn source() -> Snapshot {
    let half = std::f64::consts::FRAC_1_SQRT_2;
    let a = Piece { id: "a".into(), kind: "wall".into(), position: [10.0, 0.0, 0.0], rotation: [0.0, 0.0, half, half], scale: [2.0, 1.0, 1.0], at: [30.0, 40.0], width: 20.0, height: 20.0, ports: vec![Port { id: "q".into(), position: [1.0, 0.0, 0.0], direction: [1.0, 0.0, 0.0], angle: 0.5, ..Port::default() }], ..Piece::default() };
    let b = Piece { id: "b".into(), kind: "roof".into(), position: [0.0, 5.0, 1.0], at: [130.0, 60.0], width: 40.0, height: 24.0, round: false, ports: vec![Port { id: "p".into(), position: [1.0, 2.0, 3.0], direction: [0.0, 1.0, 0.0], ..Port::default() }], ..Piece::default() };
    snapshot(&Assembly { kinds: Vec::new(), pieces: vec![a, b], links: vec![Link { id: "ab".into(), from_port: "a:q".into(), to_port: "b:p".into(), ..Link::default() }] })
}

fn close(a: [f64; 3], b: [f64; 3]) {
    assert!(a.iter().zip(&b).all(|(a, b)| (a - b).abs() < 1e-9), "{a:?} != {b:?}");
}

#[semio_framework_async_macros::async_test]
async fn mesh_places_each_part_and_drawing_keeps_the_board() {
    let (mesh, diagnostics): (SemioMeshSnapshot, _) = run(NATIVE, hub("mesh"), &source()).await;
    assert_eq!(mesh.meshes.len(), 2);
    let points = |index: usize| mesh.meshes[index].primitives[0].positions.iter().map(|p| [p.x, p.y, p.z]).collect::<Vec<_>>();
    close(points(0)[0], [10.0, 0.0, 0.0]);
    close(points(0)[1], [10.0, 2.0, 0.0]);
    close(points(1)[1], [1.0, 7.0, 4.0]);
    assert!(diagnostics.contains(&"puzzle.mesh.geometry-not-embedded".to_string()));
    let (back, _): (Snapshot, _) = run(hub("mesh"), NATIVE, &mesh).await;
    assert_eq!(back.parts.len(), 2);
    let (drawing, _): (SemioDrawingSnapshot, _) = run(NATIVE, hub("drawing"), &source()).await;
    let (back, _): (Snapshot, _) = run(hub("drawing"), NATIVE, &drawing).await;
    let sizes: Vec<_> = back.parts.iter().map(|part| (part.part_2d.radius, part.part_2d.width, part.part_2d.height)).collect();
    assert_eq!(sizes, [(Some(10.0), None, None), (None, Some(40.0), Some(24.0))]);
}

#[semio_framework_async_macros::async_test]
async fn kit_graph_and_table_keep_parts_and_fasteners() {
    let source = source();
    let (graph, _): (SemioGraphSnapshot, _) = run(NATIVE, hub("graph"), &source).await;
    let (back, _): (Snapshot, _) = run(hub("graph"), NATIVE, &graph).await;
    assert_eq!(back.fasteners, source.fasteners);
    assert_eq!(back.parts.iter().map(|part| (part.id.clone(), part.part_2d.x, part.part_3d.origin, part.grips.len())).collect::<Vec<_>>(), [("a".to_string(), 30.0, [10.0, 0.0, 0.0], 1), ("b".to_string(), 130.0, [0.0, 5.0, 1.0], 1)]);
    let (kit, _): (SemioKitSnapshot, _) = run(NATIVE, hub("kit"), &source).await;
    assert_eq!(kit.designs[0].connections.len(), 1);
    let (back, _): (Snapshot, _) = run(hub("kit"), NATIVE, &kit).await;
    assert_eq!((back.parts.len(), back.fasteners.len()), (2, 1));
    let (table, _): (SemioTableSnapshot, _) = run(NATIVE, hub("table"), &source).await;
    assert_eq!(table.rows.len(), 2);
}

#[semio_framework_async_macros::async_test]
async fn a_block_becomes_a_catalog_and_returns_its_kind() {
    let mut block = Block5dSnapshot::default();
    block.part_kind.id = "cell".into();
    block.part_kind.name = "Cell".into();
    block.part_kind.label = "Cell".into();
    block.grips = vec![Block5dGripTemplate { id: "east".into(), grip_kind: "h".into(), angle: 0.0, radius_2d: 0.0, position: [1.0, 2.0, 3.0], direction: [1.0, 0.0, 0.0], radius_3d: 0.5 }];
    let (puzzle, _): (Snapshot, _) = run(BLOCK, NATIVE, &block).await;
    assert_eq!(puzzle.parts.len(), 0);
    let (back, _): (Block5dSnapshot, _) = run(NATIVE, BLOCK, &puzzle).await;
    assert_eq!((back.part_kind, back.grips), (block.part_kind, block.grips));
}
