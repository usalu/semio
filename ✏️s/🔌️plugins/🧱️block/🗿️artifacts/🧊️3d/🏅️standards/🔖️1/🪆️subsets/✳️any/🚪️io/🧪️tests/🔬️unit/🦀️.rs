
use semio_s_artifact_block_3d_io_write::serializers::artifacts::json::v_rfc8259::any::json_text;
use semio_s_artifact_block_3d_io_write::serializers::artifacts::txt::v_utf_8::any::dsl_text;
use semio_s_artifact_block_3d_io_read::deserializers::artifacts::json::v_rfc8259::any::from_json_text;
use semio_s_artifact_block_3d_io_read::deserializers::artifacts::txt::v_utf_8::any::from_dsl_text;
use semio_s_artifact_block_3d_io_read::deserializers::artifacts::zip::v2_0::any::{ZIP_MAGIC, from_zip_bytes};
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

#[semio_framework_async_macros::async_test]
async fn block3d_zip_and_text_report_partial_native_document_reads() {
    use semio_framework_value::{RetainedCloneGrant, ValueRefusalKind};
    use semio_framework_value_native_owned::native_decoding::{NativeDecodeControl, NativeDecodeProgress};
    use semio_os_kernel::io::io_mechanism::{Deserializer, IoRunControl};
    use semio_s_artifact_block_3d_io_read::deserializers::artifacts::{
        json::v_rfc8259::any::JsonIntoBlock3d, txt::v_utf_8::any::TxtIntoBlock3d, zip::v2_0::any::ZipIntoBlock3d,
    };
    use semio_s_artifact_block_3d_io_write::serializers::artifacts::zip::v2_0::any::{ZIP_DSL_ENTRY, ZIP_JSON_ENTRY};
    use semio_s_artifact_stdio_zip::{schema::snapshot::ZipEntry, ZipSnapshot};
    use semio_s_artifact_stdio_zip::standards::v2_0::subsets::base::io::encode_zip;
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🗜️document-zip.json")).unwrap();
    let law = &fixture["nativeReading"];
    let mut snapshot = from_dsl_text(EXAMPLES[0].1).unwrap();
    snapshot.meta.description = "😀".repeat(law["utf8Repeat"].as_u64().unwrap() as usize);
    let json = json_text(&snapshot);
    let dsl = dsl_text(&snapshot);
    let dsl_body = dsl.split_once('\n').unwrap().1.len();
    let archive = |name: &str, body: &str| IoPayload::Binary(encode_zip(&ZipSnapshot {
        entries: vec![ZipEntry { name: name.into(), data: body.as_bytes().to_vec(), ..Default::default() }],
        ..Default::default()
    }).unwrap());
    let limit = law["stopAtBytes"].as_u64().unwrap() as usize;
    for (payload, expected_bytes) in [
        (IoPayload::Text(json.clone()), json.len()),
        (archive(ZIP_JSON_ENTRY, &json), json.len()),
        (IoPayload::Text(dsl.clone()), dsl_body),
        (archive(ZIP_DSL_ENTRY, &dsl), dsl_body),
    ] {
        async fn run(payload: &IoPayload, observe: &mut dyn FnMut(NativeDecodeProgress) -> bool)
            -> semio_framework::io_schema::IoResult<Block3dSnapshot> {
            let mut native = NativeDecodeControl::new(32 * 1024 * 1024, observe);
            let mut control = IoRunControl::decoding(&mut native, RetainedCloneGrant::default());
            match payload {
                IoPayload::Text(text) if text.starts_with("semio ") => TxtIntoBlock3d::deserialize(payload, &mut control).await,
                IoPayload::Text(_) => JsonIntoBlock3d::deserialize(payload, &mut control).await,
                IoPayload::Binary(_) => ZipIntoBlock3d::deserialize(payload, &mut control).await,
            }
        }
        let mut partial = 0;
        let failure = run(&payload, &mut |progress| {
            if progress.total != expected_bytes || progress.completed < limit { return true; }
            partial = progress.completed;
            false
        }).await.unwrap_err();
        assert_eq!(failure.cause.kind(), ValueRefusalKind::Canceled);
        assert!(partial >= limit && partial < expected_bytes, "stopped at {partial}");
        let completed = run(&payload, &mut |_| true).await.unwrap();
        assert!(completed.value.same_document(&snapshot));
    }
}

