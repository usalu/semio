//! 🤝️ Exact binding between a tool run and one already admitted shared worker.

use super::ToolRunIdentity;

/// 🧿️ One physical worker at the exact source generation it was admitted to serve.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SharedWorkIdentity {
    pub app_instance_id: u32,
    pub base_revision: [u8; 32],
    pub generation: u64,
    pub worker_id: u64,
}

/// 📬️ An observer accepts only fresh messages from its original run and worker.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SharedWorkSubscription {
    run: ToolRunIdentity,
    worker: SharedWorkIdentity,
    sequence: Option<u64>,
    terminal: bool,
    detached: bool,
}

impl SharedWorkSubscription {
    /// 🎟️ Binds only a worker belonging to the run's instance and committed base.
    pub fn bind(run: ToolRunIdentity, worker: SharedWorkIdentity) -> Option<Self> {
        (run.id.app_instance_id == worker.app_instance_id && run.base_revision == worker.base_revision)
            .then_some(Self { run, worker, sequence: None, terminal: false, detached: false })
    }

    /// 📈️ Accepts strictly newer progress or one terminal message for the exact binding.
    pub fn accept(&mut self, run: ToolRunIdentity, worker: SharedWorkIdentity, sequence: u64, terminal: bool) -> bool {
        if self.detached || self.terminal || self.run != run || self.worker != worker || self.sequence.is_some_and(|last| sequence <= last) { return false; }
        self.sequence = Some(sequence);
        self.terminal = terminal;
        true
    }

    /// ✂️ Detaches only this observer; the worker owner decides whether other consumers remain.
    pub fn detach(&mut self) -> bool {
        if self.detached { return false; }
        self.detached = true;
        true
    }

    /// 🔒️ Indicates that this observer can no longer accept a worker message.
    pub fn is_closed(&self) -> bool { self.detached || self.terminal }
}

/// 🏁️ Physical worker outcome visible to one subscriber.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SharedWorkStatus { Running, Complete, Cancelled, Failed }

/// 📊️ One bounded observation; result payloads remain with the physical worker owner.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SharedWorkUpdate {
    pub sequence: u64,
    pub stage: u16,
    pub completed: u64,
    pub total: Option<u64>,
    pub status: SharedWorkStatus,
    pub reason: Option<u16>,
}

/// 📬️ One coalescing inline slot. Its owner synchronizes access and wake-up.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SharedWorkMailbox {
    subscription: SharedWorkSubscription,
    pending: Option<SharedWorkUpdate>,
}

impl SharedWorkMailbox {
    /// 🎟️ Starts a mailbox only for the run's exact instance and source.
    pub fn bind(run: ToolRunIdentity, worker: SharedWorkIdentity) -> Option<Self> {
        Some(Self { subscription: SharedWorkSubscription::bind(run, worker)?, pending: None })
    }

    /// 📈️ Replaces an unconsumed progress update with the latest exact worker observation.
    pub fn publish(&mut self, run: ToolRunIdentity, worker: SharedWorkIdentity, update: SharedWorkUpdate) -> bool {
        if !self.subscription.accept(run, worker, update.sequence, update.status != SharedWorkStatus::Running) { return false; }
        self.pending = Some(update);
        true
    }

    /// 👁️ Borrows the pending observation without consuming it.
    pub fn pending(&self) -> Option<SharedWorkUpdate> { self.pending }

    /// 📥️ Transfers the one latest observation to its subscriber.
    pub fn take(&mut self) -> Option<SharedWorkUpdate> { self.pending.take() }

    /// ✂️ Clears and detaches only this subscriber.
    pub fn detach(&mut self) -> bool { self.pending = None; self.subscription.detach() }

    /// 🔒️ Indicates that no further messages can arrive for this subscriber.
    pub fn is_closed(&self) -> bool { self.subscription.is_closed() }
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::ToolRunId;

    #[test]
    fn subscription_binds_only_the_exact_instance_and_revision() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!("🧪️tests/🧫️fixtures/🔣️.json")).unwrap();
        for row in fixture["cases"].as_array().unwrap() {
            let run = ToolRunIdentity::new(ToolRunId { app_instance_id: row["runInstance"].as_u64().unwrap() as u32, run: 1 }, [row["runRevision"].as_u64().unwrap() as u8; 32]);
            let worker = SharedWorkIdentity { app_instance_id: row["workerInstance"].as_u64().unwrap() as u32, base_revision: [row["workerRevision"].as_u64().unwrap() as u8; 32], generation: 3, worker_id: 9 };
            assert_eq!(SharedWorkSubscription::bind(run, worker).is_some(), row["expected"].as_bool().unwrap(), "{}", row["id"]);
        }
    }

    #[test]
    fn mailbox_coalesces_progress_and_delivers_terminal_once() {
        let run = ToolRunIdentity::new(ToolRunId { app_instance_id: 7, run: 2 }, [19; 32]);
        let worker = SharedWorkIdentity { app_instance_id: 7, base_revision: [19; 32], generation: 3, worker_id: 9 };
        let mut mailbox = SharedWorkMailbox::bind(run, worker).unwrap();
        let progress = SharedWorkUpdate { sequence: 1, stage: 2, completed: 3, total: Some(5), status: SharedWorkStatus::Running, reason: None };
        let terminal = SharedWorkUpdate { sequence: 2, completed: 5, status: SharedWorkStatus::Complete, ..progress };
        assert!(mailbox.publish(run, worker, progress));
        assert!(mailbox.publish(run, worker, terminal));
        assert!(!mailbox.publish(run, worker, SharedWorkUpdate { sequence: 3, ..progress }));
        assert_eq!(mailbox.take(), Some(terminal));
        assert_eq!(mailbox.take(), None);
        assert!(mailbox.is_closed());
        assert!(mailbox.detach());
    }
    #[test]
    fn stale_progress_and_detached_or_terminal_observers_are_refused() {
        let run = ToolRunIdentity::new(ToolRunId { app_instance_id: 7, run: 2 }, [19; 32]);
        let worker = SharedWorkIdentity { app_instance_id: 7, base_revision: [19; 32], generation: 3, worker_id: 9 };
        let mut observer = SharedWorkSubscription::bind(run, worker).unwrap();
        assert!(!observer.accept(run.next_generation(), worker, 1, false));
        assert!(!observer.accept(run, SharedWorkIdentity { worker_id: 10, ..worker }, 1, false));
        assert!(observer.accept(run, worker, 1, false));
        assert!(!observer.accept(run, worker, 1, false));
        assert!(observer.accept(run, worker, 2, true));
        assert!(observer.is_closed());
        assert!(!observer.accept(run, worker, 3, false));
        assert!(observer.detach());
        assert!(!observer.detach());
    }
}
