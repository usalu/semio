//! 🧪️ GLB BIN, inline data and external addresses remain distinct during resource assembly.
use semio_s_artifact_stdio_gltf_model_schema as model;
use model::standards::v2_0::subsets::any::io::import::*;
use model::standards::v2_0::subsets::any::schema::snapshot::GltfBuffer;

#[test]
fn gltf_buffer_sources_match_exact_wire_intent() {
    let corpus: serde_json::Value = serde_json::from_str(include_str!("buffer-source.json")).unwrap();
    for case in corpus.as_array().unwrap() {
        let wire = &case["buffer"];
        let buffer: GltfBuffer = semio_framework_pack_json::from_json_str(
            &wire.to_string(),
            semio_framework_pack_json::JsonMemberPolicy::Reject,
        ).unwrap();
        let ordinal = case["ordinal"].as_u64().unwrap() as usize;
        let kind = match BufferSource::for_buffer(&buffer, ordinal) {
            BufferSource::GlbBin => "bin",
            BufferSource::Missing => "unresolved",
            BufferSource::DataUri(uri) => {
                assert_eq!(uri, wire["uri"].as_str().unwrap());
                "data"
            }
            BufferSource::External(uri) => {
                assert_eq!(uri, wire["uri"].as_str().unwrap());
                "external"
            }
        };
        assert_eq!(kind, case["input"].as_str().unwrap());
    }
}

#[test]
fn glb_bin_matches_the_declared_first_buffer_extent() {
    let corpus: serde_json::Value = serde_json::from_str(include_str!("glb-buffer.json")).unwrap();
    for case in corpus["cases"].as_array().unwrap() {
        let mut json = case["document"].to_string().into_bytes();
        while json.len() % 4 != 0 { json.push(b' '); }
        let bin: Option<Vec<u8>> = if case["bin"].is_null() { None } else {
            Some(case["bin"].as_array().unwrap().iter().map(|value| value.as_u64().unwrap() as u8).collect())
        };
        let total = 20 + json.len() + bin.as_ref().map_or(0, |bytes| 8 + bytes.len());
        let mut glb = Vec::new();
        glb.extend_from_slice(b"glTF"); glb.extend_from_slice(&2u32.to_le_bytes()); glb.extend_from_slice(&(total as u32).to_le_bytes());
        glb.extend_from_slice(&(json.len() as u32).to_le_bytes()); glb.extend_from_slice(b"JSON"); glb.extend_from_slice(&json);
        if let Some(bin) = bin { glb.extend_from_slice(&(bin.len() as u32).to_le_bytes()); glb.extend_from_slice(b"BIN\0"); glb.extend_from_slice(&bin); }
        let result = decode_glb(&glb);
        assert_eq!(result.is_ok(), case["accept"].as_bool().unwrap(), "{}", case["name"]);
        if let Ok(snapshot) = result {
            let expected: Vec<u8> = case["resolved"].as_array().unwrap().iter().map(|value| value.as_u64().unwrap() as u8).collect();
            if snapshot.document.buffers.is_empty() { assert!(snapshot.buffers.is_empty()); }
            else { assert_eq!(snapshot.buffers[0], expected, "{}", case["name"]); }
            if case["name"] == "secondary-external" { assert_eq!(snapshot.document.buffers[1].uri.as_deref(), Some("other.bin")); assert!(snapshot.buffers[1].is_empty()); }
        }
    }
}

#[test]
fn bounded_file_set_resolves_external_buffers_and_refuses_ambiguous_or_missing_members() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("file-set.json")).unwrap();
    let document = fixture["document"].to_string();
    let row = &fixture["resources"][0];
    let bytes: Vec<u8> = row["bytes"].as_array().unwrap().iter().map(|value| value.as_u64().unwrap() as u8).collect();
    let file = GltfCompanionFile { path: row["path"].as_str().unwrap(), bytes: &bytes };
    let limits = GltfFileSetLimits { maximum_files: 2, maximum_total_bytes: document.len() + bytes.len() + file.path.len(), maximum_resolved_bytes: bytes.len() };
    let snapshot = parse_gltf_file_set(document.as_bytes(), &[file], limits).unwrap();
    assert!(snapshot.document.buffers[0].uri.is_none());
    let actual = model::standards::v2_0::subsets::any::io::decode_accessor(&snapshot.document, &snapshot.buffers, 0).unwrap().components;
    let expected: Vec<f64> = fixture["positions"].as_array().unwrap().iter().map(|value| value.as_f64().unwrap()).collect();
    assert_eq!(actual, expected);
    assert!(parse_gltf_file_set(document.as_bytes(), &[], limits).is_err());
    assert!(parse_gltf_file_set(document.as_bytes(), &[file, file], GltfFileSetLimits { maximum_files: 3, maximum_total_bytes: usize::MAX, ..limits }).is_err());
    assert!(parse_gltf_file_set(document.as_bytes(), &[file], GltfFileSetLimits { maximum_resolved_bytes: bytes.len() - 1, ..limits }).is_err());
    assert!(parse_gltf_file_set(document.as_bytes(), &[file], GltfFileSetLimits { maximum_total_bytes: limits.maximum_total_bytes - 1, ..limits }).is_err());
    assert!(parse_gltf_file_set(document.as_bytes(), &[file], GltfFileSetLimits { maximum_files: 1, ..limits }).is_err());
    assert!(parse_gltf_file_set(document.as_bytes(), &[GltfCompanionFile { path: "../mesh data.bin", bytes: &bytes }], limits).is_err());
}

