//! 🚪️ dag -> graph — the dag's composed content child is a hub graph already: it is published verbatim.

use crate::{dag_content_snapshot, dag_derivable_scene, DagSnapshot, SemioGraphMutation};
use semio_framework_artifact_reference::{Dialect, StandardId, SubsetId};
use semio_framework_value::{ValueError, ValueRefusalKind};
use semio_os_kernel::io::io_mechanism::{ArchiveChildren, IoRunControl, Serializer};
use semio_s_artifact_stdio_semio_graph::schema::snapshot::SemioGraphSnapshot;
use {semio_framework::io_schema::IoError, semio_framework::io_schema::IoFidelity, semio_framework::io_schema::IoOutcome, semio_framework::io_schema::IoPayload, semio_framework::io_schema::IoResult};

/// 🕸️ The hub graph dialect.
pub const SEMIO_GRAPH_DIALECT: Dialect = Dialect { artifact_kind: "s.stdio.semio", standard: StandardId("v1"), subset: SubsetId("graph") };

fn refused(message: impl std::fmt::Display) -> IoError {
    IoError::from_value_error(ValueError::new(ValueRefusalKind::InvalidValue, message.to_string()))
}

/// 🪆️ The dag's graph: replayed from its archived member, or derived for a child that names a bundled or empty graph.
async fn content(from: &DagSnapshot, children: &ArchiveChildren) -> Result<SemioGraphSnapshot, IoError> {
    let Some(envelope) = children.envelope("content", &from.content.child_id) else {
        return dag_derivable_scene(from).map(|scene| dag_content_snapshot(&scene)).ok_or_else(|| refused("dag.content-missing: the document archive carries no `content` member"));
    };
    let (pack, history) = semio_os_kernel::os_store::serialization::decode_document_pack_bytes(envelope).await.map_err(|error| refused(format!("{error:?}")))?;
    let parsed = semio_os_kernel::os_store::text_format::parse_document_pack::<SemioGraphSnapshot, SemioGraphMutation>(&pack, &history, &semio_os_kernel::os_vcs::io::binary::genesis::ArtifactPackGenesisProducer).await.map_err(refused)?;
    Ok(parsed.into_snapshot())
}

pub struct DagIntoGraph;

impl Serializer<DagSnapshot> for DagIntoGraph {
    const INTO: Dialect = SEMIO_GRAPH_DIALECT;
    const FIDELITY: IoFidelity = IoFidelity::Exact;
    async fn serialize(from: &DagSnapshot, children: &ArchiveChildren, control: &mut IoRunControl<'_, '_>) -> IoResult<IoPayload> {
        control.checkpoint().map_err(IoError::from_value_error)?;
        let graph = content(from, children).await?;
        Ok(IoOutcome::clean(IoPayload::Binary(pack::snapshot::ArtifactPack::encode_pack(&graph))))
    }
}
