//! 📤️ raster → json: the document tree plus `assetContents`, the pixels of every asset child (the tree itself only holds handles).
use crate::raster_asset;
use semio_framework_value::{DslValue, ToValue};
use semio_s_artifact_raster_raster_model::snapshot::RasterSnapshot;
use semio_s_artifact_stdio_json::schema::snapshot::JsonSnapshot;
use semio_s_artifact_stdio_json::standards::v_rfc8259::subsets::base::io::text::snapshot::write_json_pretty;
pub fn register() {}

/// 🗝️ The member of the exported object that carries each asset's `mime` and base64 `data`.
pub const ASSET_CONTENTS: &str = "assetContents";

pub fn serialize(snapshot: &RasterSnapshot) -> Result<JsonSnapshot, String> {
    let mut contents = Vec::with_capacity(snapshot.assets.len());
    for id in snapshot.assets.keys() {
        let asset = raster_asset(&snapshot.assets, id).ok_or_else(|| format!("json export: the pixels of asset {id} are not loaded"))?;
        let data = semio_framework_io_base64::base64_standard_encode(&asset.data);
        contents.push((id.clone(), DslValue::object([("mime".to_string(), DslValue::String(asset.mime)), ("data".to_string(), DslValue::String(data))])));
    }
    let DslValue::Object(mut fields) = snapshot.to_value() else { return Err("json export: the document is not an object".into()) };
    if !contents.is_empty() {
        fields.push((ASSET_CONTENTS.to_string(), DslValue::Object(contents)));
    }
    Ok(JsonSnapshot::from_value(semio_framework_pack_json::from_dsl_value(&DslValue::Object(fields))))
}
pub fn serialize_bytes(snapshot: &RasterSnapshot) -> Result<Vec<u8>, String> {
    Ok(write_json_pretty(&serialize(snapshot)?.value).into_bytes())
}
