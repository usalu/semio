//! ⏱️ The job every operator that grows with the model runs as: import, compute and publish in small steps with progress and cancellation.

use super::model::{Data, SLICE};
use super::operator::{Arguments, Definition, Task, NOT_FINITE};
use neural_engine::retirement::RetainedDictionaryInput;
use neural_engine::{Atom, Dictionary, EvalError, Operator, OperatorJob, OperatorJobStep, OperatorPlanAdmission, OperatorProgress, OperatorWorkFailure, Value, ValueRetirement};
use semio_framework_value::{DslValue, FromValue, Number, OriginalRetirementPoll, RetainedAllocationEffect, RetainedCloneGrant, RetainedCloneProgress, RetainedCloneStep, RetainedWorkOutcome, RetainedWorkPoll, ValueError, ValueRefusalKind};
use semio_plugin::StepContext;
use std::collections::BTreeMap;
use std::future::Future;
use std::pin::Pin;
use std::task::{Context, Poll, Waker};

/// 📥️ One dictionary being imported: its rank in its parent and what was read so far.
struct Frame {
    rank: usize,
    next: usize,
    entries: BTreeMap<String, Data>,
}

/// 🚚️ Copies the input dictionary of an operator into the data tree, a slice at a time.
struct Import {
    frames: Vec<Frame>,
}

impl Default for Import {
    fn default() -> Self {
        Self { frames: vec![Frame { rank: 0, next: 0, entries: BTreeMap::new() }] }
    }
}

fn atom(atom: &Atom) -> Data {
    match atom {
        Atom::Null => Data::Null,
        Atom::Boolean(value) => Data::Boolean(*value),
        Atom::Integer(value) => Data::Integer(*value),
        Atom::Decimal(value) => Data::Number(*value),
        Atom::String(value) => Data::Text(value.clone()),
    }
}

impl Import {
    /// 🪜️ Reads up to [`SLICE`] entries; answers the channels once all of `root` is read.
    fn step(&mut self, root: &Dictionary) -> Option<Data> {
        let mut chain = vec![root];
        for frame in self.frames.iter().skip(1) {
            let parent = chain[chain.len() - 1];
            chain.push(parent.entry_at_rank(frame.rank).and_then(|(_, value)| value.as_dictionary()).expect("an import frame points into the unchanged input"));
        }
        for _ in 0..SLICE {
            let current = chain[chain.len() - 1];
            let frame = self.frames.last_mut().expect("the root frame stays until the end");
            if let Some((key, value)) = current.entry_at_rank(frame.next) {
                let rank = frame.next;
                frame.next += 1;
                match value {
                    Value::Dictionary(child) => {
                        chain.push(child);
                        self.frames.push(Frame { rank, next: 0, entries: BTreeMap::new() });
                    }
                    Value::Atom(value) => {
                        frame.entries.insert(key.clone(), atom(value));
                    }
                }
                continue;
            }
            let frame = self.frames.pop().expect("the current frame exists");
            chain.pop();
            let Some(parent) = self.frames.last_mut() else { return Some(Data::Map(frame.entries)) };
            let key = chain[chain.len() - 1].entry_at_rank(frame.rank).map(|(key, _)| key.clone()).expect("an import frame points into the unchanged input");
            parent.entries.insert(key, Data::Map(frame.entries));
        }
        None
    }
}

/// 📤️ Writes a computed value in its wire form, yielding between values.
fn export<'a>(value: Data, pace: &'a mut super::model::Pace) -> Pin<Box<dyn Future<Output = Result<DslValue, EvalError>> + Send + 'a>> {
    Box::pin(async move {
        pace.tick().await;
        Ok(match value {
            Data::Null => DslValue::Null,
            Data::Boolean(value) => DslValue::Bool(value),
            Data::Integer(value) => DslValue::Number(Number::Int(value)),
            Data::Number(value) if value.is_finite() => DslValue::Number(Number::Float(value)),
            Data::Number(_) => return Err(EvalError::InvalidInput(NOT_FINITE.into())),
            Data::Text(value) => DslValue::String(value),
            Data::Map(map) => {
                let mut fields = Vec::with_capacity(map.len());
                for (key, value) in map {
                    fields.push((key, export(value, pace).await?));
                }
                DslValue::Object(fields)
            }
        })
    })
}

type Computation = Pin<Box<dyn Future<Output = Result<DslValue, EvalError>> + Send>>;

fn computation(definition: &'static Definition, run: fn(Arguments) -> Task, values: Data) -> Computation {
    let task = run(definition.arguments(values));
    Box::pin(async move {
        let outputs = task.await.map_err(EvalError::InvalidInput)?;
        let mut pace = super::model::Pace::default();
        let mut fields = Vec::with_capacity(outputs.len());
        for (channel, value) in outputs {
            fields.push((channel.to_string(), export(value, &mut pace).await?));
        }
        Ok(DslValue::Object(fields))
    })
}

