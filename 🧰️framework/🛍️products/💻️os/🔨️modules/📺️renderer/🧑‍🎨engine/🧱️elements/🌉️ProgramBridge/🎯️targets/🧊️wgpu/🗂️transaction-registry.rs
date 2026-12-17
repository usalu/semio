//! 🗂️ Bounded retained ownership of exact gateway transactions.

use std::collections::BTreeMap;

const MAX_TRANSACTIONS: usize = 16;
const MAX_ID_BYTES: usize = 256;

/// 🪪️ The connection epoch and complete live document owner of one transaction.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct TransactionKey {
    pub connection: u64,
    pub instance: u32,
    pub plugin: String,
    pub window: String,
    pub artifact: String,
    pub transaction: String,
}

impl TransactionKey {
    /// ✅️ Admits only bounded nonempty identities and nonzero epochs and instances.
    pub fn valid(&self) -> bool {
        self.connection != 0 && self.instance != 0 && [&self.plugin, &self.window, &self.artifact, &self.transaction].iter().all(|id| !id.is_empty() && id.len() <= MAX_ID_BYTES)
    }
}

/// 🔒️ A retained owner can leave the registry only after its terminal acknowledgement.
pub trait RetainedTransaction {
    fn matches_key(&self, key: &TransactionKey) -> bool;
    fn is_terminal(&self) -> bool;
}

struct Entry<T> {
    owner: Option<T>,
    closing: bool,
    cleanup_error: Option<String>,
}

/// 🧺️ Keeps prepared and uncertain transaction owners across request completion and disconnect.
pub struct TransactionRegistry<T: RetainedTransaction> {
    entries: BTreeMap<TransactionKey, Entry<T>>,
}

impl<T: RetainedTransaction> Default for TransactionRegistry<T> {
    fn default() -> Self { Self { entries: BTreeMap::new() } }
}

impl<T: RetainedTransaction> TransactionRegistry<T> {
    /// 📥️ Retains a new exact owner, returning it unchanged on duplicate or capacity refusal.
    pub fn insert(&mut self, key: TransactionKey, owner: T) -> Result<(), T> {
        if !key.valid() || !owner.matches_key(&key) || self.entries.len() >= MAX_TRANSACTIONS || self.entries.keys().any(|held| held.connection == key.connection && held.transaction == key.transaction) {
            return Err(owner);
        }
        self.entries.insert(key, Entry { owner: Some(owner), closing: false, cleanup_error: None });
        Ok(())
    }

    /// 🎯️ Borrows only an exact owner still open for client commands.
    pub fn get_mut(&mut self, key: &TransactionKey) -> Option<&mut T> {
        self.entries.get_mut(key).filter(|entry| !entry.closing).and_then(|entry| entry.owner.as_mut())
    }

    /// 🛑️ Marks a disconnected connection's owners for rollback without dropping them.
    pub fn disconnect(&mut self, connection: u64) -> usize {
        let mut marked = 0;
        for (key, entry) in &mut self.entries {
            if key.connection == connection && !entry.closing { entry.closing = true; marked += 1; }
        }
        marked
    }

    /// 🌐️ Marks every owner except the current open connection for cleanup.
    pub fn disconnect_except(&mut self, connection: Option<u64>) -> usize {
        let mut marked = 0;
        for (key, entry) in &mut self.entries {
            if Some(key.connection) != connection && !entry.closing { entry.closing = true; marked += 1; }
        }
        marked
    }

    /// 📋️ Lists the retained owners requiring cleanup after a disconnect.
    pub fn closing_keys(&self) -> Vec<TransactionKey> {
        self.entries.iter().filter(|(_, entry)| entry.closing).map(|(key, _)| key.clone()).collect()
    }

    /// ↩️ Borrows an exact disconnected owner for its rollback and close ladder.
    pub fn closing_mut(&mut self, key: &TransactionKey) -> Option<&mut T> {
        self.entries.get_mut(key).filter(|entry| entry.closing).and_then(|entry| entry.owner.as_mut())
    }

    /// 📤️ Moves one closing owner to a detached cleanup task while retaining its exact slot.
    pub fn checkout_closing(&mut self, key: &TransactionKey) -> Option<T> {
        self.entries.get_mut(key).filter(|entry| entry.closing && entry.cleanup_error.is_none()).and_then(|entry| entry.owner.take())
    }

    /// 📥️ Restores a cleanup owner to its exact slot, retaining uncertain failures.
    pub fn restore_closing(&mut self, key: &TransactionKey, owner: T, error: Option<String>) -> Result<(), T> {
        if !owner.matches_key(key) { return Err(owner); }
        let Some(entry) = self.entries.get_mut(key).filter(|entry| entry.closing && entry.owner.is_none()) else { return Err(owner) };
        entry.owner = Some(owner);
        entry.cleanup_error = error;
        Ok(())
    }

    /// ⚠️ Reports a cleanup fault without releasing the uncertain owner.
    pub fn cleanup_error(&self, key: &TransactionKey) -> Option<&str> {
        self.entries.get(key).and_then(|entry| entry.cleanup_error.as_deref())
    }

    /// 📤️ Releases an owner only when its own terminal acknowledgement has settled.
    pub fn take_terminal(&mut self, key: &TransactionKey) -> Option<T> {
        if !self.entries.get(key).and_then(|entry| entry.owner.as_ref()).is_some_and(RetainedTransaction::is_terminal) { return None; }
        self.entries.remove(key).and_then(|entry| entry.owner)
    }
}
