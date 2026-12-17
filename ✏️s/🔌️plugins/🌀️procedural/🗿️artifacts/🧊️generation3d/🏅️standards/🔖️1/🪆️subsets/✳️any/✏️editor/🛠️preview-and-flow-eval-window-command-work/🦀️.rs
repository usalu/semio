//! 🛠️ Preview and flow eval window command work: the preview command work step, the flow eval window work and the provisional snapshot and gumball preview helpers. See [`super`].

use super::*;

//#region 🔖️Generation3dPlayApp
//#region 🧵️RetainedCommands
impl ArtifactCommandWork<EditorApp<Generation3dPlayApp>> for Generation3dPreviewCommandWork {
    fn tool_id(&self) -> &'static str {
        self.tool_id
    }

    fn extent(
        &self,
        command: &Generation3dCommand,
        snapshot: &Generation3dSnapshot,
        _interaction: &protocol::InteractionState,
        _context: Option<&semio_plugin::app::ArtifactOwnedToolJobContext<EditorApp<Generation3dPlayApp>>>,
    ) -> Option<usize> {
        if matches!(command, Generation3dCommand::SetActiveExample(_)) {
            return GENERATION3D_RETAINED_CAPACITY.rows_for_items(1);
        }
        if !matches!(command, Generation3dCommand::AddGeneration(_) | Generation3dCommand::RemoveGeneration(_) | Generation3dCommand::RenameGeneration(_) | Generation3dCommand::UpdateGenerationValues(_) | Generation3dCommand::SelectGeneration(_)) {
            return None;
        }
        GENERATION3D_RETAINED_CAPACITY.rows_for_items(snapshot.host_snapshot.widgets.len().checked_add(2)?)
    }

    fn work_demands(&self, _input: &ArtifactCommandInputs<'_, EditorApp<Generation3dPlayApp>>, _maximum_copy_bytes: usize) -> Result<semio_framework_value::RetirementDemand, semio_framework_value::ValueError> {
        command_work_step_demands::<EditorApp<Generation3dPlayApp>>()
    }

    fn terminal_frame_release_bytes(&self) -> Option<usize> {
        Some(size_of::<Self>())
    }

    fn step(&mut self, input: &ArtifactCommandInputs<'_, EditorApp<Generation3dPlayApp>>, _cx: &mut semio_framework_job::StepContext<'_>) -> Result<ArtifactCommandWorkStep<EditorApp<Generation3dPlayApp>>, semio_framework_job::OriginalTurnFailure> {
        let original: Result<_, Fault> = (|| {
        if self.closing || self.complete {
            return Err(Fault::from("generation3d-preview-work-is-terminal"));
        }
        if !self.started {
            self.started = true;
            let unserved = flow_eval_tick::unserved_kinds(&input.snapshot.host_snapshot);
            if let Generation3dCommand::SetActiveExample(payload) = input.command {
                let doc = ArtifactView::with_operation(input.snapshot, input.history, input.operation.clone());
                let cfg = ConfigView { snapshot: input.config, window: None };
                let mut emit = set_active_example::emit(payload, &doc, &cfg)?;
                if !emit.artifact_mutations.is_empty() {
                    self.owe_attached_previews(input.context.and_then(|context| context.view_state.as_deref()), &unserved, &mut emit, input.operation.retained)?;
                }
                self.emit = Some(emit);
                return self.complete();
            }
            let result = generation_command_result_for(input.command, input.snapshot, input.config).ok_or_else(|| Fault::from("generation3d-preview-command-unowned"))?;
            let mut emit = result.emit;
            self.owe_attached_previews(input.context.and_then(|context| context.view_state.as_deref()), &unserved, &mut emit, input.operation.retained)?;
            self.emit = Some(emit);
            return self.complete();
        }
        Err(Fault::from("generation3d-preview-work-is-terminal"))
    
        })();
        original.map_err(semio_framework_job::OriginalTurnFailure::from)
    }

    fn begin_close(&mut self) {
        self.closing = true;
    }

    fn close_step(&mut self,cx:&mut semio_framework_job::StepContext<'_>)->Result<semio_framework_job::InteractiveJobCloseStep,semio_framework_job::OriginalTurnFailure>{
        if cx.should_yield(){return Ok(semio_framework_job::InteractiveJobCloseStep::Pending{progress:Default::default()})}
        if !self.closing{return Ok(semio_framework_job::InteractiveJobCloseStep::Blocked)}
        if self.terminal_is_empty(){return Ok(semio_framework_job::InteractiveJobCloseStep::Complete{progress:Default::default()})}
        let demand=self.close_demands(cx.retained_grant().maximum_copy_bytes)?;
        let body=cx.retained_grant().maximum_copy_bytes;let step=semio_framework_job::close_original_effect_step(cx,demand,|effect|{let grant=effect.grant();let result=(
            ||->Result<semio_framework_job::InteractiveJobCloseStep,semio_framework_value::ValueError>{
        use semio_framework_job::InteractiveJobCloseStep;
        use semio_framework_value::retained_clone::{RetainedCloneProgress, RetainedCloneStep};
        let refused = |error: semio_framework_value::ValueError| Err(error);
        let idle = RetainedCloneProgress::default();
        let one = RetainedCloneProgress { copied_items: 1, ..idle };
        if !self.closing {
            return Ok(InteractiveJobCloseStep::Blocked);
        }
        if grant.maximum_items == 0 || grant.maximum_depth == 0 {
            return Ok(InteractiveJobCloseStep::Pending { progress: idle });
        }
        if let Some(emit) = self.emit.take() {
            return match semio_framework_value::retirement::controlled::ControlledRetirement::new(emit) {
                Ok(owner) => {
                    self.emit_retirement = Some(owner);
                    Ok(InteractiveJobCloseStep::Pending { progress: one })
                }
                Err((error, emit)) => {
                    self.emit = Some(emit);
                    refused(error)
                }
            };
        }
        if let Some(retirement) = self.emit_retirement.as_mut() {
            let step = match retirement.step(body, effect) { semio_framework_value::RetainedWorkPoll::Pending{..} => Ok(RetainedCloneStep::Progress(Default::default())), semio_framework_value::RetainedWorkPoll::Complete(turn) => turn.result.map_err(|failure| failure.into_value_error()) };
            if retirement.terminal_is_empty() {
                self.emit_retirement = None;
            }
            return match step {
                Ok(RetainedCloneStep::Progress(progress) | RetainedCloneStep::Complete(progress)) => Ok(InteractiveJobCloseStep::Pending { progress }),
                Err(error) => refused(error),
            };
        }
        Ok(InteractiveJobCloseStep::Complete { progress: idle })
    })().map(|step|semio_framework_value::RetainedCloneStep::Progress(step.progress()));semio_framework_value::RetirementPollExit::settle(effect,result.map_err(semio_framework_value::RetirementPollExit::from))})?;
        Ok(if self.terminal_is_empty(){semio_framework_job::InteractiveJobCloseStep::Complete{progress:step.progress()}}else{step})
    }


    fn next_close_copy_byte_demand(&self) -> Result<usize, semio_framework_value::ValueError> {
        Ok(self.close_demands(0)?.copy_bytes)
    }

    fn next_close_capacity_byte_demand(&self, maximum_copy_bytes: usize) -> Result<usize, semio_framework_value::ValueError> {
        Ok(self.close_demands(maximum_copy_bytes)?.capacity_bytes)
    }

    fn next_close_release_byte_demand(&self) -> Result<usize, semio_framework_value::ValueError> {
        Ok(self.close_demands(0)?.release_bytes)
    }

    fn next_close_depth_demand(&self) -> Result<usize, semio_framework_value::ValueError> {
        Ok(self.close_demands(0)?.depth)
    }

    fn terminal_is_empty(&self) -> bool {
        self.closing && self.emit.is_none() && self.emit_retirement.is_none()
    }
}

