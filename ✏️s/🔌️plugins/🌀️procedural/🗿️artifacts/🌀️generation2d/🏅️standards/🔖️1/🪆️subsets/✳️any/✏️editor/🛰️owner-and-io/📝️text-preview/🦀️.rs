//! 📝️ Original Text response custody for one mounted Generation 2D editor.

#[path = "🔎️scan/🦀️.rs"]
pub mod scan;

use semio_framework_job::{close_original_effect_step, InteractiveJobCloseStep, OriginalTurnFailure, StepContext};
use semio_framework_value::{DslValue, PagedList, PagedListReservationFailure, PagedListReservationOutcome, RetainedAllocationEffect, RetainedCloneProgress, RetainedCloneStep, RetainedWorkOutcome, RetainedWorkPoll, RetirementDemand, ValueError, ValueRefusalKind, retained_clone::RetainedCloneClose};
use semio_s_artifact_procedural_2d_preview_eval::text_read::{OwnedTextReadReply, TextReadBinding, TextReplyIntake};
use semio_s_artifact_procedural_retained_source::preview_scope::PreviewScopeCopy;
pub(crate) use semio_s_artifact_procedural_2d_preview_eval::text_read::custody::{TextPreviewRead, TextPreviewReads, TextPreviewRevision};

/// 📬️ Original Draw response with the request correlation retained for paid command retirement.
#[derive(Clone, Debug, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "flow-draw-text-resolve")]
pub struct FlowDrawTextResolve {
    pub output: DslValue,
    pub request: DslValue,
    #[value(default)]
    pub fault: Option<DslValue>,
}

/// 🧷️ Original actor output is folded only through the retained command route.
pub fn handle(
    _payload: &FlowDrawTextResolve, _doc: &semio_plugin::ArtifactView<'_, super::super::Generation2dSnapshot>,
    _cfg: &semio_plugin::ConfigView<'_, super::super::Generation2dConfig>, _session: &mut semio_os_flow::FlowEvalSession,
) -> Result<semio_plugin::Emit<super::super::Generation2dMutation, super::super::Generation2dConfigMutation>, semio_plugin::Fault> {
    Err(semio_plugin::Fault::from("Text response requires its original retained command"))
}

/// 📮 Drives one original actor reply against the instance's pending Text reads.
pub struct TextPreviewReplyWork {
    owner: semio_plugin::ArtifactInstanceOperationOwnerHandle,
    output: Option<DslValue>,
    close: RetainedCloneClose,
    window: usize,
    admitted_window: bool,
    scope: PreviewScopeCopy,
    publishing: bool,
    row: usize,
    closing: bool,
}

impl TextPreviewReplyWork {
    pub fn new(owner: semio_plugin::ArtifactInstanceOperationOwnerHandle) -> Self {
        Self { owner, output: None, close: Default::default(), window: 0, admitted_window: false, scope: PreviewScopeCopy::new(), publishing: false, row: 0, closing: false }
    }

    fn reply_close_demand(&self, body: usize) -> Result<RetirementDemand, ValueError> {
        if !self.scope.terminal_is_empty() { return self.scope.close_demands(body); }
        self.close.next_owner_demands::<DslValue>(self.output.is_some(), &None, body)
    }

    fn move_demand() -> RetirementDemand {
        RetirementDemand { copy_bytes: std::mem::size_of::<Option<DslValue>>() + std::mem::size_of::<DslValue>(), depth: 1, ..Default::default() }
    }

    fn complete<A: super::super::Generation2dCommandApp>(scope: Option<semio_framework::kernel::UiDirtyScope>) -> semio_plugin::retained_command::ArtifactCommandWorkStep<A> {
        semio_plugin::retained_command::ArtifactCommandWorkStep::Complete(semio_plugin::Emit {
            ui_scope: scope.unwrap_or(semio_framework::kernel::UiDirtyScope::None), ..Default::default()
        })
    }

    fn progress<A: super::super::Generation2dCommandApp>() -> semio_plugin::retained_command::ArtifactCommandWorkStep<A> {
        semio_plugin::retained_command::ArtifactCommandWorkStep::Progress { stage: "drawTextReceive", preview: br#"{"en":"Receiving drawing text","de":"Zeichnungstext wird empfangen"}"# }
    }
}

impl<A: super::super::Generation2dCommandApp> semio_plugin::retained_command::ArtifactCommandWork<A> for TextPreviewReplyWork {
    fn tool_id(&self) -> &'static str { "flowDrawTextResolve" }

    fn extent(
        &self, command: &super::super::Generation2dCommand, snapshot: &super::super::Generation2dSnapshot,
        interaction: &protocol::InteractionState,
        _context: Option<&semio_plugin::app::ArtifactOwnedToolJobContext<A>>,
    ) -> Option<usize> {
        super::super::generation2d_bounded_extent(command, snapshot, interaction)
    }

