//! 🔀️ Appending a second document: every collection is added behind the open one's with all its indices remapped, also those
//! in `extensions`, and the roots of its shown scene join the shown scene.

use super::nodes::post_order;
use super::unused::light_records;
use super::*;
use crate::standards::v2_0::subsets::any::schema::modules::mutation_support::top_level_collections::remap_texture_references;
use semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::io::view_bytes;

const TEXTURE_SOURCES: [&str; 4] = ["EXT_texture_webp", "EXT_texture_avif", "KHR_texture_basisu", "MSFT_texture_dds"];
const MESHOPT: [&str; 2] = ["EXT_meshopt_compression", "KHR_meshopt_compression"];

fn invalid(pointer: &str) -> GltfCompositeError {
    refuse("gltf.composite.invalid-source", pointer, "The added file has broken references.", "Die hinzugefügte Datei enthält fehlerhafte Verweise.")
}

/// 🔎️ Every index of `source` addresses an entry of its own collections.
fn check(source: &GltfDocument) -> Result<(), GltfCompositeError> {
    let within = |index: Option<usize>, length: usize, pointer: &str| match index {
        Some(index) if index >= length => Err(invalid(pointer)),
        _ => Ok(()),
    };
    hierarchy(source).map_err(|_| invalid("/nodes"))?;
    for node in &source.nodes {
        within(node.mesh, source.meshes.len(), "/nodes")?;
        within(node.camera, source.cameras.len(), "/nodes")?;
        within(node.skin, source.skins.len(), "/nodes")?;
        within(index_of(member(member(node.extensions.as_ref(), LIGHTS), "light")), light_records(source).len(), "/nodes")?;
    }
    for primitive in source.meshes.iter().flat_map(|mesh| &mesh.primitives) {
        for accessor in primitive.attributes.iter().chain(primitive.targets.iter().flat_map(|target| &target.0)).map(|(_, accessor)| *accessor).chain(primitive.indices) {
            within(Some(accessor), source.accessors.len(), "/meshes")?;
        }
        within(primitive.material, source.materials.len(), "/meshes")?;
        within(index_of(member(member(primitive.extensions.as_ref(), "KHR_draco_mesh_compression"), "bufferView")), source.buffer_views.len(), "/meshes")?;
    }
    for material in &source.materials {
        let surface = material.pbr_metallic_roughness.iter().flat_map(|surface| [&surface.base_color_texture, &surface.metallic_roughness_texture]).flatten().map(|info| info.index);
        let others = material.normal_texture.iter().map(|info| info.index).chain(material.occlusion_texture.iter().map(|info| info.index)).chain(material.emissive_texture.iter().map(|info| info.index));
        for texture in surface.chain(others) {
            within(Some(texture), source.textures.len(), "/materials")?;
        }
    }
    for texture in &source.textures {
        within(texture.source, source.images.len(), "/textures")?;
        within(texture.sampler, source.samplers.len(), "/textures")?;
    }
    for image in &source.images {
        within(image.buffer_view, source.buffer_views.len(), "/images")?;
    }
    for accessor in &source.accessors {
        within(accessor.buffer_view, source.buffer_views.len(), "/accessors")?;
        within(accessor.sparse.as_ref().map(|sparse| sparse.indices.buffer_view), source.buffer_views.len(), "/accessors")?;
        within(accessor.sparse.as_ref().map(|sparse| sparse.values.buffer_view), source.buffer_views.len(), "/accessors")?;
    }
    for skin in &source.skins {
        within(skin.inverse_bind_matrices, source.accessors.len(), "/skins")?;
    }
    for animation in &source.animations {
        for sampler in &animation.samplers {
            within(Some(sampler.input), source.accessors.len(), "/animations")?;
            within(Some(sampler.output), source.accessors.len(), "/animations")?;
        }
        for channel in &animation.channels {
            within(Some(channel.sampler), animation.samplers.len(), "/animations")?;
        }
    }
    Ok(())
}

