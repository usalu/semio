//! 🛟️ A certified (funded) route is only a faster road. What it cannot express runs as the operator itself computes it,
//! announced one turn ahead and cancellable until then, and only the operator's own refusal reaches the user. Any
//! extension opts in here; nothing here knows a domain.

use super::Registry;
use semio_framework_job::StepContext;
use semio_framework_value::{OriginalRetirementPoll, RetainedAllocationEffect, RetainedWorkOutcome, RetainedWorkPoll, RetirementDemand, RetirementPollExit, ValueError, ValueRefusalKind};
use semio_os_kernel_neural_engine_model::{ColdOwner, Dictionary, EvalError, Operator, OperatorJob, OperatorJobStep, OperatorPlanAdmission, OperatorProgress, OperatorWorkFailure, RUNNING_PHASE, RetainedCloneGrant, RetainedCloneProgress, RetainedCloneStep, ValueRetirement};

const CALL_BYTES: usize = 1024;

/// 🛣️ What the operator does itself once its certified route gives up.
pub enum DirectRoute {
    /// ☎️ One blocking [`Operator::evaluate`] call.
    Whole(Box<dyn Operator>),
    /// 🪜️ The operator's own stepped plan, taken from its [`Operator::step_plan`].
    Stepped(Box<dyn Operator>),
}

/// 📏️ The bytes a direct route adds to a plan admission, for an operator of `operator_bytes`.
pub fn direct_route_bytes(operator_bytes: usize) -> usize {
    size_of::<DirectJob>() + operator_bytes
}

fn unfunded(input: Dictionary) -> (EvalError, Dictionary) {
    (ValueError::literal(ValueRefusalKind::OwnershipLimit, "direct route admission is not funded").into(), input)
}

/// ☝️ Admits an operator without a certified route as one announced call of its `evaluate`.
pub fn admit_direct(operator: Box<dyn Operator>, input: Dictionary, grant: RetainedCloneGrant) -> Result<(OperatorPlanAdmission, RetainedCloneProgress), (EvalError, Dictionary)> {
    admit_route(DirectRoute::Whole(operator), input, grant)
}

/// 🛣️ Admits an operator without a certified route: its direct route, announced one turn ahead.
pub fn admit_route(route: DirectRoute, input: Dictionary, grant: RetainedCloneGrant) -> Result<(OperatorPlanAdmission, RetainedCloneProgress), (EvalError, Dictionary)> {
    let receipt = RetainedCloneProgress { copied_items: 1, retained_capacity_bytes: direct_route_bytes(route.operator_bytes()), ..Default::default() };
    if grant.maximum_depth == 0 || !receipt.fits(grant) {
        route.retire_cold();
        return Err(unfunded(input));
    }
    let mut job = DirectJob::new(Phase::Announce);
    job.route = Some(route);
    job.input = Some(input);
    Ok((OperatorPlanAdmission::Job(Box::new(job)), receipt))
}

/// 🛟️ Admits the certified job of `special` with `route` behind it: a refusal the job hands its input back for runs the route
/// instead. `operator_bytes` bounds the size of the operator `route` builds.
pub fn admit_with_direct_route(
    input: Dictionary,
    grant: RetainedCloneGrant,
    operator_bytes: usize,
    special: impl FnOnce(Dictionary, RetainedCloneGrant) -> Result<(OperatorPlanAdmission, RetainedCloneProgress), (EvalError, Dictionary)>,
    route: impl FnOnce() -> DirectRoute,
) -> Result<(OperatorPlanAdmission, RetainedCloneProgress), (EvalError, Dictionary)> {
    let extra = direct_route_bytes(operator_bytes);
    if grant.maximum_capacity_bytes < extra {
        return Err(unfunded(input));
    }
    let (admission, mut receipt) = special(input, RetainedCloneGrant { maximum_capacity_bytes: grant.maximum_capacity_bytes - extra, ..grant })?;
    let certified = match admission {
        OperatorPlanAdmission::Job(certified) => certified,
        other => return Ok((other, receipt)),
    };
    let route = route();
    receipt.retained_capacity_bytes += direct_route_bytes(route.operator_bytes());
    let mut job = DirectJob::new(Phase::Certified);
    job.special = Some(certified);
    job.route = Some(route);
    Ok((OperatorPlanAdmission::Job(Box::new(job)), receipt))
}

