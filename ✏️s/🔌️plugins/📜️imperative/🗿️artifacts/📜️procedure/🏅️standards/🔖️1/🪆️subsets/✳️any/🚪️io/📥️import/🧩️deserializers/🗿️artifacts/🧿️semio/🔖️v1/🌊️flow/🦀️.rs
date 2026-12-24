//! 🚪️ procedure <- semio flow: the program the graph's sequence and body edges describe, with an empty seed.

use crate::standards::v1::subsets::any::io::hubs::{composed, refused, warning, ProcedureProgram};
use crate::ProcedureSnapshot;
use semio_os_kernel::io::io_mechanism::{ComposedDeserializer, ComposedSnapshot};
use {semio_framework_artifact_reference::Dialect,semio_framework::io_schema::IoFidelity,semio_framework::io_schema::IoOutcome,semio_framework::io_schema::IoPayload,semio_framework::io_schema::IoResult};
use {semio_framework_artifact_reference::StandardId,semio_framework_artifact_reference::SubsetId};
use semio_s_artifact_imperative_procedure_snapshot::{flow_content_snapshot_from_path, path_from_flow_content_snapshot};
use semio_s_artifact_stdio_semio_flow::schema::snapshot::SemioFlowSnapshot;

pub const FLOW_DIALECT: Dialect = Dialect { artifact_kind: "s.stdio.semio", standard: StandardId("v1"), subset: SubsetId("flow") };

pub struct FlowIntoProcedure;

impl ComposedDeserializer<ProcedureSnapshot> for FlowIntoProcedure {
    const FROM: Dialect = FLOW_DIALECT;
    const INTO: Dialect = crate::PROCEDURE_DIALECT;
    const FIDELITY: IoFidelity = IoFidelity::Lossy;
    async fn deserialize(payload: &IoPayload, control: &mut semio_os_kernel::io::io_mechanism::IoRunControl<'_, '_>) -> IoResult<ComposedSnapshot<ProcedureSnapshot>> {
        let IoPayload::Binary(bytes) = payload else {
            return Err(refused("expected a binary semio flow payload"));
        };
        let flow = <SemioFlowSnapshot as pack::snapshot::ArtifactPack>::decode_pack(bytes).map_err(refused)?;
        let program = ProcedureProgram { path: path_from_flow_content_snapshot(&flow), seed: Default::default() };
        let canonical = flow_content_snapshot_from_path(&program.path);
        let mut diagnostics = Vec::new();
        if canonical.nodes.len() < flow.nodes.len() {
            diagnostics.push(warning("procedure.flow.unreached", "nodes the program order does not reach were dropped"));
        }
        if flow.edges.iter().any(|edge| !canonical.edges.iter().any(|kept| kept.from == edge.from && kept.to == edge.to && kept.kind == edge.kind)) {
            diagnostics.push(warning("procedure.flow.connections", "connections that are not sequence or body order were dropped"));
        }
        if canonical.nodes.iter().any(|kept| !flow.nodes.contains(kept)) {
            diagnostics.push(warning("procedure.flow.layout", "node labels, positions and unreadable parameter values were not kept"));
        }
        Ok(IoOutcome { value: composed(&program, control)?, diagnostics })
    }
}
