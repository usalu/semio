//! 🧭 Incrementally validate and emit compact Canvas compositing scopes.

use semio_framework_job::{RetainedCloneGrant, RetainedCloneProgress};
use semio_renderer_wgpu_scene_state::{CanvasLayer, CanvasScopeError};
use std::mem::ManuallyDrop;

/// 📍 Identifies one authored group in the owned layer input.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CanvasGroupIndex { pub layer: usize, pub depth: usize }

/// 📜 A scope operation refers to the same retained input rather than cloning names.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CanvasCompactScopeOp { BeginGroup(CanvasGroupIndex), EndGroup(CanvasGroupIndex), BeginLayer(usize), Paint(usize), EndLayer(usize) }

/// ⏩ One bounded planning step.
#[derive(Debug, PartialEq, Eq)]
pub enum CanvasPlannerStep { Pending, Operation(CanvasCompactScopeOp), Complete, Rejected(CanvasScopeError), Cancelled }

#[derive(Clone, Copy)]
enum CompareAfter { Duplicate, Prior, Ancestor, Common }
#[derive(Clone, Copy)]
enum Phase { ValidateLayer, Group, Duplicate, Prior, Ancestor, EmitLayer, Common, Close, Open, NodeBegin, Paint, NodeEnd, CloseAll, Compare(CanvasGroupIndex, CanvasGroupIndex, usize, CompareAfter), Done, Rejected, Cancelled }

/// 📦 Owns the exact immutable input throughout validation and ordered emission.
pub struct CanvasIncrementalScopePlanner {
    layers: ManuallyDrop<Vec<CanvasLayer>>,
    input_taken: bool,
    max_depth: usize,
    phase: Phase,
    error: Option<CanvasScopeError>,
    layer: usize,
    previous_visible: Option<usize>,
    depth: usize,
    duplicate: usize,
    prior_layer: usize,
    prior_depth: usize,
    ancestor: usize,
    seen: bool,
    adjacent: bool,
    isolated: bool,
    open: [CanvasGroupIndex; 4],
    open_len: usize,
    common: usize,
}

fn visible(layer: &CanvasLayer) -> bool { layer.role.as_deref() != Some("meta") && layer.visible != Some(false) }
fn opacity_valid(opacity: f32) -> bool { opacity.is_finite() && (0.0..=1.0).contains(&opacity) }
fn blend_valid(mode: &str) -> bool { matches!(mode, "normal" | "multiply" | "screen" | "overlay" | "darken" | "lighten" | "color-dodge" | "color-burn" | "hard-light" | "soft-light" | "difference" | "exclusion" | "hue" | "saturation" | "color" | "luminosity") }

impl CanvasIncrementalScopePlanner {
    /// 📥 Takes the original immutable layer snapshot and a maximum nesting depth of at most four.
    pub fn new(layers: Vec<CanvasLayer>, max_depth: usize) -> Self {
        Self { layers: ManuallyDrop::new(layers), input_taken: false, max_depth: max_depth.min(4), phase: Phase::ValidateLayer, error: None, layer: 0, previous_visible: None, depth: 0, duplicate: 0, prior_layer: 0, prior_depth: 0, ancestor: 0, seen: false, adjacent: false, isolated: false, open: [CanvasGroupIndex { layer: 0, depth: 0 }; 4], open_len: 0, common: 0 }
    }

