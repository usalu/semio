//! 🔁️ Every mutation kind, applied to a document with absent, spelled-out default and invalid imported values, is undone by
//! its inverse to the exact snapshot, within the rows its payload schema declares.

use crate::standards::v2_0::subsets::any::io::text::mutations::apply_gltf_mutation;
use crate::standards::v2_0::subsets::any::schema::mutations as kinds;
use crate::standards::v2_0::subsets::any::schema::mutations::GltfMutation;
use protocol::SemanticMutation;
use semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::io::b64_encode;
use semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::io::import::parse_gltf_document;
use semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::schema::snapshot::*;
use semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::schema::snapshot::GltfSnapshot;
use std::collections::BTreeSet;

macro_rules! m {
    ($module:ident, $payload:ident { $($field:tt)* }) => {
        kinds::$module::mutation::<GltfMutation>(kinds::$module::$payload { $($field)* })
    };
}

/// ♊️ Edits that yield equal rows glTF allows are applied, and a document with a dangling default scene stays editable.
#[test]
fn equal_rows_and_a_dangling_default_scene_do_not_block_edits() {
    let [base, _, broken, twin] = bases();
    let copy = Some(Box::new(base.document.meshes[1].primitives[0].targets[0].clone()));
    let next = apply_gltf_mutation(&base, &m!(create_morph_target, GltfCreateMorphTargetPayload { restoring: false, mesh: 1, primitive: 0, position: 0, target: copy })).unwrap();
    assert_eq!(next.document.meshes[1].primitives[0].targets[0], next.document.meshes[1].primitives[0].targets[1]);
    let moved = apply_gltf_mutation(&twin, &m!(move_morph_target, GltfMoveMorphTargetPayload { mesh: 1, primitive: 0, target: 2, position: 0 })).unwrap();
    assert_eq!(moved.document.meshes[1].primitives[0].targets[0], twin.document.meshes[1].primitives[0].targets[2]);
    let same = &base.document.animations[0].samplers[1];
    let next = apply_gltf_mutation(&base, &m!(change_animation_sampler, GltfChangeAnimationSamplerPayload { restoring: false, animation: 0, sampler: 0, input: same.input, output: same.output, interpolation: same.interpolation })).unwrap();
    assert_eq!(next.document.animations[0].samplers[0], next.document.animations[0].samplers[1]);
    let renamed = apply_gltf_mutation(&broken, &m!(change_node_name, GltfChangeNodeNamePayload { node: 0, value: text() })).unwrap();
    assert_eq!((renamed.document.nodes[0].name.clone(), renamed.document.scene), (text(), Some(99)));
}

/// ♊️ Renumbering the nodes applies and inverts while children, joints and scene roots are listed twice.
#[test]
fn moving_nodes_keeps_lists_that_repeat() {
    let [mut base, ..] = bases();
    base.document.nodes[0].children = vec![1, 2, 2];
    base.document.scenes[0].nodes = vec![0, 4, 4];
    let order = (0..base.document.nodes.len()).rev().collect();
    for mutation in [m!(move_node, GltfMoveNodePayload { index: 2, position: 0 }), m!(move_node, GltfMoveNodePayload { index: 0, position: 4 }), m!(reorder_nodes, GltfReorderNodesPayload { order })] {
        let next = apply_gltf_mutation(&base, &mutation).unwrap();
        let inverse = <GltfMutation as protocol::ColdMutation<GltfSnapshot>>::inverse(&mutation, &base).unwrap();
        assert_eq!(inverse.iter().rev().try_fold(next, |state, row| apply_gltf_mutation(&state, row)).unwrap(), base, "{mutation:?}");
    }
}

