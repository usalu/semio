//! 📤 Drives acquisition and cancellation in the original mounted source turn.
use super::{CanvasMountedSourceAcquire, CanvasMountedSourceBundle, CanvasMountedSourceClaim, CanvasSourceAcquireStep as Step, Phase, pay, receipt};
use semio_framework_job::{OriginalTurnFailure, RetainedCloneProgress, StepContext, receive_original_retained_work};
use semio_framework_value::{RetainedAllocationEffect, RetainedCloneStep, RetainedWorkOutcome, ValueError};
use semio_ui_wgpu_hosting::scene_slots::SceneSlot;
use std::mem::size_of;

/// 🧺 Keeps copied lanes and intermediate buffers attached to the mounted frame across turns.
#[derive(Default)]
pub struct CanvasMountedSourceCustody {
    acquisition: Option<CanvasMountedSourceAcquire>,
    bundle: Option<CanvasMountedSourceBundle>,
}

fn turn(
    cx: &mut StepContext<'_>,
    action: impl FnOnce(&mut RetainedAllocationEffect<'_>) -> Result<(Step, RetainedCloneProgress), ValueError>,
) -> Result<(Step, bool), OriginalTurnFailure> {
    let grant = cx.retained_grant();
    let Some((result, work)) = cx.with_original_source_effect(grant, |_, effect| action(effect))? else {
        return Ok((Step::Pending, false));
    };
    let mut state = Step::Pending;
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

impl CanvasMountedSourceCustody {
    /// 📥 Acquires the next source slice or returns the complete, still-current bundle.
    pub fn advance_original_step(
        &mut self,
        slot: &SceneSlot<'_>,
        window_generation: u64,
        candidate_document_generation: u64,
        maximum_bytes: usize,
        cx: &mut StepContext<'_>,
    ) -> Result<(Step, bool), OriginalTurnFailure> {
        turn(cx, |effect| {
            let Some(acquisition) = self.acquisition.as_mut() else {
                if let Some(bundle) = self.bundle.as_ref() {
                    let claim = bundle.claim;
                    let current = slot.node == claim.node && slot.document_id == Some(claim.document)
                        && slot.component_generation == claim.component_generation
                        && slot.content_revision == claim.content_revision
                        && window_generation == claim.window_generation
                        && candidate_document_generation == claim.document_generation
                        && super::sources(slot).is_some();
                    return Ok((if current { Step::Ready } else { Step::Stale }, Default::default()));
                }
                let Some((owner, progress)) = CanvasMountedSourceAcquire::begin_original(
                    slot, window_generation, candidate_document_generation, maximum_bytes, effect,
                )? else { return Ok((Step::Pending, Default::default())); };
                self.acquisition = Some(owner);
                return Ok((Step::Pending, progress));
            };
            if !acquisition.matches_original(slot, window_generation, candidate_document_generation) {
                return Ok((Step::Stale, Default::default()));
            }
            if self.bundle.is_some() {
                return self.close_acquisition_original(effect).map(|(_, progress)| (Step::Pending, progress));
            }
            if acquisition.ready_claim().is_some() {
                let Some((bundle, progress)) = acquisition.take_bundle_original(slot, window_generation, candidate_document_generation, effect)?
                    else { return Ok((Step::Pending, Default::default())); };
                self.bundle = Some(bundle);
                return Ok((Step::Pending, progress));
            }
            acquisition.step_original(slot, window_generation, candidate_document_generation, effect)
        })
    }

    /// 🪪 Borrows the ready bundle's claim once the copy operation has released its own owner.
    pub fn ready_claim(&self) -> Option<CanvasMountedSourceClaim> {
        if self.acquisition.is_some() { return None; }
        self.bundle.as_ref().map(|bundle| bundle.claim)
    }

    /// 📦 Lends the original lane owners for the paired sequence's paid handoff.
    pub fn ready_bundle_mut(&mut self) -> Option<&mut Option<CanvasMountedSourceBundle>> {
        (self.acquisition.is_none() && self.bundle.is_some()).then_some(&mut self.bundle)
    }

    /// 🧹 Checks terminal custody after a paid transfer or cancellation.
    pub fn terminal_is_empty(&self) -> bool {
        self.acquisition.is_none() && self.bundle.is_none()
    }

    fn close_acquisition_original(&mut self, effect: &mut RetainedAllocationEffect<'_>)
        -> Result<(Step, RetainedCloneProgress), ValueError>
    {
        let Some(acquisition)=self.acquisition.as_mut() else { return Ok((Step::Closed, Default::default())); };
        if !matches!(acquisition.phase, Phase::Closing | Phase::Closed) {
            let progress=acquisition.begin_close_original(effect)?.unwrap_or_default();
            return Ok((Step::Pending,progress));
        }
        let (step, progress)=acquisition.close_step_original(effect)?;
        if step==Step::Closed {
            let bytes=size_of::<Option<CanvasMountedSourceAcquire>>();
            if !pay(effect,bytes,1)? { return Ok((Step::Pending,Default::default())); }
            self.acquisition=None;
            return Ok((Step::Closed,receipt(bytes)));
        }
        Ok((step,progress))
    }

    /// ♻️ Returns one bounded release for an unclaimed input or partial acquisition.
    pub fn close_original_step(&mut self, cx: &mut StepContext<'_>) -> Result<(Step, bool), OriginalTurnFailure> {
        turn(cx, |effect| {
            if self.acquisition.is_some() {
                let (_,progress)=self.close_acquisition_original(effect)?;
                return Ok((Step::Pending,progress));
            }
            let Some(bundle)=self.bundle.as_mut() else { return Ok((Step::Closed,Default::default())); };
            let lane=[&mut bundle.base,&mut bundle.overlay,&mut bundle.raster].into_iter().find(|lane|lane.is_some());
            let release=lane.as_ref().and_then(|lane|lane.as_ref()).map_or(0,String::capacity);
            let copy=size_of::<Option<CanvasMountedSourceBundle>>();
            if effect.grant().maximum_release_bytes<release || !pay(effect,copy,1)? {
                return Ok((Step::Pending,Default::default()));
            }
            if let Some(lane)=lane { drop(lane.take()); } else { self.bundle=None; }
            Ok((Step::Pending,RetainedCloneProgress{released_bytes:release,..receipt(copy)}))
        })
    }
}
