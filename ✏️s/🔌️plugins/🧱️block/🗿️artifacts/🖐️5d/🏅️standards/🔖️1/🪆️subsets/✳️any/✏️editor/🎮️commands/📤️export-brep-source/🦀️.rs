//! 📤️ Exports the exact original BRep under the 5D representation selection and host download authority.

use crate::*;
use semio_framework_value_derive::{FromValue, ToValue};
use semio_s_plugin_block_exchange::brep_source_export::{BrepExport, Target, export};

pub(super) const COMMAND: &str = "exportBrepSource";
pub(super) const TRANSPORT: &str = "retained-byte-range-v1";
pub(super) const RAW_BYTES: usize = 4_096;

#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "exportBrepSource")]
#[value(rename_all = "camelCase")]
pub struct ExportBrepSource {
    #[value(default)]
    pub retained_byte_range_transport: Option<String>,
}

fn target(selection: &[String]) -> Target<'_> {
    let mut representations = selection.iter().filter_map(|id| id.strip_prefix("representation:"));
    match (representations.next(), representations.next()) {
        (Some(id), None) => Target::Exact(id),
        (Some(_), Some(_)) => Target::Choose,
        (None, _) => Target::Unique,
    }
}

/// 📣️ Delivers an inline original or a refusal for direct callers without a mounted download lane.
pub(super) fn inline(snapshot: &Block5dSnapshot, selected: &[String], locale: &str) -> Result<Emit<Block5dMutation, Block5dConfigMutation>, Fault> {
    Ok(match export(&snapshot.representations, target(selected), locale)? {
        Publication::Inline(effects) => Emit { effects, ..Default::default() },
        Publication::Refused(message) => Emit::effect(semio_framework::kernel::Effect::Notify { message }),
        Publication::Segmented(_) => Emit::effect(semio_framework::kernel::Effect::Notify {
            message: match semio_s_plugin_block_exchange::language(locale) {
                Some(semio_s_plugin_block_exchange::Language::En) => "Downloading this file needs the editor window.",
                Some(semio_s_plugin_block_exchange::Language::De) => "Zum Herunterladen dieser Datei ist das Editorfenster nötig.",
                None => "block5d.brep.download-requires-window",
            }.into(),
        }),
    })
}

/// 📤️ Exports the only original where a direct command cannot see the editor's selection.
pub fn handle(
    _: &ExportBrepSource, doc: &ArtifactView<'_, Block5dSnapshot>, _: &ConfigView<'_, Block5dConfig>,
) -> Result<Emit<Block5dMutation, Block5dConfigMutation>, Fault> {
    inline(doc.snapshot, &[], "")
}

#[derive(Default)]
pub(super) struct ExportWork {
    engine: BrepExport,
    complete: bool,
}

impl ArtifactCommandWork<EditorApp<Block5dPlayApp>> for ExportWork {
    fn tool_id(&self) -> &'static str { COMMAND }

    fn extent(&self, command: &Block5dCommand, _: &Block5dSnapshot, _: &protocol::InteractionState, _: Option<&semio_plugin::app::ArtifactOwnedToolJobContext<EditorApp<Block5dPlayApp>>>) -> Option<usize> {
        (command.command_id() == COMMAND).then_some(1)
    }

    fn step(&mut self, input: &ArtifactCommandInputs<'_, EditorApp<Block5dPlayApp>>, cx: &mut semio_framework_job::StepContext<'_>) -> Result<ArtifactCommandWorkStep<EditorApp<Block5dPlayApp>>, semio_framework_job::OriginalTurnFailure> {
        let Block5dCommand::ExportBrepSource(command) = input.command else { return Err(Fault::from("block5d-brep-export-route-mismatch").into()); };
        if self.complete { return Err(Fault::from("block5d-brep-export-repeated").into()); }
        let pending = ArtifactCommandWorkStep::Pending { stage: "brep-export", preview: b"" };
        if cx.should_yield() || cx.is_cancelled() || cx.fuel_remaining() == 0 { return Ok(pending); }
        if !cx.charge_retained_item(size_of::<BrepExport>(), 0, 0)? || !cx.charge_work_unit() { return Ok(pending); }
        let selection = input.interaction.selection.get(BLOCK5D_INTERACTION_GRIP).map_or(&[][..], |domain| domain.ids.as_slice());
        let target = target(selection);
        let locale = input.context.and_then(|context| context.view_state.as_deref()).map_or("", |view| view.locale.as_str());
        let rows = &input.snapshot.representations;
        let publication = match command.retained_byte_range_transport.as_deref() {
            None => self.engine.step(rows, target, locale)?,
            Some(TRANSPORT) => self.engine.step_mounted(rows, target, locale, input.operation.operation_id, input.operation.generation, input.operation.canonical_base_revision, input.operation.app_instance_id, cx)?,
            Some(_) => return Err(Fault::from("invalid-range-transport").into()),
        };
        let Some(publication) = publication else { return Ok(pending); };
        self.complete = true;
        Ok(match publication {
            Publication::Inline(effects) => ArtifactCommandWorkStep::Complete(Emit { effects, ..Default::default() }),
            Publication::Segmented(download) => ArtifactCommandWorkStep::CompleteDownload { download, ephemeral: Default::default() },
            Publication::Refused(message) => ArtifactCommandWorkStep::Complete(Emit::effect(semio_framework::kernel::Effect::Notify { message })),
        })
    }

