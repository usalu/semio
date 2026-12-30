//! 🗂️ Issues a revision-bound 5D original BRep picker.
use crate::*;

#[derive(Default)]
pub(crate) struct Block5dBrepPickerWork;
impl ArtifactCommandWork<EditorApp<Block5dPlayApp>> for Block5dBrepPickerWork {
    fn tool_id(&self) -> &'static str { "openImportBrep" }
    fn extent(&self, command: &Block5dCommand, _: &Block5dSnapshot, _: &protocol::InteractionState, _: Option<&semio_plugin::app::ArtifactOwnedToolJobContext<EditorApp<Block5dPlayApp>>>) -> Option<usize> { (command.command_id() == self.tool_id()).then_some(1) }
    fn reports_progress(&self) -> bool { false }
    fn terminal_frame_release_bytes(&self) -> Option<usize> { Some(std::mem::size_of::<Self>()) }
    fn step(&mut self, input: &ArtifactCommandInputs<'_, EditorApp<Block5dPlayApp>>, cx: &mut semio_framework_job::StepContext<'_>) -> Result<ArtifactCommandWorkStep<EditorApp<Block5dPlayApp>>, semio_framework_job::OriginalTurnFailure> {
        if input.command.command_id() != self.tool_id() { return Err(Fault::from("block5d-brep-picker-route-mismatch").into()); }
        semio_s_plugin_block_exchange::issue_brep_picker(input, semio_plugin::RequestId(1313), semio_s_plugin_block_hubs::brep::INLINE_CARRIER_MAX_BYTES, cx)
    }
}

pub(crate) fn contract() -> ToolExecutionContract {
    ToolExecutionContract::resumable(4096, 1, semio_plugin::original_media::RawMediaIntent::ISSUE_WORK + 5, 4096, 7_500, 1, 1)
}
pub(crate) struct Block5dBrepPickerJobFactory { keys: Vec<ToolFactoryKey> }
impl Block5dBrepPickerJobFactory { pub(crate) fn new(controller_id: &str) -> Self { Self { keys: vec![ToolFactoryKey::new(controller_id, "openImportBrep")] } } }
impl semio_framework::ToolJobFactory for Block5dBrepPickerJobFactory {
    type Payload = ArtifactRetainedCommandPayload<EditorApp<Block5dPlayApp>>;
    type Job = ArtifactRetainedCommandJob<EditorApp<Block5dPlayApp>>;
    fn keys(&self) -> &[ToolFactoryKey] { &self.keys }
    fn payload_schema_id(&self) -> &str { BLOCK5D_RETAINED_PAYLOAD_SCHEMA }
    fn classification(&self) -> InteractiveJobClassification { InteractiveJobClassification::Migrated }
    fn execution_contract(&self) -> ToolExecutionContract { contract() }
    semio_plugin::retained_command::retained_command_factory_admission!(maximum_raw_bytes: 4096, checkpoint_resume: false);
}
impl ArtifactOwnedToolJobFactory for Block5dBrepPickerJobFactory {
    type Owner = EditorApp<Block5dPlayApp>;
    const TOOL_IDS: &'static [&'static str] = &["openImportBrep"];
    const DOCUMENT_SCHEMA: &'static str = BLOCK_5D_SCHEMA;
    const PUBLICATION_CONTRACTS: &'static [ArtifactToolPublicationContract] = &[ArtifactToolPublicationContract { tool_id: "openImportBrep", lanes: &[ArtifactToolPublicationLane::HostOnly] }];
}
