//! 📤️ The retained ISO STEP export: paid geometry first, then its text through the job's own output queue.
use crate::{Iso16757Command, Iso16757PlayApp, download_pages::DownloadPages, export_faults::step_refusal, step_session::StepGeometrySession};
use semio_framework_job::{InteractiveJobCloseStep, OriginalTurnFailure, StepContext};
use semio_framework_value::{RetainedCloneProgress, RetirementDemand, ValueError, ValueRefusalKind};
use semio_plugin::{EditorApp, app::ArtifactOutputChunks, retained_command::{ArtifactCommandInputs, ArtifactCommandWork, ArtifactCommandWorkStep}};
use std::mem::size_of;

type App = EditorApp<Iso16757PlayApp>;
pub(crate) const TOOL_ID: &str = "exportStepGeometry";
pub(crate) const NAME: &str = "geometry.step";
pub(crate) const MIME: &str = "application/step";
pub(crate) const MAXIMUM_BYTES: usize = 64 * 1024;
const MAXIMUM_RELEASE_BYTES: usize = 1 << 19;
/// ⏱️ Paid operations of one turn; one admission of the session alone takes two.
const WORK_UNITS: u64 = 64;
const PREVIEW: &[u8] = "{\"en\":\"Preparing STEP geometry\",\"de\":\"STEP-Geometrie wird vorbereitet\"}".as_bytes();

/// 🧺 Advances topology and download pages on the same original command source.
pub(crate) struct GeometryStepWork {
    session: StepGeometrySession,
    session_ready: bool,
    pages: DownloadPages,
    closing: bool,
}

impl GeometryStepWork {
    pub(crate) fn new() -> Self {
        Self { session: StepGeometrySession::default(), session_ready: false, pages: DownloadPages::new(NAME, MIME), closing: false }
    }

    fn advance(&mut self, input: &ArtifactCommandInputs<'_, App>, cx: &mut StepContext<'_>) -> Result<(), OriginalTurnFailure> {
        if self.session_ready { return self.pages.write_text(self.session.text().ok_or_else(unwritten)?.as_bytes(), cx); }
        let limit = MAXIMUM_RELEASE_BYTES.min(cx.original_source_total_grant().maximum_release_bytes);
        self.session_ready = self.session.step(input, limit, cx)?;
        Ok(())
    }

    fn turn(&mut self, input: &ArtifactCommandInputs<'_, App>, cx: &mut StepContext<'_>) -> Result<ArtifactCommandWorkStep<App>, OriginalTurnFailure> {
        if cx.is_cancelled() { return Err(ValueError::literal(ValueRefusalKind::Canceled, "STEP export cancelled").into()); }
        crate::static_box::authority(input, cx)?;
        let (before, ready) = (cx.fuel_remaining(), self.session_ready);
        let stage = if ready { "step-pages" } else { "step-geometry" };
        cx.set_stage(stage);
        if self.pages.is_sealed() {
            if let Some(download) = self.pages.publish(cx)? { return Ok(ArtifactCommandWorkStep::CompleteDownload { download, ephemeral: Default::default() }); }
        } else {
            for _ in 0..WORK_UNITS {
                let fuel = cx.fuel_remaining();
                self.advance(input, cx)?;
                if self.pages.is_sealed() || self.session_ready != ready || cx.fuel_remaining() == fuel || cx.should_yield() { break; }
            }
        }
        Ok(if cx.fuel_remaining() == before { ArtifactCommandWorkStep::Pending { stage, preview: PREVIEW } } else { ArtifactCommandWorkStep::Progress { stage, preview: PREVIEW } })
    }

    fn close_demands(&self, body: usize) -> Result<RetirementDemand, ValueError> {
        if self.session.terminal_is_empty() { self.pages.close_demand(body) } else { self.session.close_demands(body) }
    }
}

fn unwritten() -> ValueError { ValueError::invariant("STEP writer finished without text") }

impl ArtifactCommandWork<App> for GeometryStepWork {
    fn tool_id(&self) -> &'static str { TOOL_ID }

    fn extent(&self, command: &Iso16757Command, _: &semio_s_artifact_norm_iso16757_model::Iso16757Snapshot, _: &protocol::InteractionState, _: Option<&semio_plugin::app::ArtifactOwnedToolJobContext<App>>) -> Option<usize> {
        (!self.pages.is_complete() && matches!(command, Iso16757Command::ExportStepGeometry(_))).then_some(1)
    }

    fn receive_original_output_chunks(&mut self, original: &mut Option<ArtifactOutputChunks>, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        self.pages.receive(original, cx)
    }

    fn work_demands(&self, _: &ArtifactCommandInputs<'_, App>, body: usize) -> Result<RetirementDemand, ValueError> {
        if !self.session_ready { return self.session.work_demands(body); }
        self.pages.text_demand(self.session.text().ok_or_else(unwritten)?.as_bytes())
    }

    fn step(&mut self, input: &ArtifactCommandInputs<'_, App>, cx: &mut StepContext<'_>) -> Result<ArtifactCommandWorkStep<App>, OriginalTurnFailure> {
        self.turn(input, cx).map_err(step_refusal)
    }

