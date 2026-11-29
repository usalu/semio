//! 🚪️ Artifact representation codecs.

#[allow(unused_imports)]
mod mutations_codec {
use super::*;
use crate::editor::writer::modes::edit::windows::main::component::config::mutations::*;
use crate::editor::writer::modes::edit::windows::main::component::config::WriterMainWindowConfig;
use crate::editor::writer::modes::edit::windows::main::config::SetCamera;
use crate::editor::writer::modes::edit::windows::main::config::SetEditorSettings;

impl protocol::OpBinary for WriterMainWindowConfigMutation {
    fn encode_op(&self) -> Result<Vec<u8>, protocol::ProtocolError> {
        dsl::variants_binary::encode_op(self)
    }
    fn decode_op(bytes: &[u8]) -> Result<Self, protocol::ProtocolError> {
        dsl::variants_binary::decode_op(bytes)
    }
}

protocol::original_ordinal_operation_receiving!(WriterMainWindowConfigMutation);
}