    /// 📏 Quotes the fixed cursor work and two identity chunks needed by one step.
    pub fn step_demand() -> RetainedCloneGrant {
        RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: std::mem::size_of::<Self>() + 128, maximum_depth: 1, ..Default::default() }
    }

    /// 🛑 Stops further planning while retaining the input for an admitted handoff.
    pub fn cancel(&mut self) { if !matches!(self.phase, Phase::Done | Phase::Rejected) { self.phase = Phase::Cancelled; } }

    /// 📤 Transfers the original input after completion, refusal or cancellation.
    pub fn take_input(&mut self, grant: RetainedCloneGrant) -> Option<(Vec<CanvasLayer>, RetainedCloneProgress)> {
        let bytes = std::mem::size_of::<Vec<CanvasLayer>>();
        if self.input_taken || !matches!(self.phase, Phase::Done | Phase::Rejected | Phase::Cancelled) || grant.maximum_items == 0 || grant.maximum_depth == 0 || grant.maximum_copy_bytes < bytes { return None; }
        self.input_taken = true;
        Some((std::mem::take(&mut *self.layers), RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, ..Default::default() }))
    }

    fn reject(&mut self, error: CanvasScopeError) -> CanvasPlannerStep { self.error = Some(error.clone()); self.phase = Phase::Rejected; CanvasPlannerStep::Rejected(error) }
    fn here(&self) -> CanvasGroupIndex { CanvasGroupIndex { layer: self.layer, depth: self.depth } }
    fn compare(&mut self, left: CanvasGroupIndex, right: CanvasGroupIndex, after: CompareAfter) { self.phase = Phase::Compare(left, right, 0, after); }

    /// 🧩 Performs at most one fixed-size comparison or emits one indexed operation.
    pub fn step(&mut self, grant: RetainedCloneGrant) -> (CanvasPlannerStep, RetainedCloneProgress) {
        let demand = Self::step_demand();
        if grant.maximum_items < demand.maximum_items || grant.maximum_copy_bytes < demand.maximum_copy_bytes || grant.maximum_depth < demand.maximum_depth { return (CanvasPlannerStep::Pending, RetainedCloneProgress::default()); }
        let result = self.advance();
        (result, RetainedCloneProgress { copied_items: 1, copied_bytes: demand.maximum_copy_bytes, ..Default::default() })
    }

    fn advance(&mut self) -> CanvasPlannerStep {
        use CanvasCompactScopeOp as Op;
        use CanvasPlannerStep as Step;
        match self.phase {
            Phase::ValidateLayer => {
                if self.layer == self.layers.len() { self.layer = 0; self.previous_visible = None; self.phase = Phase::EmitLayer; return Step::Pending; }
                let layer = &self.layers[self.layer];
                if !visible(layer) { self.layer += 1; return Step::Pending; }
                let opacity = layer.opacity.unwrap_or(1.0); let blend = layer.blend_mode.as_deref().unwrap_or("normal");
                if !opacity_valid(opacity) || !blend_valid(blend) { return self.reject(CanvasScopeError::InvalidLayer); }
                self.isolated = opacity != 1.0 || blend != "normal";
                if layer.groups.len().checked_add(usize::from(self.isolated)).is_none_or(|depth| depth > self.max_depth) { return self.reject(CanvasScopeError::DepthExceeded); }
                self.depth = 0; self.phase = Phase::Group;
            }
            Phase::Group => {
                let layer = &self.layers[self.layer];
                if self.depth == layer.groups.len() { self.previous_visible = Some(self.layer); self.layer += 1; self.phase = Phase::ValidateLayer; return Step::Pending; }
                let group = &layer.groups[self.depth];
                if group.id.is_empty() || !opacity_valid(group.opacity) || !blend_valid(&group.blend_mode) { return self.reject(CanvasScopeError::InvalidGroup); }
                self.duplicate = 0; self.phase = Phase::Duplicate;
            }
            Phase::Duplicate => {
                if self.duplicate < self.depth { self.compare(self.here(), CanvasGroupIndex { layer: self.layer, depth: self.duplicate }, CompareAfter::Duplicate); }
                else { self.prior_layer = 0; self.prior_depth = 0; self.seen = false; self.adjacent = false; self.phase = Phase::Prior; }
            }
            Phase::Prior => {
                if self.prior_layer == self.layer {
                    if self.seen && !self.adjacent { return self.reject(CanvasScopeError::ReenteredGroup); }
                    self.depth += 1; self.phase = Phase::Group;
                } else {
                    let layer = &self.layers[self.prior_layer];
                    if !visible(layer) || self.prior_depth == layer.groups.len() { self.prior_layer += 1; self.prior_depth = 0; }
                    else { self.compare(self.here(), CanvasGroupIndex { layer: self.prior_layer, depth: self.prior_depth }, CompareAfter::Prior); }
                }
            }
            Phase::Ancestor => {
                if self.ancestor == self.depth { self.prior_depth += 1; self.phase = Phase::Prior; }
                else { self.compare(CanvasGroupIndex { layer: self.layer, depth: self.ancestor }, CanvasGroupIndex { layer: self.prior_layer, depth: self.ancestor }, CompareAfter::Ancestor); }
            }
            Phase::EmitLayer => {
                if self.layer == self.layers.len() { self.phase = Phase::CloseAll; }
                else if !visible(&self.layers[self.layer]) { self.layer += 1; }
                else { self.common = 0; self.phase = Phase::Common; }
            }
            Phase::Common => {
                if self.common == self.open_len || self.common == self.layers[self.layer].groups.len() { self.phase = Phase::Close; }
                else { self.compare(self.open[self.common], CanvasGroupIndex { layer: self.layer, depth: self.common }, CompareAfter::Common); }
            }
            Phase::Close => {
                if self.open_len > self.common { self.open_len -= 1; return Step::Operation(Op::EndGroup(self.open[self.open_len])); }
                self.phase = Phase::Open;
            }
            Phase::Open => {
                if self.open_len < self.layers[self.layer].groups.len() { let group = CanvasGroupIndex { layer: self.layer, depth: self.open_len }; self.open[self.open_len] = group; self.open_len += 1; return Step::Operation(Op::BeginGroup(group)); }
                let layer = &self.layers[self.layer]; self.isolated = layer.opacity.unwrap_or(1.0) != 1.0 || layer.blend_mode.as_deref().unwrap_or("normal") != "normal"; self.phase = Phase::NodeBegin;
            }
            Phase::NodeBegin => { self.phase = Phase::Paint; if self.isolated { return Step::Operation(Op::BeginLayer(self.layer)); } }
            Phase::Paint => { self.phase = Phase::NodeEnd; return Step::Operation(Op::Paint(self.layer)); }
            Phase::NodeEnd => { let index = self.layer; self.layer += 1; self.phase = Phase::EmitLayer; if self.isolated { return Step::Operation(Op::EndLayer(index)); } }
            Phase::CloseAll => { if self.open_len != 0 { self.open_len -= 1; return Step::Operation(Op::EndGroup(self.open[self.open_len])); } self.phase = Phase::Done; return Step::Complete; }
            Phase::Compare(left, right, offset, after) => {
                let a = self.layers[left.layer].groups[left.depth].id.as_bytes(); let b = self.layers[right.layer].groups[right.depth].id.as_bytes();
                let end = offset.saturating_add(64).min(a.len());
                let equal = a.len() == b.len() && a[offset..end] == b[offset..end];
                if equal && end < a.len() { self.phase = Phase::Compare(left, right, end, after); return Step::Pending; }
                match after {
                    CompareAfter::Duplicate => { if equal { return self.reject(CanvasScopeError::InvalidGroup); } self.duplicate += 1; self.phase = Phase::Duplicate; }
                    CompareAfter::Prior => {
                        if equal {
                            let current = &self.layers[left.layer].groups[left.depth]; let prior = &self.layers[right.layer].groups[right.depth];
                            if left.depth != right.depth || current.opacity != prior.opacity || current.blend_mode != prior.blend_mode { return self.reject(CanvasScopeError::InconsistentGroup); }
                            self.seen = true; if self.previous_visible == Some(right.layer) { self.adjacent = true; }
                            self.ancestor = 0; self.phase = Phase::Ancestor;
                        } else { self.prior_depth += 1; self.phase = Phase::Prior; }
                    }
                    CompareAfter::Ancestor => { if !equal { return self.reject(CanvasScopeError::InconsistentGroup); } self.ancestor += 1; self.phase = Phase::Ancestor; }
                    CompareAfter::Common => { if equal { self.common += 1; } else { self.phase = Phase::Close; } }
                }
            }
            Phase::Done => return Step::Complete,
            Phase::Rejected => return Step::Rejected(self.error.clone().expect("retained planner error")),
            Phase::Cancelled => return Step::Cancelled,
        }
        Step::Pending
    }
}

impl Drop for CanvasIncrementalScopePlanner {
    fn drop(&mut self) {
        if self.input_taken { unsafe { ManuallyDrop::drop(&mut self.layers) } }
        else if !std::thread::panicking() { panic!("Canvas scope planner abandoned its input"); }
    }
}
