//! 📋️ CAD `cut` and `paste`: both edit children the document already holds, so their emit is qualified by the same child-edit work a
//! retained command runs before it is published. `copy` edits nothing and stays with the framework's clipboard job.

use super::*;
use semio_framework_job::{InteractiveJobCloseStep, InteractiveJobStep, JobOutcomeBorrow, JobOutcomeDescriptor, JobOutcomeKind, JobOutcomeView, OriginalTurnFailure, StepContext};
use semio_framework_value::{RetainedCloneProgress, RetirementDemand, ValueError, ValueRefusalKind};
use semio_plugin::EphemeralEmit;

type Request = semio_plugin::ArtifactReservedToolJobRequest<EditorApp<CadPlayApp>>;

pub(super) struct CadClipboardWork {
    edit: CadChildEditWork,
    staged: bool,
    supplied: bool,
    completed: bool,
    closing: bool,
    rejection: std::mem::ManuallyDrop<Option<semio_plugin::app::ArtifactToolCompletionRejection<EditorApp<CadPlayApp>>>>,
    retirement: semio_framework_value::retained_clone::RetainedCloneClose,
}

impl Default for CadClipboardWork {
    fn default() -> Self {
        Self { edit: CadChildEditWork::new("importCadFile"), staged: false, supplied: false, completed: false, closing: false, rejection: Default::default(), retirement: Default::default() }
    }
}

fn invalid(reason: &'static str) -> OriginalTurnFailure {
    ValueError::literal(ValueRefusalKind::InvalidValue, reason).into()
}

impl CadClipboardWork {
    fn step_value<'a>(&'a mut self, request: &mut Request, cx: &mut StepContext<'_>) -> Result<Option<JobOutcomeBorrow<'a>>, OriginalTurnFailure> {
        if self.closing || cx.is_cancelled() {
            return JobOutcomeBorrow::admit_cancelled(cx).map_err(Into::into);
        }
        if cx.should_yield() {
            return Ok(None);
        }
        if self.completed {
            return JobOutcomeBorrow::admit_complete(cx, None, None).map_err(Into::into);
        }
        let Some(semio_plugin::ArtifactReservedToolInput::Action { args, interaction }) = request.input.as_ref() else {
            return Err(invalid("the clipboard requires an action input"));
        };
        let bytes = request.parent_document_id.len() + request.authoring_seed.len();
        let copied = 2 * size_of::<AppOperationContext>() + 2 * size_of::<ChildContentView>() + bytes;
        let demand = RetirementDemand { copy_bytes: copied, capacity_bytes: bytes, release_bytes: bytes, depth: 1 };
        if !self.staged {
            let tool = CAD_RETAINED_TOOL_IDS.iter().position(|id| *id == "importCadFile").ok_or_else(|| invalid("the CAD child edit tool is not a retained tool"))?;
            self.staged = self.edit.stage_tool(tool, cx)?;
            return JobOutcomeBorrow::admit_yield(cx).map_err(Into::into);
        }
        if !self.supplied {
            if !cx.retained_work_can_enter(demand) {
                return Ok(None);
            }
            let operation = AppOperationContext { retained: request.retained, app_instance_id: request.app_instance_id, parent_document_id: request.parent_document_id.clone(), operation_id: cx.operation().0, generation: cx.generation().0, canonical_base_revision: request.canonical_base_revision, authoring_seed: request.authoring_seed.clone() };
            let capacity = operation.parent_document_id.capacity() + operation.authoring_seed.capacity();
            let document = ArtifactView::with_children(request.snapshot.as_ref(), request.history.as_ref(), request.children.clone()).bound_to_operation(operation);
            let config = ConfigView { snapshot: request.config.as_ref(), window: request.window_config.as_ref().map(|authority| &authority.snapshot) };
            cx.set_stage("cad-clipboard-decide");
            let locale = request.ui_axes.as_ref().map(|(locale, _)| *locale);
            let emit = semio_plugin::app::editor_clipboard_emit::<CadPlayApp>(request.tool_id.as_str(), args.as_ref(), &document, &config, interaction.get(), locale);
            drop(document);
            cx.consume_fuel(1);
            cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: copied, retained_capacity_bytes: capacity, released_bytes: capacity })?;
            self.edit.supply(emit?)?;
            self.supplied = true;
            return JobOutcomeBorrow::admit_yield(cx).map_err(Into::into);
        }
        if !self.edit.has_operation() {
            if !self.edit.admit_operation(request, cx)? {
                return Ok(None);
            }
            return JobOutcomeBorrow::admit_yield(cx).map_err(Into::into);
        }
        cx.set_stage("cad-clipboard-qualify");
        let mut qualified = Ok(None);
        let mut progressed = false;
        for _ in 0..64 {
            let before = (cx.fuel_remaining(), cx.retained_progress());
            let source = ChildEditSource::Request { read: &request.snapshot_read, children: &request.children };
            qualified = self.edit.advance(&source, cx);
            if !matches!(qualified, Ok(None)) {
                break;
            }
            progressed |= before != (cx.fuel_remaining(), cx.retained_progress());
            if cx.should_yield() || cx.is_cancelled() || before == (cx.fuel_remaining(), cx.retained_progress()) {
                break;
            }
        }
        let Some(emit) = qualified? else { return if progressed { JobOutcomeBorrow::admit_yield(cx).map_err(Into::into) } else { Ok(None) } };
        if let Err(rejected) = request.completion.complete(Ok(emit), EphemeralEmit::default()) {
            *self.rejection = Some(rejected);
            return Err(invalid("the clipboard completion was rejected"));
        }
        self.completed = true;
        JobOutcomeBorrow::admit_complete(cx, None, None).map_err(Into::into)
    }

    fn demands(&self, body: usize) -> Result<RetirementDemand, ValueError> {
        self.retirement.next_owner_demands::<semio_plugin::app::ArtifactToolCompletionRejection<EditorApp<CadPlayApp>>>(self.rejection.is_some(), &None, body)
    }
}

