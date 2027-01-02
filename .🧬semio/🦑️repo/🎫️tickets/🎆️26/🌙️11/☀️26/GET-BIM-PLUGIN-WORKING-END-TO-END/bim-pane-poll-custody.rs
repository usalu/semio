/// 🧷️ A bounded UTF-8 address held without a heap allocation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PanePollText { bytes: [u8; 256], len: u16 }

impl PanePollText {
    /// 📏️ Captures a nonempty address within the shared wire byte limit.
    pub fn capture(value: &str) -> Option<Self> {
        if value.is_empty() || value.len() > 256 { return None; }
        let mut bytes = [0; 256];
        bytes[..value.len()].copy_from_slice(value.as_bytes());
        Some(Self { bytes, len: value.len() as u16 })
    }

    /// 🔤️ Borrows the validated original UTF-8 address.
    pub fn as_str(&self) -> Option<&str> { std::str::from_utf8(&self.bytes[..usize::from(self.len)]).ok() }
}

/// 🪪️ The guest lifetime of the Worker-owned actor.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PanePollOwner { pub activation: u64, pub instance: u32, pub guest: u64 }

/// 🚦️ Lifecycle facts exclude the pre-close gesture event.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PanePollKind { CommittedMount, Retired }

/// 📬️ An exact fixed-size transition retained across scheduler turns.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PanePollFact { pub owner: PanePollOwner, pub sequence: u64, pub epoch: u64, pub window: PanePollText, pub kind_id: PanePollText, pub kind: PanePollKind }

/// ⏳️ Fenced is local and is not a terminal applied receipt.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PanePollState { Pending, Fenced, Rejected }

/// 🧾️ Admission distinguishes retries, conflicting tuples and a retired owner.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PanePollAdmission { Enqueued, Retry(PanePollState), Busy, Conflict, Foreign, Invalid }

/// 🗃️ One fixed owned slot retains its exact fact, including a rejected terminal, until owner retirement.
#[derive(Default)]
pub struct PanePollCustody { held: Option<(PanePollFact, PanePollState)> }

impl PanePollCustody {
    /// 🛂️ Admits a new owner-bound fact or recognizes an exact retry without replacing custody.
    pub fn offer(&mut self, live: PanePollOwner, fact: PanePollFact) -> PanePollAdmission {
        if live != fact.owner { return PanePollAdmission::Foreign; }
        if live.activation == 0 || live.guest == 0 || fact.sequence == 0 || fact.epoch == 0 { return PanePollAdmission::Invalid; }
        match self.held {
            None if fact.kind == PanePollKind::CommittedMount && fact.sequence == 1 => { self.held = Some((fact, PanePollState::Pending)); PanePollAdmission::Enqueued }
            None => PanePollAdmission::Invalid,
            Some((prior, state)) if prior == fact => PanePollAdmission::Retry(state),
            Some((prior, _)) if prior.owner == fact.owner && prior.window != fact.window => PanePollAdmission::Busy,
            Some(_) => PanePollAdmission::Conflict,
        }
    }

    /// 📍️ Borrows the one retained transition while its owner is current.
    pub fn pending(&self, live: PanePollOwner) -> Option<&PanePollFact> {
        self.held.as_ref().and_then(|(fact, state)| (fact.owner == live && *state == PanePollState::Pending).then_some(fact))
    }

    /// 🧱️ Records only a local fence or refusal for the exact pending fact; it cannot issue applied.
    pub fn record(&mut self, live: PanePollOwner, fact: &PanePollFact, result: PanePollState) -> bool {
        if result == PanePollState::Pending { return false; }
        let Some((held, state)) = self.held.as_mut() else { return false };
        if held.owner != live || *held != *fact || *state != PanePollState::Pending { return false; }
        *state = result;
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn owner() -> PanePollOwner { PanePollOwner { activation: 7, instance: 3, guest: 9 } }
    fn fact() -> PanePollFact { PanePollFact { owner: owner(), sequence: 1, epoch: 1, window: PanePollText::capture("p").unwrap(), kind_id: PanePollText::capture("plan").unwrap(), kind: PanePollKind::CommittedMount } }
    #[test] fn exact_retry_and_foreign_owner() { let mut q=PanePollCustody::default(); let f=fact(); assert_eq!(q.offer(owner(),f),PanePollAdmission::Enqueued);assert_eq!(q.offer(owner(),f),PanePollAdmission::Retry(PanePollState::Pending));let foreign=PanePollOwner { guest: 10, ..owner() };assert_eq!(q.offer(foreign,f),PanePollAdmission::Foreign);assert!(!q.record(foreign,&f,PanePollState::Fenced));assert_eq!(q.pending(owner()),Some(&f)); }
    #[test] fn fenced_never_grants_terminal_or_successor() { let mut q=PanePollCustody::default();let f=fact();assert_eq!(q.offer(owner(),f),PanePollAdmission::Enqueued);assert!(q.record(owner(),&f,PanePollState::Fenced));assert_eq!(q.offer(owner(),f),PanePollAdmission::Retry(PanePollState::Fenced));let next=PanePollFact {sequence:2,kind:PanePollKind::Retired,..f};assert_eq!(q.offer(owner(),next),PanePollAdmission::Conflict);assert!(!q.record(owner(),&f,PanePollState::Rejected)); }
    #[test] fn rejection_is_sticky_and_other_pane_waits() {let mut q=PanePollCustody::default();let f=fact();assert_eq!(q.offer(owner(),f),PanePollAdmission::Enqueued);let other=PanePollFact{window:PanePollText::capture("q").unwrap(),..f};assert_eq!(q.offer(owner(),other),PanePollAdmission::Busy);assert!(q.record(owner(),&f,PanePollState::Rejected));assert_eq!(q.offer(owner(),f),PanePollAdmission::Retry(PanePollState::Rejected));}
    #[test] fn lengths_and_invalid_inputs() {assert!(PanePollText::capture("").is_none());assert!(PanePollText::capture(&"x".repeat(257)).is_none());let mut q=PanePollCustody::default();let f=PanePollFact{epoch:0,..fact()};assert_eq!(q.offer(owner(),f),PanePollAdmission::Invalid);}
}