    fn work_demands(&self, input: &ArtifactCommandInputs<'_, EditorApp<Block5dPlayApp>>, body: usize) -> Result<semio_framework_value::RetirementDemand, semio_framework_value::ValueError> {
        let mounted = matches!(input.command, Block5dCommand::ExportBrepSource(command) if command.retained_byte_range_transport.as_deref() == Some(TRANSPORT));
        self.engine.work_demand(&input.snapshot.representations, input.operation.canonical_base_revision, mounted, body)
    }

    fn terminal_is_empty(&self) -> bool { self.engine.terminal_is_empty() }

    fn terminal_frame_release_bytes(&self) -> Option<usize> {
        self.engine.terminal_is_empty().then_some(size_of::<Self>())
    }

    fn close_step(&mut self, cx: &mut semio_framework_job::StepContext<'_>) -> Result<semio_framework_job::InteractiveJobCloseStep, semio_framework_job::OriginalTurnFailure> {
        if self.engine.terminal_is_empty() || self.engine.close(cx)? {
            Ok(semio_framework_job::InteractiveJobCloseStep::Complete { progress: Default::default() })
        } else {
            Ok(semio_framework_job::InteractiveJobCloseStep::Pending { progress: Default::default() })
        }
    }

    fn next_close_copy_byte_demand(&self) -> Result<usize, semio_framework_value::ValueError> { Ok(self.engine.close_demand(0)?.copy_bytes) }
    fn next_close_capacity_byte_demand(&self, body: usize) -> Result<usize, semio_framework_value::ValueError> { Ok(self.engine.close_demand(body)?.capacity_bytes) }
    fn next_close_release_byte_demand(&self) -> Result<usize, semio_framework_value::ValueError> { Ok(self.engine.close_demand(0)?.release_bytes) }
    fn next_close_depth_demand(&self) -> Result<usize, semio_framework_value::ValueError> { Ok(self.engine.close_demand(0)?.depth) }
}

pub(super) fn contract() -> ToolExecutionContract {
    ToolExecutionContract::resumable(RAW_BYTES, 4_096, 64 * 1024, semio_s_plugin_block_exchange::EXPORT_BYTES, 7_500, 1, 1)
}

pub(super) struct ExportFactory { keys: Vec<ToolFactoryKey> }

impl ExportFactory {
    pub(super) fn new(controller: &str) -> Self { Self { keys: vec![ToolFactoryKey::new(controller, COMMAND)] } }
}

impl semio_framework::ToolJobFactory for ExportFactory {
    type Payload = ArtifactRetainedCommandPayload<EditorApp<Block5dPlayApp>>;
    type Job = ArtifactRetainedCommandJob<EditorApp<Block5dPlayApp>>;

    fn keys(&self) -> &[ToolFactoryKey] { &self.keys }
    fn payload_schema_id(&self) -> &str { BLOCK5D_RETAINED_PAYLOAD_SCHEMA }
    fn classification(&self) -> InteractiveJobClassification { InteractiveJobClassification::Migrated }
    fn execution_contract(&self) -> ToolExecutionContract { contract() }

    semio_plugin::retained_command::retained_command_factory_admission!(maximum_raw_bytes: RAW_BYTES, checkpoint_resume: false);
}

impl ArtifactOwnedToolJobFactory for ExportFactory {
    type Owner = EditorApp<Block5dPlayApp>;
    const TOOL_IDS: &'static [&'static str] = &[COMMAND];
    const DOCUMENT_SCHEMA: &'static str = BLOCK_5D_SCHEMA;
    const PUBLICATION_CONTRACTS: &'static [ArtifactToolPublicationContract] =
        &[ArtifactToolPublicationContract { tool_id: COMMAND, lanes: &[ArtifactToolPublicationLane::HostOnly] }];
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