#[test]
fn bounded_file_set_embeds_images_and_refuses_missing_or_escaping_resources() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("file-set.json")).unwrap();
    let mut document = fixture["document"].clone();
    document["images"] = serde_json::json!([{ "uri": "textures/a%20b.png" }]);
    let document = document.to_string();
    let bytes: Vec<u8> = fixture["resources"][0]["bytes"].as_array().unwrap().iter().map(|value| value.as_u64().unwrap() as u8).collect();
    let texture: serde_json::Value = serde_json::from_str(include_str!("file-set-texture.json")).unwrap();
    let image = texture["resources"][1]["bytes"].as_array().unwrap().iter().map(|value| u8::try_from(value.as_u64().unwrap()).unwrap()).collect::<Vec<_>>();
    let files = [GltfCompanionFile { path: "mesh data.bin", bytes: &bytes }, GltfCompanionFile { path: "textures/a b.png", bytes: &image }];
    let limits = GltfFileSetLimits { maximum_files: 3, maximum_total_bytes: document.len() + bytes.len() + image.len() + files.iter().map(|file| file.path.len()).sum::<usize>(), maximum_resolved_bytes: 256 };
    let snapshot = parse_gltf_file_set(document.as_bytes(), &files, limits).unwrap();
    assert!(snapshot.document.images[0].uri.as_deref().unwrap().starts_with("data:image/png;base64,iVBORw0KGgo"));
    assert!(parse_gltf_file_set(document.as_bytes(), &files[..1], limits).is_err());
    let escaping = document.replace("textures/a%20b.png", "%2e%2e/a.png");
    assert!(parse_gltf_file_set(escaping.as_bytes(), &files, GltfFileSetLimits { maximum_total_bytes: usize::MAX, ..limits }).is_err());
}

#[test]
fn bounded_file_set_checks_the_selected_image_encoding() {
    let source: serde_json::Value = serde_json::from_str(include_str!("file-set-texture.json")).unwrap();
    let fixture: serde_json::Value = serde_json::from_str(include_str!("file-set-image-encoding.json")).unwrap();
    let resources = source["resources"].as_array().unwrap().iter().map(|entry| {
        entry["bytes"].as_array().unwrap().iter().map(|byte| u8::try_from(byte.as_u64().unwrap()).unwrap()).collect::<Vec<_>>()
    }).collect::<Vec<_>>();
    let limits = GltfFileSetLimits { maximum_files: 3, maximum_total_bytes: 4096, maximum_resolved_bytes: 4096 };
    for law in fixture.as_array().unwrap() {
        let path = law["file"].as_str().unwrap();
        let image = &resources[1][..law["take"].as_u64().map_or(resources[1].len(), |take| take as usize)];
        let mut document = source["document"].clone();
        let mut entry = serde_json::json!({ "uri": path });
        if !law["mime"].is_null() { entry["mimeType"] = law["mime"].clone(); }
        document["images"][0] = entry;
        let files = [
            GltfCompanionFile { path: source["resources"][0]["path"].as_str().unwrap(), bytes: &resources[0] },
            GltfCompanionFile { path, bytes: image },
        ];
        let result = encode_gltf_file_set(document.to_string().as_bytes(), &files, limits, 4096);
        assert_eq!(result.is_ok(), law["accepted"].as_bool().unwrap(), "{}: {result:?}", law["name"]);
        if let Ok(glb) = result {
            let (_, _, images) = gltf::import_slice(&glb).unwrap();
            assert_eq!(images[0].pixels, source["image"]["rgba"].as_array().unwrap().iter().map(|byte| u8::try_from(byte.as_u64().unwrap()).unwrap()).collect::<Vec<_>>());
        }
    }
}

