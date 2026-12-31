//! 🪴️ GPU instance transforms through the published glTF scene assembler.
use semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::io::{
    import::parse_gltf_document,
    scene_assembly::{assemble, bounds},
};
use serde_json::Value;

fn law() -> Value {
    serde_json::from_str(include_str!("🧫️fixtures/gpu-instancing.json")).unwrap()
}

fn close(actual: &[f64], expected: &[f64]) {
    assert_eq!(actual.len(), expected.len());
    for (a, b) in actual.iter().zip(expected) {
        assert!((a - b).abs() < 1e-4, "{actual:?} differs from {expected:?}");
    }
}

#[test]
fn gpu_instances_transform_only_the_mesh_and_share_the_authored_interaction() {
    let law = law();
    let snapshot = parse_gltf_document(law["document"].to_string().as_bytes()).unwrap();
    let assembly = assemble(&snapshot, None);
    assert_eq!(assembly.meshes.len(), 1);
    assert_eq!(assembly.instances.len(), 3);
    assert!(assembly.findings.iter().all(|finding| finding.code != "unsupported-required-extension"));
    let origins: Vec<[f64; 3]> = serde_json::from_value(law["sceneOrigins"].clone()).unwrap();
    for (row, origin) in assembly.instances.iter().zip(origins) {
        close(&row.matrix[12..15], &origin);
        assert_eq!(row.mesh_id, assembly.meshes[0].id);
    }
    assert_eq!(assembly.instances[0].interaction_id, "node-1");
    assert_eq!(assembly.instances[1].interaction_id, "node-1");
    assert_eq!(assembly.instances[2].interaction_id, "node-2");
    assert_ne!(assembly.instances[0].id, assembly.instances[1].id);
    assert_eq!(assembly.bounds, bounds(&snapshot, None));
    let (min, max) = assembly.bounds.unwrap();
    let expected = |field: &str| serde_json::from_value::<[f64; 3]>(law["sceneBounds"][field].clone()).unwrap();
    close(&min, &expected("min"));
    close(&max, &expected("max"));
    let offsets = &assembly.rig.instance_offsets;
    assert_eq!(offsets.len(), 2);
    for (offset, instance) in offsets.iter().zip(&assembly.instances) {
        assert_eq!(offset.instance, instance.id);
        assert_eq!(offset.node, 1);
    }
    close(&offsets[0].matrix[12..15], &[1.0, 0.0, 0.0]);
    close(&offsets[1].matrix[12..15], &[0.0, 0.0, 3.0]);
}

#[test]
fn malformed_instance_accessors_leave_the_ordinary_child_available() {
    let mut document = law()["document"].clone();
    document["accessors"][2]["count"] = 1.into();
    let snapshot = parse_gltf_document(document.to_string().as_bytes()).unwrap();
    let assembly = assemble(&snapshot, None);
    assert_eq!(assembly.instances.len(), 1);
    assert_eq!(assembly.instances[0].interaction_id, "node-2");
    assert!(assembly.findings.iter().any(|finding| finding.code == "invalid-gpu-instancing"));
}

#[test]
fn unreasonable_instance_counts_do_not_allocate_transform_lanes() {
    let law = law();
    let mut document = law["document"].clone();
    for accessor in &mut document["accessors"].as_array_mut().unwrap()[1..5] {
        accessor["count"] = law["tooManyCount"].clone();
    }
    let snapshot = parse_gltf_document(document.to_string().as_bytes()).unwrap();
    let assembly = assemble(&snapshot, None);
    assert_eq!(assembly.instances.len(), 1);
    assert_eq!(assembly.instances[0].interaction_id, "node-2");
    assert!(assembly.rig.instance_offsets.is_empty());
    assert!(assembly.findings.iter().any(|finding| finding.code == "too-many-gpu-instances"));
}
