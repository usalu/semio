//! 💼️ The jobs a guest spawns: framework-reserved history verbs, editor analyses, imports and every other
//! `Effect::SpawnJob`. The gateway cannot cross the job exports on the resident instance that holds the open document,
//! so it hands each job back with `Event::RunJob` and the guest steps it inside its own turns, committing the result
//! like any other edit. The host keeps progress, cancellation and the wall budget: it withdraws a job with
//! `Event::JobCompleted` and keeps turning the guest until the job is closed.

use super::*;
use semio_framework::kernel::{Effect, Event, RequestOutcome};

/// ⏱️ The longest the jobs of one call may run before the host withdraws them.
const SPAWNED_JOB_WALL_BUDGET: std::time::Duration = std::time::Duration::from_secs(600);
/// 🧯️ The time a guest has to close a withdrawn job before its instance counts as stuck.
const SPAWNED_JOB_WITHDRAWAL_BUDGET: std::time::Duration = std::time::Duration::from_secs(30);

/// 📨️ The jobs one call handed back to its guest and what is still owed about them.
#[derive(Default)]
pub(super) struct SpawnedJobs {
    owed: std::collections::VecDeque<Event>,
    open: Vec<u64>,
    deadline: Option<std::time::Instant>,
    withdrawn: Option<Fault>,
    refused: Option<Fault>,
    turns: u64,
}

impl SpawnedJobs {
    /// 🏃️ Whether a job is still open.
    pub(super) fn is_empty(&self) -> bool {
        self.open.is_empty() && self.owed.is_empty()
    }
}

fn host_completion(job: u64, fault: &Fault) -> Event {
    let fault = semio_framework::Fault::new(semio_framework::FaultOrigin::Os, semio_framework::FaultCode::new(fault.code.clone()), fault.message.clone());
    Event::JobCompleted { job, result: RequestOutcome::Err(store::pack_rt::encode_wire_value(&semio_framework_value::ToValue::to_value(&fault))) }
}

impl PluginArtifactChannel {
    /// 📥️ Remembers the jobs a turn spawned and withdraws the ones the guest itself cancelled.
    pub(super) fn note_jobs(&mut self, effect: &Effect) {
        match effect {
            Effect::SpawnJob { job, kind, input, .. } => {
                self.spawned_jobs.open.push(*job);
                self.spawned_jobs.owed.push_back(Event::RunJob { job: *job, kind: kind.clone(), input: input.clone() });
            }
            Effect::CancelJob { job } if self.spawned_jobs.open.contains(job) => {
                self.spawned_jobs.owed.push_back(host_completion(*job, &Fault { code: ACTIVATION_CANCELLED_FAULT_CODE.to_string(), message: "the guest cancelled its own job".to_string() }));
            }
            _ => {}
        }
    }

    /// 🚫️ Keeps the refusal a guest publishes about a job it ran, which answers no command of its own.
    pub(super) fn capture_job_refusal(&mut self, instance: u32, effect: &Effect) {
        if self.spawned_jobs.open.is_empty() {
            return;
        }
        let Some(payload) = shell_app_frame_payload(instance, effect) else { return };
        if let Ok(store::AppFrame::Error { fault, .. }) = semio_framework_async::poll::resolve_ready(store::decode_app_frame(payload)) {
            self.spawned_jobs.refused.get_or_insert_with(|| decode_guest_fault(&fault));
        }
    }

    /// 🫴️ Adds what the guest is owed about its jobs to `events` and answers the scope its next turn runs under: while a
    /// job is open a turn is never cut off by the caller's cancel, which withdraws the job between turns instead, so the
    /// guest and its document stay. A guest that does not close a withdrawn job in time is discarded with a typed fault.
    pub(super) fn owe_spawned_jobs(&mut self, instance: u32, events: &mut Vec<Event>, scope: &ActivationScope) -> Result<Option<ActivationScope>, Fault> {
        if self.spawned_jobs.is_empty() {
            return Ok(None);
        }
        let now = std::time::Instant::now();
        let deadline = *self.spawned_jobs.deadline.get_or_insert_with(|| scope.clamp_before(now + SPAWNED_JOB_WALL_BUDGET, std::time::Duration::ZERO));
        self.spawned_jobs.turns += 1;
        if self.spawned_jobs.withdrawn.is_none() {
            let turns = self.spawned_jobs.turns as f64;
            let stopped = scope.advance(ActivationPhase::ReadingDocument, turns / (turns + 64.0)).err().or_else(|| (now >= deadline).then(|| Self::budget_fault("the guest's job did not finish within")));
            if let Some(stopped) = stopped {
                let withdrawals: Vec<Event> = self.spawned_jobs.open.iter().map(|job| host_completion(*job, &stopped)).collect();
                self.spawned_jobs.owed.extend(withdrawals);
                self.spawned_jobs.withdrawn = Some(stopped);
                self.spawned_jobs.deadline = Some(now + SPAWNED_JOB_WITHDRAWAL_BUDGET);
            }
        } else if now >= deadline {
            self.discard_instance(instance);
            return Err(Fault { code: semio_os_mcp_port::channel_port::JOB_UNRUNNABLE_FAULT_CODE.to_string(), message: format!("guest instance {instance} did not close its withdrawn job and was discarded; the last saved document is unchanged") });
        }
        if !self.spawned_jobs.owed.is_empty() {
            if events.iter().all(|event| matches!(event, Event::Wake)) {
                events.clear();
            }
            events.extend(self.spawned_jobs.owed.drain(..));
        }
        Ok(Some(ActivationScope::detached()))
    }

    /// 🏁️ Closes the books once the guest is idle and nothing is left to deliver; answers the withdrawal or refusal the
    /// call ends with.
    pub(super) fn settle_spawned_jobs(&mut self, events: &[Event], idle: bool) -> Result<(), Fault> {
        if self.spawned_jobs.open.is_empty() || !idle || !self.spawned_jobs.owed.is_empty() || !events.iter().all(|event| matches!(event, Event::Wake)) {
            return Ok(());
        }
        let jobs = std::mem::take(&mut self.spawned_jobs);
        jobs.withdrawn.or(jobs.refused).map_or(Ok(()), Err)
    }
}
