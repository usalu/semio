use crate::standards::v2_0::subsets::any::io::export::{detach_buffer_uris, encode_glb, serialize_gltf_document};
use crate::standards::v2_0::subsets::any::io::import::{decode_glb, decode_glb_with, parse_gltf_document, parse_gltf_document_with};
use crate::standards::v2_0::subsets::any::io::{decode_accessor, default_scene_mesh_instances, gltf_image_bytes, gltf_material, is_literal_resource_path, mirrors, resolve_relative_uri, transform_normal, transform_point, GltfMatrix};
use crate::standards::v2_0::subsets::any::schema::snapshot_root::GltfSnapshot;
use std::collections::HashMap;

const FIXTURE: &str = include_str!("../../../../🧪️tests/🧫️fixtures/🔗️external-resources/🔣️.json");

fn fixture() -> serde_json::Value {
    serde_json::from_str(FIXTURE).expect("fixture is JSON")
}

fn document_bytes() -> Vec<u8> {
    serde_json::to_vec(&fixture()["document"]).unwrap()
}

fn resources() -> HashMap<String, Vec<u8>> {
    fixture()["resources"].as_object().unwrap().iter().map(|(path, encoded)| (path.clone(), crate::standards::v2_0::subsets::any::io::b64_decode(encoded.as_str().unwrap()).unwrap())).collect()
}

fn resolved() -> GltfSnapshot {
    let resources = resources();
    parse_gltf_document_with(&document_bytes(), &|path| resources.get(path).cloned()).expect("fixture parses")
}

fn numbers(value: &serde_json::Value) -> Vec<f64> {
    value.as_array().unwrap().iter().map(|number| number.as_f64().unwrap()).collect()
}

fn assert_close(actual: &[f64], expected: &[f64]) {
    assert_eq!(actual.len(), expected.len(), "{actual:?} != {expected:?}");
    assert!(actual.iter().zip(expected).all(|(a, b)| (a - b).abs() < 1e-6), "{actual:?} != {expected:?}");
}

#[test]
fn relative_uris_are_decoded_and_confined() {
    let fixture = fixture();
    for case in fixture["uris"]["accepted"].as_array().unwrap() {
        assert_eq!(resolve_relative_uri(case[0].as_str().unwrap()).as_deref(), Ok(case[1].as_str().unwrap()), "{case}");
    }
    for uri in fixture["uris"]["refused"].as_array().unwrap() {
        assert!(resolve_relative_uri(uri.as_str().unwrap()).is_err(), "{uri}");
    }
    for case in fixture["uris"]["literal"].as_array().unwrap() {
        assert_eq!(is_literal_resource_path(case[0].as_str().unwrap()), case[1].as_bool().unwrap(), "{case}");
    }
}

#[test]
fn external_buffers_are_supplied_by_the_caller() {
    let snapshot = resolved();
    assert_close(&decode_accessor(&snapshot.document, &snapshot.buffers, 0).unwrap().components, &numbers(&fixture()["positions"]));
    assert_close(&decode_accessor(&snapshot.document, &snapshot.buffers, 1).unwrap().components, &numbers(&fixture()["indices"]));
}

#[test]
fn a_missing_resource_is_named_by_the_accessor_that_needs_it() {
    let snapshot = parse_gltf_document(&document_bytes()).unwrap();
    let error = decode_accessor(&snapshot.document, &snapshot.buffers, 0).unwrap_err();
    assert!(error.contains("my%20mesh.bin"), "{error}");
    let resources = resources();
    let partial = parse_gltf_document_with(&document_bytes(), &|path| resources.get(path).filter(|_| path == "my mesh.bin").cloned()).unwrap();
    assert!(decode_accessor(&partial.document, &partial.buffers, 0).is_ok());
    let error = decode_accessor(&partial.document, &partial.buffers, 1).unwrap_err();
    assert!(error.contains("./sub/indices.bin"), "{error}");
}

