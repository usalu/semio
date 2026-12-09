//! 🔒️ The parent mapping admission of native storage: the namespace guard every read of a parent's descendant binding DATA and every mapping transaction passes. Many shared readers share one parent concurrently, one exclusive writer excludes them, owner slots are bounded and handed out in arrival order, and a transaction is a value: an operation can only run while its guard is alive, so a read after release is refused by the type system instead of by ambient frames. The grant itself is a `Leases` port: `Local` serves one process, the kernel lease of the repository serves many.
//! @see ../🧬️schema/🔣️.json (MappingProtocol)

use serde_json::Value;
use std::collections::VecDeque;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Condvar, Mutex};
use std::time::{Duration, Instant};

fn protocol() -> Value { serde_json::from_str::<Value>(include_str!("../🧬️schema/🔣️.json")).expect("storage schema")["definitions"]["MappingProtocol"]["const"].clone() }

/// 🔢️ The finite bounds of the mapping protocol.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Limits { pub owners: usize, pub pending: usize, pub descendants: usize }

/// 📜️ The bounds declared by the schema.
pub fn limits() -> Limits { let value = protocol(); let read = |key: &str| value[key].as_u64().unwrap_or(1) as usize; Limits { owners: read("maximumOwners"), pending: read("maximumPending"), descendants: read("maximumDescendants") } }

/// 🏷️ The lease resource name of the mapping of one root.
pub fn resource(root: &str) -> String { format!("{}:{root}", protocol()["resource"].as_str().unwrap_or("native-storage-mapping")) }

/// 🧷️ The exact physical binding of a parent mapping.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Binding { pub root: String, pub identity: String, pub lease_directory: String }

impl Binding {
    fn admit(&self) -> Result<(), String> {
        if !std::path::Path::new(&self.root).is_absolute() || !std::path::Path::new(&self.lease_directory).is_absolute() || self.identity.is_empty() || self.identity.len() > 4096 { return Err("Exact finite physical mapping binding required".to_owned()); }
        Ok(())
    }
}

/// 🔐️ One held lease; dropping it releases the grant.
pub trait Lease: Send + Sync {}

/// 🔌️ The grant of a mapping lease; blocks until it is granted or `cancelled` says stop.
pub trait Leases: Send + Sync {
    fn acquire(&self, resource: &str, exclusive: bool, cancelled: &dyn Fn() -> bool) -> Result<Box<dyn Lease>, String>;
}

#[derive(Default)]
struct Room { readers: usize, writer: bool, writers_waiting: usize }

/// 🏠️ An in-process reader/writer grant: writers are not starved by a stream of readers.
#[derive(Default)]
pub struct Local { rooms: Mutex<std::collections::HashMap<String, Arc<(Mutex<Room>, Condvar)>>> }

struct Held { room: Arc<(Mutex<Room>, Condvar)>, exclusive: bool }

impl Lease for Held {}

impl Drop for Held {
    fn drop(&mut self) {
        let mut room = self.room.0.lock().unwrap();
        if self.exclusive { room.writer = false; } else { room.readers -= 1; }
        self.room.1.notify_all();
    }
}

impl Leases for Local {
    fn acquire(&self, resource: &str, exclusive: bool, cancelled: &dyn Fn() -> bool) -> Result<Box<dyn Lease>, String> {
        let room = self.rooms.lock().unwrap().entry(resource.to_owned()).or_default().clone();
        let mut state = room.0.lock().unwrap();
        if exclusive { state.writers_waiting += 1; }
        loop {
            if cancelled() { if exclusive { state.writers_waiting -= 1; } room.1.notify_all(); return Err("cancelled".to_owned()); }
            let free = if exclusive { !state.writer && state.readers == 0 } else { !state.writer && state.writers_waiting == 0 };
            if free { break; }
            state = room.1.wait_timeout(state, Duration::from_millis(20)).unwrap().0;
        }
        if exclusive { state.writers_waiting -= 1; state.writer = true; } else { state.readers += 1; }
        drop(state);
        Ok(Box::new(Held { room, exclusive }))
    }
}

