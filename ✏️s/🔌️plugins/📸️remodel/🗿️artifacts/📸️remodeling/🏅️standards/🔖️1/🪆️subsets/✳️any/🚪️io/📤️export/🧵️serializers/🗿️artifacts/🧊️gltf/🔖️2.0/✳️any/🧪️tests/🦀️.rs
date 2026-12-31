//! 🧪️ Shared component glTF export law.
use super::*;
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::{default_remodeling_scene, RemodelingComponentInstance};

#[test]
fn assembly_glb_shares_meshes_and_keeps_occurrences() {
    let fixture = semio_framework_pack_json::parse(include_str!("🔣️.json"), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
    let definitions: Vec<_> = fixture["components"].as_array().unwrap().iter().map(|row| {
        let mesh = semio_plugin::MeshData { positions: row["positions"].as_array().unwrap().iter().map(|v| v.as_f64().unwrap() as f32).collect(), indices: row["indices"].as_array().unwrap().iter().map(|v| v.as_u64().unwrap() as u32).collect(), ..Default::default() };
        (row["id"].as_str().unwrap().to_string(), row["name"].as_str().unwrap().to_string(), mesh)
    }).collect();
    let instances = fixture["instances"].as_array().unwrap().iter().map(|row| RemodelingComponentInstance { id: row["id"].as_str().unwrap().into(), component_id: row["componentId"].as_str().unwrap().into(), translation: std::array::from_fn(|i| row["translation"][i].as_f64().unwrap()), rotation_wxyz: [1.0,0.0,0.0,0.0], scale: [1.0;3] }).collect();
    let prepared = io_root::prepare_remodeling_component_assembly(&definitions, instances).unwrap();
    let (assembly, durable_artifacts) = prepared.into_parts();
    let mut scene = default_remodeling_scene();
    scene.component_assembly = Some(assembly);
    scene.durable_artifacts = durable_artifacts;
    scene.placement.translation = [3.0,4.0,5.0];
    scene.placement.scale = 2.0;
    let bytes = export_component_assembly_glb(&scene).unwrap();
    let gltf = semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::io::import::decode_glb(&bytes).unwrap();
    assert_eq!(gltf.document.meshes.len(), 1);
    assert_eq!(gltf.document.nodes[0].rotation, Some([-std::f64::consts::FRAC_1_SQRT_2,0.0,0.0,std::f64::consts::FRAC_1_SQRT_2]));
    assert_eq!(gltf.document.nodes[1].translation, Some([3.0,4.0,5.0]));
    assert_eq!(gltf.document.nodes[1].scale, Some([2.0,2.0,2.0]));
    let nodes: Vec<_> = gltf.document.nodes.iter().filter(|node| node.mesh.is_some()).collect();
    assert_eq!(nodes.len(), 2);
    assert_eq!(nodes[0].mesh, nodes[1].mesh);
    assert_eq!(nodes[1].translation, Some([2.0,0.0,0.0]));
    scene.component_assembly.as_mut().unwrap().instances[0].component_id = "missing".into();
    assert!(export_component_assembly_glb(&scene).is_err());
}
