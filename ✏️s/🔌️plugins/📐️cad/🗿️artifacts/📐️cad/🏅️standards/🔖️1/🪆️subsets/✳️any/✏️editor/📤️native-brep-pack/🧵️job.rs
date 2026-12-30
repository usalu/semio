//! 🧵️ One selected, exact BRep export with operation-owned output and paid close.

use super::{download::CadBrepDownload, selected_source, selection::CadBrepSelection, staging::CadBrepStaging};
use crate::CadPlayApp;
use semio_framework_job::{close_original_effect_step, InteractiveJobCloseStep, OriginalSourceBinding, OriginalTurnFailure, StepContext};
use semio_framework_value::{RetainedCloneProgress, RetirementDemand, ValueError, retirement::controlled::ControlledRetirement};
use semio_plugin::{app::{ArtifactDownloadOutput, ArtifactOutputChunks}, retained_command::ArtifactCommandInputs, CommandDefinition, EditorApp, Fault};
use std::mem::size_of;

/// 🧺️ Keeps the selected source, staging and terminal output under one original operation.
pub struct CadBrepJob {
    source: Option<OriginalSourceBinding>,
    staging: Option<CadBrepStaging>,
    selection: Option<CadBrepSelection>,
    download: Option<CadBrepDownload>,
    prepared: ControlledRetirement<Option<ArtifactDownloadOutput>>,
    delivered: bool,
    closing: bool,
}

impl Default for CadBrepJob {
    fn default() -> Self { Self { source: None, staging: None, selection: None, download: None, prepared: ControlledRetirement::retain(None), delivered: false, closing: false } }
}

impl CadBrepJob {
    fn validate(&self, cx: &StepContext<'_>) -> Result<(), OriginalTurnFailure> {
        if self.source.is_some_and(|source| !source.matches(cx)) { return Err(Fault::from("cad.export.brep-job-source").into()); }
        Ok(())
    }

    /// 📥️ Accepts the initiating operation's queue, preserving it on denial.
    pub fn receive(&mut self, queue: &mut Option<ArtifactOutputChunks>, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        self.validate(cx)?;
        if self.closing || self.delivered { return Err(ValueError::invariant("the BRep job cannot receive another queue").into()); }
        if cx.is_cancelled() || cx.should_yield() { return Ok(false); }
        if self.staging.is_none() {
            if !cx.charge_retained_item(size_of::<Option<CadBrepStaging>>() + size_of::<Option<OriginalSourceBinding>>(), 0, 0)? { return Ok(false); }
            self.source = Some(OriginalSourceBinding::borrow(cx));
            self.staging = Some(CadBrepStaging::new(cx));
            return Ok(false);
        }
        let staging = self.staging.as_mut().expect("staging checked");
        if self.download.is_some() && !staging.queue_pending() {
            return if queue.is_none() { Ok(true) } else { Err(ValueError::invariant("the BRep output queue was replaced").into()) };
        }
        staging.receive(queue, cx)
    }

    /// 📏️ Quotes the next selected scan, original staging, page or terminal move.
    pub fn demand(&self) -> Result<RetirementDemand, ValueError> {
        if self.selection.is_none() { return Ok(RetirementDemand { copy_bytes: size_of::<Option<CadBrepSelection>>(), depth: 1, ..Default::default() }); }
        let selection = self.selection.as_ref().expect("selection checked");
        if !selection.is_scanned() { return Ok(selection.demand()); }
        if self.prepared.original().is_some_and(Option::is_some) { return Ok(RetirementDemand { copy_bytes: 2 * size_of::<Option<ArtifactDownloadOutput>>() + size_of::<bool>(), depth: 1, ..Default::default() }); }
        let staging = self.staging.as_ref().ok_or_else(|| ValueError::invariant("the BRep staging owner is absent"))?;
        if let Some(download) = self.download.as_ref() {
            if staging.queue_pending() { return Ok(RetirementDemand { copy_bytes: 2 * size_of::<Option<ArtifactOutputChunks>>(), depth: 1, ..Default::default() }); }
            return download.demand();
        }
        staging.demand()
    }

