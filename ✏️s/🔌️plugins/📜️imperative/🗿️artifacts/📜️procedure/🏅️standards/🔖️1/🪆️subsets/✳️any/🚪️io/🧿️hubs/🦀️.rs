//! 🧿️ What the semio hub edges share: reading the composed `flow` and `text` children, naming an imported program and
//! the program's JSON carrier.

use crate::{procedure_flow_child_handle, procedure_snapshot_naming, Path, ProcedureSnapshot, Value};
use semio_framework_value::{ValueError, ValueRefusalKind};
use semio_os_kernel::io::io_mechanism::{ArchiveChildren, ComposedMember, ComposedSnapshot, IoEntry};
use semio_framework::io_schema::IoError;
use semio_s_artifact_imperative_procedure_snapshot::{flow_content_snapshot_from_path, text_content_snapshot_from_seed};
use semio_s_artifact_stdio_semio_flow::schema::snapshot::STDIO_SEMIOFLOW_DOCUMENT_SCHEMA;
use semio_s_artifact_stdio_semio_text_model::schema::snapshot::STDIO_SEMIOTEXT_DOCUMENT_SCHEMA;
use std::collections::BTreeMap;

/// 🧾️ The whole program as one record: the text hub's run content.
#[derive(semio_framework_value_derive::ToValue, semio_framework_value_derive::FromValue)]
pub struct ProcedureProgram {
    pub path: Path,
    pub seed: BTreeMap<String, Value>,
}

/// 🚫️ An `InvalidValue` io refusal.
pub(crate) fn refused(message: impl std::fmt::Display) -> IoError {
    IoError::from_value_error(ValueError::new(ValueRefusalKind::InvalidValue, format!("procedure hub: {message}")))
}

/// ⚠️ A warning for one kind of information a conversion dropped.
pub(crate) fn warning(code: &'static str, message: &str) -> semio_framework_diagnostic::Diagnostic {
    let diagnostic = semio_framework_diagnostic::Diagnostic::error(code, semio_framework_diagnostic::TextSpan::at(1, 1), message);
    semio_framework_diagnostic::Diagnostic { severity: semio_framework_diagnostic::Severity::Warning, ..diagnostic }
}

/// 🪆️ The content of the child at `slot`: replayed from its archived member, or derived for a child that names a
/// bundled or empty program.
pub(crate) async fn member<S, M>(snapshot: &ProcedureSnapshot, children: &ArchiveChildren, slot: &str, child_id: &str) -> Result<S, IoError>
where
    S: pack::snapshot::ArtifactPack + Clone + 'static,
    M: protocol::OpText + protocol::OpBinary + protocol::Mutation<S> + protocol::ColdMutation<S> + 'static,
{
    let Some(envelope) = children.envelope(slot, child_id) else {
        let pack = semio_s_artifact_imperative_procedure_schema::genesis_procedure_child_pack(snapshot, slot, child_id).ok_or_else(|| refused(format!("the document archive carries no `{slot}` member")))?;
        return S::decode_pack(&pack).map_err(refused);
    };
    let (pack, history) = semio_os_kernel::os_store::serialization::decode_document_pack_bytes(envelope).await.map_err(|error| refused(format!("{error:?}")))?;
    let parsed = store::os_store::text_format::parse_document_pack::<S, M>(&pack, &history, &semio_os_kernel::os_vcs::io::binary::genesis::ArtifactPackGenesisProducer).await.map_err(refused)?;
    Ok(parsed.into_snapshot())
}

/// 🏗️ The composed import of a program and its seed: the parent naming both children plus their content.
pub(crate) fn composed(program: &ProcedureProgram, control: &mut semio_os_kernel::io::io_mechanism::IoRunControl<'_, '_>) -> Result<ComposedSnapshot<ProcedureSnapshot>, IoError> {
    control.checkpoint().map_err(IoError::from_value_error)?;
    let parent = procedure_snapshot_naming(&program.path, &program.seed);
    debug_assert_eq!(parent.flow.child_id, procedure_flow_child_handle(&program.path).child_id);
    let members = vec![
        ComposedMember { slot: "flow".into(), child_id: parent.flow.child_id.clone(), reference: parent.flow.target.clone(), schema: STDIO_SEMIOFLOW_DOCUMENT_SCHEMA.into(), pack: pack::snapshot::ArtifactPack::encode_pack(&flow_content_snapshot_from_path(&program.path)) },
        ComposedMember { slot: "text".into(), child_id: parent.text.child_id.clone(), reference: parent.text.target.clone(), schema: STDIO_SEMIOTEXT_DOCUMENT_SCHEMA.into(), pack: pack::snapshot::ArtifactPack::encode_pack(&text_content_snapshot_from_seed(&program.seed)) },
    ];
    let parent_id = store::content_id("imperative-procedure", &pack::snapshot::ArtifactPack::encode_pack(&parent));
    Ok(ComposedSnapshot { parent_id, parent, members })
}

/// 🛤️ The typed edges between a procedure and the semio `text` and `flow` hubs.
pub fn hub_io_entries() -> &'static [IoEntry] {
    use crate::standards::v1::subsets::any::io::export::serializers::artifacts::semio::v1 as export;
    use crate::standards::v1::subsets::any::io::import::deserializers::artifacts::semio::v1 as import;
    use semio_os_kernel::io::io_mechanism::{deserializer_entry_composed, serializer_entry};
    static ENTRIES: std::sync::OnceLock<Vec<IoEntry>> = std::sync::OnceLock::new();
    ENTRIES.get_or_init(|| {
        vec![
            serializer_entry::<ProcedureSnapshot, export::text::ProcedureIntoText>(crate::PROCEDURE_DIALECT),
            deserializer_entry_composed::<ProcedureSnapshot, import::text::TextIntoProcedure>(),
            serializer_entry::<ProcedureSnapshot, export::flow::ProcedureIntoFlow>(crate::PROCEDURE_DIALECT),
            deserializer_entry_composed::<ProcedureSnapshot, import::flow::FlowIntoProcedure>(),
        ]
    })
}