/// ⚖️ The law of the rule over one extension's registry: every implementation that would still evaluate inside a single
/// uninterruptible turn. A probe without capacity admits no job, so nothing has to be closed.
pub fn immediate_operators(registry: &Registry) -> Vec<String> {
    let probe = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 1 << 20, maximum_capacity_bytes: 0, maximum_release_bytes: 0, maximum_depth: 64 };
    registry
        .operator_infos()
        .filter(|info| {
            registry.operator(&info.id).is_some_and(|record| {
                record.implementations.iter().any(|implementation| match implementation.operator.step_plan(Dictionary::new(), probe) {
                    Ok((OperatorPlanAdmission::Immediate(input), _)) => {
                        drop(ColdOwner::new(input));
                        true
                    }
                    Ok((OperatorPlanAdmission::Pending(plan), _)) => {
                        drop(ColdOwner::new(plan.input));
                        false
                    }
                    Ok((OperatorPlanAdmission::Job(_), _)) => false,
                    Err((_, input)) => {
                        drop(ColdOwner::new(input));
                        false
                    }
                })
            })
        })
        .map(|info| info.id.clone())
        .collect()
}

impl DirectRoute {
    fn operator(&self) -> &dyn Operator {
        match self {
            Self::Whole(operator) | Self::Stepped(operator) => &**operator,
        }
    }

    fn operator_mut(&mut self) -> &mut dyn Operator {
        match self {
            Self::Whole(operator) | Self::Stepped(operator) => &mut **operator,
        }
    }

    fn operator_bytes(&self) -> usize {
        size_of_val(self.operator())
    }

