//! 🚚️ Drives one operator of a registry through its retained job the way a host does: admission, stepped turns with
//! monotone progress, then close. Shared by the extension tests that compare the retained with the direct road.

use neural_engine::retirement::cold_effect;
use neural_engine::{ColdOwner, Dictionary, OperatorJob, OperatorJobStep, OperatorPlanAdmission, OperatorPlanCursor, OperatorPlanStep, OperatorWorkFailure, Registry};
use semio_framework_value::{RetainedCloneGrant, RetainedWorkPoll};
use semio_plugin::app::OriginalFixtureCaller;
use std::time::{Duration, Instant};

/// 🏦️ A grant no case can exhaust.
pub const STOCK: RetainedCloneGrant = RetainedCloneGrant { maximum_items: 1 << 24, maximum_copy_bytes: 1 << 30, maximum_capacity_bytes: 1 << 30, maximum_release_bytes: 1 << 30, maximum_depth: 4096 };
/// 🔁️ Turns after which a job counts as stuck.
pub const LIMIT: usize = 1 << 24;

pub fn admit(registry: &Registry, operator: &str, input: Dictionary) -> Result<Option<Box<dyn OperatorJob>>, String> {
    let mut input = Some(input);
    let mut cursor = OperatorPlanCursor::new();
    for _ in 0..LIMIT {
        let step = registry.dispatch_job(operator, &mut input, &mut cursor, STOCK).map_err(|error| {
            drop(input.take().map(ColdOwner::new));
            error.to_string()
        })?;
        match step {
            OperatorPlanStep::Working => {}
            OperatorPlanStep::Admitted(OperatorPlanAdmission::Job(job)) => return Ok(Some(job)),
            OperatorPlanStep::Admitted(OperatorPlanAdmission::Immediate(input)) => {
                drop(ColdOwner::new(input));
                return Ok(None);
            }
            _ => panic!("{operator} is pending"),
        }
    }
    panic!("{operator} never admitted a plan")
}

pub fn step(job: &mut dyn OperatorJob, caller: &mut OriginalFixtureCaller) -> Result<OperatorJobStep, String> {
    caller
        .host_turn(|cx| {
            Ok(job.step(cx).map(|(step, _)| step).map_err(|failure| match failure {
                OperatorWorkFailure::Evaluation { primary, .. } => primary.to_string(),
                original => format!("{original:?}"),
            }))
        })
        .unwrap()
}

pub fn close(job: &mut dyn OperatorJob) {
    for _ in 0..LIMIT {
        if job.terminal_is_empty() {
            return;
        }
        let poll = cold_effect(STOCK, |effect| job.close_step(effect)).unwrap();
        assert!(matches!(poll, RetainedWorkPoll::Complete(ref turn) if turn.result.is_ok()), "close refused");
    }
    panic!("the job kept owners")
}

pub struct Driven {
    pub output: Result<ColdOwner<Dictionary>, String>,
    pub steps: usize,
    pub longest: Duration,
}

pub fn drive(job: &mut dyn OperatorJob, caller: &mut OriginalFixtureCaller) -> Driven {
    let (mut steps, mut longest, mut before) = (0, Duration::ZERO, 0);
    loop {
        let started = Instant::now();
        let result = step(job, caller);
        longest = longest.max(started.elapsed());
        steps += 1;
        assert!(steps < LIMIT, "the job never finished");
        match result {
            Ok(OperatorJobStep::Working(progress)) => {
                assert!(progress.units_done >= before && progress.units_total > progress.units_done);
                before = progress.units_done;
            }
            Ok(OperatorJobStep::Done(output)) => return Driven { output: Ok(ColdOwner::new(output)), steps, longest },
            Ok(OperatorJobStep::Cancelled(_)) => panic!("cancelled without a request"),
            Err(failure) => return Driven { output: Err(failure), steps, longest },
        }
    }
}

/// ⚖️ One row of a table: the retained road answers, or refuses, exactly like the direct call.
pub fn assert_direct_equals_retained(registry: &Registry, caller: &mut OriginalFixtureCaller, operator: &str, input: impl Fn() -> Dictionary) {
    let direct = registry.dispatch_cold(operator, input()).map_err(|error| error.to_string());
    let retained = match admit(registry, operator, input()) {
        Ok(Some(mut job)) => {
            let driven = drive(job.as_mut(), caller);
            close(job.as_mut());
            driven.output
        }
        Ok(None) => panic!("{operator} still answers inside the asking turn"),
        Err(failure) => Err(failure),
    };
    match (&direct, &retained) {
        (Ok(direct), Ok(retained)) => assert_eq!(**direct, **retained, "{operator}"),
        (Err(direct), Err(retained)) => assert_eq!(direct, retained, "{operator}"),
        _ => panic!("{operator}: direct {} and retained {} disagree", if direct.is_ok() { "answers" } else { "refuses" }, if retained.is_ok() { "answers" } else { "refuses" }),
    }
}
