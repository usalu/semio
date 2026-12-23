//! 🧪️ Neutral mesh handle counts compare the paid parser with Rust's integer parser.
use super::*;
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::default_remodeling_scene;
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::ByteBuffer;
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::{mesh_leaf_scalar, mesh_leaf_units, remodeling_mesh_content_handle, resolve_bounded_remodeling_mesh, MeshPacking, RemodelingDurableArtifact};

#[test]
fn original_handle_count_is_incremental_and_matches_the_reference_parser() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🧫️counts/🔣️.json")).unwrap();
    for case in fixture["cases"].as_array().unwrap() {
        let text = case["text"].as_str().unwrap();
        let reference = text.parse::<u64>();
        assert_eq!(reference.is_err(), case["refused"] == true, "{text}");
        let mut scene = default_remodeling_scene();
        let handle = &mut scene.results.mesh.mesh;
        handle.target.artifact_id = format!("remodeling-mesh-content:{text}");
        let mut parser = HandleCountCursor::new();
        let mut actual = None;
        let mut refused = false;
        for _ in 0..=handle.target.artifact_id.len() {
            for (items, copy, depth, fuel) in [(0, 64, 1, 1), (1, 0, 1, 1), (1, 64, 0, 1), (1, 64, 1, 0)] {
                let denied = parser.advance(handle, items, copy, depth, fuel).unwrap();
                assert_eq!((denied.complete, denied.copied_bytes, denied.work), (false, 0, 0));
            }
            match parser.advance(handle, 1, 64, 1, 1) {
                Ok(turn) => { assert_eq!(turn.work, 1); assert!(turn.copied_bytes <= 64); if turn.complete { actual = turn.value; break; } }
                Err(error) => { assert_eq!(error.work, 1); refused = true; break; }
            }
        }
        assert_eq!(refused, reference.is_err(), "{text}");
        if let Ok(value) = reference {
            assert_eq!(actual, Some(value), "{text}");
            assert_eq!(value.to_string(), case["value"].as_str().unwrap());
            let other = handle.clone();
            assert!(matches!(parser.advance(&other, 1, 64, 1, 1), Err(SourceFailure { reason: "mesh handle source changed", work: 1 })));
        }
    }
}

#[test]
fn constant_handle_comparisons_report_bounded_byte_work() {
    for (id, empty, boxed) in [("remodeling-mesh-constant-empty", true, false), ("remodeling-mesh-constant-box", false, true), ("remodeling-mesh-constant-emptX", false, false), ("foreign", false, false)] {
        let (actual_empty, actual_boxed, work) = constant_mesh(id);
        assert_eq!((actual_empty, actual_boxed), (empty, boxed));
        assert!((2..=64).contains(&work));
    }
}

#[test]
fn original_empty_handle_needs_no_artifact_and_obeys_denied_turns() {
    let handle = semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::empty_remodeling_mesh_handle();
    let mut index = MeshIndex::new();
    for (items, copy, depth, fuel) in [(0, 128, 1, 80), (1, 0, 1, 80), (1, 128, 0, 80), (1, 128, 1, 0), (1, 128, 1, 79)] {
        let denied = index.advance(&handle, 0, None, items, copy, 0, depth, fuel).unwrap();
        assert_eq!((denied.complete, denied.copied_bytes, denied.work), (false, 0, 0));
    }
    assert!(index.advance(&handle, 0, None, 1, 128, 0, 1, 80).unwrap().complete);
    let source = index.source(None, None);
    assert!(source.valid_layout());
    assert_eq!((source.vertices(), source.indices()), (0, 0));
    index.begin_close();
    assert!(index.terminal_is_empty());
}

