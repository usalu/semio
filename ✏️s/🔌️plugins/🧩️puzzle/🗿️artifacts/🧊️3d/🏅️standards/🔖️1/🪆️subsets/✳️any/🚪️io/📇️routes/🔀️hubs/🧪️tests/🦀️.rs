//! 🔬️ puzzle3d hub and block3d routes through the registry, on the shared asymmetric two-piece fixture.
use super::*;
use crate::routes::entries;
use semio_framework::io_schema::IoPayload;
use semio_framework_artifact_reference::{ArtifactDialect, Dialect, StandardId, SubsetId};
use semio_framework_test_original_snapshot_owners::io_run;
use semio_os_kernel::io::io_mechanism::{io_register, io_route};
use semio_os_kernel::sqlite_snapshot::SqliteDatabaseLimits;
use semio_s_plugin_puzzle_hub_conversions::{embed_mesh, ArtifactPack};
use serde_json::Value;

fn fixture() -> Value {
    serde_json::from_str(include_str!("../../../../../../../../../../🔨️modules/🔀️hub-conversions/🧪️tests/🧫️fixtures/🧩️assembly.json")).unwrap()
}

fn floats<const N: usize>(value: &Value) -> [f64; N] {
    std::array::from_fn(|index| value[index].as_f64().unwrap())
}

fn source() -> Snapshot {
    let fixture = fixture();
    let mut snapshot = Snapshot::default();
    snapshot.objects = fixture["pieces"].as_array().unwrap().iter().map(|piece| {
        let mesh_url = piece["triangle"].as_array().map(|triangle| {
            let points = triangle.iter().map(floats::<3>).collect::<Vec<_>>();
            let mut mesh = semio_s_plugin_puzzle_hub_conversions::SemioMeshSnapshot::default();
            mesh.meshes = serde_free_triangle(&points);
            embed_mesh(&mesh)
        });
        Puzzle3dObject { representation_id: None,
            id: piece["id"].as_str().unwrap().into(),
            label: None,
            object_kind: Some(piece["kind"].as_str().unwrap().into()),
            anchor: Puzzle3dObjectAnchor::Fixed,
            origin: floats(&piece["position"]),
            orientation: Some(floats(&piece["rotation"])),
            scale: Some(Puzzle3dScale::Vec3(floats(&piece["scale"]))),
            mesh_url,
            vortices: piece["ports"].as_array().unwrap().iter().map(|port| Puzzle3dVortex { id: port["id"].as_str().unwrap().into(), vortex_kind: None, label: None, position: floats(&port["position"]), direction: None, radius: None, hidden: false, locked: false }).collect(),
            hidden: false,
            locked: false,
        }
    }).collect();
    snapshot.attractions = vec![Puzzle3dAttraction { id: "l".into(), attracting: "a:q".into(), attracted: "b:p".into(), gap: 0.5, shift: 0.0, rise: 0.0, rotation: 90.0, turn: 0.0, tilt: 0.0, x: 1.0, y: -1.0 }];
    snapshot
}

fn serde_free_triangle(points: &[[f64; 3]]) -> Vec<semio_s_artifact_stdio_semio_mesh_snapshot::schema::snapshot::SemioMesh> {
    use semio_s_artifact_stdio_semio_base::schema::geometry::SemioPoint3;
    use semio_s_artifact_stdio_semio_mesh_snapshot::schema::snapshot::{SemioMesh, SemioPrimitive};
    vec![SemioMesh { id: "m".into(), primitives: vec![SemioPrimitive { id: "t".into(), positions: points.iter().map(|p| SemioPoint3 { x: p[0], y: p[1], z: p[2] }).collect(), indices: vec![0, 1, 2], ..SemioPrimitive::default() }] }]
}

const fn hub(subset: &'static str) -> Dialect {
    Dialect { artifact_kind: "s.stdio.semio", standard: StandardId("v1"), subset: SubsetId(subset) }
}

const BLOCK: Dialect = Dialect { artifact_kind: "s.block.block3d", standard: StandardId("1"), subset: SubsetId("*") };

async fn run<From: ArtifactPack, Into: ArtifactPack>(from: Dialect, into: Dialect, value: &From) -> (Into, Vec<String>) {
    io_register(entries()).expect("puzzle3d io registration");
    let route = io_route(&ArtifactDialect::from(from), &ArtifactDialect::from(into), 1).await.expect("registered edge").value;
    let outcome = io_run(&route, IoPayload::Binary(value.encode_pack()), SqliteDatabaseLimits::default(), &mut |_| true).await.expect("hop");
    let IoPayload::Binary(bytes) = outcome.value else { panic!("binary payload") };
    (Into::decode_pack(&bytes).expect("snapshot pack"), outcome.diagnostics.iter().map(|diagnostic| diagnostic.code.0.clone()).collect())
}

