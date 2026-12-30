//! 📤️ raster → json: the document tree plus `assetContents`, the pixels of every asset child (the tree itself only holds handles).
use crate::raster_image_pack_asset;
use semio_s_artifact_raster_raster_model::SemioImageSnapshot;
use semio_framework_value::{DslValue, ToValue};
use semio_s_artifact_raster_raster_model::snapshot::RasterSnapshot;
use semio_s_artifact_stdio_json::schema::snapshot::JsonSnapshot;
use semio_s_artifact_stdio_json::standards::v_rfc8259::subsets::base::io::text::snapshot::write_json_pretty;
pub fn register() {}

/// 🗝️ The member of the exported object that carries each asset's `mime` and base64 `data`.
pub const ASSET_CONTENTS: &str = "assetContents";

fn serialize_with_limit(snapshot: &RasterSnapshot, maximum: Option<usize>) -> Result<Option<JsonSnapshot>, String> {
    let mut encoded_bytes = 0usize;
    let mut contents = Vec::with_capacity(snapshot.assets.len());
    for id in snapshot.assets.keys() {
        let image = snapshot.assets.get(id).and_then(|child| child.local_owner::<SemioImageSnapshot>()).ok_or_else(|| format!("json export: the pixels of asset {id} are not loaded"))?;
        let asset = raster_image_pack_asset(image.as_ref());
        let encoded = asset.data.len().checked_add(2).and_then(|bytes| (bytes / 3).checked_mul(4)).ok_or_else(|| "json export: asset size overflow".to_string())?;
        encoded_bytes = encoded_bytes.checked_add(encoded).ok_or_else(|| "json export: asset size overflow".to_string())?;
        if maximum.is_some_and(|limit| encoded_bytes > limit) { return Ok(None); }
        let data = semio_framework_io_base64::base64_standard_encode(&asset.data);
        contents.push((id.clone(), DslValue::object([("mime".to_string(), DslValue::String(asset.mime)), ("data".to_string(), DslValue::String(data))])));
    }
    let DslValue::Object(mut fields) = snapshot.to_value() else { return Err("json export: the document is not an object".into()) };
    if !contents.is_empty() {
        fields.push((ASSET_CONTENTS.to_string(), DslValue::Object(contents)));
    }
    Ok(Some(JsonSnapshot::from_value(semio_framework_pack_json::from_dsl_value(&DslValue::Object(fields)))))
}

pub fn serialize(snapshot: &RasterSnapshot) -> Result<JsonSnapshot, String> {
    serialize_with_limit(snapshot, None)?.ok_or_else(|| "json export: unexpected size limit".into())
}

/// 📏️ Stops once exact compressed asset base64 alone exceeds the eventual file limit.
pub fn serialize_bytes_bounded(snapshot: &RasterSnapshot, maximum: usize) -> Result<Option<Vec<u8>>, String> {
    Ok(serialize_with_limit(snapshot, Some(maximum))?.map(|document| write_json_pretty(&document.value).into_bytes()))
}
pub fn serialize_bytes(snapshot: &RasterSnapshot) -> Result<Vec<u8>, String> {
    Ok(write_json_pretty(&serialize(snapshot)?.value).into_bytes())
}
