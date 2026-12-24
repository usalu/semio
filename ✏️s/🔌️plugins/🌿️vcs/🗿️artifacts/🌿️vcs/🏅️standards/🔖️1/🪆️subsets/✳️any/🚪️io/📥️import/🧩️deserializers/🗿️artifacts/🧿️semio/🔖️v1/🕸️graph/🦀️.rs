//! 🌿️ vcs <- semio graph: only a graph holding one `vcs` record node is a record; other graphs are refused.

use crate::standards::v1::subsets::any::io::export::serializers::artifacts::semio::v1::graph::vcs_graph;
use crate::standards::v1::subsets::any::io::{vcs_from_record, vcs_refused, vcs_warning, VCS_RECORD_COLUMNS};
use crate::VcsSnapshot;
use semio_os_kernel::io::io_mechanism::Deserializer;
use {semio_framework_artifact_reference::Dialect,semio_framework::io_schema::IoFidelity,semio_framework::io_schema::IoOutcome,semio_framework::io_schema::IoPayload,semio_framework::io_schema::IoResult};
use {semio_framework_artifact_reference::StandardId,semio_framework_artifact_reference::SubsetId};
use semio_s_artifact_stdio_semio_graph_snapshot::schema::snapshot::SemioGraphSnapshot;
use semio_s_artifact_stdio_semio_value_model::schema::snapshot::SemioValue;

pub const GRAPH_DIALECT: Dialect = Dialect { artifact_kind: "s.stdio.semio", standard: StandardId("v1"), subset: SubsetId("graph") };

pub struct GraphIntoVcs;

impl Deserializer<VcsSnapshot> for GraphIntoVcs {
    const FROM: Dialect = GRAPH_DIALECT;
    const FIDELITY: IoFidelity = IoFidelity::Exact;
    async fn deserialize(payload: &IoPayload, _control: &mut semio_os_kernel::io::io_mechanism::IoRunControl<'_, '_>) -> IoResult<VcsSnapshot> {
        let IoPayload::Binary(bytes) = payload else {
            return Err(vcs_refused("expected a binary semio graph payload"));
        };
        let graph = <SemioGraphSnapshot as pack::snapshot::ArtifactPack>::decode_pack(bytes).map_err(|error| vcs_refused(error.to_string()))?;
        let mut records = graph.nodes.iter().filter(|node| node.kind == "vcs");
        let (Some(record), None) = (records.next(), records.next()) else {
            return Err(vcs_refused("the graph does not hold exactly one `vcs` record node"));
        };
        let tags = graph.edges.iter().filter(|edge| edge.source == record.id && edge.kind == "tagged").filter_map(|edge| graph.nodes.iter().find(|node| node.id == edge.target)).map(|node| node.label.clone()).collect::<Vec<_>>();
        let header: Vec<String> = VCS_RECORD_COLUMNS.iter().map(ToString::to_string).collect();
        let values = VCS_RECORD_COLUMNS.iter().map(|name| match *name {
            "title" => Ok(record.label.clone()),
            "tags" => Ok(String::new()),
            _ => match record.properties.iter().find(|entry| entry.key == *name).map(|entry| &entry.value) {
                Some(SemioValue::Str { value }) => Ok(value.clone()),
                Some(SemioValue::Int { lexeme }) => Ok(lexeme.clone()),
                _ => Err(vcs_refused(format!("the record node has no `{name}` property"))),
            },
        }).collect::<Result<Vec<_>, _>>()?;
        let snapshot = VcsSnapshot { tags, ..vcs_from_record(&header, &values).map_err(vcs_refused)? };
        let diagnostics = if vcs_graph(&snapshot) == graph { Vec::new() } else { vec![vcs_warning("vcs.graph.content", "nodes, edges, properties and layout beyond the record were dropped")] };
        Ok(IoOutcome { value: snapshot, diagnostics })
    }
}
