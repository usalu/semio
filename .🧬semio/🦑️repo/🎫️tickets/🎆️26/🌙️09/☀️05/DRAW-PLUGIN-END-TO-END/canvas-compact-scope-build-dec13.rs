//! 🧭 Build a private indexed Canvas scope buffer without cloning layer names.

use semio_framework_job::{RetainedCloneGrant, RetainedCloneProgress};
use semio_renderer_wgpu_scene_state::CanvasLayer;
use std::mem::{ManuallyDrop, size_of};
use crate::indexed_scope_planner::{CanvasCompactScopeOp, CanvasIndexedPlanError, CanvasIndexedPlanStep, CanvasIndexedScopePlanner};
use crate::compact_scope_buffer::{CanvasCompactBufferError, CanvasCompactScopeBuffer};

/// ❌ The private producer or scope backing was refused.
#[derive(Debug, PartialEq, Eq)]
pub enum CanvasScopeBuildError { Planner(CanvasIndexedPlanError), Buffer(CanvasCompactBufferError) }
/// ⏩ One private producer step.
pub enum CanvasScopeBuildStep { Pending, Ready, Rejected(CanvasScopeBuildError) }
#[derive(Clone, Copy, PartialEq, Eq)] enum BuildPhase { Planning, ClosingIndex, Ready, Rejected, Cancelled, Handed }

/// 📦 Retains the original layers, planner index and private output until transfer or close.
pub struct CanvasCompactScopeBuild {
    planner: ManuallyDrop<CanvasIndexedScopePlanner>,
    buffer: ManuallyDrop<CanvasCompactScopeBuffer>,
    pending: Option<CanvasCompactScopeOp>,
    phase: BuildPhase,
}

impl CanvasCompactScopeBuild {
    /// 📥 Admits the original snapshot or returns it untouched on extent overflow.
    pub fn new(layers: Vec<CanvasLayer>, max_depth: usize) -> Result<Self, Vec<CanvasLayer>> {
        let Some(buffer) = CanvasCompactScopeBuffer::new(layers.len()) else { return Err(layers) };
        Ok(Self { planner: ManuallyDrop::new(CanvasIndexedScopePlanner::new(layers, max_depth)), buffer: ManuallyDrop::new(buffer), pending: None, phase: BuildPhase::Planning })
    }

