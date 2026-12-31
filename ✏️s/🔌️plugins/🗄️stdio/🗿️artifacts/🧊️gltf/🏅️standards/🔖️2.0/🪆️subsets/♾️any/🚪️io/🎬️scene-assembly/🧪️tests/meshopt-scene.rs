//! 🗜️ Compressed glTF geometry through the published codec and scene assembly.
use semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::{
    io::{
        b64_decode, meshopt, view_bytes,
        import::parse_gltf_document,
        scene_assembly::{assemble, mesh_body_json},
    },
    schema::snapshot::GltfSnapshot,
};
use serde_json::{Value, json};
use std::path::PathBuf;

fn fixture(name: &str) -> Value {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../../🚪️io/🎬️scene-assembly/🧪️tests/🧫️fixtures")
        .join(name);
    serde_json::from_slice(&std::fs::read(path).expect(name)).expect(name)
}

#[test]
fn meshopt_decoding_matches_the_reference_codec() {
    for case in fixture("meshopt.json")["cases"].as_array().unwrap() {
        let name = case["name"].as_str().unwrap();
        let encoded = b64_decode(case["encoded"].as_str().unwrap()).unwrap();
        let expected = b64_decode(case["decoded"].as_str().unwrap()).unwrap();
        let (count, stride) = (case["count"].as_u64().unwrap() as usize, case["stride"].as_u64().unwrap() as usize);
        let (mode, filter) = (case["mode"].as_str().unwrap(), case["filter"].as_str().unwrap());
        let decoded = meshopt::decode(&encoded, count, stride, mode, filter).unwrap_or_else(|error| panic!("{name}: {error}"));
        match (filter, stride) {
            ("OCTAHEDRAL", 4) => assert!(decoded.iter().zip(&expected).all(|(a, b)| (i32::from(*a as i8) - i32::from(*b as i8)).abs() <= 1), "{name}"),
            ("OCTAHEDRAL" | "QUATERNION", _) => assert!(decoded.chunks_exact(2).zip(expected.chunks_exact(2)).all(|(a, b)| (i32::from(i16::from_le_bytes([a[0], a[1]])) - i32::from(i16::from_le_bytes([b[0], b[1]]))).abs() <= 1), "{name}"),
            _ => assert_eq!(decoded, expected, "{name}"),
        }
        for length in 0..encoded.len().min(200) {
            let _ = meshopt::decode(&encoded[..length], count, stride, mode, filter);
        }
        for at in (0..encoded.len()).step_by(encoded.len() / 97 + 1) {
            let mut broken = encoded.clone();
            broken[at] ^= 0xff;
            let _ = meshopt::decode(&broken, count, stride, mode, filter);
        }
        assert!(meshopt::decode(&encoded, usize::MAX / 2, stride, mode, filter).is_err(), "{name}");
    }
}