#[test]
fn unsafe_and_short_resources_are_refused_before_use() {
    let escaping = br#"{"asset":{"version":"2.0"},"buffers":[{"uri":"%2e%2e/secret.bin","byteLength":1}]}"#;
    let error = parse_gltf_document_with(escaping, &|path| panic!("resolver reached with {path}")).unwrap_err();
    assert!(error.contains("%2e%2e/secret.bin"), "{error}");
    let error = parse_gltf_document_with(&document_bytes(), &|_| Some(vec![0; 2])).unwrap_err();
    assert!(error.contains("my%20mesh.bin"), "{error}");
}

#[test]
fn unknown_members_extensions_extras_and_a_byte_order_mark_are_read() {
    let mut bytes = vec![0xEF, 0xBB, 0xBF];
    bytes.extend(document_bytes());
    let snapshot = parse_gltf_document(&bytes).unwrap();
    assert_eq!(snapshot.document.extensions_used, vec!["VENDOR_unknown".to_string()]);
    assert!(snapshot.document.extras.is_some() && snapshot.document.extensions.is_some() && snapshot.document.nodes[0].extras.is_some());
}

#[test]
fn default_scene_instances_compose_the_node_hierarchy() {
    let snapshot = resolved();
    let instances = default_scene_mesh_instances(&snapshot.document).unwrap();
    let expected = fixture()["instances"].as_array().unwrap().clone();
    assert_eq!(instances.len(), expected.len());
    let positions = decode_accessor(&snapshot.document, &snapshot.buffers, 0).unwrap().components;
    for (instance, expected) in instances.iter().zip(&expected) {
        assert_eq!((instance.node as u64, instance.mesh as u64), (expected["node"].as_u64().unwrap(), expected["mesh"].as_u64().unwrap()));
        assert_eq!(mirrors(&instance.world), expected["mirrors"].as_bool().unwrap());
        for (point, expected) in positions.chunks_exact(3).zip(expected["points"].as_array().unwrap()) {
            assert_close(&transform_point(&instance.world, [point[0], point[1], point[2]]), &numbers(expected));
        }
        assert_close(&transform_normal(&instance.world, [0.0, 0.0, 1.0]), &[0.0, 0.0, 1.0]);
    }
}

