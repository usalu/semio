//! ⏱️ Execution of the text operators: every operator is one resumable future that runs to the end at cold boundaries and as a retained [`OperatorJob`] with progress and cancellation when its input is long.

use flow_extension_sdk::authoring::{atom_of, read_boolean, read_integer, read_text};
use neural_engine::retirement::RetainedDictionaryInput;
use neural_engine::{Atom, Dictionary, EvalError, Operator, OperatorJob, OperatorJobStep, OperatorPlanAdmission, OperatorProgress, OperatorWorkFailure, Value, ValueRetirement, SCHEMA_KEY};
use semio_framework_job::StepContext;
use semio_framework_value::{DslValue, FromValue, Number, OriginalRetirementPoll, RetainedAllocationEffect, RetainedCloneGrant, RetainedCloneProgress, RetainedCloneStep, RetainedWorkOutcome, RetainedWorkPoll, ValueError, ValueRefusalKind};
use std::future::Future;
use std::pin::Pin;
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};
use std::sync::Arc;
use std::task::{Context, Poll, Waker};

/// 📏️ Units of work between two suspensions.
const SLICE: usize = 4096;
/// 🪶️ Heaviest work that still answers in the planning turn.
const IMMEDIATE: usize = 4 * SLICE;
/// 🧯️ Longest refusal text, the byte allowance a compute turn has to admit.
const REFUSAL_BYTES: usize = 256;
/// 📃️ Most items one list output holds.
pub const LIST_LIMIT: usize = 100_000;
/// 🧵️ Most bytes one text output holds.
pub const TEXT_LIMIT: usize = 4 << 20;

/// 📤️ The output channels of one operator.
pub type Outputs = Vec<(String, DslValue)>;

/// 🧭️ What an operator computes once its inputs are read.
pub struct Work {
    weight: usize,
    future: Pin<Box<dyn Future<Output = Result<Outputs, EvalError>> + Send>>,
}

impl Work {
    /// 🏁️ Wraps the computation; `weight` estimates its units of work.
    pub fn new(tick: &Tick, weight: usize, future: impl Future<Output = Result<Outputs, EvalError>> + Send + 'static) -> Result<Self, EvalError> {
        tick.0.total.store(weight, Relaxed);
        Ok(Self { weight, future: Box::pin(future) })
    }
}

#[derive(Default)]
struct Counters {
    done: AtomicUsize,
    total: AtomicUsize,
    since: AtomicUsize,
}

/// 🕰️ The clock a computation reports its progress to; it suspends after every slice.
#[derive(Clone, Default)]
pub struct Tick(Arc<Counters>);

