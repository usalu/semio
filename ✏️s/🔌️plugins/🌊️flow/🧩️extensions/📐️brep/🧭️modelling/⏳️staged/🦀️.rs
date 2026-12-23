//! ⏳️ Staged execution of modelling operators: a computation runs one small kernel step per turn, reports progress,
//! observes cancellation and disposes every handle it created unless its answer was published.

use neural_engine::retirement::RetainedDictionaryInput;
use neural_engine::{with_notices, ColdOwner, Dictionary, EvalError, Notice, Operator, OperatorJob, OperatorJobStep, OperatorPlanAdmission, OperatorProgress, OperatorWorkFailure, ValueRetirement, NOTICES_KEY, RUNNING_PHASE};
use semio_framework_3d_brep_engine::{Brep, BrepKernel, GeometryHandle};
use semio_framework_job::StepContext;
use semio_framework_value::{DslValue, FromValue, OriginalRetirementPoll, RetainedAllocationEffect, RetainedCloneGrant, RetainedCloneProgress, RetainedCloneStep, RetainedWorkOutcome, RetainedWorkPoll, ToValue, ValueError, ValueRefusalKind};
use semio_s_plugin_flow_brep_mesh::retire_geometry_capture;
use semio_s_spatial_kernel_semio_session::{created_since, kind_label, map_kernel_error, Session, SessionCapture};

/// 🪜️ One computation cut into steps; a step answers the typed outputs once everything is computed.
pub trait Stages: Send {
    /// 👣️ Advances by one small step.
    fn step(&mut self, kernel: &mut Brep, ledger: &mut Ledger) -> Result<Option<DslValue>, EvalError>;

    /// 📈️ Steps still known to be ahead.
    fn remaining(&self) -> usize {
        1
    }

    /// ☎️ Whether all that is left is one uninterruptible kernel call.
    fn is_whole_call(&self) -> bool {
        false
    }
}

/// 🗺️ Turns the input of one evaluation into its stages, or refuses it.
pub type Plan = fn(&Dictionary) -> Result<Box<dyn Stages>, EvalError>;

/// 🧾️ Every handle one evaluation created, so that an abandoned run can dispose all of them.
#[derive(Default)]
pub struct Ledger {
    scratch: Vec<String>,
    published: Vec<String>,
    floor: Option<u64>,
}

impl Ledger {
    /// 🌱️ Notes the kernel's next label before the first step: only geometry created from here on is ever disposed.
    fn open(&mut self, kernel: &Brep) {
        self.floor.get_or_insert(kernel.representation().labels.next());
    }

    /// ♻️ Disposes a recorded handle unless it names topology that existed before this evaluation.
    fn give_back(&self, capture: &SessionCapture, handle: &str) -> Result<(), String> {
        let floor = self.floor.unwrap_or(u64::MAX);
        if capture.with_kernel_read(|kernel| Ok(created_since(kernel, handle, floor))).map_err(|error| error.to_string())? {
            capture.dispose_geometry(handle)?;
        }
        Ok(())
    }

    /// 🧽️ Records an intermediate handle that is disposed when the evaluation ends.
    pub fn scratch(&mut self, handle: GeometryHandle) -> GeometryHandle {
        self.scratch.push(handle.as_str().to_string());
        handle
    }

    /// 📤️ Records a handle that survives a finished evaluation and builds its geometry value.
    pub fn publish(&mut self, kernel: &Brep, handle: GeometryHandle) -> Result<DslValue, EvalError> {
        if let Some(index) = self.scratch.iter().rposition(|held| held == handle.as_str()) {
            self.scratch.swap_remove(index);
        }
        self.published.push(handle.as_str().to_string());
        let kind = kernel.kind(&handle).map_err(|error| map_kernel_error(&error))?;
        Ok(typed("geometry", [("handle", handle.as_str().to_string().to_value()), ("kind", kind_label(kind).to_string().to_value())]))
    }