#[test]
fn optional_meshopt_uses_real_core_bytes_when_compressed_input_fails() {
    use semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::io::GltfViewBytes;
    let law = fixture("meshopt-fallback.json");
    let mut snapshot = parse_gltf_document(law["document"].to_string().as_bytes()).unwrap();
    let core = snapshot.buffers[0].clone();
    let valid = view_bytes(&snapshot.document, &snapshot.buffers, 0).unwrap();
    assert!(matches!(&valid, GltfViewBytes::Decoded(_)));
    assert_eq!(&*valid, core);
    for case in law["admission"].as_array().unwrap() {
        let field = case["field"].as_str().unwrap();
        let value = case["value"].as_u64().unwrap() as usize;
        let mut mismatch = snapshot.clone();
        match field {
            "viewLength" => mismatch.document.buffer_views[0].byte_length = value,
            "viewStride" => mismatch.document.buffer_views[0].byte_stride = Some(value),
            "sourceLength" => mismatch.document.buffers[1].byte_length = value,
            _ => panic!("unknown meshopt admission fixture case"),
        }
        let length = case["fallbackLength"].as_u64().unwrap() as usize;
        let read = view_bytes(&mismatch.document, &mismatch.buffers, 0).unwrap();
        assert!(matches!(&read, GltfViewBytes::Stored(_)), "{field}");
        assert_eq!(&*read, &core[..length], "{field}");
        mismatch.document.extensions_required.push("EXT_meshopt_compression".into());
        assert!(view_bytes(&mismatch.document, &mismatch.buffers, 0).is_err(), "{field}");
    }
    snapshot.buffers[1] = serde_json::from_value(law["corrupt"].clone()).unwrap();
    let original = snapshot.clone();
    let fallback = view_bytes(&snapshot.document, &snapshot.buffers, 0).unwrap();
    assert!(matches!(&fallback, GltfViewBytes::Stored(_)));
    assert_eq!(&*fallback, core);
    let assembly = assemble(&snapshot, None);
    assert_eq!(assembly.meshes.len(), 1);
    let expected: Vec<f32> = serde_json::from_value(law["positions"].clone()).unwrap();
    let mesh = &assembly.meshes[0];
    let json: Value = serde_json::from_str(&mesh_body_json(&snapshot, mesh.mesh, mesh.primitive).unwrap()).unwrap();
    let bytes = b64_decode(json["positions"]["f32"].as_str().unwrap()).unwrap();
    let positions: Vec<_> = bytes.chunks_exact(4).map(|word| f32::from_le_bytes(word.try_into().unwrap())).collect();
    assert_eq!(positions, expected);
    assert_eq!(snapshot, original);
    let key = assembly.meshes[0].key.clone();
    snapshot.buffers[0][0] ^= 1;
    let changed = assemble(&snapshot, None);
    assert_ne!(changed.meshes[0].key, key, "fallback edits must invalidate the geometry key");
    snapshot = original.clone();
    snapshot.document.extensions_required.push("EXT_meshopt_compression".into());
    assert!(view_bytes(&snapshot.document, &snapshot.buffers, 0).is_err());
    snapshot = original.clone(); snapshot.buffers[0].truncate(3);
    assert!(view_bytes(&snapshot.document, &snapshot.buffers, 0).is_err());
    snapshot = original.clone(); snapshot.document.buffers[0].byte_length = 1;
    assert!(view_bytes(&snapshot.document, &snapshot.buffers, 0).is_err());
    snapshot = original.clone(); snapshot.buffers[1].clear();
    assert_eq!(&*view_bytes(&snapshot.document, &snapshot.buffers, 0).unwrap(), core);
    snapshot.document.extensions_required.push("EXT_meshopt_compression".into());
    assert!(view_bytes(&snapshot.document, &snapshot.buffers, 0).is_err());
}

