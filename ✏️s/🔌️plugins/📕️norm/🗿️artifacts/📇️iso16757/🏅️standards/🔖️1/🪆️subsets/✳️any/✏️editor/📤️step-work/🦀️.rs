//! 📤️ The retained ISO STEP export joins paid geometry, pages and original download custody.
use crate::{Iso16757Command, Iso16757PlayApp, step_output::{DownloadOutputHandoff, DownloadOutputStep, DownloadPublication}, step_session::StepGeometrySession};
use semio_framework_job::{InteractiveJobCloseStep, OriginalTurnFailure, StepContext};
use semio_framework_value::{RetainedCloneProgress, RetirementDemand, ValueError, ValueRefusalKind, retirement::controlled::ControlledRetirement};
use semio_plugin::{ArtifactToolCompletion, EditorApp, app::ArtifactOutputChunks, retained_command::{ArtifactCommandInputs, ArtifactCommandWork, ArtifactCommandWorkStep}};
use std::mem::size_of;

type App = EditorApp<Iso16757PlayApp>;
pub(crate) const TOOL_ID: &str = "exportStepGeometry";
const MAXIMUM_BYTES: usize = 64 * 1024;
const MAXIMUM_RELEASE_BYTES: usize = 1 << 19;
const PREVIEW: &[u8] = "{\"en\":\"Preparing STEP geometry\",\"de\":\"STEP-Geometrie wird vorbereitet\"}".as_bytes();

#[derive(semio_framework_value::RetireOwned)]
struct Queue { chunks: Option<ArtifactOutputChunks> }

/// 🧺 Advances topology and download publication on the same original command source.
pub(crate) struct GeometryStepWork {
    session: StepGeometrySession,
    session_ready: bool,
    queue: ControlledRetirement<Queue>,
    handoff: Option<DownloadOutputHandoff>,
    pages_ready: bool,
    publisher: DownloadPublication,
    closing: bool,
}

impl GeometryStepWork {
    pub(crate) fn new() -> Self {
        Self {
            session: StepGeometrySession::default(), session_ready: false,
            queue: ControlledRetirement::new(Queue { chunks: None }).unwrap_or_else(|_| unreachable!()),
            handoff: None, pages_ready: false, publisher: DownloadPublication::default(), closing: false,
        }
    }

    fn prepare_output_queue(&mut self, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        let queue = self.queue.original_mut().ok_or_else(|| ValueError::invariant("STEP original output has already retired"))?;
        ArtifactOutputChunks::original_birth_admit(MAXIMUM_BYTES, &mut queue.chunks, cx)
    }

    fn close_demands(&self, body: usize) -> Result<RetirementDemand, ValueError> {
        if !self.publisher.terminal_is_empty() || self.handoff.as_ref().is_some_and(|handoff| !handoff.terminal_is_empty()) {
            return self.publisher.close_demands(self.handoff.as_ref(), body);
        }
        if !self.session.terminal_is_empty() { return self.session.close_demands(body); }
        if !self.queue.terminal_is_empty() { return self.queue.next_demand(body); }
        Ok(RetirementDemand::default())
    }

    fn advance_close(&mut self, cx: &mut StepContext<'_>) -> Result<(), OriginalTurnFailure> {
        if !self.publisher.terminal_is_empty() || self.handoff.as_ref().is_some_and(|handoff| !handoff.terminal_is_empty()) {
            self.publisher.advance_close(self.handoff.as_mut(), cx)?;
        } else if !self.session.terminal_is_empty() {
            self.session.close_step(cx)?;
        } else if !self.queue.terminal_is_empty() {
            let demand = self.queue.next_demand(cx.retained_grant().maximum_copy_bytes)?;
            semio_framework_job::close_original_effect_step(cx, demand, |effect| self.queue.step(effect.grant().maximum_copy_bytes, effect))?;
        }
        Ok(())
    }
}

impl ArtifactCommandWork<App> for GeometryStepWork {
    fn tool_id(&self) -> &'static str { TOOL_ID }

    fn extent(&self, command: &Iso16757Command, _: &semio_s_artifact_norm_iso16757_model::Iso16757Snapshot, _: &protocol::InteractionState, _: Option<&semio_plugin::app::ArtifactOwnedToolJobContext<App>>) -> Option<usize> {
        matches!(command, Iso16757Command::ExportStepGeometry(_)).then_some(1)
    }

    fn work_demands(&self, _: &ArtifactCommandInputs<'_, App>, body: usize) -> Result<RetirementDemand, ValueError> {
        if !self.session_ready { return self.session.work_demands(body); }
        let Some(handoff) = &self.handoff else {
            let text = self.session.text().ok_or_else(|| ValueError::invariant("STEP writer finished without text"))?;
            let queue = self.queue.original().ok_or_else(|| ValueError::invariant("STEP original output has already retired"))?;
            return match &queue.chunks {
                Some(chunks) => Ok(DownloadOutputHandoff::admission_demand(text, chunks)?.unwrap_or_default()),
                None => ArtifactOutputChunks::original_birth_demands(MAXIMUM_BYTES),
            };
        };
        if !self.queue.terminal_is_empty() { return self.queue.next_demand(body); }
        if !self.pages_ready { return handoff.next_demand(); }
        self.publisher.next_demand(handoff, body)
    }

