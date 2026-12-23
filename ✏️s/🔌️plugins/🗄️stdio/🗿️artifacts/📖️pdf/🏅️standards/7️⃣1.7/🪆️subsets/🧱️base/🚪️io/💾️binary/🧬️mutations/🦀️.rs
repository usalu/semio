//! 🧾️ Semio Pack representation for PDF 1.7 mutations.

use crate::standards::v1_7::subsets::base::schema::mutations::PdfMutation;
use protocol::{OpBinary, ProtocolError};
use semio_framework_value::{FromValue, ToValue};
use store::os_pack::pack_rt::{decode_pack_value, encode_pack_value, renormalize_whole_number_floats};

pub const COMPONENT_PROTOCOL_SEMIO: &str = include_str!("📡️.protocol.semio");
pub const COMPONENT_PROTOCOL_PATH: &str = concat!(module_path!(), "::📡️.protocol.semio");

impl OpBinary for PdfMutation {
    fn encode_op(&self) -> Result<Vec<u8>, ProtocolError> {
        Ok(encode_pack_value(&self.to_value()))
    }

    fn decode_op(bytes: &[u8]) -> Result<Self, ProtocolError> {
        let malformed = |detail| ProtocolError::Malformed { what: "PdfMutation", offset: 0, detail };
        let value = decode_pack_value(bytes).map_err(|error| malformed(error.to_string()))?;
        Self::from_value(renormalize_whole_number_floats(value)).map_err(|error| malformed(error.to_string()))
    }
}

dsl::original_pack_value_operation_receiving!(PdfMutation);

impl store::ArtifactPersistedOperation for PdfMutation {
    /// 🎒️ Persisted PDF operations are Pack Values whose conflict segments and original edit message the document's own Store catalog and its replacements share.
    fn install_persisted_receiving(wire: store::ArtifactOperationWire<Self>) -> store::ArtifactOperationWire<Self> {
        store::original_edit::with_original_edit_message(wire.with_original_pack_value_receiving().with_original_target(Self::original_conflict_target))
    }
}

/// 📮️ LAW: a bound store publishes the binary frame a reload decodes, never the canonical text.
#[cfg(test)]
#[test]
fn published_bytes_are_the_frame_a_reload_decodes() {
    use semio_os_kernel::os_store::{ArtifactOperationWire, ArtifactPersistedOperation, ArtifactPreparedOperationSource};
    let wire = <PdfMutation as ArtifactPersistedOperation>::install_persisted_receiving(ArtifactOperationWire::canonical());
    for operation in [PdfMutation::RemovePage(crate::standards::v1_7::subsets::base::schema::mutations::RemovePage { index: 0 })] {
        let Some(ArtifactPreparedOperationSource::Encoded { body }) = wire.source(&operation) else { panic!("the published source is not the binary frame") };
        assert_eq!(<PdfMutation as protocol::OpBinary>::decode_op(&body.encode_once().expect("published frame")).expect("reload"), operation);
    }
}