/// ⏱️ The ONE publication layer of the preview chain: every route that may move the addressed
/// window's retained evaluation runs here and nowhere else — the dispatched `flowEvalTick` hop and
/// both window-addressed extension folds, `flowEvalResolve` and `flowTessellateResolve`.
///
/// 🔁️ The folds joined it because they now CONTINUE the chain: the last answer of a wave runs the
/// next wave inline (`flow_eval_tick::continue_inline`) rather than paying a
/// `flowEvalResolve` → `flowEvalTick` pair per dependency level. A continuation that advanced the
/// chain on a route with no window transient would publish no intermediate geometry and no advanced
/// status pill — and intermediate publication is exactly what a user cancels out of — so the fold
/// moved to the publisher rather than the publication moving to the fold
/// (`📓️flow-tick-coalescing-2026-09-14.md` §7 item 4).
pub(super) struct Generation3dFlowEvalWindowWork {
    pub(super) tool_id: &'static str,
    pub(super) instance_owner: semio_plugin::ArtifactInstanceOperationOwnerHandle,
    pub(super) tessellate: preview_eval::PreviewTessellateReceive,
    pub(super) evaluation:preview_eval::PreviewEvalReceive,
    tick: preview_eval::MountedPreviewTick,
    proof_captured: bool,
    proof_token: Option<semio_s_artifact_procedural_retained_source::export_input::ExportHopToken>,
    pub(super) complete: bool,
    pub(super) closing: bool,
}

