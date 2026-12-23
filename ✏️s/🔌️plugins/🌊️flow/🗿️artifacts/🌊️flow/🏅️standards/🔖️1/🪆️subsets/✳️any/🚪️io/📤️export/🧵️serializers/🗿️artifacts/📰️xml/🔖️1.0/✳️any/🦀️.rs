//! 📤️ flow → stdio.xml: GraphML.

use crate::{export_snapshot, Exported, GraphError, GraphFormat};
use semio_s_artifact_flow_flow_schema::FlowSnapshot;

pub fn serialize_bytes(from: &FlowSnapshot) -> Result<Exported, GraphError> {
    export_snapshot(from, GraphFormat::GraphMl)
}