    fn next(&mut self, abandoned: bool) -> Option<String> {
        self.scratch.pop().or_else(|| if abandoned { self.published.pop() } else { None })
    }

    fn holds(&self, abandoned: bool) -> bool {
        !self.scratch.is_empty() || abandoned && !self.published.is_empty()
    }
}

/// 🧱️ Builds an object from named members.
pub fn object<const N: usize>(members: [(&str, DslValue); N]) -> DslValue {
    DslValue::Object(members.into_iter().map(|(key, value)| (key.to_string(), value)).collect())
}

/// 📣️ Adds what was adjusted to an answer under the reserved notices key.
pub fn noticed(output: DslValue, notices: &[Notice]) -> DslValue {
    let carried = ColdOwner::new(with_notices(Dictionary::new(), notices));
    match (output, carried.get(NOTICES_KEY)) {
        (DslValue::Object(mut members), Some(value)) => {
            members.push((NOTICES_KEY.to_string(), value.to_value()));
            DslValue::Object(members)
        }
        (output, _) => output,
    }
}

/// 🏷️ Builds a typed object carrying its schema.
pub fn typed<const N: usize>(schema: &str, members: [(&str, DslValue); N]) -> DslValue {
    DslValue::Object(std::iter::once(("$schema".to_string(), schema.to_string().to_value())).chain(members.into_iter().map(|(key, value)| (key.to_string(), value))).collect())
}

/// 📃️ Builds a list with the keys `0`, `1`, …
pub fn listed(items: Vec<DslValue>) -> DslValue {
    DslValue::Object(std::iter::once(("$schema".to_string(), "list".to_string().to_value())).chain(items.into_iter().enumerate().map(|(index, item)| (index.to_string(), item))).collect())
}

fn finite(value: f64) -> Result<f64, EvalError> {
    if value.is_finite() {
        Ok(value)
    } else {
        Err(EvalError::InvalidInput("the result is not a finite number".into()))
    }
}

/// 🔢️ Builds a number value.
pub fn number(value: f64) -> Result<DslValue, EvalError> {
    Ok(typed("number", [("value", finite(value)?.to_value())]))
}

/// 🔤️ Builds a text value.
pub fn text(value: impl Into<String>) -> DslValue {
    typed("text", [("value", value.into().to_value())])
}

/// 📍️ Builds a point or vector value.
pub fn triple(schema: &str, value: [f64; 3]) -> Result<DslValue, EvalError> {
    Ok(typed(schema, [("x", finite(value[0])?.to_value()), ("y", finite(value[1])?.to_value()), ("z", finite(value[2])?.to_value())]))
}

struct Once<F>(Option<F>);

impl<F: FnOnce(&mut Brep, &mut Ledger) -> Result<DslValue, EvalError> + Send> Stages for Once<F> {
    fn step(&mut self, kernel: &mut Brep, ledger: &mut Ledger) -> Result<Option<DslValue>, EvalError> {
        let run = self.0.take().ok_or_else(|| EvalError::InvalidInput("the computation already finished".into()))?;
        run(kernel, ledger).map(Some)
    }

    fn is_whole_call(&self) -> bool {
        self.0.is_some()
    }
}

/// ☝️ A computation that finishes in one kernel step.
pub fn once(run: impl FnOnce(&mut Brep, &mut Ledger) -> Result<DslValue, EvalError> + Send + 'static) -> Box<dyn Stages> {
    Box::new(Once(Some(run)))
}

struct Each<S, B, F> {
    state: Option<S>,
    count: usize,
    next: usize,
    body: B,
    finish: Option<F>,
}

