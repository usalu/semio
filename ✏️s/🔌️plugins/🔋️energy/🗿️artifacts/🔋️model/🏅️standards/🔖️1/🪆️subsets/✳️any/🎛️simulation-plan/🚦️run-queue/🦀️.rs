//! 🚦️ The queue of parametric runs, event-sourced: every command method reads the state and answers with events,
//! [`RunQueue::apply`] alone changes it. A run counts only by the [`VariantTag`] its job recorded, so a run started by
//! hand never becomes an entry. At most one run is asked for at a time; `O` is what a finished run leaves behind.

use crate::variation::{Setting, MAXIMUM_AXES, MAXIMUM_RUNS};
use semio_framework_tool_run::ToolRunState;

/// 🏷️ Which queue, which continuation of it and which entry a published result belongs to; a normal run has none.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct VariantTag {
    pub queue: u64,
    pub round: u32,
    pub entry: u32,
}

/// 🏁️ Why a queue takes no further runs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum QueueEnd {
    Finished,
    Cancelled,
    /// 📝️ The document changed; the queue can be continued on the changed model or discarded.
    Superseded,
    BaselineFailed,
}

impl QueueEnd {
    pub const ALL: [Self; 4] = [Self::Finished, Self::Cancelled, Self::Superseded, Self::BaselineFailed];

