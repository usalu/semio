//! 📤️ wires → csv: the node table as csv of the whole document, through the shared graph exchange.

use super::{to_exchange, WiresDocument};
use semio_s_artifact_stdio_exchange_graph::{export, Exported, GraphError, GraphFormat};

pub fn serialize_bytes(document: &WiresDocument) -> Result<Exported, GraphError> {
    export(&to_exchange(document), GraphFormat::NodesCsv)
}

pub fn serialize_edge_bytes(document: &WiresDocument) -> Result<Exported, GraphError> {
    export(&to_exchange(document), GraphFormat::EdgesCsv)
}
