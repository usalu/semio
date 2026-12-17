extern crate self as semio_renderer_wgpu_canvas2d_paint; extern crate self as semio_ui_draw_contract;
pub use canvas2d_paint::ScenePathSegment; pub use layer_retirement::CanvasLayerRetirementBlocker;
#[derive(Clone,Copy)] pub struct GroupMark(u64);
mod compact_scope_stack {

use crate::indexed_scope_planner::CanvasCompactScopeOp;
use semio_ui_draw_contract::GroupMark;

/// 📦 Keeps at most four group marks inline, without allocating per frame.
pub struct CanvasCompactScopeStack { entries: [Option<(CanvasCompactScopeOp, GroupMark)>; 4], len: usize }

impl Default for CanvasCompactScopeStack {
    fn default() -> Self { Self { entries: [None; 4], len: 0 } }
}

impl CanvasCompactScopeStack {
    /// 🏁 Reports a balanced scope stack.
    pub fn is_empty(&self) -> bool { self.len == 0 }
    /// 📏 Reports whether one more nesting level fits.
    pub fn can_begin(&self) -> bool { self.len < self.entries.len() }
    /// ♻️ Clears inline marks when the enclosing private draw is being retired.
    pub fn clear(&mut self) { self.entries = [None; 4]; self.len = 0; }
    /// 📥 Remembers one exact group or isolated-node opening.
    pub fn begin(&mut self, op: CanvasCompactScopeOp, mark: GroupMark) -> bool {
        if self.len == self.entries.len() || !matches!(op, CanvasCompactScopeOp::BeginGroup(_) | CanvasCompactScopeOp::BeginLayer(_)) { return false; }
        self.entries[self.len] = Some((op, mark)); self.len += 1; true
    }
    /// 📤 Removes only the matching innermost scope.
    pub fn peek_end(&self, op: CanvasCompactScopeOp) -> Option<GroupMark> {
        let index = self.len.checked_sub(1)?;
        let (open, mark) = self.entries[index]?;
        let matches = match (open, op) {
            (CanvasCompactScopeOp::BeginGroup(a), CanvasCompactScopeOp::EndGroup(b)) => a == b,
            (CanvasCompactScopeOp::BeginLayer(a), CanvasCompactScopeOp::EndLayer(b)) => a == b,
            _ => false,
        };
        if !matches { return None; }
        Some(mark)
    }
    /// 📤 Removes a scope after its draw operation has succeeded.
    pub fn end(&mut self, op: CanvasCompactScopeOp) -> Option<GroupMark> {
        let mark = self.peek_end(op)?;
        let index = self.len.checked_sub(1)?;
        self.entries[index] = None; self.len = index; Some(mark)
    }
    /// 🫥 Reports whether this paint is inside its own isolated node scope.
    pub fn isolates(&self, index: usize) -> bool {
        self.len.checked_sub(1).and_then(|at| self.entries[at]).is_some_and(|(op, _)| op == CanvasCompactScopeOp::BeginLayer(index))
    }
}

}
mod group_retirement {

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

}
mod source_retirement {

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

}
mod field_retirement {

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

}
mod parts_retirement {

use semio_framework_job::{RetainedCloneGrant, RetainedCloneProgress};
use std::mem::ManuallyDrop;
use crate::compact_scope_buffer::CanvasCompactScopeBuffer;
use crate::group_retirement::CanvasGroupListRetirement;
use crate::source_retirement::CanvasSourceListRetirement;
use crate::raster_retirement::CanvasRasterRequestsRetirement;
use crate::field_retirement::{CanvasTextRetirement, CanvasVectorRetirement};

/// 📦 Retains the transferred plan, ancestry, sources, requests, path and text until terminal.
pub struct CanvasPainterRetirementParts {
    plan: ManuallyDrop<CanvasCompactScopeBuffer>,
    groups: ManuallyDrop<CanvasGroupListRetirement>,
    sources: ManuallyDrop<CanvasSourceListRetirement>,
    raster: ManuallyDrop<CanvasRasterRequestsRetirement>,
    path: ManuallyDrop<CanvasVectorRetirement<semio_renderer_wgpu_canvas2d_paint::ScenePathSegment>>,
    text: ManuallyDrop<CanvasTextRetirement>,
}

impl CanvasPainterRetirementParts {
    /// 📥 Transfers existing owners without cloning their allocations.
    pub fn new(plan: CanvasCompactScopeBuffer, groups: CanvasGroupListRetirement, sources: CanvasSourceListRetirement, raster: CanvasRasterRequestsRetirement, path: CanvasVectorRetirement<semio_renderer_wgpu_canvas2d_paint::ScenePathSegment>, text: CanvasTextRetirement) -> Self {
        Self { plan: ManuallyDrop::new(plan), groups: ManuallyDrop::new(groups), sources: ManuallyDrop::new(sources), raster: ManuallyDrop::new(raster), path: ManuallyDrop::new(path), text: ManuallyDrop::new(text) }
    }

