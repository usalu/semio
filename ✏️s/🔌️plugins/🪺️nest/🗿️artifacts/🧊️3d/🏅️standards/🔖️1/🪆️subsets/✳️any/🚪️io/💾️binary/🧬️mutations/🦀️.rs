//! ⚖️ Binary operations are the pack value of the mutation.

use crate::schema::mutations::Nest3dMutation;
use protocol::OpBinary;

/// 📡️ The protocol of this format.
pub const COMPONENT_PROTOCOL_SEMIO: &str = include_str!("📡️.protocol.semio");

impl OpBinary for Nest3dMutation {
    fn encode_op(&self) -> Result<Vec<u8>, protocol::ProtocolError> {
        Ok(store::os_pack::pack_rt::encode_pack_value(&semio_framework_value::ToValue::to_value(self)))
    }

    fn decode_op(bytes: &[u8]) -> Result<Self, protocol::ProtocolError> {
        let malformed = |detail: String| protocol::ProtocolError::Malformed { what: "nest3d mutation", offset: 0, detail };
        let value = store::os_pack::pack_rt::decode_pack_value(bytes).map_err(|error| malformed(error.to_string()))?;
        semio_framework_value::FromValue::from_value(store::os_pack::pack_rt::renormalize_whole_number_floats(value)).map_err(|error| malformed(error.to_string()))
    }
}

dsl::original_pack_value_operation_receiving!(Nest3dMutation);