impl<S, B, F> Stages for Each<S, B, F>
where
    S: Send,
    B: FnMut(&mut S, usize, &mut Brep, &mut Ledger) -> Result<(), EvalError> + Send,
    F: FnOnce(S, &mut Brep, &mut Ledger) -> Result<DslValue, EvalError> + Send,
{
    fn step(&mut self, kernel: &mut Brep, ledger: &mut Ledger) -> Result<Option<DslValue>, EvalError> {
        let finished = || EvalError::InvalidInput("the computation already finished".into());
        if self.next < self.count {
            (self.body)(self.state.as_mut().ok_or_else(finished)?, self.next, kernel, ledger)?;
            self.next += 1;
            return Ok(None);
        }
        let finish = self.finish.take().ok_or_else(finished)?;
        finish(self.state.take().ok_or_else(finished)?, kernel, ledger).map(Some)
    }

    fn remaining(&self) -> usize {
        self.count - self.next + 1
    }

    fn is_whole_call(&self) -> bool {
        self.count == 0
    }
}

/// 🔁️ A computation of `count` equal steps over one state, followed by one closing step.
pub fn each<S: Send + 'static>(
    count: usize,
    state: S,
    body: impl FnMut(&mut S, usize, &mut Brep, &mut Ledger) -> Result<(), EvalError> + Send + 'static,
    finish: impl FnOnce(S, &mut Brep, &mut Ledger) -> Result<DslValue, EvalError> + Send + 'static,
) -> Box<dyn Stages> {
    Box::new(Each { state: Some(state), count, next: 0, body, finish: Some(finish) })
}

struct Deferred<F> {
    prepare: Option<F>,
    stages: Option<Box<dyn Stages>>,
}

impl<F: FnOnce(&mut Brep, &mut Ledger) -> Result<Box<dyn Stages>, EvalError> + Send> Stages for Deferred<F> {
    fn step(&mut self, kernel: &mut Brep, ledger: &mut Ledger) -> Result<Option<DslValue>, EvalError> {
        if let Some(prepare) = self.prepare.take() {
            self.stages = Some(prepare(kernel, ledger)?);
            return Ok(None);
        }
        self.stages.as_mut().ok_or_else(|| EvalError::InvalidInput("the computation could not be prepared".into()))?.step(kernel, ledger)
    }

    fn remaining(&self) -> usize {
        self.stages.as_ref().map_or(2, |stages| stages.remaining())
    }

    fn is_whole_call(&self) -> bool {
        self.stages.as_ref().is_some_and(|stages| stages.is_whole_call())
    }
}

/// 🧮️ A computation whose step count is only known after a first look at the geometry.
pub fn deferred(prepare: impl FnOnce(&mut Brep, &mut Ledger) -> Result<Box<dyn Stages>, EvalError> + Send + 'static) -> Box<dyn Stages> {
    Box::new(Deferred { prepare: Some(prepare), stages: None })
}

/// ⚙️ The operator of one plan in one geometry session.
pub struct Staged {
    capture: SessionCapture,
    plan: Plan,
}

impl Staged {
    /// 🌱️ Binds a plan to the session.
    pub fn new(session: &Session, plan: Plan) -> Self {
        Self { capture: session.capture(), plan }
    }
}

impl Operator for Staged {
    fn evaluate(&self, input: &Dictionary) -> Result<Dictionary, EvalError> {
        let mut stages = (self.plan)(input)?;
        let mut ledger = Ledger::default();
        let outcome = loop {
            match self.capture.with_kernel(|kernel| {
                ledger.open(kernel);
                stages.step(kernel, &mut ledger)
            }) {
                Ok(Some(output)) => break Ok(output),
                Ok(None) => {}
                Err(error) => break Err(error),
            }
        };
        let outcome = outcome.and_then(|output| Dictionary::from_value(output).map_err(EvalError::from));
        while let Some(handle) = ledger.next(outcome.is_err()) {
            ledger.give_back(&self.capture, &handle).map_err(EvalError::InvalidInput)?;
        }
        outcome
    }

