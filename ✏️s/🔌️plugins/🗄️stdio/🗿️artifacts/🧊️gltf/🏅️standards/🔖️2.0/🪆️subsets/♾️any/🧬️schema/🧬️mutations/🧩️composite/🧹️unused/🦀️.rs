//! 🧹️ What a document still uses, and the deletion of the rest. The delete mutations rewire the indices `extensions` hold;
//! lights are a document extension, so this module renumbers them.

use super::nodes::replace_animation;
use super::*;
use crate::standards::v2_0::subsets::any::schema::modules::mutation_support::top_level_collections::{pointer_references, texture_references, GltfTopLevelFamily};

/// 🗃️ One set of indices per collection.
#[derive(Default)]
pub(super) struct Items {
    pub meshes: BTreeSet<usize>,
    pub cameras: BTreeSet<usize>,
    pub skins: BTreeSet<usize>,
    pub materials: BTreeSet<usize>,
    pub textures: BTreeSet<usize>,
    pub images: BTreeSet<usize>,
    pub samplers: BTreeSet<usize>,
    pub accessors: BTreeSet<usize>,
    pub views: BTreeSet<usize>,
    pub buffers: BTreeSet<usize>,
    pub lights: BTreeSet<usize>,
}

const TEXTURE_SOURCES: [&str; 4] = ["EXT_texture_webp", "EXT_texture_avif", "KHR_texture_basisu", "MSFT_texture_dds"];
const MESHOPT: [&str; 2] = ["EXT_meshopt_compression", "KHR_meshopt_compression"];

pub(super) fn light_records(document: &GltfDocument) -> &[GltfJson] {
    items(member(member(document.extensions.as_ref(), LIGHTS), "lights"))
}

fn node_light(node: &GltfNode) -> Option<usize> {
    index_of(member(member(node.extensions.as_ref(), LIGHTS), "light"))
}

fn instancing(node: &GltfNode) -> impl Iterator<Item = usize> + '_ {
    let attributes = member(member(node.extensions.as_ref(), "EXT_mesh_gpu_instancing"), "attributes");
    let members: &[(String, GltfJson)] = match attributes {
        Some(GltfJson::Object(members)) => members,
        _ => &[],
    };
    members.iter().filter_map(|(_, value)| index_of(Some(value)))
}

fn primitives(document: &GltfDocument, meshes: impl Fn(usize) -> bool) -> impl Iterator<Item = &GltfPrimitive> {
    document.meshes.iter().enumerate().filter(move |(index, _)| meshes(*index)).flat_map(|(_, mesh)| &mesh.primitives)
}

fn primitive_materials(primitive: &GltfPrimitive) -> impl Iterator<Item = usize> + '_ {
    let mappings = items(member(member(primitive.extensions.as_ref(), VARIANTS), "mappings"));
    primitive.material.into_iter().chain(mappings.iter().filter_map(|mapping| index_of(member(Some(mapping), "material"))))
}

fn primitive_accessors(primitive: &GltfPrimitive) -> impl Iterator<Item = usize> + '_ {
    primitive.attributes.iter().chain(primitive.targets.iter().flat_map(|target| &target.0)).map(|(_, accessor)| *accessor).chain(primitive.indices)
}

fn draco_view(primitive: &GltfPrimitive) -> Option<usize> {
    index_of(member(member(primitive.extensions.as_ref(), "KHR_draco_mesh_compression"), "bufferView"))
}

fn material_textures(material: &GltfMaterial) -> Vec<usize> {
    let surface = material.pbr_metallic_roughness.iter().flat_map(|surface| [&surface.base_color_texture, &surface.metallic_roughness_texture]).flatten().map(|info| info.index);
    let others = material.normal_texture.iter().map(|info| info.index).chain(material.occlusion_texture.iter().map(|info| info.index)).chain(material.emissive_texture.iter().map(|info| info.index));
    let extensions = material.extensions.as_ref().map_or_else(Vec::new, texture_references);
    surface.chain(others).chain(extensions).collect()
}

fn extension_sources(texture: &GltfTexture) -> impl Iterator<Item = usize> + '_ {
    TEXTURE_SOURCES.iter().filter_map(move |name| index_of(member(member(texture.extensions.as_ref(), name), "source")))
}

fn accessor_views(accessor: &GltfAccessor) -> impl Iterator<Item = usize> + '_ {
    accessor.buffer_view.into_iter().chain(accessor.sparse.iter().flat_map(|sparse| [sparse.indices.buffer_view, sparse.values.buffer_view]))
}

