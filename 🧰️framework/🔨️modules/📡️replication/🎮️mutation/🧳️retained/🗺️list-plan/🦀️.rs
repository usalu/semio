//! 🗺️ Allocation-free schedule of a keyed list delta: validation, the final index of every surviving row and the ordered take and place steps a funded in-place executor performs.
use std::fmt;

/// 📋️ Borrowed index view of one keyed list delta; implemented over the generated delta so the plan never copies a coordinate.
pub trait RetainedListEdits {
    fn removed_len(&self) -> usize;
    fn removed(&self, index: usize) -> usize;
    fn moved_len(&self) -> usize;
    fn moved(&self, index: usize) -> (usize, usize);
    fn inserted_len(&self) -> usize;
    fn inserted(&self, index: usize) -> usize;
}

/// 🚫️ The exact semantic refusals of the cold list algebra, named by the delta section they belong to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RetainedListRefusal {
    MissingTarget { section: &'static str, index: usize },
    DuplicateTarget { section: &'static str, index: usize },
    InvalidAddIndex { index: usize },
    InvalidMoveIndex { index: usize },
}
impl fmt::Display for RetainedListRefusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{self:?}")
    }
}

/// 🧲️ What a take step does with the row it lifts out of the list.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RetainedListTake {
    Remove,
    Carry { moved: usize },
}
/// 📌️ Which row a place step puts back into the list.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RetainedListPlace {
    Inserted { inserted: usize },
    Carried { moved: usize },
}

/// 🗺️ The plan of one delta over a base list of known length; every query is a pure scan of the borrowed coordinates.
pub struct RetainedListPlan<'a, E: RetainedListEdits + ?Sized> {
    edits: &'a E,
    base_len: usize,
}

impl<'a, E: RetainedListEdits + ?Sized> RetainedListPlan<'a, E> {
    pub fn new(edits: &'a E, base_len: usize) -> Self {
        Self { edits, base_len }
    }
    pub fn base_len(&self) -> usize {
        self.base_len
    }
    /// 🧮️ The number of rows the delta relocates, which is the custody an executor must hold between its take and place phases.
    pub fn moved_len(&self) -> usize {
        self.edits.moved_len()
    }
    /// 📏️ The length of the list after every removal and insertion.
    pub fn after_len(&self) -> usize {
        self.base_len - self.edits.removed_len() + self.edits.inserted_len()
    }
    fn left_before(&self, base: usize) -> usize {
        (0..self.edits.removed_len()).filter(|&i| self.edits.removed(i) < base).count() + (0..self.edits.moved_len()).filter(|&i| self.edits.moved(i).0 < base).count()
    }
    fn occupied_through(&self, after: usize) -> usize {
        (0..self.edits.inserted_len()).filter(|&i| self.edits.inserted(i) <= after).count() + (0..self.edits.moved_len()).filter(|&i| self.edits.moved(i).1 <= after).count()
    }
    /// ✅️ Rejects exactly what the cold algebra rejects, before any write: unnamed or twice named base rows, slots past the end and doubly taken slots.
    pub fn validate(&self) -> Result<(), RetainedListRefusal> {
        let e = self.edits;
        for i in 0..e.removed_len() {
            let at = e.removed(i);
            if at >= self.base_len {
                return Err(RetainedListRefusal::MissingTarget { section: "removed", index: i });
            }
            if (0..i).any(|j| e.removed(j) == at) {
                return Err(RetainedListRefusal::DuplicateTarget { section: "removed", index: i });
            }
        }
        for i in 0..e.moved_len() {
            let from = e.moved(i).0;
            if from >= self.base_len {
                return Err(RetainedListRefusal::MissingTarget { section: "moved", index: i });
            }
            if (0..e.removed_len()).any(|j| e.removed(j) == from) || (0..i).any(|j| e.moved(j).0 == from) {
                return Err(RetainedListRefusal::DuplicateTarget { section: "moved", index: i });
            }
        }
        let after = self.after_len();
        for i in 0..e.inserted_len() {
            let at = e.inserted(i);
            if at >= after {
                return Err(RetainedListRefusal::InvalidAddIndex { index: i });
            }
            if (0..i).any(|j| e.inserted(j) == at) {
                return Err(RetainedListRefusal::DuplicateTarget { section: "inserted", index: i });
            }
        }
        for i in 0..e.moved_len() {
            let to = e.moved(i).1;
            if to >= after {
                return Err(RetainedListRefusal::InvalidMoveIndex { index: i });
            }
            if (0..e.inserted_len()).any(|j| e.inserted(j) == to) || (0..i).any(|j| e.moved(j).1 == to) {
                return Err(RetainedListRefusal::DuplicateTarget { section: "moved", index: i });
            }
        }
        Ok(())
    }
    /// 🎯️ The index a base row holds once the whole delta applied; `None` when the row is removed. Valid after `validate`.
    pub fn final_index(&self, base: usize) -> Option<usize> {
        if (0..self.edits.removed_len()).any(|i| self.edits.removed(i) == base) {
            return None;
        }
        if let Some(i) = (0..self.edits.moved_len()).find(|&i| self.edits.moved(i).0 == base) {
            return Some(self.edits.moved(i).1);
        }
        let nth = base - self.left_before(base);
        let mut at = nth;
        loop {
            let next = nth + self.occupied_through(at);
            if next == at {
                return Some(at);
            }
            at = next
        }
    }
    /// ⬇️ The next row to lift out after `previous`, highest base index first so earlier coordinates never shift; `None` ends the take phase.
    pub fn next_take(&self, previous: Option<usize>) -> Option<(usize, RetainedListTake)> {
        let below = |at: usize| previous.is_none_or(|p| at < p);
        let removed = (0..self.edits.removed_len()).map(|i| (self.edits.removed(i), RetainedListTake::Remove)).filter(|(at, _)| below(*at));
        let moved = (0..self.edits.moved_len()).map(|i| (self.edits.moved(i).0, RetainedListTake::Carry { moved: i })).filter(|(at, _)| below(*at));
        removed.chain(moved).max_by_key(|(at, _)| *at)
    }
    /// ⬆️ The next row to put back after `previous`, lowest final index first so every earlier slot is already final; `None` ends the place phase.
    pub fn next_place(&self, previous: Option<usize>) -> Option<(usize, RetainedListPlace)> {
        let above = |at: usize| previous.is_none_or(|p| at > p);
        let inserted = (0..self.edits.inserted_len()).map(|i| (self.edits.inserted(i), RetainedListPlace::Inserted { inserted: i })).filter(|(at, _)| above(*at));
        let carried = (0..self.edits.moved_len()).map(|i| (self.edits.moved(i).1, RetainedListPlace::Carried { moved: i })).filter(|(at, _)| above(*at));
        inserted.chain(carried).min_by_key(|(at, _)| *at)
    }
}
#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
pub(crate) mod tests;