#[test]
fn bounded_file_set_accepts_only_the_required_absent_meshopt_placeholder() {
    let text = include_str!("../../📤️export/🧪️tests/🔬️unit/meshopt-unlit.json");
    let limits = GltfFileSetLimits { maximum_files: 1, maximum_total_bytes: 1 << 20, maximum_resolved_bytes: 1 << 20 };
    let snapshot = parse_gltf_file_set(text.as_bytes(), &[], limits).unwrap();
    assert!(snapshot.buffers[0].is_empty());
    assert_eq!(snapshot.buffers[1].len(), 67);
    let mut optional: serde_json::Value = serde_json::from_str(text).unwrap();
    optional["extensionsRequired"] = serde_json::json!([]);
    assert!(parse_gltf_file_set(optional.to_string().as_bytes(), &[], limits).is_err());
    let mut missing: serde_json::Value = serde_json::from_str(text).unwrap();
    missing["buffers"][1]["uri"] = "missing.bin".into();
    assert!(parse_gltf_file_set(missing.to_string().as_bytes(), &[], limits).is_err());
}

#[test]
fn bounded_file_set_glb_matches_existing_codec_and_independent_reader() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("file-set-bin-png.json")).unwrap();
    let document = fixture["document"].to_string();
    let resources = fixture["files"].as_array().unwrap().iter().map(|file| {
        let name = file["name"].as_str().unwrap().to_owned();
        let bytes = file["bytes"].as_array().unwrap().iter().map(|byte| byte.as_u64().unwrap() as u8).collect::<Vec<_>>();
        (name, bytes)
    }).collect::<Vec<_>>();
    let files = resources.iter().map(|(name, bytes)| GltfCompanionFile { path: name, bytes }).collect::<Vec<_>>();
    let limits = GltfFileSetLimits { maximum_files: 3, maximum_total_bytes: 4096, maximum_resolved_bytes: 4096 };
    let expected = model::standards::v2_0::subsets::any::io::export::encode_glb(&parse_gltf_file_set(document.as_bytes(), &files, limits).unwrap()).unwrap();
    let actual = encode_gltf_file_set(document.as_bytes(), &files, limits, expected.len()).unwrap();
    assert_eq!(actual, expected);
    let (reader, buffers, images) = gltf::import_slice(&actual).unwrap();
    let positions = reader.meshes().next().unwrap().primitives().next().unwrap().reader(|buffer| Some(&buffers[buffer.index()])).read_positions().unwrap().flatten().collect::<Vec<_>>();
    assert_eq!(positions, vec![0.0,0.0,0.0,1.0,0.0,0.0,0.0,1.0,0.0]);
    assert_eq!((images[0].width, images[0].height), (1,1));
    assert!(encode_gltf_file_set(document.as_bytes(), &files, limits, expected.len() - 1).is_err());
    assert!(encode_gltf_file_set(document.as_bytes(), &files[..1], limits, usize::MAX).is_err());
}


#[test]
fn gltf_file_set_treats_selected_filenames_as_literal_paths() {
    let source: serde_json::Value = serde_json::from_str(include_str!("file-set-texture.json")).unwrap();
    let fixture: serde_json::Value = serde_json::from_str(include_str!("file-set-literal-names.json")).unwrap();
    let resources = source["resources"].as_array().unwrap().iter().map(|file| {
        file["bytes"].as_array().unwrap().iter().map(|byte| u8::try_from(byte.as_u64().unwrap()).unwrap()).collect::<Vec<_>>()
    }).collect::<Vec<_>>();
    let files = fixture["references"].as_array().unwrap().iter().zip(&resources).map(|(row, bytes)| {
        GltfCompanionFile { path: row["file"].as_str().unwrap(), bytes }
    }).collect::<Vec<_>>();
    let expected_files = source["resources"].as_array().unwrap().iter().zip(&resources).map(|(row, bytes)| {
        GltfCompanionFile { path: row["path"].as_str().unwrap(), bytes }
    }).collect::<Vec<_>>();
    let limits = GltfFileSetLimits { maximum_files: 3, maximum_total_bytes: 4096, maximum_resolved_bytes: 4096 };
    let expected = encode_gltf_file_set(&serde_json::to_vec(&source["document"]).unwrap(), &expected_files, limits, 4096).unwrap();
    let mut document = source["document"].clone();
    document["buffers"][0]["uri"] = fixture["references"][0]["uri"].clone();
    document["images"][0]["uri"] = fixture["references"][1]["uri"].clone();
    let encoded = encode_gltf_file_set(&serde_json::to_vec(&document).unwrap(), &files, limits, 4096).unwrap();
    assert_eq!(encoded, expected);
    for uri in fixture["refused"].as_array().unwrap() {
        document["buffers"][0]["uri"] = uri.clone();
        assert!(encode_gltf_file_set(&serde_json::to_vec(&document).unwrap(), &files, limits, 4096).is_err());
    }
}