    /// ⏭️ Advances one captured selection, Pack, carrier or output page under the original Source.
    pub fn step(&mut self, input: &ArtifactCommandInputs<'_, EditorApp<CadPlayApp>>, output: &mut Option<ArtifactDownloadOutput>, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        self.validate(cx)?;
        if self.closing || self.delivered || output.is_some() { return Err(ValueError::invariant("the BRep job output is unavailable").into()); }
        if cx.is_cancelled() || cx.should_yield() { return Ok(false); }
        if self.staging.is_none() { return Err(ValueError::invariant("the BRep output queue was not received").into()); }
        if self.selection.is_none() {
            if !cx.charge_retained_item(size_of::<Option<CadBrepSelection>>(), 0, 0)? { return Ok(false); }
            self.selection = Some(CadBrepSelection::new(cx));
            return Ok(false);
        }
        let Self { staging, selection, download, prepared, delivered, .. } = self;
        let slot = prepared.original_mut().ok_or_else(|| ValueError::invariant("the BRep job output is retiring"))?;
        Ok(selected_source::advance(input, selection.as_mut().expect("selection checked"), cx, |child_id, cx| {
            if slot.is_some() {
                let bytes = 2 * size_of::<Option<ArtifactDownloadOutput>>() + size_of::<bool>();
                if !cx.charge_retained_item(bytes, 0, 0)? { return Ok(false); }
                *output = slot.take();
                *delivered = true;
                return Ok(true);
            }
            let stage = staging.as_mut().ok_or_else(|| ValueError::invariant("the BRep staging owner is absent"))?;
            if download.is_none() {
                let children = &input.context.ok_or_else(|| Fault::from("cad.export.brep-selection-context"))?.children;
                stage.advance(input.snapshot, children, child_id, download, cx)?;
                return Ok(false);
            }
            let download = download.as_mut().expect("download checked");
            if stage.queue_pending() { stage.deliver_queue(download, cx)?; return Ok(false); }
            download.advance_into(slot, cx)?;
            Ok(false)
        })?.unwrap_or(false))
    }

    /// 🛑 Begins paid close of every original owner on cancellation or after delivery.
    pub fn begin_close(&mut self) { self.closing = true; if let Some(stage) = self.staging.as_mut() { stage.begin_close(); } }

    /// 📏️ Quotes the next live carrier, staging or terminal-output close action.
    pub fn close_demand(&self, body: usize) -> Result<RetirementDemand, ValueError> {
        if let Some(download) = self.download.as_ref() {
            return if download.terminal_is_empty() { Ok(RetirementDemand { copy_bytes: size_of::<Option<CadBrepDownload>>(), depth: 1, ..Default::default() }) } else { download.close_demand(body) };
        }
        if let Some(stage) = self.staging.as_ref() {
            return if stage.terminal_is_empty() { Ok(RetirementDemand { copy_bytes: size_of::<Option<CadBrepStaging>>(), depth: 1, ..Default::default() }) } else { stage.close_demand(body) };
        }
        if self.prepared.terminal_is_empty() { Ok(RetirementDemand::default()) } else { self.prepared.selected_demand(body) }
    }

