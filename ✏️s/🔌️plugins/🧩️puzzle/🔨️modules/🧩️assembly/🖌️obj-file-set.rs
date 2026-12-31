//! 🖌️ Assembly of an explicitly selected OBJ graph into a self-contained GLB carrier.
use semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::io::export::encode_glb;
use semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::schema::snapshot::{GltfAlphaMode, GltfBufferView, GltfJson};
use semio_s_artifact_stdio_semio_mesh_export::serializers::artifacts::gltf::v2_0::any::SemioMeshToGltf;
use semio_s_artifact_stdio_semio_mesh_import::deserializers::artifacts::obj::v3_0::any::{import_obj_selected, ObjSelectedFile, ObjSourceRole};
use crate::MAXIMUM_PART_BYTES;

/// 🖼️ An authority that validates and fully decodes a bounded selected PNG or JPEG before GLB publication.
pub trait ObjImageVerifier {
    fn verify(&mut self, mime: &str, bytes: &[u8], alive: &mut dyn FnMut() -> bool) -> Result<(), String>;
}

struct NativeObjImageVerifier;
impl ObjImageVerifier for NativeObjImageVerifier {
    fn verify(&mut self, mime: &str, bytes: &[u8], alive: &mut dyn FnMut() -> bool) -> Result<(), String> {
        if !matches!(mime, "image/png" | "image/jpeg") || !alive() { return Err("cancelled-or-unsupported-image".into()); }
        let alive = std::cell::RefCell::new(alive);
        let image = semio_framework_pixels_image::decode_encoded_blocking(bytes.to_vec(), semio_framework_pixels_image::EncodedDecodeLimits { max_source_bytes: MAXIMUM_PART_BYTES, max_pixels: 16 * 1024 * 1024 }, &|| !(alive.borrow_mut())()).map_err(|error| error.to_string())?;
        if image.image.width > 16_384 || image.image.height > 16_384 { return Err("too-large:image".into()); }
        Ok(())
    }
}

/// 🖼️ Normalizes selected files with the owned PNG and JPEG decoder and cancellable bounds.
pub fn normalize_obj_file_set_native(files: &[ObjSelectedFile<'_>], control: &mut impl FnMut(usize, usize) -> bool) -> Result<Vec<u8>, String> {
    normalize_obj_file_set(files, control, &mut NativeObjImageVerifier)
}

/// 📦️ Builds a bounded GLB with exact original file views and their SHA-256 carrier records.
/// The verifier must enforce image dimensions and successfully decode each image. No filesystem reads occur.
pub fn normalize_obj_file_set(files: &[ObjSelectedFile<'_>], control: &mut impl FnMut(usize, usize) -> bool, verifier: &mut impl ObjImageVerifier) -> Result<Vec<u8>, String> {
    let scene = import_obj_selected(files, MAXIMUM_PART_BYTES, &mut |done, total| control(done, total.saturating_mul(2)))?;
    for texture in &scene.mesh.textures {
        if !control(1, 2) { return Err("cancelled".into()); }
        verifier.verify(&texture.mime, &texture.bytes, &mut || control(1, 2))?;
    }
    let mut snapshot = SemioMeshToGltf::serialize_with_embedded_images(&scene.mesh, MAXIMUM_PART_BYTES).map_err(|error| error.to_string())?;
    if snapshot.buffers.len() != 1 || snapshot.document.buffers.len() != 1 { return Err("malformed:buffer".into()); }
    for (index, material) in snapshot.document.materials.iter_mut().enumerate() {
        let source = &scene.mesh.materials[index];
        let transparent_image = source.base_color_texture.as_ref().and_then(|id| scene.mesh.textures.iter().find(|texture| &texture.id == id)).is_some_and(|texture| texture.mime == "image/png");
        material.double_sided = true;
        if let Some(color) = scene.emissive.get(&source.id) { material.emissive_factor = color.map(f64::from); }
        if source.base_color.a < 1.0 || transparent_image { material.alpha_mode = GltfAlphaMode::Blend; }
    }
    let mut records = Vec::new();
    for source in &scene.sources {
        if !control(1, 2) { return Err("cancelled".into()); }
        let view = if source.role == ObjSourceRole::Texture {
            let image = snapshot.document.images.iter().find(|image| image.name.as_deref() == Some(source.path.as_str())).ok_or("malformed:image")?;
            let index = image.buffer_view.ok_or("malformed:image")?;
            let view = snapshot.document.buffer_views.get(index).ok_or("malformed:image")?;
            let end = view.byte_offset.checked_add(view.byte_length).ok_or("malformed:image")?;
            if snapshot.buffers[0].get(view.byte_offset..end) != Some(source.bytes.as_slice()) { return Err("malformed:image".into()); }
            index
        } else {
            let buffer = &mut snapshot.buffers[0];
            let padding = (4 - buffer.len() % 4) % 4;
            let end = buffer.len().checked_add(padding).and_then(|n| n.checked_add(source.bytes.len())).ok_or("too-large")?;
            if end > MAXIMUM_PART_BYTES { return Err("too-large".into()); }
            buffer.resize(buffer.len() + padding, 0);
            let offset = buffer.len();
            buffer.extend_from_slice(&source.bytes);
            let index = snapshot.document.buffer_views.len();
            snapshot.document.buffer_views.push(GltfBufferView { buffer: 0, byte_offset: offset, byte_length: source.bytes.len(), byte_stride: None, target: None, name: None, extensions: None, extras: None });
            index
        };
        let role = match source.role { ObjSourceRole::Obj => "obj", ObjSourceRole::Mtl => "mtl", ObjSourceRole::Texture => "texture" };
        let digest: String = source.sha256.iter().map(|byte| format!("{byte:02x}")).collect();
        let mut fields = vec![("path".into(), GltfJson::String(source.path.clone())), ("role".into(), GltfJson::String(role.into())), ("sha256".into(), GltfJson::String(digest)), ("byteLength".into(), GltfJson::Number(source.bytes.len() as f64)), ("bufferView".into(), GltfJson::Number(view as f64))];
        if source.role == ObjSourceRole::Texture {
            let texture = scene.mesh.textures.iter().find(|texture| texture.id == source.path).ok_or("malformed:image")?;
            fields.push(("mediaType".into(), GltfJson::String(texture.mime.clone())));
        }
        records.push(GltfJson::Object(fields));
    }
    snapshot.document.buffers[0].byte_length = snapshot.buffers[0].len();
    snapshot.document.extensions_used.push("SEMIO_obj_source".into());
    snapshot.document.extensions = Some(GltfJson::Object(vec![("SEMIO_obj_source".into(), GltfJson::Object(vec![("version".into(), GltfJson::Number(1.0)), ("files".into(), GltfJson::Array(records))]))]));
    let glb = encode_glb(&snapshot)?;
    if glb.len() > MAXIMUM_PART_BYTES { return Err("too-large".into()); }
    if !control(2, 2) { return Err("cancelled".into()); }
    Ok(glb)
}

#[cfg(test)]
#[path = "🧪️tests/🖌️obj-file-set/🦀️.rs"]
mod tests;
