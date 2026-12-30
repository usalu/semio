//! 📥️ raster ← json: the document tree, its asset children re-materialized from `assetContents`.
use crate::export::serializers::artifacts::json::v_rfc8259::any::ASSET_CONTENTS;
use crate::semio_image_snapshot_from_raster_asset;
use semio_s_artifact_raster_raster_model::image_content_child_handle;
use semio_framework_value::{DslValue, FromValue};
use semio_s_artifact_raster_raster_model::snapshot::{retire_raster_snapshot, RasterSnapshot};
use semio_s_artifact_raster_raster_model::{RasterImageAsset, RASTER_DOCUMENT_SCHEMA};
use semio_s_artifact_stdio_json::schema::snapshot::JsonSnapshot;
use semio_s_artifact_stdio_json::standards::v_rfc8259::subsets::base::io::text::snapshot::parse_json_text;
pub fn register() {}

fn asset_content(value: &DslValue) -> Option<RasterImageAsset> {
    let DslValue::Object(fields) = value else { return None };
    let text = |name: &str| fields.iter().find_map(|(key, value)| match value {
        DslValue::String(text) if key == name => Some(text.as_str()),
        _ => None,
    });
    let data = semio_framework_io_base64::base64_standard_decode(text("data")?.as_bytes()).ok()?;
    Some(RasterImageAsset { mime: text("mime")?.to_owned(), data })
}

pub fn deserialize(from: &JsonSnapshot) -> Result<RasterSnapshot, String> {
    let DslValue::Object(mut fields) = semio_framework_pack_json::to_dsl_value(&from.to_pack_value()) else { return Err("json import: the document must be an object".into()) };
    let contents = match fields.iter().position(|(key, _)| key == ASSET_CONTENTS) {
        Some(index) => match fields.remove(index).1 {
            DslValue::Object(contents) => contents,
            _ => return Err("json import: assetContents must be an object".into()),
        },
        None => Vec::new(),
    };
    let mut snapshot = RasterSnapshot::from_value(DslValue::Object(fields)).map_err(|error| error.to_string())?;
    if snapshot.schema.is_empty() {
        snapshot.schema = RASTER_DOCUMENT_SCHEMA.into();
    }
    let unique: std::collections::BTreeSet<&str> = contents.iter().map(|(id, _)| id.as_str()).collect();
    if contents.len() != snapshot.assets.len() || unique.len() != contents.len() || unique.iter().any(|id| !snapshot.assets.contains_key(id)) {
        retire_raster_snapshot(snapshot);
        return Err("json import: every document asset requires content".into());
    }
    for (id, content) in &contents {
        let restored = asset_content(content).filter(|_| snapshot.assets.contains_key(id)).and_then(|asset| semio_image_snapshot_from_raster_asset(&asset).ok()).map(|image| image_content_child_handle(id, &image).with_local_owner(std::sync::Arc::new(image)));
        match (restored, snapshot.assets.get_mut(id)) {
            (Some(child), Some(slot)) => *slot = child,
            _ => {
                retire_raster_snapshot(snapshot);
                return Err(format!("json import: assetContents of {id} is not the content of a document asset"));
            }
        }
    }
    Ok(snapshot)
}
pub fn deserialize_bytes(bytes: &[u8]) -> Result<RasterSnapshot, String> {
    let text = std::str::from_utf8(bytes).map_err(|error| error.to_string())?;
    let value = parse_json_text(text).map_err(|error| error.to_string())?;
    deserialize(&JsonSnapshot::from_value(value))
}