impl semio_plugin::plugin_app_close_prelude::ArtifactReservedWork<EditorApp<CadPlayApp>> for CadClipboardWork {
    fn step<'a>(&'a mut self, request: &'a mut Request, cx: &mut StepContext<'_>, _: &mut semio_framework_job::OriginalJobReturnClaim<'_>) -> InteractiveJobStep<'a> {
        InteractiveJobStep::from_callback(self.step_value(request, cx))
    }

    fn borrow_outcome<'a>(&'a self, descriptor: &'a JobOutcomeDescriptor) -> Result<JobOutcomeView<'a>, ValueError> {
        match descriptor.kind() {
            JobOutcomeKind::Yield => descriptor.yielded(),
            JobOutcomeKind::Cancelled => descriptor.cancelled(),
            JobOutcomeKind::Complete if self.completed => descriptor.complete(None, None),
            _ => Err(ValueError::literal(ValueRefusalKind::InvalidValue, "the clipboard outcome is not owned")),
        }
    }

    fn begin_close(&mut self) {
        self.closing = true;
    }

    fn close_demands(&self, body: usize) -> Result<RetirementDemand, ValueError> {
        if self.edit.terminal_is_empty() {
            self.demands(body)
        } else {
            self.edit.close_demands(body)
        }
    }

    fn close_step(&mut self, cx: &mut StepContext<'_>) -> Result<InteractiveJobCloseStep, OriginalTurnFailure> {
        self.closing = true;
        if !self.edit.terminal_is_empty() {
            return Ok(match self.edit.close_step(cx)? {
                InteractiveJobCloseStep::Complete { progress } => InteractiveJobCloseStep::Pending { progress },
                step => step,
            });
        }
        let body = cx.retained_grant().maximum_copy_bytes;
        let demand = self.demands(body)?;
        let step = semio_framework_job::close_original_effect_step(cx, demand, |effect| {
            if self.retirement.is_empty() {
                let turn = self.retirement.begin_granted(&mut self.rejection, effect);
                semio_framework_value::RetainedWorkPoll::Complete(semio_framework_value::RetainedWorkOutcome { work: turn.work, result: turn.result.map(|step| step.unwrap_or(semio_framework_value::RetainedCloneStep::Complete(Default::default()))).map_err(Into::into) })
            } else {
                self.retirement.step_granted(body, effect)
            }
        })?;
        Ok(if self.terminal_is_empty() { InteractiveJobCloseStep::Complete { progress: step.progress() } } else { step })
    }

    fn terminal_is_empty(&self) -> bool {
        self.closing && self.edit.terminal_is_empty() && self.rejection.is_none() && self.retirement.is_empty()
    }
}
