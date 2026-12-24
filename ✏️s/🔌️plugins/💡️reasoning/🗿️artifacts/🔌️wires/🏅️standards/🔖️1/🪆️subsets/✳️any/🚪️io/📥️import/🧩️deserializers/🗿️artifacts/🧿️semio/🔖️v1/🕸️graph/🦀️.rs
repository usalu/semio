//! 🚪️ wires <- graph — the hub graph becomes the board's composed content child verbatim; the parent's identity layer and
//! kind catalogues start empty. A board addresses nodes and edges by id: duplicates and dangling edges are refused.

use crate::{empty_wires_identity_snapshot, wires_content_handle, SemioGraphSnapshot, WiresSnapshot, STDIO_SEMIOGRAPH_DOCUMENT_SCHEMA, WIRES_DIALECT};
use semio_framework_artifact_reference::{Dialect, StandardId, SubsetId};
use semio_os_kernel::io::io_mechanism::{ComposedDeserializer, ComposedMember, ComposedSnapshot, IoRunControl};
use {semio_framework::io_schema::IoError, semio_framework::io_schema::IoFidelity, semio_framework::io_schema::IoOutcome, semio_framework::io_schema::IoPayload, semio_framework::io_schema::IoResult};
use semio_framework_value::{DslValue, ValueError, ValueRefusalKind};
use std::collections::BTreeSet;

/// 🕸️ The hub graph dialect.
const SEMIO_GRAPH_DIALECT: Dialect = Dialect { artifact_kind: "s.stdio.semio", standard: StandardId("v1"), subset: SubsetId("graph") };

fn refuse(message: String) -> ValueError {
    ValueError::new(ValueRefusalKind::InvalidValue, message)
}

/// 🕸️ The parent document and its content child for `graph`.
pub fn wires_from_graph(graph: &SemioGraphSnapshot) -> Result<(WiresSnapshot, SemioGraphSnapshot), ValueError> {
    let mut nodes = BTreeSet::new();
    if let Some(node) = graph.nodes.iter().find(|node| !nodes.insert(node.id.value.as_str())) {
        return Err(refuse(format!("wires.duplicate-node: {}", node.id.value)));
    }
    let mut edges = BTreeSet::new();
    for edge in &graph.edges {
        if !edges.insert(edge.id.value.as_str()) {
            return Err(refuse(format!("wires.duplicate-edge: {}", edge.id.value)));
        }
        if let Some(end) = [&edge.source, &edge.target].into_iter().find(|end| !nodes.contains(end.value.as_str())) {
            return Err(refuse(format!("wires.dangling-edge: {} names the missing node {}", edge.id.value, end.value)));
        }
    }
    Ok((WiresSnapshot { wires_snapshot: empty_wires_identity_snapshot(), content: wires_content_handle(graph), meta: DslValue::Null }, graph.clone()))
}

/// 📥️ The registered import of a hub graph into a wires board.
pub struct GraphIntoWires;

impl ComposedDeserializer<WiresSnapshot> for GraphIntoWires {
    const FROM: Dialect = SEMIO_GRAPH_DIALECT;
    const INTO: Dialect = WIRES_DIALECT;
    const FIDELITY: IoFidelity = IoFidelity::Exact;
    async fn deserialize(payload: &IoPayload, control: &mut IoRunControl<'_, '_>) -> IoResult<ComposedSnapshot<WiresSnapshot>> {
        control.checkpoint().map_err(IoError::from_value_error)?;
        let IoPayload::Binary(bytes) = payload else { return Err(IoError::from_value_error(refuse("wires.graph-payload: expected a binary graph pack".into()))) };
        let graph = <SemioGraphSnapshot as pack::snapshot::ArtifactPack>::decode_pack(bytes).map_err(|error| IoError::from_value_error(refuse(format!("wires.graph-payload: {error}"))))?;
        let (parent, content) = wires_from_graph(&graph).map_err(IoError::from_value_error)?;
        let member = ComposedMember { slot: "content".into(), child_id: parent.content.child_id.clone(), reference: parent.content.target.clone(), schema: STDIO_SEMIOGRAPH_DOCUMENT_SCHEMA.into(), pack: pack::snapshot::ArtifactPack::encode_pack(&content) };
        let parent_id = semio_os_kernel::content_id("wires-document", &pack::snapshot::ArtifactPack::encode_pack(&parent));
        Ok(IoOutcome::clean(ComposedSnapshot { parent_id, parent, members: vec![member] }))
    }
}
