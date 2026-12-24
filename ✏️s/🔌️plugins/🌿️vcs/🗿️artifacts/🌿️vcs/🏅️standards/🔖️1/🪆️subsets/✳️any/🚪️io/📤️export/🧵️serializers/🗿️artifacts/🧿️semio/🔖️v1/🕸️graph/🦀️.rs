//! 🌿️ vcs -> semio graph: one `vcs` record node and one `tag` node per tag, joined by `tagged` edges in tag order.

use crate::VcsSnapshot;
use semio_os_kernel::io::io_mechanism::{ArchiveChildren, Serializer};
use {semio_framework_artifact_reference::Dialect,semio_framework::io_schema::IoFidelity,semio_framework::io_schema::IoOutcome,semio_framework::io_schema::IoPayload,semio_framework::io_schema::IoResult};
use {semio_framework_artifact_reference::StandardId,semio_framework_artifact_reference::SubsetId};
use semio_s_artifact_stdio_semio_base::schema::geometry::SemioPoint2;
use semio_s_artifact_stdio_semio_graph_snapshot::schema::snapshot::{GraphEdgeId, GraphNodeId, SemioGraphEdge, SemioGraphNode, SemioGraphSnapshot, STDIO_SEMIOGRAPH_DOCUMENT_SCHEMA};
use semio_s_artifact_stdio_semio_value_model::schema::snapshot::{SemioValue, SemioValueEntry};

pub const GRAPH_DIALECT: Dialect = Dialect { artifact_kind: "s.stdio.semio", standard: StandardId("v1"), subset: SubsetId("graph") };

/// 🕸️ The record graph of a snapshot, also the import's measure of what a foreign graph carried beyond the record.
pub(crate) fn vcs_graph(from: &VcsSnapshot) -> SemioGraphSnapshot {
    let node = |id: String, kind: &str, label: &str, row: usize, properties: Vec<SemioValueEntry>| SemioGraphNode { id: GraphNodeId { value: id }, kind: kind.into(), label: label.into(), position: SemioPoint2 { x: if row == 0 { 0.0 } else { 240.0 }, y: row.saturating_sub(1) as f64 * 80.0 }, width: 200.0, height: 60.0, ports: Vec::new(), properties };
    let text = |key: &str, value: &str| SemioValueEntry { key: key.into(), value: SemioValue::Str { value: value.into() } };
    let record = vec![text("schema", &from.schema), SemioValueEntry { key: "counter".into(), value: SemioValue::Int { lexeme: from.counter.to_string() } }, text("notes", &from.notes), text("status", &from.status)];
    let mut nodes = vec![node("vcs".into(), "vcs", &from.title, 0, record)];
    let mut edges = Vec::new();
    for (index, tag) in from.tags.iter().enumerate() {
        let id = format!("tag-{index}");
        nodes.push(node(id.clone(), "tag", tag, index + 1, Vec::new()));
        edges.push(SemioGraphEdge { id: GraphEdgeId { value: format!("tagged-{index}") }, source: GraphNodeId { value: "vcs".into() }, target: GraphNodeId { value: id }, kind: "tagged".into(), label: String::new(), source_port: None, target_port: None, properties: Vec::new() });
    }
    SemioGraphSnapshot { schema: STDIO_SEMIOGRAPH_DOCUMENT_SCHEMA.into(), nodes, edges }
}

pub struct VcsIntoGraph;

impl Serializer<VcsSnapshot> for VcsIntoGraph {
    const INTO: Dialect = GRAPH_DIALECT;
    const FIDELITY: IoFidelity = IoFidelity::Exact;
    async fn serialize(from: &VcsSnapshot, _: &ArchiveChildren, _control: &mut semio_os_kernel::io::io_mechanism::IoRunControl<'_, '_>) -> IoResult<IoPayload> {
        Ok(IoOutcome::clean(IoPayload::Binary(<SemioGraphSnapshot as pack::snapshot::ArtifactPack>::encode_pack(&vcs_graph(from)))))
    }
}
