//! 🎞️ Shared read-only Raster scene projection.

use semio_s_artifact_raster_raster_model::snapshot::RasterSnapshot;
use semio_s_artifact_stdio_semio_image::schema::snapshot::SemioImageSnapshot;
use semio_framework_pack_json::Value;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::fmt::Write;
use std::rc::Rc;
use std::sync::{Arc, Weak};

/// 📡️ Document JSON for the WASM compositor, omitting embedded assets — mirrors premigration
/// `rasterDocumentToSyncJson`. Stays app-level next to {@link raster_scene}, its only caller.
///
/// 🛡️ Built field by field rather than from `RasterSnapshot`'s own `ToValue`, because the compositor
/// reads its pixels from `assetsJson` (resolved content) and must not also carry the `assets` HANDLE
/// pool. The layer forest itself — including a group's children and an adjustment's `params` owned
/// map — goes through the artifact's real derived codec.
pub fn document_sync_json(document: &RasterSnapshot) -> String {
    let mut fields = vec![("schema".to_string(), semio_framework_value::DslValue::String(document.schema.clone())), ("id".to_string(), semio_framework_value::DslValue::String(document.id.clone()))];
    if let Some(title) = &document.title {
        fields.push(("title".to_string(), semio_framework_value::DslValue::String(title.clone())));
    }
    fields.push(("canvas".to_string(), semio_framework_value::ToValue::to_value(&document.canvas)));
    if !document.guides.is_empty() {
        fields.push(("guides".to_string(), semio_framework_value::DslValue::Array(document.guides.iter().map(semio_framework_value::ToValue::to_value).collect())));
    }
    fields.push(("layers".to_string(), semio_framework_value::DslValue::Array(document.layers.iter().map(semio_framework_value::ToValue::to_value).collect())));
    semio_framework_pack_json::from_dsl_value(&semio_framework_value::DslValue::Object(fields)).to_string()
}

/// 🗃️ One image already encoded for a scene, kept while any snapshot still owns its decoded content.
struct EncodedImage {
    owner: Weak<SemioImageSnapshot>,
    data: Rc<str>,
}

thread_local! {
    static ENCODED_IMAGES: RefCell<BTreeMap<String, EncodedImage>> = const { RefCell::new(BTreeMap::new()) };
}

#[cfg(test)]
thread_local! {
    static IMAGE_ENCODES: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// 🔢️ Images this thread has PNG-encoded, and the encodings it still holds.
#[cfg(test)]
pub(crate) fn scene_image_census() -> (usize, usize) {
    (IMAGE_ENCODES.get(), ENCODED_IMAGES.with_borrow(BTreeMap::len))
}

/// 🪙️ The base64 PNG of the image named by the content digest `digest`, encoded on first sight only.
fn encoded_image(memo: &mut BTreeMap<String, EncodedImage>, digest: &str, image: &Arc<SemioImageSnapshot>) -> Option<Rc<str>> {
    if let Some(entry) = memo.get_mut(digest) {
        entry.owner = Arc::downgrade(image);
        return Some(entry.data.clone());
    }
    let asset = crate::raster_asset_from_semio_image_snapshot(image).ok()?;
    #[cfg(test)]
    IMAGE_ENCODES.set(IMAGE_ENCODES.get() + 1);
    let data: Rc<str> = semio_framework_value::bytes::encode_base64(asset.data.as_slice()).into();
    memo.insert(digest.to_owned(), EncodedImage { owner: Arc::downgrade(image), data: data.clone() });
    Some(data)
}

/// 🧩️ Names every materialized image of `document.assets` by the content digest of its child handle, as
/// `{ assetId: { digest, mime, width, height, data } }`. The bytes of a digest are PNG-encoded once and
/// reused until no snapshot owns that content any more; a handle without materialized content is omitted.
///
/// @see the paint host's image ledger (`🖌️Paint2dHost/🖼️images`), which decodes a digest only when its canvas lacks it
pub fn assets_json_from_document(document: &RasterSnapshot) -> String {
    ENCODED_IMAGES.with_borrow_mut(|memo| {
        let resolved: BTreeMap<&str, (&str, Arc<SemioImageSnapshot>, Rc<str>)> = document.assets.keys().filter_map(|asset_id| {
            let handle = document.assets.get(asset_id)?;
            let image = handle.local_owner::<SemioImageSnapshot>()?;
            let data = encoded_image(memo, &handle.child_id, &image)?;
            Some((asset_id.as_str(), (handle.child_id.as_str(), image, data)))
        }).collect();
        memo.retain(|_, entry| entry.owner.strong_count() > 0);
        let quoted = |text: &str| semio_framework_pack_json::to_string(&Value::String(text.to_owned()));
        let mut json = String::with_capacity(2 + resolved.values().map(|(_, _, data)| data.len() + 192).sum::<usize>());
        json.push('{');
        for (asset_id, (digest, image, data)) in resolved {
            if json.len() > 1 {
                json.push(',');
            }
            let _ = write!(json, "{}:{{\"digest\":{},\"mime\":\"image/png\",\"width\":{},\"height\":{},\"data\":\"{data}\"}}", quoted(asset_id), quoted(digest), image.width, image.height);
        }
        json.push('}');
        json
    })
}


/// 🖼️ Projects a read-only surface without selection or editing state.
pub fn raster_readonly_scene(document: &RasterSnapshot, view_mode: &str) -> semio_plugin::Paint2dScene {
    semio_plugin::Paint2dScene {
        selection_cancellation: None, selection_merge: None, composite_window_id: None, composite_camera_json: None,
        document_sync_json: document_sync_json(document), assets_json: assets_json_from_document(document),
        camera_json: semio_framework_pack_json::to_json_string(&semio_s_artifact_raster_raster_model::RasterCamera::default()),
        selection_json: "[]".into(), hovered_id: None, active_utility: "panCanvas".into(),
        brush_size: 24.0, brush_opacity: 1.0, brush_color: "#2878dc".into(), brush_hardness: 1.0,
        paint_target: "pixels".into(), mask_value: 255, fill_tolerance: 24,
        editing_options: semio_plugin::Paint2dEditingOptions { filter_kind: "invert".into(), filter_amount: 0.0, image_grid: semio_plugin::Paint2dImageGrid { x: 0, y: 0, width: 512, height: 512, bilinear: false }, view_aids: Default::default(), paint_tools: Default::default() },
        pixel_selection_json: None, text_edit: None, view_mode: view_mode.into(), composite_viewport_json: None, lanes: Vec::new(),
    }
}

//#region 🧪️Tests
#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
//#endregion 🧪️Tests
