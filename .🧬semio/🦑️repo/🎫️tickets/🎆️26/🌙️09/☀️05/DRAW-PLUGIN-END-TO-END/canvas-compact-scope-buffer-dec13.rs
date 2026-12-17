//! 📦 Paid, private storage for indexed Canvas scope operations.

use semio_framework_job::{RetainedCloneGrant, RetainedCloneProgress};
use std::{alloc::{Layout, alloc, dealloc}, mem::{MaybeUninit, size_of}, ptr::NonNull};
use crate::indexed_scope_planner::CanvasCompactScopeOp;

/// ❌ The bounded operation backing or its state was refused.
#[derive(Debug, PartialEq, Eq)]
pub enum CanvasCompactBufferError { Capacity, Allocation, State }

/// 🧺 Owns one exact allocation until it is transferred or retired under a grant.
pub struct CanvasCompactScopeBuffer {
    pointer: Option<NonNull<MaybeUninit<CanvasCompactScopeOp>>>,
    capacity: usize,
    len: usize,
    reserved: bool,
    sealed: bool,
    binding: Option<(usize, usize)>,
}

/// 🔒 The backing is uniquely owned and only mutated through an exclusive reference.
unsafe impl Send for CanvasCompactScopeBuffer {}

impl Default for CanvasCompactScopeBuffer {
    fn default() -> Self { Self { pointer: None, capacity: 0, len: 0, reserved: true, sealed: false, binding: None } }
}

impl CanvasCompactScopeBuffer {
    /// 📏 Bounds group opens/closes, node isolation and paint for the whole layer count.
    pub fn new(layer_count: usize) -> Option<Self> {
        let capacity = if layer_count == 0 { 0 } else { layer_count.checked_mul(11)?.checked_add(4)? };
        Some(Self { pointer: None, capacity, len: 0, reserved: capacity == 0, sealed: false, binding: None })
    }
    fn layout(&self) -> Option<Layout> { Layout::array::<MaybeUninit<CanvasCompactScopeOp>>(self.capacity).ok() }
    /// 🧱 Reports whether the private backing was admitted.
    pub fn is_reserved(&self) -> bool { self.reserved }
    /// 🔒 Reports whether complete validated operations are readable.
    pub fn is_sealed(&self) -> bool { self.sealed }
    /// 📏 Quotes the exact uninitialized operation backing.
    pub fn reserve_demand(&self) -> Option<RetainedCloneGrant> {
        Some(RetainedCloneGrant { maximum_items: 1, maximum_capacity_bytes: if self.reserved { 0 } else { self.layout()?.size() }, maximum_depth: 1, ..Default::default() })
    }
    /// 🧱 Obtains the one quoted backing allocation without initializing its unused slots.
    pub fn reserve_step(&mut self, grant: RetainedCloneGrant) -> Result<(bool, RetainedCloneProgress), CanvasCompactBufferError> {
        if self.reserved { return Ok((true, RetainedCloneProgress::default())); }
        let demand = self.reserve_demand().ok_or(CanvasCompactBufferError::Capacity)?;
        if grant.maximum_items < 1 || grant.maximum_depth < 1 || grant.maximum_capacity_bytes < demand.maximum_capacity_bytes { return Ok((false, RetainedCloneProgress::default())); }
        let layout = self.layout().ok_or(CanvasCompactBufferError::Capacity)?;
        let pointer = NonNull::new(unsafe { alloc(layout) }.cast::<MaybeUninit<CanvasCompactScopeOp>>()).ok_or(CanvasCompactBufferError::Allocation)?;
        self.pointer = Some(pointer); self.reserved = true;
        Ok((true, RetainedCloneProgress { copied_items: 1, retained_capacity_bytes: layout.size(), ..Default::default() }))
    }
    /// 📥 Appends one operation to an unsealed private buffer.
    pub fn push(&mut self, op: CanvasCompactScopeOp, grant: RetainedCloneGrant) -> Result<(bool, RetainedCloneProgress), CanvasCompactBufferError> {
        if !self.reserved || self.sealed || self.len == self.capacity { return Err(CanvasCompactBufferError::State); }
        let bytes = size_of::<CanvasCompactScopeOp>();
        if grant.maximum_items < 1 || grant.maximum_depth < 1 || grant.maximum_copy_bytes < bytes { return Ok((false, RetainedCloneProgress::default())); }
        unsafe { self.pointer.expect("reserved nonempty backing").as_ptr().add(self.len).write(MaybeUninit::new(op)); }
        self.len += 1;
        Ok((true, RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, ..Default::default() }))
    }
    /// 🔒 Makes the complete private operation sequence readable.
    pub(crate) fn seal(&mut self, layers: &[semio_renderer_wgpu_scene_state::CanvasLayer]) -> bool {
        if !self.reserved || self.sealed { return false; }
        self.binding = Some((layers.as_ptr() as usize, layers.len())); self.sealed = true; true
    }
    /// 🪪 Verifies that compact indices address the retained layer allocation.
    pub fn matches_input(&self, layers: &[semio_renderer_wgpu_scene_state::CanvasLayer]) -> bool {
        self.sealed && self.binding == Some((layers.as_ptr() as usize, layers.len()))
    }
    /// 📖 Reads one initialized operation only from a sealed buffer.
    pub fn get(&self, index: usize) -> Option<CanvasCompactScopeOp> {
        if !self.sealed || index >= self.len { return None; }
        Some(unsafe { self.pointer.expect("nonempty backing").as_ptr().add(index).read().assume_init() })
    }
    /// 🔢 Returns the number of published-to-owner operations.
    pub fn len(&self) -> usize { self.len }
    /// 🏁 Reports complete release of owned backing.
    pub fn is_empty(&self) -> bool { self.pointer.is_none() && self.len == 0 }
    /// ♻️ Quotes the exact backing allocation for cancellation.
    pub fn next_demand(&self) -> Option<RetainedCloneGrant> {
        Some(RetainedCloneGrant { maximum_items: 1, maximum_release_bytes: if self.pointer.is_some() { self.layout()?.size() } else { 0 }, maximum_depth: 1, ..Default::default() })
    }
    /// ♻️ Releases the plain indexed records and backing as one paid allocation.
    pub fn close_step(&mut self, grant: RetainedCloneGrant) -> Option<(bool, RetainedCloneProgress)> {
        let demand = self.next_demand()?;
        if self.is_empty() { return Some((true, RetainedCloneProgress::default())); }
        if grant.maximum_items < 1 || grant.maximum_depth < 1 || grant.maximum_release_bytes < demand.maximum_release_bytes { return Some((false, RetainedCloneProgress::default())); }
        if let Some(pointer) = self.pointer.take() { unsafe { dealloc(pointer.as_ptr().cast(), self.layout()?); } }
        self.len = 0; self.binding = None;
        Some((true, RetainedCloneProgress { copied_items: 1, released_bytes: demand.maximum_release_bytes, ..Default::default() }))
    }
}

impl Drop for CanvasCompactScopeBuffer {
    fn drop(&mut self) {
        if !self.is_empty() && !std::thread::panicking() { panic!("Canvas scope operations abandoned before retirement"); }
    }
}
