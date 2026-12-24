//! 📤️ jack → json: the exchange as json of the whole document, through the shared graph exchange.

use super::{to_exchange, JackDocument};
use semio_s_artifact_stdio_exchange_graph::{export, Exported, GraphError, GraphFormat};

pub fn serialize_bytes(document: &JackDocument) -> Result<Exported, GraphError> {
    export(&to_exchange(document), GraphFormat::Json)
}
