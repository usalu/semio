//! 📋️ Original, grant-funded Layout Copy and Cut work.
use super::*;
use semio_s_artifact_layout_layout_editor_commands::config::LayoutConfigMutation;
#[path = "📥️interaction-source.rs"]
mod interaction_source;
use interaction_source::InteractionSource;
use crate::{EditorApp, EphemeralEmit, Fault, LayoutPlayApp, NoDraftMutation};
use semio_framework_job::{InteractiveJobCloseStep, InteractiveJobStep, JobOutcomeBorrow, JobOutcomeDescriptor, JobOutcomeKind, JobOutcomeView, OriginalJobReturnClaim, OriginalTurnFailure, StepContext};
use semio_framework_value::{RetainedCloneProgress, RetainedCloneStep, RetainedWorkOutcome, RetainedWorkPoll, RetirementDemand, ValueError, retained_clone::RetainedCloneClose};
use semio_plugin::plugin_app_close_prelude::ArtifactReservedWork;
use semio_plugin_decl_clipboard_staging::{ClipboardEffectStage, ClipboardFaultStage, ClipboardMetadataText};
use semio_s_artifact_layout_layout_clipboard_job::{CutStage, frame_job::FrameSelectionJob};

type App = EditorApp<LayoutPlayApp>;
type Pending = (Result<semio_plugin::Emit<LayoutMutation, LayoutConfigMutation, NoDraftMutation>, Fault>, EphemeralEmit<App>);

#[derive(Default, semio_framework_value::RetireOwned)]
#[value(send_only)]
struct CopyParts {
    text: Option<String>,
    schema: Option<String>,
    source_app: Option<String>,
    label: Option<String>,
    fragment: Option<ClipboardFragment>,
    fault: Option<Fault>,
    pending: Option<Pending>,
    failure: Option<OriginalTurnFailure>,
}

/// 📦️ Keeps Copy/Cut source, effects and mutations together through completion or cancellation.
pub(super) struct CopyJob {
    prep: Option<ClipboardPreparation>,
    input: Option<InteractionSource>,
    input_retirement: RetainedCloneClose,
    input_credit: bool,
    input_ready: bool,
    packet: CopyPacket,
    frame_job: Option<FrameSelectionJob>,
    frame_prefix_offset: usize,
    frame_prefix_credit: bool,
    frame_prefix_done: bool,
    frame_credit: bool,
    frames_done: bool,
    cut: Option<CutStage>,
    schema: Option<ClipboardMetadataText>,
    source_app: Option<ClipboardMetadataText>,
    label: Option<ClipboardMetadataText>,
    effect: ClipboardEffectStage<App>,
    fault: Option<ClipboardFaultStage>,
    parts: Option<CopyParts>,
    retirement: RetainedCloneClose,
    prep_retirement: RetainedCloneClose,
    operation: Option<bool>,
    failure_credit: bool,
    packet_credit: bool,
    packet_done: bool,
    cut_done: bool,
    cut_transferred: bool,
    fragment_built: bool,
    published: bool,
    closing: bool,
}

impl Default for CopyJob {
    fn default() -> Self {
        Self { prep: None, input: Some(Default::default()), input_retirement: Default::default(), input_credit: false, input_ready: false, packet: Default::default(), frame_job: None, frame_prefix_offset: 0, frame_prefix_credit: false, frame_prefix_done: false, frame_credit: false, frames_done: false, cut: None, schema: None, source_app: None, label: None, effect: Default::default(), fault: None, parts: Some(Default::default()), retirement: Default::default(), prep_retirement: Default::default(), operation: None, failure_credit: false, packet_credit: false, packet_done: false, cut_done: false, cut_transferred: false, fragment_built: false, published: false, closing: false }
    }
}

impl CopyJob {
    fn parts(&mut self) -> Result<&mut CopyParts, ValueError> { self.parts.as_mut().ok_or_else(|| ValueError::invariant("Clipboard Copy parts are absent")) }

    fn failure(&mut self, error: OriginalTurnFailure, empty: bool) {
        let (code, message) = if empty { ("clipboard.copy.empty-selection", "Nothing is selected to copy or cut.") } else { ("clipboard.copy.failed", "The selected frames could not be copied or cut.") };
        self.parts.as_mut().expect("Clipboard Copy parts").failure = Some(error);
        self.failure_credit = false;
        self.fault = Some(ClipboardFaultStage::new(semio_framework::FaultOrigin::App, code, message));
    }

