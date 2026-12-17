//! 🧭 Incremental Canvas scope planning with a paid, bounded-probe group index.

use semio_framework_job::{RetainedCloneGrant, RetainedCloneProgress};
use semio_renderer_wgpu_scene_state::{CanvasLayer, CanvasScopeError};
use std::{alloc::{Layout, alloc, dealloc}, mem::{ManuallyDrop, MaybeUninit, size_of}, ptr::NonNull};

/// 📍 A group is referenced by its original layer and ancestry depth.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CanvasGroupIndex { pub layer: usize, pub depth: usize }

/// 📜 Compact operations refer to the unchanged input instead of cloning names.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CanvasCompactScopeOp { BeginGroup(CanvasGroupIndex), EndGroup(CanvasGroupIndex), BeginLayer(usize), Paint(usize), EndLayer(usize) }

/// ❌ A plan or its explicitly bounded index was refused.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CanvasIndexedPlanError { Scope(CanvasScopeError), Capacity, Allocation, ProbeLimit }

/// ⏩ One bounded planning step.
#[derive(Debug, PartialEq, Eq)]
pub enum CanvasIndexedPlanStep { Pending, Operation(CanvasCompactScopeOp), Complete, Rejected(CanvasIndexedPlanError), Cancelled }

#[derive(Clone, Copy)] struct IndexEntry { hash: u64, first: CanvasGroupIndex, last_layer: usize }
#[derive(Clone, Copy)] enum AfterCompare { Lookup, Ancestor, Common }
#[derive(Clone, Copy)] enum Phase { Count, Allocate, Initialize, ValidateLayer, Group, Hash, Probe, Ancestor, EmitLayer, Common, Close, Open, NodeBegin, Paint, NodeEnd, CloseAll, Compare(CanvasGroupIndex, CanvasGroupIndex, usize, AfterCompare), Done, Rejected, Cancelled }

/// 📦 Owns the exact layer snapshot and compact index until admitted release.
pub struct CanvasIndexedScopePlanner {
    layers: ManuallyDrop<Vec<CanvasLayer>>,
    input_taken: bool,
    index: Option<NonNull<MaybeUninit<Option<IndexEntry>>>>,
    slots: usize,
    initialized: usize,
    count: usize,
    max_depth: usize,
    phase: Phase,
    error: Option<CanvasIndexedPlanError>,
    layer: usize,
    previous_visible: Option<usize>,
    depth: usize,
    ancestor: usize,
    matched_slot: usize,
    hash: u64,
    hash_offset: usize,
    probe: usize,
    isolated: bool,
    reentry: bool,
    open: [CanvasGroupIndex; 4],
    open_len: usize,
    common: usize,
}

/// 🔒 The index allocation is uniquely owned and only accessed through the planner.
unsafe impl Send for CanvasIndexedScopePlanner {}
const _: fn() = || { fn require_send<T: Send>() {} require_send::<CanvasLayer>(); };

fn visible(layer: &CanvasLayer) -> bool { layer.role.as_deref() != Some("meta") && layer.visible != Some(false) }
fn opacity_valid(opacity: f32) -> bool { opacity.is_finite() && (0.0..=1.0).contains(&opacity) }
fn blend_valid(mode: &str) -> bool { matches!(mode, "normal" | "multiply" | "screen" | "overlay" | "darken" | "lighten" | "color-dodge" | "color-burn" | "hard-light" | "soft-light" | "difference" | "exclusion" | "hue" | "saturation" | "color" | "luminosity") }

impl CanvasIndexedScopePlanner {
    /// 📥 Takes the original immutable input and clamps the nesting authority to four.
    pub fn new(layers: Vec<CanvasLayer>, max_depth: usize) -> Self {
        Self { layers: ManuallyDrop::new(layers), input_taken: false, index: None, slots: 0, initialized: 0, count: 0, max_depth: max_depth.min(4), phase: Phase::Count, error: None, layer: 0, previous_visible: None, depth: 0, ancestor: 0, matched_slot: 0, hash: 0, hash_offset: 0, probe: 0, isolated: false, reentry: false, open: [CanvasGroupIndex { layer: 0, depth: 0 }; 4], open_len: 0, common: 0 }
    }

    /// 📖 Borrows the retained snapshot while compact operations are consumed.
    pub fn input(&self) -> Option<&[CanvasLayer]> { if self.input_taken { None } else { Some(&self.layers) } }

