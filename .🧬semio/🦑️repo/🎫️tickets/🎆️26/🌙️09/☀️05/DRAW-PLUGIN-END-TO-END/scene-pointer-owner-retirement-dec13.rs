//! ♻️ Paid incremental retirement of one owned retained scene pointer.
use semio_framework_job::{RetainedCloneGrant, RetainedCloneProgress};
use semio_framework_value::{RetainedAllocationEffect, ValueError};
use semio_renderer_wgpu_contracts::ScenePointerOwner;
use semio_ui_retained_tree::tree::NodeKey;
use std::mem::{ManuallyDrop, size_of};

/// 📦 Owns the original scene pointer and its variable fields until terminal.
pub struct ScenePointerOwnerRetirement { owner: ManuallyDrop<ScenePointerOwner>, phase: u8 }

impl ScenePointerOwnerRetirement {
    /// 📥 Takes ownership; the caller must first fund and settle the move into this cursor.
    pub fn new(owner: ScenePointerOwner) -> Self { Self { owner: ManuallyDrop::new(owner), phase: 0 } }
    /// 🏁 Reports that no original allocation remains.
    pub fn is_empty(&self) -> bool { self.phase == 5 }
    /// 📏 Quotes the next single release, including conservative fixed transfer bookkeeping.
    pub fn next_demand(&self) -> RetainedCloneGrant {
        if self.is_empty() { return RetainedCloneGrant::default(); }
        let target = &self.owner.target;
        let released = match self.phase {
            0 => target.host_id.capacity(), 1 => target.window_id.capacity(), 2 => target.surface_id.capacity(),
            3 => match &target.key { NodeKey::Explicit(key) => key.capacity(), NodeKey::Positional(..) => 0 },
            _ => 0,
        };
        let copied = 2 * size_of::<String>() + size_of::<RetainedCloneGrant>() + size_of::<RetainedCloneProgress>() + size_of::<u8>();
        RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: copied, maximum_release_bytes: released, maximum_depth: 1, ..Default::default() }
    }
    /// 🧩 Releases exactly one field only after the effect accepts the full quote.
    pub fn close_step(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<(bool, RetainedCloneProgress), ValueError> {
        if self.is_empty() { return Ok((true, RetainedCloneProgress::default())); }
        let demand = self.next_demand(); let grant = effect.grant();
        if grant.maximum_items < demand.maximum_items || grant.maximum_copy_bytes < demand.maximum_copy_bytes || grant.maximum_release_bytes < demand.maximum_release_bytes || grant.maximum_depth < demand.maximum_depth { return Ok((false, RetainedCloneProgress::default())); }
        if !effect.performed(1)? { return Ok((false, RetainedCloneProgress::default())); }
        match self.phase {
            0 => drop(std::mem::take(&mut self.owner.target.host_id)),
            1 => drop(std::mem::take(&mut self.owner.target.window_id)),
            2 => drop(std::mem::take(&mut self.owner.target.surface_id)),
            3 => if let NodeKey::Explicit(key) = &mut self.owner.target.key { drop(std::mem::take(key)); },
            4 => unsafe { ManuallyDrop::drop(&mut self.owner); },
            _ => unreachable!(),
        }
        self.phase += 1;
        Ok((self.is_empty(), RetainedCloneProgress { copied_items: 1, copied_bytes: demand.maximum_copy_bytes, released_bytes: demand.maximum_release_bytes, ..Default::default() }))
    }
}

impl Drop for ScenePointerOwnerRetirement {
    fn drop(&mut self) {
        if !self.is_empty() && !std::thread::panicking() { panic!("scene pointer owner abandoned before retirement"); }
    }
}
