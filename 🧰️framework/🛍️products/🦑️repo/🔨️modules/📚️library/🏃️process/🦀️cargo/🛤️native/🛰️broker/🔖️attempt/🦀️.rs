//! 🔖 The exact Cargo child attempt and read-only parent book fence held by one broker.

use super::peer::PeerProcess;
use semio_framework_process_identity::{OwnerObservation, ProcessTreeRelation, observe, process_tree_relation};
use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, AtomicU8, AtomicU64, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, Weak};

#[path = "🔌️growth.rs"]
pub mod growth;
#[path = "🌱️transfer.rs"]
pub(super) mod transfer;
#[path = "📡️wire.rs"]
pub(super) mod wire;

/// 📚 Authenticated parent grant identity and exact live ledger revision.
#[derive(Clone, Debug)]
pub struct ParentBook {
    pub grant: String,
    pub scope: Option<String>,
    pub holder: OwnerObservation,
    pub revision: u64,
}

/// 🔍 Repeats an independently authorized, read-only parent book observation.
pub type BookObserver = Arc<dyn Fn() -> Option<ParentBook> + Send + Sync>;

fn current_book(observer: &BookObserver) -> Option<ParentBook> {
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| observer())).ok().flatten()
}

impl ParentBook {
    fn accepts(&self, current: &Self) -> bool {
        self.grant == current.grant && self.scope == current.scope && self.revision <= current.revision && self.holder.pid == current.holder.pid && self.holder.start_ms == current.holder.start_ms && self.holder.boot_at_ms == current.holder.boot_at_ms
    }
}

pub(super) fn digest(value: &str) -> bool {
    value.len() == 64 && value.bytes().all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
}

type Withdrawal = Arc<dyn Fn() + Send + Sync>;

const RUNNING: u8 = 0;
const TEMPFAIL: u8 = 1;
const CLOSED: u8 = 2;

fn advance(revision: &AtomicU64, observed: u64) -> bool {
    observed >= revision.fetch_max(observed, Ordering::AcqRel)
}

struct IssuedUnit { peer: OwnerObservation, input: String, expected: String, available: bool, live: bool }

struct Record {
    sequence: u64,
    source: String,
    parent: ParentBook,
    read_book: BookObserver,
    root: Option<OwnerObservation>,
    detached: Option<(String, Withdrawal)>,
    settlement: Arc<AtomicU8>,
    revision: Arc<AtomicU64>,
    units: HashMap<u64, IssuedUnit>,
    funded: Option<(Option<OwnerObservation>, growth::ReleaseOnDrop)>,
}

impl Record {
    fn close(self) {
        if self.settlement.load(Ordering::Acquire) != TEMPFAIL {
            self.settlement.store(CLOSED, Ordering::Release);
            if let Some((_, withdraw)) = self.detached {
                withdraw();
            }
        }
    }
}

#[derive(Default)]
struct State {
    next: u64,
    active: Option<Record>,
}

#[derive(Default)]
struct Registry {
    state: Mutex<State>,
}

impl Drop for Registry {
    fn drop(&mut self) {
        let state = self.state.get_mut().unwrap_or_else(|error| error.into_inner());
        if let Some(row) = state.active.take() {
            row.close();
        }
    }
}

impl Registry {
    fn lock(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(|error| error.into_inner())
    }

    fn snapshot(&self, sequence: u64) -> Option<(ParentBook, BookObserver, Option<OwnerObservation>)> {
        let state = self.lock();
        let row = state.active.as_ref().filter(|row| row.sequence == sequence)?;
        Some((row.parent.clone(), row.read_book.clone(), row.root))
    }

    fn verify(&self, sequence: u64, inside: impl FnOnce(OwnerObservation) -> bool) -> Option<MutexGuard<'_, State>> {
        let (parent, read, root) = self.snapshot(sequence)?;
        let root = root?;
        if !inside(root) {
            return None;
        }
        let observed = current_book(&read).filter(|book| parent.accepts(book))?;
        let mut state = self.lock();
        let row = state.active.as_mut().filter(|row| row.sequence == sequence && row.root == Some(root))?;
        if !row.parent.accepts(&observed) || !advance(&row.revision, observed.revision) {
            return None;
        }
        Some(state)
    }
}

/// 🧭 One broker's in-process registry for exactly one owned Cargo attempt.
#[derive(Default)]
pub(super) struct Attempts {
    registry: Arc<Registry>,
}

impl Attempts {
    pub(super) fn has_live_funding(&self) -> bool {
        self.registry.lock().active.as_ref().is_some_and(|row| row.funded.is_some())
    }