    /// 🏁 Completes only when every transferred child is terminal.
    pub fn is_empty(&self) -> bool {
        self.plan.is_empty() && self.groups.is_empty() && self.sources.is_empty() && self.raster.is_empty() && self.path.is_empty() && self.text.is_empty()
    }

    /// 📏 Quotes the next child unit without releasing anything.
    pub fn next_demand(&self) -> Option<RetainedCloneGrant> {
        if !self.plan.is_empty() { return self.plan.next_demand(); }
        if !self.groups.is_empty() { return self.groups.next_demand(); }
        if !self.sources.is_empty() { return self.sources.next_demand(); }
        if !self.raster.is_empty() { return self.raster.next_demand().ok(); }
        if !self.path.is_empty() { return self.path.next_demand(); }
        Some(self.text.next_demand())
    }

    /// 🧩 Advances one admitted unit while retaining all other children.
    pub fn close_step(&mut self, grant: RetainedCloneGrant) -> Option<(bool, RetainedCloneProgress)> {
        let progress = if !self.plan.is_empty() { self.plan.close_step(grant)?.1 }
            else if !self.groups.is_empty() { self.groups.close_step(grant)?.1 }
            else if !self.sources.is_empty() { self.sources.close_step(grant)?.1 }
            else if !self.raster.is_empty() { self.raster.close_step(grant).ok()?.1 }
            else if !self.path.is_empty() { self.path.close_step(grant)?.1 }
            else if !self.text.is_empty() { self.text.close_step(grant).1 }
            else { return Some((true, RetainedCloneProgress::default())); };
        Some((self.is_empty(), progress))
    }
}

impl Drop for CanvasPainterRetirementParts {
    fn drop(&mut self) {
        if self.is_empty() { unsafe {
            ManuallyDrop::drop(&mut self.plan); ManuallyDrop::drop(&mut self.groups);
            ManuallyDrop::drop(&mut self.sources); ManuallyDrop::drop(&mut self.raster);
            ManuallyDrop::drop(&mut self.path); ManuallyDrop::drop(&mut self.text);
        } }
        else if !std::thread::panicking() { panic!("Canvas painter parts abandoned before retirement"); }
    }
}

}
#[derive(Default)]
pub struct CanvasRasterRequests {
    requests: std::collections::VecDeque<CanvasRasterRequest>,
    source_bytes: usize,
    max_requests: usize,
    max_source_bytes: usize,
}


impl CanvasRasterRequests { fn new(max_requests:usize,max_source_bytes:usize)->Self { Self {max_requests,max_source_bytes,..Default::default()} } }
pub struct CanvasRasterRequest {
    surface_id: String,
    layer_id: String,
    source: String,
    key: String,
    asset_source: Option<usize>,
}

/// 🚫 Refuses collection without changing the existing private requests.
#[derive(Debug, PartialEq, Eq)]
pub enum CanvasRasterRequestError {
    Capacity,
    Invalid,
    DuplicateKey,
}


pub(crate) mod raster_retirement {
use super::*;

/// 📦 Owns a private collector until every request and its queue backing have retired.
pub struct CanvasRasterRequestsRetirement {
    owner: std::mem::ManuallyDrop<CanvasRasterRequests>,
}

impl CanvasRasterRequestsRetirement {
    /// 📥 Transfers the original collector without copying or publishing.
    pub fn new(owner: CanvasRasterRequests) -> Self { Self { owner: std::mem::ManuallyDrop::new(owner) } }

