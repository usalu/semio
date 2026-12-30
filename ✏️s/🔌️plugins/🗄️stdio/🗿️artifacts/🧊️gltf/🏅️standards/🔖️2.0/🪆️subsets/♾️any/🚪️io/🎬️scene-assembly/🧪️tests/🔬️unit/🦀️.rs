//! 🔬️ The scene assembly against language-neutral fixtures: meshoptimizer for the codec, three.js GLTFLoader for the
//! scene, the malformed set and the example models.

use super::*;
use crate::standards::v2_0::subsets::any::io::export::encode_glb;
use crate::standards::v2_0::subsets::any::io::import::{GlbChunkCursor, decode_glb, parse_gltf_document};
use crate::standards::v2_0::subsets::any::io::{b64_decode, b64_encode, decode_data_uri, meshopt, view_bytes};
use serde_json::{json, Value};
use std::path::PathBuf;

fn folder() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../🚪️io/🎬️scene-assembly/🧪️tests/🧫️fixtures")
}

fn fixture(name: &str) -> Value {
    serde_json::from_slice(&std::fs::read(folder().join(name)).expect(name)).expect(name)
}

fn floats(value: &Value) -> Vec<f32> {
    b64_decode(value["f32"].as_str().expect("f32")).expect("base64").chunks_exact(4).map(|word| f32::from_le_bytes([word[0], word[1], word[2], word[3]])).collect()
}

fn unsigned(value: &Value) -> Vec<u32> {
    b64_decode(value["u32"].as_str().expect("u32")).expect("base64").chunks_exact(4).map(|word| u32::from_le_bytes([word[0], word[1], word[2], word[3]])).collect()
}

fn body(snapshot: &GltfSnapshot, mesh: &GltfRenderMesh) -> Value {
    serde_json::from_str(&mesh_body_json(snapshot, mesh.mesh, mesh.primitive).expect(&mesh.id)).expect("body json")
}

fn close(left: &Value, right: &Value, tolerance: f64) -> bool {
    match (left, right) {
        (Value::Number(a), Value::Number(b)) => (a.as_f64().unwrap() - b.as_f64().unwrap()).abs() <= tolerance,
        (Value::Array(a), Value::Array(b)) => a.len() == b.len() && a.iter().zip(b).all(|(a, b)| close(a, b, tolerance)),
        _ => left == right,
    }
}

