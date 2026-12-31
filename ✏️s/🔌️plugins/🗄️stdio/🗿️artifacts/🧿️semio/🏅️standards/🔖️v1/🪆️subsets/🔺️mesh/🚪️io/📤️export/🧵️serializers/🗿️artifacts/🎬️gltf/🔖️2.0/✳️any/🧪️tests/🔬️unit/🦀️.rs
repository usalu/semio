use super::*;
use semio_s_artifact_stdio_semio_base::schema::geometry::SemioPoint3;
use semio_s_artifact_stdio_semio_base::schema::geometry::SemioRgba;
use semio_s_artifact_stdio_semio_base::schema::geometry::SemioUv;
use semio_s_artifact_stdio_semio_mesh_import::deserializers::artifacts::gltf::v2_0::any::SemioMeshFromGltf;
use semio_s_artifact_stdio_semio_mesh::schema::snapshot::{SemioMaterial, SemioMesh, SemioPrimitive, SemioTexture};
use semio_plugin::ArtifactDeserializer;

// 🚫️async: E1 pure inherent-impl helper (file verified I/O-free, consumed via opaque-type-hostile call site) — see R9
fn sample_semio_mesh() -> SemioMeshSnapshot {
    SemioMeshSnapshot {
        schema: "stdio.semio.mesh".into(),
        meshes: vec![SemioMesh {
            id: "quad".into(),
            primitives: vec![SemioPrimitive {
                id: "quad-prim-0".into(),
                topology: SemioTopology::Triangles,
                positions: vec![SemioPoint3 { x: 0.0, y: 0.0, z: 0.0 }, SemioPoint3 { x: 1.0, y: 0.0, z: 0.0 }, SemioPoint3 { x: 1.0, y: 1.0, z: 0.0 }, SemioPoint3 { x: 0.0, y: 1.0, z: 0.0 }],
                normals: vec![SemioPoint3 { x: 0.0, y: 0.0, z: 1.0 }; 4],
                uvs: vec![SemioUv { u: 0.0, v: 0.0 }, SemioUv { u: 1.0, v: 0.0 }, SemioUv { u: 1.0, v: 1.0 }, SemioUv { u: 0.0, v: 1.0 }],
                colors: vec![SemioRgba { r: 1.0, g: 0.0, b: 0.0, a: 1.0 }; 4],
                indices: vec![0, 1, 2, 0, 2, 3],
                material_id: Some("mat-0".into()),
            }],
        }],
        materials: vec![SemioMaterial { id: "mat-0".into(), base_color: SemioRgba { r: 0.8, g: 0.1, b: 0.1, a: 1.0 }, metallic: 0.2, roughness: 0.7, ..Default::default() }],
        textures: vec![SemioTexture { id: "tex-0".into(), mime: "image/png".into(), bytes: vec![0x89, 0x50, 0x4e, 0x47] }],
    }
}

#[semio_framework_async_macros::async_test]
async fn serialize_then_deserialize_round_trips_at_the_semio_level() {
    let original = sample_semio_mesh();
    let gltf = ::semio_framework_async::poll::resolve_ready(SemioMeshToGltf::serialize(&original)).expect("serialize");
    assert_eq!(gltf.document.meshes.len(), 1);
    assert_eq!(gltf.document.meshes[0].primitives[0].mode, Some(4));
    let round_tripped = ::semio_framework_async::poll::resolve_ready(SemioMeshFromGltf::deserialize(&gltf)).expect("deserialize");
    assert_eq!(original, round_tripped, "semio mesh -> gltf -> semio mesh must be stable (documented lossy fields excepted, none apply here)");
}

#[semio_framework_async_macros::async_test]
async fn unknown_material_reference_is_a_hard_error() {
    let mut semio = sample_semio_mesh();
    semio.meshes[0].primitives[0].material_id = Some("does-not-exist".into());
    let err = ::semio_framework_async::poll::resolve_ready(SemioMeshToGltf::serialize(&semio)).expect_err("dangling material ref must error");
    assert!(format!("{err:?}").contains("does-not-exist"), "got {err:?}");
}

#[semio_framework_async_macros::async_test]
async fn empty_positions_is_a_hard_error_not_a_fabricated_accessor() {
    let mut semio = sample_semio_mesh();
    semio.meshes[0].primitives[0].positions.clear();
    let err = ::semio_framework_async::poll::resolve_ready(SemioMeshToGltf::serialize(&semio)).expect_err("empty positions must error");
    assert!(format!("{err:?}").contains("positions"), "got {err:?}");
}

