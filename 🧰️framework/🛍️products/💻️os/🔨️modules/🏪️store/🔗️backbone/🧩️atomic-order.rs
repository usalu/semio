//! 🧩️ Reserves one authenticated atomic frame group in FIFO order.

use semio_os_spr::atomic_group::{AtomicBackboneKey, AtomicBackbonePart};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AtomicGroupRefusal { Busy, Invalid }

struct Reservation<S> { scope: S, key: AtomicBackboneKey, next: usize }

/// 🪢️ Tracks admission only; the verified receiver owns release and abort.
pub struct AtomicGroupOrder<S> { current: Option<Reservation<S>> }

impl<S> Default for AtomicGroupOrder<S> {
    fn default() -> Self { Self { current: None } }
}

impl<S: Eq> AtomicGroupOrder<S> {
    /// 🔎️ Checks without changing reservation, so a failed mailbox enqueue is retryable.
    pub fn check(&self, scope: &S, part: AtomicBackbonePart) -> Result<(), AtomicGroupRefusal> {
        if part.encode_header().is_err() { return Err(AtomicGroupRefusal::Invalid); }
        match &self.current {
            None if part.ordinal == 0 => Ok(()),
            None => Err(AtomicGroupRefusal::Invalid),
            Some(current) if &current.scope != scope || current.key != part.key => Err(AtomicGroupRefusal::Busy),
            Some(current) if current.next == usize::from(part.ordinal) => Ok(()),
            Some(_) => Err(AtomicGroupRefusal::Invalid),
        }
    }

    /// 📥️ Commits only after queue capacity and exact scope have been checked under the same lock.
    pub fn commit(&mut self, scope: S, part: AtomicBackbonePart) -> Result<(), AtomicGroupRefusal> {
        self.check(&scope, part)?;
        match &mut self.current {
            Some(current) => current.next += 1,
            None => self.current = Some(Reservation { scope, key: part.key, next: 1 }),
        }
        Ok(())
    }

    /// ✅️ Releases only the exact complete group after its receiver has taken custody.
    pub fn release(&mut self, scope: &S, key: AtomicBackboneKey) -> bool {
        if !self.current.as_ref().is_some_and(|current| &current.scope == scope && current.key == key && current.next == key.count()) { return false; }
        self.current = None;
        true
    }

    /// 🛑️ Releases a refused group only after its retained receiver has been retired.
    pub fn abort(&mut self, scope: &S, key: AtomicBackboneKey) -> bool {
        if !self.current.as_ref().is_some_and(|current| &current.scope == scope && current.key == key) { return false; }
        self.current = None;
        true
    }
}

/// 🪪️ Names the host-proven document actor and its live mounted port.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AtomicPortScope {
    pub document: String,
    pub actor_generation: u64,
    pub plugin: String,
    pub app: String,
    pub instance: u32,
    pub actor_uri: String,
    pub document_key: String,
    pub binding_generation: u64,
}

/// 📨️ Carries an original physical frame and any first-frame private source.
#[derive(Debug)]
pub struct AtomicMailboxFrame<C, S, R> {
    pub port: std::sync::Arc<AtomicPortScope>,
    pub catalog: Option<std::sync::Arc<C>>,
    pub source: Option<S>,
    pub allowed: Vec<R>,
    pub message: Vec<u8>,
}

/// 📏️ Bounds scope memory retained after a group frame leaves the queue.
pub const ATOMIC_MAILBOX_SCOPE_MAXIMUM_BYTES: usize = 8192;

impl<C, S, R> AtomicMailboxFrame<C, S, R> {
    /// 📏️ Checks the canonical physical wrapper, attachment position and bounded queue cost.
    pub fn part_and_cost(&self, catalog_bytes: usize, maximum: usize) -> Result<(AtomicBackbonePart, usize), AtomicFrameSendRefusal> {
        let start = super::parse_mutation_hot(&self.message).map_err(|_| AtomicFrameSendRefusal::Invalid)?;
        let (part, _) = AtomicBackbonePart::parse(&self.message[start..]).map_err(|_| AtomicFrameSendRefusal::Invalid)?;
        let attached = self.source.is_some();
        if (part.ordinal == 0 && (self.catalog.is_some() != attached || attached == self.allowed.is_empty())) || (part.ordinal != 0 && (attached || !self.allowed.is_empty())) { return Err(AtomicFrameSendRefusal::Invalid); }
        let scope = self.port.document.capacity().checked_add(self.port.plugin.capacity()).and_then(|n| n.checked_add(self.port.app.capacity())).and_then(|n| n.checked_add(self.port.actor_uri.capacity())).and_then(|n| n.checked_add(self.port.document_key.capacity())).and_then(|n| n.checked_add(catalog_bytes)).filter(|n| *n <= ATOMIC_MAILBOX_SCOPE_MAXIMUM_BYTES).ok_or(AtomicFrameSendRefusal::Invalid)?;
        let bytes = scope.checked_add(self.allowed.capacity().checked_mul(std::mem::size_of::<R>()).ok_or(AtomicFrameSendRefusal::Invalid)?).and_then(|n| n.checked_add(self.message.capacity())).and_then(|n| n.checked_add(128));
        let bytes = bytes.filter(|bytes| *bytes <= maximum).ok_or(AtomicFrameSendRefusal::Invalid)?;
        Ok((part, bytes))
    }
}

/// 🧮️ Keeps the group reservation dormant until the receiving owner is live.
pub struct AtomicMailboxReservation<S> { pub order: AtomicGroupOrder<S>, pub enabled: bool }
impl<S> Default for AtomicMailboxReservation<S> {
    fn default() -> Self { Self { order: AtomicGroupOrder::default(), enabled: false } }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AtomicFrameSendRefusal { Busy, Full, Bytes, Invalid, Stale, Closed }

#[derive(Debug)]
pub struct AtomicFrameSendError<C, S, R> {
    pub reason: AtomicFrameSendRefusal,
    pub frame: AtomicMailboxFrame<C, S, R>,
}

#[cfg(test)]
#[path = "🧪️atomic-order.rs"]
mod tests;