    fn frames_step(&mut self, request: &semio_plugin::ArtifactReservedToolJobRequest<App>, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        if self.frames_done { return Ok(true); }
        if self.frame_job.is_none() {
            if let Some(job) = FrameSelectionJob::admit(self.operation == Some(true), cx)? { self.frame_job = Some(job); }
            return Ok(false);
        }
        if !self.frame_prefix_done {
            if !self.frame_prefix_credit {
                if !admit_scan_turn(cx, "clipboard-frame-prefix-credit", 2 * std::mem::size_of::<bool>())? { return Ok(false); }
                self.frame_prefix_credit = true; return Ok(false);
            }
            let state = self.packet.state.as_mut().ok_or_else(|| ValueError::invariant("Clipboard packet state is absent"))?;
            if state.bytes.append(PacketDelimiter::Frames.bytes(), &mut self.frame_prefix_offset, cx)? { self.frame_prefix_done = true; self.frame_prefix_credit = false; }
            return Ok(false);
        }
        if !self.frame_credit {
            let bytes = 2 * std::mem::size_of::<bool>() + std::mem::size_of::<u8>();
            if !admit_scan_turn(cx, "clipboard-frame-completion-credit", bytes)? { return Ok(false); }
            self.frame_credit = true; return Ok(false);
        }
        let selected = self.input.as_ref().ok_or_else(|| ValueError::invariant("Clipboard original interaction is absent"))?.selected()?.ok_or_else(|| ValueError::invariant("Clipboard original selection is absent"))?;
        let prep = self.prep.as_ref().ok_or_else(|| ValueError::invariant("Clipboard preparation is absent"))?;
        let source = prep.source.source.as_ref().ok_or_else(|| ValueError::invariant("Clipboard original snapshot is absent"))?.try_borrow()?;
        let page = window_page_id(request.window_config.as_ref().map(|authority| &authority.snapshot)).map_err(|_| ValueError::invariant("Clipboard original window page is absent"))?;
        let state = self.packet.state.as_mut().ok_or_else(|| ValueError::invariant("Clipboard packet state is absent"))?;
        if self.frame_job.as_mut().expect("Clipboard frame job").step(source, page, selected, &mut state.bytes, cx)? {
            state.traversal.section = 1; state.traversal.prefix = false; self.frames_done = true; self.frame_credit = false;
        }
        Ok(self.frames_done)
    }