#[test]
fn block3d_zip_document_parser_rejects_ambiguous_or_excessive_json() {
    use semio_s_artifact_block_3d_io_write::serializers::artifacts::zip::v2_0::any::ZIP_JSON_ENTRY;
    use semio_s_artifact_stdio_zip::{schema::snapshot::ZipEntry, ZipSnapshot};
    use semio_s_artifact_stdio_zip::standards::v2_0::subsets::base::io::encode_zip;
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🗜️document-zip.json")).unwrap();
    let snapshot = from_dsl_text(EXAMPLES[0].1).unwrap();
    let wrong = dsl_text(&snapshot).replacen("semio block.block3d.dsl v1", "semio block.block2d.dsl v1", 1);
    assert!(from_dsl_text(&wrong).is_err());
    let wrong_archive = encode_zip(&ZipSnapshot {
        entries: vec![ZipEntry { name: "snapshot.block3d.semio".into(), data: wrong.into_bytes(), ..Default::default() }],
        ..Default::default()
    }).unwrap();
    assert!(from_zip_bytes(&wrong_archive).is_err());
    let json = json_text(&snapshot);
    let members = json.trim_start().strip_prefix('{').unwrap();
    for law in fixture["jsonDocumentCases"].as_array().unwrap() {
        let depth = law["extraDepth"].as_u64().unwrap() as usize;
        let deep = if depth == 0 { String::new() } else {
            format!("\"unknown\":{}null{},", "[".repeat(depth), "]".repeat(depth))
        };
        let text = format!("{{{}{deep}{members}{}", law["prefix"].as_str().unwrap(), law["suffix"].as_str().unwrap());
        let archive = encode_zip(&ZipSnapshot {
            entries: vec![ZipEntry { name: ZIP_JSON_ENTRY.into(), data: text.as_bytes().to_vec(), ..Default::default() }],
            ..Default::default()
        }).unwrap();
        let restored = from_json_text(&text);
        let accepted = law["accepted"].as_bool().unwrap();
        assert_eq!(restored.is_ok(), accepted, "{}", law["id"]);
        assert_eq!(from_zip_bytes(&archive).is_ok(), accepted, "ZIP {}", law["id"]);
        if let Ok(restored) = restored { assert_eq!(restored, snapshot); }
    }
}

#[test]
fn block3d_zip_snapshot_identity_uses_authored_binary64_words() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🗜️document-zip.json")).unwrap();
    let snapshot = from_dsl_text(EXAMPLES[0].1).unwrap();
    for law in fixture["exactSnapshotCases"].as_array().unwrap() {
        let word = |key: &str| f64::from_bits(u64::from_str_radix(law[key].as_str().unwrap(), 16).unwrap());
        let expected = law["equal"].as_bool().unwrap();
        let mut left = snapshot.clone();
        let mut right = snapshot.clone();
        for axis in 0..7 {
            let camera_scalar = |candidate: &mut Block3dSnapshot, value| match axis {
                0..=2 => candidate.camera3d.position[axis] = value,
                3..=5 => candidate.camera3d.target[axis - 3] = value,
                _ => candidate.camera3d.zoom = value,
            };
            camera_scalar(&mut left, word("word"));
            camera_scalar(&mut right, word("other"));
            assert_eq!(left.same_document(&right), expected, "{} camera field {axis}", law["id"]);
            camera_scalar(&mut left, 1.0);
            camera_scalar(&mut right, 1.0);
        }
        for axis in 0..7 {
            let vortex_scalar = |candidate: &mut Block3dSnapshot, value| {
                let vortex = candidate.vortices.first_mut().expect("authored example has a vortex");
                match axis {
                    0..=2 => vortex.position[axis] = value,
                    3..=5 => vortex.direction[axis - 3] = value,
                    _ => vortex.radius = value,
                }
            };
            vortex_scalar(&mut left, word("word"));
            vortex_scalar(&mut right, word("other"));
            assert_eq!(left.same_document(&right), expected, "{} vortex field {axis}", law["id"]);
            vortex_scalar(&mut left, 1.0);
            vortex_scalar(&mut right, 1.0);
        }
    }
}

