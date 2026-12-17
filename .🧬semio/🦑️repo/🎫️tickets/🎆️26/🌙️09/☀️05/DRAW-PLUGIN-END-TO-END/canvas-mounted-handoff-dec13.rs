//! 🤝 Holds the paid Canvas frame allocation until the current candidate accepts it.
use super::{CanvasMountedFrameEffects, CanvasMountedInstallStep, CanvasMountedPainterSlot, CanvasMountedPayload, install_mounted_canvas_payload, reserve_canvas_mounted_container};
use crate::canvas_mounted_source_acquire::CanvasMountedSourceClaim;
use semio_framework_job::{OriginalTurnFailure, RetainedCloneGrant, RetainedCloneProgress, StepContext, receive_original_retained_work};
use semio_framework_value::{RetainedAllocationEffect, RetainedCloneStep, RetainedWorkOutcome, ValueError};
use semio_renderer_wgpu_scene_canvas2d::CanvasGroupPainter;
use semio_renderer_wgpu_scene_state::CanvasSceneUpdate;
use semio_ui_theme::geometry::Rect;
use semio_ui_wgpu_hosting::scene_slots::{SceneFrameOutput, SceneSlot};
use std::mem::{ManuallyDrop, size_of, size_of_val};

/// 🎯 Names the exact slot and candidate generation the caller is about to paint.
pub struct CanvasMountedHandoffTarget<'a> {
    pub slot: &'a SceneSlot<'a>,
    pub window_id: &'a str,
    pub window_generation: u64,
    pub document_generation: u64,
    pub bounds: Rect,
}

/// 📦 Owns only the allocations acquired after the private painter is ready.
#[derive(Default)]
pub struct CanvasMountedHandoff {
    reserved: ManuallyDrop<Option<CanvasMountedPainterSlot>>,
    spare: ManuallyDrop<Option<Box<CanvasMountedFrameEffects>>>,
    pending: ManuallyDrop<Option<Box<dyn CanvasMountedPayload>>>,
    payload_empty: bool,
}