    fn step_value<'a>(&'a mut self, request: &mut semio_plugin::ArtifactReservedToolJobRequest<App>, cx: &mut StepContext<'_>) -> Result<Option<JobOutcomeBorrow<'a>>, OriginalTurnFailure> {
        if self.published { return JobOutcomeBorrow::admit_complete(cx, None, None).map_err(Into::into); }
        if cx.is_cancelled() { return JobOutcomeBorrow::admit_cancelled(cx).map_err(Into::into); }
        if cx.should_yield() { return Ok(None); }
        if self.operation.is_none() {
            let cut = match request.tool_id.as_str() { "copy" => false, "cut" => true, _ => return Err(ValueError::invariant("Clipboard Copy job received a foreign tool").into()) };
            let bytes = std::mem::size_of::<Option<ClipboardPreparation>>() + std::mem::size_of::<Option<bool>>();
            if !admit_scan_turn(cx, "clipboard-copy-birth", bytes)? { return Ok(None); }
            self.operation = Some(cut); self.prep = Some(ClipboardPreparation::new(cut)); return Ok(None);
        }
        if !self.failure_credit && self.fault.is_none() {
            let bytes = std::mem::size_of::<Option<OriginalTurnFailure>>() + std::mem::size_of::<Option<ClipboardFaultStage>>() + std::mem::size_of::<bool>();
            if !admit_scan_turn(cx, "clipboard-copy-failure-credit", bytes)? { return Ok(None); }
            self.failure_credit = true; return Ok(None);
        }
        if self.fault.is_some() {
            if self.parts()?.pending.is_some() {
                request.completion.complete_emit_original(&mut self.parts.as_mut().expect("Clipboard Copy parts").pending, &mut self.published, cx)?;
                return Ok(None);
            }
            if self.parts()?.fault.is_none() {
                let fault = self.fault.as_mut().expect("Clipboard Copy fault stage");
                let parts = self.parts.as_mut().expect("Clipboard Copy parts");
                fault.take_step(&mut parts.fault, cx)?; return Ok(None);
            }
            let bytes = std::mem::size_of::<Option<Pending>>() + std::mem::size_of::<Option<Fault>>();
            if !admit_scan_turn(cx, "clipboard-copy-fault-handoff", bytes)? { return Ok(None); }
            let parts = self.parts.as_mut().expect("Clipboard Copy parts");
            parts.pending = Some((Err(parts.fault.take().expect("funded Clipboard fault")), EphemeralEmit::default())); return Ok(None);
        }
        if !self.input_ready {
            if !self.input_credit {
                if !admit_scan_turn(cx, "clipboard-interaction-credit", 2 * std::mem::size_of::<bool>())? { return Ok(None); }
                self.input_credit = true; return Ok(None);
            }
            let prep = self.prep.as_mut().expect("Clipboard Copy preparation");
            match prep.source.capture(request, cx) {
                Ok(false) => return Ok(None),
                Err(error) => { self.failure(error, false); return Ok(None); },
                Ok(true) => {},
            }
            let Some(input) = prep.source.input.as_ref() else { self.failure(ValueError::invariant("Clipboard original input is absent").into(), false); return Ok(None); };
            match self.input.as_mut().expect("Clipboard interaction source").step(input, cx) {
                Ok(true) => { self.input_ready = true; self.input_credit = false; },
                Ok(false) => {},
                Err(error) => self.failure(error, false),
            }
            return Ok(None);
        }
        if !self.prep.as_ref().expect("Clipboard Copy preparation").references.complete {
            let selected = match self.input.as_ref().expect("Clipboard interaction source").selected() {
                Ok(Some(selected)) => selected,
                Ok(None) => { self.failure(ValueError::literal(semio_framework_value::ValueRefusalKind::InvalidValue, "Clipboard selection is empty").into(), true); return Ok(None); },
                Err(error) => { self.failure(error.into(), false); return Ok(None); },
            };
            let result = self.prep.as_mut().expect("Clipboard Copy preparation").step(request, selected, cx);
            match result { Err(PreparationFailure::EmptySelection(error)) => self.failure(error, true), Err(PreparationFailure::Other(error)) => self.failure(error, false), Ok(_) => {} }
            return Ok(None);
        }
        if !self.frames_done {
            match self.frames_step(request, cx) { Ok(_) => {}, Err(error) => self.failure(error, false) }
            return Ok(None);
        }
        if !self.packet_done {
            if !self.packet_credit {
                let bytes = std::mem::size_of::<Option<String>>() + 2 * std::mem::size_of::<bool>();
                if !admit_scan_turn(cx, "clipboard-copy-packet-credit", bytes)? { return Ok(None); }
                self.packet_credit = true; return Ok(None);
            }
            let result = self.prep.as_ref().expect("Clipboard Copy preparation").encode_step(&mut self.packet, cx);
            match result {
                Ok(Some(text)) => { self.parts.as_mut().expect("Clipboard Copy parts").text = Some(text); self.packet_done = true; self.packet_credit = false; },
                Ok(None) => {},
                Err(error) => self.failure(error, false),
            }
            return Ok(None);
        }
        if self.operation == Some(true) && !self.cut_done {
            if self.cut.is_none() {
                if !admit_scan_turn(cx, "clipboard-cut-birth", std::mem::size_of::<Option<CutStage>>() + 2 * std::mem::size_of::<bool>())? { return Ok(None); }
                self.cut = Some(CutStage::default()); return Ok(None);
            }
            let prep = self.prep.as_ref().expect("Clipboard Cut preparation");
            let source = prep.source.source.as_ref().ok_or_else(|| ValueError::invariant("Clipboard Cut source is absent"))?.try_borrow()?;
            let page = prep.selection.page.ok_or_else(|| ValueError::invariant("Clipboard Cut page is absent"))?;
            let result = self.cut.as_mut().expect("Clipboard Cut stage").step(source.get(), page, prep.selection.selected(), cx);
            match result { Ok(true) => self.cut_done = true, Ok(false) => {}, Err(error) => self.failure(error, false) }
            return Ok(None);
        }
        if self.schema.is_none() {
            let count = self.prep.as_ref().expect("Clipboard Copy preparation").selection.selected().len();
            let bytes = 3 * std::mem::size_of::<Option<ClipboardMetadataText>>() + std::mem::size_of::<bool>();
            if !admit_scan_turn(cx, "clipboard-copy-metadata-birth", bytes)? { return Ok(None); }
            self.schema = Some(ClipboardMetadataText::new(SCHEMA));
            self.source_app = Some(ClipboardMetadataText::new(crate::LAYOUT_PLAY_APP_ID));
            self.label = Some(ClipboardMetadataText::new_count(count, " frames / Rahmen"));
            return Ok(None);
        }
        if !self.fragment_built {
            let parts = self.parts.as_mut().expect("Clipboard Copy parts");
            if parts.schema.is_none() { self.schema.as_mut().expect("Clipboard schema").take_step(&mut parts.schema, cx)?; return Ok(None); }
            if parts.source_app.is_none() { self.source_app.as_mut().expect("Clipboard source app").take_step(&mut parts.source_app, cx)?; return Ok(None); }
            if parts.label.is_none() { self.label.as_mut().expect("Clipboard label").take_step(&mut parts.label, cx)?; return Ok(None); }
        }
        if !self.fragment_built {
            let bytes = std::mem::size_of::<Option<ClipboardFragment>>() + 4 * std::mem::size_of::<Option<String>>();
            if !admit_scan_turn(cx, "clipboard-copy-fragment", bytes)? { return Ok(None); }
            let parts = self.parts.as_mut().expect("Clipboard Copy parts");
            parts.fragment = Some(ClipboardFragment { schema: parts.schema.take().expect("funded schema"), media_type: media_type(), dsl_text: parts.text.take().expect("funded text"), pack_bytes: None, source_app: parts.source_app.take().expect("funded source app"), label: parts.label.take().expect("funded label") });
            self.fragment_built = true; return Ok(None);
        }
        if self.parts()?.pending.is_none() {
            let parts = self.parts.as_mut().expect("Clipboard Copy parts");
            self.effect.transfer_step(&mut parts.fragment, &mut parts.pending, cx)?; return Ok(None);
        }
        if self.operation == Some(true) && !self.cut_transferred {
            let parts = self.parts.as_mut().expect("Clipboard Copy parts");
            let Some((Ok(emit), _)) = parts.pending.as_mut() else { return Err(ValueError::invariant("Clipboard Cut pending effect is absent").into()); };
            if self.cut.as_mut().expect("Clipboard Cut stage").transfer(&mut emit.artifact_mutations, cx)? {
                self.cut.as_mut().expect("Clipboard Cut stage").begin_close(); self.cut_transferred = true;
            }
            return Ok(None);
        }
        request.completion.complete_emit_original(&mut self.parts.as_mut().expect("Clipboard Copy parts").pending, &mut self.published, cx)?;
        Ok(None)
    }
}

