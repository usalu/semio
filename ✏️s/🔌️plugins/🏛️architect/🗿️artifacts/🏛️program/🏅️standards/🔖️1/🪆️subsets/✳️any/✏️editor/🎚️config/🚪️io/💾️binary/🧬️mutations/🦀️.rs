//! 🚪️ Artifact representation codecs.

#[allow(unused_imports)]
mod mutations_codec {
use super::*;
use crate::editor::architect::config::mutations::*;
use crate::editor::architect::config::*;
use crate::editor::architect::config::mutations::SetConfig;

impl protocol::OpBinary for ArchitectConfigMutation {
    fn encode_op(&self) -> Result<Vec<u8>, protocol::ProtocolError> {
        dsl::variants_binary::encode_op(self)
    }
    fn decode_op(bytes: &[u8]) -> Result<Self, protocol::ProtocolError> {
        dsl::variants_binary::decode_op(bytes)
    }
}
semio_os_kernel::original_decoded_operation_receiving!(ArchitectConfigMutation);
}
