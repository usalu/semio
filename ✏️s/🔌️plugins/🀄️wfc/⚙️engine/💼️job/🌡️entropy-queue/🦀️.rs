//! 🌡️ Indexed min-heap over the open observed nodes, keyed by heuristic bits then node id. See [`super`].

use super::*;

//#region 🌡️Queue
const ABSENT: u32 = u32::MAX;

/// 🌡️ At most one entry per node, updated in place, so no stale entry is ever popped twice or kept alive.
#[derive(Clone, Debug, Default, semio_framework_value::RetireOwned)]
pub(super) struct EntropyQueue {
    heap: Vec<(u64, NodeId)>,
    slots: Vec<u32>,
}

impl EntropyQueue {
    pub(super) fn set(&mut self, node: NodeId, key: u64) {
        if node.index() >= self.slots.len() {
            self.slots.resize(node.index() + 1, ABSENT);
        }
        let slot = self.slots[node.index()];
        if slot == ABSENT {
            self.heap.push((key, node));
            self.sift_up(self.heap.len() - 1);
        } else {
            let slot = slot as usize;
            let old = std::mem::replace(&mut self.heap[slot].0, key);
            if key < old {
                self.sift_up(slot);
            } else if key > old {
                self.sift_down(slot);
            }
        }
    }

    pub(super) fn remove(&mut self, node: NodeId) {
        let Some(&slot) = self.slots.get(node.index()) else { return };
        if slot != ABSENT {
            self.take(slot as usize);
        }
    }

    pub(super) fn pop(&mut self) -> Option<NodeId> {
        (!self.heap.is_empty()).then(|| self.take(0))
    }

    /// 🧹️ Releases one owned element per call for the incremental close ladder.
    pub(super) fn release_one(&mut self) -> bool {
        self.heap.pop().is_some() || self.slots.pop().is_some()
    }

    pub(super) fn is_empty(&self) -> bool {
        self.heap.is_empty() && self.slots.is_empty()
    }

    fn take(&mut self, slot: usize) -> NodeId {
        let (_, node) = self.heap.swap_remove(slot);
        self.slots[node.index()] = ABSENT;
        if slot < self.heap.len() {
            let moved = self.heap[slot].1;
            self.sift_up(slot);
            self.sift_down(self.slots[moved.index()] as usize);
        }
        node
    }

    fn sift_up(&mut self, mut slot: usize) {
        let entry = self.heap[slot];
        while slot > 0 {
            let parent = (slot - 1) / 2;
            if self.heap[parent] <= entry {
                break;
            }
            self.place(slot, self.heap[parent]);
            slot = parent;
        }
        self.place(slot, entry);
    }

    fn sift_down(&mut self, mut slot: usize) {
        let entry = self.heap[slot];
        loop {
            let mut child = 2 * slot + 1;
            if child >= self.heap.len() {
                break;
            }
            if child + 1 < self.heap.len() && self.heap[child + 1] < self.heap[child] {
                child += 1;
            }
            if entry <= self.heap[child] {
                break;
            }
            self.place(slot, self.heap[child]);
            slot = child;
        }
        self.place(slot, entry);
    }

    fn place(&mut self, slot: usize, entry: (u64, NodeId)) {
        self.heap[slot] = entry;
        self.slots[entry.1.index()] = slot as u32;
    }
}
//#endregion 🌡️Queue

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
