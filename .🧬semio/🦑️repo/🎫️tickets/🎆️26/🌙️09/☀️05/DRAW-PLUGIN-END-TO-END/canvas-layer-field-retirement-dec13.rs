//! ♻️ Incrementally retire first-party Canvas text and vector fields.

use semio_framework_job::{RetainedCloneGrant, RetainedCloneProgress};
use std::mem::{ManuallyDrop, size_of};

/// 🧩 An item whose owned children can retire independently.
pub trait CanvasRetireItem {
    fn terminal_is_empty(&self) -> bool;
    fn next_item_demand(&self) -> RetainedCloneGrant;
    fn retire_item_step(&mut self) -> RetainedCloneProgress;
}

fn one(release: usize, depth: usize) -> RetainedCloneGrant {
    RetainedCloneGrant { maximum_items: 1, maximum_release_bytes: release, maximum_depth: depth, ..Default::default() }
}
fn fits(grant: RetainedCloneGrant, demand: RetainedCloneGrant) -> bool {
    grant.maximum_items >= demand.maximum_items && grant.maximum_release_bytes >= demand.maximum_release_bytes && grant.maximum_depth >= demand.maximum_depth
}

macro_rules! scalar_item {
    ($($t:ty),*) => { $(impl CanvasRetireItem for $t {
        fn terminal_is_empty(&self) -> bool { true }
        fn next_item_demand(&self) -> RetainedCloneGrant { RetainedCloneGrant::default() }
        fn retire_item_step(&mut self) -> RetainedCloneProgress { RetainedCloneProgress::default() }
    })* };
}
scalar_item!(u8, f64, [f64; 2], [[f64; 2]; 4]);

impl CanvasRetireItem for semio_renderer_wgpu_scene_state::CanvasTextFieldJson {
    fn terminal_is_empty(&self) -> bool { self.content.as_ref().is_none_or(|value| value.capacity() == 0) }
    fn next_item_demand(&self) -> RetainedCloneGrant { one(self.content.as_ref().map_or(0, String::capacity), 1) }
    fn retire_item_step(&mut self) -> RetainedCloneProgress {
        let value = self.content.as_mut().expect("nonempty text owner");
        let bytes = value.capacity(); drop(std::mem::take(value));
        RetainedCloneProgress { copied_items: 1, released_bytes: bytes, ..Default::default() }
    }
}

impl CanvasRetireItem for semio_renderer_wgpu_canvas2d_paint::ScenePathSegment {
    fn terminal_is_empty(&self) -> bool { self.kind.capacity() == 0 }
    fn next_item_demand(&self) -> RetainedCloneGrant { one(self.kind.capacity(), 1) }
    fn retire_item_step(&mut self) -> RetainedCloneProgress {
        let bytes = self.kind.capacity(); drop(std::mem::take(&mut self.kind));
        RetainedCloneProgress { copied_items: 1, released_bytes: bytes, ..Default::default() }
    }
}

/// 📦 Owns a vector and retires each child before its backing allocation.
pub struct CanvasVectorRetirement<T: CanvasRetireItem> { items: ManuallyDrop<Vec<T>> }

impl<T: CanvasRetireItem> CanvasVectorRetirement<T> {
    /// 📥 Transfers the original vector without copying.
    pub fn new(items: Vec<T>) -> Self { Self { items: ManuallyDrop::new(items) } }
    /// 🏁 Includes vector capacity in terminal ownership.
    pub fn is_empty(&self) -> bool { self.items.is_empty() && self.items.capacity() == 0 }
    /// 📏 Quotes the next item or one backing allocation.
    pub fn next_demand(&self) -> Option<RetainedCloneGrant> {
        if self.is_empty() { return Some(RetainedCloneGrant::default()); }
        if let Some(item) = self.items.last() {
            if item.terminal_is_empty() { return Some(one(0, 1)); }
            let mut demand = item.next_item_demand(); demand.maximum_depth = demand.maximum_depth.checked_add(1)?; return Some(demand);
        }
        Some(one(self.items.capacity().checked_mul(size_of::<T>())?, 1))
    }
    /// 🧩 Retires one admitted child, empty item or vector allocation.
    pub fn close_step(&mut self, grant: RetainedCloneGrant) -> Option<(bool, RetainedCloneProgress)> {
        let demand = self.next_demand()?;
        if self.is_empty() { return Some((true, RetainedCloneProgress::default())); }
        if !fits(grant, demand) { return Some((false, RetainedCloneProgress::default())); }
        let progress = if let Some(item) = self.items.last_mut() {
            if item.terminal_is_empty() { self.items.pop(); RetainedCloneProgress { copied_items: 1, ..Default::default() } }
            else { item.retire_item_step() }
        } else {
            drop(std::mem::take(&mut *self.items));
            RetainedCloneProgress { copied_items: 1, released_bytes: demand.maximum_release_bytes, ..Default::default() }
        };
        Some((self.is_empty(), progress))
    }
}

impl<T: CanvasRetireItem> Drop for CanvasVectorRetirement<T> {
    fn drop(&mut self) {
        if self.is_empty() { unsafe { ManuallyDrop::drop(&mut self.items) } }
        else if !std::thread::panicking() { panic!("Canvas vector abandoned before retirement"); }
    }
}

/// 📦 Owns an optional text field until its string has retired.
pub struct CanvasTextRetirement { text: ManuallyDrop<Option<semio_renderer_wgpu_scene_state::CanvasTextFieldJson>> }

impl CanvasTextRetirement {
    /// 📥 Transfers the text field without cloning.
    pub fn new(text: Option<semio_renderer_wgpu_scene_state::CanvasTextFieldJson>) -> Self { Self { text: ManuallyDrop::new(text) } }
    /// 🏁 Reports terminal ownership.
    pub fn is_empty(&self) -> bool { self.text.is_none() }
    /// 📏 Quotes one text string or an empty field.
    pub fn next_demand(&self) -> RetainedCloneGrant {
        match self.text.as_ref() {
            None => RetainedCloneGrant::default(),
            Some(text) if text.terminal_is_empty() => one(0, 1),
            Some(text) => { let mut demand = text.next_item_demand(); demand.maximum_depth = 2; demand }
        }
    }
    /// 🧩 Retires one admitted text allocation or the empty field.
    pub fn close_step(&mut self, grant: RetainedCloneGrant) -> (bool, RetainedCloneProgress) {
        let demand = self.next_demand();
        if self.is_empty() { return (true, RetainedCloneProgress::default()); }
        if !fits(grant, demand) { return (false, RetainedCloneProgress::default()); }
        let text = self.text.as_mut().expect("owned text");
        let progress = if text.terminal_is_empty() { self.text.take(); RetainedCloneProgress { copied_items: 1, ..Default::default() } } else { text.retire_item_step() };
        (self.is_empty(), progress)
    }
}

impl Drop for CanvasTextRetirement {
    fn drop(&mut self) {
        if self.is_empty() { unsafe { ManuallyDrop::drop(&mut self.text) } }
        else if !std::thread::panicking() { panic!("Canvas text abandoned before retirement"); }
    }
}
