//! ♻️ Compose measured Canvas painter retirement slices without dropping partial owners.

use semio_framework_job::{RetainedCloneGrant, RetainedCloneProgress};
use std::mem::ManuallyDrop;
use crate::scope_retirement::CanvasScopePlanRetirement;
use crate::group_retirement::CanvasGroupListRetirement;
use crate::source_retirement::CanvasSourceListRetirement;
use crate::raster_retirement::CanvasRasterRequestsRetirement;
use crate::field_retirement::{CanvasTextRetirement, CanvasVectorRetirement};

/// 📦 Retains the transferred plan, ancestry, sources, requests, path and text until terminal.
pub struct CanvasPainterRetirementParts {
    plan: ManuallyDrop<CanvasScopePlanRetirement>,
    groups: ManuallyDrop<CanvasGroupListRetirement>,
    sources: ManuallyDrop<CanvasSourceListRetirement>,
    raster: ManuallyDrop<CanvasRasterRequestsRetirement>,
    path: ManuallyDrop<CanvasVectorRetirement<semio_renderer_wgpu_canvas2d_paint::ScenePathSegment>>,
    text: ManuallyDrop<CanvasTextRetirement>,
}

impl CanvasPainterRetirementParts {
    /// 📥 Transfers existing owners without cloning their allocations.
    pub fn new(plan: CanvasScopePlanRetirement, groups: CanvasGroupListRetirement, sources: CanvasSourceListRetirement, raster: CanvasRasterRequestsRetirement, path: CanvasVectorRetirement<semio_renderer_wgpu_canvas2d_paint::ScenePathSegment>, text: CanvasTextRetirement) -> Self {
        Self { plan: ManuallyDrop::new(plan), groups: ManuallyDrop::new(groups), sources: ManuallyDrop::new(sources), raster: ManuallyDrop::new(raster), path: ManuallyDrop::new(path), text: ManuallyDrop::new(text) }
    }

    /// 🏁 Completes only when every transferred child is terminal.
    pub fn is_empty(&self) -> bool {
        self.plan.is_empty() && self.groups.is_empty() && self.sources.is_empty() && self.raster.is_empty() && self.path.is_empty() && self.text.is_empty()
    }

    /// 📏 Quotes the next child unit without releasing anything.
    pub fn next_demand(&self) -> Option<RetainedCloneGrant> {
        if !self.plan.is_empty() { return self.plan.next_demand().ok(); }
        if !self.groups.is_empty() { return self.groups.next_demand(); }
        if !self.sources.is_empty() { return self.sources.next_demand(); }
        if !self.raster.is_empty() { return self.raster.next_demand().ok(); }
        if !self.path.is_empty() { return self.path.next_demand(); }
        Some(self.text.next_demand())
    }

    /// 🧩 Advances one admitted unit while retaining all other children.
    pub fn close_step(&mut self, grant: RetainedCloneGrant) -> Option<(bool, RetainedCloneProgress)> {
        let progress = if !self.plan.is_empty() { self.plan.close_step(grant).ok()?.1 }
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