impl Generation3dFlowEvalWindowWork {
    pub fn new(tool_id: &'static str, instance_owner: semio_plugin::ArtifactInstanceOperationOwnerHandle) -> Self { Self { tool_id, instance_owner, tessellate: preview_eval::PreviewTessellateReceive::new(),evaluation:preview_eval::PreviewEvalReceive::new(), tick: Default::default(), proof_captured: false, proof_token: None, complete: false, closing: false } }

    fn close_demands(&self, copy: usize) -> Result<semio_framework_value::RetirementDemand, semio_framework_value::ValueError> {
        if self.proof_token.is_some() { return Ok(semio_framework_value::RetirementDemand { copy_bytes: std::mem::size_of::<semio_s_artifact_procedural_retained_source::export_input::ExportEvaluationProof>() + std::mem::size_of::<Option<semio_s_artifact_procedural_retained_source::export_input::ExportHopToken>>(), depth: 1, ..Default::default() }); }
        if !self.tick.terminal_is_empty() {
            return self.tick.close_demands(copy);
        }
        if !self.tessellate.terminal_is_empty() {
            return self.tessellate.close_demands(copy);
        }
        self.evaluation.close_demands(copy)
    }
}

/// 🪟️ The preview window one chain route addresses, or `None` for a route that addresses none.
pub(super) fn generation3d_flow_eval_window_address(command: &Generation3dCommand) -> Option<(&str, &str)> {
    match command {
        Generation3dCommand::FlowEvalTick(payload) => Some((payload.window_id.as_str(), payload.window_kind_id.as_str())),
        Generation3dCommand::FlowEvalResolve(payload) => Some((payload.window_id.as_str(), payload.window_kind_id.as_str())),
        Generation3dCommand::FlowTessellateResolve(payload) => Some((payload.window_id.as_str(), payload.window_kind_id.as_str())),
        _ => None,
    }
}

impl ArtifactCommandWork<EditorApp<Generation3dPlayApp>> for Generation3dFlowEvalWindowWork {
    fn tool_id(&self) -> &'static str { self.tool_id }