fn poll(computation: &mut Computation) -> Poll<Result<DslValue, EvalError>> {
    computation.as_mut().poll(&mut Context::from_waker(Waker::noop()))
}

/// 🧱️ One growing operator of the table.
pub struct Stepped(pub &'static Definition, pub fn(Arguments) -> Task);

const PLAN_BYTES: usize = size_of::<BimJob>();

impl Operator for Stepped {
    fn evaluate(&self, input: &Dictionary) -> Result<Dictionary, EvalError> {
        let mut import = Import::default();
        let values = loop {
            if let Some(values) = import.step(input) {
                break values;
            }
        };
        let mut computation = computation(self.0, self.1, values);
        loop {
            if let Poll::Ready(output) = poll(&mut computation) {
                return Ok(Dictionary::from_value(output?)?);
            }
        }
    }

    fn step_plan(&self, input: Dictionary, grant: RetainedCloneGrant) -> Result<(OperatorPlanAdmission, RetainedCloneProgress), (EvalError, Dictionary)> {
        let receipt = RetainedCloneProgress { copied_items: 1, retained_capacity_bytes: PLAN_BYTES, ..Default::default() };
        if !receipt.fits(grant) {
            return Err((ValueError::literal(ValueRefusalKind::OwnershipLimit, "bim plan allocation was not admitted").into(), input));
        }
        if grant.maximum_depth == 0 {
            return Err((ValueError::literal(ValueRefusalKind::DepthLimit, "bim plan requires admitted depth").into(), input));
        }
        let job = BimJob { definition: self.0, run: self.1, input: Some(input), import: Some(Import::default()), computation: None, writer: None, retirement: ValueRetirement::default(), receipt: RetainedCloneProgress::default(), units: 0, total: 1, cancelled: false, done: false };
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

struct BimJob {
    definition: &'static Definition,
    run: fn(Arguments) -> Task,
    input: Option<Dictionary>,
    import: Option<Import>,
    computation: Option<Computation>,
    writer: Option<RetainedDictionaryInput>,
    retirement: ValueRetirement,
    receipt: RetainedCloneProgress,
    units: usize,
    total: usize,
    cancelled: bool,
    done: bool,
}

impl BimJob {
    fn advanced(&mut self, receipt: RetainedCloneProgress, cx: &mut StepContext<'_>) -> Result<(), OperatorWorkFailure> {
        self.receipt = receipt;
        cx.consume_retained(receipt).map_err(|error| OperatorWorkFailure::Original(error.into()))?;
        self.units = self.units.saturating_add(receipt.copied_items);
        self.total = self.total.max(self.units + usize::from(!self.done));
        Ok(())
    }

    fn write_step(&mut self, cx: &mut StepContext<'_>) -> Result<Option<Dictionary>, OperatorWorkFailure> {
        let grant = cx.retained_grant();
        let writer = self.writer.as_mut().ok_or_else(|| ValueError::invariant("bim output writer is absent"))?;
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
            let input = self.input.as_ref().ok_or_else(|| ValueError::invariant("bim input is absent"))?;
            if let Some(values) = import.step(input) {
                self.total = self.total.max(self.units.saturating_mul(3).saturating_add(3));
                self.import = None;
                self.computation = Some(computation(self.definition, self.run, values));
            }
        } else {
            let computation = self.computation.as_mut().ok_or_else(|| ValueError::invariant("bim computation is absent"))?;
            if let Poll::Ready(output) = poll(computation) {
                self.computation = None;
                match output {
                    Ok(output) => self.writer = Some(RetainedDictionaryInput::new(output)),
                    Err(error) => return Err(OperatorWorkFailure::debit_evaluation(error, RetainedCloneProgress::default(), cx)),
                }
            }
        }
        self.advanced(RetainedCloneProgress { copied_items: 1, ..Default::default() }, cx)
    }
}

impl OperatorJob for BimJob {
    fn step(&mut self, cx: &mut StepContext<'_>) -> Result<(OperatorJobStep, RetainedCloneProgress), OperatorWorkFailure> {
        self.receipt = RetainedCloneProgress::default();
        if cx.is_cancelled() {
            self.cancel();
        }
        if self.cancelled {
            return Ok((OperatorJobStep::Cancelled(self.progress()), self.receipt));
        }
        let grant = cx.retained_grant();
        if self.done || cx.should_yield() || grant.maximum_items == 0 || grant.maximum_depth == 0 {
            return Ok((OperatorJobStep::Working(self.progress()), self.receipt));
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
            "bim-cancelled"
        } else if self.done {
            "bim-done"
        } else if self.writer.is_some() {
            "bim-output"
        } else if self.import.is_some() {
            "bim-input"
        } else {
            "bim-compute"
        };
        OperatorProgress { units_done: self.units, units_total: self.total, phase }
    }

    fn cancel(&mut self) {
        if !self.done {
            self.cancelled = true;
            self.import = None;
            self.computation = None;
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
        self.computation = None;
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
                    self.retirement = ValueRetirement::from_dictionary(self.input.take().expect("bim input is present"));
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
