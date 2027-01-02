use super::pane_poll_custody::{PanePollFact, PanePollKind, PanePollOwner, PanePollText};

/// 🛤️ Admission for a transition on one independently owned pane.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum LifecycleAdmission {
    Started,
    Pending,
    Applied,
    Rejected,
    Foreign,
    OutOfOrder,
}

#[derive(Clone, Copy)]
enum Phase {
    Vacant,
    Mounting { epoch: u64, fenced: bool },
    Mounted { epoch: u64 },
    Retiring { epoch: u64, fenced: bool },
    Retired { sequence: u64, epoch: u64 },
    Rejected { sequence: u64, epoch: u64, kind: PanePollKind },
}

/// 🧮 An issued native owner that must explicitly return its contribution to the pane drain.
#[must_use]
pub(super) struct PaneWork {
    owner: PanePollOwner,
    window: PanePollText,
    kind_id: PanePollText,
    partition_generation: std::num::NonZeroU64,
    epoch: u64,
}

/// 🪪️ A pane owner retains its route and the latest lifecycle decision across scheduler turns.
pub(super) struct PaneLifecycleOwner {
    owner: PanePollOwner,
    window: PanePollText,
    kind_id: PanePollText,
    phase: Phase,
    partition_generation: std::num::NonZeroU64,
    outstanding: u32,
}

impl PaneLifecycleOwner {
    /// 🧭 Binds the pane to identities supplied by the owning instance and pane registry.
    pub(super) fn for_owned_window(owner: PanePollOwner, window: PanePollText, kind_id: PanePollText, partition_generation: std::num::NonZeroU64) -> Self {
        Self { owner, window, kind_id, phase: Phase::Vacant, partition_generation, outstanding: 0 }
    }

    fn owns(&self, live: PanePollOwner, fact: &PanePollFact) -> bool {
        live == self.owner && live.activation != 0 && live.guest != 0 &&
            fact.owner == self.owner && fact.window == self.window && fact.kind_id == self.kind_id
    }

    /// 🚥 Admits the next exact transition, revoking render admission as retirement starts.
    pub(super) fn offer(&mut self, live: PanePollOwner, fact: &PanePollFact) -> LifecycleAdmission {
        use LifecycleAdmission::*;
        use PanePollKind::*;
        if !self.owns(live, fact) {
            return Foreign;
        }
        let next = match (self.phase, fact.kind) {
            (Phase::Vacant, CommittedMount) if fact.sequence == 1 && fact.epoch == 1 =>
                Phase::Mounting { epoch: fact.epoch, fenced: false },
            (Phase::Retired { sequence, .. }, CommittedMount)
                if sequence.checked_add(1) == Some(fact.sequence) && fact.epoch == fact.sequence =>
                Phase::Mounting { epoch: fact.epoch, fenced: false },
            (Phase::Mounted { epoch }, Retired)
                if fact.epoch == epoch && epoch.checked_add(1) == Some(fact.sequence) =>
                Phase::Retiring { epoch, fenced: false },
            (Phase::Mounting { epoch, .. }, CommittedMount)
                if fact.epoch == epoch && fact.sequence == epoch => return Pending,
            (Phase::Mounted { epoch }, CommittedMount)
                if fact.epoch == epoch && fact.sequence == epoch => return Applied,
            (Phase::Retiring { epoch, .. }, Retired)
                if fact.epoch == epoch && epoch.checked_add(1) == Some(fact.sequence) => return Pending,
            (Phase::Retired { sequence, epoch }, Retired)
                if fact.sequence == sequence && fact.epoch == epoch => return Applied,
            (Phase::Rejected { sequence, epoch, kind }, _)
                if fact.sequence == sequence && fact.epoch == epoch && fact.kind == kind => return Rejected,
            _ => return OutOfOrder,
        };
        self.phase = next;
        Started
    }

