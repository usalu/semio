//! ⚖️ The binary form of the mutations: the pack value of the externally tagged mutation.

//#region 📡️SemioProtocol
/// 📡️ Normative handcrafted binary protocol for this facet (`dialect protocol`).
pub const COMPONENT_PROTOCOL_SEMIO: &str = include_str!("📡️.protocol.semio");
/// 📍️ The protocol's module path.
pub const COMPONENT_PROTOCOL_PATH: &str = concat!(module_path!(), "::📡️.protocol.semio");
//#endregion 📡️SemioProtocol

use crate::schema::mutations::Nest2dMutation;
use protocol::OpBinary;

store::artifact_persisted_pack_value_operation!(Nest2dMutation);
semio_os_kernel::original_pack_value_operation_receiving!(Nest2dMutation);

fn malformed(detail: String) -> protocol::ProtocolError {
    protocol::ProtocolError::Malformed { what: "nest2d mutation / nest2d-Mutation", offset: 0, detail }
}

impl OpBinary for Nest2dMutation {
    fn encode_op(&self) -> Result<Vec<u8>, protocol::ProtocolError> {
        Ok(semio_os_kernel::os_pack::pack_rt::encode_pack_value(&semio_framework_value::ToValue::to_value(self)))
    }

    fn decode_op(bytes: &[u8]) -> Result<Self, protocol::ProtocolError> {
        let value = semio_os_kernel::os_pack::pack_rt::decode_pack_value(bytes).map_err(|error| malformed(error.to_string()))?;
        semio_framework_value::FromValue::from_value(semio_os_kernel::os_pack::pack_rt::renormalize_whole_number_floats(value)).map_err(|error: semio_framework_value::ValueError| malformed(error.to_string()))
    }
}

/// 📦️ Encodes a mutation.
pub fn encode_op(operation: &Nest2dMutation) -> Result<Vec<u8>, protocol::ProtocolError> {
    operation.encode_op()
}

/// 📖️ Decodes a mutation.
pub fn decode_op(bytes: &[u8]) -> Result<Nest2dMutation, protocol::ProtocolError> {
    Nest2dMutation::decode_op(bytes)
}