impl ArtifactReservedWork<App> for CopyJob {
    fn step<'a>(&'a mut self, request: &'a mut semio_plugin::ArtifactReservedToolJobRequest<App>, cx: &mut StepContext<'_>, _: &mut OriginalJobReturnClaim<'_>) -> InteractiveJobStep<'a> {
        InteractiveJobStep::from_callback(self.step_value(request, cx))
    }

    fn borrow_outcome<'a>(&'a self, descriptor: &'a JobOutcomeDescriptor) -> Result<JobOutcomeView<'a>, ValueError> {
        match descriptor.kind() {
            JobOutcomeKind::Yield => descriptor.yielded(),
            JobOutcomeKind::Cancelled => descriptor.cancelled(),
            JobOutcomeKind::Complete => descriptor.complete(None, None),
            _ => Err(ValueError::invariant("Clipboard Copy publishes no separate outcome")),
        }
    }

    fn begin_close(&mut self) {
        self.closing = true;
        if let Some(stage) = &mut self.frame_job { stage.begin_close(); }
        self.packet.begin_close();
        if let Some(stage) = &mut self.cut { stage.begin_close(); }
        if let Some(stage) = &mut self.schema { stage.begin_close(); }
        if let Some(stage) = &mut self.source_app { stage.begin_close(); }
        if let Some(stage) = &mut self.label { stage.begin_close(); }
        self.effect.begin_close();
        if let Some(stage) = &mut self.fault { stage.begin_close(); }
    }

