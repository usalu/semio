//! 📬️ Publishes one BRep representation through the mounted Original picker operation.

use super::{Block3dBrepImportSource, original_effect};
use crate::{Block3dMutation, Block3dPlayApp};
use semio_framework_job::{InteractiveJobCloseStep, InteractiveJobStep, JobOutcomeBorrow, JobOutcomeDescriptor, JobOutcomeKind, JobOutcomeView, OriginalJobReturnClaim, OriginalTurnFailure, StepContext, close_original_effect_step};
use semio_framework_value::{RetainedCloneProgress, RetainedCloneStep, RetainedWorkOutcome, RetainedWorkPoll, RetirementDemand, ValueError, ValueRefusalKind};
use semio_framework_value::retained_clone::RetainedCloneClose;
use semio_plugin::{ArtifactReservedToolJobRequest, EditorApp, Emit, EphemeralEmit, app::ArtifactToolCompletionRejection, plugin_app_close_prelude::ArtifactReservedWork};
use std::mem::{ManuallyDrop, size_of};

type App = EditorApp<Block3dPlayApp>;
type Request = ArtifactReservedToolJobRequest<App>;
type Rejection = ArtifactToolCompletionRejection<App>;

#[derive(Default)]
pub(crate) struct Block3dPickedBrepWork {
    source: Block3dBrepImportSource,
    mutation: ManuallyDrop<Option<Block3dMutation>>,
    rows: ManuallyDrop<Option<Vec<Block3dMutation>>>,
    rejection: ManuallyDrop<Option<Rejection>>,
    retirement: RetainedCloneClose,
    completed: bool,
    closing: bool,
}

impl Block3dPickedBrepWork {
    fn advance(&mut self, request: &mut Request, cx: &mut StepContext<'_>) -> Result<Option<JobOutcomeBorrow<'_>>, OriginalTurnFailure> {
        if self.closing || cx.is_cancelled() { return JobOutcomeBorrow::admit_cancelled(cx).map_err(Into::into); }
        if cx.should_yield() { return Ok(None); }
        if self.completed { return JobOutcomeBorrow::admit_complete(cx, None, None).map_err(Into::into); }
        if self.mutation.is_none() {
            self.source.prepare_mutation(request, &mut self.mutation, cx)?;
            return JobOutcomeBorrow::admit_yield(cx).map_err(Into::into);
        }
        if !self.source.step_request(request, cx, false)? { return Ok(None); }
        cx.set_stage("brep-publish");
        if self.rows.is_none() {
            original_effect(cx, |effect| {
                let copy_bytes = size_of::<Option<Vec<Block3dMutation>>>();
                let capacity_bytes = size_of::<Block3dMutation>();
                let demand = RetirementDemand { copy_bytes, capacity_bytes, depth: 1, ..Default::default() };
                if !effect.funds(demand, 1)? || !effect.performed(1)? { return Ok(Default::default()); }
                *self.rows = Some(Vec::new());
                let rows = self.rows.as_mut().expect("BRep mutation list is resident");
                *effect.actual() = Some(0);
                rows.try_reserve_exact(1).map_err(|_| ValueError::literal(ValueRefusalKind::AllocationFailed, "BRep mutation list allocation failed")
                    .with_retained_progress(RetainedCloneProgress { copied_items: 1, copied_bytes: copy_bytes, ..Default::default() }))?;
                let actual = rows.capacity() * capacity_bytes;
                *effect.actual() = Some(actual);
                let progress = RetainedCloneProgress { copied_items: 1, copied_bytes: copy_bytes, retained_capacity_bytes: actual, ..Default::default() };
                if actual > effect.grant().maximum_capacity_bytes {
                    return Err(ValueError::literal(ValueRefusalKind::OwnershipLimit, "BRep mutation list exceeded its grant").with_retained_progress(progress));
                }
                Ok(progress)
            })?;
            return JobOutcomeBorrow::admit_yield(cx).map_err(Into::into);
        }

        let copy_bytes = size_of::<Option<Rejection>>() + size_of::<Option<Block3dMutation>>()
            + size_of::<Option<Vec<Block3dMutation>>>() + size_of::<bool>();
        let demand = RetirementDemand { copy_bytes, depth: 1, ..Default::default() };
        if !cx.retained_work_can_enter(demand) || !cx.charge_retained_item(copy_bytes, 0, 0)? || !cx.charge_work_unit() {
            return Ok(None);
        }
        let mut rows = self.rows.take().expect("BRep publication has a funded mutation list");
        rows.push(self.mutation.take().expect("BRep publication has its original mutation"));
        let emit = Emit::mutations(rows);
        if let Err(rejection) = request.completion.complete(Ok(emit), EphemeralEmit::default()) {
            *self.rejection = Some(rejection);
            return Err(ValueError::invariant("Mounted BRep publication rejected its original completion").into());
        }
        self.completed = true;
        JobOutcomeBorrow::admit_complete(cx, None, None).map_err(Into::into)
    }
}

impl ArtifactReservedWork<App> for Block3dPickedBrepWork {
    fn step<'a>(&'a mut self, request: &'a mut Request, cx: &mut StepContext<'_>, _: &mut OriginalJobReturnClaim<'_>) -> InteractiveJobStep<'a> {
        InteractiveJobStep::from_callback(self.advance(request, cx))
    }

