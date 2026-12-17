//! ♻️ Retire authored group ancestry taken from one Canvas layer.

use semio_framework_job::{RetainedCloneGrant, RetainedCloneProgress};
use semio_renderer_wgpu_scene_state::CanvasGroup;
use std::mem::{ManuallyDrop, size_of};

/// 📦 Owns one layer's original ancestry until every allocation is retired.
pub struct CanvasGroupListRetirement { groups: ManuallyDrop<Vec<CanvasGroup>> }

impl CanvasGroupListRetirement {
    /// 📥 Transfers the original ancestry without cloning.
    pub fn new(groups: Vec<CanvasGroup>) -> Self { Self { groups: ManuallyDrop::new(groups) } }

    /// 🏁 Includes vector backing in terminal ownership.
    pub fn is_empty(&self) -> bool { self.groups.is_empty() && self.groups.capacity() == 0 }

    /// 📏 Quotes the next single original allocation or empty group.
    pub fn next_demand(&self) -> Option<RetainedCloneGrant> {
        if self.is_empty() { return Some(RetainedCloneGrant::default()); }
        let release = if let Some(group) = self.groups.last() {
            if group.id.capacity() != 0 { group.id.capacity() } else { group.blend_mode.capacity() }
        } else { self.groups.capacity().checked_mul(size_of::<CanvasGroup>())? };
        Some(RetainedCloneGrant { maximum_items: 1, maximum_release_bytes: release, maximum_depth: 1, ..Default::default() })
    }

    /// 🧩 Releases one quoted allocation or one empty group after admission.
    pub fn close_step(&mut self, grant: RetainedCloneGrant) -> Option<(bool, RetainedCloneProgress)> {
        let demand = self.next_demand()?;
        if self.is_empty() { return Some((true, RetainedCloneProgress::default())); }
        if grant.maximum_items < demand.maximum_items || grant.maximum_release_bytes < demand.maximum_release_bytes || grant.maximum_depth < demand.maximum_depth { return Some((false, RetainedCloneProgress::default())); }
        if let Some(group) = self.groups.last_mut() {
            if group.id.capacity() != 0 { drop(std::mem::take(&mut group.id)); }
            else if group.blend_mode.capacity() != 0 { drop(std::mem::take(&mut group.blend_mode)); }
            else { self.groups.pop(); }
        } else { drop(std::mem::take(&mut *self.groups)); }
        Some((self.is_empty(), RetainedCloneProgress { copied_items: 1, released_bytes: demand.maximum_release_bytes, ..Default::default() }))
    }
}

impl Drop for CanvasGroupListRetirement {
    fn drop(&mut self) {
        if self.is_empty() { unsafe { ManuallyDrop::drop(&mut self.groups) } }
        else if !std::thread::panicking() { panic!("Canvas group ancestry abandoned before retirement"); }
    }
}
