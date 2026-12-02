//! 📡️ Tagged Puzzle 2D mutation frames for host bindings and history replay. See the authored
//! [binary protocol](📡️.protocol.semio).

//#region 📡️SemioProtocol
/// 📡️ Normative handcrafted binary protocol for this facet (`dialect protocol`).
pub const COMPONENT_PROTOCOL_SEMIO: &str = include_str!("📡️.protocol.semio");
pub const COMPONENT_PROTOCOL_PATH: &str = concat!(module_path!(), "::📡️.protocol.semio");
//#endregion 📡️SemioProtocol

use crate::standards::v1::subsets::any::schema::mutations::Puzzle2dMutation;
#[cfg(test)] use crate::Puzzle2dSnapshot;
use protocol::OpBinary;


/// 📦️ Encodes a `Puzzle2dMutation` to its binary command form.
pub fn encode_op(operation: &Puzzle2dMutation) -> Result<Vec<u8>, protocol::ProtocolError> {
    operation.encode_op()
}

/// 📖️ Decodes a `Puzzle2dMutation` from its binary command form.
pub fn decode_op(bytes: &[u8]) -> Result<Puzzle2dMutation, protocol::ProtocolError> {
    Puzzle2dMutation::decode_op(bytes)
}

//#region 🔖️Store









//#endregion 🔖️Store

//#region 🧪️Tests

//#endregion 🧪️Tests

//#region 🔒️WireFormatGuard
#[cfg(test)]
#[path = "🧪️tests/🔬️wire-format-guard/🦀️.rs"]
mod wire_format_guard;
//#endregion 🔒️WireFormatGuard




mod native_codec {
use super::*;
use crate::standards::v1::subsets::any::schema::mutations::inverse_puzzle2d_mutation;
use crate::standards::v1::subsets::any::schema::mutations::Puzzle2dMutation;


impl OpBinary for Puzzle2dMutation {
    fn encode_op(&self) -> Result<Vec<u8>, protocol::ProtocolError> {
        dsl::variants_binary::encode_tagged_op(COMPONENT_PROTOCOL_SEMIO, self)
    }
    fn decode_op(bytes: &[u8]) -> Result<Self, protocol::ProtocolError> {
        dsl::variants_binary::decode_tagged_op(COMPONENT_PROTOCOL_SEMIO, bytes)
    }
}

dsl::original_tagged_operation_receiving!(Puzzle2dMutation, COMPONENT_PROTOCOL_SEMIO);
dsl::artifact_persisted_encoded_binary_operation!(Puzzle2dMutation);
}

/// 🫳️ Borrows the original concrete leaf of a mutation and its canonical protocol tag before publication: the authoring wire source the artifact store requires.
pub fn prepared_operation_wire_source(operation: &crate::standards::v1::subsets::any::schema::mutations::Puzzle2dMutation) -> Option<store::ArtifactPreparedOperationSource<'_>> {
    fn source<T: semio_framework_dsl_record::DslField + semio_framework_dsl_record::BorrowedDslRecord>(value: &T) -> Option<store::ArtifactPreparedOperationSource<'_>> {
        let spec = T::RECORD;
        let keyword = spec.keyword?;
        let tag = dsl::protocol_record::records(COMPONENT_PROTOCOL_SEMIO).find(|(kind, _)| *kind == keyword)?.1;
        Some(store::ArtifactPreparedOperationSource::Pack { tag, body: value, spec })
    }
    match operation {
        Puzzle2dMutation::CreateNode(value) => source(value),
        Puzzle2dMutation::DeleteNode(value) => source(value),
        Puzzle2dMutation::MoveNode(value) => source(value),
        Puzzle2dMutation::ReplaceNodeGeometry(value) => source(value),
        Puzzle2dMutation::ChangeNodeKind(value) => source(value),
        Puzzle2dMutation::EditNodeText(value) => source(value),
        Puzzle2dMutation::ChangeNodeIcon(value) => source(value),
        Puzzle2dMutation::ScaleNode(value) => source(value),
        Puzzle2dMutation::ChangeNodeVisible(value) => source(value),
        Puzzle2dMutation::ChangeNodeLocked(value) => source(value),
        Puzzle2dMutation::ChangeNodeRoot(value) => source(value),
        Puzzle2dMutation::ChangeNodeAnchor(value) => source(value),
        Puzzle2dMutation::AddNodeHandle(value) => source(value),
        Puzzle2dMutation::RemoveNodeHandle(value) => source(value),
        Puzzle2dMutation::ReplaceNodeHandle(value) => source(value),
        Puzzle2dMutation::ConnectHandles(value) => source(value),
        Puzzle2dMutation::DisconnectHandles(value) => source(value),
        Puzzle2dMutation::ReplaceEdgeGeometry(value) => source(value),
        Puzzle2dMutation::ChangeEdgeKind(value) => source(value),
        Puzzle2dMutation::ChangeEdgeTips(value) => source(value),
        Puzzle2dMutation::ChangeEdgeVisible(value) => source(value),
        Puzzle2dMutation::ChangeEdgeLocked(value) => source(value),
        Puzzle2dMutation::ChangeManifestId(value) => source(value),
        Puzzle2dMutation::ConnectKindCompatibility(value) => source(value),
        Puzzle2dMutation::DisconnectKindCompatibility(value) => source(value),
        Puzzle2dMutation::ReplaceKindCatalogs(value) => source(value),
        Puzzle2dMutation::CreateTargetRegion(value) => source(value),
        Puzzle2dMutation::DeleteTargetRegion(value) => source(value),
        Puzzle2dMutation::MoveTargetRegion(value) => source(value),
        Puzzle2dMutation::ResizeTargetRegion(value) => source(value),
        Puzzle2dMutation::EditTargetRegionLabel(value) => source(value),
        Puzzle2dMutation::ChangeTargetRegionHidden(value) => source(value),
        Puzzle2dMutation::ChangeTargetRegionLocked(value) => source(value),
        Puzzle2dMutation::DragSelection(value) => source(value),
        Puzzle2dMutation::RotateSelection(value) => source(value),
        Puzzle2dMutation::ScaleSelection(value) => source(value),
    }
}