/// 🪢️ `base` as an importer may hand it over, with a dangling index in every kind of reference.
fn dangling(base: &GltfSnapshot) -> GltfSnapshot {
    let mut broken = base.clone();
    let document = &mut broken.document;
    (document.textures[0].source, document.textures[0].sampler) = (Some(99), Some(99));
    document.images[0].buffer_view = Some(99);
    let material = &mut document.materials[0];
    material.normal_texture.iter_mut().for_each(|info| info.index = 99);
    material.occlusion_texture.iter_mut().for_each(|info| info.index = 99);
    material.emissive_texture.iter_mut().for_each(|info| info.index = 99);
    let surface = document.materials[2].pbr_metallic_roughness.iter_mut();
    surface.for_each(|surface| surface.base_color_texture.iter_mut().chain(&mut surface.metallic_roughness_texture).for_each(|info| info.index = 99));
    let channel = &mut document.animations[0].channels[0];
    (channel.sampler, channel.target.node) = (99, Some(99));
    let sampler = &mut document.animations[0].samplers[0];
    (sampler.input, sampler.output) = (99, 98);
    let skin = &mut document.skins[0];
    (skin.joints, skin.skeleton, skin.inverse_bind_matrices) = (vec![99], Some(99), Some(99));
    (document.nodes[1].mesh, document.nodes[1].camera, document.nodes[1].skin) = (Some(99), Some(99), Some(99));
    document.nodes[1].children.push(99);
    document.scenes[0].nodes.push(98);
    let primitive = &mut document.meshes[0].primitives[0];
    (primitive.material, primitive.indices) = (Some(99), Some(99));
    primitive.attributes[1].1 = 99;
    primitive.targets[0].0[1].1 = 99;
    document.scene = Some(99);
    broken
}

/// ♊️ `base` with equal rows: two morph targets and two animation samplers, and a further target that equals them once
/// accessor 1 is gone.
fn repeated(base: &GltfSnapshot) -> GltfSnapshot {
    let mut twin = base.clone();
    let primitive = &mut twin.document.meshes[1].primitives[0];
    primitive.targets = vec![primitive.targets[0].clone(), primitive.targets[0].clone(), primitive.targets[1].clone()];
    primitive.targets.push(GltfMorphTarget(vec![("POSITION".to_string(), 0)]));
    let samplers = &mut twin.document.animations[0].samplers;
    samplers[1] = samplers[0].clone();
    twin
}

/// 🧺️ The kinds that renumber a whole collection: a change they plan must also apply.
const RENUMBERING: [&str; 39] = [
    "delete-scene", "delete-node", "delete-mesh", "delete-accessor", "delete-buffer-view", "delete-buffer", "delete-material", "delete-texture", "delete-image", "delete-sampler", "delete-skin", "delete-animation", "delete-camera",
    "move-scene", "move-node", "move-mesh", "move-accessor", "move-buffer-view", "move-buffer", "move-material", "move-texture", "move-image", "move-sampler", "move-skin", "move-animation", "move-camera",
    "reorder-scenes", "reorder-nodes", "reorder-meshes", "reorder-accessors", "reorder-buffer-views", "reorder-buffers", "reorder-materials", "reorder-textures", "reorder-images", "reorder-samplers", "reorder-skins", "reorder-animations", "reorder-cameras",
];

fn bases() -> [GltfSnapshot; 4] {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🔣️.json")).unwrap();
    let mut base = parse_gltf_document(fixture["document"].to_string().as_bytes()).unwrap();
    for (index, bytes) in fixture["buffers"].as_object().unwrap() {
        base.buffers[index.parse::<usize>().unwrap()] = bytes.as_array().unwrap().iter().map(|byte| byte.as_u64().unwrap() as u8).collect();
    }
    let mut bare = base.clone();
    bare.document.scene = None;
    bare.document.extensions = None;
    bare.document.extras = None;
    bare.document.asset.generator = None;
    for node in &mut bare.document.nodes {
        node.extensions = None;
        node.extras = None;
    }
    let broken = dangling(&base);
    let twin = repeated(&base);
    [base, bare, broken, twin]
}

fn text() -> Option<String> {
    Some("new".to_string())
}

fn json() -> GltfJson {
    GltfJson::Object(vec![("VENDOR_z".to_string(), GltfJson::Bool(true))])
}

macro_rules! presences {
    ($list:ident, $module:ident, $payload:ident { $($target:tt)* }) => {
        $list.push(m!($module, $payload { $($target)*, data: kinds::$module::GltfDataPresence::Absent }));
        $list.push(m!($module, $payload { $($target)*, data: kinds::$module::GltfDataPresence::Present { value: json() } }));
    };
}