struct Registered(semio_framework_process_lease_transaction::Lease);

impl Lease for Registered {}

/// 🔐️ The grant of the shared TypeScript and Rust lease registry: one SQLite rollback-mode database per resource under the lease directory, held through SQLite's own byte-range locks, so a TypeScript holder and a Rust holder exclude each other and a dead holder is taken over at once. Retried every 20 ms so cancellation is honoured.
pub struct Registry { directory: std::path::PathBuf }

impl Registry {
    pub fn new(directory: &std::path::Path) -> Result<Self, String> {
        if !directory.is_absolute() { return Err("Exact finite physical mapping binding required".to_owned()); }
        std::fs::create_dir_all(directory).map_err(|error| error.to_string())?;
        Ok(Self { directory: directory.to_path_buf() })
    }
}

impl Leases for Registry {
    fn acquire(&self, resource: &str, exclusive: bool, cancelled: &dyn Fn() -> bool) -> Result<Box<dyn Lease>, String> {
        use semio_framework_process_lease_transaction::{Lease as Held, LeaseTransactionError as Refused};
        loop {
            match Held::try_acquire(&self.directory, resource, exclusive, cancelled) {
                Ok(held) => return Ok(Box::new(Registered(held))),
                Err(Refused::Cancelled) => return Err("cancelled".to_owned()),
                Err(Refused::Busy) => std::thread::sleep(Duration::from_millis(20)),
                Err(other) => return Err(format!("lease registry refused {resource}: {other:?}")),
            }
        }
    }
}

/// 📊️ How long grants of one kind waited.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Tally { pub count: u64, pub waited_milliseconds: u64, pub maximum_milliseconds: u64 }

/// 📊️ The grant queue of this process as the stage reports it.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Queue { pub waiting_for_slot: usize, pub waiting_for_grant: usize, pub retained_slots: usize, pub maximum_slots: usize, pub shared: Tally, pub exclusive: Tally, pub shared_holders: usize, pub exclusive_holders: usize }

#[derive(Default)]
struct Slots { retained: usize, tickets: VecDeque<u64>, next: u64, waiting_for_grant: usize, shared: Tally, exclusive: Tally, shared_holders: usize, exclusive_holders: usize }

/// 🚥️ The mapping admission of one process: owner slots in arrival order over a lease port.
pub struct Mapping { leases: Arc<dyn Leases>, limits: Limits, slots: Mutex<Slots>, turn: Condvar }

impl Mapping {
    pub fn new(leases: Arc<dyn Leases>) -> Self { Self { leases, limits: limits(), slots: Mutex::new(Slots::default()), turn: Condvar::new() } }

    fn take_slot(&self, cancelled: &dyn Fn() -> bool) -> Result<(), String> {
        let mut slots = self.slots.lock().unwrap();
        let ticket = slots.next;
        slots.next += 1;
        slots.tickets.push_back(ticket);
        loop {
            if slots.tickets.front() == Some(&ticket) && slots.retained < self.limits.owners { slots.tickets.pop_front(); slots.retained += 1; self.turn.notify_all(); return Ok(()); }
            if cancelled() { slots.tickets.retain(|row| *row != ticket); self.turn.notify_all(); return Err("cancelled".to_owned()); }
            slots = self.turn.wait_timeout(slots, Duration::from_millis(20)).unwrap().0;
        }
    }

