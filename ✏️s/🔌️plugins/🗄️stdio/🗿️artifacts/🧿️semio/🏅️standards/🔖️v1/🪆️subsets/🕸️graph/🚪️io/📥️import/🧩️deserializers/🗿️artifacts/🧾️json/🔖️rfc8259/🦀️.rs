//! 🧾️ `json` (rfc8259) → `s.stdio.semio/v1/graph`: only the graph's own canonical JSON shape is accepted.

use semio_s_artifact_stdio_json::standards::v_rfc8259::subsets::base::io::text::snapshot::write_json_text;
use semio_s_artifact_stdio_json::JsonSnapshot;
use semio_s_artifact_stdio_semio_graph_snapshot::schema::snapshot::{SemioGraphSnapshot, STDIO_SEMIOGRAPH_DOCUMENT_SCHEMA};

/// 🕸️ The graph a JSON document states.
pub fn json_to_graph(json: &JsonSnapshot) -> Result<SemioGraphSnapshot, String> {
    let graph: SemioGraphSnapshot = semio_framework_pack_json::from_json_str(&write_json_text(&json.value), semio_framework_pack_json::JsonMemberPolicy::Reject).map_err(|error| error.to_string())?;
    if graph.schema != STDIO_SEMIOGRAPH_DOCUMENT_SCHEMA {
        return Err(format!("not a {STDIO_SEMIOGRAPH_DOCUMENT_SCHEMA} document | kein {STDIO_SEMIOGRAPH_DOCUMENT_SCHEMA}-Dokument"));
    }
    Ok(graph)
}
