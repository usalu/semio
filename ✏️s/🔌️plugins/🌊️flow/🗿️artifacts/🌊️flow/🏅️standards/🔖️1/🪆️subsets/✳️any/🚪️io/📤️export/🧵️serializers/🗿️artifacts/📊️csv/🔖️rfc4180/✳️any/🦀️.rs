//! 📤️ flow → stdio.csv: the node table as CSV.

use crate::{export_snapshot, Exported, GraphError, GraphFormat};
use semio_s_artifact_flow_flow_schema::FlowSnapshot;

pub fn serialize_bytes(from: &FlowSnapshot) -> Result<Exported, GraphError> {
    export_snapshot(from, GraphFormat::NodesCsv)
}