fn exercise(snapshot: &GltfSnapshot) -> GltfAssembly {
    let assembly = assemble(snapshot, None);
    for mesh in &assembly.meshes {
        if let Some(text) = mesh_body_json(snapshot, mesh.mesh, mesh.primitive) {
            serde_json::from_str::<Value>(&text).expect("body json");
        }
    }
    for image in &assembly.images {
        image_body_json(snapshot, image.image).expect("image body");
    }
    serde_json::from_str::<Value>(&rig_json(&assembly.rig)).expect("rig json");
    assembly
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

fn canonical(mut triangles: Vec<[[f64; 3]; 3]>) -> Vec<[[f64; 3]; 3]> {
    let order = |a: &[[f64; 3]; 3], b: &[[f64; 3]; 3]| a.iter().flatten().zip(b.iter().flatten()).map(|(a, b)| a.total_cmp(b)).find(|order| order.is_ne()).unwrap_or(std::cmp::Ordering::Equal);
    for triangle in &mut triangles {
        let start = (0..3).min_by(|a, b| triangle[*a].iter().zip(triangle[*b]).map(|(a, b)| a.total_cmp(&b)).find(|order| order.is_ne()).unwrap_or(std::cmp::Ordering::Equal)).unwrap();
        triangle.rotate_left(start);
    }
    triangles.sort_by(order);
    triangles
}

fn document() -> GltfSnapshot {
    parse_gltf_document(fixture("assembly.json")["document"].to_string().as_bytes()).expect("parse")
}

#[test]
fn framing_bounds_match_assembly_for_every_scene() {
    let snapshot = document();
    for scene in std::iter::once(None).chain((0..snapshot.document.scenes.len() + 1).map(Some)) {
        assert_eq!(bounds(&snapshot, scene), assemble(&snapshot, scene).bounds);
    }
    let mut repeated = snapshot.clone();
    repeated.document.scenes[0].nodes.push(1);
    repeated.document.nodes[1].children.push(0);
    assert_eq!(bounds(&repeated, None), assemble(&repeated, None).bounds);
    repeated.document.scenes.clear();
    repeated.document.scene = None;
    assert_eq!(bounds(&repeated, None), assemble(&repeated, None).bounds);
    let (min, max) = bounds(&snapshot, None).expect("bounds");
    assert!(close(&json!([min, max]), &fixture("assembly.json")["expected"]["bounds"], 1e-4));
}

#[test]
fn assembly_matches_three_js() {
    let expected = fixture("assembly.json")["expected"].clone();
    let snapshot = document();
    let assembly = exercise(&snapshot);
    assert!(assembly.findings.iter().all(|finding| finding.severity != GltfSeverity::Error), "{:?}", assembly.findings);
    assert_eq!(assembly.instances.len(), expected["instances"].as_array().unwrap().len());
    for reference in expected["instances"].as_array().unwrap() {
        let id = reference["id"].as_str().unwrap();
        let instance = assembly.instances.iter().find(|instance| instance.id == id).expect(id);
        assert!(close(&json!(instance.matrix.to_vec()), &reference["matrix"], 1e-9), "{id} {:?}", instance.matrix);
        let mesh = assembly.meshes.iter().find(|mesh| mesh.id == instance.mesh_id).expect("record");
        let body = body(&snapshot, mesh);
        let (positions, indices) = (floats(&body["positions"]), unsigned(&body["indices"]));
        let Some(triangles) = reference["triangles"].as_array() else {
            assert_ne!(mesh.mode, GltfRenderMode::Triangles, "{id}");
            continue;
        };
        let actual = canonical(indices.chunks_exact(3).map(|face| std::array::from_fn(|corner| std::array::from_fn(|axis| f64::from(positions[face[corner] as usize * 3 + axis])))).collect());
        let wanted = canonical(triangles.iter().map(|face| std::array::from_fn(|corner| std::array::from_fn(|axis| f64::from(face[corner][axis].as_f64().unwrap() as f32)))).collect());
        assert!(close(&json!(actual), &json!(wanted), 1e-4), "{id}: {actual:?} != {wanted:?}");
        assert_eq!(mesh.element_count, triangles.len(), "{id}");
    }
    let elements = |id: &str| {
        let mesh = assembly.meshes.iter().find(|mesh| mesh.id == id).expect(id);
        (mesh.mode, unsigned(&body(&snapshot, mesh)["indices"]))
    };
    assert_eq!(elements("mesh-1-3"), (GltfRenderMode::Lines, vec![0, 1, 2, 3]));
    assert_eq!(elements("mesh-1-4"), (GltfRenderMode::Lines, vec![0, 1, 1, 2, 2, 3, 3, 0]));
    assert_eq!(elements("mesh-1-5"), (GltfRenderMode::Points, vec![0, 1, 2, 3]));
    let quad = assembly.meshes.iter().find(|mesh| mesh.id == "mesh-0-0").unwrap();
    let data = body(&snapshot, quad);
    assert_eq!(floats(&data["uvSets"][0]), vec![0.0, 0.0, 1.0, 0.0, 1.0, 1.0, 0.0, 1.0]);
    assert_eq!(floats(&data["colors"])[..8], [1.0, 0.0, 0.0, 1.0, 0.0, 1.0, 0.0, 1.0]);
    assert_eq!(floats(&data["morphs"][0]["positions"])[6..9], [0.0, 0.0, 3.0]);
    let material: Value = serde_json::from_str(&semio_framework_pack_json::to_json_string(&quad.material)).unwrap();
    for (name, value) in fixture("assembly.json")["expected"]["material"].as_object().unwrap() {
        assert!(close(&material[name], value, 1e-6), "{name}: {} != {value}", material[name]);
    }
    assert_eq!(material["textureCoordinates"]["baseColorTexture"], 1);
    assert_eq!(material["textureSamplers"]["baseColorTexture"], json!({ "wrapS": 33071, "wrapT": 10497, "magFilter": 9728 }));
    assert!(close(&material["textureTransforms"]["baseColorTexture"]["scale"], &json!([2.0, 3.0]), 0.0));
    assert_eq!(material["normalTexture"], "image-0");
    assert_eq!(assembly.images[0].size, Some([1, 1]));
    assert_eq!(assembly.images[0].mime, "image/png");
    for (clip, wanted) in assembly.rig.clips.iter().zip(expected["clips"].as_array().unwrap()) {
        assert_eq!((clip.name.as_str(), clip.channels.len() as u64), (wanted["name"].as_str().unwrap(), wanted["channels"].as_u64().unwrap()));
        assert!((clip.duration - wanted["duration"].as_f64().unwrap()).abs() < 1e-6);
    }
    let (minimum, maximum) = assembly.bounds.expect("bounds");
    assert!(close(&json!([minimum, maximum]), &expected["bounds"], 1e-4), "{minimum:?} {maximum:?}");
    assert_eq!(assembly.rig.lights.iter().map(|light| (light.node, light.kind.as_str())).collect::<Vec<_>>(), vec![(3, "point"), (5, "spot")]);
    assert_eq!(assembly.rig.cameras.iter().map(|camera| (camera.node, camera.kind.as_str())).collect::<Vec<_>>(), vec![(3, "perspective"), (6, "orthographic")]);
    assert_eq!(assembly.rig.bindings.len(), 1);
    assert_eq!(assembly.rig.skins[0].joints, vec![4, 6]);
    assert_eq!(assembly.statistics.triangles, 10);
}

#[test]
fn world_matrices_return_to_local_transforms() {
    let snapshot = document();
    let assembly = assemble(&snapshot, None);
    for instance in &assembly.instances {
        let local = local_from_world(&snapshot, instance.node, instance.matrix).expect("local");
        let node = &snapshot.document.nodes[instance.node];
        let matrix = match local {
            GltfTransform::Matrix { matrix } => matrix,
            GltfTransform::Trs { translation, rotation, scale } => super::transform::compose(translation, rotation, scale),
        };
        assert!(close(&json!(matrix.to_vec()), &json!(super::transform::node_matrix(node).to_vec()), 1e-9), "node {}", instance.node);
    }
    assert_eq!(from_scene(to_scene(super::transform::IDENTITY)), super::transform::IDENTITY);
}

#[test]
fn a_glb_round_trip_assembles_identically() {
    let snapshot = document();
    let glb = encode_glb(&snapshot).expect("encode");
    let again = decode_glb(&glb).expect("decode");
    assert_eq!(assemble(&again, None).instances, assemble(&snapshot, None).instances);
    assert_eq!(assemble(&again, None).meshes, assemble(&snapshot, None).meshes);
}

#[test]
fn glb_refuses_an_incomplete_chunk_header_after_the_bin() {
    let case = fixture("glb-chunks.json");
    let mut snapshot = parse_gltf_document(case["document"].to_string().as_bytes()).expect("json");
    let bin: Vec<u8> = case["bin"].as_array().unwrap().iter().map(|value| value.as_u64().unwrap() as u8).collect();
    snapshot.buffers[0] = bin.clone();
    let glb = encode_glb(&snapshot).expect("encode");
    let mut cursor = GlbChunkCursor::start(&glb).expect("header");
    assert!(!cursor.advance(&glb).expect("JSON chunk"));
    let copied = glb.clone();
    assert!(cursor.advance(&copied).is_err());
    assert!(cursor.advance(&glb).expect("BIN chunk"));
    let ranges = cursor.finish().expect("chunk ranges");
    assert!(!ranges.json.is_empty());
    let stored = &glb[ranges.bin.expect("BIN range")];
    assert_eq!(&stored[..bin.len()], bin.as_slice());
    assert_eq!(decode_glb(&glb).expect("glb").buffers[0], bin);
    for count in case["invalidTrailingHeaderLengths"].as_array().unwrap() {
        let mut malformed = glb.clone();
        malformed.resize(malformed.len() + count.as_u64().unwrap() as usize, 0);
        let size = malformed.len() as u32;
        malformed[8..12].copy_from_slice(&size.to_le_bytes());
        assert!(decode_glb(&malformed).is_err(), "{count} trailing bytes");
    }
}

#[test]
fn glb_enforces_standard_chunk_order_and_ignores_extensions() {
    use crate::standards::v2_0::subsets::any::io::import::GlbChunkError;

    let fixture = fixture("glb-chunks.json");
    for case in fixture["orders"].as_array().unwrap() {
        let chunks = case["chunks"].as_array().unwrap();
        let document = if chunks.iter().any(|chunk| chunk == "BIN") {
            fixture["document"].clone()
        } else {
            json!({"asset": {"version": "2.0"}})
        };
        let mut bytes = b"glTF\x02\0\0\0\0\0\0\0".to_vec();
        for kind in chunks {
            let (kind, mut payload) = match kind.as_str().unwrap() {
                "JSON" => (*b"JSON", document.to_string().into_bytes()),
                "BIN" => (*b"BIN\0", vec![1, 2, 3]),
                "EXTR" => (*b"EXTR", Vec::new()),
                _ => panic!("unknown test chunk kind"),
            };
            let padded = payload.len().next_multiple_of(4);
            payload.resize(padded, if &kind == b"JSON" { b' ' } else { 0 });
            bytes.extend_from_slice(&(padded as u32).to_le_bytes());
            bytes.extend_from_slice(&kind);
            bytes.extend_from_slice(&payload);
        }
        let length = bytes.len() as u32;
        bytes[8..12].copy_from_slice(&length.to_le_bytes());
        let mut cursor = GlbChunkCursor::start(&bytes).unwrap();
        let mut result = cursor.advance(&bytes);
        while result == Ok(false) {
            result = cursor.advance(&bytes);
        }
        match case["error"].as_str() {
            Some("DuplicateJson") => assert_eq!(result, Err(GlbChunkError::DuplicateJson)),
            Some("DuplicateBin") => assert_eq!(result, Err(GlbChunkError::DuplicateBin)),
            Some("BinNotSecond") => assert_eq!(result, Err(GlbChunkError::BinNotSecond)),
            None => {
                assert_eq!(result, Ok(true));
                assert!(cursor.finish().is_ok());
            }
            Some(error) => panic!("unknown test error {error}"),
        }
        assert_eq!(decode_glb(&bytes).is_ok(), case["accepted"].as_bool().unwrap());
    }
}

#[test]
fn glb_layout_reads_only_fixed_headers_from_a_fragmented_member() {
    use crate::standards::v2_0::subsets::any::io::import::{GlbChunkError, GlbLayoutCursor};

    let law = fixture("glb-chunks.json");
    let mut snapshot = parse_gltf_document(law["document"].to_string().as_bytes()).unwrap();
    snapshot.buffers[0] = law["bin"].as_array().unwrap().iter().map(|value| value.as_u64().unwrap() as u8).collect();
    let glb = encode_glb(&snapshot).unwrap();
    let mut contiguous = GlbChunkCursor::start(&glb).unwrap();
    while !contiguous.advance(&glb).unwrap() {}
    let expected = contiguous.finish().unwrap();

    for page_items in law["headerPageItems"].as_array().unwrap() {
        let pages: Vec<_> = glb.chunks(page_items.as_u64().unwrap() as usize).collect();
        let size = page_items.as_u64().unwrap() as usize;
        let byte = |index: usize| pages[index / size][index % size];
        let header = std::array::from_fn(|index| byte(index));
        let mut layout = GlbLayoutCursor::start(header, glb.len()).unwrap();
        let mut read = header.len();
        while let Some(range) = layout.next_header().unwrap() {
            let at = range.start;
            let header = std::array::from_fn(|offset| byte(at + offset));
            assert_eq!(layout.accept_header(at + 1, header), Err(GlbChunkError::SourceChanged));
            layout.accept_header(at, header).unwrap();
            read += header.len();
        }
        let decoded = layout.finish().unwrap();
        assert_eq!(decoded.json, expected.json);
        assert_eq!(decoded.bin, expected.bin);
        assert_eq!(read, 12 + 2 * 8);
        assert!(read < glb.len());
    }
}

#[test]
fn malformed_files_are_refused_or_reported() {
    let defects = fixture("malformed/defects.json");
    let mut failures = Vec::new();
    for defect in defects["fixtures"].as_array().unwrap() {
        let file = defect["file"].as_str().unwrap();
        let bytes = std::fs::read(folder().join("malformed").join(file)).expect(file);
        let result = import_package([(file.to_string(), bytes)]);
        match (defect["expect"].as_str().unwrap(), result) {
            ("refuse", Err(finding)) => {
                let code = defect["code"].as_str().unwrap();
                if finding.code != code {
                    failures.push(format!("{file}: expected refusal {code}, got {}", finding.code));
                }
            }
            ("finding", Ok(snapshot)) => {
                let assembly = exercise(&snapshot);
                let code = defect["code"].as_str().unwrap();
                if !assembly.findings.iter().any(|finding| finding.code == code && finding.severity == GltfSeverity::Error) {
                    failures.push(format!("{file}: no {code} in {:?}", assembly.findings.iter().map(|finding| finding.code).collect::<Vec<_>>()));
                }
            }
            (expect, result) => failures.push(format!("{file}: expected {expect}, got {:?}", result.map(|_| "a snapshot"))),
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn damaged_bytes_never_panic() {
    let glb = encode_glb(&document()).expect("encode");
    let mut state = 1u64;
    for _ in 0..3000 {
        let mut broken = glb.clone();
        for _ in 0..3 {
            state = state.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1);
            let at = (state >> 33) as usize % broken.len();
            broken[at] = match state % 4 {
                0 => b'9',
                1 => b'-',
                2 => broken[at].wrapping_add(1),
                _ => 0xff,
            };
        }
        if let Ok(snapshot) = decode_glb(&broken) {
            exercise(&snapshot);
        }
    }
}

#[test]
fn packages_resolve_their_files_and_refuse_to_leave_themselves() {
    let png = decode_data_uri(fixture("assembly.json")["document"]["images"][0]["uri"].as_str().unwrap()).unwrap();
    let positions: Vec<u8> = [0.0f32, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0, 0.0].iter().flat_map(|value| value.to_le_bytes()).collect();
    let gltf = |buffer: &str| {
        json!({ "asset": { "version": "2.0" }, "scene": 0, "scenes": [{ "nodes": [0] }], "nodes": [{ "mesh": 0 }],
            "meshes": [{ "primitives": [{ "attributes": { "POSITION": 0 } }] }],
            "accessors": [{ "bufferView": 0, "componentType": 5126, "count": 3, "type": "VEC3", "min": [0, 0, 0], "max": [1, 1, 0] }],
            "bufferViews": [{ "buffer": 0, "byteLength": 36 }], "buffers": [{ "byteLength": 36, "uri": buffer }],
            "images": [{ "uri": "../textures/pixel%20one.png" }] })
        .to_string()
        .into_bytes()
    };
    let files = |buffer: &str| vec![("model/scene.gltf".to_string(), gltf(buffer)), ("model/data.bin".to_string(), positions.clone()), ("textures/pixel one.png".to_string(), png.clone())];
    let input = files("./data.bin");
    let allocation = input[1].1.as_ptr();
    let snapshot = import_package(input).expect("files");
    assert_eq!(snapshot.buffers[0], positions);
    assert_eq!(snapshot.buffers[0].as_ptr(), allocation);
    assert!(snapshot.document.buffers[0].uri.is_none());
    assert_eq!(exercise(&snapshot).images[0].byte_length, png.len());
    assert_eq!(decode_glb(&encode_glb(&snapshot).unwrap()).unwrap().buffers[0], positions);

    let mut writer = semio_framework_deflate::zip_archive::ZipWriter::new();
    writer.add("model/", &[]).unwrap();
    writer.add("model/./", &[]).unwrap();
    for (name, bytes) in files("data.bin") {
        writer.add(&name, &bytes).unwrap();
    }
    let zipped = import_package([("model.zip".to_string(), writer.finish().unwrap())]).expect("zip");
    assert_eq!(zipped, snapshot);
    assert_eq!(import_package(files(r".\data.bin")).expect("Windows separators"), snapshot);

    for outside in ["../../secret.bin", "/etc/passwd", "%2e%2e/%2e%2e/secret.bin", r"..\..\secret.bin"] {
        assert_eq!(import_package(files(outside)).map(|_| ()).map_err(|finding| finding.code), Err("package-unsafe-path"), "{outside}");
    }
    assert_eq!(import_package([("../a.gltf".to_string(), gltf("a.bin"))]).map(|_| ()).map_err(|finding| finding.code), Err("package-unsafe-path"));
    let missing = import_package(files("other.bin")).expect("opens");
    assert!(exercise(&missing).findings.iter().any(|finding| finding.code == "unresolved-uri"));
}

#[test]
fn package_zip_limits_central_records_before_expanding_entries() {
    let fixture = fixture("package-zip-limit.json");
    for case in fixture["cases"].as_array().unwrap() {
        let directories = case["directories"].as_u64().unwrap();
        let mut writer = semio_framework_deflate::zip_archive::ZipWriter::new();
        for index in 0..directories {
            writer.add(&format!("directory-{index}/"), &[]).unwrap();
        }
        writer.add(fixture["manifest"].as_str().unwrap(), fixture["document"].to_string().as_bytes()).unwrap();
        let result = import_package([("model.zip".into(), writer.finish().unwrap())]);
        if case["accepted"].as_bool().unwrap() {
            assert!(result.is_ok());
        } else {
            assert_eq!(result.map(|_| ()).map_err(|finding| finding.code), Err("package-too-large"));
        }
    }
}

#[test]
fn package_zip_rejects_oversized_total_before_reading_members() {
    let fixture = fixture("package-zip-limit.json");
    let mut writer = semio_framework_deflate::zip_archive::ZipWriter::new();
    writer.add("a.bin", b"a").unwrap();
    writer.add("b.bin", b"b").unwrap();
    let mut archive = writer.finish().unwrap();
    let end = archive.len() - 22;
    let mut entry = u32::from_le_bytes(archive[end + 16..end + 20].try_into().unwrap()) as usize;
    for (index, size) in fixture["oversizedDeclaredBytes"].as_array().unwrap().iter().enumerate() {
        archive[entry + 24..entry + 28].copy_from_slice(&(size.as_u64().unwrap() as u32).to_le_bytes());
        if index == 0 { archive[entry + 16..entry + 20].fill(0); }
        let name = u16::from_le_bytes(archive[entry + 28..entry + 30].try_into().unwrap()) as usize;
        let extra = u16::from_le_bytes(archive[entry + 30..entry + 32].try_into().unwrap()) as usize;
        let comment = u16::from_le_bytes(archive[entry + 32..entry + 34].try_into().unwrap()) as usize;
        entry += 46 + name + extra + comment;
    }
    let result = import_package([("model.zip".into(), archive)]);
    assert_eq!(result.map(|_| ()).map_err(|finding| finding.code), Err("package-too-large"));
}

#[test]
fn camera_package_preserves_present_null_and_ordered_metadata() {
    use crate::standards::v2_0::subsets::any::io::export::serialize_gltf_document;
    use crate::standards::v2_0::subsets::any::schema::snapshot::{GltfCameraProjection, GltfJson};

    let path = folder().join("camera-package.gltf");
    let snapshot = import_package([("camera.gltf".into(), std::fs::read(path).unwrap())]).expect("camera package");
    let cameras = &snapshot.document.cameras;
    assert_eq!(cameras[0].extras, Some(GltfJson::Null));
    assert!(matches!(&cameras[0].projection, GltfCameraProjection::Perspective(camera) if camera.extras == Some(GltfJson::Null)));
    assert!(cameras[1].extensions.is_none());
    assert!(matches!(&cameras[1].extras, Some(GltfJson::Object(entries)) if entries.iter().map(|(key, _)| key.as_str()).eq(["z", "a"])));
    let text = serialize_gltf_document(&snapshot);
    let encoded: Value = serde_json::from_slice(text.as_ref()).unwrap();
    assert_eq!(encoded["cameras"][0].as_object().unwrap().get("extras"), Some(&Value::Null));
    assert_eq!(encoded["cameras"][0]["perspective"].as_object().unwrap().get("extras"), Some(&Value::Null));
}

#[test]
fn package_sidecar_storage_moves_to_its_last_buffer_reference() {
    let case = fixture("package-buffers.json");
    let bytes: Vec<u8> = case["positions"].as_array().unwrap().iter().flat_map(|value| (value.as_f64().unwrap() as f32).to_le_bytes()).collect();
    let expected = bytes.clone();
    let allocation = bytes.as_ptr();
    let files = [
        (case["manifest"].as_str().unwrap().into(), case["document"].to_string().into_bytes()),
        (case["sidecar"].as_str().unwrap().into(), bytes),
    ];
    let snapshot = import_package(files).expect("package opens");
    assert_eq!(snapshot.buffers, [expected.clone(), expected]);
    assert_eq!(snapshot.buffers[1].as_ptr(), allocation);
    assert!(snapshot.document.buffers.iter().all(|buffer| buffer.uri.is_none()));
}

#[test]
fn compressed_views_percent_data_uris_and_webp_images_are_read() {
    let cases = fixture("meshopt.json");
    let case = cases["cases"].as_array().unwrap().iter().find(|case| case["name"] == "indices-grid-2").unwrap().clone();
    let encoded = b64_decode(case["encoded"].as_str().unwrap()).unwrap();
    let count = case["count"].as_u64().unwrap();
    let webp = b"RIFF\x1a\x00\x00\x00WEBPVP8X\x0a\x00\x00\x00\x00\x00\x00\x00\x03\x00\x00\x01\x00\x00";
    let text = json!({ "asset": { "version": "2.0" }, "extensionsUsed": ["EXT_meshopt_compression"], "extensionsRequired": ["EXT_meshopt_compression"],
        "accessors": [{ "bufferView": 0, "componentType": 5123, "count": count, "type": "SCALAR" }],
        "bufferViews": [{ "buffer": 1, "byteLength": count * 2, "extensions": { "EXT_meshopt_compression": { "buffer": 0, "byteLength": encoded.len(), "byteStride": 2, "count": count, "mode": "INDICES" } } }],
        "buffers": [{ "byteLength": encoded.len(), "uri": format!("data:application/octet-stream;base64,{}", b64_encode(&encoded)) }, { "byteLength": count * 2, "extensions": { "EXT_meshopt_compression": { "fallback": true } } }],
        "images": [{ "uri": format!("data:image/webp;base64,{}", b64_encode(webp)) }] });
    let snapshot = parse_gltf_document(text.to_string().as_bytes()).expect("parse");
    let decoded = crate::standards::v2_0::subsets::any::io::decode_indices(&snapshot.document, &snapshot.buffers, 0).expect("indices");
    let expected: Vec<u32> = b64_decode(case["decoded"].as_str().unwrap()).unwrap().chunks_exact(2).map(|word| u32::from(u16::from_le_bytes([word[0], word[1]]))).collect();
    assert_eq!(decoded, expected);
    let assembly = exercise(&snapshot);
    assert_eq!((assembly.images[0].mime.as_str(), assembly.images[0].size), ("image/webp", Some([4, 2])));
    assert!(assembly.findings.iter().all(|finding| finding.severity != GltfSeverity::Error), "{:?}", assembly.findings);
    assert_eq!(decode_data_uri("data:text/plain,a%00b%ff").unwrap(), vec![b'a', 0, b'b', 0xff]);
    assert!(decode_data_uri("data:,%4").is_err());
}

#[test]
fn optional_meshopt_uses_real_core_bytes_when_compressed_input_fails() {
    use crate::standards::v2_0::subsets::any::io::GltfViewBytes;
    let law = fixture("meshopt-fallback.json");
    let mut snapshot = parse_gltf_document(law["document"].to_string().as_bytes()).unwrap();
    let core = snapshot.buffers[0].clone();
    let valid = view_bytes(&snapshot.document, &snapshot.buffers, 0).unwrap();
    assert!(matches!(&valid, GltfViewBytes::Decoded(_)));
    assert_eq!(&*valid, core);
    let mut mismatch = snapshot.clone();
    mismatch.document.buffer_views[0].byte_length = 32;
    assert_eq!(&*view_bytes(&mismatch.document, &mismatch.buffers, 0).unwrap(), &core[..32]);
    mismatch.document.extensions_required.push("EXT_meshopt_compression".into());
    assert!(view_bytes(&mismatch.document, &mismatch.buffers, 0).is_err());
    snapshot.buffers[1] = serde_json::from_value(law["corrupt"].clone()).unwrap();
    let original = snapshot.clone();
    let fallback = view_bytes(&snapshot.document, &snapshot.buffers, 0).unwrap();
    assert!(matches!(&fallback, GltfViewBytes::Stored(_)));
    assert_eq!(&*fallback, core);
    let assembly = exercise(&snapshot);
    assert_eq!(assembly.meshes.len(), 1);
    let expected: Vec<f32> = serde_json::from_value(law["positions"].clone()).unwrap();
    assert_eq!(floats(&body(&snapshot, &assembly.meshes[0])["positions"]), expected);
    assert_eq!(snapshot, original);
    let key = assembly.meshes[0].key.clone();
    snapshot.buffers[0][0] ^= 1;
    let changed = exercise(&snapshot);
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
fn scene_reader_keeps_document_budgets_isolated() {
    let law = fixture("meshopt-fallback.json");
    let budget = fixture("meshopt-budget.json");
    let normal = parse_gltf_document(law["document"].to_string().as_bytes()).unwrap();
    let reader = GltfReadContext::new(&normal.document);
    let mut findings = Vec::new();
    validate::validate(&reader, &normal, &mut findings);
    for _ in 0..8 { assert!(view_bytes_with(&reader, &normal.buffers, 0).is_ok()); }
    let mut over = law["document"].clone();
    let mut extra = over["bufferViews"][0].clone();
    extra["extensions"]["EXT_meshopt_compression"]["count"] = budget["extraCount"].clone();
    extra["extensions"]["EXT_meshopt_compression"]["byteStride"] = budget["extraStride"].clone();
    over["bufferViews"].as_array_mut().unwrap().push(extra);
    let oversized = parse_gltf_document(over.to_string().as_bytes()).unwrap();
    let other = GltfReadContext::new(&oversized.document);
    assert!(matches!(view_bytes_with(&other, &oversized.buffers, 0).unwrap(), crate::standards::v2_0::subsets::any::io::GltfViewBytes::Stored(_)));
    assert!(matches!(view_bytes_with(&reader, &normal.buffers, 0).unwrap(), crate::standards::v2_0::subsets::any::io::GltfViewBytes::Decoded(_)));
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
        let mut broken = valid.clone();
        let extension = broken["bufferViews"][0]["extensions"]["EXT_meshopt_compression"].as_object_mut().unwrap();
        if field == "filter" { extension.insert(field.into(), case["value"].clone()); } else { extension.remove(field); }
        let (mut original, mut fallback) = (parse_gltf_document(valid.to_string().as_bytes()).unwrap(), parse_gltf_document(broken.to_string().as_bytes()).unwrap());
        let core = if field == "buffer" { 1 } else { 0 };
        let replacement = (law["fallbackFirstFloat"].as_f64().unwrap() as f32).to_le_bytes();
        original.buffers[core][..4].copy_from_slice(&replacement);
        fallback.buffers[core][..4].copy_from_slice(&replacement);
        assert_ne!(&*view_bytes(&original.document, &original.buffers, 0).unwrap(), &*view_bytes(&fallback.document, &fallback.buffers, 0).unwrap());
        assert_ne!(assemble(&original, None).meshes[0].key, assemble(&fallback, None).meshes[0].key, "{field}");
    }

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
    use crate::standards::v2_0::subsets::any::io::{GltfViewBytes, MAX_DECODED_VIEW_BYTES, declared_decoded_view_bytes};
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
    let finding = |snapshot: &GltfSnapshot| exercise(snapshot).findings.iter().any(|finding| finding.code == "compressed-data-too-large");
    assert!(!finding(&snapshot));
    assert_eq!(exercise(&snapshot).meshes.len(), 1);
    snapshot.buffers[0].clear();
    assert!(finding(&snapshot));
    assert!(exercise(&snapshot).findings.iter().any(|finding| finding.code == "invalid-data-uri"));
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
fn broken_draco_geometry_is_named_and_kept() {
    let text = json!({ "asset": { "version": "2.0" }, "extensionsUsed": ["KHR_draco_mesh_compression"], "extensionsRequired": ["KHR_draco_mesh_compression"], "scene": 0, "scenes": [{ "nodes": [0] }], "nodes": [{ "mesh": 0 }],
        "meshes": [{ "primitives": [{ "attributes": { "POSITION": 0 }, "extensions": { "KHR_draco_mesh_compression": { "bufferView": 0, "attributes": { "POSITION": 0 } } } }] }],
        "accessors": [{ "componentType": 5126, "count": 3, "type": "VEC3", "min": [0, 0, 0], "max": [1, 1, 0] }],
        "bufferViews": [{ "buffer": 0, "byteLength": 4 }], "buffers": [{ "byteLength": 4, "uri": "data:application/octet-stream;base64,RFJBQw==" }] });
    let snapshot = parse_gltf_document(text.to_string().as_bytes()).expect("parse");
    let assembly = exercise(&snapshot);
    assert!(assembly.meshes.is_empty() && assembly.instances.is_empty());
    assert!(assembly.findings.iter().any(|finding| finding.code == "invalid-draco" && finding.severity == GltfSeverity::Error));
    let saved = decode_glb(&encode_glb(&snapshot).unwrap()).unwrap();
    assert_eq!(saved.document, snapshot.document);
    assert_eq!(saved.buffers, snapshot.buffers);
}

#[test]
fn draco_geometry_draws_as_the_reference_decodes_it() {
    let fixtures = fixture("../../../🐉️draco/🧪️tests/🧫️fixtures/draco.json");
    let case = fixtures["cases"].as_array().unwrap().iter().find(|case| case["name"] == "cube-edgebreaker-3").expect("case");
    let (points, corners) = (case["points"].as_u64().unwrap(), case["triangles"].as_u64().unwrap() * 3);
    let stream = case["draco"].as_str().unwrap();
    let length = b64_decode(stream).unwrap().len();
    let ids = &case["attributes"];
    let document = |declared: u64| {
        let text = json!({ "asset": { "version": "2.0" }, "extensionsUsed": ["KHR_draco_mesh_compression"], "extensionsRequired": ["KHR_draco_mesh_compression"], "scene": 0, "scenes": [{ "nodes": [0] }], "nodes": [{ "mesh": 0 }],
            "meshes": [{ "primitives": [{ "attributes": { "POSITION": 0, "NORMAL": 1, "TEXCOORD_0": 2 }, "indices": 3, "extensions": { "KHR_draco_mesh_compression": { "bufferView": 0, "attributes": { "POSITION": ids[0]["id"], "NORMAL": ids[1]["id"], "TEXCOORD_0": ids[2]["id"] } } } }] }],
            "accessors": [{ "componentType": 5126, "count": declared, "type": "VEC3", "min": [0, 0, 0], "max": [1, 1, 1] }, { "componentType": 5126, "count": declared, "type": "VEC3" }, { "componentType": 5126, "count": declared, "type": "VEC2" }, { "componentType": 5125, "count": corners, "type": "SCALAR" }],
            "bufferViews": [{ "buffer": 0, "byteLength": length }], "buffers": [{ "byteLength": length, "uri": format!("data:application/octet-stream;base64,{stream}") }] });
        parse_gltf_document(text.to_string().as_bytes()).expect("parse")
    };
    let snapshot = document(points);
    let assembly = exercise(&snapshot);
    assert!(assembly.findings.iter().all(|finding| finding.severity != GltfSeverity::Error), "{:?}", assembly.findings);
    assert_eq!((assembly.meshes.len(), assembly.meshes[0].vertex_count as u64, assembly.meshes[0].element_count as u64), (1, points, corners / 3));
    let drawn = body(&snapshot, &assembly.meshes[0]);
    for (member, expected) in [("positions", &ids[0]), ("normals", &ids[1]), ("uvs", &ids[2])] {
        let hash = floats(&drawn[member]).iter().flat_map(|value| value.to_le_bytes()).fold(0xcbf2_9ce4_8422_2325u64, |hash, byte| (hash ^ u64::from(byte)).wrapping_mul(0x100_0000_01b3));
        assert_eq!(expected["fnv1a"].as_str().unwrap(), format!("{hash:016x}"), "{member}");
    }
    assert_eq!(unsigned(&drawn["indices"]).len() as u64, corners);
    let saved = decode_glb(&encode_glb(&snapshot).unwrap()).unwrap();
    assert_eq!((&saved.document, &saved.buffers), (&snapshot.document, &snapshot.buffers));
    let mismatched = exercise(&document(points + 1));
    assert!(mismatched.meshes.is_empty() && mismatched.findings.iter().any(|finding| finding.code == "invalid-draco"), "{:?}", mismatched.findings);
}

#[test]
fn draco_render_key_tracks_semantic_attribute_ids() {
    let law = fixture("draco-render-key.json");
    let streams = fixture("../../../🐉️draco/🧪️tests/🧫️fixtures/draco.json");
    let stream = streams["cases"].as_array().unwrap().iter().find(|case| case["name"] == law["source"]).unwrap();
    let encoded = stream["draco"].as_str().unwrap();
    let length = b64_decode(encoded).unwrap().len();
    let mut keys = Vec::new();
    let mut positions = Vec::new();
    for case in law["cases"].as_array().unwrap() {
        let document = json!({"asset":{"version":"2.0"},"extensionsUsed":["KHR_draco_mesh_compression"],"extensionsRequired":["KHR_draco_mesh_compression"],
            "buffers":[{"byteLength":length,"uri":format!("data:application/octet-stream;base64,{encoded}")}],"bufferViews":[{"buffer":0,"byteLength":length}],
            "accessors":[{"componentType":5126,"count":stream["points"],"type":"VEC3","min":case["min"],"max":case["max"]},{"componentType":5125,"count":stream["triangles"].as_u64().unwrap()*3,"type":"SCALAR"}],
            "meshes":[{"primitives":[{"attributes":{"POSITION":0},"indices":1,"extensions":{"KHR_draco_mesh_compression":{"bufferView":0,"attributes":{"POSITION":case["id"]}}}}]}],
            "nodes":[{"mesh":0}],"scenes":[{"nodes":[0]}],"scene":0});
        let snapshot = parse_gltf_document(document.to_string().as_bytes()).unwrap();
        let scene = assemble(&snapshot, None);
        assert_eq!(scene.meshes.len(), 1, "{:?}", scene.findings);
        keys.push(scene.meshes[0].key.clone());
        positions.push(body(&snapshot, &scene.meshes[0])["positions"].clone());
    }
    assert_ne!(positions[0], positions[1]);
    assert_ne!(keys[0], keys[1]);
}

#[test]
fn draco_accessors_must_have_the_component_type_of_the_stream() {
    let fixtures = fixture("../../../🐉️draco/🧪️tests/🧫️fixtures/types.json");
    for case in fixtures["cases"].as_array().unwrap() {
        let (stream, points, corners, ids) = (case["draco"].as_str().unwrap(), &case["points"], &case["corners"], &case["ids"]);
        let length = b64_decode(stream).unwrap().len();
        let mut colour = fixtures["accessor"].clone();
        colour["count"] = points.clone();
        let text = json!({ "asset": { "version": "2.0" }, "extensionsUsed": ["KHR_draco_mesh_compression"], "extensionsRequired": ["KHR_draco_mesh_compression"], "scene": 0, "scenes": [{ "nodes": [0] }], "nodes": [{ "mesh": 0 }],
            "meshes": [{ "primitives": [{ "attributes": { "POSITION": 0, "COLOR_0": 1 }, "indices": 2, "extensions": { "KHR_draco_mesh_compression": { "bufferView": 0, "attributes": { "POSITION": ids[0], "COLOR_0": ids[1] } } } }] }],
            "accessors": [{ "componentType": 5126, "count": points, "type": "VEC3", "min": [0, 0, 0], "max": [1, 1, 0] }, colour, { "componentType": 5125, "count": corners, "type": "SCALAR" }],
            "bufferViews": [{ "buffer": 0, "byteLength": length }], "buffers": [{ "byteLength": length, "uri": format!("data:application/octet-stream;base64,{stream}") }] });
        let snapshot = parse_gltf_document(text.to_string().as_bytes()).expect("parse");
        let assembly = exercise(&snapshot);
        if case["refused"].as_bool().unwrap() {
            assert!(assembly.meshes.is_empty() && assembly.findings.iter().any(|finding| finding.code == "invalid-draco"), "{:?}", assembly.findings);
        } else {
            let expected: Vec<f32> = case["colours"].as_array().unwrap().iter().map(|value| value.as_f64().unwrap() as f32).collect();
            assert_eq!(floats(&body(&snapshot, &assembly.meshes[0])["colors"]), expected);
        }
    }
}

#[test]
fn hostile_counts_and_shared_nodes_stay_cheap() {
    let children: Vec<usize> = (1..40).collect();
    let mut nodes: Vec<Value> = (0..40).map(|_| json!({ "children": children, "mesh": 0 })).collect();
    nodes[39] = json!({ "mesh": 0 });
    let text = json!({ "asset": { "version": "2.0" }, "nodes": nodes, "scenes": [{ "nodes": [0] }], "meshes": [{ "primitives": [{ "attributes": { "POSITION": 0 } }] }],
        "accessors": [{ "componentType": 5126, "count": 1_000_000_000_000u64, "type": "MAT4" }] });
    let snapshot = parse_gltf_document(text.to_string().as_bytes()).expect("parse");
    let assembly = exercise(&snapshot);
    assert!(assembly.instances.is_empty());
    assert!(crate::standards::v2_0::subsets::any::io::decode_accessor(&snapshot.document, &snapshot.buffers, 0).is_err());
}

#[test]
fn example_models_assemble_to_their_expected_facts() {
    let examples = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../📚️examples");
    let mut checked = 0;
    for folder in std::fs::read_dir(&examples).expect("examples").flatten() {
        let Ok(assets) = std::fs::read_dir(folder.path().join("🖼️assets")) else { continue };
        for path in assets.flatten().map(|entry| entry.path()).filter(|path| path.to_string_lossy().ends_with(".expected.json")) {
            let expected: Value = serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
            let name = expected["id"].as_str().unwrap().to_string();
            let model = PathBuf::from(path.to_string_lossy().replace(".expected.json", ".glb"));
            let snapshot = decode_glb(&std::fs::read(model).unwrap()).expect(&name);
            let assembly = exercise(&snapshot);
            assert!(assembly.findings.iter().all(|finding| finding.severity != GltfSeverity::Error), "{name}: {:?}", assembly.findings);
            let statistics = &assembly.statistics;
            for (key, actual) in [("nodes", statistics.nodes), ("meshes", statistics.meshes), ("primitives", statistics.primitives), ("materials", statistics.materials), ("textures", statistics.textures), ("skins", statistics.skins)] {
                assert_eq!(expected[key].as_u64().unwrap() as usize, actual, "{name} {key}");
            }
            let clips: Vec<Value> = assembly.rig.clips.iter().map(|clip| json!({ "name": clip.name, "channels": clip.channels.len() })).collect();
            assert_eq!(json!(clips), expected["animations"], "{name}");
            let mut lights: Vec<&str> = assembly.rig.lights.iter().map(|light| light.kind.as_str()).collect();
            lights.sort_unstable();
            assert_eq!(json!(lights), expected["lights"], "{name}");
            let cameras: Vec<Value> = assembly.rig.cameras.iter().map(|camera| json!({ "name": camera.name, "type": camera.kind })).collect();
            assert_eq!(json!(cameras), expected["cameras"], "{name}");
            checked += 1;
        }
    }
    assert!(checked >= 5, "{checked}");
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

#[test]
fn texture_coordinate_sets_and_skin_joints_keep_their_positions() {
    let positions: Vec<u8> = [0.0f32, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.5, 0.5, 0.25, 0.25, 0.75, 0.75].iter().flat_map(|value| value.to_le_bytes()).collect();
    let text = json!({ "asset": { "version": "2.0" }, "scene": 0, "scenes": [{ "nodes": [0, 1] }],
        "nodes": [{ "mesh": 0, "skin": 0 }, { "mesh": 0, "skin": 1 }],
        "skins": [{ "joints": [0, 99] }, { "joints": [1] }],
        "meshes": [{ "primitives": [{ "attributes": { "POSITION": 0, "TEXCOORD_0": 1, "TEXCOORD_1": 2, "TEXCOORD_2": 1, "JOINTS_0": 3, "WEIGHTS_0": 3 } }] }],
        "accessors": [{ "bufferView": 0, "componentType": 5126, "count": 3, "type": "VEC3", "min": [0, 0, 0], "max": [1, 1, 0] },
            { "bufferView": 0, "byteOffset": 36, "componentType": 5126, "count": 3, "type": "VEC2" },
            { "bufferView": 7, "componentType": 5126, "count": 3, "type": "VEC2" },
            { "componentType": 5121, "count": 3, "type": "VEC4" }],
        "bufferViews": [{ "buffer": 0, "byteLength": 60 }],
        "buffers": [{ "byteLength": 60, "uri": format!("data:application/octet-stream;base64,{}", b64_encode(&positions)) }] });
    let snapshot = parse_gltf_document(text.to_string().as_bytes()).expect("parse");
    let assembly = exercise(&snapshot);
    let data = body(&snapshot, &assembly.meshes[0]);
    assert_eq!(floats(&data["uvSets"][0]), vec![0.0; 6]);
    assert_eq!(floats(&data["uvSets"][1]), floats(&data["uvs"]));
    assert!(assembly.findings.iter().any(|finding| finding.code == "unreadable-attribute" && finding.pointer.ends_with("TEXCOORD_1")));
    assert!(assembly.findings.iter().any(|finding| finding.code == "invalid-skin" && finding.pointer == "/skins/0/joints"));
    assert_eq!(assembly.rig.skins.iter().map(|skin| skin.joints.clone()).collect::<Vec<_>>(), vec![vec![1]]);
    assert_eq!(assembly.rig.bindings.iter().map(|binding| (binding.node, binding.skin)).collect::<Vec<_>>(), vec![(1, 0)]);
}

#[test]
fn extension_textures_variants_pointers_and_second_joint_sets_are_carried() {
    let png = fixture("assembly.json")["document"]["images"][0]["uri"].clone();
    let weights: Vec<u8> = [[0.1f32, 0.2, 0.05, 0.05], [0.3, 0.25, 0.03, 0.02]].iter().flat_map(|set| [set; 3]).flatten().flat_map(|value| value.to_le_bytes()).collect();
    let extension = |slot: &str| json!({ slot: { "index": 0, "texCoord": 1, "extensions": { "KHR_texture_transform": { "offset": [0.5, 0] } } } });
    let mut extensions = serde_json::Map::new();
    for (name, slots) in [("clearcoat", vec!["clearcoatTexture", "clearcoatRoughnessTexture", "clearcoatNormalTexture"]), ("sheen", vec!["sheenColorTexture", "sheenRoughnessTexture"]), ("transmission", vec!["transmissionTexture"]), ("volume", vec!["thicknessTexture"]),
        ("specular", vec!["specularTexture", "specularColorTexture"]), ("iridescence", vec!["iridescenceTexture", "iridescenceThicknessTexture"]), ("anisotropy", vec!["anisotropyTexture"])] {
        let members: serde_json::Map<String, Value> = slots.iter().flat_map(|slot| extension(slot).as_object().unwrap().clone()).collect();
        extensions.insert(format!("KHR_materials_{name}"), Value::Object(members));
    }
    let text = json!({ "asset": { "version": "2.0" }, "extensionsUsed": ["KHR_materials_variants", "KHR_animation_pointer"],
        "extensions": { "KHR_materials_variants": { "variants": [{ "name": "plain" }, { "name": "rich" }] } },
        "scene": 0, "scenes": [{ "nodes": [0] }], "nodes": [{ "mesh": 0 }],
        "meshes": [{ "primitives": [{ "attributes": { "POSITION": 0, "TEXCOORD_0": 1, "TEXCOORD_1": 1, "JOINTS_0": 2, "WEIGHTS_0": 3, "JOINTS_1": 4, "WEIGHTS_1": 5 }, "material": 0,
            "extensions": { "KHR_materials_variants": { "mappings": [{ "material": 1, "variants": [1] }] } } }] }],
        "materials": [{}, { "name": "rich", "extensions": extensions }],
        "textures": [{ "source": 0 }], "images": [{ "uri": png }],
        "animations": [{ "name": "Glow", "samplers": [{ "input": 6, "output": 6 }], "channels": [{ "sampler": 0, "target": { "path": "pointer", "extensions": { "KHR_animation_pointer": { "pointer": "/materials/0/emissiveFactor" } } } }] }],
        "accessors": [{ "componentType": 5126, "count": 3, "type": "VEC3", "min": [0, 0, 0], "max": [0, 0, 0] }, { "componentType": 5126, "count": 3, "type": "VEC2" }, { "componentType": 5121, "count": 3, "type": "VEC4" },
            { "bufferView": 0, "componentType": 5126, "count": 3, "type": "VEC4" }, { "componentType": 5121, "count": 3, "type": "VEC4" }, { "bufferView": 1, "componentType": 5126, "count": 3, "type": "VEC4" }, { "componentType": 5126, "count": 1, "type": "SCALAR" }],
        "bufferViews": [{ "buffer": 0, "byteLength": 48 }, { "buffer": 0, "byteOffset": 48, "byteLength": 48 }],
        "buffers": [{ "byteLength": 96, "uri": format!("data:application/octet-stream;base64,{}", b64_encode(&weights)) }] });
    let snapshot = parse_gltf_document(text.to_string().as_bytes()).expect("parse");
    assert_eq!(parse_gltf_document(&crate::standards::v2_0::subsets::any::io::export::serialize_gltf_document(&snapshot)).expect("again").document, snapshot.document);
    let assembly = exercise(&snapshot);
    let data = body(&snapshot, &assembly.meshes[0]);
    let kept = floats(&data["weights"]);
    assert!(close(&json!(kept[..4]), &json!([0.3 / 0.85, 0.25 / 0.85, 0.2 / 0.85, 0.1 / 0.85]), 1e-6), "{kept:?}");
    assert!(assembly.findings.iter().any(|finding| finding.code == "joint-influences-reduced" && finding.severity == GltfSeverity::Info));
    assert!(assembly.findings.iter().any(|finding| finding.code == "unsupported-animation-pointer" && finding.severity == GltfSeverity::Info));
    assert!(assembly.rig.clips.is_empty());
    assert_eq!(assembly.rig.variants.iter().map(|variant| (variant.name.as_str(), variant.materials.len())).collect::<Vec<_>>(), vec![("plain", 0), ("rich", 1)]);
    let shown = &assembly.rig.variants[1].materials[0];
    assert_eq!(shown.mesh_id, "mesh-0-0");
    let material: Value = serde_json::from_str(&semio_framework_pack_json::to_json_string(&shown.material)).unwrap();
    for slot in ["clearcoatTexture", "clearcoatRoughnessTexture", "clearcoatNormalTexture", "sheenColorTexture", "sheenRoughnessTexture", "transmissionTexture", "thicknessTexture", "specularTexture", "specularColorTexture", "iridescenceTexture", "iridescenceThicknessTexture", "anisotropyTexture"] {
        assert_eq!(material[slot], "image-0", "{slot}");
        assert_eq!(material["textureCoordinates"][slot], 1, "{slot}");
        assert!(close(&material["textureTransforms"][slot]["offset"], &json!([0.5, 0.0]), 0.0), "{slot}");
    }
}

#[test]
fn values_gltf_does_not_allow_are_reported_and_never_panic() {
    let case = fixture("values.json");
    let snapshot = parse_gltf_document(case["document"].to_string().as_bytes()).unwrap();
    let findings = exercise(&snapshot).findings;
    for expected in case["expected"].as_array().unwrap() {
        let (code, pointer) = (expected[0].as_str().unwrap(), expected[1].as_str().unwrap());
        assert!(findings.iter().any(|finding| finding.code == code && finding.pointer == pointer), "{code} {pointer}");
    }
}

#[test]
fn packages_refuse_ambiguous_normalized_paths_and_too_many_files() {
    let document = br#"{"asset":{"version":"2.0"}}"#.to_vec();
    let files = vec![("model.gltf".into(), document.clone()), ("data.bin".into(), vec![1]), ("./data.bin".into(), vec![2])];
    assert_eq!(import_package(files).map(|_| ()).map_err(|finding| finding.code), Err("package-duplicate-path"));
    let mut writer = semio_framework_deflate::zip_archive::ZipWriter::new();
    writer.add("model.gltf", &document).unwrap();
    writer.add("data.bin", &[1]).unwrap();
    let files = vec![("model.zip".into(), writer.finish().unwrap()), ("./data.bin".into(), vec![2])];
    assert_eq!(import_package(files).map(|_| ()).map_err(|finding| finding.code), Err("package-duplicate-path"));
    let files: Vec<_> = (0..4097).map(|i| (format!("file-{i}.bin"), Vec::new())).collect();
    assert_eq!(import_package(files).map(|_| ()).map_err(|finding| finding.code), Err("package-too-large"));
}


#[test]
fn a_basisu_texture_is_bound_and_its_body_is_the_png_of_the_reference_pixels() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../🧱️ktx2/🧪️tests/🧫️fixtures/ktx2.json")).unwrap();
    let entry = fixture["textures"].as_array().unwrap().iter().find(|entry| entry["name"] == "etc1s-uneven-alpha").unwrap();
    let mut document = self::fixture("assembly.json")["document"].clone();
    document["images"] = json!([{ "uri": format!("data:image/ktx2;base64,{}", entry["ktx2"].as_str().unwrap()) }]);
    document["textures"][0] = json!({ "extensions": { "KHR_texture_basisu": { "source": 0 } } });
    document["extensionsUsed"].as_array_mut().unwrap().push(json!("KHR_texture_basisu"));
    document["extensionsRequired"] = json!(["KHR_texture_basisu"]);
    let snapshot = parse_gltf_document(document.to_string().as_bytes()).unwrap();
    let assembly = assemble(&snapshot, None);
    assert!(assembly.findings.iter().all(|finding| !["unsupported-required-extension", "unsupported-ktx2", "unreadable-image", "texture-unavailable"].contains(&finding.code)), "{:?}", assembly.findings.iter().map(|finding| finding.code).collect::<Vec<_>>());
    let body: serde_json::Value = serde_json::from_str(&image_body_json(&snapshot, 0).unwrap()).unwrap();
    assert_eq!(body["image"]["mime"], "image/png");
    let (_, png, mime) = texture_image_data(&snapshot, 0).unwrap();
    assert_eq!(mime, "image/png");
    assert_eq!(body["image"]["base64"].as_str().unwrap(), b64_encode(&png));
    let image = semio_framework_pixels_png::decode_png(&png).unwrap();
    assert_eq!((u64::from(image.width), u64::from(image.height)), (13, 11));
    assert_eq!(b64_encode(&image.pixels), entry["levels"][0]["rgba"].as_str().unwrap());
}

#[test]
fn ktx2_texture_dimensions_reach_the_preview_metadata() {
    let law = fixture("ktx2-dimensions.json");
    for case in law["cases"].as_array().unwrap() {
        let expected: Option<[u32; 2]> = serde_json::from_value(case["expected"].clone()).unwrap();
        let mut bytes = vec![0; 80];
        bytes[..12].copy_from_slice(b"\xabKTX 20\xbb\r\n\x1a\n");
        for (start, name) in [(20, "width"), (24, "height")] {
            let dimension = case[name].as_u64().unwrap() as u32;
            bytes[start..start + 4].copy_from_slice(&dimension.to_le_bytes());
        }
        bytes.truncate(case["extent"].as_u64().unwrap() as usize);
        let document = json!({
            "asset": { "version": "2.0" },
            "images": [{ "uri": format!("data:image/ktx2;base64,{}", b64_encode(&bytes)) }],
            "textures": [{ "extensions": { "KHR_texture_basisu": { "source": 0 } } }],
            "extensionsUsed": ["KHR_texture_basisu"],
        });
        let snapshot = parse_gltf_document(document.to_string().as_bytes()).unwrap();
        let preview = assemble(&snapshot, None);
        assert_eq!(preview.images[0].mime, "image/ktx2");
        assert_eq!(preview.images[0].size, expected, "{}", case["name"]);
    }
}


#[test]
fn webp_textures_prefer_the_extension_and_keep_readable_fallbacks() {
    let source = fixture("assembly.json")["document"].clone();
    let law = fixture("webp-fallback.json");
    for case in law["cases"].as_array().unwrap() {
        let mut document = source.clone();
        let texture = document["textures"][0].as_object_mut().unwrap();
        texture.remove("source");
        if let Some(core) = case["core"].as_u64() {
            texture.insert("source".into(), json!(core));
        }
        let extension = if case["extension"].is_null() { json!({}) } else { json!({ "source": case["extension"] }) };
        texture.insert("extensions".into(), json!({ "EXT_texture_webp": extension }));
        document["extensionsUsed"].as_array_mut().unwrap().push(json!("EXT_texture_webp"));
        document["images"] = json!(case["images"].as_array().unwrap().iter().map(|name| json!({"uri": law[name.as_str().unwrap()]})).collect::<Vec<_>>());

        let snapshot = parse_gltf_document(document.to_string().as_bytes()).unwrap();
        let preview = assemble(&snapshot, None);
        let mesh = preview.meshes.iter().find(|mesh| mesh.id == "mesh-0-0").unwrap();
        let texture = mesh.material.textures.iter().find(|texture| texture.slot == "baseColorTexture");
        let expected = case["expected"].as_u64().map(|image| format!("image-{image}"));
        assert_eq!(texture.map(|texture| texture.image.as_str()), expected.as_deref(), "{}", case["name"]);
        let finding = preview.findings.iter().find(|finding| finding.pointer == "/textures/0/extensions/EXT_texture_webp/source");
        assert_eq!(finding.map(|finding| finding.code), case["finding"].as_str(), "{}", case["name"]);
        for image in &preview.images {
            let name = case["images"][image.image].as_str().unwrap();
            let uri = law[name].as_str().unwrap();
            let (bytes, _) = body::image_bytes(&snapshot, image.image).unwrap();
            assert!(matches!(bytes, body::ImageBytes::Inline(_)));
            let body: Value = serde_json::from_str(&image_body_json(&snapshot, image.image).unwrap()).unwrap();
            assert_eq!(body["image"]["mime"].as_str(), Some(image.mime.as_str()));
            assert_eq!(body["image"]["base64"].as_str(), uri.split_once(',').map(|(_, encoded)| encoded));
        }
    }
}


#[test]
fn jpeg_fill_bytes_keep_dimensions_in_the_preview_metadata() {
    let law = fixture("jpeg-dimensions.json");
    for case in law["cases"].as_array().unwrap() {
        let expected: Option<[u32; 2]> = serde_json::from_value(case["expected"].clone()).unwrap();
        let image = case["base64"].as_str().unwrap();
        let document = json!({
            "asset": { "version": "2.0" },
            "images": [{ "uri": format!("data:image/jpeg;base64,{image}") }],
        });
        let snapshot = parse_gltf_document(document.to_string().as_bytes()).unwrap();
        let preview = assemble(&snapshot, None);
        assert_eq!(preview.images[0].mime, "image/jpeg");
        assert_eq!(preview.images[0].size, expected, "{}", case["name"]);
    }
}

#[test]
fn shared_camera_definitions_publish_independent_visible_viewpoints() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("shared-camera.json")).unwrap();
    let snapshot = parse_gltf_document(fixture["document"].to_string().as_bytes()).unwrap();
    for view in fixture["views"].as_array().unwrap() {
        let assembly = assemble(&snapshot, Some(view["scene"].as_u64().unwrap() as usize));
        let cameras: Vec<_> = assembly.rig.cameras.iter().map(|camera| serde_json::json!({
            "id": camera.id,
            "node": camera.node,
            "name": camera.name,
            "translation": assembly.rig.nodes[camera.node].translation,
        })).collect();
        assert_eq!(serde_json::Value::Array(cameras), view["cameras"]);
    }
    assert_eq!(snapshot.document.cameras.len(), 1);
    assert!(snapshot.document.nodes.iter().skip(1).all(|node| node.camera == Some(0)));
}

#[test]
fn skin_influences_preserve_all_vertex_major_sets() {
    let case: Value = serde_json::from_str(include_str!("../../🧵️body/skin-influences.json")).unwrap();
    let mut snapshot = parse_gltf_document(case["document"].to_string().as_bytes()).unwrap();
    snapshot.buffers[0] = case["bin"].as_array().unwrap().iter().map(|value| value.as_u64().unwrap() as u8).collect();
    let actual: Value = serde_json::from_str(&mesh_body_json(&snapshot, 0, 0).unwrap()).unwrap();
    assert_eq!(json!(unsigned(&actual["joints"])), case["expected"]["joints"]);
    assert_eq!(json!(floats(&actual["weights"])), case["expected"]["weights"]);
    use crate::standards::v2_0::subsets::any::schema::snapshot::GltfComponentType;
    let normalized = &case["normalized"];
    let weight_index = normalized["accessor"].as_u64().unwrap() as usize;
    let offset = normalized["offset"].as_u64().unwrap() as usize;
    let bytes = normalized["weights"].as_array().unwrap().iter().map(|value| value.as_u64().unwrap() as u8).collect::<Vec<_>>();
    let mut quantized = snapshot.clone();
    quantized.document.accessors[weight_index].component_type = GltfComponentType::UnsignedByte;
    quantized.document.accessors[weight_index].normalized = true;
    quantized.buffers[0][offset..offset + bytes.len()].copy_from_slice(&bytes);
    let body: Value = serde_json::from_str(&mesh_body_json(&quantized, 0, 0).unwrap()).unwrap();
    let weights = floats(&body["weights"]);
    let expected = bytes.iter().map(|value| f32::from(*value) / 255.0).collect::<Vec<_>>();
    assert_eq!(&weights[0..4], &expected[0..4]);
    assert_eq!(&weights[12..16], &expected[4..8]);
    quantized.document.accessors[weight_index].normalized = false;
    assert!(mesh_body_json(&quantized, 0, 0).is_none());
    quantized = snapshot.clone();
    quantized.document.accessors[1].normalized = true;
    assert!(mesh_body_json(&quantized, 0, 0).is_none());
    quantized.document.accessors[1].normalized = false;
    quantized.document.accessors[1].component_type = GltfComponentType::Short;
    assert!(mesh_body_json(&quantized, 0, 0).is_none());
    let mut single = snapshot.clone();
    single.document.meshes[0].primitives[0].attributes.retain(|(name, _)| !name.ends_with("_1") && !name.ends_with("_2"));
    let body: Value = serde_json::from_str(&mesh_body_json(&single, 0, 0).unwrap()).unwrap();
    assert_eq!(unsigned(&body["joints"]), vec![0, 1, 2, 3, 4, 5, 6, 7]);
    assert_eq!(floats(&body["weights"]), vec![0.125; 8]);
    let mut gap = snapshot.clone();
    gap.document.meshes[0].primitives[0].attributes.retain(|(name, _)| !name.ends_with("_1"));
    assert!(mesh_body_json(&gap, 0, 0).is_none());
    let mut invalid = snapshot.clone();
    invalid.buffers[0][40..44].copy_from_slice(&(-0.25f32).to_le_bytes());
    assert!(mesh_body_json(&invalid, 0, 0).is_none());
    invalid.buffers[0][40..44].copy_from_slice(&f32::NAN.to_le_bytes());
    assert!(mesh_body_json(&invalid, 0, 0).is_none());
    invalid.buffers[0][40..44].copy_from_slice(&0.0f32.to_le_bytes());
    assert!(mesh_body_json(&invalid, 0, 0).is_some());
    snapshot.document.meshes[0].primitives[0].attributes.retain(|(name, _)| name != "WEIGHTS_1");
    assert!(mesh_body_json(&snapshot, 0, 0).is_none());
}