    fn close_demands(&self, body: usize) -> Result<RetirementDemand, ValueError> {
        if let Some(stage) = self.frame_job.as_ref().filter(|stage| !stage.terminal_is_empty()) { return stage.close_demand(body); }
        if !self.packet.terminal_is_empty() { return self.packet.close_demand(body); }
        if let Some(stage) = self.cut.as_ref().filter(|stage| !stage.terminal_is_empty()) { return stage.close_demand(body); }
        if let Some(stage) = self.schema.as_ref().filter(|stage| !stage.terminal_is_empty()) { return stage.close_demand(body); }
        if let Some(stage) = self.source_app.as_ref().filter(|stage| !stage.terminal_is_empty()) { return stage.close_demand(body); }
        if let Some(stage) = self.label.as_ref().filter(|stage| !stage.terminal_is_empty()) { return stage.close_demand(body); }
        if !self.effect.terminal_is_empty() { return self.effect.close_demand(body); }
        if let Some(stage) = self.fault.as_ref().filter(|stage| !stage.terminal_is_empty()) { return stage.close_demand(body); }
        if let Some(input) = self.input.as_ref().filter(|input| !input.staging_terminal()) { return input.close_staging_demand(); }
        if let Some(prep) = self.prep.as_ref().filter(|prep| !prep.source.sealing.terminal_is_empty()) { return prep.source.sealing.close_demand(); }
        if self.parts.is_some() || !self.retirement.is_empty() { return self.retirement.next_owner_demands::<CopyParts>(self.parts.is_some(), &None, body); }
        if self.input.is_some() || !self.input_retirement.is_empty() { return self.input_retirement.next_owner_demands::<InteractionSource>(self.input.is_some(), &None, body); }
        self.prep_retirement.next_owner_demands::<ClipboardPreparation>(self.prep.is_some(), &None, body)
    }