impl Tick {
    /// ➕️ Counts `units` of finished work and yields when a slice is full.
    pub async fn advance(&self, units: usize) {
        self.0.done.fetch_add(units, Relaxed);
        if self.0.since.fetch_add(units, Relaxed) + units >= SLICE {
            self.0.since.store(0, Relaxed);
            Yield(false).await;
        }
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

/// 🚀️ Reads the inputs of one operator and describes its computation.
pub type Start = fn(&Dictionary, Tick) -> Result<Work, EvalError>;

/// 🔤️ One registered text operator.
pub struct TextOperator(pub Start);

impl Operator for TextOperator {
    fn evaluate(&self, input: &Dictionary) -> Result<Dictionary, EvalError> {
        let mut work = (self.0)(input, Tick::default())?;
        let mut context = Context::from_waker(Waker::noop());
        loop {
            if let Poll::Ready(outputs) = work.future.as_mut().poll(&mut context) {
                return Ok(Dictionary::from_value(DslValue::Object(outputs?))?);
            }
        }
    }

    fn step_plan(&self, input: Dictionary, grant: RetainedCloneGrant) -> Result<(OperatorPlanAdmission, RetainedCloneProgress), (EvalError, Dictionary)> {
        let tick = Tick::default();
        let work = match (self.0)(&input, tick.clone()) {
            Ok(work) => work,
            Err(error) => return Err((error, input)),
        };
        if work.weight <= IMMEDIATE {
            return OperatorPlanAdmission::immediate(input, grant);
        }
        let receipt = RetainedCloneProgress { copied_items: 1, retained_capacity_bytes: size_of::<TextJob>(), ..Default::default() };
        if !receipt.fits(grant) {
            return Err((ValueError::literal(ValueRefusalKind::OwnershipLimit, "text plan allocation was not admitted").into(), input));
        }
        if grant.maximum_depth == 0 {
            return Err((ValueError::literal(ValueRefusalKind::DepthLimit, "text plan requires admitted depth").into(), input));
        }
        let job = TextJob { input: Some(input), work: Some(work), tick, writer: None, retirement: ValueRetirement::default(), receipt: RetainedCloneProgress::default(), written: 0, phase: "text-compute", cancelled: false, done: false };
        Ok((OperatorPlanAdmission::Job(Box::new(job)), receipt))
    }

    fn next_plan_copy_byte_demand(&self, _: &Dictionary) -> Result<usize, ValueError> {
        Ok(0)
    }
    fn next_plan_capacity_byte_demand(&self, _: &Dictionary, _: usize) -> Result<usize, ValueError> {
        Ok(size_of::<TextJob>())
    }
    fn next_plan_release_byte_demand(&self, _: &Dictionary) -> Result<usize, ValueError> {
        Ok(0)
    }
    fn next_plan_depth_demand(&self, _: &Dictionary) -> Result<usize, ValueError> {
        Ok(1)
    }
}

struct TextJob {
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

impl TextJob {
    fn advanced(&mut self, receipt: RetainedCloneProgress, cx: &mut StepContext<'_>) -> Result<(), OperatorWorkFailure> {
        self.receipt = receipt;
        cx.consume_retained(receipt)?;
        self.written = self.written.saturating_add(receipt.copied_items);
        Ok(())
    }

    fn write_step(&mut self, cx: &mut StepContext<'_>) -> Result<Option<Dictionary>, OperatorWorkFailure> {
        let grant = cx.retained_grant();
        let writer = self.writer.as_mut().ok_or_else(|| ValueError::invariant("text output writer is absent"))?;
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
        let work = self.work.as_mut().ok_or_else(|| ValueError::invariant("text computation is absent"))?;
        cx.consume_fuel(1);
        match work.future.as_mut().poll(&mut Context::from_waker(Waker::noop())) {
            Poll::Pending => {}
            Poll::Ready(Ok(outputs)) => {
                self.work = None;
                self.writer = Some(RetainedDictionaryInput::new(DslValue::Object(outputs)));
                self.phase = "text-output";
            }
            Poll::Ready(Err(error)) => {
                self.work = None;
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

impl OperatorJob for TextJob {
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
            return Err(ValueError::invariant("finished text output was already moved").into());
        }
        if self.writer.is_some() {
            if let Some(dictionary) = self.write_step(cx)? {
                self.done = true;
                self.phase = "text-done";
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
            self.phase = "text-cancelled";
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
                    self.retirement = ValueRetirement::from_dictionary(self.input.take().expect("text input is present"));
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

/// 🚫️ A refusal the node shows, cut to the admitted length.
pub fn refuse(message: impl Into<String>) -> EvalError {
    let mut message: String = message.into();
    if message.len() > REFUSAL_BYTES {
        let end = (0..=REFUSAL_BYTES - 3).rev().find(|&end| message.is_char_boundary(end)).unwrap_or(0);
        message.truncate(end);
        message.push('…');
    }
    message.shrink_to_fit();
    EvalError::InvalidInput(message)
}

fn present<'a>(input: &'a Dictionary, key: &str) -> Option<&'a Value> {
    input.get(key).filter(|value| !value.is_null())
}

/// 🔤️ Copies a required text input.
pub fn text_input(input: &Dictionary, key: &str) -> Result<String, EvalError> {
    read_text(input, key).map(str::to_owned)
}

/// 🔤️ Copies an optional text input.
pub fn text_or(input: &Dictionary, key: &str, default: &str) -> Result<String, EvalError> {
    if present(input, key).is_none() { Ok(default.to_owned()) } else { text_input(input, key) }
}

/// 🔟️ Reads an optional whole number.
pub fn integer_or(input: &Dictionary, key: &str, default: i64) -> Result<i64, EvalError> {
    if present(input, key).is_none() { Ok(default) } else { read_integer(input, key) }
}

/// ☑️ Reads an optional boolean.
pub fn boolean_or(input: &Dictionary, key: &str, default: bool) -> Result<bool, EvalError> {
    if present(input, key).is_none() { Ok(default) } else { read_boolean(input, key) }
}

/// ⚛️ The written form of a scalar list or dictionary entry.
pub fn scalar_string(value: &Value) -> Option<String> {
    match atom_of(value)? {
        Atom::String(text) => Some(text.clone()),
        Atom::Integer(integer) => Some(integer.to_string()),
        Atom::Decimal(decimal) => Some(decimal.to_string()),
        Atom::Boolean(flag) => Some(flag.to_string()),
        _ => None,
    }
}

fn typed(schema: &str, value: DslValue) -> DslValue {
    DslValue::Object(vec![(SCHEMA_KEY.to_owned(), DslValue::String(schema.to_owned())), ("value".to_owned(), value)])
}

/// 🔤️ A text value.
pub fn text_value(value: impl Into<String>) -> DslValue {
    typed("text", DslValue::String(value.into()))
}

/// 🔢️ A number value.
pub fn number_value(value: f64) -> DslValue {
    typed("number", DslValue::Number(Number::Float(value)))
}

/// ☑️ A boolean value.
pub fn boolean_value(value: bool) -> DslValue {
    typed("boolean", DslValue::Bool(value))
}

/// 📃️ A list value with the keys `0`, `1`, …
pub fn list_value(items: impl IntoIterator<Item = DslValue>) -> DslValue {
    let schema = (SCHEMA_KEY.to_owned(), DslValue::String("list".to_owned()));
    DslValue::Object(std::iter::once(schema).chain(items.into_iter().enumerate().map(|(index, item)| (index.to_string(), item))).collect())
}

/// 📤️ One named output channel.
pub fn output(name: &str, value: DslValue) -> Outputs {
    vec![(name.to_owned(), value)]
}