    /// 🏁 Includes the queue allocation in terminal ownership.
    pub fn is_empty(&self) -> bool { self.owner.requests.is_empty() && self.owner.requests.capacity() == 0 }

    /// 📏 Quotes the next single original request allocation or queue backing.
    pub fn next_demand(&self) -> Result<semio_framework_job::RetainedCloneGrant, CanvasRasterRequestError> {
        if self.is_empty() { return Ok(Default::default()); }
        let release = if let Some(request) = self.owner.requests.back() {
            [&request.surface_id, &request.layer_id, &request.source, &request.key].into_iter().find(|value| value.capacity() != 0).map_or(0, String::capacity)
        } else {
            self.owner.requests.capacity().checked_mul(std::mem::size_of::<CanvasRasterRequest>()).ok_or(CanvasRasterRequestError::Capacity)?
        };
        Ok(semio_framework_job::RetainedCloneGrant { maximum_items: 1, maximum_release_bytes: release, maximum_depth: 1, ..Default::default() })
    }

    /// 🧩 Releases one quoted allocation or one empty request after admission.
    pub fn close_step(&mut self, grant: semio_framework_job::RetainedCloneGrant) -> Result<(bool, semio_framework_job::RetainedCloneProgress), CanvasRasterRequestError> {
        let demand = self.next_demand()?;
        if self.is_empty() { return Ok((true, Default::default())); }
        if grant.maximum_items < demand.maximum_items || grant.maximum_release_bytes < demand.maximum_release_bytes || grant.maximum_depth < demand.maximum_depth { return Ok((false, Default::default())); }
        if let Some(request) = self.owner.requests.back_mut() {
            let (field, counted) = if request.surface_id.capacity() != 0 { (&mut request.surface_id, true) }
                else if request.layer_id.capacity() != 0 { (&mut request.layer_id, true) }
                else if request.source.capacity() != 0 { (&mut request.source, true) }
                else if request.key.capacity() != 0 { (&mut request.key, false) }
                else { self.owner.requests.pop_back(); return Ok((false, semio_framework_job::RetainedCloneProgress { copied_items: 1, ..Default::default() })); };
            let length = field.len();
            drop(std::mem::take(field));
            if counted { self.owner.source_bytes -= length; }
        } else {
            drop(std::mem::take(&mut self.owner.requests));
        }
        Ok((self.is_empty(), semio_framework_job::RetainedCloneProgress { copied_items: 1, released_bytes: demand.maximum_release_bytes, ..Default::default() }))
    }
}

impl Drop for CanvasRasterRequestsRetirement {
    fn drop(&mut self) {
        if self.is_empty() { unsafe { std::mem::ManuallyDrop::drop(&mut self.owner) } }
        else if !std::thread::panicking() { panic!("Canvas raster requests abandoned before retirement"); }
    }
}

}