/// 🔀️ Adds everything `source` holds to the open document.
pub fn append_snapshot(snapshot: &GltfSnapshot, source: &GltfSnapshot) -> GltfCompositeResult {
    let (into, from) = (&snapshot.document, &source.document);
    check(from)?;
    if from.extensions_used.iter().any(|name| name == "KHR_animation_pointer") {
        return Err(refuse("gltf.composite.animation-pointer", "/extensionsUsed", "Files with animation pointers cannot be added to a scene.", "Dateien mit Animationszeigern können nicht zu einer Szene hinzugefügt werden."));
    }
    let (accessors, samplers, images, textures) = (into.accessors.len(), into.samplers.len(), into.images.len(), into.textures.len());
    let (materials, meshes, cameras, nodes, skins) = (into.materials.len(), into.meshes.len(), into.cameras.len(), into.nodes.len(), into.skins.len());
    let lights = light_records(into).len();
    let variants = items(member(member(into.extensions.as_ref(), VARIANTS), "variants"));
    let mut mutations = Vec::new();

    let mut views = Vec::with_capacity(from.buffer_views.len());
    if !from.buffer_views.is_empty() {
        let mut binary = Binary::new(snapshot)?;
        for (index, view) in from.buffer_views.iter().enumerate() {
            if view.byte_length > MAXIMUM_EMBEDDED_BYTES {
                return Err(invalid("/bufferViews"));
            }
            let bytes = view_bytes(from, &source.buffers, index).map_err(|_| invalid("/bufferViews"))?;
            views.push(binary.view(&bytes, view.target, view.byte_stride)?);
        }
        for (view, record) in from.buffer_views.iter().zip(&mut binary.views) {
            record.name = view.name.clone();
            record.extras = view.extras.clone();
            record.extensions = MESHOPT.iter().fold(view.extensions.clone(), |extensions, name| extensions.and_then(|value| with_member(Some(&value), name, None)));
        }
        binary.finish(&mut mutations);
    }
    let view = |index: usize| views.get(index).copied().unwrap_or(index);
    for (index, accessor) in from.accessors.iter().enumerate() {
        let mut record = accessor.clone();
        record.buffer_view = record.buffer_view.map(view);
        if let Some(sparse) = &mut record.sparse {
            sparse.indices.buffer_view = view(sparse.indices.buffer_view);
            sparse.values.buffer_view = view(sparse.values.buffer_view);
        }
        mutations.push(kinds::create_accessor::mutation(kinds::create_accessor::GltfCreateAccessorPayload { restoring: false, position: accessors + index, component_type: record.component_type, count: record.count, kind: record.kind, accessor: Some(Box::new(record)) }));
    }
    for (index, sampler) in from.samplers.iter().enumerate() {
        mutations.push(kinds::create_sampler::mutation(kinds::create_sampler::GltfCreateSamplerPayload { position: samplers + index, sampler: Some(Box::new(sampler.clone())) }));
    }
    for (index, image) in from.images.iter().enumerate() {
        let mut record = image.clone();
        record.buffer_view = record.buffer_view.map(view);
        mutations.push(kinds::create_image::mutation(kinds::create_image::GltfCreateImagePayload { restoring: false, position: images + index, image: Some(Box::new(record)) }));
    }
    for (index, texture) in from.textures.iter().enumerate() {
        let mut record = texture.clone();
        record.source = record.source.map(|source| source + images);
        record.sampler = record.sampler.map(|sampler| sampler + samplers);
        record.extensions = record.extensions.map(|value| TEXTURE_SOURCES.iter().fold(value, |value, name| map_indices(&value, &[*name, "source"], &|source| Some(source + images))));
        mutations.push(kinds::create_texture::mutation(kinds::create_texture::GltfCreateTexturePayload { restoring: false, position: textures + index, texture: Some(Box::new(record)) }));
    }
    for (index, material) in from.materials.iter().enumerate() {
        let mut record = material.clone();
        if let Some(surface) = &mut record.pbr_metallic_roughness {
            surface.base_color_texture.iter_mut().for_each(|info| info.index += textures);
            surface.metallic_roughness_texture.iter_mut().for_each(|info| info.index += textures);
        }
        record.normal_texture.iter_mut().for_each(|info| info.index += textures);
        record.occlusion_texture.iter_mut().for_each(|info| info.index += textures);
        record.emissive_texture.iter_mut().for_each(|info| info.index += textures);
        record.extensions = record.extensions.map(|value| remap_texture_references(&value, &mut |texture| Some(texture + textures)));
        mutations.push(kinds::create_material::mutation(kinds::create_material::GltfCreateMaterialPayload { restoring: false, position: materials + index, material: Some(Box::new(record)) }));
    }
    for (index, mesh) in from.meshes.iter().enumerate() {
        let mut record = mesh.clone();
        for primitive in &mut record.primitives {
            primitive.attributes.iter_mut().chain(primitive.targets.iter_mut().flat_map(|target| &mut target.0)).for_each(|(_, accessor)| *accessor += accessors);
            primitive.indices = primitive.indices.map(|accessor| accessor + accessors);
            primitive.material = primitive.material.map(|material| material + materials);
            primitive.extensions = primitive.extensions.take().map(|value| {
                let value = map_indices(&value, &["KHR_draco_mesh_compression", "bufferView"], &|index| Some(view(index)));
                let value = map_indices(&value, &[VARIANTS, "mappings", "*", "material"], &|material| Some(material + materials));
                map_indices(&value, &[VARIANTS, "mappings", "*", "variants"], &|variant| Some(variant + variants.len()))
            });
        }
        mutations.push(kinds::create_mesh::mutation(kinds::create_mesh::GltfCreateMeshPayload { restoring: false, position: meshes + index, mesh: Some(Box::new(record)) }));
    }
    for (index, camera) in from.cameras.iter().enumerate() {
        mutations.push(kinds::create_camera::mutation(kinds::create_camera::GltfCreateCameraPayload { position: cameras + index, projection: camera.projection.clone(), camera: Some(Box::new(camera.clone())) }));
    }
    let roots: Vec<usize> = {
        let below: BTreeSet<usize> = from.nodes.iter().flat_map(|node| node.children.iter().copied()).collect();
        (0..from.nodes.len()).filter(|index| !below.contains(index)).collect()
    };
    let order = post_order(from, &roots);
    let mut placed = vec![0; from.nodes.len()];
    for (position, index) in order.iter().enumerate() {
        placed[*index] = nodes + position;
    }
    let node = |index: usize| placed.get(index).copied();
    for index in &order {
        let mut record = from.nodes[*index].clone();
        record.children = record.children.iter().filter_map(|child| node(*child)).collect();
        record.mesh = record.mesh.map(|mesh| mesh + meshes);
        record.camera = record.camera.map(|camera| camera + cameras);
        record.skin = None;
        record.extensions = record.extensions.map(|value| {
            let value = map_indices(&value, &[LIGHTS, "light"], &|light| Some(light + lights));
            let value = map_indices(&value, &["EXT_mesh_gpu_instancing", "attributes", "*"], &|accessor| Some(accessor + accessors));
            map_indices(&value, &["MSFT_lod", "ids"], &node)
        });
        create_node(&mut mutations, placed[*index], record);
    }
    for (index, skin) in from.skins.iter().enumerate() {
        let mut record = skin.clone();
        record.joints = record.joints.iter().filter_map(|joint| node(*joint)).collect();
        record.skeleton = record.skeleton.and_then(node);
        record.inverse_bind_matrices = record.inverse_bind_matrices.map(|accessor| accessor + accessors);
        mutations.push(kinds::create_skin::mutation(kinds::create_skin::GltfCreateSkinPayload { restoring: false, position: skins + index, skin: Some(Box::new(record)) }));
    }
    for index in &order {
        if let Some(skin) = from.nodes[*index].skin {
            mutations.push(kinds::bind_node_skin::mutation(kinds::bind_node_skin::GltfBindNodeSkinPayload { restoring: false, node: placed[*index], skin: skin + skins }));
        }
    }
    for (index, animation) in from.animations.iter().enumerate() {
        let mut record = animation.clone();
        for sampler in &mut record.samplers {
            sampler.input += accessors;
            sampler.output += accessors;
        }
        for channel in &mut record.channels {
            channel.target.node = channel.target.node.and_then(node);
        }
        mutations.push(kinds::create_animation::mutation(kinds::create_animation::GltfCreateAnimationPayload { restoring: false, position: into.animations.len() + index, animation: Some(Box::new(record)) }));
    }

    let shown = shown_scene(from).map(|scene| &from.scenes[scene]);
    let joining: Vec<usize> = match shown {
        Some(scene) => roots.iter().copied().filter(|root| scene.nodes.contains(root)).collect(),
        None => roots.clone(),
    };
    if !joining.is_empty() {
        let (scene, count) = joined_scene(into, &mut mutations);
        for (offset, root) in joining.iter().enumerate() {
            bind_root(&mut mutations, scene, placed[*root], count + offset);
        }
    }

    let mut data = into.extensions.clone();
    let added = light_records(from);
    if !added.is_empty() {
        let records: Vec<GltfJson> = light_records(into).iter().chain(added).cloned().collect();
        let extension = with_member(member(data.as_ref(), LIGHTS), "lights", Some(GltfJson::Array(records)));
        data = with_member(data.as_ref(), LIGHTS, extension);
    }
    let added = items(member(member(from.extensions.as_ref(), VARIANTS), "variants"));
    if !added.is_empty() {
        let records: Vec<GltfJson> = variants.iter().chain(added).cloned().collect();
        let extension = with_member(member(data.as_ref(), VARIANTS), "variants", Some(GltfJson::Array(records)));
        data = with_member(data.as_ref(), VARIANTS, extension);
    }
    if data != into.extensions {
        mutations.push(kinds::change_document_extension_data::mutation(kinds::change_document_extension_data::GltfChangeDocumentExtensionDataPayload { data }));
    }
    let mut declarations = Declarations::new(into);
    for name in from.extensions_used.iter().filter(|name| !MESHOPT.contains(&name.as_str())) {
        declarations.declare(&mut mutations, name, from.extensions_required.contains(name));
    }
    Ok(mutations)
}
