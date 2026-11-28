//! 💾️ EN 1992 mutation binary wire.

use crate::En1992Mutation;
use protocol::OpBinary;

pub const COMPONENT_PROTOCOL_SEMIO: &str = "";
pub const COMPONENT_PROTOCOL_PATH: &str = concat!(module_path!(), "::protocol");

impl OpBinary for En1992Mutation {
    fn encode_op(&self) -> Result<Vec<u8>, protocol::ProtocolError> {
        Ok(semio_framework_pack_json::to_json_string(self).into_bytes())
    }
    fn decode_op(bytes: &[u8]) -> Result<Self, protocol::ProtocolError> {
        let text = std::str::from_utf8(bytes).map_err(|e| protocol::ProtocolError::Io(e.to_string()))?;
        semio_framework_pack_json::from_json_str(text, semio_framework_pack_json::JsonMemberPolicy::Reject).map_err(|e| protocol::ProtocolError::Io(e.to_string()))
    }
}

pub fn encode_op(mutation: &En1992Mutation) -> Result<Vec<u8>, protocol::ProtocolError> {
    mutation.encode_op()
}
pub fn decode_op(bytes: &[u8]) -> Result<En1992Mutation, protocol::ProtocolError> {
    En1992Mutation::decode_op(bytes)
}

semio_os_kernel::original_decoded_operation_receiving!(En1992Mutation);
semio_os_kernel::artifact_persisted_encoded_binary_operation!(En1992Mutation);
