//! 📤️ dag → xlsx: node and edge sheets of the whole document, through the shared graph exchange.

use super::{to_exchange, DagDocument};
use semio_s_artifact_stdio_exchange_graph::{export, Exported, GraphError, GraphFormat};

pub fn serialize_bytes(document: &DagDocument) -> Result<Exported, GraphError> {
    export(&to_exchange(document), GraphFormat::Xlsx)
}