    /// 🧱 Records the owning scheduler's fence without issuing a terminal settlement.
    pub(super) fn record_fence(&mut self, live: PanePollOwner, fact: &PanePollFact) -> bool {
        if !self.owns(live, fact) {
            return false;
        }
        self.phase = match (self.phase, fact.kind) {
            (Phase::Mounting { epoch, fenced: false }, PanePollKind::CommittedMount)
                if fact.epoch == epoch && fact.sequence == epoch =>
                Phase::Mounting { epoch, fenced: true },
            (Phase::Retiring { epoch, fenced: false }, PanePollKind::Retired)
                if fact.epoch == epoch && epoch.checked_add(1) == Some(fact.sequence) =>
                Phase::Retiring { epoch, fenced: true },
            _ => return false,
        };
        true
    }

    /// 📌 Records mount completion after the same pane's fence and authenticated binding.
    pub(super) fn record_mount(&mut self, live: PanePollOwner, fact: &PanePollFact) -> bool {
        if !self.owns(live, fact) {
            return false;
        }
        let Phase::Mounting { epoch, fenced: true } = self.phase else {
            return false;
        };
        if fact.kind != PanePollKind::CommittedMount || fact.epoch != epoch || fact.sequence != epoch {
            return false;
        }
        self.phase = Phase::Mounted { epoch };
        true
    }

    /// 🧹 Records completed retirement after the same pane's fence and funded drain.
    pub(super) fn record_drain(&mut self, live: PanePollOwner, fact: &PanePollFact) -> bool {
        if !self.owns(live, fact) {
            return false;
        }
        let Phase::Retiring { epoch, fenced: true } = self.phase else {
            return false;
        };
        if self.outstanding != 0 || fact.kind != PanePollKind::Retired || fact.epoch != epoch ||
            epoch.checked_add(1) != Some(fact.sequence) {
            return false;
        }
        self.phase = Phase::Retired { sequence: fact.sequence, epoch };
        true
    }

    /// 🛑 Seals the pending transition after an owning scheduler refusal.
    pub(super) fn record_refusal(&mut self, live: PanePollOwner, fact: &PanePollFact) -> bool {
        if !self.owns(live, fact) {
            return false;
        }
        let exact_pending = match (self.phase, fact.kind) {
            (Phase::Mounting { epoch, .. }, PanePollKind::CommittedMount) =>
                fact.epoch == epoch && fact.sequence == epoch,
            (Phase::Retiring { epoch, .. }, PanePollKind::Retired) =>
                fact.epoch == epoch && epoch.checked_add(1) == Some(fact.sequence),
            _ => false,
        };
        if !exact_pending {
            return false;
        }
        self.phase = Phase::Rejected { sequence: fact.sequence, epoch: fact.epoch, kind: fact.kind };
        true
    }

    /// 🧾 Issues one obligation while the exact mount is admitting pane work.
    pub(super) fn admit_work(&mut self, live: PanePollOwner, fact: &PanePollFact) -> Option<PaneWork> {
        if !self.allows_refresh(live, fact) {
            return None;
        }
        self.outstanding = self.outstanding.checked_add(1)?;
        Some(PaneWork {
            owner: self.owner, window: self.window, kind_id: self.kind_id,
            partition_generation: self.partition_generation, epoch: fact.epoch,
        })
    }

    /// ↩️ Returns a completed obligation to the issuing pane and generation.
    pub(super) fn return_work(&mut self, work: PaneWork) -> Result<(), PaneWork> {
        let own_epoch = match self.phase {
            Phase::Mounted { epoch } | Phase::Retiring { epoch, .. } => Some(epoch),
            Phase::Rejected { epoch, kind: PanePollKind::Retired, .. } => Some(epoch),
            _ => None,
        };
        if work.owner != self.owner || work.window != self.window || work.kind_id != self.kind_id ||
            work.partition_generation != self.partition_generation || own_epoch != Some(work.epoch) ||
            self.outstanding == 0 {
            return Err(work);
        }
        self.outstanding -= 1;
        Ok(())
    }

    /// 🎟️ Allows a refresh only for the exact mounted pane on the current lifetime.
    pub(super) fn allows_refresh(&self, live: PanePollOwner, fact: &PanePollFact) -> bool {
        self.owns(live, fact) && fact.kind == PanePollKind::CommittedMount &&
            matches!(self.phase, Phase::Mounted { epoch } if fact.epoch == epoch && fact.sequence == epoch)
    }
}
