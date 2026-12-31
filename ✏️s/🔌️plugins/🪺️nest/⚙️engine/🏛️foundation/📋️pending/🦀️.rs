//! 📋️ Stable priority ordering for incremental solver queues.

use std::cmp::{Ordering, Reverse};
use std::collections::BTreeSet;

#[derive(Clone, Copy, Debug)]
struct Key { priority: i32, density: f64, size: f64, index: usize }

impl PartialEq for Key { fn eq(&self, other: &Self) -> bool { self.cmp(other) == Ordering::Equal } }
impl Eq for Key {}
impl PartialOrd for Key { fn partial_cmp(&self, other: &Self) -> Option<Ordering> { Some(self.cmp(other)) } }
impl Ord for Key {
    fn cmp(&self, other: &Self) -> Ordering {
        self.priority.cmp(&other.priority).then(self.density.total_cmp(&other.density)).then(self.size.total_cmp(&other.size)).then(Reverse(self.index).cmp(&Reverse(other.index)))
    }
}

/// 🌳️ Incrementally ordered pending item indices.
#[derive(Default)]
pub struct PendingOrder { entries: BTreeSet<Key> }

impl PendingOrder {
    /// ➕️ Adds an item with its ordering fields.
    pub fn insert(&mut self, index: usize, priority: i32, density: f64, size: f64) { self.entries.insert(Key { priority, density, size, index }); }
    /// 📤️ Removes the next item in ascending queue order.
    pub fn pop(&mut self) -> Option<usize> { self.entries.pop_first().map(|key| key.index) }
    /// ✅️ Whether no entries remain.
    pub fn is_empty(&self) -> bool { self.entries.is_empty() }
}