    /// 🪟️ The route's window is the one its PAYLOAD names, never the one the shell happened to be
    /// focused on when it redispatched the self-armed effect — and an extension answer names it for
    /// the same reason a tick does, because `reactor::extension_response_args` echoes the request's
    /// own window fields back onto the response action. `retained_window_transient_target` captured
    /// that exact window's transient authority (validating it against the trusted ViewModel roster
    /// first), so the two only have to agree here — the same shape `▶️run-query/🧵️job` checks for
    /// its `results_window_id` (ticket 26/09/09/PROCEDURAL-3D-END-TO-END).
    fn extent(
        &self,
        command: &Generation3dCommand,
        _snapshot: &Generation3dSnapshot,
        _interaction: &protocol::InteractionState,
        context: Option<&semio_plugin::app::ArtifactOwnedToolJobContext<EditorApp<Generation3dPlayApp>>>,
    ) -> Option<usize> {
        let (window_id, window_kind_id) = generation3d_flow_eval_window_address(command)?;
        let context = context?;
        let window = context.window_transient.as_ref()?;
        (!window_id.is_empty()
            && window.window_id() == window_id
            && window_kind_id == window.window_kind_id()
            && generation3d_preview_kind(window.window_kind_id()).is_some()
            && (window.get::<edit_preview::transient::Generation3dPreviewWindowTransientOwner>().is_some()
                || window.get::<generate_preview::transient::Generation3dGeneratePreviewWindowTransientOwner>().is_some()))
        .then(|| GENERATION3D_RETAINED_CAPACITY.rows_for_items(1))
        .flatten()
    }

    fn receive_original_command(&mut self,command:&mut Generation3dCommand,cx:&mut semio_framework_job::StepContext<'_>)->Result<bool,semio_framework_job::OriginalTurnFailure>{
        if let Generation3dCommand::FlowTessellateResolve(payload)=command{self.tessellate.configure_scope([Some(flow_eval_tick::preview_body_key(&payload.window_kind_id)),Some(semio_s_artifact_procedural_3d_mode_edit::windows::flow::GENERATION_3D_PLAY_BODY_MAIN)],[Some(semio_s_artifact_procedural_3d_editor_panels::artifact::GENERATION_3D_PLAY_BODY_ARTIFACT),Some(semio_plugin::FRAMEWORK_TOOL_RUN_BODY_KEY)]);return self.tessellate.receive(payload,cx)}if let Generation3dCommand::FlowEvalResolve(payload)=command{self.evaluation.configure_scope([Some(flow_eval_tick::preview_body_key(&payload.window_kind_id)),Some(semio_s_artifact_procedural_3d_mode_edit::windows::flow::GENERATION_3D_PLAY_BODY_MAIN)],[Some(semio_s_artifact_procedural_3d_editor_panels::artifact::GENERATION_3D_PLAY_BODY_ARTIFACT),Some(semio_plugin::FRAMEWORK_TOOL_RUN_BODY_KEY)]);return self.evaluation.receive(payload,cx)}Ok(true)
    }