    fn layout(&self) -> Option<Layout> { Layout::array::<MaybeUninit<Option<IndexEntry>>>(self.slots).ok() }
    fn slot(&self, index: usize) -> Option<IndexEntry> { unsafe { self.index.expect("paid index").as_ptr().add(index).read().assume_init() } }
    fn write_slot(&mut self, index: usize, entry: Option<IndexEntry>) { unsafe { self.index.expect("paid index").as_ptr().add(index).write(MaybeUninit::new(entry)); } }
    fn here(&self) -> CanvasGroupIndex { CanvasGroupIndex { layer: self.layer, depth: self.depth } }
    fn reject(&mut self, error: CanvasIndexedPlanError) -> CanvasIndexedPlanStep { self.error = Some(error.clone()); self.phase = Phase::Rejected; CanvasIndexedPlanStep::Rejected(error) }
    fn compare(&mut self, left: CanvasGroupIndex, right: CanvasGroupIndex, after: AfterCompare) { self.phase = Phase::Compare(left, right, 0, after); }

    /// 📏 Quotes fixed cursor work, a 64-byte identity chunk and any one-time index backing.
    pub fn next_demand(&self) -> Option<RetainedCloneGrant> {
        let capacity = if matches!(self.phase, Phase::Allocate) && self.count != 0 { self.layout()?.size() } else { 0 };
        Some(RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: size_of::<Self>().checked_add(128)?, maximum_capacity_bytes: capacity, maximum_depth: 1, ..Default::default() })
    }

    /// 🛑 Stops planning without releasing the original input or index.
    pub fn cancel(&mut self) { if !matches!(self.phase, Phase::Done | Phase::Rejected) { self.phase = Phase::Cancelled; } }

    /// ♻️ Quotes the index allocation after planning stops.
    pub fn next_close_demand(&self) -> Option<RetainedCloneGrant> {
        if !matches!(self.phase, Phase::Done | Phase::Rejected | Phase::Cancelled) { return None; }
        Some(RetainedCloneGrant { maximum_items: 1, maximum_release_bytes: if self.index.is_some() { self.layout()?.size() } else { 0 }, maximum_depth: 1, ..Default::default() })
    }

    /// ♻️ Releases only the paid index backing, preserving the original input.
    pub fn close_index_step(&mut self, grant: RetainedCloneGrant) -> Option<(bool, RetainedCloneProgress)> {
        let demand = self.next_close_demand()?;
        if self.index.is_none() { return Some((true, RetainedCloneProgress::default())); }
        if grant.maximum_items < 1 || grant.maximum_depth < 1 || grant.maximum_release_bytes < demand.maximum_release_bytes { return Some((false, RetainedCloneProgress::default())); }
        let pointer = self.index.take().expect("paid index");
        unsafe { dealloc(pointer.as_ptr().cast(), self.layout()?); }
        Some((true, RetainedCloneProgress { copied_items: 1, released_bytes: demand.maximum_release_bytes, ..Default::default() }))
    }

    /// 📤 Transfers the original input after the compact index has retired.
    pub fn take_input(&mut self, grant: RetainedCloneGrant) -> Option<(Vec<CanvasLayer>, RetainedCloneProgress)> {
        let bytes = size_of::<Vec<CanvasLayer>>();
        if self.input_taken || self.index.is_some() || !matches!(self.phase, Phase::Done | Phase::Rejected | Phase::Cancelled) || grant.maximum_items == 0 || grant.maximum_depth == 0 || grant.maximum_copy_bytes < bytes { return None; }
        self.input_taken = true;
        Some((std::mem::take(&mut *self.layers), RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, ..Default::default() }))
    }

    /// 🧩 Performs one bounded step and emits no operations before full validation.
    pub fn step(&mut self, grant: RetainedCloneGrant) -> (CanvasIndexedPlanStep, RetainedCloneProgress) {
        let Some(demand) = self.next_demand() else { return (self.reject(CanvasIndexedPlanError::Capacity), RetainedCloneProgress::default()) };
        if grant.maximum_items < 1 || grant.maximum_depth < 1 || grant.maximum_copy_bytes < demand.maximum_copy_bytes || grant.maximum_capacity_bytes < demand.maximum_capacity_bytes { return (CanvasIndexedPlanStep::Pending, RetainedCloneProgress::default()); }
        let (step, allocated) = self.advance();
        (step, RetainedCloneProgress { copied_items: 1, copied_bytes: demand.maximum_copy_bytes, retained_capacity_bytes: allocated, ..Default::default() })
    }

    fn advance(&mut self) -> (CanvasIndexedPlanStep, usize) {
        use CanvasCompactScopeOp as Op; use CanvasIndexedPlanStep as Step;
        macro_rules! fail { ($error:expr) => { return (self.reject($error), 0) }; }
        match self.phase {
            Phase::Count => {
                if self.layer == self.layers.len() {
                    self.layer = 0;
                    if self.count == 0 { self.phase = Phase::ValidateLayer; }
                    else if let Some(slots) = self.count.checked_mul(2).and_then(usize::checked_next_power_of_two) { self.slots = slots.max(8); self.phase = Phase::Allocate; }
                    else { fail!(CanvasIndexedPlanError::Capacity); }
                } else {
                    let layer = &self.layers[self.layer];
                    if visible(layer) {
                        if layer.groups.len() > 4 { fail!(CanvasIndexedPlanError::Scope(CanvasScopeError::DepthExceeded)); }
                        if let Some(count) = self.count.checked_add(layer.groups.len()) { self.count = count; } else { fail!(CanvasIndexedPlanError::Capacity); }
                    }
                    self.layer += 1;
                }
            }
            Phase::Allocate => {
                let Some(layout) = self.layout() else { fail!(CanvasIndexedPlanError::Capacity) };
                let Some(pointer) = NonNull::new(unsafe { alloc(layout) }.cast::<MaybeUninit<Option<IndexEntry>>>()) else { fail!(CanvasIndexedPlanError::Allocation) };
                self.index = Some(pointer); self.phase = Phase::Initialize; return (Step::Pending, layout.size());
            }
            Phase::Initialize => { self.write_slot(self.initialized, None); self.initialized += 1; if self.initialized == self.slots { self.phase = Phase::ValidateLayer; } }
            Phase::ValidateLayer => {
                if self.layer == self.layers.len() { self.layer = 0; self.previous_visible = None; self.phase = Phase::EmitLayer; return (Step::Pending, 0); }
                let layer = &self.layers[self.layer];
                if !visible(layer) { self.layer += 1; return (Step::Pending, 0); }
                if layer.groups.len() > 4 { fail!(CanvasIndexedPlanError::Scope(CanvasScopeError::DepthExceeded)); }
                self.depth = 0; self.reentry = false; self.phase = Phase::Group;
            }
            Phase::Group => {
                let layer = &self.layers[self.layer];
                if self.depth == layer.groups.len() {
                    let opacity = layer.opacity.unwrap_or(1.0); let blend = layer.blend_mode.as_deref().unwrap_or("normal");
                    if !opacity_valid(opacity) || !blend_valid(blend) { fail!(CanvasIndexedPlanError::Scope(CanvasScopeError::InvalidLayer)); }
                    self.isolated = opacity != 1.0 || blend != "normal";
                    if layer.groups.len().checked_add(usize::from(self.isolated)).is_none_or(|depth| depth > self.max_depth) { fail!(CanvasIndexedPlanError::Scope(CanvasScopeError::DepthExceeded)); }
                    if self.reentry { fail!(CanvasIndexedPlanError::Scope(CanvasScopeError::ReenteredGroup)); }
                    self.previous_visible = Some(self.layer); self.layer += 1; self.phase = Phase::ValidateLayer; return (Step::Pending, 0);
                }
                let group = &layer.groups[self.depth];
                if group.id.is_empty() || !opacity_valid(group.opacity) || !blend_valid(&group.blend_mode) { fail!(CanvasIndexedPlanError::Scope(CanvasScopeError::InvalidGroup)); }
                self.hash = 0xcbf29ce484222325; self.hash_offset = 0; self.probe = 0; self.phase = Phase::Hash;
            }
            Phase::Hash => {
                let id = self.layers[self.layer].groups[self.depth].id.as_bytes(); let end = self.hash_offset.saturating_add(64).min(id.len());
                for byte in &id[self.hash_offset..end] { self.hash = (self.hash ^ u64::from(*byte)).wrapping_mul(0x100000001b3); }
                self.hash_offset = end; if end == id.len() { self.phase = Phase::Probe; }
            }
            Phase::Probe => {
                if self.probe == 32 { fail!(CanvasIndexedPlanError::ProbeLimit); }
                let slot = (self.hash as usize).wrapping_add(self.probe) & (self.slots - 1);
                match self.slot(slot) {
                    None => { self.write_slot(slot, Some(IndexEntry { hash: self.hash, first: self.here(), last_layer: self.layer })); self.depth += 1; self.phase = Phase::Group; }
                    Some(entry) if entry.hash == self.hash => { self.matched_slot = slot; self.compare(self.here(), entry.first, AfterCompare::Lookup); }
                    Some(_) => self.probe += 1,
                }
            }
            Phase::Ancestor => {
                if self.ancestor == self.depth { let mut entry = self.slot(self.matched_slot).expect("matched group"); if self.previous_visible != Some(entry.last_layer) { self.reentry = true; } entry.last_layer = self.layer; self.write_slot(self.matched_slot, Some(entry)); self.depth += 1; self.phase = Phase::Group; }
                else { let entry = self.slot(self.matched_slot).expect("matched group"); self.compare(CanvasGroupIndex { layer: self.layer, depth: self.ancestor }, CanvasGroupIndex { layer: entry.first.layer, depth: self.ancestor }, AfterCompare::Ancestor); }
            }
            Phase::EmitLayer => {
                if self.layer == self.layers.len() { self.phase = Phase::CloseAll; }
                else if !visible(&self.layers[self.layer]) { self.layer += 1; }
                else { self.common = 0; self.phase = Phase::Common; }
            }
            Phase::Common => { if self.common == self.open_len || self.common == self.layers[self.layer].groups.len() { self.phase = Phase::Close; } else { self.compare(self.open[self.common], CanvasGroupIndex { layer: self.layer, depth: self.common }, AfterCompare::Common); } }
            Phase::Close => { if self.open_len > self.common { self.open_len -= 1; return (Step::Operation(Op::EndGroup(self.open[self.open_len])), 0); } self.phase = Phase::Open; }
            Phase::Open => {
                if self.open_len < self.layers[self.layer].groups.len() { let group = CanvasGroupIndex { layer: self.layer, depth: self.open_len }; self.open[self.open_len] = group; self.open_len += 1; return (Step::Operation(Op::BeginGroup(group)), 0); }
                let layer = &self.layers[self.layer]; self.isolated = layer.opacity.unwrap_or(1.0) != 1.0 || layer.blend_mode.as_deref().unwrap_or("normal") != "normal"; self.phase = Phase::NodeBegin;
            }
            Phase::NodeBegin => { self.phase = Phase::Paint; if self.isolated { return (Step::Operation(Op::BeginLayer(self.layer)), 0); } }
            Phase::Paint => { self.phase = Phase::NodeEnd; return (Step::Operation(Op::Paint(self.layer)), 0); }
            Phase::NodeEnd => { let index = self.layer; self.layer += 1; self.phase = Phase::EmitLayer; if self.isolated { return (Step::Operation(Op::EndLayer(index)), 0); } }
            Phase::CloseAll => { if self.open_len != 0 { self.open_len -= 1; return (Step::Operation(Op::EndGroup(self.open[self.open_len])), 0); } self.phase = Phase::Done; return (Step::Complete, 0); }
            Phase::Compare(left, right, offset, after) => {
                let a = self.layers[left.layer].groups[left.depth].id.as_bytes(); let b = self.layers[right.layer].groups[right.depth].id.as_bytes(); let end = offset.saturating_add(64).min(a.len());
                let equal = a.len() == b.len() && a[offset..end] == b[offset..end];
                if equal && end < a.len() { self.phase = Phase::Compare(left, right, end, after); return (Step::Pending, 0); }
                match after {
                    AfterCompare::Lookup => if equal {
                        let entry = self.slot(self.matched_slot).expect("matched group"); let current = &self.layers[left.layer].groups[left.depth]; let prior = &self.layers[right.layer].groups[right.depth];
                        if entry.last_layer == self.layer { fail!(CanvasIndexedPlanError::Scope(CanvasScopeError::InvalidGroup)); }
                        if left.depth != right.depth || current.opacity != prior.opacity || current.blend_mode != prior.blend_mode { fail!(CanvasIndexedPlanError::Scope(CanvasScopeError::InconsistentGroup)); }
                        self.ancestor = 0; self.phase = Phase::Ancestor;
                    } else { self.probe += 1; self.phase = Phase::Probe; },
                    AfterCompare::Ancestor => { if !equal { fail!(CanvasIndexedPlanError::Scope(CanvasScopeError::InconsistentGroup)); } self.ancestor += 1; self.phase = Phase::Ancestor; }
                    AfterCompare::Common => { if equal { self.common += 1; self.phase = Phase::Common; } else { self.phase = Phase::Close; } }
                }
            }
            Phase::Done => return (Step::Complete, 0),
            Phase::Rejected => return (Step::Rejected(self.error.clone().expect("retained planner error")), 0),
            Phase::Cancelled => return (Step::Cancelled, 0),
        }
        (Step::Pending, 0)
    }
}

impl Drop for CanvasIndexedScopePlanner {
    fn drop(&mut self) {
        if self.input_taken && self.index.is_none() { unsafe { ManuallyDrop::drop(&mut self.layers) } }
        else if !std::thread::panicking() { panic!("Canvas scope planner abandoned its input or index"); }
    }
}
