//! ♻️ Retire one owned Canvas source entry allocation per funded step.

use semio_framework_job::{RetainedCloneGrant, RetainedCloneProgress};
use std::mem::{ManuallyDrop, size_of};

/// 📦 Owns a sorted source list until each string and the vector backing retire.
pub struct CanvasSourceListRetirement { entries: ManuallyDrop<Vec<(String, String)>> }

impl CanvasSourceListRetirement {
    /// 📥 Transfers the original source list without copying it.
    pub fn new(entries: Vec<(String, String)>) -> Self { Self { entries: ManuallyDrop::new(entries) } }

    /// 🏁 Includes vector backing in terminal ownership.
    pub fn is_empty(&self) -> bool { self.entries.is_empty() && self.entries.capacity() == 0 }

    /// 📏 Quotes the next single original allocation or empty entry.
    pub fn next_demand(&self) -> Option<RetainedCloneGrant> {
        if self.is_empty() { return Some(RetainedCloneGrant::default()); }
        let release = if let Some((key, value)) = self.entries.last() {
            if key.capacity() != 0 { key.capacity() } else { value.capacity() }
        } else { self.entries.capacity().checked_mul(size_of::<(String, String)>())? };
        Some(RetainedCloneGrant { maximum_items: 1, maximum_release_bytes: release, maximum_depth: 1, ..Default::default() })
    }

    /// 🧩 Releases one quoted allocation or one empty entry after admission.
    pub fn close_step(&mut self, grant: RetainedCloneGrant) -> Option<(bool, RetainedCloneProgress)> {
        let demand = self.next_demand()?;
        if self.is_empty() { return Some((true, RetainedCloneProgress::default())); }
        if grant.maximum_items < demand.maximum_items || grant.maximum_release_bytes < demand.maximum_release_bytes || grant.maximum_depth < demand.maximum_depth { return Some((false, RetainedCloneProgress::default())); }
        if let Some((key, value)) = self.entries.last_mut() {
            if key.capacity() != 0 { drop(std::mem::take(key)); }
            else if value.capacity() != 0 { drop(std::mem::take(value)); }
            else { self.entries.pop(); }
        } else { drop(std::mem::take(&mut *self.entries)); }
        Some((self.is_empty(), RetainedCloneProgress { copied_items: 1, released_bytes: demand.maximum_release_bytes, ..Default::default() }))
    }
}

impl Drop for CanvasSourceListRetirement {
    fn drop(&mut self) {
        if self.is_empty() { unsafe { ManuallyDrop::drop(&mut self.entries) } }
        else if !std::thread::panicking() { panic!("Canvas source list abandoned before retirement"); }
    }
}