#[test]
fn block3d_zip_requires_matching_and_bounded_document_members() {
    use semio_s_artifact_block_3d_io_write::serializers::artifacts::zip::v2_0::any::{ZIP_DSL_ENTRY, ZIP_JSON_ENTRY};
    use semio_s_artifact_stdio_zip::{schema::snapshot::ZipEntry, ZipSnapshot};
    use semio_s_artifact_stdio_zip::standards::v2_0::subsets::base::io::{decode_zip_bounded, decode_zip_checked, encode_zip};
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🗜️document-zip.json")).unwrap();
    assert_eq!(fixture["entryNames"]["semio"], ZIP_DSL_ENTRY);
    assert_eq!(fixture["entryNames"]["json"], ZIP_JSON_ENTRY);
    let mut snapshot = from_dsl_text(EXAMPLES[0].1).unwrap();
    snapshot.camera3d.position[0] = 0.0;
    let mut changed = snapshot.clone();
    changed.object_kind.label.push('!');
    let mut signed = snapshot.clone();
    signed.camera3d.position[0] = -0.0;
    for law in fixture["archiveCases"].as_array().unwrap() {
        let entries = law["members"].as_array().unwrap().iter().map(|member| {
            let (name, data) = match member.as_str().unwrap() {
                "semio" => (ZIP_DSL_ENTRY, dsl_text(&snapshot)),
                "json" => (ZIP_JSON_ENTRY, json_text(&snapshot)),
                "changed-json" => (ZIP_JSON_ENTRY, json_text(&changed)),
                "negative-zero-json" => (ZIP_JSON_ENTRY, json_text(&signed)),
                "other" => ("README.txt", "Block".into()),
                key => panic!("unknown member {key}"),
            };
            ZipEntry { name: name.into(), data: data.into_bytes(), ..Default::default() }
        }).collect();
        let data = encode_zip(&ZipSnapshot { entries, ..Default::default() });
        if law["id"] == "duplicate-document" {
            assert!(data.is_err());
            continue;
        }
        let data = data.unwrap();
        let restored = from_zip_bytes(&data);
        assert_eq!(restored.is_ok(), law["accepted"].as_bool().unwrap(), "{}", law["id"]);
        if let Ok(restored) = restored {
            assert_eq!(restored, snapshot);
        }
    }

    let law = &fixture["expandedBudget"];
    let entries = law["members"].as_array().unwrap().iter().map(|entry| ZipEntry {
        name: entry[0].as_str().unwrap().into(), data: entry[1].as_str().unwrap().as_bytes().to_vec(), ..Default::default()
    }).collect();
    let data = encode_zip(&ZipSnapshot { entries, ..Default::default() }).unwrap();
    let count = law["entryCount"].as_u64().unwrap() as usize;
    let bytes = law["expandedBytes"].as_u64().unwrap() as usize;
    assert!(decode_zip_bounded(&data, count, bytes).is_ok());
    assert!(decode_zip_bounded(&data, count - 1, bytes).is_err());
    assert!(decode_zip_bounded(&data, count, bytes - 1).is_err());
    let mut observed = Vec::new();
    let result = decode_zip_checked(&data, count, bytes, &mut |progress| {
        observed.push(progress);
        progress.completed_entries == 0
    });
    assert!(result.is_err());
    let last = observed.last().unwrap();
    assert_eq!(last.completed_entries, 1);
    assert_eq!(last.total_entries, count);
    assert!(last.expanded_bytes > 0 && last.expanded_bytes < bytes);
    assert!(observed.windows(2).all(|window| window[0].expanded_bytes <= window[1].expanded_bytes));

    use semio_s_artifact_stdio_zip::standards::v2_0::subsets::base::io::expand_zip_selected;
    let selected = law["selected"].as_str().unwrap();
    let staged = expand_zip_selected(&data, count, bytes, &|name| name == selected, &mut |_| true).unwrap();
    assert_eq!(staged.entries.len(), 1);
    assert_eq!(staged.entries[0].name, selected);
    let mut expanded = 0;
    let stopped = expand_zip_selected(&data, count, bytes, &|name| name == selected, &mut |progress| {
        expanded = progress.expanded_bytes;
        expanded == 0
    });
    assert!(stopped.is_err());
    assert!(expanded > 0 && expanded < bytes);
}