    /// 📏 Quotes the next allocation, operation or planner-index retirement.
    pub fn next_demand(&self) -> Option<RetainedCloneGrant> {
        match self.phase {
            BuildPhase::Planning if !self.buffer.is_reserved() => self.buffer.reserve_demand(),
            BuildPhase::Planning if self.pending.is_some() => Some(RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: size_of::<CanvasCompactScopeOp>(), maximum_depth: 1, ..Default::default() }),
            BuildPhase::Planning => self.planner.next_demand(),
            BuildPhase::ClosingIndex => self.planner.next_close_demand(),
            _ => Some(RetainedCloneGrant::default()),
        }
    }

    /// 🧩 Advances one admitted unit; no operation is readable until full validation and sealing.
    pub fn step(&mut self, grant: RetainedCloneGrant) -> (CanvasScopeBuildStep, RetainedCloneProgress) {
        if self.phase == BuildPhase::Ready { return (CanvasScopeBuildStep::Ready, RetainedCloneProgress::default()); }
        if self.phase != BuildPhase::Planning && self.phase != BuildPhase::ClosingIndex { return (CanvasScopeBuildStep::Pending, RetainedCloneProgress::default()); }
        if self.phase == BuildPhase::ClosingIndex {
            return match self.planner.close_index_step(grant) {
                Some((true, progress)) => {
                    if self.planner.input().is_some_and(|layers| self.buffer.seal(layers)) { self.phase = BuildPhase::Ready; (CanvasScopeBuildStep::Ready, progress) }
                    else { self.phase = BuildPhase::Rejected; (CanvasScopeBuildStep::Rejected(CanvasScopeBuildError::Buffer(CanvasCompactBufferError::State)), progress) }
                }
                Some((false, progress)) => (CanvasScopeBuildStep::Pending, progress),
                None => { self.phase = BuildPhase::Rejected; (CanvasScopeBuildStep::Rejected(CanvasScopeBuildError::Planner(CanvasIndexedPlanError::Capacity)), RetainedCloneProgress::default()) }
            };
        }
        if !self.buffer.is_reserved() {
            return match self.buffer.reserve_step(grant) {
                Ok((_, progress)) => (CanvasScopeBuildStep::Pending, progress),
                Err(error) => { self.planner.cancel(); self.phase = BuildPhase::Rejected; (CanvasScopeBuildStep::Rejected(CanvasScopeBuildError::Buffer(error)), RetainedCloneProgress::default()) }
            };
        }
        if let Some(op) = self.pending {
            return match self.buffer.push(op, grant) {
                Ok((written, progress)) => { if written { self.pending = None; } (CanvasScopeBuildStep::Pending, progress) }
                Err(error) => { self.planner.cancel(); self.phase = BuildPhase::Rejected; (CanvasScopeBuildStep::Rejected(CanvasScopeBuildError::Buffer(error)), RetainedCloneProgress::default()) }
            };
        }
        let (step, progress) = self.planner.step(grant);
        match step {
            CanvasIndexedPlanStep::Pending => (CanvasScopeBuildStep::Pending, progress),
            CanvasIndexedPlanStep::Operation(op) => { self.pending = Some(op); (CanvasScopeBuildStep::Pending, progress) }
            CanvasIndexedPlanStep::Complete => { self.phase = BuildPhase::ClosingIndex; (CanvasScopeBuildStep::Pending, progress) }
            CanvasIndexedPlanStep::Rejected(error) => { self.phase = BuildPhase::Rejected; (CanvasScopeBuildStep::Rejected(CanvasScopeBuildError::Planner(error)), progress) }
            CanvasIndexedPlanStep::Cancelled => { self.phase = BuildPhase::Cancelled; (CanvasScopeBuildStep::Pending, progress) }
        }
    }

    /// 📤 Transfers both the original snapshot and the sealed indexed operations.
    pub fn take_ready(&mut self, grant: RetainedCloneGrant) -> Option<((Vec<CanvasLayer>, CanvasCompactScopeBuffer), RetainedCloneProgress)> {
        if self.phase != BuildPhase::Ready { return None; }
        let extra = size_of::<CanvasCompactScopeBuffer>(); let total = extra.checked_add(size_of::<Vec<CanvasLayer>>())?;
        if grant.maximum_items < 1 || grant.maximum_depth < 1 || grant.maximum_copy_bytes < total { return None; }
        let (layers, _) = self.planner.take_input(RetainedCloneGrant { maximum_copy_bytes: grant.maximum_copy_bytes - extra, ..grant })?;
        let buffer = std::mem::take(&mut *self.buffer); self.phase = BuildPhase::Handed;
        Some(((layers, buffer), RetainedCloneProgress { copied_items: 1, copied_bytes: total, ..Default::default() }))
    }

    /// 🛑 Cancels without discarding the original snapshot or either backing.
    pub fn cancel(&mut self) {
        if self.phase != BuildPhase::Handed { self.planner.cancel(); self.pending = None; self.phase = BuildPhase::Cancelled; }
    }

    /// 📏 Quotes one cancellation release, or the final original-input handoff.
    pub fn next_close_demand(&self) -> Option<RetainedCloneGrant> {
        if self.phase != BuildPhase::Cancelled && self.phase != BuildPhase::Rejected { return None; }
        let index = self.planner.next_close_demand()?;
        if index.maximum_release_bytes != 0 { return Some(index); }
        if !self.buffer.is_empty() { return self.buffer.next_demand(); }
        Some(RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: size_of::<Vec<CanvasLayer>>(), maximum_depth: 1, ..Default::default() })
    }

    /// ♻️ Releases one paid index or output backing during cancellation.
    pub fn close_step(&mut self, grant: RetainedCloneGrant) -> Option<(bool, RetainedCloneProgress)> {
        if self.phase != BuildPhase::Cancelled && self.phase != BuildPhase::Rejected { return None; }
        let index = self.planner.next_close_demand()?;
        if index.maximum_release_bytes != 0 { return self.planner.close_index_step(grant).map(|(_, progress)| (false, progress)); }
        if !self.buffer.is_empty() { return self.buffer.close_step(grant).map(|(_, progress)| (false, progress)); }
        Some((true, RetainedCloneProgress::default()))
    }

    /// 📤 Returns cancelled or refused input for its own bounded retirement.
    pub fn take_cancelled(&mut self, grant: RetainedCloneGrant) -> Option<(Vec<CanvasLayer>, RetainedCloneProgress)> {
        if self.phase != BuildPhase::Cancelled && self.phase != BuildPhase::Rejected { return None; }
        if !self.buffer.is_empty() || self.planner.next_close_demand()?.maximum_release_bytes != 0 { return None; }
        let result = self.planner.take_input(grant)?; self.phase = BuildPhase::Handed; Some(result)
    }
}

impl Drop for CanvasCompactScopeBuild {
    fn drop(&mut self) {
        if self.phase == BuildPhase::Handed { unsafe { ManuallyDrop::drop(&mut self.planner); ManuallyDrop::drop(&mut self.buffer); } }
        else if !std::thread::panicking() { panic!("Canvas scope build abandoned before transfer or cancellation"); }
    }
}
