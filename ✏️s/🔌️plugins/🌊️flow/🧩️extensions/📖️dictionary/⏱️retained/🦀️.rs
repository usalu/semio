//! ⏱️ The job every operator that grows with its input runs as: import, compute and publish in small steps with progress and cancellation.

use super::model::{Entries, Import, Inputs, Pace, SLICE};
use super::Action;
use neural_engine::retirement::RetainedDictionaryInput;
use neural_engine::{Dictionary, EvalError, Operator, OperatorJob, OperatorJobStep, OperatorPlanAdmission, OperatorProgress, OperatorWorkFailure, ValueRetirement};
use semio_framework_job::StepContext;
use semio_framework_value::{DslValue, FromValue, OriginalRetirementPoll, RetainedAllocationEffect, RetainedCloneGrant, RetainedCloneProgress, RetainedCloneStep, RetainedWorkOutcome, RetainedWorkPoll, ValueError, ValueRefusalKind};
use std::future::Future;
use std::pin::Pin;
use std::task::{Context, Poll, Waker};

type Task = Pin<Box<dyn Future<Output = Result<DslValue, EvalError>> + Send>>;

fn task(action: Action, channels: Entries) -> Task {
    Box::pin(async move {
        let mut pace = Pace::default();
        let outputs = action.run(Inputs(channels), &mut pace).await?;
        let mut fields = Vec::with_capacity(outputs.len());
        for (channel, node) in outputs {
            fields.push((channel.to_string(), node.export(&mut pace, 1).await?));
        }
        Ok(DslValue::Object(fields))
    })
}

fn poll(task: &mut Task) -> Poll<Result<DslValue, EvalError>> {
    task.as_mut().poll(&mut Context::from_waker(Waker::noop()))
}

/// 🧊️ Runs an action to its end in one call.
pub fn evaluate(action: Action, input: &Dictionary) -> Result<Dictionary, EvalError> {
    let mut import = Import::default();
    let channels = loop {
        if let Some(channels) = import.step(input) {
            break channels;
        }
    };
    let mut task = task(action, channels);
    loop {
        if let Poll::Ready(output) = poll(&mut task) {
            return Ok(Dictionary::from_value(output?)?);
        }
    }
}

/// 🧱️ One action registered as an operator.
pub struct Stepped(pub Action);

const PLAN_BYTES: usize = size_of::<DictionaryJob>();

impl Operator for Stepped {
    fn evaluate(&self, input: &Dictionary) -> Result<Dictionary, EvalError> {
        evaluate(self.0, input)
    }

    fn step_plan(&self, input: Dictionary, grant: RetainedCloneGrant) -> Result<(OperatorPlanAdmission, RetainedCloneProgress), (EvalError, Dictionary)> {
        let receipt = RetainedCloneProgress { copied_items: 1, retained_capacity_bytes: PLAN_BYTES, ..Default::default() };
        if !receipt.fits(grant) {
            return Err((ValueError::literal(ValueRefusalKind::OwnershipLimit, "dictionary plan allocation was not admitted").into(), input));
        }
        if grant.maximum_depth == 0 {
            return Err((ValueError::literal(ValueRefusalKind::DepthLimit, "dictionary plan requires admitted depth").into(), input));
        }
        let job = DictionaryJob { action: self.0, input: Some(input), import: Some(Import::default()), task: None, writer: None, retirement: ValueRetirement::default(), receipt: RetainedCloneProgress::default(), units: 0, total: 1, cancelled: false, done: false };
        Ok((OperatorPlanAdmission::Job(Box::new(job)), receipt))
    }

    fn next_plan_copy_byte_demand(&self, _: &Dictionary) -> Result<usize, ValueError> {
        Ok(0)
    }
    fn next_plan_capacity_byte_demand(&self, _: &Dictionary, _: usize) -> Result<usize, ValueError> {
        Ok(PLAN_BYTES)
    }
    fn next_plan_release_byte_demand(&self, _: &Dictionary) -> Result<usize, ValueError> {
        Ok(0)
    }
    fn next_plan_depth_demand(&self, _: &Dictionary) -> Result<usize, ValueError> {
        Ok(1)
    }
}