mod actual_painter {use super::*;
#[derive(Clone,Copy,Default)] struct Rect {x:f32,y:f32,w:f32,h:f32}
#[derive(Clone,Copy,Default)] struct Viewport {x:f32,y:f32,zoom:f32}
struct CanvasPaintOrder { inner:Rect, vectors:bool }
pub struct CanvasGroupPainter {
    layers: Vec<CanvasLayer>,
    ops: crate::compact_scope_buffer::CanvasCompactScopeBuffer,
    sources: Vec<(String, String)>,
    requests: Option<CanvasRasterRequests>,
    stack: crate::compact_scope_stack::CanvasCompactScopeStack,
    order: Option<CanvasPaintOrder>,
    viewport: Viewport,
    inner: Rect,
    item_limit: usize,
    byte_limit: usize,
    index: usize,
    serial: u64,
    phase: u8,
    overlay: bool,
    checkerboard: bool,
    empty: bool,
}

/// ❌ A child close encountered ownership which cannot yet be quoted.
pub enum CanvasPainterCloseError { Capacity, Layer(semio_renderer_wgpu_scene_state::CanvasLayerRetirementBlocker) }

/// 🧯 Preserves the exact close or effect failure and any completed original units.
pub enum CanvasPainterBatchError { Close(CanvasPainterCloseError), Effect(semio_framework_value::ValueError) }
/// 🧾 Keeps the partial receipt with its original close failure.
pub struct CanvasPainterBatchFailure { pub error:CanvasPainterBatchError, pub progress:semio_framework_job::RetainedCloneProgress }
impl CanvasPainterBatchFailure {
    /// 📤 Transfers the original effect failure or a typed-close classification with its receipt.
    pub fn into_value_error(self)->semio_framework_value::ValueError { match self.error {CanvasPainterBatchError::Effect(error)=>error.with_retained_progress(self.progress),CanvasPainterBatchError::Close(CanvasPainterCloseError::Capacity)=>semio_framework_value::ValueError::invariant("Canvas painter retirement capacity").with_retained_progress(self.progress),CanvasPainterBatchError::Close(CanvasPainterCloseError::Layer(_))=>semio_framework_value::ValueError::invariant("Canvas layer retirement capacity").with_retained_progress(self.progress)} }
}

/// ⏳ One admitted Canvas painter close result.
pub enum CanvasPainterCloseStep { Pending, Complete }

/// 📦 Retains the original painter while its measured child slices retire.
pub struct CanvasPainterClose {
    painter: std::mem::ManuallyDrop<CanvasGroupPainter>,
    parts: std::mem::ManuallyDrop<crate::parts_retirement::CanvasPainterRetirementParts>,
    layer: Option<semio_renderer_wgpu_scene_state::CanvasLayerRetirement>,
    terminal: bool,
}

impl CanvasGroupPainter {
    /// 📏 Quotes the fixed ownership transfer needed to begin cancellation.
    pub fn close_begin_demand() -> semio_framework_job::RetainedCloneGrant {
        semio_framework_job::RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: std::mem::size_of::<CanvasPainterClose>() + std::mem::size_of::<CanvasGroupPainter>(), maximum_depth: 1, ..Default::default() }
    }

    /// 📥 Transfers the painter and first layer slices without freeing their allocations.
    pub fn begin_close(self, grant: semio_framework_job::RetainedCloneGrant) -> Result<(CanvasPainterClose, semio_framework_job::RetainedCloneProgress), Self> {
        let demand = Self::close_begin_demand();
        if grant.maximum_items < demand.maximum_items || grant.maximum_copy_bytes < demand.maximum_copy_bytes || grant.maximum_depth < demand.maximum_depth { return Err(self); }
        let mut painter = std::mem::ManuallyDrop::new(self);
        let plan = std::mem::take(&mut painter.ops);
        let sources = crate::source_retirement::CanvasSourceListRetirement::new(std::mem::take(&mut painter.sources));
        let raster = crate::raster_retirement::CanvasRasterRequestsRetirement::new(painter.requests.take().unwrap_or_default());
        let (groups, path, text) = if let Some(layer) = painter.layers.last_mut() {
            (std::mem::take(&mut layer.groups), layer.segments.take().unwrap_or_default(), layer.text.take())
        } else { (Vec::new(), Vec::new(), None) };
        let groups = crate::group_retirement::CanvasGroupListRetirement::new(groups);
        let path = crate::field_retirement::CanvasVectorRetirement::new(path);
        let text = crate::field_retirement::CanvasTextRetirement::new(text);
        let parts = crate::parts_retirement::CanvasPainterRetirementParts::new(plan, groups, sources, raster, path, text);
        Ok((CanvasPainterClose { painter, parts: std::mem::ManuallyDrop::new(parts), layer: None, terminal: false }, semio_framework_job::RetainedCloneProgress { copied_items: 1, copied_bytes: demand.maximum_copy_bytes, ..Default::default() }))
    }
}

