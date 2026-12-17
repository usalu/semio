//! 🎨 Compiles one owned Canvas layer set into its paid private painter.
use super::handoff::original;
use semio_framework_job::{OriginalTurnFailure, RetainedCloneProgress, StepContext};
use semio_framework_value::{RetainedAllocationEffect, ValueError};
use semio_renderer_wgpu_scene_canvas2d::{CanvasCompactScopeBuffer, CanvasCompactScopeBuild, CanvasGroupPainter, CanvasScopeBuildStep};
use semio_renderer_wgpu_scene_state::{CanvasLayer, CanvasSceneUpdate};
use semio_ui_theme::geometry::Rect;
use std::mem::{ManuallyDrop, size_of};

/// 📐 Supplies the limits and visual choices captured for the current candidate.
pub struct CanvasMountedPainterSettings {
    pub bounds: Rect,
    pub group_depth: usize,
    pub item_limit: usize,
    pub byte_limit: usize,
    pub raster_request_limit: usize,
    pub raster_source_byte_limit: usize,
    pub overlay: bool,
    pub checkerboard: bool,
    pub empty: bool,
}

/// 🧺 Keeps the original layer sequence in its partially built compact scope.
#[derive(Default)]
pub struct CanvasMountedPainterPrepare {
    active: ManuallyDrop<Option<CanvasCompactScopeBuild>>,
    sealed: ManuallyDrop<Option<(Vec<CanvasLayer>, CanvasCompactScopeBuffer)>>,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum CanvasMountedPainterStep { Pending, Ready, Refused }

impl CanvasMountedPainterPrepare {
    /// 🎨 Builds or moves exactly one private scope or painter action into funded caller storage.
    pub fn advance_original_step(
        &mut self,
        layers: &mut Option<Vec<CanvasLayer>>,
        sources: &mut Option<Vec<(String, String)>>,
        painter: &mut Option<CanvasGroupPainter>,
        update: &CanvasSceneUpdate,
        settings: &CanvasMountedPainterSettings,
        cx: &mut StepContext<'_>,
    ) -> Result<(CanvasMountedPainterStep, bool), OriginalTurnFailure> {
        use CanvasMountedPainterStep::{Pending, Ready, Refused};
        original(cx,Pending,|effect| {
            if painter.is_some() {
                return Ok((if self.terminal_is_empty() { Ready } else { Refused },Default::default()));
            }
            if sources.is_none() { return Ok((Refused,Default::default())); }
            if self.sealed.is_some() {
                let progress=CanvasGroupPainter::assemble_original(&mut self.sealed,sources,painter,update.viewport,settings.bounds,
                    settings.item_limit,settings.byte_limit,settings.raster_request_limit,settings.raster_source_byte_limit,
                    settings.overlay,settings.checkerboard,settings.empty,effect)?;
                return Ok((if progress.is_some() { Ready } else { Pending },progress.unwrap_or_default()));
            }
            let Some(active)=self.active.as_mut() else {
                if layers.is_none() { return Ok((Refused,Default::default())); }
                let Some((build,progress))=CanvasCompactScopeBuild::begin_original(layers,settings.group_depth,effect)? else {
                    return Ok((Pending,Default::default()));
                };
                *self.active=Some(build);
                return Ok((Pending,progress));
            };
            if active.is_ready() {
                let Some((ready,progress))=active.take_ready_original(effect)? else {
                    return Ok((Pending,Default::default()));
                };
                *self.sealed=Some(ready);
                *self.active=None;
                return Ok((Pending,progress));
            }
            let (step,progress)=active.step_original(effect)?;
            Ok((if matches!(step,CanvasScopeBuildStep::Rejected(_)) { Refused } else { Pending },progress))
        })
    }

    /// 🧹 Checks whether this helper still owns a compact scope or its inputs.
    pub fn terminal_is_empty(&self) -> bool { self.active.is_none() && self.sealed.is_none() }

    /// ♻️ Returns copied original layers after releasing their partial or sealed scope.
    pub fn close_original_step(
        &mut self,
        layers: &mut Option<Vec<CanvasLayer>>,
        cx: &mut StepContext<'_>,
    ) -> Result<(bool,bool),OriginalTurnFailure> {
        original(cx,false,|effect|self.close_original(layers,effect))
    }

    fn close_original(
        &mut self,
        layers: &mut Option<Vec<CanvasLayer>>,
        effect: &mut RetainedAllocationEffect<'_>,
    ) -> Result<(bool,RetainedCloneProgress),ValueError> {
        if self.terminal_is_empty() { return Ok((true,Default::default())); }
        if layers.is_some() { return Err(ValueError::invariant("mounted Canvas layer return slot is occupied")); }
        if let Some(active)=self.active.as_mut() {
            if active.next_close_demand().is_none() {
                return Ok((false,active.cancel_original(effect)?.unwrap_or_default()));
            }
            let (returned,progress)=active.close_original(effect)?;
            if let Some(returned)=returned {
                *layers=Some(returned);
                *self.active=None;
            }
            return Ok((false,progress));
        }
        let (_,buffer)=self.sealed.as_mut().expect("checked sealed Canvas scope");
        let grant=effect.grant();
        if !buffer.is_empty() {
            let demand=buffer.next_demand().ok_or_else(||ValueError::invariant("mounted Canvas scope release quote absent"))?;
            if grant.maximum_items<demand.maximum_items || grant.maximum_depth<demand.maximum_depth
                || grant.maximum_release_bytes<demand.maximum_release_bytes || !effect.performed(1)?
            { return Ok((false,Default::default())); }
            let (_,progress)=buffer.close_step(demand).ok_or_else(||ValueError::invariant("mounted Canvas scope release changed"))?;
            return Ok((false,progress));
        }
        let copy=size_of::<Option<(Vec<CanvasLayer>,CanvasCompactScopeBuffer)>>()+size_of::<Option<Vec<CanvasLayer>>>();
        if grant.maximum_items==0 || grant.maximum_depth==0 || grant.maximum_copy_bytes<copy || !effect.performed(1)? {
            return Ok((false,Default::default()));
        }
        let (returned,_)=self.sealed.take().expect("paid sealed Canvas layer return");
        *layers=Some(returned);
        Ok((false,RetainedCloneProgress{copied_items:1,copied_bytes:copy,..Default::default()}))
    }
}

impl Drop for CanvasMountedPainterPrepare {
    fn drop(&mut self) {
        assert!(self.terminal_is_empty() || std::thread::panicking(),"mounted Canvas scope requires original retirement");
    }
}