struct DictionaryJob {
    action: Action,
    input: Option<Dictionary>,
    import: Option<Import>,
    task: Option<Task>,
    writer: Option<RetainedDictionaryInput>,
    retirement: ValueRetirement,
    receipt: RetainedCloneProgress,
    units: usize,
    total: usize,
    cancelled: bool,
    done: bool,
}

impl DictionaryJob {
    fn advanced(&mut self, receipt: RetainedCloneProgress, cx: &mut StepContext<'_>) -> Result<(), OperatorWorkFailure> {
        self.receipt = receipt;
        cx.consume_retained(receipt)?;
        self.units = self.units.saturating_add(receipt.copied_items);
        self.total = self.total.max(self.units + usize::from(!self.done));
        Ok(())
    }

    fn write_step(&mut self, cx: &mut StepContext<'_>) -> Result<Option<Dictionary>, OperatorWorkFailure> {
        let grant = cx.retained_grant();
        let writer = self.writer.as_mut().ok_or_else(|| ValueError::invariant("dictionary output writer is absent"))?;
        let Some((result, work)) = cx.with_original_effect(grant, |_, effect| writer.step(effect))? else {
            return Ok(None);
        };
        cx.consume_work(work);
        let step = result.map_err(|error| {
            self.receipt = error.retained_progress();
            OperatorWorkFailure::debit_evaluation(error.into(), self.receipt, cx)
        })?;
        if work == 0 && step.progress != RetainedCloneProgress::default() {
            cx.consume_fuel(1);
        }
        self.advanced(step.progress, cx)?;
        if step.dictionary.is_some() {
            self.writer = None;
        }
        Ok(step.dictionary)
    }

    fn compute_step(&mut self, cx: &mut StepContext<'_>) -> Result<(), OperatorWorkFailure> {
        cx.consume_fuel(1);
        if let Some(import) = self.import.as_mut() {
            let input = self.input.as_ref().ok_or_else(|| ValueError::invariant("dictionary input is absent"))?;
            if let Some(channels) = import.step(input) {
                self.total = self.total.max(self.units + 2 * (import.items / SLICE + 1));
                self.import = None;
                self.task = Some(task(self.action, channels));
            }
        } else {
            let task = self.task.as_mut().ok_or_else(|| ValueError::invariant("dictionary task is absent"))?;
            if let Poll::Ready(output) = poll(task) {
                self.task = None;
                match output {
                    Ok(output) => self.writer = Some(RetainedDictionaryInput::new(output)),
                    Err(error) => return Err(OperatorWorkFailure::debit_evaluation(error, RetainedCloneProgress::default(), cx)),
                }
            }
        }
        self.advanced(RetainedCloneProgress { copied_items: 1, ..Default::default() }, cx)
    }
}

impl OperatorJob for DictionaryJob {
    fn step(&mut self, cx: &mut StepContext<'_>) -> Result<(OperatorJobStep, RetainedCloneProgress), OperatorWorkFailure> {
        self.receipt = RetainedCloneProgress::default();
        if cx.is_cancelled() {
            self.cancel();
        }
        if self.cancelled {
            return Ok((OperatorJobStep::Cancelled(self.progress()), self.receipt));
        }
        let grant = cx.retained_grant();
        if cx.should_yield() || grant.maximum_items == 0 || grant.maximum_depth == 0 {
            return Ok((OperatorJobStep::Working(self.progress()), self.receipt));
        }
        if self.done {
            return Err(ValueError::invariant("finished dictionary output was already moved").into());
        }
        if self.writer.is_some() {
            if let Some(dictionary) = self.write_step(cx)? {
                self.done = true;
                return Ok((OperatorJobStep::Done(dictionary), self.receipt));
            }
        } else {
            self.compute_step(cx)?;
        }
        Ok((OperatorJobStep::Working(self.progress()), self.receipt))
    }

    fn normal_step_progress(&self) -> RetainedCloneProgress {
        self.receipt
    }

    fn next_step_copy_byte_demand(&self) -> Result<usize, ValueError> {
        self.writer.as_ref().map_or(Ok(0), RetainedDictionaryInput::next_copy_byte_demand)
    }

    fn next_step_capacity_byte_demand(&self, copy: usize) -> Result<usize, ValueError> {
        self.writer.as_ref().map_or(Ok(0), |writer| writer.next_capacity_byte_demand(copy))
    }

