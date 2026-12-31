use super::*;

#[test]
fn original_source_download_is_independent_of_document_edits() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🔣️.json")).unwrap();
    let history = semio_plugin::HistoryView::empty();
    for case in fixture["cases"].as_array().unwrap() {
        let mut scene = RemodelingSnapshot::default();
        scene.id = case["sceneId"].as_str().unwrap().into();
        let before = scene.clone();
        let doc = ArtifactView::new(&scene, &history);
        let emit = handle_viewed(&ExportModel { format: fixture["format"].as_str().unwrap().into() }, &doc, None).unwrap();
        assert!(emit.artifact_mutations.is_empty());
        assert_eq!(scene, before);
        let [Effect::DownloadMediaExport { filename, mime_type, data, encoding }] = emit.effects.as_slice() else { panic!("expected one source download") };
        assert_eq!(filename, fixture["filename"].as_str().unwrap());
        assert_eq!(mime_type, fixture["mime"].as_str().unwrap());
        assert_eq!(encoding.as_deref(), fixture["encoding"].as_str());
        assert_eq!(base64_codec::base64_standard_decode(data).unwrap(), semio_s_artifact_remodel_remodeling_examples::examples::components::TWO_DWELLINGS_SOURCE_GLB);
    }
}

#[test]
fn glb_action_exports_document_assembly_with_shared_mesh_instances() {
    use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::{default_remodeling_scene, RemodelingComponentInstance};
    use semio_s_artifact_remodel_remodeling_io::standards::v1::subsets::any::io::prepare_remodeling_component_assembly;
    let mesh = semio_plugin::MeshData { positions: vec![0.0,0.0,0.0,1.0,0.0,0.0,0.0,1.0,0.0], indices: vec![0,1,2], ..Default::default() };
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🔣️assembly.json")).unwrap();
    let instances = fixture["instances"].as_array().unwrap().iter().enumerate().map(|(i,id)| RemodelingComponentInstance { id: id.as_str().unwrap().into(), component_id: fixture["component"].as_str().unwrap().into(), translation: [i as f64,0.0,0.0], rotation_wxyz: [1.0,0.0,0.0,0.0], scale: [1.0;3] }).collect();
    let (assembly, durable) = prepare_remodeling_component_assembly(&[("wall".into(),"Wall".into(),mesh)], instances).unwrap().into_parts();
    let mut scene = default_remodeling_scene();
    scene.component_assembly = Some(assembly);
    scene.durable_artifacts = durable;
    let original = scene.clone();
    let history = semio_plugin::HistoryView::empty();
    let doc = ArtifactView::new(&scene, &history);
    let emit = handle_viewed(&ExportModel { format: "glb".into() }, &doc, None).unwrap();
    let [Effect::DownloadMediaExport { mime_type, data, encoding, .. }] = emit.effects.as_slice() else { panic!("expected GLB download") };
    assert_eq!(mime_type, "model/gltf-binary");
    assert_eq!(encoding.as_deref(), Some("base64"));
    let bytes = base64_codec::base64_standard_decode(data).unwrap();
    assert_eq!(&bytes[..4], b"glTF");
    let len = u32::from_le_bytes(bytes[12..16].try_into().unwrap()) as usize;
    let gltf: serde_json::Value = serde_json::from_slice(&bytes[20..20+len]).unwrap();
    assert_eq!(gltf["meshes"].as_array().unwrap().len(), fixture["meshCount"].as_u64().unwrap() as usize);
    let nodes: Vec<_> = gltf["nodes"].as_array().unwrap().iter().filter(|n| n.get("mesh").is_some()).collect();
    assert_eq!(nodes.len(), fixture["nodeCount"].as_u64().unwrap() as usize);
    assert_eq!(nodes[0]["mesh"], nodes[1]["mesh"]);
    assert_eq!(scene, original);
}