#[semio_framework_async_macros::async_test]
async fn io_declaration_registers_both_directions_of_all_three_formats() {
    let declaration = crate::io();
    let entries: Vec<_> = declaration.entries.iter().filter(|entry| entry.from.artifact_kind != "s.stdio.semio" && entry.into.artifact_kind != "s.stdio.semio" && !["s.stdio.gltf", "s.stdio.obj", "s.stdio.stl", "s.stdio.ply"].contains(&entry.from.artifact_kind)).collect();
    assert_eq!(entries.len(), 6, "three document formats x two directions");
    let own = "s.block.block3d";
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
use semio_s_artifact_block_3d_model::{set_vortex_kinds, Block3dSnapshot, Block3dVortexKind, Block3dVortexTemplate};
use semio_s_plugin_block::{BlockCompatibilityRule, BlockRepresentation};
use semio_s_artifact_stdio_semio_graph::schema::snapshot::SemioGraphSnapshot;
use semio_s_artifact_stdio_semio_kit::schema::snapshot::SemioKitSnapshot;
use semio_s_artifact_stdio_semio_table::schema::snapshot::SemioTableSnapshot;
use semio_s_artifact_stdio_semio_base::schema::geometry::SemioPoint3;
use semio_s_artifact_stdio_semio_mesh::schema::snapshot::{SemioMesh, SemioMeshSnapshot, SemioPrimitive, SemioTopology};
use semio_framework::io_schema::{IoFidelity, IoOutcome, IoRoute};
use semio_framework_artifact_reference::io::text::artifact_reference::DialectCoordinateText as _;
use semio_os_kernel::io::io_mechanism::{io_entries, io_register};

const NATIVE: &str = "s.block.block3d@1/*";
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
async fn export<S: pack::snapshot::ArtifactPack>(snapshot: &Block3dSnapshot, subset: &str) -> S {
    let outcome = hop(NATIVE, &hub(subset), IoPayload::Binary(pack::snapshot::ArtifactPack::encode_pack(snapshot))).await.unwrap_or_else(|error| panic!("{subset}: {error:?}"));
    assert!(!outcome.diagnostics.is_empty(), "{subset}: a lossy hop names what it dropped");
    let IoPayload::Binary(bytes) = outcome.value else { panic!("{subset}: hub payloads are packs") };
    S::decode_pack(&bytes).expect("hub pack")
}

/// 📥️ Imports a hub snapshot into the native snapshot.
async fn import<S: pack::snapshot::ArtifactPack>(hub_snapshot: &S, subset: &str) -> Block3dSnapshot {
    let outcome = hop(&hub(subset), NATIVE, IoPayload::Binary(hub_snapshot.encode_pack())).await.unwrap_or_else(|error| panic!("{subset}: {error:?}"));
    assert!(!outcome.diagnostics.is_empty(), "{subset}: a lossy hop names what it missed");
    let IoPayload::Binary(bytes) = outcome.value else { panic!("{subset}: native payloads are packs") };
    <Block3dSnapshot as pack::snapshot::ArtifactPack>::decode_pack(&bytes).expect("native pack")
}

#[semio_framework_async_macros::async_test]
async fn every_declared_hub_edge_is_lossy() {
    let declared: Vec<_> = super::io().entries.iter().filter(|entry| entry.from.artifact_kind == "s.stdio.semio" || entry.into.artifact_kind == "s.stdio.semio").collect();
    assert_eq!(declared.len(), 6);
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

fn native(fixture: &serde_json::Value) -> Block3dSnapshot {
    let text = |value: &serde_json::Value| value.as_str().unwrap().to_string();
    let vector = |value: &serde_json::Value| [value[0].as_f64().unwrap(), value[1].as_f64().unwrap(), value[2].as_f64().unwrap()];
    let kind = &fixture["objectKind"];
    let mut snapshot = Block3dSnapshot::default();
    snapshot.object_kind.id = text(&kind["id"]);
    snapshot.object_kind.name = text(&kind["name"]);
    snapshot.object_kind.label = text(&kind["label"]);
    snapshot.representations = vec![BlockRepresentation { id: "external".into(), name: "external".into(), mesh_url: Some(text(&fixture["externalMeshUrl"])), tags: Vec::new(), lod: None, description: String::new(), attributes: Vec::new() }];
    snapshot.vortices = fixture["vortices"].as_array().unwrap().iter().map(|row| Block3dVortexTemplate { id: text(&row["id"]), vortex_kind: text(&row["kind"]), position: vector(&row["position"]), direction: vector(&row["direction"]), radius: row["radius"].as_f64().unwrap(), label: None }).collect();
    snapshot.compatibility = fixture["compatibility"].as_array().unwrap().iter().map(|row| BlockCompatibilityRule { id: text(&row["id"]), source: text(&row["source"]), target: text(&row["target"]), bidirectional: row["bidirectional"].as_bool().unwrap() }).collect();
    let kinds: Vec<Block3dVortexKind> = fixture["vortexKinds"].as_array().unwrap().iter().map(|row| Block3dVortexKind { id: text(&row["id"]), name: text(&row["name"]), label: text(&row["label"]), color: text(&row["color"]), default_cable_kind: text(&row["linkKind"]) }).collect();
    set_vortex_kinds(&mut snapshot, &kinds);
    snapshot
}

#[semio_framework_async_macros::async_test]
async fn mesh_places_the_vortices_and_names_the_external_mesh() {
    let fixture: serde_json::Value = serde_json::from_str(HUBS).unwrap();
    let source = native(&fixture);
    let outcome = hop(NATIVE, &hub("mesh"), IoPayload::Binary(pack::snapshot::ArtifactPack::encode_pack(&source))).await.expect("mesh export");
    assert!(outcome.diagnostics.iter().any(|diagnostic| diagnostic.message.contains("does not embed")));
    let mesh: SemioMeshSnapshot = export(&source, "mesh").await;
    assert_eq!(mesh.meshes.len(), 1);
    assert_eq!(floats(&coordinates(&mesh.meshes[0].primitives[0].positions)), floats(&fixture["expected"]["points"]));
    assert_eq!(floats(&coordinates(&mesh.meshes[0].primitives[0].normals)), floats(&fixture["expected"]["normals"]));
}

#[semio_framework_async_macros::async_test]
async fn mesh_round_trips_an_asymmetric_triangle() {
    let fixture: serde_json::Value = serde_json::from_str(HUBS).unwrap();
    let mesh = triangle(&fixture);
    let imported = import(&mesh, "mesh").await;
    assert_eq!(imported.object_kind.id, "wedge");
    assert!(imported.vortices.is_empty(), "a mesh names no vortex and none is invented");
    assert_embedded_triangle(imported.representations[0].mesh_url.as_deref().unwrap());
    let again: SemioMeshSnapshot = export(&imported, "mesh").await;
    assert_eq!(again.meshes[0].primitives[0].positions, mesh.meshes[0].primitives[0].positions);
    assert_eq!(again.meshes[0].primitives[0].indices, mesh.meshes[0].primitives[0].indices);
}

#[semio_framework_async_macros::async_test]
async fn a_kind_without_mesh_content_is_refused_by_the_mesh_hop() {
    let empty = IoPayload::Binary(pack::snapshot::ArtifactPack::encode_pack(&Block3dSnapshot::default()));
    assert!(hop(NATIVE, &hub("mesh"), empty).await.is_err());
}
//#endregion 🔖️Hubs

#[semio_framework_async_macros::async_test]
async fn mesh_formats_are_advertised_and_have_direct_import_routes() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../../../../../../🧪️tests/🧫️fixtures/🕸️mesh-import/🔣️.json")).unwrap();
    let expected: Vec<&str> = fixture["kinds"].as_array().unwrap().iter().map(|value| value.as_str().unwrap()).collect();
    let kind = semio_s_artifact_block_3d_model::artifact_kind();
    assert_eq!(kind.import_stdio_kinds.iter().map(String::as_str).collect::<Vec<_>>(), expected);
    for value in fixture["dialects"].as_array().unwrap() {
        let source = value.as_str().unwrap();
        assert!(super::io().entries.iter().any(|entry| entry.from.to_coordinate() == source && entry.into.to_coordinate() == NATIVE), "missing {source}");
    }
}