#[test]
fn original_mesh_leaves_are_indexed_under_bounded_turns() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../🧪️tests/🧫️fixtures/🎞️mesh-export/🔣️.json")).unwrap();
    let positions: Vec<f32> = fixture["positions"].as_array().unwrap().iter().map(|value| value.as_f64().unwrap() as f32).collect();
    let indices: Vec<u32> = fixture["indices"].as_array().unwrap().iter().map(|value| value.as_u64().unwrap() as u32).collect();
    let uvs: Vec<f32> = fixture["uvs"].as_array().unwrap().iter().map(|value| value.as_f64().unwrap() as f32).collect();
    let mut position_leaf = vec![0];
    for value in &positions { position_leaf.extend_from_slice(&value.to_le_bytes()); }
    let mut index_leaf = vec![3];
    for value in &indices { index_leaf.extend_from_slice(&value.to_le_bytes()); }
    let mut uv_leaf = vec![4];
    for value in &uvs { uv_leaf.extend_from_slice(&value.to_le_bytes()); }
    let artifact = RemodelingDurableArtifact { kind: "mesh".into(), mime: None, width: 0, height: 0, chunks: vec![ByteBuffer::from_u8_slice(&position_leaf), ByteBuffer::from_u8_slice(&index_leaf), ByteBuffer::from_u8_slice(&uv_leaf)] };
    let mut scene = default_remodeling_scene();
    let handle = &mut scene.results.mesh.mesh;
    handle.child_id = "original-mesh".into();
    let mut index = MeshIndex::new();
    let bad = RemodelingDurableArtifact { kind: "mesh".into(), mime: None, width: 0, height: 0, chunks: vec![ByteBuffer::from_u8_slice(&[255])] };
    assert!(matches!(index.advance(handle, 1, Some(&bad), 1, 128, 6144, 1, 80), Err(SourceFailure { reason: "invalid mesh field order", work }) if work > 0 && work <= 80));
    let mut complete = false;
    for _ in 0..=positions.len() + indices.len() + uvs.len() + 10 {
        for (items, copy, depth, fuel) in [(0, 128, 1, 80), (1, 0, 1, 80), (1, 128, 0, 80), (1, 128, 1, 0), (1, 128, 1, 79)] {
            let denied = index.advance(handle, 3, Some(&artifact), items, copy, 6144, depth, fuel).unwrap();
            assert_eq!((denied.complete, denied.copied_bytes, denied.retained_capacity_bytes, denied.work), (false, 0, 0, 0));
        }
        if index.next_capacity_demand() != 0 {
            let denied = index.advance(handle, 3, Some(&artifact), 1, 128, 0, 1, 80).unwrap();
            assert_eq!((denied.complete, denied.copied_bytes, denied.retained_capacity_bytes, denied.work), (false, 0, 0, 0));
        }
        let turn = index.advance(handle, 3, Some(&artifact), 1, 128, 6144, 1, 80).unwrap();
        assert!(turn.copied_bytes <= 128 && turn.retained_capacity_bytes <= 6144 && turn.work <= 80);
        if turn.complete { complete = true; break; }
    }
    assert!(complete);
    let source = index.source(Some(&artifact), None);
    assert!(source.valid_layout());
    for (i, expected) in positions.chunks_exact(3).enumerate() { let (actual, work) = source.position(i); assert_eq!(actual.unwrap().as_slice(), expected); assert!(work <= source.read_work()); }
    for (i, expected) in indices.iter().enumerate() { let (actual, work) = source.index(i); assert_eq!(actual, Some(*expected)); assert!(work <= source.read_work()); }
    assert!(source.has_uvs());
    for (i, expected) in uvs.chunks_exact(2).enumerate() { let (actual, work) = source.uv(i); assert_eq!(actual.unwrap().as_slice(), expected); assert!(work <= source.read_work()); }
    let other = artifact.clone();
    assert!(!index.source(Some(&other), None).valid_layout());
    index.begin_close();
    while !index.terminal_is_empty() {
        let release = index.next_release_demand();
        let denied = index.close_step(1, size_of::<Vec<u32>>(), 0, 1, 1).unwrap();
        assert_eq!((denied.complete, denied.copied_bytes, denied.released_bytes, denied.work), (false, 0, 0, 0));
        let turn = index.close_step(1, size_of::<Vec<u32>>(), release, 1, 1).unwrap();
        assert_eq!((turn.released_bytes, turn.work), (release, 1));
    }
}

#[test]
fn ordered_lookup_retains_the_real_root_and_closes_before_its_store() {
    let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 4096, maximum_capacity_bytes: 1 << 20, maximum_release_bytes: 1 << 20, maximum_depth: 4096 };
    let mut store = RemodelingDurableArtifactStore::new();
    let artifact = RemodelingDurableArtifact { kind: "mesh".into(), mime: None, width: 0, height: 0, chunks: vec![ByteBuffer::from_u8_slice(&[0, 1, 2, 3, 4])] };
    assert!(store.cold_insert("mesh-original".into(), artifact.clone()).is_none());
    assert!(store.cold_insert("mesh-older".into(), artifact.clone()).is_none());
    assert!(store.cold_insert("mesh-replacement".into(), artifact.clone()).is_none());
    let mut scene = default_remodeling_scene();
    let handle = &mut scene.results.mesh.mesh;
    handle.child_id = "mesh-original".into();
    let mut lookup = OriginalMeshLookup::new(&store, handle);
    while !lookup.is_complete() {
        let denied = lookup.advance(&store, handle, RetainedCloneGrant { maximum_items: 0, ..grant }, 1);
        assert_eq!(denied.work, 0);
        assert_eq!(denied.result.unwrap().progress(), RetainedCloneProgress::default());
        let turn = lookup.advance(&store, handle, grant, 1);
        assert_eq!(turn.work, 1);
        assert!(turn.result.unwrap().progress().fits(grant));
    }
    let selected = lookup.result(&store, handle).unwrap().unwrap();
    assert!(std::ptr::eq(selected, store.get(&handle.child_id).unwrap()));
    let other = handle.clone();
    assert!(lookup.result(&store, &other).is_err());
}