    /// ♻️ Returns one owned frontier, preserving intermediate completion as pending.
    pub fn close(&mut self, cx: &mut StepContext<'_>) -> Result<InteractiveJobCloseStep, OriginalTurnFailure> {
        self.validate(cx)?;
        if !self.closing { return Ok(InteractiveJobCloseStep::Blocked); }
        let step = if let Some(download) = self.download.as_mut() {
            if !download.terminal_is_empty() { download.close(cx)? } else {
                let bytes = size_of::<Option<CadBrepDownload>>();
                if !cx.charge_retirement_retained_item(bytes, 0, 0)? { return Ok(InteractiveJobCloseStep::Blocked); }
                self.download = None;
                InteractiveJobCloseStep::Pending { progress: RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, ..Default::default() } }
            }
        } else if let Some(stage) = self.staging.as_mut() {
            if !stage.terminal_is_empty() { stage.close(cx)? } else {
                let bytes = size_of::<Option<CadBrepStaging>>();
                if !cx.charge_retirement_retained_item(bytes, 0, 0)? { return Ok(InteractiveJobCloseStep::Blocked); }
                self.staging = None;
                InteractiveJobCloseStep::Pending { progress: RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, ..Default::default() } }
            }
        } else if !self.prepared.terminal_is_empty() {
            let demand = self.prepared.selected_demand(cx.retained_grant().maximum_copy_bytes)?;
            close_original_effect_step(cx, demand, |effect| self.prepared.step(effect.grant().maximum_copy_bytes, effect))?
        } else { InteractiveJobCloseStep::Complete { progress: Default::default() } };
        Ok(match step { InteractiveJobCloseStep::Complete { progress } if !self.terminal_is_empty() => InteractiveJobCloseStep::Pending { progress }, other => other })
    }

    /// 📭️ Reports that no original output or intermediate backing remains.
    pub fn terminal_is_empty(&self) -> bool { self.download.is_none() && self.staging.is_none() && self.prepared.terminal_is_empty() }
}

impl semio_plugin::retained_command::ArtifactCommandWork<EditorApp<CadPlayApp>> for CadBrepJob {
    fn tool_id(&self) -> &'static str { "exportSelectedBrep" }
    fn receive_original_output_chunks(&mut self, queue: &mut Option<ArtifactOutputChunks>, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> { self.receive(queue, cx) }
    fn work_demands(&self, _: &ArtifactCommandInputs<'_, EditorApp<CadPlayApp>>, _: usize) -> Result<RetirementDemand, ValueError> { self.demand() }
    fn extent(&self, command: &crate::CadCommand, _: &semio_s_artifact_cad_cad_model::snapshot::CadSnapshot, _: &crate::protocol::InteractionState, _: Option<&semio_plugin::app::ArtifactOwnedToolJobContext<EditorApp<CadPlayApp>>>) -> Option<usize> {
        (command.command_id() == "exportSelectedBrep").then_some(1)
    }
    fn step(&mut self, input: &ArtifactCommandInputs<'_, EditorApp<CadPlayApp>>, cx: &mut StepContext<'_>) -> Result<semio_plugin::retained_command::ArtifactCommandWorkStep<EditorApp<CadPlayApp>>, OriginalTurnFailure> {
        let before = cx.fuel_remaining();
        let mut output = None;
        if CadBrepJob::step(self, input, &mut output, cx)? {
            let download = output.ok_or_else(|| ValueError::invariant("the BRep terminal output is absent"))?;
            return Ok(semio_plugin::retained_command::ArtifactCommandWorkStep::CompleteDownload { download, ephemeral: Default::default() });
        }
        let stage = "cad-export-selected-brep";
        let preview = br#"{"en":"Exporting exact BRep","de":"Exakter BRep wird exportiert"}"#;
        Ok(if cx.fuel_remaining() == before { semio_plugin::retained_command::ArtifactCommandWorkStep::Pending { stage, preview } } else { semio_plugin::retained_command::ArtifactCommandWorkStep::Progress { stage, preview } })
    }
    fn begin_close(&mut self) { CadBrepJob::begin_close(self); }
    fn terminal_is_empty(&self) -> bool { CadBrepJob::terminal_is_empty(self) }
    fn terminal_frame_release_bytes(&self) -> Option<usize> { self.terminal_is_empty().then_some(size_of::<Self>()) }
    fn next_close_copy_byte_demand(&self) -> Result<usize, ValueError> { Ok(self.close_demand(0)?.copy_bytes) }
    fn next_close_capacity_byte_demand(&self, body: usize) -> Result<usize, ValueError> { Ok(self.close_demand(body)?.capacity_bytes) }
    fn next_close_release_byte_demand(&self) -> Result<usize, ValueError> { Ok(self.close_demand(0)?.release_bytes) }
    fn next_close_depth_demand(&self) -> Result<usize, ValueError> { Ok(self.close_demand(0)?.depth) }
    fn close_step(&mut self, cx: &mut StepContext<'_>) -> Result<InteractiveJobCloseStep, OriginalTurnFailure> { self.close(cx) }
}