    pub(super) fn reserve(&self, source_digest: &str, parent: ParentBook, current: BookObserver) -> Option<OwnedAttempt> {
        if !digest(source_digest) || parent.grant.is_empty() || parent.scope.as_ref().is_some_and(String::is_empty) {
            return None;
        }
        let parent = current_book(&current).filter(|observed| parent.accepts(observed))?;
        let mut state = self.registry.lock();
        if state.active.is_some() {
            return None;
        }
        state.next = state.next.checked_add(1)?;
        let sequence = state.next;
        let revision = Arc::new(AtomicU64::new(parent.revision));
        state.active = Some(Record { sequence, source: source_digest.to_owned(), parent, read_book: current, root: None, detached: None, settlement: Arc::new(AtomicU8::new(RUNNING)), revision, units: HashMap::new(), funded: None });
        Some(OwnedAttempt { registry: Arc::downgrade(&self.registry), sequence })
    }

    pub(super) fn owns(&self, attempt: &OwnedAttempt) -> bool {
        attempt.registry.ptr_eq(&Arc::downgrade(&self.registry)) && self.registry.lock().active.as_ref().is_some_and(|row| row.sequence == attempt.sequence)
    }

    pub(super) fn authorize(&self, frame: &wire::Frame, peer: PeerProcess) -> Option<AdmittedPeer> {
        let identity = peer.process();
        self.authorize_issued_with(frame, identity, move |root| peer.inside(root) && observe(identity.pid).is_some_and(|now| same_process(now, identity)))
    }

    fn authorize_issued_with(&self, frame: &wire::Frame, peer: OwnerObservation, inside: impl Fn(OwnerObservation) -> bool + Send + Sync + 'static) -> Option<AdmittedPeer> {
        if frame.op != wire::Operation::GrowthAttach { return None; }
        let mut state = self.registry.verify(frame.attempt, &inside)?;
        let row = state.active.as_mut().filter(|row| row.source == frame.source_digest)?;
        let unit = row.units.get_mut(&peer.pid)?;
        if !unit.available || !unit.live || !same_process(unit.peer, peer) || unit.input != frame.local_input_key { return None; }
        unit.available = false;
        let expected = unit.expected.clone();
        Some(AdmittedPeer { registry: Arc::downgrade(&self.registry), sequence: frame.attempt, source: frame.source_digest.clone(), input_digest: frame.local_input_key.clone(), inside: Box::new(inside), expected: Some(expected), unit: Some(peer), growth_started: AtomicBool::new(false) })
    }

    #[cfg(test)]
    fn authorize_with(&self, sequence: u64, source: &str, input_digest: &str, inside: impl Fn(OwnerObservation) -> bool + Send + Sync + 'static) -> Option<AdmittedPeer> {
        if !digest(input_digest) {
            return None;
        }
        let state = self.registry.verify(sequence, &inside)?;
        let source = state.active.as_ref().filter(|row| row.source == source)?.source.clone();
        Some(AdmittedPeer { registry: Arc::downgrade(&self.registry), sequence, source, input_digest: input_digest.to_owned(), inside: Box::new(inside), expected: None, unit: None, growth_started: AtomicBool::new(false) })
    }
}

/// 🪪 The attempt registration owned by the caller through child tree settlement.
fn same_process(a: OwnerObservation, b: OwnerObservation) -> bool { a.pid == b.pid && a.start_ms == b.start_ms && a.boot_at_ms == b.boot_at_ms }

pub struct OwnedAttempt {
    registry: Weak<Registry>,
    sequence: u64,
}

impl OwnedAttempt {
    /// 🎟️ Issues a one-use capability to the observed compiler child.
    pub fn issue_unit(&self, unit: OwnerObservation, input: &str, expected: String) -> Option<CompilerUnitCapability> {
        self.issue_unit_with(unit, input, expected, observe, move |root| process_tree_relation(unit, root) == Some(ProcessTreeRelation::Inside))
    }

    fn issue_unit_with(&self, unit: OwnerObservation, input: &str, expected: String, reobserve: impl FnOnce(u64) -> Option<OwnerObservation>, inside: impl FnOnce(OwnerObservation) -> bool) -> Option<CompilerUnitCapability> {
        if !digest(input) || expected.is_empty() { return None; }
        let registry = self.registry.upgrade()?;
        let mut state = registry.verify(self.sequence, |root| inside(root) && reobserve(unit.pid).is_some_and(|now| same_process(now, unit)))?;
        let row = state.active.as_mut()?;
        if row.units.contains_key(&unit.pid) { return None; }
        row.units.insert(unit.pid, IssuedUnit { peer: unit, input: input.to_owned(), expected, available: true, live: true });
        Some(CompilerUnitCapability { registry: self.registry.clone(), sequence: self.sequence, peer: unit, source: row.source.clone(), input: input.to_owned() })
    }

    pub fn sequence(&self) -> u64 {
        self.sequence
    }

