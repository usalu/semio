//! 📥️ The borrower of a native image: it retains one authenticated guard without granting mapping or activation authority. An operation enters a finite table in arrival order (an outermost call beyond the table waits behind its siblings, a nested call waits in its frame behind its siblings only, never behind its ancestors), a closed borrower refuses, and `close` drains every accepted operation and its nested work before it releases only its own guard. Frames are values: nested work borrows the frame of its parent, so a frame cannot be forged or outlive its drain.
//! @see ../🧹️cleanup/📋️state/🦀️.rs (the operation admission rule)
//! @see ../🔒️mapping/🦀️.rs (the `Lease` held)

use semio_framework_native_storage_cleanup_state::{operation_admission, operation_slots};
use semio_framework_native_storage_mapping::Lease;
use std::collections::VecDeque;
use std::sync::{Condvar, Mutex};

#[derive(Default)]
struct Table { pending: usize, queue: VecDeque<u64>, next: u64 }

struct Inner { open: bool, live: bool, top: Table, failures: Vec<String> }

/// 🧷️ One held guard and its operation tables.
pub struct Borrower { inner: Mutex<Inner>, turn: Condvar, lease: Mutex<Option<Box<dyn Lease>>> }

/// 🪺️ One running operation: nested work borrows it.
pub struct Frame<'a> { borrower: &'a Borrower, table: Mutex<Table>, turn: Condvar, live: Mutex<bool> }

/// 🪪️ Names one admitted outermost operation lifetime without writer or funding authority.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Identity(u64);

const CLOSED: &str = "Native borrower operation admission closed or full";

impl Borrower {
    /// 🤝️ Accepts a held guard.
    pub fn accept(lease: Box<dyn Lease>) -> Self { Self { inner: Mutex::new(Inner { open: true, live: true, top: Table::default(), failures: Vec::new() }), turn: Condvar::new(), lease: Mutex::new(Some(lease)) } }

    /// 🪺️ Runs one outermost operation; beyond the finite table it queues in arrival order, and a closed borrower refuses it.
    pub fn operate<T>(&self, body: impl FnOnce(&Frame<'_>) -> Result<T, String>) -> Result<T, String> {
        let mut inner = self.inner.lock().unwrap();
        if !inner.live { return Err("Native image guard owner released".to_owned()); }
        let ticket = inner.top.next;
        inner.top.next += 1;
        inner.top.queue.push_back(ticket);
        loop {
            let admission = operation_admission(inner.top.pending, inner.open, false)?;
            if !inner.open { inner.top.queue.retain(|row| *row != ticket); self.turn.notify_all(); return Err(CLOSED.to_owned()); }
            if inner.top.queue.front() == Some(&ticket) && admission.accepts { inner.top.queue.pop_front(); inner.top.pending += 1; self.turn.notify_all(); break; }
            inner = self.turn.wait(inner).unwrap();
        }
        drop(inner);
        let frame = Frame { borrower: self, table: Mutex::new(Table::default()), turn: Condvar::new(), live: Mutex::new(true) };
        let result = body(&frame);
        frame.drain();
        let mut inner = self.inner.lock().unwrap();
        inner.top.pending -= 1;
        if let Err(error) = &result { inner.failures.push(error.clone()); }
        self.turn.notify_all();
        result
    }

    /// 🛑️ Stops outermost births while the guard remains held for the drain.
    pub fn stop(&self) { self.inner.lock().unwrap().open = false; self.turn.notify_all(); }

    /// 🔚️ Closes births, joins accepted work, then releases only the original guard; failures of accepted work are reported after the confirmed release.
    pub fn close(&self) -> Result<(), Vec<String>> {
        let mut inner = self.inner.lock().unwrap();
        inner.open = false;
        self.turn.notify_all();
        while inner.top.pending > 0 { inner = self.turn.wait(inner).unwrap(); }
        drop(self.lease.lock().unwrap().take());
        inner.live = false;
        if inner.failures.is_empty() { Ok(()) } else { Err(std::mem::take(&mut inner.failures)) }
    }

    /// 🧾️ Whether the guard was confirmed released.
    pub fn released(&self) -> bool { !self.inner.lock().unwrap().live }
}

impl Frame<'_> {
    /// 🪆️ Runs one nested operation of this frame; a full frame queues it behind its siblings only, and a drained frame refuses it.
    pub fn operate<T>(&self, body: impl FnOnce(&Frame<'_>) -> Result<T, String>) -> Result<T, String> {
        let mut table = self.table.lock().unwrap();
        let ticket = table.next;
        table.next += 1;
        table.queue.push_back(ticket);
        loop {
            if !*self.live.lock().unwrap() { table.queue.retain(|row| *row != ticket); self.turn.notify_all(); return Err("Native borrower live frame required".to_owned()); }
            let admission = operation_admission(table.pending, false, true)?;
            if table.queue.front() == Some(&ticket) && admission.accepts { table.queue.pop_front(); table.pending += 1; self.turn.notify_all(); break; }
            table = self.turn.wait(table).unwrap();
        }
        drop(table);
        let nested = Frame { borrower: self.borrower, table: Mutex::new(Table::default()), turn: Condvar::new(), live: Mutex::new(true) };
        let result = body(&nested);
        nested.drain();
        let mut table = self.table.lock().unwrap();
        table.pending -= 1;
        self.turn.notify_all();
        result
    }

    /// 🧮️ The finite size of every operation table.
    pub fn slots(&self) -> usize { operation_slots() }

    /// 🪆️ Names this frame's operation lifetime; valid only while the frame is live.
    pub fn identity(&self) -> Result<Identity, String> { if *self.live.lock().unwrap() { Ok(Identity(self as *const Self as u64)) } else { Err("Actual live Native borrower operation required".to_owned()) } }

    /// 🔎️ Checks an existing name against this frame.
    pub fn require(&self, identity: Identity) -> Result<(), String> { if self.identity()? == identity { Ok(()) } else { Err("storage.exact-current-native-borrower-operation-identity-required".to_owned()) } }

    fn drain(&self) {
        let mut table = self.table.lock().unwrap();
        while table.pending > 0 || !table.queue.is_empty() { table = self.turn.wait(table).unwrap(); }
        *self.live.lock().unwrap() = false;
    }
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