fn mutations(base: &GltfSnapshot) -> Vec<GltfMutation> {
    let document = &base.document;
    let mut list = Vec::new();
    macro_rules! collection {
        ($length:expr, $delete:ident $delete_payload:ident, $move:ident $move_payload:ident, $reorder:ident $reorder_payload:ident) => {
            let length = $length;
            for index in 0..length {
                list.push(m!($delete, $delete_payload { index }));
                list.push(m!($move, $move_payload { index, position: 0 }));
                list.push(m!($move, $move_payload { index, position: length - 1 }));
            }
            list.push(m!($reorder, $reorder_payload { order: (0..length).rev().collect() }));
        };
    }
    collection!(document.scenes.len(), delete_scene GltfDeleteScenePayload, move_scene GltfMoveScenePayload, reorder_scenes GltfReorderScenesPayload);
    collection!(document.nodes.len(), delete_node GltfDeleteNodePayload, move_node GltfMoveNodePayload, reorder_nodes GltfReorderNodesPayload);
    collection!(document.meshes.len(), delete_mesh GltfDeleteMeshPayload, move_mesh GltfMoveMeshPayload, reorder_meshes GltfReorderMeshesPayload);
    collection!(document.accessors.len(), delete_accessor GltfDeleteAccessorPayload, move_accessor GltfMoveAccessorPayload, reorder_accessors GltfReorderAccessorsPayload);
    collection!(document.buffer_views.len(), delete_buffer_view GltfDeleteBufferViewPayload, move_buffer_view GltfMoveBufferViewPayload, reorder_buffer_views GltfReorderBufferViewsPayload);
    collection!(document.buffers.len(), delete_buffer GltfDeleteBufferPayload, move_buffer GltfMoveBufferPayload, reorder_buffers GltfReorderBuffersPayload);
    collection!(document.materials.len(), delete_material GltfDeleteMaterialPayload, move_material GltfMoveMaterialPayload, reorder_materials GltfReorderMaterialsPayload);
    collection!(document.textures.len(), delete_texture GltfDeleteTexturePayload, move_texture GltfMoveTexturePayload, reorder_textures GltfReorderTexturesPayload);
    collection!(document.images.len(), delete_image GltfDeleteImagePayload, move_image GltfMoveImagePayload, reorder_images GltfReorderImagesPayload);
    collection!(document.samplers.len(), delete_sampler GltfDeleteSamplerPayload, move_sampler GltfMoveSamplerPayload, reorder_samplers GltfReorderSamplersPayload);
    collection!(document.skins.len(), delete_skin GltfDeleteSkinPayload, move_skin GltfMoveSkinPayload, reorder_skins GltfReorderSkinsPayload);
    collection!(document.animations.len(), delete_animation GltfDeleteAnimationPayload, move_animation GltfMoveAnimationPayload, reorder_animations GltfReorderAnimationsPayload);
    collection!(document.cameras.len(), delete_camera GltfDeleteCameraPayload, move_camera GltfMoveCameraPayload, reorder_cameras GltfReorderCamerasPayload);

    list.push(m!(create_scene, GltfCreateScenePayload { restoring: false, position: 0, scene: None }));
    list.push(m!(create_node, GltfCreateNodePayload { restoring: false, position: 0, node: None }));
    list.push(m!(create_mesh, GltfCreateMeshPayload { restoring: false, position: 0, mesh: None }));
    list.push(m!(create_accessor, GltfCreateAccessorPayload { restoring: false, position: 0, component_type: GltfComponentType::Float, count: 1, kind: GltfAccessorType::Scalar, accessor: None }));
    list.push(m!(create_buffer_view, GltfCreateBufferViewPayload { restoring: false, position: 0, buffer: 0, byte_offset: 0, byte_length: 4, buffer_view: None }));
    list.push(m!(create_buffer, GltfCreateBufferPayload { position: 0, bytes: vec![1, 2, 3, 4], buffer: None }));
    list.push(m!(create_material, GltfCreateMaterialPayload { restoring: false, position: 0, material: None }));
    list.push(m!(create_texture, GltfCreateTexturePayload { restoring: false, position: 0, texture: None }));
    list.push(m!(create_image, GltfCreateImagePayload { restoring: false, position: 0, image: None }));
    list.push(m!(create_sampler, GltfCreateSamplerPayload { position: 0, sampler: None }));
    list.push(m!(create_skin, GltfCreateSkinPayload { restoring: false, position: 0, skin: None }));
    list.push(m!(create_animation, GltfCreateAnimationPayload { restoring: false, position: 0, animation: None }));
    list.push(m!(create_camera, GltfCreateCameraPayload { position: 0, projection: document.cameras[2].projection.clone(), camera: None }));

    list.push(m!(change_asset_version, GltfChangeAssetVersionPayload { version: "2.1".to_string() }));
    for value in [None, text()] {
        list.push(m!(change_asset_descriptive_metadata, GltfChangeAssetDescriptiveMetadataPayload { generator: value.clone(), copyright: value.clone(), min_version: value.clone() }));
        list.push(m!(change_node_name, GltfChangeNodeNamePayload { node: 0, value: value.clone() }));
        list.push(m!(change_mesh_name, GltfChangeMeshNamePayload { mesh: 0, value: value.clone() }));
        list.push(m!(change_scene_name, GltfChangeSceneNamePayload { scene: 0, value: value.clone() }));
        list.push(m!(change_material_name, GltfChangeMaterialNamePayload { material: 0, value: value.clone() }));
        list.push(m!(change_animation_name, GltfChangeAnimationNamePayload { animation: 0, value: value.clone() }));
        list.push(m!(change_accessor_name, GltfChangeAccessorNamePayload { accessor: 0, value: value.clone() }));
        list.push(m!(change_buffer_view_name, GltfChangeBufferViewNamePayload { buffer_view: 0, value }));
    }
    for data in [None, Some(json())] {
        list.push(m!(change_asset_extension_data, GltfChangeAssetExtensionDataPayload { data: data.clone() }));
        list.push(m!(change_asset_extra_data, GltfChangeAssetExtraDataPayload { data: data.clone() }));
        list.push(m!(change_document_extension_data, GltfChangeDocumentExtensionDataPayload { data: data.clone() }));
        list.push(m!(change_document_extra_data, GltfChangeDocumentExtraDataPayload { data }));
    }
    for index in [0, 2] {
        presences!(list, change_scene_extension_data, GltfChangeSceneExtensionDataPayload { scene: index });
        presences!(list, change_scene_extra_data, GltfChangeSceneExtraDataPayload { scene: index });
        presences!(list, change_node_extension_data, GltfChangeNodeExtensionDataPayload { node: index });
        presences!(list, change_node_extra_data, GltfChangeNodeExtraDataPayload { node: index });
        presences!(list, change_mesh_extension_data, GltfChangeMeshExtensionDataPayload { mesh: index });
        presences!(list, change_mesh_extra_data, GltfChangeMeshExtraDataPayload { mesh: index });
        presences!(list, change_material_extensions, GltfChangeMaterialExtensionsPayload { material: index });
    }
    presences!(list, change_primitive_extension_data, GltfChangePrimitiveExtensionDataPayload { mesh: 0, primitive: 0 });
    presences!(list, change_primitive_extra_data, GltfChangePrimitiveExtraDataPayload { mesh: 0, primitive: 0 });

    for node in 0..document.nodes.len() {
        for transform in [kinds::change_node_transform::GltfNodeTransform::Matrix { matrix: [2.0; 16] }, kinds::change_node_transform::GltfNodeTransform::Trs { translation: None, rotation: None, scale: Some([1.0; 3]) }] {
            list.push(m!(change_node_transform, GltfTransformNodePayload { node, transform }));
        }
        list.push(m!(change_node_morph_weights, GltfChangeNodeMorphWeightsPayload { node, weights: Vec::new() }));
        list.push(m!(change_node_morph_weights, GltfChangeNodeMorphWeightsPayload { node, weights: vec![1.0] }));
        list.push(m!(bind_node_mesh, GltfBindNodeMeshPayload { restoring: false, node, mesh: 2 }));
        list.push(m!(unbind_node_mesh, GltfUnbindNodeMeshPayload { node }));
        list.push(m!(bind_node_camera, GltfBindNodeCameraPayload { restoring: false, node, camera: 2 }));
        list.push(m!(unbind_node_camera, GltfUnbindNodeCameraPayload { node }));
        list.push(m!(bind_node_skin, GltfBindNodeSkinPayload { restoring: false, node, skin: 1 }));
        list.push(m!(unbind_node_skin, GltfUnbindNodeSkinPayload { node }));
        list.push(m!(move_node_parent, GltfReparentNodePayload { parent: 5, child: node, position: 0 }));
        list.push(m!(bind_node_child, GltfBindNodeChildPayload { restoring: false, parent: 5, child: node, position: 0 }));
        list.push(m!(bind_scene_root_node, GltfBindSceneRootNodePayload { restoring: false, scene: 2, node, position: 0 }));
    }
    list.push(m!(unbind_node_child, GltfUnbindNodeChildPayload { parent: 0, child: 2 }));
    list.push(m!(move_node_child, GltfMoveNodeChildPayload { parent: 0, child: 2, position: 0 }));
    list.push(m!(reorder_node_children, GltfReorderNodeChildrenPayload { parent: 0, order: vec![2, 1] }));
    list.push(m!(unbind_scene_root_node, GltfUnbindSceneRootNodePayload { scene: 0, node: 4 }));
    list.push(m!(move_scene_root_node, GltfMoveSceneRootNodePayload { scene: 0, node: 4, position: 0 }));
    list.push(m!(reorder_scene_root_nodes, GltfReorderSceneRootNodesPayload { scene: 0, order: vec![4, 0] }));
    list.push(m!(unbind_node_child, GltfUnbindNodeChildPayload { parent: 1, child: 99 }));
    list.push(m!(unbind_scene_root_node, GltfUnbindSceneRootNodePayload { scene: 0, node: 98 }));
    list.push(m!(bind_default_scene, GltfBindDefaultScenePayload { restoring: false, scene: 1 }));
    list.push(m!(unbind_default_scene, GltfUnbindDefaultScenePayload {}));

    list.push(m!(change_mesh_morph_weights, GltfChangeMeshMorphWeightsPayload { mesh: 0, weights: vec![1.0, 1.0] }));
    list.push(m!(change_mesh_morph_weights, GltfChangeMeshMorphWeightsPayload { mesh: 0, weights: Vec::new() }));
    list.push(m!(create_primitive, GltfCreatePrimitivePayload { restoring: false, mesh: 0, position: 0, primitive: None }));
    list.push(m!(delete_primitive, GltfDeletePrimitivePayload { mesh: 0, primitive: 0 }));
    list.push(m!(move_primitive, GltfMovePrimitivePayload { mesh: 0, primitive: 1, position: 0 }));
    list.push(m!(reorder_primitives, GltfReorderPrimitivesPayload { mesh: 0, order: vec![1, 0] }));
    list.push(m!(change_primitive_topology_mode, GltfChangePrimitiveTopologyModePayload { mesh: 0, primitive: 0, mode: None }));
    list.push(m!(change_primitive_topology_mode, GltfChangePrimitiveTopologyModePayload { mesh: 0, primitive: 1, mode: Some(1) }));
    list.push(m!(bind_primitive_material, GltfBindPrimitiveMaterialPayload { restoring: false, mesh: 0, primitive: 1, material: 2 }));
    list.push(m!(unbind_primitive_material, GltfUnbindPrimitiveMaterialPayload { mesh: 0, primitive: 0 }));
    list.push(m!(bind_primitive_indices, GltfBindPrimitiveIndicesPayload { restoring: false, mesh: 0, primitive: 1, accessor: 2 }));
    list.push(m!(unbind_primitive_indices, GltfUnbindPrimitiveIndicesPayload { mesh: 0, primitive: 0 }));
    let semantic = || "NORMAL".to_string();
    list.push(m!(bind_primitive_attribute, GltfBindPrimitiveAttributePayload { restoring: false, mesh: 0, primitive: 1, semantic: semantic(), accessor: 1 }));
    list.push(m!(unbind_primitive_attribute, GltfUnbindPrimitiveAttributePayload { mesh: 0, primitive: 0, semantic: semantic() }));
    list.push(m!(move_primitive_attribute, GltfMovePrimitiveAttributePayload { mesh: 0, primitive: 0, semantic: semantic(), position: 0 }));
    list.push(m!(reorder_primitive_attributes, GltfReorderPrimitiveAttributesPayload { mesh: 0, primitive: 0, order: vec![semantic(), "POSITION".to_string()] }));
    list.push(m!(create_morph_target, GltfCreateMorphTargetPayload { restoring: false, mesh: 0, primitive: 0, position: 0, target: None }));
    list.push(m!(delete_morph_target, GltfDeleteMorphTargetPayload { mesh: 0, primitive: 0, target: 0 }));
    list.push(m!(move_morph_target, GltfMoveMorphTargetPayload { mesh: 0, primitive: 0, target: 1, position: 0 }));
    list.push(m!(reorder_morph_targets, GltfReorderMorphTargetsPayload { mesh: 0, primitive: 0, order: vec![1, 0] }));
    list.push(m!(bind_morph_target_attribute, GltfBindMorphTargetAttributePayload { restoring: false, mesh: 0, primitive: 0, target: 1, semantic: semantic(), accessor: 1 }));
    list.push(m!(unbind_morph_target_attribute, GltfUnbindMorphTargetAttributePayload { mesh: 0, primitive: 0, target: 0, semantic: semantic() }));
    list.push(m!(move_morph_target_attribute, GltfMoveMorphTargetAttributePayload { mesh: 0, primitive: 0, target: 0, semantic: semantic(), position: 0 }));
    list.push(m!(reorder_morph_target_attributes, GltfReorderMorphTargetAttributesPayload { mesh: 0, primitive: 0, target: 0, order: vec![semantic(), "POSITION".to_string()] }));

    let targets = document.meshes[1].primitives[0].targets.len();
    for target in 0..targets {
        list.push(m!(create_morph_target, GltfCreateMorphTargetPayload { restoring: false, mesh: 1, primitive: 0, position: target, target: Some(Box::new(document.meshes[1].primitives[0].targets[target].clone())) }));
        list.push(m!(delete_morph_target, GltfDeleteMorphTargetPayload { mesh: 1, primitive: 0, target }));
        list.push(m!(move_morph_target, GltfMoveMorphTargetPayload { mesh: 1, primitive: 0, target, position: targets - 1 }));
        list.push(m!(unbind_morph_target_attribute, GltfUnbindMorphTargetAttributePayload { mesh: 1, primitive: 0, target, semantic: semantic() }));
        list.push(m!(bind_morph_target_attribute, GltfBindMorphTargetAttributePayload { restoring: false, mesh: 1, primitive: 0, target, semantic: "TANGENT".to_string(), accessor: 1 }));
        list.push(m!(move_morph_target_attribute, GltfMoveMorphTargetAttributePayload { mesh: 1, primitive: 0, target, semantic: semantic(), position: 0 }));
    }
    list.push(m!(reorder_morph_targets, GltfReorderMorphTargetsPayload { mesh: 1, primitive: 0, order: (0..targets).rev().collect() }));

    for material in 0..document.materials.len() {
        for prune in [false, true] {
            for value in [[1.0; 4], [0.5, 0.5, 0.5, 1.0]] {
                list.push(m!(change_material_base_color, GltfChangeMaterialBaseColorPayload { material, value, prune }));
            }
            for metallic in [1.0, 0.25] {
                list.push(m!(change_material_metallic_roughness, GltfChangeMaterialMetallicRoughnessPayload { material, metallic, roughness: 1.0, prune }));
            }
            for slot in [kinds::change_material_texture::GltfMaterialTextureSlot::BaseColor, kinds::change_material_texture::GltfMaterialTextureSlot::MetallicRoughness, kinds::change_material_texture::GltfMaterialTextureSlot::Normal, kinds::change_material_texture::GltfMaterialTextureSlot::Occlusion, kinds::change_material_texture::GltfMaterialTextureSlot::Emissive] {
                for binding in [None, Some(GltfTextureInfo { index: 2, tex_coord: 1, extensions: None, extras: None })] {
                    list.push(m!(change_material_texture, GltfChangeMaterialTexturePayload { restoring: false, material, slot, binding, prune }));
                }
            }
        }
        list.push(m!(change_material_emissive, GltfChangeMaterialEmissivePayload { material, value: [0.5; 3] }));
        list.push(m!(change_material_alpha_cutoff, GltfChangeMaterialAlphaCutoffPayload { material, value: 0.25 }));
        list.push(m!(change_material_normal_scale, GltfChangeMaterialNormalScalePayload { material, value: 1.0 }));
        list.push(m!(change_material_occlusion_strength, GltfChangeMaterialOcclusionStrengthPayload { material, value: 1.0 }));
        list.push(m!(change_material_alpha_mode, GltfChangeMaterialAlphaModePayload { material, alpha_mode: GltfAlphaMode::Blend }));
        list.push(m!(change_material_double_sided, GltfChangeMaterialDoubleSidedPayload { material, double_sided: true }));
        list.push(m!(change_material_double_sided, GltfChangeMaterialDoubleSidedPayload { material, double_sided: false }));
    }
    for texture in 0..document.textures.len() {
        list.push(m!(change_texture, GltfChangeTexturePayload { restoring: false, texture, name: text(), source: None, sampler: None }));
        list.push(m!(change_texture, GltfChangeTexturePayload { restoring: false, texture, name: None, source: Some(3), sampler: Some(2) }));
    }
    for sampler in 0..document.samplers.len() {
        list.push(m!(change_sampler, GltfChangeSamplerPayload { sampler, name: None, mag_filter: None, min_filter: None, wrap_s: 10497, wrap_t: 33071 }));
    }
    for image in 0..document.images.len() {
        list.push(m!(change_image, GltfChangeImagePayload { restoring: false, image, name: text(), mime_type: Some("image/png".to_string()), uri: None, buffer_view: Some(3) }));
    }
    for camera in 0..document.cameras.len() {
        list.push(m!(change_camera, GltfChangeCameraPayload { camera, name: None, projection: document.cameras[2].projection.clone() }));
    }
    for skin in 0..document.skins.len() {
        list.push(m!(change_skin, GltfChangeSkinPayload { restoring: false, skin, name: None, joints: vec![3], skeleton: None, inverse_bind_matrices: None }));
    }
    for channel in 0..document.animations[0].channels.len() {
        list.push(m!(change_animation_channel, GltfChangeAnimationChannelPayload { restoring: false, animation: 0, channel, sampler: 1, node: Some(3), path: GltfAnimationPath::Rotation }));
    }
    if let Some(sampler) = document.animations[0].samplers.first() {
        let channel = GltfAnimationChannel { sampler: document.animations[0].samplers.len(), target: GltfAnimationChannelTarget { node: Some(3), path: GltfAnimationPath::Scale, extensions: None, extras: None }, extensions: None, extras: None };
        list.push(m!(change_animation_track, GltfChangeAnimationTrackPayload { animation: 0, sampler: Box::new(sampler.clone()), channel: Box::new(channel), remove: false }));
    }
    let twin = &document.animations[0].samplers[1];
    list.push(m!(change_animation_sampler, GltfChangeAnimationSamplerPayload { restoring: false, animation: 0, sampler: 0, input: twin.input, output: twin.output, interpolation: twin.interpolation }));
    list.push(m!(change_animation_sampler, GltfChangeAnimationSamplerPayload { restoring: false, animation: 0, sampler: 0, input: 0, output: 4, interpolation: GltfInterpolation::CubicSpline }));

    for buffer in 0..document.buffers.len() {
        list.push(m!(append_buffer_bytes, GltfAppendBufferBytesPayload { buffer, data: b64_encode(&[9, 9, 9, 9]), buffer_view: None }));
        list.push(m!(append_buffer_bytes, GltfAppendBufferBytesPayload { buffer, data: b64_encode(&[9]), buffer_view: Some(Box::new(GltfBufferView { buffer, byte_offset: 0, byte_length: 1, byte_stride: None, target: None, name: None, extensions: None, extras: None })) }));
        let length = document.buffers[buffer].byte_length;
        list.push(m!(remove_buffer_bytes, GltfRemoveBufferBytesPayload { buffer, byte_length: length.saturating_sub(2), remove_buffer_view: false, uri: None }));
        list.push(m!(remove_buffer_bytes, GltfRemoveBufferBytesPayload { buffer, byte_length: length.saturating_sub(2), remove_buffer_view: false, uri: document.buffers[buffer].uri.clone() }));
    }

    for extension in ["VENDOR_w", "VENDOR_x", "VENDOR_y", "KHR_lights_punctual"] {
        let extension = || extension.to_string();
        list.push(m!(add_used_extension, GltfDeclareUsedExtensionPayload { extension: extension(), position: 0 }));
        list.push(m!(remove_used_extension, GltfWithdrawUsedExtensionPayload { extension: extension() }));
        list.push(m!(move_used_extension, GltfMoveUsedExtensionPayload { extension: extension(), position: 0 }));
        list.push(m!(add_required_extension, GltfRequireExtensionPayload { extension: extension(), position: 0 }));
        list.push(m!(remove_required_extension, GltfUnrequireExtensionPayload { extension: extension() }));
        list.push(m!(move_required_extension, GltfMoveRequiredExtensionPayload { extension: extension(), position: 0 }));
    }
    list.push(m!(reorder_used_extensions, GltfReorderUsedExtensionsPayload { order: document.extensions_used.iter().rev().cloned().collect() }));
    list.push(m!(reorder_required_extensions, GltfReorderRequiredExtensionsPayload { order: document.extensions_required.iter().rev().cloned().collect() }));
    list
}