/// 🗜️ Random reads of the index over packed leaves give the scalars a sequential decode of the same leaves gives.
#[test]
fn packed_leaves_are_read_at_random_like_in_sequence() {
    let vertices = 3_000u32;
    let mesh = semio_framework_mesh_engine::MeshData {
        positions: (0..vertices * 3).map(|at| (at % 911) as f32 * 0.37 - 40.0).collect(),
        normals: (0..vertices).flat_map(|at| { let angle = at as f32 * 0.01; [angle.cos() * 0.6, angle.sin() * 0.6, 0.8] }).collect(),
        uvs: (0..vertices * 2).map(|at| (at % 101) as f32 / 100.0).collect(),
        indices: (0..vertices).flat_map(|at| [at, (at + 1) % vertices, (at + 2) % vertices]).collect(),
        ..Default::default()
    };
    let packing = MeshPacking::of(&mesh);
    let mut chunks = Vec::new();
    for field in [0, 1, 3, 4] {
        let mut at = 0;
        while let Some((leaf, used)) = packing.leaf(&mesh, field, at).filter(|(_, used)| *used > 0) {
            at += used;
            chunks.push(ByteBuffer(leaf));
        }
    }
    let count = chunks.len() as u64;
    let artifact = RemodelingDurableArtifact { kind: "mesh".into(), mime: None, width: 0, height: 0, chunks };
    let mut store = default_remodeling_scene().durable_artifacts;
    store.cold_insert("packed".into(), artifact);
    let handle = remodeling_mesh_content_handle("packed", count);
    let decoded = resolve_bounded_remodeling_mesh(&store, &handle).expect("sequential decode");
    let original = store.get("packed");
    let mut index = MeshIndex::new();
    while !index.advance(&handle, count, original, 1, 128, 0, 1, 80).expect("indexed").complete {}
    assert!(index.advance_texture(None, 1, 128, 1, 4).expect("no texture").complete);
    let source = index.source(original, None);
    assert_eq!((source.vertices(), source.indices()), (vertices as usize, vertices as usize * 3));
    for vertex in [0, 1, 677, 678, 679, 2_046, 2_047, 2_999] {
        let exact = |values: &[f32], width: usize| values[vertex * width..(vertex + 1) * width].to_vec();
        assert_eq!(source.position(vertex).0.expect("position").to_vec(), exact(&decoded.positions, 3));
        assert_eq!(source.normal(vertex).0.expect("normal").to_vec(), exact(&decoded.normals, 3));
        assert_eq!(source.uv(vertex).0.expect("uv").to_vec(), exact(&decoded.uvs, 2));
    }
    for at in [0, 2_044, 2_045, 8_999] {
        assert_eq!((source.index(at).0, decoded.indices[at]), (Some(mesh.indices[at]), mesh.indices[at]));
    }
}

/// 🧷️ The language-neutral leaf vectors: scalar counts, decoded values and which leaf lists form a mesh.
#[test]
fn packed_leaf_vectors_decode_as_committed() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../🧬️schema/📸️snapshot/🕸️mesh-handles/🧫️fixtures/🔣️.json")).expect("fixture");
    let bytes = |hex: &serde_json::Value| hex.as_str().expect("hex").as_bytes().chunks(2).map(|pair| u8::from_str_radix(std::str::from_utf8(pair).expect("ascii"), 16).expect("byte")).collect::<Vec<u8>>();
    for case in fixture["cases"].as_array().expect("cases") {
        let (leaf, id) = (bytes(&case["leaf"]), &case["id"]);
        let units = mesh_leaf_units(&leaf);
        assert_eq!(units, case["units"].as_u64().map(|units| units as usize), "{id}");
        for (slot, expected) in case["values"].as_array().expect("values").iter().enumerate() {
            let bits = mesh_leaf_scalar(&leaf, slot).expect("scalar");
            let value = if leaf[0] & 0x7f == 3 { f64::from(bits) } else { f64::from(f32::from_bits(bits)) };
            assert!((value - expected.as_f64().expect("number")).abs() < 1.0e-5, "{id}: scalar {slot} is {value}");
        }
    }
    for mesh in fixture["meshes"].as_array().expect("meshes") {
        let chunks: Vec<ByteBuffer> = mesh["leaves"].as_array().expect("leaves").iter().map(|leaf| ByteBuffer(bytes(leaf))).collect();
        let count = chunks.len() as u64;
        let mut store = default_remodeling_scene().durable_artifacts;
        store.cold_insert("packed".into(), RemodelingDurableArtifact { kind: "mesh".into(), mime: None, width: 0, height: 0, chunks });
        let resolved = resolve_bounded_remodeling_mesh(&store, &remodeling_mesh_content_handle("packed", count));
        assert_eq!(resolved.is_some(), mesh["resolves"].as_bool().expect("flag"), "{}", mesh["id"]);
    }
}