    fn retire_cold(self) {
        match self {
            Self::Whole(operator) | Self::Stepped(operator) => operator.retire_cold(),
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Phase {
    Certified,
    Retiring,
    Announce,
    Call,
    Spent,
    Plan,
    Stepped,
}

struct DirectJob {
    special: Option<Box<dyn OperatorJob>>,
    steps: Option<Box<dyn OperatorJob>>,
    route: Option<DirectRoute>,
    input: Option<Dictionary>,
    output: Option<Dictionary>,
    values: ValueRetirement,
    held: Vec<String>,
    phase: Phase,
    receipt: RetainedCloneProgress,
    units: usize,
    cancelled: bool,
    done: bool,
}

fn paid(effect: &mut RetainedAllocationEffect<'_>, bytes: usize, act: impl FnOnce()) -> OriginalRetirementPoll {
    let grant = effect.grant();
    let before = effect.performed_work();
    let result = if grant.maximum_items == 0 || grant.maximum_release_bytes < bytes {
        Ok(RetainedCloneStep::Progress(Default::default()))
    } else {
        effect.performed(1).map(|admitted| {
            if admitted {
                act();
            }
            RetainedCloneStep::Progress(RetainedCloneProgress { copied_items: usize::from(admitted), released_bytes: if admitted { bytes } else { 0 }, ..Default::default() })
        })
    };
    RetainedWorkPoll::Complete(RetainedWorkOutcome { result: result.map_err(Into::into), work: effect.performed_work() - before })
}

fn close_job(slot: &mut Option<Box<dyn OperatorJob>>, effect: &mut RetainedAllocationEffect<'_>) -> OriginalRetirementPoll {
    match slot {
        Some(job) if job.terminal_is_empty() => {
            let bytes = size_of_val(&**job);
            paid(effect, bytes, || drop(slot.take()))
        }
        Some(job) => job.close_step(effect),
        None => RetainedWorkPoll::Complete(RetainedWorkOutcome { result: Ok(RetainedCloneStep::Complete(Default::default())), work: 0 }),
    }
}

fn job_close_demand(job: &dyn OperatorJob, copy: usize) -> Result<RetirementDemand, ValueError> {
    if job.terminal_is_empty() {
        return Ok(RetirementDemand { release_bytes: size_of_val(job), depth: 1, ..Default::default() });
    }
    Ok(RetirementDemand { copy_bytes: job.next_close_copy_byte_demand()?, capacity_bytes: job.next_close_capacity_byte_demand(copy)?, release_bytes: job.next_close_release_byte_demand()?, depth: job.next_close_depth_demand()?, ..Default::default() })
}

fn job_step_demand(job: &dyn OperatorJob, copy: usize) -> RetirementDemand {
    job.next_step_demand(copy)
        .or_else(|_| Ok::<_, ValueError>(RetirementDemand { copy_bytes: job.next_step_copy_byte_demand()?, capacity_bytes: job.next_step_capacity_byte_demand(copy)?, release_bytes: job.next_step_release_byte_demand()?, depth: job.next_step_depth_demand()?, ..Default::default() }))
        .unwrap_or(RetirementDemand { copy_bytes: CALL_BYTES, capacity_bytes: CALL_BYTES, depth: 1, ..Default::default() })
}

impl DirectJob {
    fn new(phase: Phase) -> Self {
        Self { special: None, steps: None, route: None, input: None, output: None, values: Default::default(), held: Vec::new(), phase, receipt: Default::default(), units: 0, cancelled: false, done: false }
    }

    fn working(&self) -> Result<(OperatorJobStep, RetainedCloneProgress), OperatorWorkFailure> {
        Ok((OperatorJobStep::Working(self.progress()), self.receipt))
    }

    fn certified(&mut self, cx: &mut StepContext<'_>) -> Result<(OperatorJobStep, RetainedCloneProgress), OperatorWorkFailure> {
        let special = self.special.as_mut().ok_or_else(|| ValueError::invariant("certified job is absent"))?;
        match special.step(cx) {
            Ok((step, receipt)) => {
                self.receipt = receipt;
                self.done = matches!(step, OperatorJobStep::Done(_));
                Ok((step, receipt))
            }
            Err(failure) => {
                self.receipt = failure.retained_progress();
                let Some(input) = special.surrender_input() else { return Err(failure) };
                self.units = special.progress().units_done;
                self.input = Some(input);
                self.phase = Phase::Retiring;
                self.working()
            }
        }
    }

    fn retiring(&mut self, cx: &mut StepContext<'_>, grant: RetainedCloneGrant) -> Result<(), OperatorWorkFailure> {
        if self.special.is_none() {
            self.phase = Phase::Announce;
            return Ok(());
        }
        let special = &mut self.special;
        let Some((poll, work)) = cx.with_original_effect(grant, |_, effect| close_job(special, effect))? else { return Ok(()) };
        cx.consume_work(work);
        if let RetainedWorkPoll::Complete(turn) = poll {
            self.receipt = turn.result.map_err(|failure| failure.into_value_error())?.progress();
        }
        cx.consume_retained(self.receipt)?;
        Ok(())
    }

    fn call(&mut self, cx: &mut StepContext<'_>) -> Result<(OperatorJobStep, RetainedCloneProgress), OperatorWorkFailure> {
        let (Some(route), Some(input)) = (&self.route, &self.input) else { return Err(ValueError::invariant("direct call lost its owners").into()) };
        cx.consume_fuel(1);
        self.phase = Phase::Spent;
        let (result, mut held) = route.operator().evaluate_held(input);
        match result {
            Ok(output) => {
                self.output = Some(output);
                self.held = held;
                self.units += 1;
                self.receipt = RetainedCloneProgress { copied_items: 1, ..Default::default() };
                cx.consume_retained(self.receipt)?;
                self.working()
            }
            Err(error) => {
                route.operator().release_held(&mut held);
                let (copied_bytes, retained_capacity_bytes) = match &error {
                    EvalError::MissingInput(text) | EvalError::InvalidInput(text) => (text.len(), text.capacity()),
                    _ => (0, 0),
                };
                self.receipt = RetainedCloneProgress { copied_items: 1, copied_bytes, retained_capacity_bytes, ..Default::default() };
                Err(OperatorWorkFailure::debit_evaluation(error, self.receipt, cx))
            }
        }
    }

    fn plan(&mut self, cx: &mut StepContext<'_>, grant: RetainedCloneGrant) -> Result<(), OperatorWorkFailure> {
        let route = self.route.as_ref().ok_or_else(|| ValueError::invariant("direct route is absent"))?;
        let input = self.input.take().ok_or_else(|| ValueError::invariant("direct input is absent"))?;
        match route.operator().step_plan(input, grant) {
            Ok((OperatorPlanAdmission::Job(job), receipt)) => {
                self.steps = Some(job);
                self.phase = Phase::Stepped;
                self.receipt = receipt;
            }
            Ok((OperatorPlanAdmission::Immediate(input), receipt)) => {
                self.input = Some(input);
                self.phase = Phase::Call;
                self.receipt = receipt;
            }
            Ok((OperatorPlanAdmission::Pending(pending), _)) => {
                self.input = Some(pending.input);
                return Err(ValueError::literal(ValueRefusalKind::UnsupportedOwner, "a direct route cannot wait on another extension").into());
            }
            Err((error, input)) => {
                self.input = Some(input);
                return Err(error.into());
            }
        }
        cx.consume_retained(self.receipt)?;
        Ok(())
    }

    fn step_demand(&self, copy: usize) -> Result<RetirementDemand, ValueError> {
        let idle = RetirementDemand { depth: 1, ..Default::default() };
        Ok(match (self.phase, &self.special, &self.steps) {
            (Phase::Certified, Some(job), _) => job_step_demand(&**job, copy),
            (Phase::Retiring, Some(job), _) => job_close_demand(&**job, copy)?,
            (Phase::Stepped, _, Some(job)) => job_step_demand(&**job, copy),
            (Phase::Call, _, _) => RetirementDemand { copy_bytes: CALL_BYTES, capacity_bytes: CALL_BYTES, depth: 1, ..Default::default() },
            (Phase::Plan, _, _) => match (&self.route, &self.input) {
                (Some(route), Some(input)) => {
                    let operator = route.operator();
                    RetirementDemand { copy_bytes: operator.next_plan_copy_byte_demand(input)?, capacity_bytes: operator.next_plan_capacity_byte_demand(input, copy)?, release_bytes: operator.next_plan_release_byte_demand(input)?, depth: operator.next_plan_depth_demand(input)?, ..Default::default() }
                }
                _ => idle,
            },
            _ => idle,
        })
    }

    fn close_demand(&self, copy: usize) -> Result<RetirementDemand, ValueError> {
        if let Some(job) = self.special.as_deref().or(self.steps.as_deref()) {
            return job_close_demand(job, copy);
        }
        if !self.held.is_empty() {
            return Ok(RetirementDemand { depth: 1, ..Default::default() });
        }
        if let Some(route) = &self.route {
            let operator = route.operator();
            if operator.retirement_is_empty() {
                return Ok(RetirementDemand { release_bytes: route.operator_bytes(), depth: 1, ..Default::default() });
            }
            return Ok(RetirementDemand { copy_bytes: operator.next_retire_copy_byte_demand()?, capacity_bytes: operator.next_retire_capacity_byte_demand(copy)?, release_bytes: operator.next_retire_release_byte_demand()?, depth: operator.next_retire_depth_demand()?, ..Default::default() });
        }
        if self.input.is_some() || self.output.is_some() && self.values.terminal_is_empty() {
            return Ok(RetirementDemand { depth: 1, ..Default::default() });
        }
        Ok(RetirementDemand { copy_bytes: self.values.next_copy_byte_demand()?, capacity_bytes: self.values.next_capacity_byte_demand(copy)?, release_bytes: self.values.next_release_byte_demand()?, depth: self.values.next_depth_demand()?, ..Default::default() })
    }

    fn close_owner(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> OriginalRetirementPoll {
        if self.special.is_some() {
            return close_job(&mut self.special, effect);
        }
        if self.steps.is_some() {
            return close_job(&mut self.steps, effect);
        }
        if let (false, Some(route)) = (self.held.is_empty(), &self.route) {
            let held = &mut self.held;
            return paid(effect, 0, || route.operator().release_held(held));
        }
        if let Some(route) = &mut self.route {
            if route.operator().retirement_is_empty() {
                let bytes = route.operator_bytes();
                return paid(effect, bytes, || self.route = None);
            }
            let before = effect.performed_work();
            let result = match route.operator_mut().retire_step(effect, &mut self.values) {
                Ok(step) => Ok(step),
                Err(RetirementPollExit::Pending(work)) => return RetainedWorkPoll::Pending { work },
                Err(RetirementPollExit::Failed(failure)) => Err(failure),
            };
            return RetainedWorkPoll::Complete(RetainedWorkOutcome { result, work: effect.performed_work() - before });
        }
        if self.input.is_some() {
            return paid(effect, 0, || self.values = self.input.take().map(ValueRetirement::from_dictionary).unwrap_or_default());
        }
        if self.output.is_some() && self.values.terminal_is_empty() {
            return paid(effect, 0, || self.values = self.output.take().map(ValueRetirement::from_dictionary).unwrap_or_default());
        }
        self.values.close_step(effect.grant().maximum_copy_bytes, effect)
    }
}

impl OperatorJob for DirectJob {
    fn step(&mut self, cx: &mut StepContext<'_>) -> Result<(OperatorJobStep, RetainedCloneProgress), OperatorWorkFailure> {
        self.receipt = Default::default();
        if cx.is_cancelled() {
            self.cancel();
        }
        if self.cancelled {
            return Ok((OperatorJobStep::Cancelled(self.progress()), self.receipt));
        }
        let grant = cx.retained_grant();
        if self.done || cx.should_yield() || grant.maximum_items == 0 || grant.maximum_depth == 0 {
            return self.working();
        }
        match self.phase {
            Phase::Certified => return self.certified(cx),
            Phase::Retiring => self.retiring(cx, grant)?,
            Phase::Announce => {
                self.phase = if matches!(self.route, Some(DirectRoute::Stepped(_))) { Phase::Plan } else { Phase::Call };
                self.units += 1;
                cx.consume_fuel(1);
            }
            Phase::Call if grant.maximum_copy_bytes >= CALL_BYTES && grant.maximum_capacity_bytes >= CALL_BYTES => return self.call(cx),
            Phase::Call => {}
            Phase::Spent => {
                if self.output.is_none() {
                    return Err(ValueError::invariant("the direct call already ran").into());
                }
                self.receipt = RetainedCloneProgress { copied_items: 1, ..Default::default() };
                cx.consume_retained(self.receipt)?;
                self.done = true;
                self.held.clear();
                let output = self.output.take().ok_or_else(|| ValueError::invariant("direct output is absent"))?;
                return Ok((OperatorJobStep::Done(output), self.receipt));
            }
            Phase::Plan => {
                let demand = self.step_demand(grant.maximum_copy_bytes)?;
                if grant.maximum_copy_bytes >= demand.copy_bytes && grant.maximum_capacity_bytes >= demand.capacity_bytes && grant.maximum_depth >= demand.depth {
                    self.plan(cx, grant)?;
                }
            }
            Phase::Stepped => {
                let job = self.steps.as_mut().ok_or_else(|| ValueError::invariant("direct steps are absent"))?;
                let (step, receipt) = job.step(cx).inspect_err(|failure| self.receipt = failure.retained_progress())?;
                self.receipt = receipt;
                self.done = matches!(step, OperatorJobStep::Done(_));
                return Ok(match step {
                    OperatorJobStep::Working(_) => (OperatorJobStep::Working(self.progress()), receipt),
                    step => (step, receipt),
                });
            }
        }
        self.working()
    }

    fn normal_step_progress(&self) -> RetainedCloneProgress {
        self.receipt
    }

    fn next_step_work_demand(&self, body: usize) -> Result<u64, ValueError> {
        match (self.phase, &self.special, &self.steps) {
            (Phase::Certified, Some(job), _) | (Phase::Stepped, _, Some(job)) => job.next_step_work_demand(body),
            _ => Ok(1),
        }
    }

    fn next_step_demand(&self, body: usize) -> Result<RetirementDemand, ValueError> {
        match (self.phase, &self.special) {
            (Phase::Certified, Some(job)) => job.next_step_demand(body),
            _ => self.step_demand(body),
        }
    }

    fn next_step_copy_byte_demand(&self) -> Result<usize, ValueError> {
        Ok(self.step_demand(0)?.copy_bytes)
    }

    fn next_step_capacity_byte_demand(&self, copy: usize) -> Result<usize, ValueError> {
        Ok(self.step_demand(copy)?.capacity_bytes)
    }

    fn next_step_release_byte_demand(&self) -> Result<usize, ValueError> {
        Ok(self.step_demand(0)?.release_bytes)
    }

    fn next_step_depth_demand(&self) -> Result<usize, ValueError> {
        Ok(self.step_demand(0)?.depth)
    }

    fn progress(&self) -> OperatorProgress {
        match (self.phase, &self.special, &self.steps) {
            (Phase::Certified, Some(job), _) => job.progress(),
            (Phase::Stepped, _, Some(job)) => {
                let steps = job.progress();
                OperatorProgress { units_done: self.units.saturating_add(steps.units_done), units_total: self.units.saturating_add(steps.units_total), phase: steps.phase }
            }
            _ => OperatorProgress { units_done: self.units, units_total: self.units + usize::from(!self.done), phase: if matches!(self.phase, Phase::Call | Phase::Spent) { RUNNING_PHASE } else { "direct-route" } },
        }
    }

    fn cancel(&mut self) {
        if !self.done {
            self.cancelled = true;
            for job in [&mut self.special, &mut self.steps].into_iter().flatten() {
                job.cancel();
            }
        }
    }

    fn next_close_copy_byte_demand(&self) -> Result<usize, ValueError> {
        Ok(self.close_demand(0)?.copy_bytes)
    }

    fn next_close_capacity_byte_demand(&self, copy: usize) -> Result<usize, ValueError> {
        Ok(self.close_demand(copy)?.capacity_bytes)
    }

    fn next_close_release_byte_demand(&self) -> Result<usize, ValueError> {
        Ok(self.close_demand(0)?.release_bytes)
    }

    fn next_close_depth_demand(&self) -> Result<usize, ValueError> {
        Ok(self.close_demand(0)?.depth)
    }

    fn next_close_work_demand(&self, body: usize) -> Result<u64, ValueError> {
        if let Some(job) = self.special.as_deref().or(self.steps.as_deref()) {
            return if job.terminal_is_empty() { Ok(1) } else { job.next_close_work_demand(body) };
        }
        if !self.held.is_empty() {
            return Ok(1);
        }
        match &self.route {
            Some(route) if !route.operator().retirement_is_empty() => route.operator().next_retire_work_demand(body),
            Some(_) => Ok(1),
            None if self.input.is_some() || self.output.is_some() && self.values.terminal_is_empty() => Ok(1),
            None => self.values.next_computational_work(body),
        }
    }

    fn close_step(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> OriginalRetirementPoll {
        self.cancel();
        let mut poll = self.close_owner(effect);
        if !self.terminal_is_empty() {
            if let RetainedWorkPoll::Complete(turn) = &mut poll {
                if let Ok(step) = &mut turn.result {
                    *step = RetainedCloneStep::Progress(step.progress());
                }
            }
        }
        poll
    }

    fn terminal_is_empty(&self) -> bool {
        self.special.is_none() && self.steps.is_none() && self.route.is_none() && self.input.is_none() && self.output.is_none() && self.values.terminal_is_empty()
    }
}
