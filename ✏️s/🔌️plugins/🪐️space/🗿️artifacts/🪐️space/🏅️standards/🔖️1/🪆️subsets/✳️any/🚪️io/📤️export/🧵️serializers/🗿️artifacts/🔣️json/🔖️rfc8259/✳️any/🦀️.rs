//! 🏢️ space index → json
use crate::standards::v1::subsets::any::schema::snapshot::SSpaceSnapshot;
use semio_s_artifact_stdio_json::standards::v_rfc8259::subsets::base::io::text::snapshot::write_json_pretty;
use semio_s_artifact_stdio_json::JsonSnapshot;

pub fn serialize_bytes(snapshot: &SSpaceSnapshot) -> Result<Vec<u8>, semio_framework_diagnostic::TextError> {
    let value = semio_framework_pack_json::from_dsl_value(&semio_framework_value::ToValue::to_value(snapshot));
    Ok(write_json_pretty(&JsonSnapshot::from_value(value).value).into_bytes())
}