    fn begin_close(&mut self) { self.closing = true; self.session.begin_close(); }
    fn terminal_is_empty(&self) -> bool { self.closing && self.session.terminal_is_empty() && self.pages.terminal_is_empty() }
    fn terminal_frame_release_bytes(&self) -> Option<usize> { self.terminal_is_empty().then_some(size_of::<Self>()) }
    fn next_close_copy_byte_demand(&self) -> Result<usize, ValueError> { Ok(self.close_demands(0)?.copy_bytes) }
    fn next_close_capacity_byte_demand(&self, body: usize) -> Result<usize, ValueError> { Ok(self.close_demands(body)?.capacity_bytes) }
    fn next_close_release_byte_demand(&self) -> Result<usize, ValueError> { Ok(self.close_demands(0)?.release_bytes) }
    fn next_close_depth_demand(&self) -> Result<usize, ValueError> { Ok(self.close_demands(0)?.depth) }

    fn close_step(&mut self, cx: &mut StepContext<'_>) -> Result<InteractiveJobCloseStep, OriginalTurnFailure> {
        if !self.closing { return Ok(InteractiveJobCloseStep::Blocked); }
        if self.session.terminal_is_empty() { return self.pages.close_step(cx); }
        let (before, reserved, fuel) = (cx.retained_progress(), cx.reserved_return_progress(), cx.fuel_remaining());
        cx.with_original_retirement(|cx| self.session.close_step(cx))?;
        let progress = cx.fresh_retained_progress_since(before, reserved)?;
        Ok(if progress == RetainedCloneProgress::default() && cx.fuel_remaining() == fuel { InteractiveJobCloseStep::Blocked } else { InteractiveJobCloseStep::Pending { progress } })
    }
}

const PUBLICATION: [semio_plugin::ArtifactToolPublicationContract; 1] = [
    semio_plugin::ArtifactToolPublicationContract { tool_id: TOOL_ID, lanes: &[semio_plugin::ArtifactToolPublicationLane::HostOnly] },
];

/// 🏭 Owns the geometry STEP tool and its host-only download contract.
pub(crate) struct StepGeometryExportFactory { keys: Vec<semio_framework::ToolFactoryKey> }

impl StepGeometryExportFactory {
    pub(crate) fn new(controller: &str) -> Self {
        Self { keys: vec![semio_framework::ToolFactoryKey::new(controller, TOOL_ID)] }
    }

    pub(crate) fn admit(
        request: &mut Option<semio_plugin::ArtifactOwnedToolJobRequest<App>>,
        output: &mut Option<semio_plugin::ErasedToolJob>,
        cx: &mut StepContext<'_>,
    ) -> Result<bool, OriginalTurnFailure> {
        let request_owner = request.as_ref().ok_or_else(|| ValueError::invariant("STEP tool request is missing"))?;
        if !matches!(&*request_owner.command, Iso16757Command::ExportStepGeometry(_)) {
            return Err(ValueError::invariant("ISO STEP geometry export tool mismatch").into());
        }
        let demand = RetirementDemand { release_bytes: size_of::<GeometryStepWork>(), depth: 1, ..Default::default() };
        semio_plugin::retained_command::producer::admit_retained_tool_producer_measured_scoped(
            request, output, cx, Iso16757Command::command_id,
            semio_s_plugin_norm_app_surface::NORM_RETAINED_RAW_BYTES, 1, false, demand,
            |_, scope| {
                scope.admit_owner(demand)?;
                Ok((GeometryStepWork::new(), RetainedCloneProgress::default()))
            },
        )
    }
}

pub(crate) fn contract() -> semio_framework::ToolExecutionContract {
    semio_framework::ToolExecutionContract::bounded_first_step(
        semio_s_plugin_norm_app_surface::NORM_RETAINED_RAW_BYTES, 64, WORK_UNITS, MAXIMUM_BYTES, 7_500,
    )
}

impl semio_framework::ToolJobFactory for StepGeometryExportFactory {
    type Payload = semio_plugin::retained_command::ArtifactRetainedCommandPayload<App>;
    type Job = semio_plugin::retained_command::ArtifactRetainedCommandJob<App>;
    fn keys(&self) -> &[semio_framework::ToolFactoryKey] { &self.keys }
    fn payload_schema_id(&self) -> &str { semio_s_plugin_norm_app_surface::NORM_RETAINED_PAYLOAD_SCHEMA }
    fn classification(&self) -> semio_plugin::InteractiveJobClassification { semio_plugin::InteractiveJobClassification::Migrated }
    fn execution_contract(&self) -> semio_framework::ToolExecutionContract { contract() }
    semio_plugin::retained_command::retained_command_factory_admission!(maximum_raw_bytes: semio_s_plugin_norm_app_surface::NORM_RETAINED_RAW_BYTES, checkpoint_resume: false);
}

impl semio_plugin::ArtifactOwnedToolJobFactory for StepGeometryExportFactory {
    type Owner = App;
    const TOOL_IDS: &'static [&'static str] = &[TOOL_ID];
    const DOCUMENT_SCHEMA: &'static str = crate::DOCUMENT_SCHEMA;
    const PUBLICATION_CONTRACTS: &'static [semio_plugin::ArtifactToolPublicationContract] = &PUBLICATION;
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
