//! 📥️ jack ← json: the exchange json through the shared graph exchange.

use super::{from_exchange, JackDocument};
use semio_s_artifact_stdio_exchange_graph::{import, GraphFormat, Notice, GraphError};

pub fn deserialize_bytes(bytes: &[u8]) -> Result<(JackDocument, Vec<Notice>), GraphError> {
    let imported = import(bytes, GraphFormat::Json)?;
    let read = from_exchange(&imported.exchange)?;
    Ok((read.document, imported.notices.into_iter().chain(read.notices).collect()))
}
