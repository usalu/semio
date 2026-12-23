//! ⏳️ Staged execution of the draw operators whose work grows with the outline: each is one resumable computation that runs to the end at cold boundaries and as a retained [`OperatorJob`], one bounded turn at a time, with progress and cancellation. Dropping the computation releases all it holds; only its last turn stores a drawing.

use neural_engine::retirement::RetainedDictionaryInput;
use neural_engine::{ColdOwner, Dictionary, EvalError, OperatorJob, OperatorJobStep, OperatorPlanAdmission, OperatorProgress, OperatorWorkFailure, ValueRetirement};
use semio_framework_job::StepContext;
use semio_framework_value::{OriginalRetirementPoll, RetainedAllocationEffect, RetainedCloneGrant, RetainedCloneProgress, RetainedCloneStep, RetainedWorkOutcome, RetainedWorkPoll, ToValue, ValueError, ValueRefusalKind};
use std::future::Future;
use std::pin::Pin;
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};
use std::sync::Arc;
use std::task::{Context, Poll, Waker};

/// 🧯️ Longest refusal, the byte allowance a compute turn has to admit.
const REFUSAL_BYTES: usize = 1024;

/// 🧮️ The resumable computation of one evaluation.
pub type Work = Pin<Box<dyn Future<Output = Result<Dictionary, EvalError>> + Send>>;

/// 🚀️ Reads the inputs of one operator and describes its computation.
pub type Start = fn(&Dictionary, Tick) -> Result<Work, EvalError>;

#[derive(Default)]
struct Counters {
    done: AtomicUsize,
    total: AtomicUsize,
}

/// 🕰️ What a computation reports its turns and pieces to.
#[derive(Clone, Default)]
pub struct Tick(Arc<Counters>);

impl Tick {
    /// 🗺️ Announces further pieces of work.
    pub fn plan(&self, pieces: usize) {
        self.0.total.fetch_add(pieces, Relaxed);
    }

    /// ⏸️ Counts one finished turn and hands control back to the host.
    pub async fn turn(&self) {
        self.0.done.fetch_add(1, Relaxed);
        Yield(false).await;
    }
}

struct Yield(bool);

impl Future for Yield {
    type Output = ();
    fn poll(mut self: Pin<&mut Self>, context: &mut Context<'_>) -> Poll<()> {
        if self.0 {
            return Poll::Ready(());
        }
        self.0 = true;
        context.waker().wake_by_ref();
        Poll::Pending
    }
}

/// ☝️ Runs a computation to its end.
pub fn evaluate(start: Start, input: &Dictionary) -> Result<Dictionary, EvalError> {
    let mut work = start(input, Tick::default())?;
    let mut context = Context::from_waker(Waker::noop());
    loop {
        if let Poll::Ready(output) = work.as_mut().poll(&mut context) {
            return output;
        }
    }
}

/// 🗓️ Admits the computation as a job.
pub fn plan(start: Start, input: Dictionary, grant: RetainedCloneGrant) -> Result<(OperatorPlanAdmission, RetainedCloneProgress), (EvalError, Dictionary)> {
    let receipt = RetainedCloneProgress { copied_items: 1, retained_capacity_bytes: size_of::<StagedJob>(), ..Default::default() };
    if !receipt.fits(grant) {
        return Err((ValueError::literal(ValueRefusalKind::OwnershipLimit, "draw plan allocation was not admitted").into(), input));
    }
    if grant.maximum_depth == 0 {
        return Err((ValueError::literal(ValueRefusalKind::DepthLimit, "draw plan requires admitted depth").into(), input));
    }
    let tick = Tick::default();
    let work = match start(&input, tick.clone()) {
        Ok(work) => work,
        Err(error) => return Err((error, input)),
    };
    let job = StagedJob { input: Some(input), work: Some(work), tick, writer: None, retirement: ValueRetirement::default(), receipt: RetainedCloneProgress::default(), written: 0, phase: "draw-compute", cancelled: false, done: false };
    Ok((OperatorPlanAdmission::Job(Box::new(job)), receipt))
}

/// 📏️ The one allocation planning makes.
pub fn plan_capacity() -> usize {
    size_of::<StagedJob>()
}