impl CanvasPainterClose {
    /// 📏 Quotes the next close unit or describes the retained unsupported JSON.
    pub fn next_demand(&self) -> Result<semio_framework_job::RetainedCloneGrant, CanvasPainterCloseError> {
        use semio_framework_job::RetainedCloneGrant;
        if self.terminal { return Ok(RetainedCloneGrant::default()); }
        if !self.parts.is_empty() { return self.parts.next_demand().ok_or(CanvasPainterCloseError::Capacity); }
        if let Some(layer) = self.layer.as_ref() { return layer.next_demand().map_err(CanvasPainterCloseError::Layer); }
        if !self.painter.layers.is_empty() {
            let bytes = std::mem::size_of::<semio_renderer_wgpu_scene_state::CanvasLayer>().checked_add(std::mem::size_of::<semio_renderer_wgpu_scene_state::CanvasLayerRetirement>()).ok_or(CanvasPainterCloseError::Capacity)?;
            return Ok(RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: bytes, maximum_depth: 1, ..Default::default() });
        }
        if self.painter.layers.capacity() != 0 {
            let bytes = self.painter.layers.capacity().checked_mul(std::mem::size_of::<semio_renderer_wgpu_scene_state::CanvasLayer>()).ok_or(CanvasPainterCloseError::Capacity)?;
            return Ok(RetainedCloneGrant { maximum_items: 1, maximum_release_bytes: bytes, maximum_depth: 1, ..Default::default() });
        }
        if !self.painter.stack.is_empty() { return Ok(RetainedCloneGrant { maximum_items: 1, maximum_depth: 1, ..Default::default() }); }
        Ok(RetainedCloneGrant { maximum_items: 1, maximum_depth: 1, ..Default::default() })
    }

    /// 🧩 Advances one admitted unit and keeps the remaining painter private.
    pub fn close_step(&mut self, grant: semio_framework_job::RetainedCloneGrant) -> Result<(CanvasPainterCloseStep, semio_framework_job::RetainedCloneProgress), CanvasPainterCloseError> {
        use semio_framework_job::RetainedCloneProgress;
        let demand = self.next_demand()?;
        if self.terminal { return Ok((CanvasPainterCloseStep::Complete, RetainedCloneProgress::default())); }
        if grant.maximum_items < demand.maximum_items || grant.maximum_copy_bytes < demand.maximum_copy_bytes || grant.maximum_release_bytes < demand.maximum_release_bytes || grant.maximum_depth < demand.maximum_depth { return Ok((CanvasPainterCloseStep::Pending, RetainedCloneProgress::default())); }
        if !self.parts.is_empty() { let (_, progress) = self.parts.close_step(grant).ok_or(CanvasPainterCloseError::Capacity)?; return Ok((CanvasPainterCloseStep::Pending, progress)); }
        if let Some(layer) = self.layer.as_mut() {
            let (done, progress) = layer.close_step(grant).map_err(CanvasPainterCloseError::Layer)?;
            if done { self.layer = None; }
            return Ok((CanvasPainterCloseStep::Pending, progress));
        }
        if let Some(layer) = self.painter.layers.pop() {
            self.layer = Some(semio_renderer_wgpu_scene_state::CanvasLayerRetirement::new(layer));
            return Ok((CanvasPainterCloseStep::Pending, RetainedCloneProgress { copied_items: 1, copied_bytes: demand.maximum_copy_bytes, ..Default::default() }));
        }
        if self.painter.layers.capacity() != 0 { drop(std::mem::take(&mut self.painter.layers)); }
        else if !self.painter.stack.is_empty() { self.painter.stack.clear(); }
        else {
            unsafe { std::mem::ManuallyDrop::drop(&mut self.parts); std::mem::ManuallyDrop::drop(&mut self.painter); }
            self.terminal = true;
            return Ok((CanvasPainterCloseStep::Complete, RetainedCloneProgress { copied_items: 1, ..Default::default() }));
        }
        Ok((CanvasPainterCloseStep::Pending, RetainedCloneProgress { copied_items: 1, released_bytes: demand.maximum_release_bytes, ..Default::default() }))
    }

    /// 🔂 Retires a bounded run on one original effect with exact partial receipts.
    pub fn close_batch(&mut self,effect:&mut semio_framework_value::RetainedAllocationEffect<'_>,maximum_steps:usize)->Result<(CanvasPainterCloseStep,semio_framework_job::RetainedCloneProgress),CanvasPainterBatchFailure>{
        use semio_framework_job::RetainedCloneProgress;
        let mut left=effect.grant();let mut total=RetainedCloneProgress::default();
        let overhead=std::mem::size_of::<semio_framework_job::RetainedCloneGrant>()+std::mem::size_of::<RetainedCloneProgress>()+std::mem::size_of::<CanvasPainterCloseStep>()+std::mem::size_of::<usize>();
        let limit=if self.parts.is_empty(){maximum_steps.min(16)}else{maximum_steps.min(1)};
        for _ in 0..limit {
            let demand=self.next_demand().map_err(|error|CanvasPainterBatchFailure{error:CanvasPainterBatchError::Close(error),progress:total})?;
            if self.terminal{return Ok((CanvasPainterCloseStep::Complete,total))}
            let Some(copy)=demand.maximum_copy_bytes.checked_add(overhead) else{return Err(CanvasPainterBatchFailure{error:CanvasPainterBatchError::Close(CanvasPainterCloseError::Capacity),progress:total})};
            let Some(items)=demand.maximum_items.checked_add(1) else{return Err(CanvasPainterBatchFailure{error:CanvasPainterBatchError::Close(CanvasPainterCloseError::Capacity),progress:total})};
            if left.maximum_items<items||left.maximum_copy_bytes<copy||left.maximum_capacity_bytes<demand.maximum_capacity_bytes||left.maximum_release_bytes<demand.maximum_release_bytes||left.maximum_depth<demand.maximum_depth{return Ok((CanvasPainterCloseStep::Pending,total))}
            match effect.performed(1){Ok(true)=>{},Ok(false)=>return Ok((CanvasPainterCloseStep::Pending,total)),Err(error)=>return Err(CanvasPainterBatchFailure{error:CanvasPainterBatchError::Effect(error),progress:total})}
            let (step,mut progress)=self.close_step(demand).map_err(|error|CanvasPainterBatchFailure{error:CanvasPainterBatchError::Close(error),progress:total})?;
            let header=RetainedCloneProgress{copied_items:1,copied_bytes:overhead,..Default::default()};
            progress=progress.checked_add(header).map_err(|error|CanvasPainterBatchFailure{error:CanvasPainterBatchError::Effect(error),progress:total})?;
            total=total.checked_add(progress).map_err(|error|CanvasPainterBatchFailure{error:CanvasPainterBatchError::Effect(error),progress:total})?;
            if progress.copied_items>left.maximum_items||progress.copied_bytes>left.maximum_copy_bytes||progress.retained_capacity_bytes>left.maximum_capacity_bytes||progress.released_bytes>left.maximum_release_bytes{return Err(CanvasPainterBatchFailure{error:CanvasPainterBatchError::Close(CanvasPainterCloseError::Capacity),progress:total})}
            left.maximum_items-=progress.copied_items;left.maximum_copy_bytes-=progress.copied_bytes;left.maximum_capacity_bytes-=progress.retained_capacity_bytes;left.maximum_release_bytes-=progress.released_bytes;
            if matches!(step,CanvasPainterCloseStep::Complete){return Ok((step,total))}
        }
        Ok((CanvasPainterCloseStep::Pending,total))
    }

    /// 🔎 Reports how many original layers remain under this owner.
    pub fn remaining_layers(&self) -> usize { if self.terminal { 0 } else { self.painter.layers.len() + usize::from(self.layer.is_some()) } }
}

