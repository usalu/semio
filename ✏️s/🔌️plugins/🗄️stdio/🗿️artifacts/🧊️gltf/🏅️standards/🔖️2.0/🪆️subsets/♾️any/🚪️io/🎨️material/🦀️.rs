//! 🎨️ Materials of glTF 2.0 resolved for consumers: metallic-roughness factors with spec defaults and base color image bytes.

use crate::standards::v2_0::subsets::any::io::{data_uri, decode_data_uri, resolve_relative_uri, GltfResourceResolver};
use crate::standards::v2_0::subsets::any::schema::snapshot::GltfDocument;

/// 🖼️ The encoded bytes of one image and its media type (empty when neither declared nor recognized).
#[derive(Clone, Debug, PartialEq)]
pub struct GltfImageBytes {
    pub mime: String,
    pub bytes: Vec<u8>,
}

/// 🧱️ One material with `pbrMetallicRoughness` defaults applied (§5.23).
#[derive(Clone, Debug, PartialEq)]
pub struct GltfResolvedMaterial {
    pub name: Option<String>,
    pub base_color_factor: [f64; 4],
    pub metallic_factor: f64,
    pub roughness_factor: f64,
    pub base_color_texture: Option<GltfImageBytes>,
    pub base_color_tex_coord: u64,
}

/// 📷️ `images[image]` from its bufferView, `data:` URI or external URI.
pub fn gltf_image_bytes(document: &GltfDocument, buffers: &[Vec<u8>], image: usize, resolve: &GltfResourceResolver<'_>) -> Result<GltfImageBytes, String> {
    let source = document.images.get(image).ok_or_else(|| format!("image index {image} out of range"))?;
    let bytes = match (source.buffer_view, source.uri.as_deref()) {
        (Some(index), _) => {
            let view = document.buffer_views.get(index).ok_or_else(|| format!("bufferView index {index} out of range"))?;
            let buffer = buffers.get(view.buffer).filter(|buffer| !buffer.is_empty()).ok_or_else(|| format!("image {image}: {}", unavailable_buffer(document, view.buffer)))?;
            view.byte_offset.checked_add(view.byte_length).and_then(|end| buffer.get(view.byte_offset..end)).ok_or_else(|| format!("image {image}: bufferView {index} exceeds its buffer"))?.to_vec()
        }
        (None, Some(uri)) if data_uri::has_scheme(uri) => decode_data_uri(uri)?,
        (None, Some(uri)) => resolve(&resolve_relative_uri(uri)?).ok_or_else(|| format!("image {image} needs external uri {uri:?}, which was not supplied"))?,
        (None, None) => return Err(format!("image {image} has neither uri nor bufferView")),
    };
    let declared = source.mime_type.clone().or_else(|| source.uri.as_deref().and_then(data_uri::strip_scheme).and_then(|rest| rest.split_once(';')).map(|(mime, _)| mime.to_owned()));
    let mime = declared.unwrap_or_else(|| match bytes.as_slice() {
        [0x89, b'P', b'N', b'G', ..] => "image/png".into(),
        [0xFF, 0xD8, 0xFF, ..] => "image/jpeg".into(),
        _ => String::new(),
    });
    Ok(GltfImageBytes { mime, bytes })
}

/// 🧪️ `materials[material]` with its base color image; a texture without a core `source` yields no image.
pub fn gltf_material(document: &GltfDocument, buffers: &[Vec<u8>], material: usize, resolve: &GltfResourceResolver<'_>) -> Result<GltfResolvedMaterial, String> {
    let source = document.materials.get(material).ok_or_else(|| format!("material index {material} out of range"))?;
    let pbr = source.pbr_metallic_roughness.clone().unwrap_or_default();
    let image = match &pbr.base_color_texture {
        Some(info) => document.textures.get(info.index).ok_or_else(|| format!("texture index {} out of range", info.index))?.source,
        None => None,
    };
    Ok(GltfResolvedMaterial {
        name: source.name.clone(),
        base_color_factor: pbr.base_color_factor,
        metallic_factor: pbr.metallic_factor,
        roughness_factor: pbr.roughness_factor,
        base_color_texture: image.map(|image| gltf_image_bytes(document, buffers, image, resolve)).transpose()?,
        base_color_tex_coord: pbr.base_color_texture.map_or(0, |info| info.tex_coord),
    })
}

/// 🚱️ Why `buffers[buffer]` holds no bytes, naming its external URI when it has one.
pub fn unavailable_buffer(document: &GltfDocument, buffer: usize) -> String {
    match document.buffers.get(buffer).and_then(|entry| entry.uri.as_deref()).filter(|uri| !data_uri::has_scheme(uri)) {
        Some(uri) => format!("buffer {buffer} needs external uri {uri:?}, which was not supplied"),
        None => format!("buffer {buffer} bytes unavailable (empty or undecodable embedded buffer)"),
    }
}
