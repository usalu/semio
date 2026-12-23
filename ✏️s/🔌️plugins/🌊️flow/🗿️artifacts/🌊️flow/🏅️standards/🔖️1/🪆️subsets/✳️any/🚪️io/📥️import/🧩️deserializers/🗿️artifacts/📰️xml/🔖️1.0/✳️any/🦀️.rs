//! 📥️ flow ← stdio.xml: a GraphML document.

use crate::{import_snapshot, GraphError, GraphFormat, Notice};
use semio_s_artifact_flow_flow_schema::FlowSnapshot;

pub fn deserialize_bytes(bytes: &[u8]) -> Result<(FlowSnapshot, Vec<Notice>), GraphError> {
    import_snapshot(bytes, GraphFormat::GraphMl)
}