#[semio_framework_async_macros::async_test]
async fn material_texture_refs_resolve_actual_image_sources_and_refuse_dangling_ids() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../../../../../../🧪️tests/🧫️fixtures/📸️snapshot/🎨️material-textures/🔣️.json")).unwrap();
    let source = GltfSnapshot { schema: STDIO_GLTF_DOCUMENT_SCHEMA.into(), document: semio_framework_pack_json::from_json_str(&fixture["gltf"].to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap(), buffers: Vec::new(), source_form: GltfSourceForm::Json, omitted_opaque_glb_chunks: false };
    let imported = ::semio_framework_async::poll::resolve_ready(SemioMeshFromGltf::deserialize(&source)).unwrap();
    assert_eq!(imported.materials[0].base_color_texture.as_deref(), fixture["bindings"]["baseColorTexture"].as_str());
    assert_eq!(imported.materials[0].metallic_roughness_texture.as_deref(), fixture["bindings"]["metallicRoughnessTexture"].as_str());
    assert_eq!(imported.materials[0].normal_texture.as_deref(), fixture["bindings"]["normalTexture"].as_str());
    assert_eq!(imported.materials[0].occlusion_texture.as_deref(), fixture["bindings"]["occlusionTexture"].as_str());
    assert_eq!(imported.materials[0].emissive_texture.as_deref(), fixture["bindings"]["emissiveTexture"].as_str());

    let output = ::semio_framework_async::poll::resolve_ready(SemioMeshToGltf::serialize(&imported)).unwrap();
    let material = &output.document.materials[0];
    let pbr = material.pbr_metallic_roughness.as_ref().unwrap();
    let indices = [pbr.base_color_texture.as_ref().unwrap().index, pbr.metallic_roughness_texture.as_ref().unwrap().index, material.normal_texture.as_ref().unwrap().index, material.occlusion_texture.as_ref().unwrap().index, material.emissive_texture.as_ref().unwrap().index];
    assert_eq!(indices, [2,0,1,2,1]);
    for index in indices { assert_eq!(output.document.textures[index].source, Some(index)); }
    let again = ::semio_framework_async::poll::resolve_ready(SemioMeshFromGltf::deserialize(&output)).unwrap();
    assert_eq!(imported, again);
    let mut dangling = imported.clone();
    dangling.materials[0].normal_texture = Some("missing".into());
    assert!(::semio_framework_async::poll::resolve_ready(SemioMeshToGltf::serialize(&dangling)).is_err());
    let mut dangling = source.clone();
    dangling.document.textures[0].source = Some(99);
    assert!(::semio_framework_async::poll::resolve_ready(SemioMeshFromGltf::deserialize(&dangling)).is_err());
    let mut external = source;
    external.document.images[0].uri = Some("unresolved.png".into());
    assert!(::semio_framework_async::poll::resolve_ready(SemioMeshFromGltf::deserialize(&external)).is_err());
}


#[semio_framework_async_macros::async_test]
async fn current_gltf_round_trip_loses_sampler_and_alternate_uv_binding() {
    let base: serde_json::Value = serde_json::from_str(include_str!("../../../../../../../../../🧪️tests/🧫️fixtures/📸️snapshot/🎨️material-textures/🔣️.json")).unwrap();
    let case: serde_json::Value = serde_json::from_str(include_str!("../../../../../../../../../🧪️tests/🧫️fixtures/📸️snapshot/🎨️material-textures/sampling-loss.json")).unwrap();
    let mut document = base["gltf"].clone();
    document["samplers"] = serde_json::json!([{ "wrapS": case["input"]["wrapS"], "wrapT": case["input"]["wrapT"] }]);
    document["textures"][0]["sampler"] = serde_json::json!(0);
    document["materials"][0]["pbrMetallicRoughness"]["baseColorTexture"]["texCoord"] = case["input"]["texCoord"].clone();
    let source = GltfSnapshot { schema: STDIO_GLTF_DOCUMENT_SCHEMA.into(), document: semio_framework_pack_json::from_json_str(&document.to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap(), buffers: Vec::new(), source_form: GltfSourceForm::Json, omitted_opaque_glb_chunks: false };
    assert_eq!(source.document.samplers[0].wrap_s, case["input"]["wrapS"].as_u64().unwrap());
    assert_eq!(source.document.materials[0].pbr_metallic_roughness.as_ref().unwrap().base_color_texture.as_ref().unwrap().tex_coord, 1);
    let mesh = ::semio_framework_async::poll::resolve_ready(SemioMeshFromGltf::deserialize(&source)).unwrap();
    let output = ::semio_framework_async::poll::resolve_ready(SemioMeshToGltf::serialize(&mesh)).unwrap();
    let binding = output.document.materials[0].pbr_metallic_roughness.as_ref().unwrap().base_color_texture.as_ref().unwrap();
    assert_eq!(output.document.textures[binding.index].sampler, None);
    assert_eq!(binding.tex_coord as u64, case["currentOutput"]["texCoord"].as_u64().unwrap());
}

#[test]
fn embedded_images_use_aligned_views_and_enforce_buffer_budget() {
    let mut original = sample_semio_mesh();
    original.textures[0].bytes = vec![1, 2, 3];
    original.textures.push(SemioTexture { id: "second".into(), mime: "image/jpeg".into(), bytes: vec![4,5,6,7,8] });
    let output = SemioMeshToGltf::serialize_with_embedded_images(&original, 4096).unwrap();
    for (index, image) in output.document.images.iter().enumerate() {
        assert_eq!(image.uri, None);
        let view = &output.document.buffer_views[image.buffer_view.unwrap()];
        assert_eq!(view.byte_offset % 4, 0);
        assert_eq!(&output.buffers[0][view.byte_offset..view.byte_offset + view.byte_length], original.textures[index].bytes);
    }
    assert!(SemioMeshToGltf::serialize_with_embedded_images(&original, output.buffers[0].len() - 1).is_err());
    let json = ::semio_framework_async::poll::resolve_ready(SemioMeshToGltf::serialize(&original)).unwrap();
    assert!(json.document.images.iter().all(|image| image.uri.as_deref().is_some_and(|uri| uri.starts_with("data:"))));
}