#[test]
fn meshopt_render_key_tracks_decoder_and_document_admission() {
    let law = fixture("meshopt-render-key.json");
    let base = fixture(law["source"].as_str().unwrap());
    let mut keys = Vec::new();
    for case in law["cases"].as_array().unwrap() {
        let mut document = base["document"].clone();
        document["bufferViews"][0]["extensions"]["EXT_meshopt_compression"]["filter"] = case["filter"].clone();
        let snapshot = parse_gltf_document(document.to_string().as_bytes()).unwrap();
        assert_eq!(&*view_bytes(&snapshot.document, &snapshot.buffers, 0).unwrap(), &b64_decode(case["decoded"].as_str().unwrap()).unwrap());
        let scene = assemble(&snapshot, None);
        assert_eq!(scene.meshes.len(), 1);
        keys.push(scene.meshes[0].key.clone());
    }
    assert_ne!(keys[0], keys[1]);

    for case in law["malformed"].as_array().unwrap() {
        let field = case["field"].as_str().unwrap();
        let mut valid = base["document"].clone();
        if field == "buffer" {
            valid["buffers"].as_array_mut().unwrap().swap(0, 1);
            valid["bufferViews"][0]["buffer"] = json!(1);
            valid["bufferViews"][0]["extensions"]["EXT_meshopt_compression"]["buffer"] = case["valid"].clone();
        }
        let valid_extension = valid["bufferViews"][0]["extensions"]["EXT_meshopt_compression"].as_object_mut().unwrap();
        if field == "byteOffset" { valid_extension.remove(field); }
        let mut broken = valid.clone();
        let extension = broken["bufferViews"][0]["extensions"]["EXT_meshopt_compression"].as_object_mut().unwrap();
        if let Some(value) = case.get("value") { extension.insert(field.into(), value.clone()); } else { extension.remove(field); }
        let (mut original, mut fallback) = (parse_gltf_document(valid.to_string().as_bytes()).unwrap(), parse_gltf_document(broken.to_string().as_bytes()).unwrap());
        let core = if field == "buffer" { 1 } else { 0 };
        let replacement = (law["fallbackFirstFloat"].as_f64().unwrap() as f32).to_le_bytes();
        original.buffers[core][..4].copy_from_slice(&replacement);
        fallback.buffers[core][..4].copy_from_slice(&replacement);
        assert_ne!(&*view_bytes(&original.document, &original.buffers, 0).unwrap(), &*view_bytes(&fallback.document, &fallback.buffers, 0).unwrap());
        assert_ne!(assemble(&original, None).meshes[0].key, assemble(&fallback, None).meshes[0].key, "{field}");
    }

    let mut normal = parse_gltf_document(base["document"].to_string().as_bytes()).unwrap();
    normal.buffers[0][..4].copy_from_slice(&2.0f32.to_le_bytes());
    let mut bounds = normal.clone();
    let cases = base["admission"].as_array().unwrap();
    let source_length = cases.iter().find(|case| case["field"] == "sourceLength").unwrap()["value"].as_u64().unwrap() as usize;
    bounds.document.buffers[1].byte_length = source_length;
    assert_ne!(&*view_bytes(&normal.document, &normal.buffers, 0).unwrap(), &*view_bytes(&bounds.document, &bounds.buffers, 0).unwrap());
    assert_ne!(assemble(&normal, None).meshes[0].key, assemble(&bounds, None).meshes[0].key);

    let budget = fixture("meshopt-budget.json");
    let mut document = base["document"].clone();
    let mut extra = document["bufferViews"][0].clone();
    extra["extensions"]["EXT_meshopt_compression"]["count"] = budget["extraCount"].clone();
    extra["extensions"]["EXT_meshopt_compression"]["byteStride"] = budget["extraStride"].clone();
    let mut normal = parse_gltf_document(document.to_string().as_bytes()).unwrap();
    normal.buffers[0][..4].copy_from_slice(&2.0f32.to_le_bytes());
    document["bufferViews"].as_array_mut().unwrap().push(extra);
    let mut oversized = parse_gltf_document(document.to_string().as_bytes()).unwrap();
    oversized.buffers[0][..4].copy_from_slice(&2.0f32.to_le_bytes());
    assert_ne!(&*view_bytes(&normal.document, &normal.buffers, 0).unwrap(), &*view_bytes(&oversized.document, &oversized.buffers, 0).unwrap());
    assert_ne!(assemble(&normal, None).meshes[0].key, assemble(&oversized, None).meshes[0].key);
}

#[test]
fn cached_meshopt_decode_does_not_bypass_a_different_documents_budget() {
    use semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::io::{GltfViewBytes, MAX_DECODED_VIEW_BYTES, declared_decoded_view_bytes};
    let law = fixture("meshopt-fallback.json");
    let budget = fixture("meshopt-budget.json");
    let normal = parse_gltf_document(law["document"].to_string().as_bytes()).unwrap();
    assert!(matches!(view_bytes(&normal.document, &normal.buffers, 0).unwrap(), GltfViewBytes::Decoded(_)));
    let mut over = law["document"].clone();
    let mut extra = over["bufferViews"][0].clone();
    extra["extensions"]["EXT_meshopt_compression"]["count"] = budget["extraCount"].clone();
    extra["extensions"]["EXT_meshopt_compression"]["byteStride"] = budget["extraStride"].clone();
    over["bufferViews"].as_array_mut().unwrap().push(extra);
    let mut oversized = parse_gltf_document(over.to_string().as_bytes()).unwrap();
    assert!(declared_decoded_view_bytes(&oversized.document) > MAX_DECODED_VIEW_BYTES);
    let result = view_bytes(&oversized.document, &oversized.buffers, 0).unwrap();
    assert!(matches!(&result, GltfViewBytes::Stored(_)));
    assert_eq!(result.len(), budget["expectedCoreBytes"].as_u64().unwrap() as usize);
    assert_eq!(&*result, oversized.buffers[0]);
    oversized.document.extensions_required.push("EXT_meshopt_compression".into());
    assert!(view_bytes(&oversized.document, &oversized.buffers, 0).is_err());
}

