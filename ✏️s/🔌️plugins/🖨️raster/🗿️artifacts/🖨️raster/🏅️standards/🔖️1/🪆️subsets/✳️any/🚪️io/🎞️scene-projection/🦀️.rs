//! 🎞️ Shared read-only Raster scene projection.

use semio_s_artifact_raster_raster_model::snapshot::RasterSnapshot;
use semio_framework_pack_json::Value;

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
    fields.push(("layers".to_string(), semio_framework_value::DslValue::Array(document.layers.iter().map(semio_framework_value::ToValue::to_value).collect())));
    semio_framework_pack_json::from_dsl_value(&semio_framework_value::DslValue::Object(fields)).to_string()
}

/// 🧩️ Resolves every asset handle on `document.assets` back to its real `RasterImageAsset` bytes
/// through the working-scene cache accessor (`crate::raster_asset`, ticket
/// `26/08/12/UNIFIED-COMPOSABLE-ARTIFACT-SYSTEM` — `document.assets` now stores composed
/// `stdio.semio.image` CHILD handles, not embedded bytes) — the ONE call site the WASM compositor's
/// real pixel bytes funnel through. A handle whose content is not (or no longer) cached is honestly
/// omitted rather than serialized as an empty/garbage blob (documented staleness gap, matches every
/// other exemplar in this ticket).
pub fn assets_json_from_document(document: &RasterSnapshot) -> String {
    let resolved: std::collections::BTreeMap<String, semio_s_artifact_raster_raster_model::RasterImageAsset> = document.assets.keys().filter_map(|asset_id| crate::raster_asset(&document.assets, asset_id).map(|asset| (asset_id.clone(), asset))).collect();
    let object: semio_framework_pack_json::Object = resolved.into_iter().map(|(id, asset)| {
        let fields = [("mime".to_string(), Value::String(asset.mime)), ("data".to_string(), Value::String(semio_framework_value::bytes::encode_base64(asset.data.as_slice())))].into_iter().collect();
        (id, Value::Object(fields))
    }).collect();
    semio_framework_pack_json::to_string(&Value::Object(object))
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
        editing_options: semio_plugin::Paint2dEditingOptions { filter_kind: "invert".into(), filter_amount: 0.0, image_grid: semio_plugin::Paint2dImageGrid { x: 0, y: 0, width: 512, height: 512, bilinear: false } },
        pixel_selection_json: None, view_mode: view_mode.into(), composite_viewport_json: None, lanes: Vec::new(),
    }
}