impl Drop for CanvasPainterClose {
    fn drop(&mut self) {
        if !self.terminal && !std::thread::panicking() { panic!("Canvas painter close still owns its unretired remainder"); }
    }
}

pub fn from_fixture(value:super::CanvasGroupPainter)->CanvasGroupPainter { CanvasGroupPainter {layers:value.layers,ops:value.ops,sources:value.rasters,requests:Some(Default::default()),stack:Default::default(),order:None,viewport:Default::default(),inner:Default::default(),item_limit:0,byte_limit:0,index:0,serial:0,phase:0,overlay:false,checkerboard:false,empty:false} }

}

mod actual_grouped {use super::*; use actual_painter::{CanvasGroupPainter,CanvasPainterClose,CanvasPainterCloseStep};
#[derive(Clone,Copy)] struct StagedHitReservation;
fn covers(a:RetainedCloneGrant,b:RetainedCloneGrant)->bool{fixture_grant_covers(a,b)}
enum MountedPainter {
    Private(CanvasGroupPainter),
    Retiring(CanvasPainterClose),
    Empty,
}
pub struct CanvasGroupedMountedScene {
    painter: MountedPainter,
    source_claim: crate::canvas_mounted_source_acquire::CanvasMountedSourceClaim,
    update: CanvasSceneUpdate,
    bounds: Rect,
    hit_control: Option<String>,
    staged_hit: Option<StagedHitReservation>,
    rendered: bool,
    awaiting_rasters: bool,
}
impl CanvasGroupedMountedScene {
    fn close_original(&mut self,effect:&mut semio_framework_value::RetainedAllocationEffect<'_>)->Result<(bool,RetainedCloneProgress),semio_framework_value::ValueError>{
        if self.hit_control.is_none() {
            if let MountedPainter::Retiring(close)=&mut self.painter {
                let (state,progress)=close.close_batch(effect,16).map_err(|failure|failure.into_value_error())?;
                if matches!(state,CanvasPainterCloseStep::Complete){self.painter=MountedPainter::Empty;return Ok((true,progress))}
                return Ok((false,progress));
            }
        }
        let grant=effect.grant();let demand=self.next_close_demand();
        if !covers(grant,demand)||!effect.performed(1)?{return Ok((false,Default::default()))}
        Ok(self.close_step(demand))
    }


