//! 🧪️ Scene laws requiring private component helpers.

use super::*;
use crate::standards::v2_0::subsets::any::io::import::parse_gltf_document;
use serde_json::{json, Value};
#[path = "support.rs"]
mod support;
use support::*;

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
fn rig_instance_offsets_are_exported_as_camel_case() {
    use semio_framework_value::ToValue;
    let mut rig = GltfRig::default();
    rig.instance_offsets.push(GltfRigInstanceOffset { instance: "node-0-0@0".into(), node: 0, matrix: [0.0; 16] });
    let value = semio_framework_pack_json::to_json_string(&rig.to_value());
    let parsed: Value = serde_json::from_str(&value).unwrap();
    assert_eq!(parsed["instanceOffsets"][0]["instance"], "node-0-0@0");
}

#[test]
fn declared_buffer_ranges_reject_overflow_and_missing_buffers() {
    let mut snapshot = document();
    snapshot.document.buffers[0].byte_length = 10;
    assert!(declared_buffer_contains(&snapshot.document, 0, 4, 6));
    assert!(!declared_buffer_contains(&snapshot.document, 0, 4, 7));
    assert!(!declared_buffer_contains(&snapshot.document, usize::MAX, 0, 0));
    assert!(!declared_buffer_contains(&snapshot.document, 0, usize::MAX, 1));
}
