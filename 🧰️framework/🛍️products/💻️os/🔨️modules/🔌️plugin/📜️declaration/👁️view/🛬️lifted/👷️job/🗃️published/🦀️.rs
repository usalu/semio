//! 🗃️ Fixed-address indices into one retained inference registry.

pub(super) const PUBLISHED_SLOTS: usize = 16;

#[derive(Default)]
pub(super) struct PublishedDirectory { slots: [Option<usize>; PUBLISHED_SLOTS] }

impl PublishedDirectory {
    pub(super) fn get(&self, slot: usize) -> Option<usize> { self.slots.get(slot).copied().flatten() }
    pub(super) fn accepts(&self, slot: usize, index: usize) -> bool { self.slots.get(slot).is_some_and(|entry| entry.is_none_or(|existing| existing == index)) }
    pub(super) fn bind(&mut self, slot: usize, index: usize) -> bool {
        if !self.accepts(slot, index) { return false; }
        self.slots[slot] = Some(index);
        true
    }
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
