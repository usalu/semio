//! 📂️ The reserved job of a file the shell picked for Import CAD File: it borrows the file's pages from the paged original-media route, admits the whole file once, reads it in funded slices that report progress and stop on cancel, and only then decodes and publishes it.

use super::*;
use semio_framework_job::{JobOutcomeBorrow, OriginalTurnFailure, StepContext};
use semio_framework_value::{RetainedCloneProgress, RetirementDemand, ValueError, ValueRefusalKind};
use semio_plugin::original_media::OriginalMediaLoan;
use semio_plugin::{ArtifactReservedToolInput, ArtifactReservedToolJobRequest, EphemeralEmit};
use semio_s_artifact_cad_cad_io::import_admission::{cad_import_target_pane, CadImportFormat, CadImportRun, CadImportStep};

type Request = ArtifactReservedToolJobRequest<EditorApp<CadPlayApp>>;

/// 🧵️ The staged work of one picked CAD file: admit, read slice by slice, decode once, qualify the existing pane children the object lands on through the shared child-edit work, publish.
pub(super) struct CadPickedImportWork {
    run: CadImportRun,
    pane: Option<CadPaneId>,
    ready: Option<(CadImportFormat, Vec<u8>)>,
    edit: CadChildEditWork,
    staged: bool,
    supplied: bool,
    completed: bool,
    closing: bool,
    rejection: std::mem::ManuallyDrop<Option<semio_plugin::app::ArtifactToolCompletionRejection<EditorApp<CadPlayApp>>>>,
    retirement: semio_framework_value::retained_clone::RetainedCloneClose,
}

impl Default for CadPickedImportWork {
    fn default() -> Self {
        Self { run: CadImportRun::default(), pane: None, ready: None, edit: CadChildEditWork::new("importCadFile"), staged: false, supplied: false, completed: false, closing: false, rejection: Default::default(), retirement: Default::default() }
    }
}

fn invalid(reason: &'static str) -> OriginalTurnFailure {
    ValueError::literal(ValueRefusalKind::InvalidValue, reason).into()
}

impl CadPickedImportWork {
    fn advance(&mut self, request: &mut Request, cx: &mut StepContext<'_>) -> Result<Option<JobOutcomeBorrow<'_>>, OriginalTurnFailure> {
        if self.closing || cx.is_cancelled() {
            return JobOutcomeBorrow::admit_cancelled(cx).map_err(Into::into);
        }
        if cx.should_yield() {
            return Ok(None);
        }
        if self.completed {
            return JobOutcomeBorrow::admit_complete(cx, None, None).map_err(Into::into);
        }
        let Some(ArtifactReservedToolInput::OriginalPicker { input }) = request.input.as_mut() else {
            return Err(invalid("the picked CAD file lost its original-media input"));
        };
        let live = OriginalMediaLoan { operation_id: input.loan().operation_id, generation: input.loan().generation, instance_id: request.app_instance_id, document_id: &request.parent_document_id, base_revision: &request.canonical_base_revision };
        if input.loan() != live {
            return Err(invalid("the picked CAD file changed its document identity"));
        }
        let received = match input.current_input(live, cx) {
            Ok(Some(received)) => received,
            Ok(None) => return Ok(None),
            Err(error) => {
                self.closing = true;
                return Err(error);
            }
        };
        if self.ready.is_none() && !self.supplied {
            let Some(pages) = received.bytes.original() else {
                return Err(invalid("the picked CAD file lost its original pages"));
            };
            if self.pane.is_none() {
                self.pane = Some(cad_import_target_pane(received.target).ok_or_else(|| invalid("the picked CAD file names no pane"))?);
            }
            let resident = semio_framework_trace::guest_linear_memory_bytes().unwrap_or(0);
            let ceiling = semio_framework_trace::guest_linear_memory_refusal_ceiling_bytes();
            let slices = usize::try_from(cx.fuel_remaining()).unwrap_or(usize::MAX).max(1);
            match self.run.step(pages, resident, ceiling, slices, false).map_err(|refusal| refusal.fault())? {
                CadImportStep::Reading { units, received: bytes_in, .. } => {
                    cx.set_stage(if bytes_in == 0 { "cad-import-admit" } else { "cad-import-read" });
                    cx.consume_fuel(units.max(1) as u64);
                }
                CadImportStep::Complete { format, bytes } => {
                    cx.consume_fuel(1);
                    self.ready = Some((format, bytes));
                }
                CadImportStep::Cancelled => return JobOutcomeBorrow::admit_cancelled(cx).map_err(Into::into),
            }
            return JobOutcomeBorrow::admit_yield(cx).map_err(Into::into);
        }
        let pane = self.pane.expect("a pane is named at admission");
        let owned = request.parent_document_id.len() + request.authoring_seed.len();
        let copied = 2 * size_of::<AppOperationContext>() + 2 * size_of::<ChildContentView>() + owned;
        let demand = RetirementDemand { copy_bytes: copied, capacity_bytes: owned, release_bytes: owned, depth: 1 };
        if !self.staged {
            let tool = CAD_RETAINED_TOOL_IDS.iter().position(|id| *id == "importCadFile").ok_or_else(|| invalid("the CAD import tool is not a retained tool"))?;
            self.staged = self.edit.stage_tool(tool, cx)?;
            return JobOutcomeBorrow::admit_yield(cx).map_err(Into::into);
        }
        if !self.supplied {
            if !cx.retained_work_can_enter(demand) {
                return Ok(None);
            }
            let (format, bytes) = self.ready.take().expect("the file is read before its edit is decided");
            let operation = AppOperationContext { retained: request.retained, app_instance_id: request.app_instance_id, parent_document_id: request.parent_document_id.clone(), operation_id: cx.operation().0, generation: cx.generation().0, canonical_base_revision: request.canonical_base_revision, authoring_seed: request.authoring_seed.clone() };
            let capacity = operation.parent_document_id.capacity() + operation.authoring_seed.capacity();
            let doc = ArtifactView::with_children(request.snapshot.as_ref(), request.history.as_ref(), request.children.clone()).bound_to_operation(operation);
            cx.set_stage("cad-import-decode");
            let emit = import_cad_file::import_value_emit(format, &semio_framework_value::DslValue::Bytes(bytes), pane, &doc);
            drop(doc);
            cx.consume_fuel(1);
            cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: copied, retained_capacity_bytes: capacity, released_bytes: capacity })?;
            self.edit.supply(emit?.0)?;
            self.supplied = true;
            return JobOutcomeBorrow::admit_yield(cx).map_err(Into::into);
        }
        if !self.edit.has_operation() {
            if !self.edit.admit_operation(request, cx)? { return Ok(None); }
            return JobOutcomeBorrow::admit_yield(cx).map_err(Into::into);
        }
        cx.set_stage("cad-import-qualify");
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
        let Some(emit) = qualified? else {
            return if progressed { JobOutcomeBorrow::admit_yield(cx).map_err(Into::into) } else { Ok(None) };
        };
        if let Err(rejected) = request.completion.complete(Ok(emit), EphemeralEmit::default()) {
            *self.rejection = Some(rejected);
            return Err(invalid("the picked CAD file's completion was rejected"));
        }
        self.completed = true;
        JobOutcomeBorrow::admit_complete(cx, None, None).map_err(Into::into)
    }

    fn demands(&self, body: usize) -> Result<RetirementDemand, ValueError> {
        self.retirement.next_owner_demands::<semio_plugin::app::ArtifactToolCompletionRejection<EditorApp<CadPlayApp>>>(self.rejection.is_some(), &None, body)
    }
}