fn meshopt(view: &GltfBufferView) -> Option<&GltfJson> {
    MESHOPT.iter().find_map(|name| member(view.extensions.as_ref(), name))
}

fn image_light_sources(document: &GltfDocument) -> impl Iterator<Item = usize> + '_ {
    fn walk(value: &GltfJson, found: &mut Vec<usize>) {
        match value {
            GltfJson::Array(values) => values.iter().for_each(|value| walk(value, found)),
            other => found.extend(index_of(Some(other))),
        }
    }
    let mut found = Vec::new();
    for light in items(member(member(document.extensions.as_ref(), "EXT_lights_image_based"), "lights")) {
        if let Some(images) = member(Some(light), "specularImages") {
            walk(images, &mut found);
        }
    }
    found.into_iter()
}

fn unused(length: usize, used: &BTreeSet<usize>) -> BTreeSet<usize> {
    (0..length).filter(|index| !used.contains(index)).collect()
}

/// 🗑️ Every entry nothing reachable from a node, a skin or an animation refers to.
fn garbage(document: &GltfDocument) -> Items {
    let meshes: BTreeSet<usize> = document.nodes.iter().filter_map(|node| node.mesh).collect();
    let cameras: BTreeSet<usize> = document.nodes.iter().filter_map(|node| node.camera).collect();
    let skins: BTreeSet<usize> = document.nodes.iter().filter_map(|node| node.skin).collect();
    let lights: BTreeSet<usize> = document.nodes.iter().filter_map(node_light).collect();
    let materials: BTreeSet<usize> = primitives(document, |mesh| meshes.contains(&mesh)).flat_map(primitive_materials).collect();
    let textures: BTreeSet<usize> = materials.iter().filter_map(|index| document.materials.get(*index)).flat_map(material_textures).collect();
    let shown = &textures;
    let records = move || shown.iter().filter_map(move |index| document.textures.get(*index));
    let images: BTreeSet<usize> = records().filter_map(|texture| texture.source).chain(records().flat_map(extension_sources)).chain(image_light_sources(document)).collect();
    let samplers: BTreeSet<usize> = records().filter_map(|texture| texture.sampler).collect();
    let accessors: BTreeSet<usize> = primitives(document, |mesh| meshes.contains(&mesh))
        .flat_map(primitive_accessors)
        .chain(document.nodes.iter().flat_map(instancing))
        .chain(skins.iter().filter_map(|index| document.skins.get(*index)?.inverse_bind_matrices))
        .chain(document.animations.iter().flat_map(|animation| &animation.samplers).flat_map(|sampler| [sampler.input, sampler.output]))
        .collect();
    let views: BTreeSet<usize> = accessors
        .iter()
        .filter_map(|index| document.accessors.get(*index))
        .flat_map(accessor_views)
        .chain(images.iter().filter_map(|index| document.images.get(*index)?.buffer_view))
        .chain(primitives(document, |mesh| meshes.contains(&mesh)).filter_map(draco_view))
        .collect();
    let buffers: BTreeSet<usize> = views.iter().filter_map(|index| document.buffer_views.get(*index)).flat_map(|view| [Some(view.buffer), index_of(member(meshopt(view), "buffer"))]).flatten().collect();
    Items {
        meshes: unused(document.meshes.len(), &meshes),
        cameras: unused(document.cameras.len(), &cameras),
        skins: unused(document.skins.len(), &skins),
        materials: unused(document.materials.len(), &materials),
        textures: unused(document.textures.len(), &textures),
        images: unused(document.images.len(), &images),
        samplers: unused(document.samplers.len(), &samplers),
        accessors: unused(document.accessors.len(), &accessors),
        views: unused(document.buffer_views.len(), &views),
        buffers: unused(document.buffers.len(), &buffers),
        lights: unused(light_records(document).len(), &lights),
    }
}

/// ➖️ Takes out of `delete` what a surviving record still refers to.
fn spare(delete: &mut BTreeSet<usize>, referenced: impl Iterator<Item = usize>) {
    for index in referenced {
        delete.remove(&index);
    }
}

fn pointed(document: &GltfDocument, family: GltfTopLevelFamily) -> std::vec::IntoIter<usize> {
    pointer_references(document, family).into_iter()
}

