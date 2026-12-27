
use semio_s_artifact_block_5d_io_write::serializers::artifacts::json::v_rfc8259::any::json_text;
use semio_s_artifact_block_5d_io_write::serializers::artifacts::txt::v_utf_8::any::dsl_text;
use semio_s_artifact_block_5d_io_read::deserializers::artifacts::json::v_rfc8259::any::from_json_text;
use semio_s_artifact_block_5d_io_read::deserializers::artifacts::txt::v_utf_8::any::from_dsl_text;
use semio_s_artifact_block_5d_io_read::deserializers::artifacts::zip::v2_0::any::{ZIP_MAGIC, from_zip_bytes};
use semio_framework::io_schema::IoPayload;

/// 📄️ Every handcrafted `.semio` DSL example asset of this subset — the language-agnostic
/// fixtures the TypeScript mirror's own test reads too.
const EXAMPLES: &[(&str, &str)] = &[
    ("hexagonal-cut-concrete-forest-left", include_str!("../../../📚️examples/🌲️hexagonal-cut-concrete-forest-left/🖼️assets/🌲️hexagonal-cut-concrete-forest/🗣️.dsl.semio")),
    ("nakagin-capsule", include_str!("../../../📚️examples/🏢️nakagin-capsule/🖼️assets/🏢️nakagin-capsule/🗣️.dsl.semio")),
];

#[semio_framework_async_macros::async_test]
async fn txt_round_trips_every_example() {
    for (id, text) in EXAMPLES {
        let snapshot = from_dsl_text(text).unwrap_or_else(|error| panic!("{id}: {error:?}"));
        let printed = dsl_text(&snapshot);
        assert_eq!(printed.trim_end_matches('\n'), text.trim_end_matches('\n'), "{id}: txt export must reproduce the example asset");
        assert_eq!(from_dsl_text(&printed).unwrap(), snapshot, "{id}: txt is not a fixed point");
    }
}

#[semio_framework_async_macros::async_test]
async fn json_round_trips_every_example() {
    for (id, text) in EXAMPLES {
        let snapshot = from_dsl_text(text).unwrap_or_else(|error| panic!("{id}: {error:?}"));
        let json = json_text(&snapshot);
        assert_eq!(from_json_text(&json).unwrap_or_else(|error| panic!("{id}: {error:?}")), snapshot, "{id}: json is not a lossless round trip");
    }
}

#[semio_framework_async_macros::async_test]
async fn zip_round_trips_every_example_as_a_real_archive() {
    for (id, text) in EXAMPLES {
        let snapshot = from_dsl_text(text).unwrap_or_else(|error| panic!("{id}: {error:?}"));
        let IoPayload::Binary(bytes) = hop(NATIVE, "s.stdio.zip@2.0/*", IoPayload::Binary(pack::snapshot::ArtifactPack::encode_pack(&snapshot))).await.unwrap().value else {
            panic!("{id}: zip export must be a binary payload");
        };
        assert!(bytes.starts_with(ZIP_MAGIC), "{id}: zip export must be a real zip 2.0 container");
        assert_eq!(from_zip_bytes(&bytes).unwrap_or_else(|error| panic!("{id}: {error:?}")), snapshot, "{id}: zip is not a lossless round trip");
    }
}

/// 🧫️ The exact json bytes the TypeScript mirror (`🚪️io/🧪️tests/🟦️.ts`) writes for the same
/// example assets — a disagreement fails HERE as well as in `bun test`, so neither
/// implementation can drift silently.
const JSON_PARITY_FIXTURES: &[(&str, &str)] = &[("hexagonal-cut-concrete-forest-left", include_str!("../🧫️fixtures/⬅️hexagonal-cut-concrete-forest-left.json")), ("nakagin-capsule", include_str!("../🧫️fixtures/🏢️nakagin-capsule.json"))];

#[semio_framework_async_macros::async_test]
async fn json_matches_the_typescript_parity_fixture() {
    for ((id, text), (fixture_id, fixture)) in EXAMPLES.iter().zip(JSON_PARITY_FIXTURES) {
        assert_eq!(id, fixture_id, "EXAMPLES and JSON_PARITY_FIXTURES must list the same assets in the same order");
        let snapshot = from_dsl_text(text).unwrap_or_else(|error| panic!("{id}: {error:?}"));
        assert_eq!(json_text(&snapshot).as_str(), *fixture, "{id}: the Rust json must match the TypeScript parity fixture byte for byte");
    }
}

