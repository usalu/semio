//! 🖼️ Prepared gallery pictures shared by the contact sheet and Model.

use super::{camera_picture_mesh, verify_thumbnail_image};
use super::super::preview::downscaled;
use semio_plugin::{SceneContent, UiAssemblyResult};
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::{find_asset_thumbnail_binding, read_thumbnail_blob, remodeling_asset, RemodelingSnapshot, THUMBNAIL_RECIPE};
use std::collections::VecDeque;
use std::sync::{Arc, Mutex};

const EDGE_MAX: u32 = 256;
const ENCODED_MAX: usize = 65_536usize.div_ceil(3) * 4;
const PREVIEWS_MAX: usize = 64;

#[derive(Clone)]
struct PreparedPicture {
    source: String,
    edge: u32,
    mime: String,
    texture: Arc<str>,
    mesh: Option<PreparedMesh>,
}

#[derive(Clone)]
struct PreparedMesh {
    lens: [[u32; 3]; 4],
    key: String,
    json: Arc<str>,
}

static PREVIEWS: Mutex<VecDeque<PreparedPicture>> = Mutex::new(VecDeque::new());

fn recall(find: impl FnOnce(&VecDeque<PreparedPicture>) -> Option<usize>) -> Option<PreparedPicture> {
    let mut previews = PREVIEWS.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    let at = find(&previews)?;
    let picture = previews.remove(at)?;
    previews.push_front(picture.clone());
    Some(picture)
}

fn thumbnail_texture(scene: &RemodelingSnapshot, asset_id: &str, edge: u32) -> Option<(String, String)> {
    let blob = find_asset_thumbnail_binding(scene, &scene.thumbnail_bindings, asset_id, THUMBNAIL_RECIPE)?.blob.as_ref()?;
    let bytes = read_thumbnail_blob(&scene.durable_artifacts, blob)?;
    if !verify_thumbnail_image(blob, &bytes) { return None; }
    let encoded = base64_codec::base64_standard_encode(bytes);
    let texture = if blob.width.max(blob.height) > edge { downscaled(&encoded, edge)? } else { encoded };
    Some((blob.mime.clone(), texture))
}

/// 🗂️ Prepares one contact-sheet picture and makes its bounded encoding available to Model.
pub fn remodeling_gallery_picture(scene: &RemodelingSnapshot, asset_id: &str, edge: u32) -> Option<String> {
    if !(1..=EDGE_MAX).contains(&edge) { return None; }
    let source = &scene.assets.get(asset_id)?.child_id;
    if let Some(picture) = recall(|entries| entries.iter().position(|entry| entry.source == *source && entry.edge == edge)) {
        return Some(format!("data:{};base64,{}", picture.mime, picture.texture));
    }
    let (mime, texture) = thumbnail_texture(scene, asset_id, edge).or_else(|| {
        let asset = remodeling_asset(scene, asset_id)?;
        Some((asset.mime, downscaled(&asset.data, edge)?))
    })?;
    let url = format!("data:{mime};base64,{texture}");
    if texture.len() <= ENCODED_MAX && matches!(mime.as_str(), "image/png" | "image/jpeg") {
        let mut previews = PREVIEWS.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        previews.retain(|entry| entry.source != *source || entry.edge != edge);
        previews.push_front(PreparedPicture { source: source.clone(), edge, mime, texture: texture.into(), mesh: None });
        previews.truncate(PREVIEWS_MAX);
    }
    Some(url)
}

/// 🔗️ Registers a prepared gallery picture as a Model texture without opening the original.
pub(super) fn cached_gallery_mesh(scene: &RemodelingSnapshot, asset_id: &str, lens: super::CameraPlane, content: &mut SceneContent) -> UiAssemblyResult<Option<String>> {
    let Some(source) = scene.assets.get(asset_id).map(|child| &child.child_id) else { return Ok(None); };
    if !lens.iter().flatten().all(|value| value.is_finite()) { return Ok(None); }
    let Some(picture) = recall(|entries| entries.iter().enumerate()
        .filter(|(_, entry)| entry.source == *source)
        .max_by_key(|(_, entry)| entry.edge).map(|(index, _)| index)) else { return Ok(None); };
    let lens_bits = lens.map(|point| point.map(f32::to_bits));
    if let Some(mesh) = picture.mesh.filter(|mesh| mesh.lens == lens_bits) {
        content.insert_keyed(mesh.key.clone(), mesh.json)?;
        return Ok(Some(mesh.key));
    }
    let json = camera_picture_mesh(lens, picture.texture.to_string());
    if json.len() > super::PHOTO_MESH_BYTES_MAX { return Ok(None); }
    let key = content.insert(json.clone())?;
    let mut previews = PREVIEWS.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    if let Some(entry) = previews.iter_mut().find(|entry| Arc::ptr_eq(&entry.texture, &picture.texture)) {
        entry.mesh = Some(PreparedMesh { lens: lens_bits, key: key.clone(), json });
    }
    Ok(Some(key))
}