/// 📌️ The highest light an animation pointer addresses; lights are no collection the mutations rewire.
fn pointed_light(document: &GltfDocument) -> Option<usize> {
    let channels = document.animations.iter().flat_map(|animation| &animation.channels);
    channels
        .filter_map(|channel| match member(member(channel.target.extensions.as_ref(), "KHR_animation_pointer"), "pointer") {
            Some(GltfJson::String(pointer)) => pointer.strip_prefix("/extensions/KHR_lights_punctual/lights/")?.split('/').next()?.parse().ok(),
            _ => None,
        })
        .max()
}

/// 🔒️ The part of `items` that can be deleted: an entry goes only when everything that refers to it goes too.
fn closed(document: &GltfDocument, mut items: Items) -> Items {
    spare(&mut items.meshes, pointed(document, GltfTopLevelFamily::Meshes));
    spare(&mut items.cameras, pointed(document, GltfTopLevelFamily::Cameras));
    if let Some(light) = pointed_light(document) {
        items.lights.retain(|index| *index > light);
    }
    let meshes = items.meshes.clone();
    let gone = &meshes;
    let kept = move || primitives(document, move |mesh| !gone.contains(&mesh));
    spare(&mut items.materials, kept().flat_map(primitive_materials).chain(pointed(document, GltfTopLevelFamily::Materials)));
    let materials = &items.materials;
    spare(&mut items.textures, document.materials.iter().enumerate().filter(|(index, _)| !materials.contains(index)).flat_map(|(_, material)| material_textures(material)).chain(pointed(document, GltfTopLevelFamily::Textures)));
    let textures = items.textures.clone();
    let gone = &textures;
    let records = move || document.textures.iter().enumerate().filter(move |(index, _)| !gone.contains(index)).map(|(_, texture)| texture);
    spare(&mut items.images, records().filter_map(|texture| texture.source).chain(records().flat_map(extension_sources)).chain(image_light_sources(document)).chain(pointed(document, GltfTopLevelFamily::Images)));
    spare(&mut items.samplers, records().filter_map(|texture| texture.sampler).chain(pointed(document, GltfTopLevelFamily::Samplers)));
    let skins = &items.skins;
    spare(
        &mut items.accessors,
        kept()
            .flat_map(primitive_accessors)
            .chain(document.nodes.iter().flat_map(instancing))
            .chain(document.skins.iter().enumerate().filter(|(index, _)| !skins.contains(index)).filter_map(|(_, skin)| skin.inverse_bind_matrices))
            .chain(document.animations.iter().flat_map(|animation| &animation.samplers).flat_map(|sampler| [sampler.input, sampler.output]))
            .chain(pointed(document, GltfTopLevelFamily::Accessors)),
    );
    let (accessors, images) = (&items.accessors, &items.images);
    spare(
        &mut items.views,
        document
            .accessors
            .iter()
            .enumerate()
            .filter(|(index, _)| !accessors.contains(index))
            .flat_map(|(_, accessor)| accessor_views(accessor))
            .chain(document.images.iter().enumerate().filter(|(index, _)| !images.contains(index)).filter_map(|(_, image)| image.buffer_view))
            .chain(kept().filter_map(draco_view))
            .chain(pointed(document, GltfTopLevelFamily::BufferViews)),
    );
    let views = &items.views;
    let alive = move || document.buffer_views.iter().enumerate().filter(move |(index, _)| !views.contains(index)).map(|(_, view)| view);
    spare(&mut items.buffers, alive().map(|view| view.buffer).chain(alive().filter_map(|view| index_of(member(meshopt(view), "buffer")))).chain(pointed(document, GltfTopLevelFamily::Buffers)));
    items
}

/// 🔓️ Whether the buffer view `view` exists and nothing refers to it.
pub(super) fn view_is_free(document: &GltfDocument, view: usize) -> bool {
    view < document.buffer_views.len()
        && !document.accessors.iter().flat_map(accessor_views).chain(document.images.iter().filter_map(|image| image.buffer_view)).chain(primitives(document, |_| true).filter_map(draco_view)).any(|used| used == view)
}