    /// 🩹 Confirms the exact pure temporary refusal after the Cargo child tree has settled.
    pub fn finish_after_pure_growth_tempfail(self, input_digest: &str) -> bool {
        let Some(registry) = self.registry.upgrade() else {
            return false;
        };
        let Some((parent, read, Some(_))) = registry.snapshot(self.sequence) else {
            return false;
        };
        let Some(observed) = current_book(&read).filter(|book| parent.accepts(book)) else {
            return false;
        };
        let mut state = registry.lock();
        let Some(row) = state.active.as_mut().filter(|row| row.sequence == self.sequence) else {
            return false;
        };
        if !row.parent.accepts(&observed) || !row.detached.as_ref().is_some_and(|(key, _)| key == input_digest) || !advance(&row.revision, observed.revision) {
            return false;
        }
        row.settlement.store(TEMPFAIL, Ordering::Release);
        true
    }

    /// 🧬 Activates the reservation with the PID reported by the owned child handle.
    pub fn activate(&self, pid: u32) -> bool {
        let Some(root) = observe(u64::from(pid)) else {
            return false;
        };
        self.activate_with(root, |first, second| process_tree_relation(first, second) == Some(ProcessTreeRelation::Inside))
    }

    fn activate_with(&self, root: OwnerObservation, inside: impl FnOnce(OwnerObservation, OwnerObservation) -> bool) -> bool {
        let Some(registry) = self.registry.upgrade() else {
            return false;
        };
        let Some((parent, read, None)) = registry.snapshot(self.sequence) else {
            return false;
        };
        if !inside(root, parent.holder) {
            return false;
        }
        let Some(observed) = current_book(&read).filter(|book| parent.accepts(book)) else {
            return false;
        };
        let mut state = registry.lock();
        let Some(row) = state.active.as_mut().filter(|row| row.sequence == self.sequence && row.root.is_none()) else {
            return false;
        };
        if !row.parent.accepts(&observed) || !advance(&row.revision, observed.revision) {
            return false;
        }
        row.root = Some(root);
        true
    }
}

/// 🪪 Owns issuance until the exact wrapper connects or this capability is dropped.
pub struct CompilerUnitCapability { registry: Weak<Registry>, sequence: u64, peer: OwnerObservation, source: String, input: String }
impl CompilerUnitCapability {
    pub fn attempt(&self) -> u64 { self.sequence }
    pub fn source_digest(&self) -> &str { &self.source }
    pub fn local_input_key(&self) -> &str { &self.input }
}
impl Drop for CompilerUnitCapability {
    fn drop(&mut self) {
        if let Some(registry) = self.registry.upgrade() {
            let mut state = registry.lock();
            if let Some(unit) = state.active.as_mut().filter(|row| row.sequence == self.sequence).and_then(|row| row.units.get_mut(&self.peer.pid)) {
                if same_process(unit.peer, self.peer) { unit.available = false; unit.live = false; }
            }
        }
    }
}

impl Drop for OwnedAttempt {
    fn drop(&mut self) {
        let Some(registry) = self.registry.upgrade() else {
            return;
        };
        let withdrawn = {
            let mut state = registry.lock();
            if !state.active.as_ref().is_some_and(|row| row.sequence == self.sequence) {
                return;
            }
            state.active.take()
        };
        if let Some(row) = withdrawn {
            row.close();
        }
    }
}

pub(super) struct AdmittedPeer {
    registry: Weak<Registry>,
    sequence: u64,
    source: String,
    input_digest: String,
    inside: Box<dyn Fn(OwnerObservation) -> bool + Send + Sync>,
    expected: Option<String>,
    unit: Option<OwnerObservation>,
    growth_started: AtomicBool,
}