/// 🧱️ Declares an operator that runs as a staged job.
macro_rules! staged_operator {
    ($(#[$meta:meta])* $name:ident, $start:expr) => {
        $(#[$meta])*
        pub struct $name;
        impl neural_engine::Operator for $name {
            fn evaluate(&self, input: &neural_engine::Dictionary) -> Result<neural_engine::Dictionary, neural_engine::EvalError> {
                super::staged::evaluate($start, input)
            }
            fn step_plan(&self, input: neural_engine::Dictionary, grant: semio_framework_value::RetainedCloneGrant) -> Result<(neural_engine::OperatorPlanAdmission, semio_framework_value::RetainedCloneProgress), (neural_engine::EvalError, neural_engine::Dictionary)> {
                super::staged::plan($start, input, grant)
            }
            fn next_plan_copy_byte_demand(&self, _: &neural_engine::Dictionary) -> Result<usize, semio_framework_value::ValueError> { Ok(0) }
            fn next_plan_capacity_byte_demand(&self, _: &neural_engine::Dictionary, _: usize) -> Result<usize, semio_framework_value::ValueError> { Ok(super::staged::plan_capacity()) }
            fn next_plan_release_byte_demand(&self, _: &neural_engine::Dictionary) -> Result<usize, semio_framework_value::ValueError> { Ok(0) }
            fn next_plan_depth_demand(&self, _: &neural_engine::Dictionary) -> Result<usize, semio_framework_value::ValueError> { Ok(1) }
        }
    };
}
pub(crate) use staged_operator;

fn bounded(error: EvalError) -> EvalError {
    match error {
        EvalError::InvalidInput(mut message) => {
            let end = (0..=message.len().min(REFUSAL_BYTES / 2)).rev().find(|&end| message.is_char_boundary(end)).unwrap_or(0);
            message.truncate(end);
            message.shrink_to_fit();
            EvalError::InvalidInput(message)
        }
        other => other,
    }
}

struct StagedJob {
    input: Option<Dictionary>,
    work: Option<Work>,
    tick: Tick,
    writer: Option<RetainedDictionaryInput>,
    retirement: ValueRetirement,
    receipt: RetainedCloneProgress,
    written: usize,
    phase: &'static str,
    cancelled: bool,
    done: bool,
}

impl StagedJob {
    fn advanced(&mut self, receipt: RetainedCloneProgress, cx: &mut StepContext<'_>) -> Result<(), OperatorWorkFailure> {
        self.receipt = receipt;
        cx.consume_retained(receipt)?;
        self.written = self.written.saturating_add(receipt.copied_items);
        Ok(())
    }

    fn write_step(&mut self, cx: &mut StepContext<'_>) -> Result<Option<Dictionary>, OperatorWorkFailure> {
        let grant = cx.retained_grant();
        let writer = self.writer.as_mut().ok_or_else(|| ValueError::invariant("draw output writer is absent"))?;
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
        let work = self.work.as_mut().ok_or_else(|| ValueError::invariant("draw computation is absent"))?;
        cx.consume_fuel(1);
        match work.as_mut().poll(&mut Context::from_waker(Waker::noop())) {
            Poll::Pending => {}
            Poll::Ready(Ok(output)) => {
                self.work = None;
                self.writer = Some(RetainedDictionaryInput::new(ColdOwner::new(output).to_value()));
                self.phase = "draw-output";
            }
            Poll::Ready(Err(error)) => {
                self.work = None;
                let error = bounded(error);
                let (copied_bytes, retained_capacity_bytes) = match &error {
                    EvalError::MissingInput(text) | EvalError::InvalidInput(text) => (text.len(), text.capacity()),
                    _ => (0, 0),
                };
                self.receipt = RetainedCloneProgress { copied_items: 1, copied_bytes, retained_capacity_bytes, ..Default::default() };
                return Err(OperatorWorkFailure::debit_evaluation(error, self.receipt, cx));
            }
        }
        self.advanced(RetainedCloneProgress { copied_items: 1, ..Default::default() }, cx)
    }
}

impl OperatorJob for StagedJob {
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
            return Err(ValueError::invariant("finished draw output was already moved").into());
        }
        if self.writer.is_some() {
            if let Some(dictionary) = self.write_step(cx)? {
                self.done = true;
                self.phase = "draw-done";
                return Ok((OperatorJobStep::Done(dictionary), self.receipt));
            }
        } else if grant.maximum_copy_bytes >= REFUSAL_BYTES && grant.maximum_capacity_bytes >= REFUSAL_BYTES {
            self.compute_step(cx)?;
        }
        Ok((OperatorJobStep::Working(self.progress()), self.receipt))
    }

    fn normal_step_progress(&self) -> RetainedCloneProgress {
        self.receipt
    }

    fn next_step_copy_byte_demand(&self) -> Result<usize, ValueError> {
        self.writer.as_ref().map_or(Ok(REFUSAL_BYTES), RetainedDictionaryInput::next_copy_byte_demand)
    }

    fn next_step_capacity_byte_demand(&self, copy: usize) -> Result<usize, ValueError> {
        self.writer.as_ref().map_or(Ok(REFUSAL_BYTES), |writer| writer.next_capacity_byte_demand(copy))
    }

    fn next_step_release_byte_demand(&self) -> Result<usize, ValueError> {
        self.writer.as_ref().map_or(Ok(0), RetainedDictionaryInput::next_release_byte_demand)
    }

    fn next_step_depth_demand(&self) -> Result<usize, ValueError> {
        self.writer.as_ref().map_or(Ok(1), RetainedDictionaryInput::next_depth_demand)
    }

    fn progress(&self) -> OperatorProgress {
        let units_done = self.tick.0.done.load(Relaxed).saturating_add(self.written);
        OperatorProgress { units_done, units_total: self.tick.0.total.load(Relaxed).max(units_done.saturating_add(usize::from(!self.done))), phase: self.phase }
    }

    fn cancel(&mut self) {
        if !self.done {
            self.cancelled = true;
            self.phase = "draw-cancelled";
            self.work = None;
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
        self.work = None;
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
                    if let Some(input) = self.input.take() {
                        self.retirement = ValueRetirement::from_dictionary(input);
                    }
                }
                RetainedCloneStep::Progress(RetainedCloneProgress { copied_items: usize::from(paid), ..Default::default() })
            })
        };
        RetainedWorkPoll::Complete(RetainedWorkOutcome { result: result.map_err(Into::into), work: effect.performed_work() - before })
    }

    fn terminal_is_empty(&self) -> bool {
        self.input.is_none() && self.work.is_none() && self.writer.is_none() && self.retirement.terminal_is_empty()
    }
}
