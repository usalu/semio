//! 🧵️ Binds the authenticated DIN source to one ordinary typed document edit.

use std::mem::ManuallyDrop;

use super::{Din16798PlayApp, hourly_source_materializer::ParsedHourlySource, hourly_source_mutation::HourlySourceMutation, hourly_source_reader::HourlySourceReader};
use semio_framework_job::{InteractiveJobCloseStep, InteractiveJobStep, JobOutcomeBorrow, JobOutcomeDescriptor, JobOutcomeKind, JobOutcomeView, OriginalJobReturnClaim, OriginalTurnFailure, StepContext, close_original_effect_step};
use semio_framework_value::{RetainedCloneProgress, RetainedCloneStep, RetainedWorkOutcome, RetainedWorkPoll, RetirementDemand, ValueError, ValueRefusalKind, retained_clone::RetainedCloneClose};
use semio_plugin::{ArtifactReservedToolInput, ArtifactReservedToolJobRequest, EditorApp, Emit, EphemeralEmit, original_media::OriginalMediaLoan, plugin_app_close_prelude::ArtifactReservedWork};
use semio_s_artifact_norm_din16798_mutations::Din16798Mutation;

type App = EditorApp<Din16798PlayApp>;
type Request = ArtifactReservedToolJobRequest<App>;
type Rows = semio_os_kernel::os_store::one_item_publication::ArtifactMutationPages<Din16798Mutation>;
type Emission = (Emit<Din16798Mutation>, EphemeralEmit<App>);

#[derive(Default, semio_framework_value::RetireOwned)]
struct Owned {
    reader: HourlySourceReader,
    parsed: Option<ParsedHourlySource>,
    mutation: Option<Din16798Mutation>,
    rows: Option<Rows>,
    emission: Option<Emission>,
    read: bool,
}

pub(super) struct HourlySourceWork {
    owned: ManuallyDrop<Option<Owned>>,
    transfer: HourlySourceMutation,
    close: RetainedCloneClose,
    published: bool,
    closing: bool,
}

impl Default for HourlySourceWork {
    fn default() -> Self {
        Self {
            owned: ManuallyDrop::new(Some(Owned::default())),
            transfer: Default::default(),
            close: Default::default(),
            published: false,
            closing: false,
        }
    }
}

fn invalid(message: &'static str) -> ValueError {
    ValueError::literal(ValueRefusalKind::InvalidValue, message)
}

fn stage_emission(owned: &mut Owned, cx: &mut StepContext<'_>) -> Result<(), OriginalTurnFailure> {
    let move_bytes = size_of::<Option<Din16798Mutation>>() + size_of::<Din16798Mutation>()
        + size_of::<Option<Rows>>() + size_of::<Option<Emission>>();
    let demand = match &owned.rows {
        None => RetirementDemand { copy_bytes: size_of::<Option<Rows>>(), ..Rows::directory_demand(1) },
        Some(rows) => rows.next_page_demand().unwrap_or(RetirementDemand {
            copy_bytes: move_bytes, depth: 1, ..Default::default()
        }),
    };
    if cx.fuel_remaining() == 0 || !cx.retained_work_can_enter(demand) {
        return Ok(());
    }
    let grant = cx.retained_grant();
    let Some((result, work)) = cx.with_original_source_effect(grant, |_, effect| -> Result<_, ValueError> {
        if !effect.performed(1)? {
            return Ok(RetainedCloneProgress::default());
        }
        if demand.capacity_bytes != 0 {
            if effect.actual().is_some() {
                return Err(invalid("DIN hourly mutation allocation effect is occupied"));
            }
            *effect.actual() = Some(0);
        }
        let retained_capacity_bytes = match owned.rows.as_mut() {
            None => {
                let rows = Rows::new(1)?;
                let allocated = rows.directory_bytes();
                owned.rows = Some(rows);
                allocated
            }
            Some(rows) if rows.next_page_demand().is_some() => rows.admit_page(effect.grant())?.retained_capacity_bytes,
            Some(rows) => {
                let mutation = owned.mutation.take().expect("DIN hourly mutation was received");
                if let Err(mutation) = rows.push(mutation) {
                    owned.mutation = Some(mutation);
                    return Err(invalid("DIN hourly edit lost its prepaid mutation page"));
                }
                owned.emission = Some((
                    Emit { artifact_mutation_pages: owned.rows.take(), ..Default::default() },
                    EphemeralEmit::default(),
                ));
                0
            }
        };
        if retained_capacity_bytes != 0 {
            *effect.actual() = Some(retained_capacity_bytes);
        }
        let progress = RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, retained_capacity_bytes, ..Default::default() };
        if !progress.fits(effect.grant()) {
            return Err(invalid("DIN hourly mutation capacity exceeded its original grant").with_retained_progress(progress));
        }
        Ok(progress)
    })? else {
        return Ok(());
    };
    cx.consume_fuel(u64::try_from(work).map_err(|_| invalid("DIN hourly mutation work overflow"))?);
    match result {
        Ok(progress) => cx.consume_retained(progress)?,
        Err(error) => return Err(OriginalTurnFailure::debit_original(error, cx)),
    }
    Ok(())
}

