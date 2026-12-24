//! 🧾️ `s.stdio.semio/v1/graph` → `json` (rfc8259): the snapshot's canonical JSON tree.

use semio_s_artifact_stdio_json::standards::v_rfc8259::subsets::base::io::text::snapshot::parse_json_text;
use semio_s_artifact_stdio_json::{JsonSnapshot, STDIO_JSON_DOCUMENT_SCHEMA};
use semio_s_artifact_stdio_semio_graph_snapshot::schema::snapshot::SemioGraphSnapshot;

/// 🔣️ The graph as a JSON document.
pub fn graph_to_json(graph: &SemioGraphSnapshot) -> Result<JsonSnapshot, String> {
    let value = parse_json_text(&semio_framework_pack_json::to_json_string(graph)).map_err(|error| error.to_string())?;
    Ok(JsonSnapshot { schema: STDIO_JSON_DOCUMENT_SCHEMA.into(), value })
}