    fn next_step_release_byte_demand(&self) -> Result<usize, ValueError> {
        self.writer.as_ref().map_or(Ok(0), RetainedDictionaryInput::next_release_byte_demand)
    }

    fn next_step_depth_demand(&self) -> Result<usize, ValueError> {
        self.writer.as_ref().map_or(Ok(1), RetainedDictionaryInput::next_depth_demand)
    }

    fn progress(&self) -> OperatorProgress {
        let phase = if self.cancelled {
            "dictionary-cancelled"
        } else if self.done {
            "dictionary-done"
        } else if self.writer.is_some() {
            "dictionary-output"
        } else if self.import.is_some() {
            "dictionary-input"
        } else {
            "dictionary-compute"
        };
        OperatorProgress { units_done: self.units, units_total: self.total, phase }
    }

    fn cancel(&mut self) {
        if !self.done {
            self.cancelled = true;
            self.import = None;
            self.task = None;
            if let Some(writer) = self.writer.as_mut() {
                writer.cancel();
            }
        }
    }

    fn next_close_copy_byte_demand(&self) -> Result<usize, ValueError> {
        self.writer.as_ref().map_or_else(|| self.retirement.next_copy_byte_demand(), RetainedDictionaryInput::next_close_copy_byte_demand)
    }

    fn next_close_capacity_byte_demand(&self, copy: usize) -> Result<usize, ValueError> {
        self.writer.as_ref().map_or_else(|| self.retirement.next_capacity_byte_demand(copy), |writer| writer.next_close_capacity_byte_demand(copy))
    }

    fn next_close_release_byte_demand(&self) -> Result<usize, ValueError> {
        self.writer.as_ref().map_or_else(|| self.retirement.next_release_byte_demand(), RetainedDictionaryInput::next_close_release_byte_demand)
    }

    fn next_close_depth_demand(&self) -> Result<usize, ValueError> {
        match self.writer.as_ref() {
            Some(writer) => writer.next_close_depth_demand(),
            None => Ok(self.retirement.next_depth_demand()?.max(usize::from(self.input.is_some()))),
        }
    }

    fn next_close_work_demand(&self, body: usize) -> Result<u64, ValueError> {
        match self.writer.as_ref() {
            Some(writer) => writer.next_close_work_demand(body),
            None if self.input.is_some() => Ok(1),
            None => self.retirement.next_computational_work(body),
        }
    }

    fn close_step(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> OriginalRetirementPoll {
        self.cancel();
        self.import = None;
        self.task = None;
        let grant = effect.grant();
        if let Some(writer) = self.writer.as_mut() {
            let mut poll = writer.close_step(grant.maximum_copy_bytes, effect);
            if writer.terminal_is_empty() {
                self.writer = None;
            }
            if let RetainedWorkPoll::Complete(turn) = &mut poll {
                if let Ok(step) = &mut turn.result {
                    if self.input.is_some() {
                        *step = RetainedCloneStep::Progress(step.progress());
                    }
                }
            }
            return poll;
        }
        if self.input.is_none() {
            return self.retirement.close_step(grant.maximum_copy_bytes, effect);
        }
        let before = effect.performed_work();
        let remaining = match effect.remaining_work_units() {
            Ok(value) => value,
            Err(error) => return RetainedWorkPoll::Complete(RetainedWorkOutcome { result: Err(error.into()), work: 0 }),
        };
        let result = if grant.maximum_items == 0 || grant.maximum_depth == 0 || remaining == 0 {
            Ok(RetainedCloneStep::Progress(RetainedCloneProgress::default()))
        } else {
            effect.performed(1).map(|paid| {
                if paid {
                    self.retirement = ValueRetirement::from_dictionary(self.input.take().expect("dictionary input is present"));
                }
                RetainedCloneStep::Progress(RetainedCloneProgress { copied_items: usize::from(paid), ..Default::default() })
            })
        };
        RetainedWorkPoll::Complete(RetainedWorkOutcome { result: result.map_err(Into::into), work: effect.performed_work() - before })
    }

    fn terminal_is_empty(&self) -> bool {
        self.input.is_none() && self.writer.is_none() && self.retirement.terminal_is_empty()
    }
}