impl HourlySourceWork {
    fn advance(&mut self, request: &mut Request, cx: &mut StepContext<'_>) -> Result<Option<JobOutcomeBorrow<'_>>, OriginalTurnFailure> {
        if self.closing || cx.is_cancelled() {
            return JobOutcomeBorrow::admit_cancelled(cx).map_err(Into::into);
        }
        if cx.should_yield() {
            return Ok(None);
        }
        if self.published {
            return JobOutcomeBorrow::admit_complete(cx, None, None).map_err(Into::into);
        }
        let Some(ArtifactReservedToolInput::OriginalPicker { input }) = request.input.as_mut() else {
            return Err(invalid("DIN hourly edit requires an original picker source").into());
        };
        let current = OriginalMediaLoan {
            operation_id: input.loan().operation_id,
            generation: input.loan().generation,
            instance_id: request.app_instance_id,
            document_id: &request.parent_document_id,
            base_revision: &request.canonical_base_revision,
        };
        let snapshot = request.snapshot_read.get();
        let owned = self.owned.as_mut().expect("active DIN hourly edit owns its staging frame");
        let before = (cx.fuel_remaining(), cx.retained_progress());
        if !owned.read {
            cx.set_stage("din-hourly-source-read");
            for _ in 0..64 {
                let reader_before = (cx.fuel_remaining(), cx.retained_progress());
                if let Some(parsed) = owned.reader.advance(input, current, snapshot, cx)? {
                    owned.parsed = Some(parsed);
                    owned.read = true;
                    break;
                }
                if cx.should_yield() || reader_before == (cx.fuel_remaining(), cx.retained_progress()) {
                    break;
                }
            }
        } else {
            if input.current_input(current, cx)?.is_none() {
                return Ok(None);
            }
            if owned.emission.is_some() {
                cx.set_stage("din-hourly-source-publish");
                request.completion.complete_success_original(&mut owned.emission, &mut self.published, cx)?;
            } else if owned.mutation.is_some() {
                cx.set_stage("din-hourly-source-stage");
                stage_emission(owned, cx)?;
            } else {
                cx.set_stage("din-hourly-source-receive");
                owned.mutation = self.transfer.advance(&mut owned.parsed, snapshot, cx)?;
            }
        }
        if self.published {
            return JobOutcomeBorrow::admit_complete(cx, None, None).map_err(Into::into);
        }
        if before == (cx.fuel_remaining(), cx.retained_progress()) {
            return Ok(None);
        }
        JobOutcomeBorrow::admit_yield(cx).map_err(Into::into)
    }
}

impl ArtifactReservedWork<App> for HourlySourceWork {
    fn step<'a>(&'a mut self, request: &'a mut Request, cx: &mut StepContext<'_>, _: &mut OriginalJobReturnClaim<'_>) -> InteractiveJobStep<'a> {
        InteractiveJobStep::from_callback(self.advance(request, cx))
    }

    fn borrow_outcome<'a>(&'a self, descriptor: &'a JobOutcomeDescriptor) -> Result<JobOutcomeView<'a>, ValueError> {
        match descriptor.kind() {
            JobOutcomeKind::Yield => descriptor.yielded(),
            JobOutcomeKind::Cancelled => descriptor.cancelled(),
            JobOutcomeKind::Complete if self.published => descriptor.complete(None, None),
            _ => Err(invalid("DIN hourly edit does not own this outcome")),
        }
    }

    fn begin_close(&mut self) {
        self.closing = true;
    }

    fn close_demands(&self, body: usize) -> Result<RetirementDemand, ValueError> {
        if !self.transfer.terminal_is_empty() {
            return self.transfer.close_demands(body);
        }
        self.close.next_owner_demands::<Owned>(self.owned.is_some(), &None, body)
    }

    fn close_step(&mut self, cx: &mut StepContext<'_>) -> Result<InteractiveJobCloseStep, OriginalTurnFailure> {
        self.closing = true;
        if !self.transfer.terminal_is_empty() {
            return Ok(InteractiveJobCloseStep::Pending { progress: self.transfer.close_step(cx)?.progress() });
        }
        let body = cx.retained_grant().maximum_copy_bytes;
        let demand = self.close_demands(body)?;
        let step = close_original_effect_step(cx, demand, |effect| {
            if self.close.is_empty() {
                let turn = self.close.begin_granted(&mut self.owned, effect);
                RetainedWorkPoll::Complete(RetainedWorkOutcome {
                    result: turn.result.map(|step| step.unwrap_or(RetainedCloneStep::Complete(Default::default()))).map_err(Into::into),
                    work: turn.work,
                })
            } else {
                self.close.step_granted(body, effect)
            }
        })?;
        Ok(if self.terminal_is_empty() { InteractiveJobCloseStep::Complete { progress: step.progress() } } else { step })
    }

    fn terminal_is_empty(&self) -> bool {
        self.closing && self.transfer.terminal_is_empty() && self.owned.is_none() && self.close.is_empty()
    }
}