    fn next_close_demand(&self) -> RetainedCloneGrant {
        if let Some(control) = self.hit_control.as_ref() {
            return RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: std::mem::size_of::<String>(),
                maximum_release_bytes: control.capacity(), maximum_depth: 1, ..Default::default() };
        }
        match &self.painter {
            MountedPainter::Private(_) => CanvasGroupPainter::close_begin_demand(),
            MountedPainter::Retiring(close) => close.next_demand().unwrap_or_default(),
            MountedPainter::Empty => Default::default(),
        }
    }

    fn close_step(&mut self, grant: RetainedCloneGrant) -> (bool, RetainedCloneProgress) {
        let demand = self.next_close_demand();
        if !covers(grant, demand) {
            return (false, Default::default());
        }
        if let Some(control) = self.hit_control.take() {
            drop(control);
            return (false, RetainedCloneProgress { copied_items: 1, copied_bytes: demand.maximum_copy_bytes,
                released_bytes: demand.maximum_release_bytes, ..Default::default() });
        }
        match &mut self.painter {
            MountedPainter::Empty => (true, Default::default()),
            MountedPainter::Retiring(close) => match close.close_step(grant) {
                Ok((CanvasPainterCloseStep::Complete, progress)) => {
                    self.painter = MountedPainter::Empty;
                    (true, progress)
                }
                Ok((_, progress)) => (false, progress),
                Err(_) => (false, Default::default()),
            },
            MountedPainter::Private(_) => {
                let MountedPainter::Private(painter) = std::mem::replace(&mut self.painter, MountedPainter::Empty) else { unreachable!() };
                match painter.begin_close(grant) {
                    Ok((close, progress)) => {
                        self.painter = MountedPainter::Retiring(close);
                        (false, progress)
                    }
                    Err(painter) => {
                        self.painter = MountedPainter::Private(painter);
                        (false, Default::default())
                    }
                }
            }
        }
    }
pub fn fixture(painter:CanvasGroupPainter,update:CanvasSceneUpdate)->Self {Self{painter:MountedPainter::Private(painter),source_claim:canvas_mounted_source_acquire::CanvasMountedSourceClaim{node:3,document:4,window_generation:5,document_generation:6,component_generation:7,content_revision:8,source_stamp:0,tree_incarnation:0,layout_epoch:0},update,bounds:Rect{w:120.0,h:120.0},hit_control:Some("view".to_owned()),staged_hit:None,rendered:false,awaiting_rasters:false}}
pub fn fixture_update(self)->CanvasSceneUpdate {self.update}
pub fn fixture_original(&mut self,effect:&mut semio_framework_value::RetainedAllocationEffect<'_>)->Result<(bool,RetainedCloneProgress),semio_framework_value::ValueError>{self.close_original(effect)}
pub fn fixture_quote(&self)->RetainedCloneGrant {self.next_close_demand()}
pub fn fixture_close(&mut self,grant:RetainedCloneGrant)->(bool,RetainedCloneProgress){self.close_step(grant)}
}
}