impl semio_plugin::plugin_app_close_prelude::ArtifactReservedWork<EditorApp<CadPlayApp>> for CadPickedImportWork {
    fn step<'a>(&'a mut self, request: &'a mut Request, cx: &mut StepContext<'_>, _: &mut semio_framework_job::OriginalJobReturnClaim<'_>) -> semio_framework_job::InteractiveJobStep<'a> {
        semio_framework_job::InteractiveJobStep::from_callback(self.advance(request, cx))
    }

    fn borrow_outcome<'a>(&'a self, descriptor: &'a semio_framework_job::JobOutcomeDescriptor) -> Result<semio_framework_job::JobOutcomeView<'a>, ValueError> {
        use semio_framework_job::JobOutcomeKind;
        match descriptor.kind() {
            JobOutcomeKind::Yield => descriptor.yielded(),
            JobOutcomeKind::Cancelled => descriptor.cancelled(),
            JobOutcomeKind::Complete if self.completed => descriptor.complete(None, None),
            _ => Err(ValueError::literal(ValueRefusalKind::InvalidValue, "the picked CAD file's outcome is not owned")),
        }
    }

    fn begin_close(&mut self) {
        self.closing = true;
    }

    fn close_demands(&self, body: usize) -> Result<RetirementDemand, ValueError> {
        if self.edit.terminal_is_empty() { self.demands(body) } else { self.edit.close_demands(body) }
    }

    fn close_step(&mut self, cx: &mut StepContext<'_>) -> Result<semio_framework_job::InteractiveJobCloseStep, OriginalTurnFailure> {
        self.closing = true;
        self.ready = None;
        if !self.edit.terminal_is_empty() {
            return Ok(match self.edit.close_step(cx)? {
                semio_framework_job::InteractiveJobCloseStep::Complete { progress } => semio_framework_job::InteractiveJobCloseStep::Pending { progress },
                step => step,
            });
        }
        let body = cx.retained_grant().maximum_copy_bytes;
        let demand = self.demands(body)?;
        let step = semio_framework_job::close_original_effect_step(cx, demand, |effect| {
            if self.retirement.is_empty() {
                let turn = self.retirement.begin_granted(&mut self.rejection, effect);
                semio_framework_value::RetainedWorkPoll::Complete(semio_framework_value::RetainedWorkOutcome { result: turn.result.map(|step| step.unwrap_or(semio_framework_value::RetainedCloneStep::Complete(Default::default()))).map_err(Into::into), work: turn.work })
            } else {
                self.retirement.step_granted(body, effect)
            }
        })?;
        Ok(if self.terminal_is_empty() { semio_framework_job::InteractiveJobCloseStep::Complete { progress: step.progress() } } else { step })
    }

    fn terminal_is_empty(&self) -> bool {
        self.closing && self.edit.terminal_is_empty() && self.rejection.is_none() && self.retirement.is_empty()
    }
}