    fn close_step(&mut self, cx: &mut StepContext<'_>) -> Result<InteractiveJobCloseStep, OriginalTurnFailure> {
        if !self.closing { return Ok(InteractiveJobCloseStep::Blocked); }
        let before = cx.retained_progress();
        if let Some(stage) = self.frame_job.as_mut().filter(|stage| !stage.terminal_is_empty()) {
            stage.close(cx)?;
        } else if !self.packet.terminal_is_empty() {
            self.packet.close_step(cx)?;
        } else if let Some(stage) = self.cut.as_mut().filter(|stage| !stage.terminal_is_empty()) {
            let prep = self.prep.as_ref().ok_or_else(|| ValueError::invariant("Clipboard Cut close lost its source"))?;
            let source = prep.source.source.as_ref().ok_or_else(|| ValueError::invariant("Clipboard Cut close lost its snapshot"))?.try_borrow()?;
            stage.close_step(source.get(), prep.selection.page.ok_or_else(|| ValueError::invariant("Clipboard Cut close lost its page"))?, prep.selection.selected(), cx)?;
        } else if let Some(stage) = self.schema.as_mut().filter(|stage| !stage.terminal_is_empty()) {
            stage.close_step(cx)?;
        } else if let Some(stage) = self.source_app.as_mut().filter(|stage| !stage.terminal_is_empty()) {
            stage.close_step(cx)?;
        } else if let Some(stage) = self.label.as_mut().filter(|stage| !stage.terminal_is_empty()) {
            stage.close_step(cx)?;
        } else if !self.effect.terminal_is_empty() {
            self.effect.close_step(cx)?;
        } else if let Some(stage) = self.fault.as_mut().filter(|stage| !stage.terminal_is_empty()) {
            stage.close_step(cx)?;
        } else if let Some(input) = self.input.as_mut().filter(|input| !input.staging_terminal()) {
            input.close_staging(cx)?;
        } else if let Some(prep) = self.prep.as_mut().filter(|prep| !prep.source.sealing.terminal_is_empty()) {
            let demand = prep.source.sealing.close_demand()?;
            semio_framework_job::close_original_effect_step(cx, demand, |effect| {
                let turn = prep.source.sealing.close_step(&mut prep.source.unsealed, &mut prep.source.source, effect);
                RetainedWorkPoll::Complete(RetainedWorkOutcome { result: turn.result.map_err(Into::into), work: turn.work })
            })?;
        } else if self.parts.is_some() || !self.retirement.is_empty() {
            let body = cx.retained_grant().maximum_copy_bytes;
            let demand = self.retirement.next_owner_demands::<CopyParts>(self.parts.is_some(), &None, body)?;
            semio_framework_job::close_original_effect_step(cx, demand, |effect| {
                if self.retirement.is_empty() {
                    let turn = self.retirement.begin_granted(&mut self.parts, effect);
                    RetainedWorkPoll::Complete(RetainedWorkOutcome { work: turn.work, result: turn.result.map(|step| step.unwrap_or(RetainedCloneStep::Complete(Default::default()))).map_err(Into::into) })
                } else { self.retirement.step_granted(body, effect) }
            })?;
        } else if self.input.is_some() || !self.input_retirement.is_empty() {
            let body = cx.retained_grant().maximum_copy_bytes;
            let demand = self.input_retirement.next_owner_demands::<InteractionSource>(self.input.is_some(), &None, body)?;
            semio_framework_job::close_original_effect_step(cx, demand, |effect| {
                if self.input_retirement.is_empty() {
                    let turn = self.input_retirement.begin_granted(&mut self.input, effect);
                    RetainedWorkPoll::Complete(RetainedWorkOutcome { work: turn.work, result: turn.result.map(|step| step.unwrap_or(RetainedCloneStep::Complete(Default::default()))).map_err(Into::into) })
                } else { self.input_retirement.step_granted(body, effect) }
            })?;
        } else {
            let body = cx.retained_grant().maximum_copy_bytes;
            let demand = self.prep_retirement.next_owner_demands::<ClipboardPreparation>(self.prep.is_some(), &None, body)?;
            semio_framework_job::close_original_effect_step(cx, demand, |effect| {
                if self.prep_retirement.is_empty() {
                    let turn = self.prep_retirement.begin_granted(&mut self.prep, effect);
                    RetainedWorkPoll::Complete(RetainedWorkOutcome { work: turn.work, result: turn.result.map(|step| step.unwrap_or(RetainedCloneStep::Complete(Default::default()))).map_err(Into::into) })
                } else { self.prep_retirement.step_granted(body, effect) }
            })?;
        }
        let after = cx.retained_progress();
        let progress = RetainedCloneProgress { copied_items: after.copied_items - before.copied_items, copied_bytes: after.copied_bytes - before.copied_bytes, retained_capacity_bytes: after.retained_capacity_bytes - before.retained_capacity_bytes, released_bytes: after.released_bytes - before.released_bytes };
        Ok(if self.terminal_is_empty() { InteractiveJobCloseStep::Complete { progress } } else { InteractiveJobCloseStep::Pending { progress } })
    }

    fn terminal_is_empty(&self) -> bool {
        self.closing && self.frame_job.as_ref().is_none_or(FrameSelectionJob::terminal_is_empty) && self.packet.terminal_is_empty() && self.cut.as_ref().is_none_or(CutStage::terminal_is_empty)
            && self.schema.as_ref().is_none_or(ClipboardMetadataText::terminal_is_empty)
            && self.source_app.as_ref().is_none_or(ClipboardMetadataText::terminal_is_empty)
            && self.label.as_ref().is_none_or(ClipboardMetadataText::terminal_is_empty)
            && self.effect.terminal_is_empty() && self.fault.as_ref().is_none_or(ClipboardFaultStage::terminal_is_empty)
            && self.parts.is_none() && self.retirement.is_empty() && self.input.is_none() && self.input_retirement.is_empty() && self.prep.is_none() && self.prep_retirement.is_empty()
    }
}