/// 🆕️ What is unused in `after` and was still used in `before`; both share their indices.
pub(super) fn newly_unused(before: &GltfDocument, after: &GltfDocument) -> Items {
    let (old, mut new) = (garbage(before), garbage(after));
    for (new, old) in [
        (&mut new.meshes, old.meshes),
        (&mut new.cameras, old.cameras),
        (&mut new.skins, old.skins),
        (&mut new.materials, old.materials),
        (&mut new.textures, old.textures),
        (&mut new.images, old.images),
        (&mut new.samplers, old.samplers),
        (&mut new.accessors, old.accessors),
        (&mut new.views, old.views),
        (&mut new.buffers, old.buffers),
        (&mut new.lights, old.lights),
    ] {
        new.retain(|index| !old.contains(index));
    }
    new
}

pub(super) fn blank_animation() -> GltfAnimation {
    GltfAnimation { channels: Vec::new(), samplers: Vec::new(), name: None, extensions: None, extras: None }
}

pub(super) fn blank_skin() -> GltfSkin {
    GltfSkin { inverse_bind_matrices: None, skeleton: None, joints: Vec::new(), name: None, extensions: None, extras: None }
}

/// ✂️ The animations that lose a channel to `dead`, and with `empty` those without any channel, with the samplers only the
/// lost channels used; `None` when nothing is left of one.
pub(super) fn trimmed_animations(document: &GltfDocument, dead: &dyn Fn(usize) -> bool, empty: bool) -> Vec<(usize, Option<GltfAnimation>)> {
    let lost = |channel: &GltfAnimationChannel| channel.target.node.is_some_and(dead);
    let mut trimmed = Vec::new();
    for (index, animation) in document.animations.iter().enumerate() {
        if !animation.channels.iter().any(lost) && !(empty && animation.channels.is_empty()) {
            continue;
        }
        let mut channels: Vec<GltfAnimationChannel> = animation.channels.iter().filter(|channel| !lost(channel)).cloned().collect();
        let dropped: BTreeSet<usize> = animation.channels.iter().filter(|channel| lost(channel)).map(|channel| channel.sampler).collect();
        let shared: BTreeSet<usize> = channels.iter().map(|channel| channel.sampler).collect();
        let gone: BTreeSet<usize> = dropped.difference(&shared).copied().collect();
        for channel in &mut channels {
            channel.sampler -= gone.range(..channel.sampler).count();
        }
        let samplers = animation.samplers.iter().enumerate().filter(|(at, _)| !gone.contains(at)).map(|(_, sampler)| sampler.clone()).collect();
        trimmed.push((index, (!channels.is_empty()).then(|| GltfAnimation { channels, samplers, ..animation.clone() })));
    }
    trimmed
}

/// 🔢️ The index `value` has after the entries of `deleted` are gone.
fn shifted(deleted: &BTreeSet<usize>, value: usize) -> usize {
    value - deleted.range(..value).count()
}

/// 🗑️ Deletes `items` from the highest index down and renumbers the lights of the nodes. `dead` names the nodes already deleted, `edited` the document without them.
pub(super) fn delete(mutations: &mut Vec<GltfMutation>, snapshot: &GltfSnapshot, edited: &GltfDocument, items: Items, dead: &BTreeSet<usize>) {
    let items = closed(edited, items);
    macro_rules! drop_each {
        ($indices:expr, $module:ident, $payload:ident) => {
            for index in $indices.iter().rev() {
                mutations.push(kinds::$module::mutation(kinds::$module::$payload { index: *index }));
            }
        };
    }
    drop_each!(items.meshes, delete_mesh, GltfDeleteMeshPayload);
    drop_each!(items.cameras, delete_camera, GltfDeleteCameraPayload);
    drop_each!(items.materials, delete_material, GltfDeleteMaterialPayload);
    drop_each!(items.textures, delete_texture, GltfDeleteTexturePayload);
    drop_each!(items.images, delete_image, GltfDeleteImagePayload);
    drop_each!(items.samplers, delete_sampler, GltfDeleteSamplerPayload);
    drop_each!(items.accessors, delete_accessor, GltfDeleteAccessorPayload);
    drop_each!(items.views, delete_buffer_view, GltfDeleteBufferViewPayload);
    drop_each!(items.buffers, delete_buffer, GltfDeleteBufferPayload);
    truncate(mutations, snapshot, edited, &items);

    let lights = light_records(edited);
    if !items.lights.is_empty() {
        let kept: Vec<GltfJson> = lights.iter().enumerate().filter(|(index, _)| !items.lights.contains(index)).map(|(_, light)| light.clone()).collect();
        let none = kept.is_empty();
        let extension = with_member(member(edited.extensions.as_ref(), LIGHTS), "lights", (!none).then_some(GltfJson::Array(kept)));
        let data = with_member(edited.extensions.as_ref(), LIGHTS, extension);
        mutations.push(kinds::change_document_extension_data::mutation(kinds::change_document_extension_data::GltfChangeDocumentExtensionDataPayload { data }));
        if none && edited.extensions_required.iter().any(|name| name == LIGHTS) {
            mutations.push(kinds::remove_required_extension::mutation(kinds::remove_required_extension::GltfUnrequireExtensionPayload { extension: LIGHTS.into() }));
        }
        if none && edited.extensions_used.iter().any(|name| name == LIGHTS) {
            mutations.push(kinds::remove_used_extension::mutation(kinds::remove_used_extension::GltfWithdrawUsedExtensionPayload { extension: LIGHTS.into() }));
        }
    }

    for (index, node) in edited.nodes.iter().enumerate().filter(|(index, _)| !dead.contains(index)) {
        let Some(current) = &node.extensions else { continue };
        let rewired = map_indices(current, &["MSFT_lod", "ids"], &|id| Some(shifted(dead, id)));
        let rewired = map_indices(&rewired, &["EXT_mesh_gpu_instancing", "attributes", "*"], &|accessor| Some(shifted(&items.accessors, accessor)));
        let next = map_indices(&rewired, &[LIGHTS, "light"], &|light| Some(shifted(&items.lights, light)));
        if next != rewired {
            mutations.push(kinds::change_node_extension_data::mutation(kinds::change_node_extension_data::GltfChangeNodeExtensionDataPayload { node: shifted(dead, index), data: kinds::change_node_extension_data::GltfDataPresence::Present { value: next } }));
        }
    }
}