fn points(mesh: &SemioMeshSnapshot) -> Vec<[f64; 3]> {
    mesh.meshes.iter().flat_map(|mesh| &mesh.primitives).flat_map(|primitive| &primitive.positions).map(|p| [p.x, p.y, p.z]).collect()
}

fn close(a: [f64; 3], b: [f64; 3]) {
    assert!(a.iter().zip(&b).all(|(a, b)| (a - b).abs() < 1e-9), "{a:?} != {b:?}");
}

#[semio_framework_async_macros::async_test]
async fn mesh_places_each_piece_and_returns_the_same_vertices() {
    let expected = fixture()["expected"].clone();
    let (mesh, diagnostics): (SemioMeshSnapshot, _) = run(NATIVE, hub("mesh"), &source()).await;
    assert_eq!(mesh.meshes.len(), 2);
    let all = points(&mesh);
    for (index, vertex) in ["placedTriangle", "placedPoints"].iter().flat_map(|key| expected[*key].as_array().unwrap()).enumerate() {
        close(all[index], floats(vertex));
    }
    assert!(diagnostics.contains(&"puzzle.mesh.geometry-not-embedded".to_string()));
    let (back, _): (Snapshot, _) = run(hub("mesh"), NATIVE, &mesh).await;
    assert_eq!(back.objects.len(), 2);
    let (again, _): (SemioMeshSnapshot, _) = run(NATIVE, hub("mesh"), &back).await;
    assert_eq!(points(&again).len(), all.len());
    for (a, b) in points(&again).into_iter().zip(all) {
        close(a, b);
    }
}

#[semio_framework_async_macros::async_test]
async fn a_derived_piece_is_placed_where_the_solver_puts_it() {
    let mut snapshot = source();
    snapshot.objects[1].anchor = Puzzle3dObjectAnchor::Derived;
    snapshot.attractions[0].attracting = "a:q".into();
    snapshot.objects[0].vortices = vec![Puzzle3dVortex { id: "q".into(), vortex_kind: None, label: None, position: [1.0, 1.0, 0.0], direction: Some([1.0, 0.0, 0.0]), radius: None, hidden: false, locked: false }];
    snapshot.objects[1].vortices[0].id = "p".into();
    let solved = semio_s_artifact_puzzle_3d_inferences::flatten::flatten_snapshot(&snapshot)["b"].plane.origin;
    let (kit, _): (SemioKitSnapshot, _) = run(NATIVE, hub("kit"), &snapshot).await;
    let placed = &kit.designs[0].pieces[1].transform.translation;
    close([placed.x, placed.y, placed.z], solved);
    assert_ne!(solved, snapshot.objects[1].origin);
}

#[semio_framework_async_macros::async_test]
async fn kit_and_graph_return_pieces_and_connections() {
    let source = source();
    let (kit, _): (SemioKitSnapshot, _) = run(NATIVE, hub("kit"), &source).await;
    let (from_kit, _): (Snapshot, _) = run(hub("kit"), NATIVE, &kit).await;
    let (graph, _): (SemioGraphSnapshot, _) = run(NATIVE, hub("graph"), &source).await;
    let (from_graph, _): (Snapshot, _) = run(hub("graph"), NATIVE, &graph).await;
    for back in [&from_kit, &from_graph] {
        assert_eq!(back.objects.len(), 2);
        assert_eq!((back.attractions[0].attracting.as_str(), back.attractions[0].attracted.as_str()), ("a:q", "b:p"));
        for (object, original) in back.objects.iter().zip(&source.objects) {
            close(object.origin, original.origin);
            assert_eq!(object.scale.is_some(), object.id == "a");
        }
    }
    assert_eq!(from_graph.attractions, source.attractions);
    assert_eq!(from_graph.objects[1].vortices[0].position, [1.0, 2.0, 3.0]);
}

#[semio_framework_async_macros::async_test]
async fn table_lists_each_piece() {
    let (table, diagnostics): (SemioTableSnapshot, _) = run(NATIVE, hub("table"), &source()).await;
    assert_eq!(table.rows.len(), 2);
    assert!(diagnostics.contains(&"puzzle.table.connections-dropped".to_string()));
}

