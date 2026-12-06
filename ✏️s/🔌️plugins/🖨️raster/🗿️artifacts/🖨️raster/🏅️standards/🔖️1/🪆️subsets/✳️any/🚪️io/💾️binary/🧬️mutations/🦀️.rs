//! ⚖️ Raster artifact — binary command protocol surface + laws (constitutional: spr).

//#region 📡️SemioProtocol
/// 📡️ Normative handcrafted binary protocol for this facet (`dialect protocol`).
pub const COMPONENT_PROTOCOL_SEMIO: &str = include_str!("📡️.protocol.semio");
pub const COMPONENT_PROTOCOL_PATH: &str = concat!(module_path!(), "::📡️.protocol.semio");
//#endregion 📡️SemioProtocol

use crate::RasterMutation;
use protocol::OpBinary;

/// 📦️ Encodes a `RasterMutation` to its binary command form.
pub async fn encode_op(operation: &RasterMutation) -> Result<Vec<u8>, protocol::ProtocolError> {
    operation.encode_op()
}

/// 📖️ Decodes a `RasterMutation` from its binary command form.
pub async fn decode_op(bytes: &[u8]) -> Result<RasterMutation, protocol::ProtocolError> {
    RasterMutation::decode_op(bytes)
}

//#region 🔖️RetainedStoreInitialization

//#endregion 🔖️RetainedStoreInitialization

//#region 🧪️Tests
//#endregion 🧪️Tests

mod native_codec {
use super::*;
use crate::text::{RasterMutationDsl, raster_mutation_to_dsl};

impl OpBinary for RasterMutationDsl {
    fn encode_op(&self) -> Result<Vec<u8>, protocol::ProtocolError> {
        dsl::variants_binary::encode_tagged_op(include_str!("📡️.protocol.semio"), self)
    }
    fn decode_op(bytes: &[u8]) -> Result<Self, protocol::ProtocolError> {
        dsl::variants_binary::decode_tagged_op(include_str!("📡️.protocol.semio"), bytes)
    }
}

impl OpBinary for RasterMutation {
    fn encode_op(&self) -> Result<Vec<u8>, protocol::ProtocolError> {
        let dsl = raster_mutation_to_dsl(self);
        let encoded = dsl.encode_op();
        let retired = semio_s_artifact_raster_raster_model::retire_raster_value_cold(dsl);
        encoded.and_then(|bytes| retired.map(|()| bytes).map_err(|error| protocol::ProtocolError::Malformed {
            what: "raster mutation",
            offset: 0,
            detail: error.to_string(),
        }))
    }

    fn decode_op(bytes: &[u8]) -> Result<Self, protocol::ProtocolError> {
        receive_decoded_mutation(RasterMutationDsl::decode_op(bytes)?).map_err(|error|protocol::ProtocolError::Malformed{what:"raster mutation",offset:0,detail:error.to_string()})
    }
}
}

#[path="original.rs"]
mod original;
pub(crate) use original::receive_decoded_mutation;

#[path="borrowed.rs"]
mod borrowed;
pub use borrowed::projected_source;
