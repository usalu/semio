//! 📫️ Coalesces updates from native preview transfers until the host drains them.

use std::{collections::BTreeMap, sync::{Arc, atomic::{AtomicBool, Ordering}}};

pub(super) struct Transfer<T> {
    pub(super) cancel: Arc<AtomicBool>,
    pub(super) progress: Option<T>,
    pub(super) terminal: Option<T>,
}

pub(super) struct TransferInbox<T> {
    capacity: usize,
    entries: BTreeMap<String, Transfer<T>>,
}

impl<T> TransferInbox<T> {
    pub(super) fn new(capacity: usize) -> Self {
        Self { capacity, entries: BTreeMap::new() }
    }

    /// 🔔️ Retains the update and answers whether it needs a new host wake.
    pub(super) fn push(&mut self, token: &str, cancel: &Arc<AtomicBool>, event: T, is_terminal: bool) -> bool {
        if cancel.load(Ordering::Acquire) { return false; }
        if let Some(transfer) = self.entries.get_mut(token).filter(|entry| !entry.cancel.load(Ordering::Acquire)) {
            if !Arc::ptr_eq(&transfer.cancel, cancel) || transfer.terminal.is_some() { return false; }
            if is_terminal {
                transfer.terminal = Some(event);
                return true;
            }
            transfer.progress = Some(event);
            return false;
        }
        self.entries.retain(|_, entry| !entry.cancel.load(Ordering::Acquire));
        if self.entries.len() >= self.capacity { return false; }
        let mut transfer = Transfer { cancel: cancel.clone(), progress: None, terminal: None };
        if is_terminal { transfer.terminal = Some(event); } else { transfer.progress = Some(event); }
        self.entries.insert(token.to_owned(), transfer);
        true
    }

    pub(super) fn drain(&mut self) -> BTreeMap<String, Transfer<T>> {
        std::mem::take(&mut self.entries)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_wake_for_latest_progress_and_one_for_terminal() {
        let mut inbox = TransferInbox::new(1);
        let owner = Arc::new(AtomicBool::new(false));
        for count in 0..1000 {
            assert_eq!(inbox.push("slot", &owner, count, false), count == 0);
        }
        assert!(inbox.push("slot", &owner, 1000, true));
        assert!(!inbox.push("slot", &owner, 1001, false));
        assert!(!inbox.push("slot", &owner, 1002, true));
        let updates = inbox.drain();
        assert_eq!(updates.len(), 1);
        assert_eq!(updates["slot"].progress, Some(999));
        assert_eq!(updates["slot"].terminal, Some(1000));
        assert!(inbox.drain().is_empty());
    }

    #[test]
    fn current_terminal_has_priority_over_retired_or_foreign_transfers() {
        let mut inbox = TransferInbox::new(1);
        let old = Arc::new(AtomicBool::new(false));
        let current = Arc::new(AtomicBool::new(false));
        assert!(inbox.push("slot", &old, 1, false));
        assert!(!inbox.push("slot", &current, 2, true));
        assert!(!inbox.push("overflow", &current, 3, true));
        old.store(true, Ordering::Release);
        assert!(inbox.push("slot", &current, 4, true));
        assert!(!inbox.push("slot", &old, 5, true));
        let updates = inbox.drain();
        assert_eq!(updates.len(), 1);
        assert!(Arc::ptr_eq(&updates["slot"].cancel, &current));
        assert_eq!(updates["slot"].progress, None);
        assert_eq!(updates["slot"].terminal, Some(4));
    }
}
