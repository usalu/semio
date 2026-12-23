//! 🚪️ Artifact representation codecs.

#[allow(unused_imports)]
mod mutations_codec {
use super::*;
use crate::editor::wfc3d::config::mutations::*;
use crate::editor::wfc3d::config::Wfc3dConfig;
use crate::editor::wfc3d::config::mutations::ReplaceConfig;
use crate::editor::wfc3d::config::mutations::ChangeCamera;
use crate::editor::wfc3d::config::mutations::ChangeActiveTile;
use crate::editor::wfc3d::config::mutations::ChangeOrbit;
use crate::editor::wfc3d::config::mutations::ChangeView;

impl protocol::OpBinary for Wfc3dConfigMutation {
    fn encode_op(&self) -> Result<Vec<u8>, protocol::ProtocolError> {
        dsl::variants_binary::encode_op(self)
    }
    fn decode_op(bytes: &[u8]) -> Result<Self, protocol::ProtocolError> {
        dsl::variants_binary::decode_op(bytes)
    }
}
semio_os_kernel::original_ordinal_operation_receiving!(Wfc3dConfigMutation);
}
