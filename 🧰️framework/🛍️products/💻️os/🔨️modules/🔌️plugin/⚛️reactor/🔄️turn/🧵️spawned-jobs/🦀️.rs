//! 🧵️ The spawned jobs a host handed back with `Event::RunJob`: the reactor steps them inside its own turns over the same
//! `💼️jobs` registry the job exports use, one job at a time in arrival order, and settles each through the same door as a
//! host-run job, `Event::JobCompleted`. See [`super`].

use super::*;
use semio_framework::kernel::{OriginalJobSource, RequestOutcome};
use semio_plugin_reactor_app::PluginApp;
use semio_plugin_reactor_jobs::{JobStep, abi, close_job};
use semio_plugin_reactor_lifecycle::life_instance_registry::PluginRuntime;
use semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority;

/// 🧮️ Most handed-back jobs one actor queues.
pub(super) const SPAWNED_JOB_SLOTS: usize = 64;
/// ⏱️ The executing time after which a turn's job slice hands the rest of the turn back.
const SPAWNED_JOB_SLICE_US: u64 = 4_000;

/// ⚖️ How much of one turn the queued jobs may take.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum SpawnedJobShare {
    /// 🐾️ One step, taken ahead of the turn's event and commands so that neither can starve the queue.
    Step,
    /// 🍰️ Steps while they make progress, up to half of the turn's remaining fuel and retained items.
    Slice,
}

enum SpawnedJobStage {
    Admitting(Option<OriginalJobSource>),
    Running,
    Closing(Vec<u8>),
}

struct SpawnedJob {
    job: u64,
    stage: SpawnedJobStage,
    withdrawn: Option<RequestOutcome>,
    patience: semio_framework_job::TurnPatience,
    observed: u64,
}

semio_plugin_abi::component_persistent_local! {
    static SPAWNED_JOBS: RefCell<std::collections::VecDeque<SpawnedJob>> = const { RefCell::new(std::collections::VecDeque::new()) };
    static SPAWNED_JOB_TURN: Cell<u64> = const { Cell::new(0) };
}

/// 🕰️ Opens one reactor turn for the patience of the queued jobs, however often the turn steps them.
pub(super) fn open_spawned_job_turn() {
    SPAWNED_JOB_TURN.with(|turn| turn.set(turn.get().wrapping_add(1)));
}

/// 🚱️ Ends a job whose next unit no whole turn can fund, or that no turn moved for the whole idle limit. A job that moved any
/// stock or fuel is slow, never stuck. A close that is stuck too answers its caller and leaves the owner retained.
fn refuse_stuck_job(queued: &mut SpawnedJob, moved: bool, offered: bool, cx: &semio_framework_job::StepContext<'_>) -> Option<RequestOutcome> {
    if moved {
        queued.patience.observe(true);
        return None;
    }
    let turn = SPAWNED_JOB_TURN.with(Cell::get);
    if !offered || queued.observed == turn {
        return None;
    }
    queued.observed = turn;
    let idle = queued.patience.observe(false);
    let demand = semio_plugin_reactor_jobs::job_pending_demands(queued.job, cx).unwrap_or_default();
    let semio_framework_job::TurnVerdict::Failed(refusal) = semio_framework_job::turn_verdict(demand, cx.original_turn_ceiling().0, idle) else { return None };
    let fault = semio_plugin_actor_host::encode_fault_pack(&refusal.fault(&format!("job {}", queued.job)));
    match &mut queued.stage {
        SpawnedJobStage::Admitting(source) => {
            source.take();
            Some(RequestOutcome::Err(fault))
        }
        SpawnedJobStage::Running => {
            queued.stage = SpawnedJobStage::Closing(fault);
            queued.patience = Default::default();
            None
        }
        SpawnedJobStage::Closing(first) => Some(RequestOutcome::Err(std::mem::take(first))),
    }
}

fn job_fault_bytes(code: &'static str, message: String) -> Vec<u8> {
    semio_plugin_actor_host::encode_fault_pack(&semio_framework::Fault::new(semio_framework::FaultOrigin::Framework, semio_framework::FaultCode::new(code), message))
}

/// 📥️ Queues one handed-back job; a full queue answers the refusal it settles with.
pub(super) fn queue_spawned_job(job: u64, kind: String, input: Vec<u8>) -> Option<RequestOutcome> {
    SPAWNED_JOBS.with(|jobs| {
        let mut jobs = jobs.borrow_mut();
        if jobs.len() >= SPAWNED_JOB_SLOTS {
            return Some(RequestOutcome::Err(job_fault_bytes("job.queue-full", format!("job {job} of kind `{kind}` found {SPAWNED_JOB_SLOTS} jobs queued ahead of it"))));
        }
        jobs.push_back(SpawnedJob { job, stage: SpawnedJobStage::Admitting(Some(OriginalJobSource { job, kind, input: Some(input), checkpoint: None })), withdrawn: None, patience: Default::default(), observed: 0 });
        None
    })
}

