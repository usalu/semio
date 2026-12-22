//! ⏱️ Retained execution of Math operators: a kernel computes in bounded slices and its result is written out across paid turns.

use neural_engine::retirement::RetainedDictionaryInput;
use neural_engine::{Dictionary, EvalError, OperatorJob, OperatorJobStep, OperatorPlanAdmission, OperatorProgress, OperatorWorkFailure, ValueRetirement};
use semio_framework_job::StepContext;
use semio_framework_value::{DslValue, FromValue, OriginalRetirementPoll, RetainedAllocationEffect, RetainedCloneGrant, RetainedCloneProgress, RetainedCloneStep, RetainedWorkOutcome, RetainedWorkPoll, ValueError, ValueRefusalKind};

/// 🧠️ The computation of one operator, cut into slices that each finish within a turn.
pub(super) trait Kernel: Send + 'static {
    /// ⏱️ Advances by one slice and answers the typed output once everything is computed.
    fn step(&mut self, input: &Dictionary) -> Result<Option<DslValue>, EvalError>;

    /// 📈️ Slices still known to be ahead.
    fn remaining(&self) -> usize {
        1
    }
}

macro_rules! retained_operator {
    ($(#[$meta:meta])* $name:ident, $kernel:expr) => {
        $(#[$meta])*
        pub struct $name;

        impl neural_engine::Operator for $name {
            fn evaluate(&self, input: &neural_engine::Dictionary) -> Result<neural_engine::Dictionary, neural_engine::EvalError> {
                super::retained::evaluate($kernel, input)
            }

            fn step_plan(&self, input: neural_engine::Dictionary, grant: semio_framework_value::RetainedCloneGrant) -> super::retained::Admission {
                super::retained::admit($kernel, input, grant)
            }

            fn next_plan_copy_byte_demand(&self, _: &neural_engine::Dictionary) -> Result<usize, semio_framework_value::ValueError> {
                Ok(0)
            }
            fn next_plan_capacity_byte_demand(&self, _: &neural_engine::Dictionary, _: usize) -> Result<usize, semio_framework_value::ValueError> {
                Ok(super::retained::plan_bytes(&$kernel))
            }
            fn next_plan_release_byte_demand(&self, _: &neural_engine::Dictionary) -> Result<usize, semio_framework_value::ValueError> {
                Ok(0)
            }
            fn next_plan_depth_demand(&self, _: &neural_engine::Dictionary) -> Result<usize, semio_framework_value::ValueError> {
                Ok(1)
            }
        }
    };
}
pub(super) use retained_operator;

const MAX_EVAL_ERROR_BYTES: usize = 256;

/// 🧊️ Runs a kernel to completion in one call.
pub(super) fn evaluate(mut kernel: impl Kernel, input: &Dictionary) -> Result<Dictionary, EvalError> {
    loop {
        if let Some(output) = kernel.step(input)? {
            return Dictionary::from_value(output).map_err(EvalError::from);
        }
    }
}

pub(super) type Admission = Result<(OperatorPlanAdmission, RetainedCloneProgress), (EvalError, Dictionary)>;

/// 📏️ Bytes the job of a kernel occupies.
pub(super) fn plan_bytes<K: Kernel>(_: &K) -> usize {
    size_of::<KernelJob<K>>()
}

/// 📥️ Moves the input into a new job under the admitted allocation.
pub(super) fn admit(kernel: impl Kernel, input: Dictionary, grant: RetainedCloneGrant) -> Admission {
    let receipt = RetainedCloneProgress { copied_items: 1, retained_capacity_bytes: plan_bytes(&kernel), ..Default::default() };
    if !receipt.fits(grant) {
        return Err((ValueError::literal(ValueRefusalKind::OwnershipLimit, "math plan allocation was not admitted").into(), input));
    }
    if grant.maximum_depth == 0 {
        return Err((ValueError::literal(ValueRefusalKind::DepthLimit, "math plan requires admitted depth").into(), input));
    }
    let job = KernelJob { kernel, input: Some(input), result: None, writer: None, retirement: ValueRetirement::default(), receipt: RetainedCloneProgress::default(), units: 0, total: 0, phase: "math-compute", cancelled: false, done: false };
    Ok((OperatorPlanAdmission::Job(Box::new(job)), receipt))
}

fn measure(value: &DslValue, entries: &mut usize, bytes: &mut usize) {
    match value {
        DslValue::Object(fields) => {
            for (key, value) in fields {
                *entries += 1;
                *bytes += key.len();
                measure(value, entries, bytes);
            }
        }
        DslValue::String(text) => *bytes += text.len(),
        _ => {}
    }
}

fn output_receipt(output: &DslValue) -> RetainedCloneProgress {
    let (mut entries, mut bytes) = (0, 0);
    measure(output, &mut entries, &mut bytes);
    RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, retained_capacity_bytes: bytes + entries * size_of::<(String, DslValue)>(), ..Default::default() }
}

struct KernelJob<K> {
    kernel: K,
    input: Option<Dictionary>,
    result: Option<(DslValue, RetainedCloneProgress)>,
    writer: Option<RetainedDictionaryInput>,
    retirement: ValueRetirement,
    receipt: RetainedCloneProgress,
    units: usize,
    total: usize,
    phase: &'static str,
    cancelled: bool,
    done: bool,
}

impl<K: Kernel> KernelJob<K> {
    fn advanced(&mut self, receipt: RetainedCloneProgress, cx: &mut StepContext<'_>) -> Result<(), OperatorWorkFailure> {
        self.receipt = receipt;
        cx.consume_retained(receipt)?;
        self.units = self.units.saturating_add(receipt.copied_items);
        Ok(())
    }

    fn write_step(&mut self, cx: &mut StepContext<'_>) -> Result<Option<Dictionary>, OperatorWorkFailure> {
        let grant = cx.retained_grant();
        let writer = self.writer.as_mut().ok_or_else(|| ValueError::invariant("math output writer is absent"))?;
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
        let input = self.input.as_ref().ok_or_else(|| ValueError::invariant("math input is absent"))?;
        cx.consume_fuel(1);
        match self.kernel.step(input) {
            Ok(output) => {
                self.result = output.map(|output| {
                    let receipt = output_receipt(&output);
                    (output, receipt)
                })
            }
            Err(error) => {
                let (copied_bytes, retained_capacity_bytes) = match &error {
                    EvalError::MissingInput(key) | EvalError::InvalidInput(key) => (key.len(), key.capacity()),
                    _ => (0, 0),
                };
                self.receipt = RetainedCloneProgress { copied_items: 1, copied_bytes, retained_capacity_bytes, ..Default::default() };
                return Err(OperatorWorkFailure::debit_evaluation(error, self.receipt, cx));
            }
        }
        if self.result.is_some() {
            self.phase = "math-output";
        }
        self.advanced(RetainedCloneProgress { copied_items: 1, ..Default::default() }, cx)?;
        self.total = self.total.max(self.units.saturating_add(self.kernel.remaining()).saturating_add(1));
        Ok(())
    }
}

impl<K: Kernel> OperatorJob for KernelJob<K> {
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
            return Err(ValueError::invariant("finished math output was already moved").into());
        }
        if self.writer.is_some() {
            if let Some(dictionary) = self.write_step(cx)? {
                self.done = true;
                self.phase = "math-done";
                return Ok((OperatorJobStep::Done(dictionary), self.receipt));
            }
        } else if let Some(receipt) = self.result.as_ref().map(|(_, receipt)| *receipt) {
            if receipt.fits(grant) {
                let (output, _) = self.result.take().ok_or_else(|| ValueError::invariant("math result is absent"))?;
                self.writer = Some(RetainedDictionaryInput::new(output));
                cx.consume_fuel(1);
                self.advanced(receipt, cx)?;
            }
        } else if grant.maximum_copy_bytes >= MAX_EVAL_ERROR_BYTES && grant.maximum_capacity_bytes >= MAX_EVAL_ERROR_BYTES {
            self.compute_step(cx)?;
        }
        Ok((OperatorJobStep::Working(self.progress()), self.receipt))
    }

    fn normal_step_progress(&self) -> RetainedCloneProgress {
        self.receipt
    }

    fn next_step_copy_byte_demand(&self) -> Result<usize, ValueError> {
        self.writer.as_ref().map_or_else(|| Ok(self.result.as_ref().map_or(MAX_EVAL_ERROR_BYTES, |(_, receipt)| receipt.copied_bytes)), RetainedDictionaryInput::next_copy_byte_demand)
    }

    fn next_step_capacity_byte_demand(&self, copy: usize) -> Result<usize, ValueError> {
        self.writer.as_ref().map_or_else(|| Ok(self.result.as_ref().map_or(MAX_EVAL_ERROR_BYTES, |(_, receipt)| receipt.retained_capacity_bytes)), |writer| writer.next_capacity_byte_demand(copy))
    }

    fn next_step_release_byte_demand(&self) -> Result<usize, ValueError> {
        self.writer.as_ref().map_or(Ok(0), RetainedDictionaryInput::next_release_byte_demand)
    }

    fn next_step_depth_demand(&self) -> Result<usize, ValueError> {
        self.writer.as_ref().map_or(Ok(1), RetainedDictionaryInput::next_depth_demand)
    }

    fn progress(&self) -> OperatorProgress {
        OperatorProgress { units_done: self.units, units_total: self.total.max(self.units.saturating_add(usize::from(!self.done))), phase: self.phase }
    }

    fn cancel(&mut self) {
        if !self.done {
            self.cancelled = true;
            self.phase = "math-cancelled";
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
                    self.retirement = ValueRetirement::from_dictionary(self.input.take().expect("math input is present"));
                    self.result = None;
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