    fn receive_original_command(&mut self, command: &mut super::super::Generation2dCommand, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        let super::super::Generation2dCommand::FlowDrawTextResolve(payload) = command else {
            return Err(ValueError::invariant("Text response work received another command").into());
        };
        if self.output.is_some() { return Ok(true); }
        let demand = Self::move_demand();
        if cx.is_cancelled() || cx.should_yield() || cx.fuel_remaining() == 0 || !cx.retained_work_can_enter(demand) { return Ok(false); }
        cx.consume_fuel(1);
        cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })?;
        self.output = Some(std::mem::replace(&mut payload.output, DslValue::Null));
        Ok(true)
    }

    fn work_demands(&self, _input: &semio_plugin::retained_command::ArtifactCommandInputs<'_, A>, body: usize) -> Result<RetirementDemand, ValueError> {
        if self.publishing { return self.scope.demands(body); }
        Ok(OwnedTextReadReply::intake_demand())
    }

    fn terminal_frame_release_bytes(&self) -> Option<usize> { Some(std::mem::size_of::<Self>()) }

    fn step(&mut self, input: &semio_plugin::retained_command::ArtifactCommandInputs<'_, A>, cx: &mut StepContext<'_>) -> Result<semio_plugin::retained_command::ArtifactCommandWorkStep<A>, OriginalTurnFailure> {
        let super::super::Generation2dCommand::FlowDrawTextResolve(payload) = input.command else {
            return Err(ValueError::invariant("Text response work lost its command").into());
        };
        let Some(binding) = TextReadBinding::echoed_request(&payload.request) else { return Ok(Self::complete(None)) };
        let Some(target) = super::super::generation2d_preview_target(binding.window_kind_id) else { return Ok(Self::complete(None)) };
        let Some(context) = input.context else { return Ok(Self::complete(None)) };
        let Some(view) = context.view_state.as_deref() else { return Ok(Self::complete(None)) };
        let demand = OwnedTextReadReply::intake_demand();
        let work = OwnedTextReadReply::intake_work(binding)?;
        if self.closing || cx.is_cancelled() { return Err(ValueError::literal(ValueRefusalKind::Canceled, "Text response work is closing").into()); }
        if !self.publishing && (cx.should_yield() || cx.fuel_remaining() < work || !cx.retained_work_can_enter(demand)) { return Ok(Self::progress()); }
        if !self.admitted_window {
            let Some(window) = view.window_instances.get(self.window) else { return Ok(Self::complete(None)) };
            cx.consume_fuel(work);
            cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: std::mem::size_of::<usize>() + 1, ..Default::default() })?;
            self.admitted_window = window.id == binding.window_id && window.window_kind_id == binding.window_kind_id;
            if !self.admitted_window { self.window += 1; }
            return Ok(Self::progress());
        }
        let current = TextPreviewRevision {
            store: input.operation.generation, revision: input.operation.canonical_base_revision, provisional: context.provisional_generation(),
        };
        if self.publishing {
            let current_row = self.owner.inspect_original::<super::Generation2dInstanceOperationOwner, _>(|owner| {
                !owner.closing && !owner.text_replies.invalidated() &&
                    owner.text_replies.get(self.row).is_some_and(|row| row.current == current && row.binding().same_request(binding) && row.reply.is_some())
            })?;
            return match current_row {
                Some(true) => Ok(self.scope.step(cx)?.map_or_else(Self::progress, |scope| Self::complete(Some(scope)))),
                Some(false) => Ok(Self::complete(None)),
                None => Ok(Self::progress()),
            };
        }
        let output = self.output.as_mut().ok_or_else(|| ValueError::invariant("Text response did not donate its original output"))?;
        let grant = cx.retained_grant();
        let outcome = self.owner.with_mut::<super::Generation2dInstanceOperationOwner, _>(|owner| {
            let outcome: Result<_, OriginalTurnFailure> = (|| {
                if owner.closing || owner.text_replies.invalidated() || self.row >= owner.text_replies.len() { return Ok(Some(false)); }
                let row = owner.text_replies.get_mut(self.row).ok_or_else(|| ValueError::invariant("Text response lost its pending read row"))?;
                if row.current != current || !row.binding().same_request(binding) {
                    cx.consume_fuel(work);
                    cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: std::mem::size_of::<usize>(), ..Default::default() })?;
                    self.row += 1;
                    return Ok(None);
                }
                if payload.fault.is_some() {
                    cx.consume_fuel(1);
                    cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: 1, ..Default::default() })?;
                    row.cancelling = true;
                    return Ok(Some(false));
                }
                let Some((turn, actual_work)) = cx.with_original_effect(grant, |_, effect| row.receive(output, effect))? else { return Ok(None) };
                cx.consume_work(actual_work);
                if actual_work != turn.work { return Err(ValueError::invariant("Text response Work receipt differs from its original turn").into()); }
                match turn.result.map_err(|error| OriginalTurnFailure::debit_original(error, cx))? {
                    TextReplyIntake::Pending => Ok(None),
                    TextReplyIntake::Accepted(progress) => { cx.consume_retained(progress)?; Ok(Some(true)) }
                    TextReplyIntake::Ignored | TextReplyIntake::Cancelled => Ok(Some(false)),
                }
            })();
            Ok(outcome)
        });
        match outcome {
            Ok(Ok(Some(true))) => {
                let body = match target {
                    semio_s_artifact_procedural_2d_preview_eval::PreviewEvalTarget::Document => super::super::edit_preview::GENERATION2D_PLAY_BODY_PREVIEW,
                    semio_s_artifact_procedural_2d_preview_eval::PreviewEvalTarget::Generation => super::super::generate_preview::GENERATION2D_PLAY_BODY_GENERATE_PREVIEW,
                };
                self.scope.configure([Some(body), None], [None, None]);
                self.scope.bind_origin(cx);
                self.publishing = true;
                Ok(Self::progress())
            }
            Ok(Ok(Some(false))) => Ok(Self::complete(None)),
            Ok(Ok(None)) => Ok(Self::progress()),
            Ok(Err(error)) => Err(error),
            Err(fault) if fault.code.0 == "interactive-job.instance-owner-busy" => Ok(Self::progress()),
            Err(fault) => Err(fault.into()),
        }
    }

    fn next_close_copy_byte_demand(&self) -> Result<usize, ValueError> {
        Ok(self.reply_close_demand(0)?.copy_bytes)
    }

    fn next_close_capacity_byte_demand(&self, maximum_copy_bytes: usize) -> Result<usize, ValueError> {
        Ok(self.reply_close_demand(maximum_copy_bytes)?.capacity_bytes)
    }

    fn next_close_release_byte_demand(&self) -> Result<usize, ValueError> {
        Ok(self.reply_close_demand(<Self as semio_plugin::retained_command::ArtifactCommandWork<A>>::next_close_copy_byte_demand(self)?)?.release_bytes)
    }

    fn next_close_depth_demand(&self) -> Result<usize, ValueError> {
        Ok(self.reply_close_demand(<Self as semio_plugin::retained_command::ArtifactCommandWork<A>>::next_close_copy_byte_demand(self)?)?.depth)
    }

    fn begin_close(&mut self) { self.closing = true; self.scope.begin_close(); }

    fn close_step(&mut self, cx: &mut StepContext<'_>) -> Result<InteractiveJobCloseStep, OriginalTurnFailure> {
        <Self as semio_plugin::retained_command::ArtifactCommandWork<A>>::begin_close(self);
        if !self.scope.terminal_is_empty() {
            let step = self.scope.close_step(cx)?;
            return Ok(match step {
                InteractiveJobCloseStep::Complete { progress } if !<Self as semio_plugin::retained_command::ArtifactCommandWork<A>>::terminal_is_empty(self) => InteractiveJobCloseStep::Pending { progress },
                step => step,
            });
        }
        if <Self as semio_plugin::retained_command::ArtifactCommandWork<A>>::terminal_is_empty(self) { return Ok(InteractiveJobCloseStep::Complete { progress: Default::default() }); }
        let body = cx.retained_grant().maximum_copy_bytes;
        let demand = self.reply_close_demand(body)?;
        let step = close_original_effect_step(cx, demand, |effect| {
            if !self.close.is_empty() { return self.close.step_granted(body, effect); }
            let turn = self.close.begin_granted(&mut self.output, effect);
            RetainedWorkPoll::Complete(RetainedWorkOutcome {
                work: turn.work,
                result: turn.result.map(|value| value.unwrap_or(RetainedCloneStep::Complete(Default::default()))).map_err(Into::into),
            })
        })?;
        Ok(match step {
            InteractiveJobCloseStep::Blocked => InteractiveJobCloseStep::Blocked,
            _ if <Self as semio_plugin::retained_command::ArtifactCommandWork<A>>::terminal_is_empty(self) => InteractiveJobCloseStep::Complete { progress: step.progress() },
            _ => InteractiveJobCloseStep::Pending { progress: step.progress() },
        })
    }

    fn terminal_is_empty(&self) -> bool { self.closing && self.output.is_none() && self.close.is_empty() && self.scope.terminal_is_empty() }
}
