//! 🕸️ Durable shared mesh child seeding laws.
use super::*;
use semio_plugin::mesh_io::{GlbExporter, MeshExporter};

#[test]
fn children_are_reusable_and_do_not_replace_the_result() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🔣️.json")).unwrap();
    let meshes: Vec<MeshData> = fixture["meshes"].as_array().unwrap().iter().map(|value| MeshData {
        positions: value["positions"].as_array().unwrap().iter().map(|v| v.as_f64().unwrap() as f32).collect(),
        indices: value["indices"].as_array().unwrap().iter().map(|v| v.as_u64().unwrap() as u32).collect(),
        ..Default::default()
    }).collect();
    let mut scene = default_remodeling_scene();
    let result = scene.results.mesh.clone();
    let first = store_remodeling_mesh(&mut scene.durable_artifacts, &meshes[0]).unwrap();
    let again = store_remodeling_mesh(&mut scene.durable_artifacts, &meshes[0]).unwrap();
    let second = store_remodeling_mesh(&mut scene.durable_artifacts, &meshes[1]).unwrap();
    assert_eq!(first, again);
    assert_ne!(first.child_id, second.child_id);
    assert_eq!(scene.durable_artifacts.len(), 2);
    assert_eq!(scene.results.mesh, result);
    let bad_count = remodeling_mesh_content_handle(&first.child_id, 0);
    assert!(resolve_bounded_remodeling_mesh(&scene.durable_artifacts, &bad_count).is_none());
    let missing = remodeling_mesh_content_handle("missing", 1);
    assert!(resolve_bounded_remodeling_mesh(&scene.durable_artifacts, &missing).is_none());
    for (mesh, handle) in meshes.iter().zip([first, second]) {
        let resolved = resolve_bounded_remodeling_mesh(&scene.durable_artifacts, &handle).unwrap();
        assert_eq!(resolved.positions, mesh.positions);
        assert_eq!(resolved.indices, mesh.indices);
        let glb = GlbExporter.export(&resolved).unwrap();
        let document = gltf::Gltf::from_slice(&glb).unwrap();
        let primitive = document.meshes().next().unwrap().primitives().next().unwrap();
        let reader = primitive.reader(|buffer| (buffer.index() == 0).then_some(document.blob.as_deref().unwrap()));
        let positions: Vec<f32> = reader.read_positions().unwrap().flatten().collect();
        assert_eq!(positions, mesh.positions);
        assert_eq!(reader.read_indices().unwrap().into_u32().collect::<Vec<_>>(), mesh.indices);
    }
    let before = scene.durable_artifacts.len();
    let invalid = MeshData { positions: vec![0.0, 0.0, 0.0], indices: vec![0, 1, 2], ..Default::default() };
    assert!(store_remodeling_mesh(&mut scene.durable_artifacts, &invalid).is_err());
    assert_eq!(scene.durable_artifacts.len(), before);
}