impl AdmittedPeer {
    fn verified<'a>(&self, registry: &'a Registry) -> Option<MutexGuard<'a, State>> {
        let state = registry.verify(self.sequence, &self.inside)?;
        if let Some(peer) = self.unit {
            let unit = state.active.as_ref()?.units.get(&peer.pid)?;
            if !unit.live || !same_process(unit.peer, peer) { return None; }
        }
        Some(state)
    }
    pub(super) fn current(&self) -> bool {
        self.registry.upgrade().is_some_and(|registry| self.verified(&registry).is_some())
    }
    pub(super) fn parent_fence(&self) -> Option<(ParentBook, BookObserver)> {
        let registry = self.registry.upgrade()?;
        let state = self.verified(&registry)?;
        let row = state.active.as_ref()?;
        let (parent, read, settlement, revision, owner) = (row.parent.clone(), row.read_book.clone(), row.settlement.clone(), row.revision.clone(), self.registry.clone());
        let initial = parent.clone();
        let checked = Arc::new(move || {
            if settlement.load(Ordering::Acquire) == CLOSED || owner.upgrade().is_none() { return None; }
            current_book(&read).filter(|book| initial.accepts(book) && advance(&revision, book.revision))
        });
        Some((parent, checked))
    }

    pub(super) fn begin_growth(&self) -> bool {
        !self.growth_started.swap(true, Ordering::AcqRel)
    }

    pub(super) fn release_funding(&self) {
        let Some(registry) = self.registry.upgrade() else { return };
        let funded = self.verified(&registry).and_then(|mut state| {
            let row = state.active.as_mut()?;
            let owner = row.funded.as_ref()?.0;
            if !match (owner, self.unit) { (Some(a), Some(b)) => same_process(a, b), (None, None) => true, _ => false } { return None; }
            row.funded.take()
        });
        drop(funded);
    }

    fn hold_funding(&self, funding: growth::ReleaseOnDrop) -> bool {
        let Some(registry) = self.registry.upgrade() else { return false };
        let Some(mut state) = self.verified(&registry) else { return false };
        let Some(row) = state.active.as_mut().filter(|row| row.funded.is_none() && row.settlement.load(Ordering::Acquire) == RUNNING) else { return false };
        row.funded = Some((self.unit, funding));
        true
    }

    pub(super) fn growth_frame(&self, op: &'static str) -> String {
        wire::acknowledge(op, self.sequence, &self.source, &self.input_digest)
    }

    pub(super) fn exchange(mut self, frame: &wire::Frame, connected: impl Fn() -> bool, mut send: impl FnMut(&str) -> bool, read: impl FnOnce() -> Option<String>) -> Option<(String, Self)> {
        if frame.op != wire::Operation::GrowthAttach || frame.attempt != self.sequence || frame.source_digest != self.source || frame.local_input_key != self.input_digest || !connected() || !self.current() { return None; }
        let expected = self.expected.take()?;
        let ack = format!(r#"{{"v":1,"op":"growth-attached","attempt":{},"sourceDigest":"{}","localInputKey":"{}"}}"#, self.sequence, self.source, self.input_digest);
        if !send(&ack) { return None; }
        let line = read()?;
        if line != format!("{}\n", expected) || !connected() || !self.current() { return None; }
        Some((line, self))
    }
    /// 🔐 Consumes at most one explicit detach per Cargo attempt, before the connection leaves.
    pub(super) fn detach<T>(&self, sequence: u64, source: &str, input_digest: &str, gone: &AtomicBool, transfer: impl FnOnce() -> Option<(T, Withdrawal)>) -> Option<Handoff<T>> {
        if sequence != self.sequence || source != self.source || input_digest != self.input_digest {
            return None;
        }
        let registry = self.registry.upgrade()?;
        let mut state = self.verified(&registry)?;
        let row = state.active.as_mut()?;
        if row.detached.is_some() || gone.load(Ordering::Acquire) || row.settlement.load(Ordering::Acquire) != RUNNING {
            return None;
        }
        let (carried, withdraw) = transfer()?;
        row.detached = Some((input_digest.to_owned(), withdraw.clone()));
        Some(Handoff {
            registry: self.registry.clone(),
            sequence,
            source: self.source.clone(),
            input_digest: self.input_digest.clone(),
            parent: row.parent.clone(),
            read_book: row.read_book.clone(),
            settlement: row.settlement.clone(),
            revision: row.revision.clone(),
            withdraw,
            carried,
        })
    }

    pub(super) fn with_carried<T, R>(&self, handoff: &Handoff<T>, claim: impl FnOnce(&T) -> R) -> Option<R> {
        if self.sequence <= handoff.sequence || self.source != handoff.source || self.input_digest != handoff.input_digest || !self.registry.ptr_eq(&handoff.registry) || !handoff.ready_to_resume() {
            return None;
        }
        let registry = self.registry.upgrade()?;
        let state = self.verified(&registry)?;
        let row = state.active.as_ref()?;
        if !handoff.parent.accepts(&row.parent) || row.revision.load(Ordering::Acquire) < handoff.revision.load(Ordering::Acquire) {
            return None;
        }
        Some(claim(&handoff.carried))
    }
}

pub(super) struct Handoff<T> {
    registry: Weak<Registry>,
    sequence: u64,
    source: String,
    input_digest: String,
    parent: ParentBook,
    read_book: BookObserver,
    settlement: Arc<AtomicU8>,
    revision: Arc<AtomicU64>,
    withdraw: Withdrawal,
    carried: T,
}

impl<T> Handoff<T> {
    pub(super) fn ready_to_resume(&self) -> bool {
        if self.settlement.load(Ordering::Acquire) != TEMPFAIL {
            return false;
        }
        let current = self.registry.upgrade().is_some() && current_book(&self.read_book).is_some_and(|book| self.parent.accepts(&book) && advance(&self.revision, book.revision));
        if !current {
            self.settlement.store(CLOSED, Ordering::Release);
            (self.withdraw)();
        }
        current
    }
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
