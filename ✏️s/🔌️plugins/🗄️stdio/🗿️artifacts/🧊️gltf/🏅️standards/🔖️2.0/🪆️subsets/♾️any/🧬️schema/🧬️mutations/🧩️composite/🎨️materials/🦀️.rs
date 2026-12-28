//! 🎨️ Material and image actions: create, duplicate and assign materials, embed or replace a picture and bind it.

use super::unused;
use super::*;
use crate::standards::v2_0::subsets::any::schema::mutations::change_material_texture::{bound_texture, GltfChangeMaterialTexturePayload};

const WEBP: &str = "EXT_texture_webp";

fn bind(mutations: &mut Vec<GltfMutation>, document: &GltfDocument, material: usize, primitives: &[(usize, usize)]) -> Result<(), GltfCompositeError> {
    for (mesh, primitive) in primitives.iter().copied().collect::<BTreeSet<_>>() {
        let record = entry(&entry(&document.meshes, mesh, "meshes")?.primitives, primitive, "primitives")?;
        if record.material != Some(material) {
            mutations.push(kinds::bind_primitive_material::mutation(kinds::bind_primitive_material::GltfBindPrimitiveMaterialPayload { restoring: false, mesh, primitive, material }));
        }
    }
    Ok(())
}

/// 🆕️ Appends `material` and shows it on `primitives` (pairs of mesh and primitive).
pub fn create_material(snapshot: &GltfSnapshot, material: GltfMaterial, primitives: &[(usize, usize)]) -> GltfCompositeResult {
    let document = &snapshot.document;
    let surface = material.pbr_metallic_roughness.iter().flat_map(|surface| [&surface.base_color_texture, &surface.metallic_roughness_texture]).flatten().map(|info| info.index);
    let others = material.normal_texture.iter().map(|info| info.index).chain(material.occlusion_texture.iter().map(|info| info.index)).chain(material.emissive_texture.iter().map(|info| info.index));
    if let Some(texture) = surface.chain(others).find(|texture| *texture >= document.textures.len()) {
        return Err(missing(format!("/textures/{texture}")));
    }
    let position = document.materials.len();
    let mut mutations = vec![kinds::create_material::mutation(kinds::create_material::GltfCreateMaterialPayload { restoring: false, position, material: Some(Box::new(material)) })];
    bind(&mut mutations, document, position, primitives)?;
    Ok(mutations)
}

/// 👯️ Appends a numbered copy of `material` and shows it on `primitives`.
pub fn duplicate_material(snapshot: &GltfSnapshot, material: usize, primitives: &[(usize, usize)]) -> GltfCompositeResult {
    let document = &snapshot.document;
    let mut record = entry(&document.materials, material, "materials")?.clone();
    let mut names: BTreeSet<String> = document.materials.iter().filter_map(|material| material.name.clone()).collect();
    record.name = record.name.map(|name| unique_name(&mut names, &name));
    create_material(snapshot, record, primitives)
}

/// 🖌️ Shows `material` on `primitives`, or the default material when `None`.
pub fn assign_material(snapshot: &GltfSnapshot, material: Option<usize>, primitives: &[(usize, usize)]) -> GltfCompositeResult {
    let document = &snapshot.document;
    let mut mutations = Vec::new();
    match material {
        Some(material) => {
            entry(&document.materials, material, "materials")?;
            bind(&mut mutations, document, material, primitives)?;
        }
        None => {
            for (mesh, primitive) in primitives.iter().copied().collect::<BTreeSet<_>>() {
                if entry(&entry(&document.meshes, mesh, "meshes")?.primitives, primitive, "primitives")?.material.is_some() {
                    mutations.push(kinds::unbind_primitive_material::mutation(kinds::unbind_primitive_material::GltfUnbindPrimitiveMaterialPayload { mesh, primitive }));
                }
            }
        }
    }
    Ok(mutations)
}

fn image_mime(bytes: &[u8]) -> Result<&'static str, GltfCompositeError> {
    if bytes.starts_with(&[0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A]) {
        Ok("image/png")
    } else if bytes.starts_with(&[0xFF, 0xD8, 0xFF]) {
        Ok("image/jpeg")
    } else if bytes.len() > 12 && bytes.starts_with(b"RIFF") && &bytes[8..12] == b"WEBP" {
        Ok("image/webp")
    } else {
        Err(refuse("gltf.composite.image-format", "/images", "Only PNG, JPEG and WebP pictures can be used.", "Es können nur PNG-, JPEG- und WebP-Bilder verwendet werden."))
    }
}