/// ✂️ Cuts the unused end off every surviving embedded buffer that lost a view.
fn truncate(mutations: &mut Vec<GltfMutation>, snapshot: &GltfSnapshot, document: &GltfDocument, items: &Items) {
    let shrunk: BTreeSet<usize> = items.views.iter().filter_map(|view| document.buffer_views.get(*view)).map(|view| view.buffer).filter(|buffer| !items.buffers.contains(buffer)).collect();
    for buffer in shrunk {
        let Some(descriptor) = document.buffers.get(buffer) else { continue };
        let end = document
            .buffer_views
            .iter()
            .enumerate()
            .filter(|(index, _)| !items.views.contains(index))
            .flat_map(|(_, view)| {
                let packed = meshopt(view).filter(|packed| index_of(member(Some(packed), "buffer")) == Some(buffer));
                let packed = packed.map(|packed| index_of(member(Some(packed), "byteOffset")).unwrap_or(0).saturating_add(index_of(member(Some(packed), "byteLength")).unwrap_or(0)));
                [(view.buffer == buffer).then(|| view.byte_offset.saturating_add(view.byte_length)), packed]
            })
            .flatten()
            .max()
            .unwrap_or(0);
        let resident = snapshot.buffers.get(buffer).is_some_and(|bytes| bytes.len() == descriptor.byte_length);
        if resident && descriptor.uri.is_none() && end > 0 && end < descriptor.byte_length {
            mutations.push(kinds::remove_buffer_bytes::mutation(kinds::remove_buffer_bytes::GltfRemoveBufferBytesPayload { buffer: shifted(&items.buffers, buffer), byte_length: end, remove_buffer_view: false, uri: None }));
        }
    }
}

/// 🧹️ Deletes every mesh, camera, skin, material, texture, image, sampler, accessor, buffer view, buffer and light that
/// nothing uses, and every animation without channels. Nodes and scenes are content and stay.
pub fn remove_unused(snapshot: &GltfSnapshot) -> GltfCompositeResult {
    let document = &snapshot.document;
    let mut edited = document.clone();
    let mut mutations = Vec::new();
    for (index, next) in trimmed_animations(document, &|_| false, true).iter().rev() {
        replace_animation(&mut mutations, *index, next.clone());
        match next {
            Some(animation) => edited.animations[*index] = animation.clone(),
            None => {
                edited.animations.remove(*index);
            }
        }
    }
    let garbage = garbage(&edited);
    for index in garbage.skins.iter().rev() {
        mutations.push(kinds::delete_skin::mutation(kinds::delete_skin::GltfDeleteSkinPayload { index: *index }));
    }
    delete(&mut mutations, snapshot, &edited, garbage, &BTreeSet::new());
    Ok(mutations)
}