/// 🛑️ Records the host's completion of a queued job, which the job settles with once it is cancelled and closed; a job
/// this actor does not queue hands its completion back.
pub(super) fn withdraw_spawned_job(job: u64, result: RequestOutcome) -> Option<RequestOutcome> {
    SPAWNED_JOBS.with(|jobs| match jobs.borrow_mut().iter_mut().find(|queued| queued.job == job) {
        Some(queued) => {
            queued.withdrawn = Some(result);
            None
        }
        None => Some(result),
    })
}

/// 🏃️ Whether any handed-back job still owes a turn.
pub(super) fn spawned_jobs_pending() -> bool {
    SPAWNED_JOBS.with(|jobs| !jobs.borrow().is_empty())
}

fn step_front_job(cx: &mut semio_framework_job::StepContext<'_>) -> Option<(u64, RequestOutcome)> {
    SPAWNED_JOBS.with(|jobs| {
        let mut jobs = jobs.borrow_mut();
        let front = jobs.front_mut()?;
        let job = front.job;
        let withdrawn = front.withdrawn.is_some();
        let before = (cx.fuel_remaining(), cx.retained_progress());
        let offered = !cx.should_yield() && cx.retained_grant().maximum_items > 0;
        let settled = match &mut front.stage {
            SpawnedJobStage::Admitting(source) if withdrawn => {
                source.take();
                Some(RequestOutcome::Err(Vec::new()))
            }
            SpawnedJobStage::Admitting(source) => match abi::start(source, cx) {
                Ok(true) => {
                    front.stage = SpawnedJobStage::Running;
                    None
                }
                Ok(false) => None,
                Err(error) => Some(RequestOutcome::Err(job_fault_bytes("job.refused", format!("job {job} was not admitted: {error:?}")))),
            },
            SpawnedJobStage::Running => {
                let cancelling = if withdrawn { abi::cancel(job, cx).map(|_| ()) } else { Ok(()) };
                match cancelling.map_err(Into::into).and_then(|()| abi::step(job, cx)) {
                    Ok(None | Some(JobStep::Running(_))) => None,
                    Ok(Some(JobStep::Done(output))) => Some(RequestOutcome::Ok(output)),
                    Ok(Some(JobStep::Failed(error))) => Some(RequestOutcome::Err(error)),
                    Err(error) => {
                        let error: semio_framework_job::OriginalTurnFailure = error;
                        front.stage = SpawnedJobStage::Closing(job_fault_bytes("job.failed", format!("job {job} could not be stepped: {error:?}")));
                        None
                    }
                }
            }
            SpawnedJobStage::Closing(fault) => match close_job(job, cx) {
                Ok(false) => None,
                Ok(true) | Err(_) => Some(RequestOutcome::Err(std::mem::take(fault))),
            },
        };
        let moved = (cx.fuel_remaining(), cx.retained_progress()) != before;
        let settled = settled.or_else(|| refuse_stuck_job(front, moved, offered, cx))?;
        let queued = jobs.pop_front()?;
        Some((job, queued.withdrawn.unwrap_or(settled)))
    })
}

/// 🍰️ Steps the queued jobs within `share` of this turn until one of them ends: its completion, or `None` once the share
/// is spent, a step made no progress or nothing is queued.
fn slice_spawned_jobs(share: SpawnedJobShare, floor: (u64, usize), started: Option<u64>, cx: &mut semio_framework_job::StepContext<'_>) -> Option<(u64, RequestOutcome)> {
    while spawned_jobs_pending() && !cx.is_cancelled() && !cx.should_yield() {
        let before = (cx.fuel_remaining(), cx.retained_progress());
        let settled = step_front_job(cx);
        if settled.is_some() {
            return settled;
        }
        let moved = (cx.fuel_remaining(), cx.retained_progress()) != before;
        let sliced = started.zip(guest_turn_executing_us()).is_some_and(|(start, now)| now.saturating_sub(start) >= SPAWNED_JOB_SLICE_US);
        if share == SpawnedJobShare::Step || !moved || sliced || cx.fuel_remaining() < floor.0 || cx.retained_grant().maximum_items < floor.1 {
            break;
        }
    }
    None
}

/// 🧱️ What a turn's job share leaves to the rest of the turn: half of its remaining fuel and retained items.
fn spawned_job_floor(cx: &semio_framework_job::StepContext<'_>) -> (u64, usize) {
    (cx.fuel_remaining() / 2, cx.retained_grant().maximum_items / 2)
}

/// ▶️ Steps the oldest handed-back jobs within `share` and settles every job that ends.
pub(super) async fn drive_spawned_jobs<PA: PluginApp>(runtime: &PluginRuntime<PA>, share: SpawnedJobShare, dirty: &mut DirtyPollOwners, effects: &mut Vec<Effect>, identity: &mut EntityIdentityAuthority<'_>, cx: &mut semio_framework_job::StepContext<'_>) -> Result<(), semio_framework_job::OriginalTurnFailure> {
    let floor = spawned_job_floor(cx);
    let started = guest_turn_executing_us();
    while let Some((job, outcome)) = slice_spawned_jobs(share, floor, started, cx) {
        job_completed_event(runtime, job, outcome, dirty, effects, identity, cx).await?;
        if share == SpawnedJobShare::Step {
            break;
        }
    }
    Ok(())
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
