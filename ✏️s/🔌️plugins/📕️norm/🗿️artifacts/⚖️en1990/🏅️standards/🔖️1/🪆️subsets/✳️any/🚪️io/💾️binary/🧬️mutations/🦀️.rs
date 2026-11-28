//! ⚖️ EN 1990 basis of structural design — binary command protocol surface + laws (constitutional: protocol).

//#region 📡️SemioProtocol
/// 📡️ Normative handcrafted binary protocol for this facet (`dialect protocol`).
pub const COMPONENT_PROTOCOL_SEMIO: &str = include_str!("📡️.protocol.semio");
pub const COMPONENT_PROTOCOL_PATH: &str = concat!(module_path!(), "::📡️.protocol.semio");
//#endregion 📡️SemioProtocol

use crate::En1990Mutation;
use protocol::OpBinary;

/// 📦️ Encodes a document mutation to its binary op form.
pub fn encode_op(mutation: &En1990Mutation) -> Result<Vec<u8>, protocol::ProtocolError> {
    mutation.encode_op()
}

/// 📖️ Decodes a document mutation from its binary op form.
pub fn decode_op(bytes: &[u8]) -> Result<En1990Mutation, protocol::ProtocolError> {
    En1990Mutation::decode_op(bytes)
}

mod native_codec {
use crate::En1990Mutation;

impl protocol::OpBinary for En1990Mutation {
    fn encode_op(&self) -> Result<Vec<u8>, protocol::ProtocolError> {
        semio_s_artifact_norm_contract::payload_op_binary::encode::<semio_s_artifact_norm_en1990_model::En1990Snapshot, _>(include_str!("📡️.protocol.semio"), self)
    }
    fn decode_op(bytes: &[u8]) -> Result<Self, protocol::ProtocolError> {
        semio_s_artifact_norm_contract::payload_op_binary::decode::<semio_s_artifact_norm_en1990_model::En1990Snapshot, _>(include_str!("📡️.protocol.semio"), bytes)
    }
}

semio_os_kernel::original_decoded_operation_receiving!(En1990Mutation);
semio_os_kernel::artifact_persisted_encoded_binary_operation!(En1990Mutation);
}