#[semio_framework_async_macros::async_test]
async fn io_declaration_registers_both_directions_of_all_three_formats() {
    let declaration = crate::io();
    let entries: Vec<_> = declaration.entries.iter().filter(|entry| entry.from.artifact_kind != "s.stdio.semio" && entry.into.artifact_kind != "s.stdio.semio" && !["s.stdio.gltf", "s.stdio.obj", "s.stdio.stl", "s.stdio.ply"].contains(&entry.from.artifact_kind)).collect();
    assert_eq!(entries.len(), 6, "three document formats x two directions");
    let own = "s.block.block5d";
    let mut foreign: Vec<&str> = Vec::new();
    for entry in entries {
        assert!(entry.from.artifact_kind == own || entry.into.artifact_kind == own, "every entry must touch this subset's own dialect");
        foreign.push(if entry.from.artifact_kind == own { entry.into.artifact_kind } else { entry.from.artifact_kind });
    }
    foreign.sort_unstable();
    foreign.dedup();
    assert_eq!(foreign, vec!["framework.io.text", "s.stdio.json", "s.stdio.zip"]);
}

//#region 🔖️Hubs
use semio_s_artifact_block_5d_model::Block5dSnapshot;
use semio_s_artifact_stdio_semio_graph::schema::snapshot::SemioGraphSnapshot;
use semio_s_artifact_stdio_semio_kit::schema::snapshot::SemioKitSnapshot;
use semio_s_artifact_stdio_semio_table::schema::snapshot::SemioTableSnapshot;
use semio_s_artifact_stdio_semio_drawing::schema::snapshot::{DrawNode, PathSegment, SemioDrawingSnapshot};
use semio_s_artifact_stdio_semio_base::schema::geometry::SemioPoint3;
use semio_s_artifact_stdio_semio_mesh::schema::snapshot::{SemioMesh, SemioMeshSnapshot, SemioPrimitive, SemioTopology};
use semio_framework::io_schema::{IoFidelity, IoOutcome, IoRoute};
use semio_framework_artifact_reference::io::text::artifact_reference::DialectCoordinateText as _;
use semio_os_kernel::io::io_mechanism::{io_entries, io_register};

const NATIVE: &str = "s.block.block5d@1/*";
const HUBS: &str = include_str!("../🧫️fixtures/🌉️hubs.json");

/// 🚏️ Runs one registered hop with the original snapshot authorities.
async fn hop(from: &str, into: &str, payload: IoPayload) -> Result<IoOutcome<IoPayload>, semio_framework::io_schema::IoError> {
    io_register(super::io().entries).expect("static block io entries register without conflict");
    let entry = io_entries().into_iter().find(|entry| entry.from.to_coordinate() == from && entry.into.to_coordinate() == into).unwrap_or_else(|| panic!("no edge {from} -> {into}"));
    let mut progress = |_| true;
    semio_framework_test_original_snapshot_owners::io_run(&IoRoute { fidelity: entry.fidelity, hops: vec![entry] }, payload, semio_os_kernel::sqlite_snapshot::SqliteDatabaseLimits::default(), &mut progress).await
}

fn hub(subset: &str) -> String {
    format!("s.stdio.semio@v1/{subset}")
}

/// 📤️ Exports a native snapshot, demanding that the losses are named.
async fn export<S: pack::snapshot::ArtifactPack>(snapshot: &Block5dSnapshot, subset: &str) -> S {
    let outcome = hop(NATIVE, &hub(subset), IoPayload::Binary(pack::snapshot::ArtifactPack::encode_pack(snapshot))).await.unwrap_or_else(|error| panic!("{subset}: {error:?}"));
    assert!(!outcome.diagnostics.is_empty(), "{subset}: a lossy hop names what it dropped");
    let IoPayload::Binary(bytes) = outcome.value else { panic!("{subset}: hub payloads are packs") };
    S::decode_pack(&bytes).expect("hub pack")
}

/// 📥️ Imports a hub snapshot into the native snapshot.
async fn import<S: pack::snapshot::ArtifactPack>(hub_snapshot: &S, subset: &str) -> Block5dSnapshot {
    let outcome = hop(&hub(subset), NATIVE, IoPayload::Binary(hub_snapshot.encode_pack())).await.unwrap_or_else(|error| panic!("{subset}: {error:?}"));
    assert!(!outcome.diagnostics.is_empty(), "{subset}: a lossy hop names what it missed");
    let IoPayload::Binary(bytes) = outcome.value else { panic!("{subset}: native payloads are packs") };
    <Block5dSnapshot as pack::snapshot::ArtifactPack>::decode_pack(&bytes).expect("native pack")
}