#[semio_framework_async_macros::async_test]
async fn a_block_becomes_a_catalog_and_returns_unchanged() {
    let mut block = Block3dSnapshot::default();
    block.object_kind.id = "capsule".into();
    block.object_kind.name = "Capsule".into();
    block.object_kind.label = "Capsule".into();
    block.representations = vec![BlockRepresentation { id: "capsule:rep0".into(), name: "default".into(), mesh_url: Some("/mesh/capsule.glb".into()), tags: vec!["low".into()], lod: None, description: String::new(), attributes: Vec::new() }];
    block.vortices = vec![Block3dVortexTemplate { id: "door".into(), vortex_kind: "d".into(), position: [1.0, 2.0, 3.0], direction: [0.0, 1.0, 0.0], radius: 0.5, label: Some("Door".into()) }];
    set_vortex_kinds(&mut block, &[Block3dVortexKind { id: "d".into(), name: "Door".into(), label: "Door".into(), color: "#f00".into(), default_cable_kind: "c".into() }]);
    let (puzzle, _): (Snapshot, _) = run(BLOCK, NATIVE, &block).await;
    assert!(puzzle.objects.is_empty());
    let (back, diagnostics): (Block3dSnapshot, _) = run(NATIVE, BLOCK, &puzzle).await;
    assert!(diagnostics.is_empty());
    assert_eq!((back.object_kind, back.representations, back.vortices, back.vortex_kind_extra), (block.object_kind, block.representations, block.vortices, block.vortex_kind_extra));
}

#[semio_framework_async_macros::async_test]
async fn block_roundtrip_retains_unused_kinds_and_authored_rule_identifiers() {
    let mut source = Block3dSnapshot::default();
    source.object_kind.id = "kind".into();
    set_vortex_kinds(&mut source, &[Block3dVortexKind { id: "unused".into(), name: "Internal name".into(), label: "Display label".into(), color: "#123456".into(), default_cable_kind: String::new() }]);
    source.compatibility.push(BlockCompatibilityRule { id: "stable-id".into(), source: "unused".into(), target: "other".into(), bidirectional: true });
    let (puzzle, diagnostics): (Snapshot, _) = run(BLOCK, NATIVE, &source).await;
    assert!(diagnostics.is_empty());
    let (back, _): (Block3dSnapshot, _) = run(NATIVE, BLOCK, &puzzle).await;
    let kinds = vortex_kinds_of(&back);
    assert_eq!(kinds.len(), 1);
    assert_eq!(kinds[0].id, "unused");
    assert_eq!(kinds[0].label, "Display label");
    assert_eq!(kinds[0].name, "Internal name");
    assert_eq!(back.compatibility, source.compatibility);
}

#[test]
fn block_export_reserves_authored_ids_before_naming_native_rules() {
    use semio_s_artifact_puzzle_3d_model::Puzzle3dKindCompatibility;
    let mut source = Block3dSnapshot::default();
    source.object_kind.id = "kind".into();
    source.compatibility.push(BlockCompatibilityRule {
        id: "compatibility-0".into(), source: "hinge".into(), target: "door".into(), bidirectional: false,
    });
    let (mut puzzle, _) = from_block(&source);
    puzzle.meta.kind_compatibility.insert(0, Puzzle3dKindCompatibility {
        id: None, source: "door".into(), target: "frame".into(), bidirectional: true, important: false, specificity: Default::default(),
    });
    let (restored, _) = block(&puzzle).unwrap();
    assert_eq!(restored.compatibility[0].id, "compatibility-0-1");
    assert_eq!(restored.compatibility[1], source.compatibility[0]);
}


#[test]
fn block_catalog_metadata_and_first_playable_representation_survive_hub_conversion() {
    let identity = "capsule";
    let mesh = "https://assets.example.test/model.glb";
    let mut source = Block3dSnapshot::default();
    source.object_kind.id = identity.into();
    source.representations = [("notes", None), ("mesh", Some(mesh))].into_iter().map(|(id, url)| BlockRepresentation {
        id: id.into(), name: id.into(), mesh_url: url.map(str::to_string), tags: Vec::new(), lod: None,
        description: String::new(), attributes: Vec::new(),
    }).collect();
    source.object_kind.variant = Some("Slotted façade".into());
    source.representations[1].attributes = vec![BlockAttribute { key: "finish".into(), value: "brushed".into(), definition: Some("finish-kind".into()) }];
    source.attributes = vec![BlockAttribute { key: "role".into(), value: "assembly".into(), definition: None }];
    source.authors = vec![BlockAuthor { id: "editor".into(), name: "Editor".into(), email: Some("editor@example.test".into()) }, BlockAuthor { id: "reviewer".into(), name: "Reviewer".into(), email: None }];
    let (mut puzzle, diagnostics) = from_block(&source);
    assert!(diagnostics.is_empty());
    let (restored, _) = block(&puzzle).unwrap();
    assert_eq!(restored.object_kind.variant, source.object_kind.variant);
    assert_eq!(restored.attributes, source.attributes);
    assert_eq!(restored.authors, source.authors);
    assert_eq!(restored.representations, source.representations);
    puzzle.objects.push(Puzzle3dObject { representation_id: None,
        id: "object".into(), object_kind: Some(identity.into()), label: None, anchor: Puzzle3dObjectAnchor::Fixed,
        origin: [0.0; 3], orientation: None, scale: None, mesh_url: None, vortices: Vec::new(), hidden: false, locked: false,
    });
    assert_eq!(representation_url(&puzzle, &puzzle.objects[0]), mesh);
}
