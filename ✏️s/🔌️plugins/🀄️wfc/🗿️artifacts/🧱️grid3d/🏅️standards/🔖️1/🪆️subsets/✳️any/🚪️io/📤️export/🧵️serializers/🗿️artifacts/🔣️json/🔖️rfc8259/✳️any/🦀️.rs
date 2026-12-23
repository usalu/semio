//! 🔣️ grid3d → `s.stdio.json@rfc8259`: the document's own canonical value, pretty printed by the json artifact.
use crate::standards::v1::subsets::any::schema::snapshot::Grid3dSnapshot;
use semio_s_artifact_stdio_json::standards::v_rfc8259::subsets::base::io::text::snapshot::{parse_json_text, write_json_pretty};

pub fn serialize_bytes(snapshot: &Grid3dSnapshot) -> Result<Vec<u8>, String> {
    let value = parse_json_text(&semio_framework_pack_json::to_json_string(snapshot)).map_err(|error| error.to_string())?;
    Ok(write_json_pretty(&value).into_bytes())
}