    fn work_demands(&self,input:&ArtifactCommandInputs<'_,EditorApp<Generation3dPlayApp>>,maximum_copy_bytes:usize)->Result<semio_framework_value::RetirementDemand,semio_framework_value::ValueError>{
        if !self.proof_captured && matches!(input.command, Generation3dCommand::FlowEvalTick(payload) if payload.window_kind_id == edit_preview::GENERATION_3D_PLAY_WINDOW_PREVIEW) {
            return Ok(semio_framework_value::RetirementDemand { copy_bytes: std::mem::size_of::<semio_s_artifact_procedural_retained_source::export_input::ExportEvaluationProof>() + std::mem::size_of::<Option<semio_s_artifact_procedural_retained_source::export_input::ExportHopToken>>() + std::mem::size_of::<bool>(), depth: 1, ..Default::default() });
        }
        if let Generation3dCommand::FlowTessellateResolve(payload)=input.command{return self.instance_owner.inspect_original::<Generation3dInstanceOperationOwner,_>(|owner|owner.eval_session.as_ref().map_or_else(||Err(semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::Canceled,"original preview session is closing")),|session|self.tessellate.demands(payload,session,maximum_copy_bytes)))?.unwrap_or(Ok(Default::default()))}
        if let Generation3dCommand::FlowEvalResolve(payload)=input.command{return self.instance_owner.inspect_original::<Generation3dInstanceOperationOwner,_>(|owner|owner.eval_session.as_ref().map_or_else(||Err(semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::Canceled,"original preview session is closing")),|session|self.evaluation.demands(payload,session,maximum_copy_bytes)))?.unwrap_or(Ok(Default::default()))}
        self.instance_owner.inspect_original::<Generation3dInstanceOperationOwner, _>(|owner| {
            let Some(session) = owner.eval_session.as_ref() else { return Ok(Default::default()) };
            self.tick.demands(session, maximum_copy_bytes)
        })?.unwrap_or(Ok(Default::default()))
    }

    fn terminal_frame_release_bytes(&self) -> Option<usize> {
        Some(size_of::<Self>())
    }

    fn step(&mut self, input: &ArtifactCommandInputs<'_, EditorApp<Generation3dPlayApp>>, cx: &mut semio_framework_job::StepContext<'_>) -> Result<ArtifactCommandWorkStep<EditorApp<Generation3dPlayApp>>, semio_framework_job::OriginalTurnFailure> {
        if let Generation3dCommand::FlowTessellateResolve(payload)=input.command{
            if self.complete||self.closing{return Err(semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::Canceled,"original preview command work is terminal").into())}
            if self.tessellate.is_folded(){if let Some(ui_scope)=self.tessellate.publish_scope(cx)?{self.complete=true;return Ok(ArtifactCommandWorkStep::Complete(Emit{ui_scope,..Default::default()}))}}else{self.instance_owner.with_mut::<Generation3dInstanceOperationOwner,_>(|owner|owner.with_session_waking(|session|self.tessellate.step(payload,session,cx)))??;}
            return Ok(ArtifactCommandWorkStep::Progress{stage:"previewReceive",preview:br#"{"en":"Receiving preview geometry","de":"Vorschaugeometrie wird empfangen"}"#})
        }
        if let Generation3dCommand::FlowEvalResolve(payload)=input.command{
            if self.complete||self.closing{return Err(semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::Canceled,"original preview command work is terminal").into())}
            if self.evaluation.is_folded(){if let Some(ui_scope)=self.evaluation.publish_scope(cx)?{self.complete=true;return Ok(ArtifactCommandWorkStep::Complete(Emit{ui_scope,..Default::default()}))}}else{self.instance_owner.with_mut::<Generation3dInstanceOperationOwner,_>(|owner|owner.with_session_waking(|session|self.evaluation.step(payload,session,cx)))??;}
            return Ok(ArtifactCommandWorkStep::Progress{stage:"previewReceive",preview:br#"{"en":"Receiving evaluation output","de":"Auswertungsergebnis wird empfangen"}"#})
        }
        if !self.proof_captured && matches!(input.command, Generation3dCommand::FlowEvalTick(payload) if payload.window_kind_id == edit_preview::GENERATION_3D_PLAY_WINDOW_PREVIEW) {
            use preview_eval::PreviewEvalRunOwner as _;
            use semio_s_artifact_procedural_retained_source::export_input::{ExportEvaluationProof, ExportHopToken};
            let grant = cx.retained_grant();
            let copy = size_of::<ExportEvaluationProof>() + size_of::<Option<ExportHopToken>>() + size_of::<bool>();
            if cx.is_cancelled() || cx.should_yield() || grant.maximum_items == 0 || grant.maximum_copy_bytes < copy || grant.maximum_depth == 0 { return Ok(ArtifactCommandWorkStep::Pending { stage: "flowEvalProof", preview: b"" }); }
            let operation = input.operation;
            let current = input.snapshot_read.source.is_some_and(|source| source.matches(cx))
                && input.snapshot_read.original.and_then(|read| read.try_borrow().ok()).is_some_and(|read| read.as_ref().is_some_and(|read| std::ptr::eq(read.get(), input.snapshot) && read.commit_authority_matches(operation.generation, operation.canonical_base_revision)));
            let context = input.context;
            cx.consume_fuel(1);
            cx.consume_retained(semio_framework_value::RetainedCloneProgress { copied_items: 1, copied_bytes: copy, ..Default::default() })?;
            let captured = self.instance_owner.with_mut::<Generation3dInstanceOperationOwner, _>(|owner| {
                let identity = owner.preview_eval_parts().and_then(|(_, link)| link.active_identity());
                owner.export_proof.invalidate();
                if current {
                    if let (Some(context), Some(identity)) = (context, identity) {
                        if context.canonical_base_revision == identity.base_revision && operation.canonical_base_revision == identity.base_revision {
                            let token = ExportHopToken { store: operation.generation, revision: identity.base_revision, run: (identity.id.run, identity.generation), hop: operation.operation_id };
                            owner.export_proof.begin(token.store, token.revision, token.run, token.hop, !context.provisional().is_empty() || !owner.gumball.is_empty());
                            return Ok(Some(token));
                        }
                    }
                }
                Ok(None)
            });
            match captured {
                Ok(token) => { self.proof_token = token; self.proof_captured = true; },
                Err(fault) if fault.code.0 == "interactive-job.instance-owner-busy" => {},
                Err(fault) => return Err(fault.into()),
            }
            return Ok(ArtifactCommandWorkStep::Pending { stage: "flowEvalProof", preview: b"" });
        }
        let pending = || ArtifactCommandWorkStep::Pending{stage:"previewEvaluate",preview:br#"{"en":"Evaluating preview","de":"Vorschau wird ausgewertet"}"#};
        if cx.is_cancelled() || cx.should_yield() { return Ok(pending()); }
        if self.complete || self.closing { return Err(Fault::from("generation3d-flow-eval-window-work-terminal").into()); }
        let turn_started_us = semio_framework_job::default_now_us();
        let (payload_window_id, payload_window_kind_id) = generation3d_flow_eval_window_address(input.command).ok_or_else(|| Fault::from("generation3d-flow-eval-window-command-mismatch"))?;
        let context = input.context.ok_or_else(|| Fault::from("generation3d-flow-eval-window-context-required"))?;
        let window = context.window_transient.as_ref().ok_or_else(|| Fault::from("generation3d-flow-eval-window-transient-required"))?;
        if window.window_id() != payload_window_id || payload_window_kind_id != window.window_kind_id() || generation3d_preview_kind(window.window_kind_id()).is_none() {
            return Err(Fault::from("generation3d-flow-eval-window-owner-mismatch").into());
        }
        let generate = window.window_kind_id() == generate_preview::GENERATION_3D_PLAY_WINDOW_GENERATE_PREVIEW;
        let generation_id = generate.then_some(input.config.selected_generation_id.as_deref()).flatten();
        let retained = window
            .get::<edit_preview::transient::Generation3dPreviewWindowTransientOwner>()
            .or_else(|| window.get::<generate_preview::transient::Generation3dGeneratePreviewWindowTransientOwner>())
            .ok_or_else(|| Fault::from("generation3d-flow-eval-window-owner-required"))?;
        let retained_eval = retained.evaluation_for(generation_id);
        let cfg = ConfigView { snapshot: input.config, window: context.window_config.as_ref() };
        let grant = cx.retained_grant();
        let funded = cx.with_original_effect(grant, |_, effect| {
            if let Some(progress) = self.tick.advance_publication(effect) {
                return Ok(progress.map(|progress| (None, progress)));
            }
            self.instance_owner.with_mut::<Generation3dInstanceOperationOwner, _>(|owner| {
                let overlay = generation3d_provisional_snapshot(input.snapshot, context.provisional(), &owner.gumball);
                let evaluated = {
                    let doc = ArtifactView::with_operation(overlay.as_ref().unwrap_or(input.snapshot), input.history, input.operation.clone());
                    owner.with_session_waking_when(|session| flow_eval_tick::evaluate(window.window_id(), window.window_kind_id(), &doc, &cfg, session, retained_eval, turn_started_us, effect, Some(&mut self.tick)), |step| !matches!(step, Ok((None, _))))
                };
                if let Some(overlay) = overlay {
                    overlay.retire_cold();
                }
                use preview_eval::PreviewEvalRunOwner as _;
                if let (Ok(Ok((Some((emit, _)), _))), Some((_, link))) = (&evaluated, owner.preview_eval_parts()) {
                    link.note_evaluation_invocations(&emit.extension_invocations);
                }
                evaluated
            })
        })?;
        let Some((evaluated, performed)) = funded else { return Ok(pending()); };
        cx.consume_work(performed);
        let (outcome, progress) = evaluated?.map_err(|error| semio_framework_job::OriginalTurnFailure::debit_original(error, cx))?;
        cx.consume_retained(progress)?;
        let Some((emit, publication)) = outcome else { return Ok(pending()); };
        self.complete = true;
        let window_transient = match publication {
            semio_os_flow::FlowEvalPublication::Retained => Vec::new(),
            semio_os_flow::FlowEvalPublication::Changed(eval_text) => {
                let generation_id = eval_text.as_ref().and(generation_id).map(str::to_owned);
                vec![generation3d_addressed_preview_eval(window, eval_text, generation_id)?]
            }
        };
        Ok(ArtifactCommandWorkStep::CompleteWithEphemeral {
            emit,
            ephemeral: EphemeralEmit { presence: Vec::new(), transient: Vec::new(), window_transient },
        })
    }

    fn needs_after_publish(&self) -> bool { self.proof_token.is_some() }

    fn after_publish(&mut self, cx: &mut semio_framework_job::StepContext<'_>) -> Result<bool, semio_framework_job::OriginalTurnFailure> {
        use preview_eval::PreviewEvalRunOwner as _;
        use semio_s_artifact_procedural_retained_source::export_input::{ExportEvaluationProof, ExportHopToken};
        let Some(token) = self.proof_token else { return Ok(true) };
        let copy = size_of::<ExportEvaluationProof>() + size_of::<Option<ExportHopToken>>();
        let grant = cx.retained_grant();
        if cx.is_cancelled() || cx.should_yield() || grant.maximum_items == 0 || grant.maximum_copy_bytes < copy || grant.maximum_depth == 0 { return Ok(false); }
        cx.consume_fuel(1);
        cx.consume_retained(semio_framework_value::RetainedCloneProgress { copied_items: 1, copied_bytes: copy, ..Default::default() })?;
        match self.instance_owner.with_mut::<Generation3dInstanceOperationOwner, _>(|owner| {
            owner.export_proof.confirm(token.store, token.revision, token.run, token.hop);
            if let Some((_, link)) = owner.preview_eval_parts() { link.wake(); }
            Ok(())
        }) {
            Ok(()) => { self.proof_token = None; Ok(true) },
            Err(fault) if fault.code.0 == "interactive-job.instance-owner-busy" => Ok(false),
            Err(fault) => Err(fault.into()),
        }
    }

    fn begin_close(&mut self){self.closing=true;self.tessellate.begin_close();self.evaluation.begin_close();}
    fn close_step(&mut self,cx:&mut semio_framework_job::StepContext<'_>)->Result<semio_framework_job::InteractiveJobCloseStep,semio_framework_job::OriginalTurnFailure>{
        self.begin_close();
        if let Some(token) = self.proof_token {
            use preview_eval::PreviewEvalRunOwner as _;
            use semio_s_artifact_procedural_retained_source::export_input::{ExportEvaluationProof, ExportHopToken};
            let copy = size_of::<ExportEvaluationProof>() + size_of::<Option<ExportHopToken>>();
            let grant = cx.retained_grant();
            if cx.retirement_should_yield() || grant.maximum_items == 0 || grant.maximum_copy_bytes < copy || grant.maximum_depth == 0 { return Ok(semio_framework_job::InteractiveJobCloseStep::Pending { progress: Default::default() }); }
            let progress = semio_framework_value::RetainedCloneProgress { copied_items: 1, copied_bytes: copy, ..Default::default() };
            cx.consume_fuel(1); cx.consume_retained(progress)?;
            return match self.instance_owner.with_mut::<Generation3dInstanceOperationOwner, _>(|owner| {
                owner.export_proof.cancel(token.store, token.revision, token.run, token.hop);
                if let Some((_, link)) = owner.preview_eval_parts() { link.wake(); }
                Ok(())
            }) {
                Ok(()) => { self.proof_token = None; Ok(semio_framework_job::InteractiveJobCloseStep::Pending { progress }) },
                Err(fault) if fault.code.0 == "interactive-job.instance-owner-busy" => Ok(semio_framework_job::InteractiveJobCloseStep::Pending { progress }),
                Err(fault) => Err(fault.into()),
            };
        }
        if !self.tick.terminal_is_empty(){self.tick.close_step(cx)}else if !self.tessellate.terminal_is_empty(){self.tessellate.close_step(cx)}else{self.evaluation.close_step(cx)}
    }
    fn next_close_copy_byte_demand(&self)->Result<usize,semio_framework_value::ValueError>{Ok(self.close_demands(0)?.copy_bytes)}
    fn next_close_capacity_byte_demand(&self,copy:usize)->Result<usize,semio_framework_value::ValueError>{Ok(self.close_demands(copy)?.capacity_bytes)}
    fn next_close_release_byte_demand(&self)->Result<usize,semio_framework_value::ValueError>{Ok(self.close_demands(0)?.release_bytes)}
    fn next_close_depth_demand(&self)->Result<usize,semio_framework_value::ValueError>{Ok(self.close_demands(0)?.depth)}
    fn terminal_is_empty(&self)->bool{self.closing&&self.proof_token.is_none()&&self.tick.terminal_is_empty()&&self.tessellate.terminal_is_empty()&&self.evaluation.terminal_is_empty()}
}

/// 🪄️ with every open press's and typing run's provisional leaves (the framework's, as of admission) and every open gumball
/// gesture (this instance's) folded in — `None` while nothing is open, so the committed snapshot is read as is. The
/// overlay is retired cold by the caller, never dropped.
fn generation3d_provisional_snapshot(committed: &Generation3dSnapshot, provisional: &[semio_framework_value::DslValue], gumball: &semio_s_artifact_procedural_3d_transforms::GumballGestures) -> Option<Generation3dSnapshot> {
    if provisional.is_empty() && gumball.is_empty() {
        return None;
    }
    let mut overlay = committed.clone();
    for value in provisional {
        if let Ok(leaf) = <Generation3dMutation as semio_framework_value::FromValue>::from_value(value.clone()) {
            generation3d_fold_provisional(&mut overlay, leaf);
        }
    }
    let gestures = gumball.provisional(&overlay.host_snapshot);
    for row in gestures.rows {
        generation3d_fold_provisional(&mut overlay, row);
    }
    Some(overlay)
}

/// 🫥️ Folds one provisional leaf into a preview overlay and retires it. A leaf the overlay refuses paints nothing — a
/// preview shows only what applies — and its refusal is never lost: the commit that lands the same leaf on the committed
/// document reports it as the history row's outcome.
fn generation3d_fold_provisional(overlay: &mut Generation3dSnapshot, leaf: Generation3dMutation) {
    let _refused_paints_nothing = semio_s_artifact_procedural_3d_mutations::central_apply::apply_generation3d_mutation(overlay, &leaf);
    leaf.retire_cold();
}

/// 🪩️ The document and marks a preview body paints while a gumball gesture is open (design §13, F-7): the committed
/// snapshot with every open gesture folded in — the overlay its flow evaluation reads — and the selection carried onto
/// the operators the gestures splice, so the first grab of a shape keeps painting and selecting the instance the live
/// evaluation moves. `None` while no gesture is open; the caller retires the overlay cold.
pub fn generation3d_gumball_preview(committed: &Generation3dSnapshot, marks: &PreviewInteractionMarks, gumball: &semio_s_artifact_procedural_3d_transforms::GumballGestures) -> Option<(Generation3dSnapshot, PreviewInteractionMarks)> {
    if gumball.is_empty() {
        return None;
    }
    let gestures = gumball.provisional(&committed.host_snapshot);
    let mut overlay = committed.clone();
    for row in gestures.rows {
        generation3d_fold_provisional(&mut overlay, row);
    }
    let marks = gestures.selections.iter().fold(marks.clone(), PreviewInteractionMarks::following);
    Some((overlay, marks))
}
//#endregion 🧵️RetainedCommands
//#endregion 🔖️Generation3dPlayApp