    fn step_plan(&self, input: Dictionary, grant: RetainedCloneGrant) -> Result<(OperatorPlanAdmission, RetainedCloneProgress), (EvalError, Dictionary)> {
        let receipt = RetainedCloneProgress { copied_items: 1, retained_capacity_bytes: size_of::<StagedJob>(), ..Default::default() };
        if !receipt.fits(grant) {
            return Err((ValueError::literal(ValueRefusalKind::OwnershipLimit, "geometry plan allocation was not admitted").into(), input));
        }
        if grant.maximum_depth == 0 {
            return Err((ValueError::literal(ValueRefusalKind::DepthLimit, "geometry plan requires admitted depth").into(), input));
        }
        let job = StagedJob {
            capture: self.capture.capture(),
            plan: self.plan,
            stages: None,
            ledger: Ledger::default(),
            input: Some(input),
            result: None,
            writer: None,
            retirement: ValueRetirement::default(),
            receipt: RetainedCloneProgress::default(),
            units: 0,
            total: 0,
            phase: "brep-compute",
            announced: false,
            cancelled: false,
            done: false,
        };
        Ok((OperatorPlanAdmission::Job(Box::new(job)), receipt))
    }

    fn next_plan_copy_byte_demand(&self, _: &Dictionary) -> Result<usize, ValueError> {
        Ok(0)
    }

    fn next_plan_capacity_byte_demand(&self, _: &Dictionary, _: usize) -> Result<usize, ValueError> {
        Ok(size_of::<StagedJob>())
    }

    fn next_plan_release_byte_demand(&self, _: &Dictionary) -> Result<usize, ValueError> {
        Ok(0)
    }

    fn next_plan_depth_demand(&self, _: &Dictionary) -> Result<usize, ValueError> {
        Ok(1)
    }

    retire_geometry_capture!(capture);
}

const MAX_ERROR_BYTES: usize = 1024;

fn bounded(error: EvalError) -> EvalError {
    let cut = |mut message: String| {
        let mut end = message.len().min(MAX_ERROR_BYTES / 2);
        while !message.is_char_boundary(end) {
            end -= 1;
        }
        message.truncate(end);
        message.shrink_to_fit();
        message
    };
    match error {
        EvalError::MissingInput(key) => EvalError::MissingInput(cut(key)),
        EvalError::InvalidInput(message) => EvalError::InvalidInput(cut(message)),
        other => other,
    }
}