#[test]
fn a_node_reached_twice_is_refused() {
    let snapshot = parse_gltf_document(br#"{"asset":{"version":"2.0"},"scenes":[{"nodes":[0]}],"nodes":[{"children":[0]}]}"#).unwrap();
    assert!(default_scene_mesh_instances(&snapshot.document).unwrap_err().contains("node 0"));
}

#[test]
fn material_factors_and_base_color_bytes_are_resolved() {
    let snapshot = resolved();
    let resources = resources();
    let material = gltf_material(&snapshot.document, &snapshot.buffers, 0, &|path| resources.get(path).cloned()).unwrap();
    assert_eq!((material.base_color_factor, material.metallic_factor, material.roughness_factor), ([1.0, 0.5, 0.25, 1.0], 0.0, 1.0));
    let image = material.base_color_texture.expect("textured");
    assert_eq!((image.mime.as_str(), &image.bytes), ("image/png", &resources["tex dir/a.png"]));
    let error = gltf_image_bytes(&snapshot.document, &snapshot.buffers, 0, &|_| None).unwrap_err();
    assert!(error.contains("tex%20dir/a.png"), "{error}");
}

fn third_party_world(node: gltf::Node<'_>, parent: [[f32; 4]; 4], out: &mut Vec<(usize, Vec<f64>)>) {
    let local = node.transform().matrix();
    let world: [[f32; 4]; 4] = std::array::from_fn(|column| std::array::from_fn(|row| (0..4).map(|k| parent[k][row] * local[column][k]).sum()));
    if node.mesh().is_some() {
        out.push((node.index(), world.iter().flatten().map(|value| f64::from(*value)).collect()));
    }
    for child in node.children() {
        third_party_world(child, world, out);
    }
}

fn third_party_reads(bytes: &[u8], base: Option<&std::path::Path>) {
    let gltf::Gltf { document, blob } = gltf::Gltf::from_slice(bytes).expect("third-party reader accepts the document");
    let buffers = gltf::import_buffers(&document, base, blob).expect("third-party reader loads the buffers");
    let primitive = document.meshes().next().unwrap().primitives().next().unwrap();
    let reader = primitive.reader(|buffer| Some(&buffers[buffer.index()]));
    let positions: Vec<f64> = reader.read_positions().unwrap().flatten().map(f64::from).collect();
    assert_close(&positions, &numbers(&fixture()["positions"]));
    let indices: Vec<f64> = reader.read_indices().unwrap().into_u32().map(f64::from).collect();
    assert_close(&indices, &numbers(&fixture()["indices"]));
    assert_eq!(primitive.material().pbr_metallic_roughness().base_color_factor(), [1.0, 0.5, 0.25, 1.0]);
    let identity: [[f32; 4]; 4] = std::array::from_fn(|column| std::array::from_fn(|row| f32::from(u8::from(row == column))));
    let mut theirs = Vec::new();
    for node in document.default_scene().unwrap().nodes() {
        third_party_world(node, identity, &mut theirs);
    }
    let ours = default_scene_mesh_instances(&parse_gltf_document(&document_bytes()).unwrap().document).unwrap();
    assert_eq!(theirs.len(), ours.len());
    for ((node, world), instance) in theirs.iter().zip(&ours) {
        assert_eq!(*node, instance.node);
        let expected: GltfMatrix = instance.world;
        assert_close(world, &expected);
    }
}

#[test]
fn a_third_party_reader_agrees_on_external_resources() {
    let folder = std::env::temp_dir().join(format!("semio-gltf-external-{}", std::process::id()));
    for (path, bytes) in resources() {
        let file = folder.join(path);
        std::fs::create_dir_all(file.parent().unwrap()).unwrap();
        std::fs::write(file, bytes).unwrap();
    }
    third_party_reads(&document_bytes(), Some(&folder));
    std::fs::remove_dir_all(folder).unwrap();
}

#[test]
fn self_contained_gltf_and_glb_round_trip_and_satisfy_a_third_party_reader() {
    let snapshot = detach_buffer_uris(&resolved());
    let text = serialize_gltf_document(&snapshot);
    third_party_reads(&text, None);
    let glb = encode_glb(&snapshot).unwrap();
    third_party_reads(&glb, None);
    for reread in [parse_gltf_document(&text).unwrap(), decode_glb(&glb).unwrap()] {
        assert_eq!(reread.buffers, snapshot.buffers);
        assert_eq!(reread.document.meshes, snapshot.document.meshes);
    }
}

#[test]
fn a_glb_resolves_its_external_buffers_too() {
    let glb = encode_glb(&parse_gltf_document(&document_bytes()).unwrap()).unwrap();
    let resources = resources();
    let snapshot = decode_glb_with(&glb, &|path| resources.get(path).cloned()).unwrap();
    assert_eq!(snapshot.buffers, resolved().buffers);
}

#[test]
fn omitted_glb_chunks_are_recorded_without_affecting_json() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("opaque-glb.json")).unwrap();
    let source = resolved();
    let mut bytes = encode_glb(&source).unwrap();
    bytes.extend_from_slice(&0u32.to_le_bytes());
    bytes.extend_from_slice(fixture["chunkType"].as_str().unwrap().as_bytes());
    let length = bytes.len() as u32;
    bytes[8..12].copy_from_slice(&length.to_le_bytes());
    assert_eq!(decode_glb(&bytes).unwrap().omitted_opaque_glb_chunks, fixture["expectedOmission"].as_bool().unwrap());
    assert!(!parse_gltf_document(&document_bytes()).unwrap().omitted_opaque_glb_chunks);
}
