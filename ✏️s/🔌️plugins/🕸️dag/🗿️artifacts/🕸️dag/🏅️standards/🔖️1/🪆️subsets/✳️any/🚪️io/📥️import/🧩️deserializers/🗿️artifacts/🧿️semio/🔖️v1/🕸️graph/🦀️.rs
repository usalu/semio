//! 🚪️ dag <- graph — the hub graph becomes the dag's composed content child verbatim (node ids, labels, ports, edge
//! direction and properties). A dag is acyclic and addresses edges by node id: an input that breaks either rule is refused.

use crate::standards::v1::subsets::any::io::export::serializers::artifacts::semio::v1::graph::SEMIO_GRAPH_DIALECT;
use crate::{dag_content_handle, DagSnapshot, DAG_DOCUMENT_SCHEMA};
use semio_framework_artifact_reference::{Dialect, StandardId, SubsetId};
use semio_framework_value::{ValueError, ValueRefusalKind};
use semio_os_kernel::io::io_mechanism::{ComposedDeserializer, ComposedMember, ComposedSnapshot, IoRunControl};
use semio_s_artifact_stdio_semio_graph::schema::snapshot::{SemioGraphSnapshot, STDIO_SEMIOGRAPH_DOCUMENT_SCHEMA};
use {semio_framework::io_schema::IoError, semio_framework::io_schema::IoFidelity, semio_framework::io_schema::IoOutcome, semio_framework::io_schema::IoPayload, semio_framework::io_schema::IoResult};
use std::collections::{BTreeMap, BTreeSet};

/// 🕸️ The native dag dialect.
const DAG: Dialect = Dialect { artifact_kind: "s.dag.dag", standard: StandardId("1"), subset: SubsetId::ANY };

fn refuse(message: String) -> ValueError {
    ValueError::new(ValueRefusalKind::InvalidValue, message)
}

/// 🔁️ The first directed cycle in node order, closed on its entry node.
fn first_cycle(graph: &SemioGraphSnapshot) -> Option<Vec<&str>> {
    let mut targets: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
    for edge in &graph.edges {
        targets.entry(&edge.source.value).or_default().push(&edge.target.value);
    }
    let mut done: BTreeMap<&str, bool> = BTreeMap::new();
    for node in &graph.nodes {
        let root = node.id.value.as_str();
        if done.contains_key(root) {
            continue;
        }
        done.insert(root, false);
        let mut stack = vec![(root, 0usize)];
        while let Some((current, next)) = stack.last_mut() {
            let current = *current;
            let target = targets.get(current).and_then(|all| all.get(*next)).copied();
            *next += 1;
            match target.map(|target| (target, done.get(target).copied())) {
                Some((target, None)) => {
                    done.insert(target, false);
                    stack.push((target, 0));
                }
                Some((target, Some(false))) => {
                    let start = stack.iter().position(|(node, _)| *node == target).unwrap_or(0);
                    return Some(stack[start..].iter().map(|(node, _)| *node).chain([target]).collect());
                }
                Some((_, Some(true))) => {}
                None => {
                    done.insert(current, true);
                    stack.pop();
                }
            }
        }
    }
    None
}

/// 🕸️ The parent document and its content child for `graph`.
pub fn dag_from_graph(graph: &SemioGraphSnapshot) -> Result<(DagSnapshot, SemioGraphSnapshot), ValueError> {
    let mut nodes = BTreeSet::new();
    if let Some(node) = graph.nodes.iter().find(|node| !nodes.insert(node.id.value.as_str())) {
        return Err(refuse(format!("dag.duplicate-node: {}", node.id.value)));
    }
    let mut edges = BTreeSet::new();
    for edge in &graph.edges {
        if !edges.insert(edge.id.value.as_str()) {
            return Err(refuse(format!("dag.duplicate-edge: {}", edge.id.value)));
        }
        if let Some(end) = [&edge.source, &edge.target].into_iter().find(|end| !nodes.contains(end.value.as_str())) {
            return Err(refuse(format!("dag.dangling-edge: {} names the missing node {}", edge.id.value, end.value)));
        }
    }
    if let Some(cycle) = first_cycle(graph) {
        return Err(refuse(format!("dag.cycle: {}", cycle.join(" -> "))));
    }
    Ok((DagSnapshot { schema: DAG_DOCUMENT_SCHEMA.into(), content: dag_content_handle(graph) }, graph.clone()))
}

/// 📥️ The registered import of a hub graph into a dag.
pub struct GraphIntoDag;

impl ComposedDeserializer<DagSnapshot> for GraphIntoDag {
    const FROM: Dialect = SEMIO_GRAPH_DIALECT;
    const INTO: Dialect = DAG;
    const FIDELITY: IoFidelity = IoFidelity::Exact;
    async fn deserialize(payload: &IoPayload, control: &mut IoRunControl<'_, '_>) -> IoResult<ComposedSnapshot<DagSnapshot>> {
        control.checkpoint().map_err(IoError::from_value_error)?;
        let IoPayload::Binary(bytes) = payload else { return Err(IoError::from_value_error(refuse("dag.graph-payload: expected a binary graph pack".into()))) };
        let graph = <SemioGraphSnapshot as pack::snapshot::ArtifactPack>::decode_pack(bytes).map_err(|error| IoError::from_value_error(refuse(format!("dag.graph-payload: {error}"))))?;
        let (parent, content) = dag_from_graph(&graph).map_err(IoError::from_value_error)?;
        let member = ComposedMember { slot: "content".into(), child_id: parent.content.child_id.clone(), reference: parent.content.target.clone(), schema: STDIO_SEMIOGRAPH_DOCUMENT_SCHEMA.into(), pack: pack::snapshot::ArtifactPack::encode_pack(&content) };
        let parent_id = semio_os_kernel::content_id("dag-document", &pack::snapshot::ArtifactPack::encode_pack(&parent));
        Ok(IoOutcome::clean(ComposedSnapshot { parent_id, parent, members: vec![member] }))
    }
}