fn original<T: Copy>(
    cx: &mut StepContext<'_>,
    pending: T,
    action: impl FnOnce(&mut RetainedAllocationEffect<'_>) -> Result<(T, RetainedCloneProgress), ValueError>,
) -> Result<(T, bool), OriginalTurnFailure> {
    let grant = cx.retained_grant();
    let Some((result, work)) = cx.with_original_source_effect(grant, |_, effect| action(effect))? else {
        return Ok((pending, false));
    };
    let mut state = pending;
    let mut advanced = false;
    let result = result.map(|(step, progress)| {
        state = step;
        advanced = progress != RetainedCloneProgress::default();
        RetainedCloneStep::Progress(progress)
    });
    if advanced || work != 0 || result.is_err() {
        receive_original_retained_work(cx, RetainedWorkOutcome { result, work })?;
    }
    Ok((state, advanced))
}

fn covers(grant: RetainedCloneGrant, demand: RetainedCloneGrant) -> bool {
    grant.maximum_items >= demand.maximum_items && grant.maximum_copy_bytes >= demand.maximum_copy_bytes
        && grant.maximum_capacity_bytes >= demand.maximum_capacity_bytes && grant.maximum_release_bytes >= demand.maximum_release_bytes
        && grant.maximum_depth >= demand.maximum_depth
}

impl CanvasMountedHandoff {
    /// 📥 Funds one reservation, fill, or final move into this document's private output.
    pub fn advance_original_step(
        &mut self,
        target: CanvasMountedHandoffTarget<'_>,
        output: &mut SceneFrameOutput,
        painter: &mut Option<CanvasGroupPainter>,
        update: &mut Option<CanvasSceneUpdate>,
        hit_control: &mut Option<String>,
        source_claim: &mut Option<CanvasMountedSourceClaim>,
        cx: &mut StepContext<'_>,
    ) -> Result<(CanvasMountedInstallStep, bool), OriginalTurnFailure> {
        use CanvasMountedInstallStep::{Pending, Refused, Stale};
        original(cx, Pending, |effect| {
            let Some(claim)=self.pending.as_ref().map(|payload|payload.source_claim()).or(*source_claim) else {
                return Ok((Refused,Default::default()));
            };
            let slot=target.slot;
            if claim.node!=slot.node || Some(claim.document)!=slot.document_id
                || claim.component_generation!=slot.component_generation || claim.content_revision!=slot.content_revision
                || claim.window_generation!=target.window_generation || claim.document_generation!=target.document_generation
            {
                return Ok((Stale,Default::default()));
            }
            if self.pending.is_some() {
                if output.can_install() && self.spare.is_none() {
                    let Some((container, progress))=reserve_canvas_mounted_container(effect)? else {
                        return Ok((Pending,Default::default()));
                    };
                    *self.spare=Some(container);
                    return Ok((Pending,progress));
                }
                return install_mounted_canvas_payload(output,&mut self.spare,&mut self.pending,slot,target.window_id,target.window_generation,effect);
            }
            if painter.is_none() || update.is_none() || hit_control.is_none() { return Ok((Refused,Default::default())); }
            let Some(reserved)=self.reserved.as_mut() else {
                let Some((owner,progress))=CanvasMountedPainterSlot::reserve_original(effect)? else {
                    return Ok((Pending,Default::default()));
                };
                *self.reserved=Some(owner);
                return Ok((Pending,progress));
            };
            let Some((payload,progress))=reserved.fill_original(painter,update,hit_control,source_claim,target.bounds,effect)? else {
                return Ok((Pending,Default::default()));
            };
            *self.pending=Some(payload);
            *self.reserved=None;
            Ok((Pending,progress))
        })
    }

    /// 🧹 Checks whether every private allocation moved to the output or was retired.
    pub fn terminal_is_empty(&self) -> bool {
        self.reserved.is_none() && self.spare.is_none() && self.pending.is_none()
    }

    /// ♻️ Returns one bounded release for an uninstalled payload or empty reservation.
    pub fn close_original_step(&mut self, cx:&mut StepContext<'_>) -> Result<(bool,bool),OriginalTurnFailure> {
        original(cx,false,|effect|self.close_original(effect))
    }

    fn close_original(&mut self,effect:&mut RetainedAllocationEffect<'_>) -> Result<(bool,RetainedCloneProgress),ValueError> {
        let grant=effect.grant();
        if let Some(payload)=self.pending.as_mut() {
            if self.payload_empty {
                let release=size_of_val(payload.as_ref());
                let demand=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:size_of::<Option<Box<dyn CanvasMountedPayload>>>(),
                    maximum_release_bytes:release,maximum_depth:1,..Default::default()};
                if !covers(grant,demand) || !effect.performed(1)? { return Ok((false,Default::default())); }
                *self.pending=None;
                self.payload_empty=false;
                return Ok((false,RetainedCloneProgress{copied_items:1,copied_bytes:demand.maximum_copy_bytes,released_bytes:release,..Default::default()}));
            }
            if let Some(update)=payload.acceptance_update_mut() {
                if let Some(demand)=update.next_close_demand() {
                    if !covers(grant,demand) || !effect.performed(1)? { return Ok((false,Default::default())); }
                    let progress=update.close_step(demand).ok_or_else(||ValueError::invariant("mounted Canvas handoff retirement quote changed"))?;
                    return Ok((false,progress));
                }
            }
            let demand=payload.next_close_demand();
            if !covers(grant,demand) || !effect.performed(1)? { return Ok((false,Default::default())); }
            let (empty,progress)=payload.close_step(demand);
            self.payload_empty=empty;
            return Ok((false,progress));
        }
        if self.spare.is_some() {
            let release=size_of::<CanvasMountedFrameEffects>();
            let copy=size_of::<Option<Box<CanvasMountedFrameEffects>>>();
            let demand=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:copy,maximum_release_bytes:release,maximum_depth:1,..Default::default()};
            if !covers(grant,demand) || !effect.performed(1)? { return Ok((false,Default::default())); }
            *self.spare=None;
            return Ok((false,RetainedCloneProgress{copied_items:1,copied_bytes:copy,released_bytes:release,..Default::default()}));
        }
        if let Some(reserved)=self.reserved.as_mut() {
            let (empty,progress)=reserved.close_original(effect)?;
            if empty { *self.reserved=None; }
            return Ok((false,progress));
        }
        Ok((true,Default::default()))
    }
}

impl Drop for CanvasMountedHandoff {
    fn drop(&mut self) {
        assert!(self.terminal_is_empty() || std::thread::panicking(),"mounted Canvas handoff requires original retirement");
    }
}