/// 🖼️ Embeds a picture with its texture and, with `sampler`, its filtering (an equal sampler is shared), and puts the
/// texture into the material slot `bind` names.
pub fn add_image(snapshot: &GltfSnapshot, bytes: &[u8], name: Option<&str>, bind: Option<(usize, GltfMaterialTextureSlot)>, sampler: Option<GltfSampler>) -> GltfCompositeResult {
    let document = &snapshot.document;
    let mime = image_mime(bytes)?;
    let target = bind.map(|(material, slot)| entry(&document.materials, material, "materials").map(|record| (material, slot, bound_texture(record, slot)))).transpose()?;
    let mut mutations = Vec::new();
    let mut binary = Binary::new(snapshot)?;
    let view = binary.view(bytes, None, None)?;
    binary.finish(&mut mutations);
    let image = document.images.len();
    let record = GltfImage { uri: None, mime_type: Some(mime.to_string()), buffer_view: Some(view), name: name.map(str::to_string), extensions: None, extras: None };
    mutations.push(kinds::create_image::mutation(kinds::create_image::GltfCreateImagePayload { restoring: false, position: image, image: Some(Box::new(record)) }));
    let sampler = sampler.map(|sampler| {
        document.samplers.iter().position(|existing| *existing == sampler).unwrap_or_else(|| {
            let position = document.samplers.len();
            mutations.push(kinds::create_sampler::mutation(kinds::create_sampler::GltfCreateSamplerPayload { position, sampler: Some(Box::new(sampler)) }));
            position
        })
    });
    let texture = document.textures.len();
    let webp = mime == "image/webp";
    let extensions = webp.then(|| with_member(None, WEBP, with_member(None, "source", Some(number(image))))).flatten();
    let record = GltfTexture { sampler, source: (!webp).then_some(image), name: None, extensions, extras: None };
    mutations.push(kinds::create_texture::mutation(kinds::create_texture::GltfCreateTexturePayload { restoring: false, position: texture, texture: Some(Box::new(record)) }));
    if webp {
        Declarations::new(document).declare(&mut mutations, WEBP, true);
    }
    if let Some((material, slot, current)) = target {
        let binding = GltfTextureInfo { index: texture, ..current.unwrap_or(GltfTextureInfo { index: texture, tex_coord: 0, extensions: None, extras: None }) };
        mutations.push(kinds::change_material_texture::mutation(GltfChangeMaterialTexturePayload { restoring: false, material, slot, binding: Some(binding), prune: false }));
    }
    Ok(mutations)
}

/// 🔁️ Gives `image` new content; every texture that shows it shows the new picture.
pub fn replace_image(snapshot: &GltfSnapshot, image: usize, bytes: &[u8]) -> GltfCompositeResult {
    let document = &snapshot.document;
    let current = entry(&document.images, image, "images")?;
    let mime = image_mime(bytes)?;
    let through_extension = document.textures.iter().any(|texture| index_of(member(member(texture.extensions.as_ref(), WEBP), "source")) == Some(image));
    let through_core = document.textures.iter().any(|texture| texture.source == Some(image));
    if (mime == "image/webp" && through_core) || (mime != "image/webp" && through_extension) {
        return Err(refuse("gltf.composite.image-format", format!("/images/{image}"), "A texture stores WebP pictures differently; add the picture as a new texture instead.", "Eine Textur speichert WebP-Bilder anders; fügen Sie das Bild stattdessen als neue Textur hinzu."));
    }
    let mut mutations = Vec::new();
    let mut binary = Binary::new(snapshot)?;
    let view = binary.view(bytes, None, None)?;
    binary.finish(&mut mutations);
    mutations.push(kinds::change_image::mutation(kinds::change_image::GltfChangeImagePayload { restoring: false, image, name: current.name.clone(), mime_type: Some(mime.to_string()), uri: None, buffer_view: Some(view) }));
    if let Some(old) = current.buffer_view {
        let mut edited = document.clone();
        edited.images[image].buffer_view = None;
        if unused::view_is_free(&edited, old) {
            mutations.push(kinds::delete_buffer_view::mutation(kinds::delete_buffer_view::GltfDeleteBufferViewPayload { index: old }));
        }
    }
    Ok(mutations)
}