#[test]
fn assembly_decodes_and_validates_actual_durable_children() {
    use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::{ByteBuffer, RemodelingComponentAssembly};
    let mut assembly: RemodelingComponentAssembly = semio_framework_pack_json::from_json_str(include_str!("../../../🧬️schema/🧩️component-assembly/🧪️tests/🔗️durable.json"), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../🪶️sqlite/📸️snapshot/🧪️tests/🧫️fixtures/🧱️content/🔣️.json")).unwrap();
    let source = &fixture["mesh"];
    let chunks = source["chunks"].as_array().unwrap().iter().map(|chunk| {
        let bytes: Vec<u8> = chunk["sourceOctets"].as_array().unwrap().iter().map(|value| value.as_u64().unwrap() as u8).collect();
        ByteBuffer::from_u8_slice(&bytes)
    }).collect();
    let mut store = semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::RemodelingDurableArtifactStore::new();
    store.cold_insert(source["contentId"].as_str().unwrap().into(), RemodelingDurableArtifact { kind: "mesh".into(), mime: None, width: 0, height: 0, chunks });
    assert!(assembly.validate(&store).is_ok());
    let content_id = source["contentId"].as_str().unwrap();
    let mut malformed_store = store.clone();
    let mut malformed_child = store.get(content_id).unwrap().clone();
    malformed_child.chunks[0] = ByteBuffer(Vec::new());
    malformed_store.cold_insert(content_id.into(), malformed_child);
    assert!(assembly.validate_references(&malformed_store).is_ok());
    assert!(assembly.validate(&malformed_store).is_err());
    let encoded = semio_framework_pack_json::to_json_string(&assembly);
    let decoded: RemodelingComponentAssembly = semio_framework_pack_json::from_json_str(&encoded, semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
    assert_eq!(decoded, assembly);
    assert!(assembly.references_mesh_content(source["contentId"].as_str().unwrap()));
    assert!(!assembly.references_mesh_content("unreferenced"));
    let mut scene = default_remodeling_scene();
    scene.durable_artifacts = store.clone();
    scene.component_assembly = Some(assembly.clone());
    use pack::snapshot::{ArtifactDsl, ArtifactPack};
    assert_eq!(RemodelingSnapshot::parse_dsl(&scene.print_dsl()).unwrap(), scene);
    assert_eq!(RemodelingSnapshot::decode_pack(&scene.encode_pack()).unwrap(), scene);
    scene.component_assembly.as_mut().unwrap().instances[0].translation[1] = -0.0;
    let text = exchange::to_json_text(&scene).unwrap();
    let literal: serde_json::Value = serde_json::from_str(&text).unwrap();
    assert_eq!(literal["componentAssembly"]["instances"][0]["translation"][1]["bits"], "8000000000000000");
    let restored = exchange::from_json_text(&text).unwrap();
    assert_eq!(restored.component_assembly.as_ref().unwrap().instances[0].translation[1].to_bits(), (-0.0_f64).to_bits());
    assert_eq!(restored, scene);
    let broken = RemodelingSnapshot { durable_artifacts: Default::default(), ..scene };
    assert!(RemodelingSnapshot::parse_dsl(&broken.print_dsl()).is_err());
    assert!(RemodelingSnapshot::decode_pack(&broken.encode_pack()).is_err());
    assert!(exchange::from_json_text(&exchange::to_json_text(&broken).unwrap()).is_err());
    let mut invalid = assembly.clone();
    invalid.instances.push(invalid.instances[0].clone());
    assert!(invalid.validate(&store).is_err());
    invalid = assembly.clone();
    invalid.components.push(invalid.components[0].clone());
    assert!(invalid.validate(&store).is_err());
    invalid = assembly.clone();
    invalid.instances[0].component_id = "missing".into();
    assert!(invalid.validate(&store).is_err());
    invalid = assembly.clone();
    invalid.components[0].mesh.target.artifact_id = "remodeling-mesh-content:11".into();
    assert!(invalid.validate(&store).is_err());
    invalid = assembly.clone();
    invalid.instances[0].rotation_wxyz = [0.0; 4];
    assert!(invalid.validate(&store).is_err());
    invalid = assembly.clone();
    invalid.instances[0].scale[0] = 0.0;
    assert!(invalid.validate(&store).is_err());
    assembly.instances[0].translation[0] = f64::INFINITY;
    assert!(assembly.validate(&store).is_err());
}

#[test]
fn prepared_assembly_owns_complete_shared_children_or_returns_no_owner() {
    use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::RemodelingComponentInstance;
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🔣️.json")).unwrap();
    let definitions: Vec<_> = fixture["meshes"].as_array().unwrap().iter().enumerate().map(|(index, value)| {
        let mesh = MeshData {
            positions: value["positions"].as_array().unwrap().iter().map(|v| v.as_f64().unwrap() as f32).collect(),
            indices: value["indices"].as_array().unwrap().iter().map(|v| v.as_u64().unwrap() as u32).collect(),
            ..Default::default()
        };
        (format!("mesh-{index}"), format!("Mesh {index}"), mesh)
    }).collect();
    let instance = |id: &str, component: &str| RemodelingComponentInstance { id: id.into(), component_id: component.into(), translation: [0.0; 3], rotation_wxyz: [1.0, 0.0, 0.0, 0.0], scale: [1.0; 3] };
    let occurrences = vec![instance("a", "mesh-0"), instance("b", "mesh-0"), instance("c", "mesh-1")];
    let prepared = prepare_remodeling_component_assembly(&definitions, occurrences.clone()).unwrap();
    assert_eq!(prepared.assembly().components.len(), 2);
    assert_eq!(prepared.assembly().instances.len(), 3);
    assert_eq!(prepared.durable_artifacts().len(), 2);
    assert!(prepared.assembly().validate(prepared.durable_artifacts()).is_ok());
    for (definition, (_, _, expected)) in prepared.assembly().components.iter().zip(&definitions) {
        let actual = resolve_bounded_remodeling_mesh(prepared.durable_artifacts(), &definition.mesh).unwrap();
        assert_eq!(actual.positions, expected.positions);
        assert_eq!(actual.indices, expected.indices);
    }
    let shared = vec![definitions[0].clone(), ("alias".into(), "Alias".into(), definitions[0].2.clone())];
    let reused = prepare_remodeling_component_assembly(&shared, vec![instance("a", "mesh-0"), instance("b", "alias")]).unwrap();
    assert_eq!(reused.durable_artifacts().len(), 1);
    assert_eq!(reused.assembly().components[0].mesh, reused.assembly().components[1].mesh);
    let (mut value, children) = prepared.into_parts();
    value.instances[0].component_id = "missing".into();
    let (reason, rejected, retained) = match PreparedRemodelingAssembly::try_new(value, children) { Ok(_) => panic!("invalid reference admitted"), Err(refusal) => refusal };
    assert_eq!(reason, "instance-id");
    assert_eq!(rejected.instances[0].component_id, "missing");
    assert_eq!(retained.len(), 2);
    let mut invalid = occurrences;
    invalid[1].component_id = "missing".into();
    assert!(prepare_remodeling_component_assembly(&definitions, invalid).is_err());
    let duplicate = vec![instance("a", "mesh-0"), instance("a", "mesh-1")];
    assert!(prepare_remodeling_component_assembly(&definitions, duplicate).is_err());
}

#[test]
fn assembly_scene_reuses_mesh_content_and_composes_placement() {
    use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::RemodelingComponentInstance;
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🧫️bounds.json")).unwrap();
    let mesh = MeshData { positions: serde_json::from_value(fixture["vertices"].clone()).unwrap(), indices: serde_json::from_value(fixture["triangles"].clone()).unwrap(), ..Default::default() };
    let instances = fixture["occurrences"].as_array().unwrap().iter().map(|instance| RemodelingComponentInstance {
        id: instance["id"].as_str().unwrap().into(), component_id: "triangle".into(),
        translation: serde_json::from_value(instance["translation"].clone()).unwrap(),
        rotation_wxyz: [1.0,0.0,0.0,0.0], scale: [1.0; 3],
    }).collect();
    let prepared = prepare_remodeling_component_assembly(&[("triangle".into(),"Triangle".into(),mesh)], instances).unwrap();
    let (assembly, durable_artifacts) = prepared.into_parts();
    let mut scene = default_remodeling_scene();
    scene.component_assembly = Some(assembly);
    scene.durable_artifacts = durable_artifacts;
    scene.placement.translation = serde_json::from_value(fixture["document"]["translation"].clone()).unwrap();
    scene.placement.scale = fixture["document"]["scale"].as_f64().unwrap();
    let mut content = semio_plugin::SceneContent::default();
    let projected = remodeling_assembly_scene(&scene, RemodelingDisplay::Solid, false, &mut content, None).unwrap().unwrap();
    assert_eq!(projected.meshes.len(), 1);
    assert_eq!(projected.instances.len(), 2);
    assert_eq!(projected.bounds, serde_json::from_value(fixture["expected"].clone()).unwrap());
    let a: serde_json::Value = serde_json::from_str(&projected.instances[0]).unwrap();
    let b: serde_json::Value = serde_json::from_str(&projected.instances[1]).unwrap();
    assert_eq!(a["meshId"], b["meshId"]);
    assert_eq!(a["position"], serde_json::json!([5.0,0.0,0.0]));
    assert_eq!(b["position"], serde_json::json!([9.0,0.0,0.0]));
    assert_eq!(b["scale"], serde_json::json!([2.0,2.0,2.0]));
    let choices: serde_json::Value = serde_json::from_str(include_str!("🧫️occurrence-selection.json")).unwrap();
    for case in choices["cases"].as_array().unwrap() {
        let picked = scene.component_assembly.as_ref().and_then(|assembly| assembly.picked_occurrence(case["id"].as_str().unwrap()));
        assert_eq!(picked, case["occurrence"].as_str());
        let selected = remodeling_assembly_scene(&scene, RemodelingDisplay::Solid, false, &mut semio_plugin::SceneContent::default(), picked).unwrap().unwrap();
        for item in selected.instances {
            let item: serde_json::Value = serde_json::from_str(&item).unwrap();
            assert_eq!(item["selected"].as_bool().unwrap(), picked.is_some_and(|id| item["id"] == format!("remodeling-instance:{id}")));
        }
    }
    scene.placement.scale = f64::MAX;
    assert!(remodeling_assembly_scene(&scene, RemodelingDisplay::Solid, false, &mut semio_plugin::SceneContent::default(), None).unwrap().is_none());
    scene.placement.scale = 1.0;
    scene.component_assembly.as_mut().unwrap().instances[0].component_id = "missing".into();
    let mut empty = semio_plugin::SceneContent::default();
    assert!(remodeling_assembly_scene(&scene, RemodelingDisplay::Solid, true, &mut empty, None).unwrap().is_none());
    assert!(empty.is_empty());
}