    fn borrow_outcome<'a>(&'a self, descriptor: &'a JobOutcomeDescriptor) -> Result<JobOutcomeView<'a>, ValueError> {
        match descriptor.kind() {
            JobOutcomeKind::Yield => descriptor.yielded(),
            JobOutcomeKind::Cancelled => descriptor.cancelled(),
            JobOutcomeKind::Complete if self.completed => descriptor.complete(None, None),
            _ => Err(ValueError::invariant("BRep import outcome is not owned by this work")),
        }
    }

    fn begin_close(&mut self) {
        self.closing = true;
        self.source.begin_close();
    }

    fn close_demands(&self, body: usize) -> Result<RetirementDemand, ValueError> {
        if !self.retirement.is_empty() { return self.retirement.next_owner_demands::<()>(false, &None, body); }
        if self.rejection.is_some() { return self.retirement.next_owner_demands::<Rejection>(true, &None, body); }
        if self.mutation.is_some() { return self.retirement.next_owner_demands::<Block3dMutation>(true, &None, body); }
        if self.rows.is_some() { return self.retirement.next_owner_demands::<Vec<Block3dMutation>>(true, &None, body); }
        self.source.close_demand(body)
    }

    fn close_step(&mut self, cx: &mut StepContext<'_>) -> Result<InteractiveJobCloseStep, OriginalTurnFailure> {
        self.begin_close();
        let body = cx.retained_grant().maximum_copy_bytes;
        let step = if self.retirement.is_empty() && self.rejection.is_none() && self.mutation.is_none() && self.rows.is_none() {
            self.source.close_step(cx)?
        } else {
            close_original_effect_step(cx, self.close_demands(body)?, |effect| {
                if !self.retirement.is_empty() { return self.retirement.step_granted(body, effect); }
                let turn = if self.rejection.is_some() {
                    self.retirement.begin_granted(&mut self.rejection, effect)
                } else if self.mutation.is_some() {
                    self.retirement.begin_granted(&mut self.mutation, effect)
                } else {
                    self.retirement.begin_granted(&mut self.rows, effect)
                };
                RetainedWorkPoll::Complete(RetainedWorkOutcome {
                    result: turn.result.map(|step| step.unwrap_or(RetainedCloneStep::Complete(Default::default()))).map_err(Into::into),
                    work: turn.work,
                })
            })?
        };
        Ok(if self.terminal_is_empty() {
            InteractiveJobCloseStep::Complete { progress: step.progress() }
        } else {
            InteractiveJobCloseStep::Pending { progress: step.progress() }
        })
    }

    fn terminal_is_empty(&self) -> bool {
        self.closing && self.source.terminal_is_empty() && self.mutation.is_none() && self.rows.is_none()
            && self.rejection.is_none() && self.retirement.is_empty()
    }
}