    pub fn code(self) -> &'static str {
        match self {
            Self::Finished => "finished",
            Self::Cancelled => "cancelled",
            Self::Superseded => "superseded",
            Self::BaselineFailed => "baselineFailed",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RunFailure {
    Faulted,
    Unreadable,
    /// 🚪️ The start was asked for and no run ever appeared.
    Unstarted,
}

#[derive(Clone, Debug, PartialEq)]
pub enum RunStatus<O> {
    Waiting,
    Requested,
    Running { run: u64, completed: u64, total: Option<u64> },
    Done(O),
    Failed(RunFailure),
    Cancelled,
}

#[derive(Clone, Debug, PartialEq)]
pub enum QueueEvent<O> {
    Queued { plan: Vec<Vec<Setting>>, base_revision: [u8; 32], queue: u64 },
    Requested { index: usize },
    Dispatched { index: usize, attempt: u32 },
    Resumed { index: usize },
    Cancelled { index: usize },
    Bound { index: usize, run: u64 },
    Advanced { index: usize, completed: u64, total: Option<u64> },
    Completed { index: usize, outcome: O },
    Failed { index: usize, reason: RunFailure },
    Continued { base_revision: [u8; 32] },
    Discarded { queue: u64 },
    Ended { end: QueueEnd },
}

/// 👁️ A parametric run as a command saw it; `tag` is what its job recorded, `outcome` is present once a complete
/// run's results were read.
#[derive(Clone, Debug, PartialEq)]
pub struct Sighting<O> {
    pub run: u64,
    pub tag: Option<VariantTag>,
    pub state: ToolRunState,
    pub completed: u64,
    pub total: Option<u64>,
    pub outcome: Option<O>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum QueueRefusal {
    Busy,
    Empty,
    NotSuperseded,
    IdentityExhausted,
    RoundExhausted,
    PlanTooLarge,
}

fn plan_too_large(plan: &[Vec<Setting>]) -> bool {
    plan.len() > MAXIMUM_RUNS || plan.iter().any(|run| run.len() > MAXIMUM_AXES)
}

#[derive(Clone, Debug, PartialEq)]
pub struct RunQueue<O> {
    plan: Vec<Vec<Setting>>,
    runs: Vec<RunStatus<O>>,
    computed_on: Vec<[u8; 32]>,
    base_revision: [u8; 32],
    queue: u64,
    round: u32,
    attempts: u32,
    end: Option<QueueEnd>,
}

impl<O> Default for RunQueue<O> {
    fn default() -> Self {
        Self { plan: Vec::new(), runs: Vec::new(), computed_on: Vec::new(), base_revision: [0; 32], queue: 0, round: 0, attempts: 0, end: None }
    }
}

impl<O: Clone> RunQueue<O> {
    pub fn plan(&self) -> &[Vec<Setting>] {
        &self.plan
    }

    pub fn runs(&self) -> &[RunStatus<O>] {
        &self.runs
    }

    pub fn end(&self) -> Option<QueueEnd> {
        self.end
    }

    pub fn base_revision(&self) -> [u8; 32] {
        self.base_revision
    }

    /// 🔢️ The number of the latest queue; it outlives a discard so that no later queue repeats it.
    pub fn id(&self) -> u64 {
        self.queue
    }

    /// 💓️ Beats counted for the start that is wanted now.
    pub fn attempts(&self) -> u32 {
        self.attempts
    }

    pub fn active(&self) -> bool {
        !self.plan.is_empty() && self.end.is_none()
    }

    /// 🕰️ Whether the entry's figures were computed on an earlier model than the queue now runs on.
    pub fn stale(&self, index: usize) -> bool {
        matches!(self.runs.get(index), Some(RunStatus::Done(_))) && self.computed_on.get(index) != Some(&self.base_revision)
    }

    fn current(&self) -> Option<usize> {
        self.active().then(|| self.runs.iter().position(|run| matches!(run, RunStatus::Requested | RunStatus::Running { .. }))).flatten()
    }

    /// 🎫️ The tag the job of the current entry records, and the settings it applies.
    pub fn ticket(&self) -> Option<(VariantTag, &[Setting])> {
        self.current().map(|index| (VariantTag { queue: self.queue, round: self.round, entry: index as u32 }, self.plan[index].as_slice()))
    }

    /// 📨️ The run the driver has to start now.
    pub fn requested(&self) -> Option<usize> {
        self.current().filter(|index| matches!(self.runs[*index], RunStatus::Requested))
    }

    /// ⚙️ The tool run of the current entry, the one a cancel has to abort.
    pub fn running(&self) -> Option<u64> {
        match self.current().map(|index| &self.runs[index]) {
            Some(RunStatus::Running { run, .. }) => Some(*run),
            _ => None,
        }
    }

    /// 📶️ `(settled runs, all runs, share of the whole queue from 0 to 1)`.
    pub fn progress(&self) -> (usize, usize, f64) {
        let settled = self.runs.iter().filter(|run| matches!(run, RunStatus::Done(_) | RunStatus::Failed(_) | RunStatus::Cancelled)).count();
        let current = match self.current().map(|index| &self.runs[index]) {
            Some(RunStatus::Running { completed, total: Some(total), .. }) if *total > 0 => (*completed as f64 / *total as f64).min(1.0),
            _ => 0.0,
        };
        let share = if self.runs.is_empty() { 0.0 } else { (settled as f64 + current) / self.runs.len() as f64 };
        (settled, self.runs.len(), share)
    }

    pub fn start(&self, plan: Vec<Vec<Setting>>, base_revision: [u8; 32]) -> Result<Vec<QueueEvent<O>>, QueueRefusal> {
        if self.active() {
            return Err(QueueRefusal::Busy);
        }
        if plan.is_empty() {
            return Err(QueueRefusal::Empty);
        }
        if plan_too_large(&plan) {
            return Err(QueueRefusal::PlanTooLarge);
        }
        let queue = self.queue.checked_add(1).ok_or(QueueRefusal::IdentityExhausted)?;
        Ok(vec![QueueEvent::Queued { plan, base_revision, queue }, QueueEvent::Requested { index: 0 }])
    }

    /// 👁️ The events a sighting means; one without the tag of the current entry means none.
    pub fn observe(&self, seen: &Sighting<O>) -> Vec<QueueEvent<O>> {
        let Some(index) = self.current() else { return Vec::new() };
        if seen.tag != self.ticket().map(|(tag, _)| tag) {
            return Vec::new();
        }
        let mut events = Vec::new();
        let (completed, total) = match &self.runs[index] {
            RunStatus::Running { run, .. } if *run != seen.run => return events,
            RunStatus::Running { completed, total, .. } => (*completed, *total),
            _ => {
                events.push(QueueEvent::Bound { index, run: seen.run });
                (0, None)
            }
        };
        if (seen.completed, seen.total) != (completed, total) {
            events.push(QueueEvent::Advanced { index, completed: seen.completed, total: seen.total });
        }
        let settled = match seen.state {
            ToolRunState::Complete | ToolRunState::Finalizing | ToolRunState::Finalized => Some(match &seen.outcome {
                Some(outcome) => QueueEvent::Completed { index, outcome: outcome.clone() },
                None => QueueEvent::Failed { index, reason: RunFailure::Unreadable },
            }),
            ToolRunState::Faulted => Some(QueueEvent::Failed { index, reason: RunFailure::Faulted }),
            ToolRunState::Aborting | ToolRunState::Aborted => {
                events.push(QueueEvent::Ended { end: QueueEnd::Cancelled });
                None
            }
            ToolRunState::Starting | ToolRunState::Running | ToolRunState::Paused => None,
        };
        let Some(settled) = settled else { return events };
        let failed = matches!(settled, QueueEvent::Failed { .. });
        events.push(settled);
        events.push(self.after(index, failed));
        events
    }

    fn after(&self, index: usize, failed: bool) -> QueueEvent<O> {
        if index == 0 && failed {
            return QueueEvent::Ended { end: QueueEnd::BaselineFailed };
        }
        match (index + 1..self.runs.len()).find(|next| matches!(self.runs[*next], RunStatus::Waiting)) {
            Some(index) => QueueEvent::Requested { index },
            None => QueueEvent::Ended { end: QueueEnd::Finished },
        }
    }

    pub fn cancel(&self) -> Vec<QueueEvent<O>> {
        if self.active() {
            vec![QueueEvent::Ended { end: QueueEnd::Cancelled }]
        } else {
            Vec::new()
        }
    }

    /// ✂️ Cancels one entry and keeps the others; without the baseline nothing compares, so it cancels the queue.
    pub fn skip(&self, index: usize) -> Vec<QueueEvent<O>> {
        if !self.active() {
            return Vec::new();
        }
        match self.runs.get(index) {
            Some(RunStatus::Waiting | RunStatus::Requested | RunStatus::Running { .. }) if index == 0 => self.cancel(),
            Some(RunStatus::Waiting) => vec![QueueEvent::Cancelled { index }],
            Some(RunStatus::Requested | RunStatus::Running { .. }) => vec![QueueEvent::Cancelled { index }, self.after(index, false)],
            _ => Vec::new(),
        }
    }

    /// 📝️ Ends the queue before the next start once the document is no longer the one the queue runs on; the run in
    /// progress is left to finish.
    pub fn supersede(&self, current_revision: [u8; 32]) -> Vec<QueueEvent<O>> {
        if self.requested().is_some() && current_revision != self.base_revision {
            vec![QueueEvent::Ended { end: QueueEnd::Superseded }]
        } else {
            Vec::new()
        }
    }

    /// ⏭️ Goes on with the changed model: the baseline runs again, the entries not yet run follow, finished variants
    /// stay and count as computed on the earlier model.
    pub fn continue_with(&self, current_revision: [u8; 32]) -> Result<Vec<QueueEvent<O>>, QueueRefusal> {
        if self.end != Some(QueueEnd::Superseded) {
            return Err(QueueRefusal::NotSuperseded);
        }
        if self.round == u32::MAX {
            return Err(QueueRefusal::RoundExhausted);
        }
        Ok(vec![QueueEvent::Continued { base_revision: current_revision }, QueueEvent::Requested { index: 0 }])
    }

    /// 🗑️ Forgets a queue that has ended.
    pub fn discard(&self) -> Result<Vec<QueueEvent<O>>, QueueRefusal> {
        if self.active() {
            return Err(QueueRefusal::Busy);
        }
        Ok(vec![QueueEvent::Discarded { queue: self.queue }])
    }

    /// 💓️ One driver beat while a start is wanted: counts the attempt, or gives the entry up after `limit` beats.
    pub fn beat(&self, limit: u32) -> Vec<QueueEvent<O>> {
        let Some(index) = self.requested() else { return Vec::new() };
        if self.attempts < limit {
            vec![QueueEvent::Dispatched { index, attempt: self.attempts + 1 }]
        } else {
            vec![QueueEvent::Failed { index, reason: RunFailure::Unstarted }, self.after(index, true)]
        }
    }

    /// 🔁️ Asks again for the current entry of a queue whose driver stopped, e.g. after a reload; `seen_run` is the run
    /// of the current tag the view still shows.
    pub fn resume(&self, seen_run: Option<u64>) -> Vec<QueueEvent<O>> {
        match self.current().map(|index| (index, &self.runs[index])) {
            Some((_, RunStatus::Running { run, .. })) if seen_run == Some(*run) => Vec::new(),
            Some((index, _)) => vec![QueueEvent::Resumed { index }],
            None => Vec::new(),
        }
    }

    pub fn apply(&mut self, event: QueueEvent<O>) {
        match event {
            QueueEvent::Queued { plan, base_revision, queue } => {
                if plan.is_empty() || plan_too_large(&plan) { return; }
                *self = Self { runs: vec![RunStatus::Waiting; plan.len()], computed_on: vec![[0; 32]; plan.len()], plan, base_revision, queue, round: 0, attempts: 0, end: None };
            }
            QueueEvent::Requested { index } | QueueEvent::Resumed { index } => {
                self.attempts = 0;
                self.set(index, RunStatus::Requested);
            }
            QueueEvent::Dispatched { attempt, .. } => self.attempts = attempt,
            QueueEvent::Cancelled { index } => self.set(index, RunStatus::Cancelled),
            QueueEvent::Bound { index, run } => self.set(index, RunStatus::Running { run, completed: 0, total: None }),
            QueueEvent::Advanced { index, completed, total } => {
                if let Some(RunStatus::Running { completed: done, total: all, .. }) = self.runs.get_mut(index) {
                    (*done, *all) = (completed, total);
                }
            }
            QueueEvent::Completed { index, outcome } => {
                if let Some(revision) = self.computed_on.get_mut(index) {
                    *revision = self.base_revision;
                }
                self.set(index, RunStatus::Done(outcome));
            }
            QueueEvent::Failed { index, reason } => self.set(index, RunStatus::Failed(reason)),
            QueueEvent::Continued { base_revision } => {
                if let Some(round) = self.round.checked_add(1) {
                    (self.base_revision, self.round, self.end) = (base_revision, round, None);
                }
            }
            QueueEvent::Discarded { queue } => *self = Self { queue, ..Self::default() },
            QueueEvent::Ended { end } => {
                self.end = Some(end);
                for run in &mut self.runs {
                    if matches!(run, RunStatus::Requested | RunStatus::Running { .. }) {
                        *run = RunStatus::Waiting;
                    }
                }
            }
        }
    }

    fn set(&mut self, index: usize, status: RunStatus<O>) {
        if let Some(run) = self.runs.get_mut(index) {
            *run = status;
        }
    }
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