#[semio_framework_async_macros::async_test]
async fn every_declared_hub_edge_is_lossy() {
    let declared: Vec<_> = super::io().entries.iter().filter(|entry| entry.from.artifact_kind == "s.stdio.semio" || entry.into.artifact_kind == "s.stdio.semio").collect();
    assert_eq!(declared.len(), 8);
    assert!(declared.iter().all(|entry| entry.fidelity == IoFidelity::Lossy));
}

#[semio_framework_async_macros::async_test]
async fn table_graph_and_kit_carry_the_kind() {
    let fixture: serde_json::Value = serde_json::from_str(HUBS).unwrap();
    let expected = &fixture["expected"];
    let native = native(&fixture);
    let table: SemioTableSnapshot = export(&native, "table").await;
    assert_eq!(table.columns.iter().map(|column| column.name.as_str()).collect::<Vec<_>>(), strings(&expected["columns"]));
    assert_eq!(table.rows.len(), 2);
    assert!(table.rows.iter().all(|row| row.cells.len() == table.columns.len()));
    let graph: SemioGraphSnapshot = export(&native, "graph").await;
    assert_eq!(graph.nodes.iter().map(|node| node.id.value.as_str()).collect::<Vec<_>>(), strings(&expected["graphNodes"]));
    assert_eq!(graph.nodes[0].ports.len(), 2);
    assert_eq!(graph.edges.iter().map(|edge| vec![edge.id.value.as_str(), edge.source.value.as_str(), edge.target.value.as_str()]).collect::<Vec<_>>(), expected["graphEdges"].as_array().unwrap().iter().map(strings).collect::<Vec<_>>());
    let kit: SemioKitSnapshot = export(&native, "kit").await;
    let types: Vec<_> = kit.types.iter().map(|kind| vec![kind.id.as_str(), kind.name.as_str(), kind.category.as_str()]).collect();
    assert_eq!(types, expected["kitTypes"].as_array().unwrap().iter().map(strings).collect::<Vec<_>>());
    let again: SemioKitSnapshot = export(&import(&kit, "kit").await, "kit").await;
    assert_eq!(again.types, kit.types, "what a kit holds survives the round trip");
}

fn strings(value: &serde_json::Value) -> Vec<&str> {
    value.as_array().unwrap().iter().map(|item| item.as_str().unwrap()).collect()
}

fn close(actual: f64, expected: f64) {
    assert!((actual - expected).abs() < 1e-9, "{actual} != {expected}");
}

/// 🎯️ Centre of a mark's circle in canvas coordinates.
fn mark_center(drawing: &SemioDrawingSnapshot, name: &str) -> (f64, f64) {
    for layer in &drawing.layers {
        let DrawNode::Group { transform, children } = &layer.root else { continue };
        for child in children {
            let DrawNode::Path { segments, style: Some(style) } = child else { continue };
            if style != name {
                continue;
            }
            let (PathSegment::MoveTo { to: start }, PathSegment::ArcTo { to: opposite, .. }) = (&segments[0], &segments[1]) else { panic!("{name} is no circle") };
            return (transform.translation.x + (start.x + opposite.x) / 2.0, transform.translation.y + (start.y + opposite.y) / 2.0);
        }
    }
    panic!("no mark {name}")
}

fn triangle(fixture: &serde_json::Value) -> SemioMeshSnapshot {
    let number = |value: &serde_json::Value| value.as_f64().unwrap();
    let positions = fixture["triangle"]["positions"].as_array().unwrap().iter().map(|p| SemioPoint3 { x: number(&p[0]), y: number(&p[1]), z: number(&p[2]) }).collect();
    let indices = fixture["triangle"]["indices"].as_array().unwrap().iter().map(|index| index.as_u64().unwrap() as u32).collect();
    let primitive = SemioPrimitive { id: "p".into(), topology: SemioTopology::Triangles, positions, normals: Vec::new(), uvs: Vec::new(), colors: Vec::new(), indices, material_id: None };
    SemioMeshSnapshot { meshes: vec![SemioMesh { id: fixture["triangle"]["id"].as_str().unwrap().into(), primitives: vec![primitive] }], ..SemioMeshSnapshot::default() }
}

fn coordinates(points: &[SemioPoint3]) -> serde_json::Value {
    serde_json::json!(points.iter().map(|point| [point.x, point.y, point.z]).collect::<Vec<_>>())
}

