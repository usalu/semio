//! 🚪️ Artifact representation codecs.

#[allow(unused_imports)]
mod mutations_codec {
use super::*;
use crate::editor::equation::modes::edit::windows::graph::config::mutations::*;
use crate::editor::equation::modes::edit::windows::graph::config::{EquationCamera, EquationGraphWindowConfig};

impl protocol::OpBinary for EquationGraphWindowConfigMutation {
    fn encode_op(&self) -> Result<Vec<u8>, protocol::ProtocolError> {
        dsl::variants_binary::encode_op(self)
    }
    fn decode_op(bytes: &[u8]) -> Result<Self, protocol::ProtocolError> {
        dsl::variants_binary::decode_op(bytes)
    }
}

protocol::original_ordinal_operation_receiving!(EquationGraphWindowConfigMutation);
}