    fn grant(&self, binding: &Binding, exclusive: bool, cancelled: &dyn Fn() -> bool) -> Result<Guard<'_>, String> {
        binding.admit()?;
        let asked = Instant::now();
        self.take_slot(cancelled)?;
        self.slots.lock().unwrap().waiting_for_grant += 1;
        let lease = self.leases.acquire(&resource(&binding.root), exclusive, cancelled);
        let mut slots = self.slots.lock().unwrap();
        slots.waiting_for_grant -= 1;
        match lease {
            Err(error) => { slots.retained -= 1; self.turn.notify_all(); Err(error) }
            Ok(lease) => {
                let waited = asked.elapsed().as_millis() as u64;
                let tally = if exclusive { &mut slots.exclusive } else { &mut slots.shared };
                tally.count += 1;
                tally.waited_milliseconds += waited;
                tally.maximum_milliseconds = tally.maximum_milliseconds.max(waited);
                if exclusive { slots.exclusive_holders += 1; } else { slots.shared_holders += 1; }
                Ok(Guard { mapping: self, binding: binding.clone(), exclusive, pending: AtomicUsize::new(0), closed: AtomicBool::new(false), lease: Some(lease) })
            }
        }
    }

    /// 📖️ Runs a read of the parent's descendant binding DATA under a shared guard; shared readers never wait for each other, only for owner slots.
    pub fn read<T>(&self, binding: &Binding, cancelled: &dyn Fn() -> bool, body: impl FnOnce(&Guard<'_>) -> Result<T, String>) -> Result<T, String> { let guard = self.grant(binding, false, cancelled)?; body(&guard) }

    /// ✍️ Captures the exclusive mapping writer; every operation of the transaction runs through the returned guard.
    pub fn write(&self, binding: &Binding, cancelled: &dyn Fn() -> bool) -> Result<Guard<'_>, String> { self.grant(binding, true, cancelled) }

    /// 🔭️ Reads the queue of this process.
    pub fn queue(&self) -> Queue {
        let slots = self.slots.lock().unwrap();
        Queue { waiting_for_slot: slots.tickets.len(), waiting_for_grant: slots.waiting_for_grant, retained_slots: slots.retained, maximum_slots: self.limits.owners, shared: slots.shared, exclusive: slots.exclusive, shared_holders: slots.shared_holders, exclusive_holders: slots.exclusive_holders }
    }
}

/// 🛂️ Proof of a held mapping grant, the only way to run a mapping operation; dropping it releases the lease and its owner slot.
pub struct Guard<'a> { mapping: &'a Mapping, binding: Binding, exclusive: bool, pending: AtomicUsize, closed: AtomicBool, lease: Option<Box<dyn Lease>> }

impl Guard<'_> {
    pub fn exclusive(&self) -> bool { self.exclusive }

    /// 🪺️ Runs one operation of this transaction; operations beyond the finite pending table are refused, never queued behind their ancestors, and a closed transaction admits nothing.
    pub fn operate<T>(&self, binding: &Binding, body: impl FnOnce() -> Result<T, String>) -> Result<T, String> {
        if self.closed.load(Ordering::SeqCst) { return Err("Released parent mapping operation refused".to_owned()); }
        if *binding != self.binding { return Err("Exact live parent mapping transaction required".to_owned()); }
        if self.pending.fetch_add(1, Ordering::SeqCst) >= self.mapping.limits.pending { self.pending.fetch_sub(1, Ordering::SeqCst); return Err("Finite parent mapping transactions exhausted".to_owned()); }
        let result = body();
        self.pending.fetch_sub(1, Ordering::SeqCst);
        result
    }

    /// 🧷️ Closes the transaction: nothing further is admitted; the lease is released when the guard drops.
    pub fn close(&self) { self.closed.store(true, Ordering::SeqCst); }
}

impl Drop for Guard<'_> {
    fn drop(&mut self) {
        self.closed.store(true, Ordering::SeqCst);
        drop(self.lease.take());
        let mut slots = self.mapping.slots.lock().unwrap();
        slots.retained -= 1;
        if self.exclusive { slots.exclusive_holders -= 1; } else { slots.shared_holders -= 1; }
        self.mapping.turn.notify_all();
    }
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