fn floats(value: &serde_json::Value) -> Vec<Vec<f64>> {
    value.as_array().unwrap().iter().map(|row| row.as_array().unwrap().iter().map(|item| item.as_f64().unwrap()).collect()).collect()
}

/// 🧊️ The embedded representation read with serde_json as a second glTF reader.
fn assert_embedded_triangle(url: &str) {
    let body = url.strip_prefix("data:model/gltf+json;base64,").expect("embedded glTF");
    let gltf: serde_json::Value = serde_json::from_slice(&semio_framework_io_base64::base64_standard_decode(body).unwrap()).unwrap();
    let position = &gltf["accessors"][gltf["meshes"][0]["primitives"][0]["attributes"]["POSITION"].as_u64().unwrap() as usize];
    assert_eq!(position["count"], 3);
    assert_eq!(floats(&serde_json::json!([position["min"], position["max"]])), vec![vec![0.0, 0.0, 0.0], vec![2.0, 1.0, 0.5]]);
}

fn native(fixture: &serde_json::Value) -> Block5dSnapshot {
    from_json_text(&fixture["snapshot"].to_string()).expect("fixture snapshot")
}

#[semio_framework_async_macros::async_test]
async fn mesh_round_trips_an_asymmetric_triangle_and_places_the_grips() {
    let fixture: serde_json::Value = serde_json::from_str(HUBS).unwrap();
    let mesh = triangle(&fixture);
    let imported = import(&mesh, "mesh").await;
    assert_eq!(imported.representations.len(), 1);
    assert_embedded_triangle(imported.representations[0].mesh_url.as_deref().unwrap());
    let again: SemioMeshSnapshot = export(&imported, "mesh").await;
    assert_eq!(again.meshes.len(), 1);
    assert_eq!(again.meshes[0].primitives[0].positions, mesh.meshes[0].primitives[0].positions);
    assert_eq!(again.meshes[0].primitives[0].indices, mesh.meshes[0].primitives[0].indices);
    let mut source = native(&fixture);
    source.representations = imported.representations;
    let both: SemioMeshSnapshot = export(&source, "mesh").await;
    assert_eq!(both.meshes.len(), 2);
    let points = &both.meshes[1].primitives[0];
    assert_eq!(points.topology, SemioTopology::Points);
    assert_eq!(floats(&coordinates(&points.positions)), floats(&fixture["expected"]["points"]));
    assert_eq!(floats(&coordinates(&points.normals)), floats(&fixture["expected"]["normals"]));
}

#[semio_framework_async_macros::async_test]
async fn drawing_keeps_the_board_projection_and_names_the_missing_world_placement() {
    let fixture: serde_json::Value = serde_json::from_str(HUBS).unwrap();
    let source = native(&fixture);
    let drawing: SemioDrawingSnapshot = export(&source, "drawing").await;
    close(drawing.canvas.width, fixture["expected"]["canvas"][0].as_f64().unwrap());
    close(drawing.canvas.height, fixture["expected"]["canvas"][1].as_f64().unwrap());
    let (x, y) = mark_center(&drawing, "block.port|window|south");
    close(x, 2.1);
    close(y, 3.0);
    let back = import(&drawing, "drawing").await;
    assert_eq!(back.part_2d.shape.as_deref(), Some("circle"));
    close(back.part_2d.radius.unwrap(), 2.0);
    for (actual, expected) in back.grips.iter().zip(&source.grips) {
        assert_eq!((&actual.id, &actual.grip_kind, actual.position), (&expected.id, &expected.grip_kind, [0.0; 3]));
        close(actual.angle, expected.angle);
        close(actual.radius_2d, expected.radius_2d);
    }
}
//#endregion 🔖️Hubs

#[semio_framework_async_macros::async_test]
async fn mesh_formats_are_advertised_and_have_direct_import_routes() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../../../../../../🧪️tests/🧫️fixtures/🕸️mesh-import/🔣️.json")).unwrap();
    let expected: Vec<&str> = fixture["kinds"].as_array().unwrap().iter().map(|value| value.as_str().unwrap()).collect();
    let kind = semio_s_artifact_block_5d_model::artifact_kind();
    assert_eq!(kind.import_stdio_kinds.iter().map(String::as_str).collect::<Vec<_>>(), expected);
    for value in fixture["dialects"].as_array().unwrap() {
        let source = value.as_str().unwrap();
        assert!(super::io().entries.iter().any(|entry| entry.from.to_coordinate() == source && entry.into.to_coordinate() == NATIVE), "missing {source}");
    }
}
