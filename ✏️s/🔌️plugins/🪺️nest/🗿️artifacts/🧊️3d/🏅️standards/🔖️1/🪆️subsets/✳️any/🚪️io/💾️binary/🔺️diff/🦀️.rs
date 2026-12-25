//! 💾️ Delta binary is its wire value.

use crate::schema::diff::Nest3dDiff;

impl semio_os_kernel::DiffBinary for Nest3dDiff {
    fn encode_diff(&self) -> Result<Vec<u8>, semio_os_kernel::ProtocolError> {
        Ok(semio_os_kernel::os_pack::pack_rt::encode_wire_value(&semio_framework_value::ToValue::to_value(self)))
    }
    fn decode_diff(bytes: &[u8]) -> Result<Self, semio_os_kernel::ProtocolError> {
        let malformed = |detail: String| semio_os_kernel::ProtocolError::Malformed { what: "artifact diff", offset: 0, detail };
        let value = semio_os_kernel::os_pack::pack_rt::decode_wire_value(bytes).map_err(|error| malformed(error.to_string()))?;
        semio_framework_value::FromValue::from_value(value).map_err(|error: semio_framework_value::ValueError| malformed(error.to_string()))
    }
}