#[test]
fn every_applied_mutation_of_every_kind_is_undone_to_the_exact_snapshot() {
    let mut applied = BTreeSet::new();
    let mut failures = Vec::new();
    for base in bases() {
        for mutation in mutations(&base) {
            let kind = protocol::Mutation::<GltfSnapshot>::descriptor(&mutation).semantic_kind;
            let next = match apply_gltf_mutation(&base, &mutation) {
                Ok(next) => next,
                Err(refusal) => {
                    let planned = <GltfMutation as protocol::ColdMutation<GltfSnapshot>>::diff(&mutation, &base).messages().iter().all(|message| message.level < semio_framework_diagnostic::Severity::Error);
                    if planned && RENUMBERING.contains(&kind) {
                        failures.push(format!("planned but {refusal}: {mutation:?}"));
                    }
                    continue;
                }
            };
            if next == base {
                continue;
            }
            applied.insert(kind);
            let inverse = <GltfMutation as protocol::ColdMutation<GltfSnapshot>>::inverse(&mutation, &base).unwrap();
            let restored = inverse.iter().rev().try_fold(next, |state, row| apply_gltf_mutation(&state, row));
            if inverse.len() > protocol::Mutation::<GltfSnapshot>::inverse_rows(&mutation) {
                failures.push(format!("{} rows for {mutation:?}", inverse.len()));
            }
            match restored {
                Ok(restored) if restored == base => {}
                Ok(_) => failures.push(format!("not restored: {mutation:?}")),
                Err(refusal) => failures.push(format!("{refusal}: {mutation:?}")),
            }
        }
    }
    assert!(failures.is_empty(), "{} failures, first:\n{}", failures.len(), failures.iter().take(40).cloned().collect::<Vec<_>>().join("\n"));
    let missing: Vec<&str> = GltfMutation::kinds().iter().map(|descriptor| descriptor.kind).filter(|kind| !applied.contains(kind)).collect();
    assert!(missing.is_empty(), "kinds never applied: {missing:?}");
}