#[test]
fn oversized_optional_meshopt_reports_only_when_fallback_is_unavailable() {
    let law = fixture("meshopt-fallback.json");
    let budget = fixture("meshopt-budget.json");
    let mut json = law["document"].clone();
    json["bufferViews"][0]["extensions"]["EXT_meshopt_compression"]["count"] = budget["extraCount"].clone();
    json["bufferViews"][0]["extensions"]["EXT_meshopt_compression"]["byteStride"] = budget["extraStride"].clone();
    let mut snapshot = parse_gltf_document(json.to_string().as_bytes()).unwrap();
    let finding = |snapshot: &GltfSnapshot| assemble(snapshot, None).findings.iter().any(|finding| finding.code == "compressed-data-too-large");
    assert!(!finding(&snapshot));
    assert_eq!(assemble(&snapshot, None).meshes.len(), 1);
    snapshot.buffers[0].clear();
    assert!(finding(&snapshot));
    assert!(assemble(&snapshot, None).findings.iter().any(|finding| finding.code == "invalid-data-uri"));
    snapshot = parse_gltf_document(json.to_string().as_bytes()).unwrap();
    snapshot.document.buffers[0].byte_length = 1;
    assert!(finding(&snapshot));
    snapshot = parse_gltf_document(json.to_string().as_bytes()).unwrap();
    snapshot.document.buffer_views[0].byte_length = 0;
    assert!(finding(&snapshot));
    snapshot = parse_gltf_document(json.to_string().as_bytes()).unwrap();
    snapshot.document.extensions_required.push("EXT_meshopt_compression".into());
    assert!(finding(&snapshot));
    json["meshes"][0]["primitives"][0]["extensions"] = json!({"KHR_draco_mesh_compression":{"bufferView":0,"attributes":{"POSITION":0}}});
    let draco = parse_gltf_document(json.to_string().as_bytes()).unwrap();
    assert!(finding(&draco));
}

#[test]
fn a_compressed_view_is_decompressed_once_and_the_total_is_bounded() {
    let cases = fixture("meshopt.json");
    let case = cases["cases"].as_array().unwrap().iter().find(|case| case["name"] == "indices-grid-2").unwrap().clone();
    let (count, length) = (case["count"].as_u64().unwrap(), b64_decode(case["encoded"].as_str().unwrap()).unwrap().len());
    let text = |declared: u64| {
        json!({ "asset": { "version": "2.0" },
            "bufferViews": [{ "buffer": 1, "byteLength": count * 2, "extensions": { "EXT_meshopt_compression": { "buffer": 0, "byteLength": length, "byteStride": 2, "count": declared, "mode": "INDICES" } } }],
            "buffers": [{ "byteLength": length, "uri": format!("data:application/octet-stream;base64,{}", case["encoded"].as_str().unwrap()) }, { "byteLength": count * 2, "extensions": { "EXT_meshopt_compression": { "fallback": true } } }] })
        .to_string()
        .into_bytes()
    };
    let snapshot = parse_gltf_document(&text(count)).expect("parse");
    let view = || view_bytes(&snapshot.document, &snapshot.buffers, 0).expect("view");
    assert!(std::ptr::eq(view().as_ptr(), view().as_ptr()));
    let hostile = parse_gltf_document(&text(1 << 40)).expect("parse");
    assert!(view_bytes(&hostile.document, &hostile.buffers, 0).is_err());
    assert!(assemble(&hostile, None).findings.iter().any(|finding| finding.code == "compressed-data-too-large"));
}

#[test]
fn sixteen_bit_output_refuses_larger_indices() {
    for case in fixture("meshopt.json")["cases"].as_array().unwrap().iter().filter(|case| ["indices-jumps-4", "triangles-jumps-4"].contains(&case["name"].as_str().unwrap())) {
        let encoded = b64_decode(case["encoded"].as_str().unwrap()).unwrap();
        let result = meshopt::decode(&encoded, case["count"].as_u64().unwrap() as usize, 2, case["mode"].as_str().unwrap(), "NONE");
        assert!(result.is_err_and(|error| error.contains("16 bits")), "{}", case["name"]);
    }
}
