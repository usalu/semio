//! 📥️ wires ← xml: a GraphML document through the shared graph exchange.

use super::{from_exchange, WiresDocument, WiresExchangeError};
use semio_s_artifact_stdio_exchange_graph::{import, GraphFormat, Notice};

pub fn deserialize_bytes(bytes: &[u8]) -> Result<(WiresDocument, Vec<Notice>), WiresExchangeError> {
    let imported = import(bytes, GraphFormat::GraphMl).map_err(|error| WiresExchangeError(error.message))?;
    let (document, notices) = from_exchange(&imported.exchange)?;
    Ok((document, imported.notices.into_iter().chain(notices).collect()))
}