fn measure(value: &DslValue, entries: &mut usize, bytes: &mut usize) {
    match value {
        DslValue::Object(members) => {
            for (key, value) in members {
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

fn unfinished(mut poll: OriginalRetirementPoll, more: bool) -> OriginalRetirementPoll {
    if let RetainedWorkPoll::Complete(turn) = &mut poll {
        if let Ok(step) = &mut turn.result {
            if more {
                *step = RetainedCloneStep::Progress(step.progress());
            }
        }
    }
    poll
}

struct StagedJob {
    capture: SessionCapture,
    plan: Plan,
    stages: Option<Box<dyn Stages>>,
    ledger: Ledger,
    input: Option<Dictionary>,
    result: Option<(DslValue, RetainedCloneProgress)>,
    writer: Option<RetainedDictionaryInput>,
    retirement: ValueRetirement,
    receipt: RetainedCloneProgress,
    units: usize,
    total: usize,
    phase: &'static str,
    announced: bool,
    cancelled: bool,
    done: bool,
}

impl StagedJob {
    fn advanced(&mut self, receipt: RetainedCloneProgress, cx: &mut StepContext<'_>) -> Result<(), OperatorWorkFailure> {
        self.receipt = receipt;
        cx.consume_retained(receipt)?;
        self.units = self.units.saturating_add(receipt.copied_items);
        Ok(())
    }

    fn write_step(&mut self, cx: &mut StepContext<'_>) -> Result<Option<Dictionary>, OperatorWorkFailure> {
        let grant = cx.retained_grant();
        let writer = self.writer.as_mut().ok_or_else(|| ValueError::invariant("geometry output writer is absent"))?;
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

    fn stage(&mut self) -> Result<Option<DslValue>, EvalError> {
        if self.stages.is_none() {
            let input = self.input.as_ref().ok_or_else(|| EvalError::InvalidInput("geometry input is absent".into()))?;
            self.stages = Some((self.plan)(input)?);
        }
        let (stages, ledger) = (self.stages.as_mut().expect("planned above"), &mut self.ledger);
        if !self.announced && stages.is_whole_call() {
            self.announced = true;
            self.phase = RUNNING_PHASE;
            return Ok(None);
        }
        self.capture.with_kernel(|kernel| {
            ledger.open(kernel);
            stages.step(kernel, ledger)
        })
    }

    fn compute_step(&mut self, cx: &mut StepContext<'_>) -> Result<(), OperatorWorkFailure> {
        cx.consume_fuel(1);
        match self.stage() {
            Ok(output) => {
                self.result = output.map(|output| {
                    let receipt = output_receipt(&output);
                    (output, receipt)
                })
            }
            Err(error) => {
                let error = bounded(error);
                let (copied_bytes, retained_capacity_bytes) = match &error {
                    EvalError::MissingInput(key) | EvalError::InvalidInput(key) => (key.len(), key.capacity()),
                    _ => (0, 0),
                };
                self.receipt = RetainedCloneProgress { copied_items: 1, copied_bytes, retained_capacity_bytes, ..Default::default() };
                return Err(OperatorWorkFailure::debit_evaluation(error, self.receipt, cx));
            }
        }
        if self.result.is_some() {
            self.phase = "brep-output";
        }
        self.advanced(RetainedCloneProgress { copied_items: 1, ..Default::default() }, cx)?;
        let ahead = self.stages.as_ref().map_or(0, |stages| stages.remaining());
        self.total = self.total.max(self.units.saturating_add(ahead).saturating_add(1));
        Ok(())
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
            return Err(ValueError::invariant("finished geometry output was already moved").into());
        }
        if self.writer.is_some() {
            if let Some(dictionary) = self.write_step(cx)? {
                self.done = true;
                self.phase = "brep-done";
                return Ok((OperatorJobStep::Done(dictionary), self.receipt));
            }
        } else if let Some(receipt) = self.result.as_ref().map(|(_, receipt)| *receipt) {
            if receipt.fits(grant) {
                let (output, _) = self.result.take().ok_or_else(|| ValueError::invariant("geometry result is absent"))?;
                self.writer = Some(RetainedDictionaryInput::new(output));
                cx.consume_fuel(1);
                self.advanced(receipt, cx)?;
            }
        } else if grant.maximum_copy_bytes >= MAX_ERROR_BYTES && grant.maximum_capacity_bytes >= MAX_ERROR_BYTES {
            self.compute_step(cx)?;
        }
        Ok((OperatorJobStep::Working(self.progress()), self.receipt))
    }

    fn normal_step_progress(&self) -> RetainedCloneProgress {
        self.receipt
    }

    fn next_step_copy_byte_demand(&self) -> Result<usize, ValueError> {
        self.writer.as_ref().map_or_else(|| Ok(self.result.as_ref().map_or(MAX_ERROR_BYTES, |(_, receipt)| receipt.copied_bytes)), RetainedDictionaryInput::next_copy_byte_demand)
    }

    fn next_step_capacity_byte_demand(&self, copy: usize) -> Result<usize, ValueError> {
        self.writer.as_ref().map_or_else(|| Ok(self.result.as_ref().map_or(MAX_ERROR_BYTES, |(_, receipt)| receipt.retained_capacity_bytes)), |writer| writer.next_capacity_byte_demand(copy))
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
            self.phase = "brep-cancelled";
            if let Some(writer) = self.writer.as_mut() {
                writer.cancel();
            }
        }
    }

    fn next_close_copy_byte_demand(&self) -> Result<usize, ValueError> {
        if let Some(writer) = self.writer.as_ref() {
            writer.next_close_copy_byte_demand()
        } else if self.ledger.holds(!self.done) || self.input.is_some() {
            Ok(0)
        } else if !self.retirement.terminal_is_empty() {
            self.retirement.next_copy_byte_demand()
        } else {
            self.capture.next_close_copy_byte_demand()
        }
    }

    fn next_close_capacity_byte_demand(&self, copy: usize) -> Result<usize, ValueError> {
        if let Some(writer) = self.writer.as_ref() {
            writer.next_close_capacity_byte_demand(copy)
        } else if self.ledger.holds(!self.done) || self.input.is_some() {
            Ok(0)
        } else if !self.retirement.terminal_is_empty() {
            self.retirement.next_capacity_byte_demand(copy)
        } else {
            self.capture.next_close_capacity_byte_demand(copy)
        }
    }

    fn next_close_release_byte_demand(&self) -> Result<usize, ValueError> {
        if let Some(writer) = self.writer.as_ref() {
            writer.next_close_release_byte_demand()
        } else if self.ledger.holds(!self.done) || self.input.is_some() {
            Ok(0)
        } else if !self.retirement.terminal_is_empty() {
            self.retirement.next_release_byte_demand()
        } else {
            self.capture.next_close_release_byte_demand()
        }
    }

    fn next_close_depth_demand(&self) -> Result<usize, ValueError> {
        if let Some(writer) = self.writer.as_ref() {
            writer.next_close_depth_demand()
        } else if self.ledger.holds(!self.done) || self.input.is_some() {
            Ok(1)
        } else if !self.retirement.terminal_is_empty() {
            self.retirement.next_depth_demand()
        } else {
            self.capture.next_close_depth_demand()
        }
    }

    fn next_close_work_demand(&self, body: usize) -> Result<u64, ValueError> {
        if let Some(writer) = self.writer.as_ref() {
            writer.next_close_work_demand(body)
        } else if self.ledger.holds(!self.done) || self.input.is_some() {
            Ok(1)
        } else if !self.retirement.terminal_is_empty() {
            self.retirement.next_computational_work(body)
        } else {
            self.capture.next_close_work_demand(body)
        }
    }

    fn close_step(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> OriginalRetirementPoll {
        self.cancel();
        let grant = effect.grant();
        if let Some(writer) = self.writer.as_mut() {
            let poll = writer.close_step(grant.maximum_copy_bytes, effect);
            if writer.terminal_is_empty() {
                self.writer = None;
            }
            return unfinished(poll, true);
        }
        let abandoned = !self.done;
        if !self.ledger.holds(abandoned) && self.input.is_none() {
            if !self.retirement.terminal_is_empty() {
                let poll = self.retirement.close_step(grant.maximum_copy_bytes, effect);
                return unfinished(poll, !self.capture.terminal_is_empty());
            }
            return self.capture.close_original_step(effect);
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
                    if let Some(handle) = self.ledger.next(abandoned) {
                        if self.ledger.give_back(&self.capture, &handle).is_err() && !self.capture.is_closed() {
                            self.ledger.scratch.push(handle);
                        }
                    } else if let Some(input) = self.input.take() {
                        self.retirement = ValueRetirement::from_dictionary(input);
                        self.result = None;
                        self.stages = None;
                    }
                }
                RetainedCloneStep::Progress(RetainedCloneProgress { copied_items: usize::from(paid), ..Default::default() })
            })
        };
        RetainedWorkPoll::Complete(RetainedWorkOutcome { result: result.map_err(Into::into), work: effect.performed_work() - before })
    }

    fn terminal_is_empty(&self) -> bool {
        self.writer.is_none() && !self.ledger.holds(!self.done) && self.input.is_none() && self.retirement.terminal_is_empty() && self.capture.terminal_is_empty()
    }
}
