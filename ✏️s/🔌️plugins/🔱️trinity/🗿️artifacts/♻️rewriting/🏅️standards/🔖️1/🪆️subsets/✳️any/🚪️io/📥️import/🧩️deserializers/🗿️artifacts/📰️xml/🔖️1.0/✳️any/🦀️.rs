//! 📥️ rewriting ← xml: a GraphML document through the shared graph exchange.

use super::{from_exchange, RewritingDocument};
use semio_s_artifact_stdio_exchange_graph::{import, GraphFormat, Notice, GraphError};

pub fn deserialize_bytes(bytes: &[u8]) -> Result<(RewritingDocument, Vec<Notice>), GraphError> {
    let imported = import(bytes, GraphFormat::GraphMl)?;
    let read = from_exchange(&imported.exchange)?;
    Ok((read.0, imported.notices.into_iter().chain(read.1).collect()))
}