    fn step(&mut self, _: &ArtifactCommandInputs<'_, App>, _: &mut StepContext<'_>) -> Result<ArtifactCommandWorkStep<App>, OriginalTurnFailure> {
        Err(ValueError::invariant("STEP export requires original claimed completion").into())
    }

    fn uses_claimed_completion(&self) -> bool { true }

    fn step_with_completion(&mut self, input: &ArtifactCommandInputs<'_, App>, completion: &ArtifactToolCompletion<App>, cx: &mut StepContext<'_>) -> Result<ArtifactCommandWorkStep<App>, OriginalTurnFailure> {
        if cx.is_cancelled() { return Err(ValueError::literal(ValueRefusalKind::Canceled, "STEP export cancelled").into()); }
        if self.session_ready { crate::commands::export_step_geometry::validate_input_authority(input, cx)?; }
        let before = cx.fuel_remaining();
        let limit = MAXIMUM_RELEASE_BYTES.min(cx.original_source_total_grant().maximum_release_bytes);
        let stage = if !self.session_ready {
            self.session_ready = self.session.step(input, limit, cx)?;
            "step-geometry"
        } else if self.handoff.is_none() {
            let queue = self.queue.original_mut().ok_or_else(|| ValueError::invariant("STEP output queue is closed"))?;
            if queue.chunks.is_none() {
                self.prepare_output_queue(cx)?;
            } else {
                DownloadOutputHandoff::admit_named(self.session.text_slot(), &mut queue.chunks, &mut self.handoff, "geometry.step", "application/step", MAXIMUM_BYTES, limit, cx)?;
            }
            "step-pages"
        } else if !self.queue.terminal_is_empty() {
            let demand = self.queue.next_demand(cx.retained_grant().maximum_copy_bytes)?;
            semio_framework_job::close_original_effect_step(cx, demand, |effect| self.queue.step(effect.grant().maximum_copy_bytes, effect))?;
            "step-pages"
        } else if !self.pages_ready {
            self.pages_ready = self.handoff.as_mut().unwrap().step(cx)? == DownloadOutputStep::Ready;
            "step-pages"
        } else {
            if self.publisher.advance(self.handoff.as_mut().unwrap(), completion, cx)? {
                return Ok(ArtifactCommandWorkStep::Progress { stage: "step-publication", preview: PREVIEW });
            }
            "step-publication"
        };
        Ok(if cx.fuel_remaining() == before { ArtifactCommandWorkStep::Pending { stage, preview: PREVIEW } }
            else { ArtifactCommandWorkStep::Progress { stage, preview: PREVIEW } })
    }

    fn begin_close(&mut self) {
        self.closing = true;
        self.session.begin_close();
        if let Some(handoff) = &mut self.handoff { handoff.begin_close(); }
    }

    fn terminal_is_empty(&self) -> bool {
        self.closing && self.session.terminal_is_empty() && self.queue.terminal_is_empty()
            && self.handoff.as_ref().is_none_or(DownloadOutputHandoff::terminal_is_empty)
            && self.publisher.terminal_is_empty()
    }

    fn terminal_frame_release_bytes(&self) -> Option<usize> { self.terminal_is_empty().then_some(size_of::<Self>()) }
    fn next_close_copy_byte_demand(&self) -> Result<usize, ValueError> { Ok(self.close_demands(0)?.copy_bytes) }
    fn next_close_capacity_byte_demand(&self, body: usize) -> Result<usize, ValueError> { Ok(self.close_demands(body)?.capacity_bytes) }
    fn next_close_release_byte_demand(&self) -> Result<usize, ValueError> { Ok(self.close_demands(0)?.release_bytes) }
    fn next_close_depth_demand(&self) -> Result<usize, ValueError> { Ok(self.close_demands(0)?.depth) }

    fn close_step(&mut self, cx: &mut StepContext<'_>) -> Result<InteractiveJobCloseStep, OriginalTurnFailure> {
        if !self.closing { return Ok(InteractiveJobCloseStep::Blocked); }
        let before = cx.retained_progress();
        let reserved_before = cx.reserved_return_progress();
        let fuel = cx.fuel_remaining();
        cx.with_original_retirement(|cx| self.advance_close(cx))?;
        let progress = cx.fresh_retained_progress_since(before, reserved_before)?;
        Ok(if self.terminal_is_empty() { InteractiveJobCloseStep::Complete { progress } }
            else if progress == RetainedCloneProgress::default() && cx.fuel_remaining() == fuel { InteractiveJobCloseStep::Blocked }
            else { InteractiveJobCloseStep::Pending { progress } })
    }
}

const PUBLICATION: [semio_plugin::ArtifactToolPublicationContract; 1] = [
    semio_plugin::ArtifactToolPublicationContract { tool_id: TOOL_ID, lanes: &[semio_plugin::ArtifactToolPublicationLane::HostOnly] },
];

/// 🏭 Owns the geometry STEP tool and its original claimed download contract.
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
        semio_s_plugin_norm_app_surface::NORM_RETAINED_RAW_BYTES, 64, 1, MAXIMUM_BYTES, 7_500,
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
