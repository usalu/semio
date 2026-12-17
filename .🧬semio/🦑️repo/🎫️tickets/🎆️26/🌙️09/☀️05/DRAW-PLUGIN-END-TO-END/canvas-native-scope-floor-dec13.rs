//! 🔁 Runs paired Canvas sequence actions while holding the current original decoder loan.
use super::{CanvasMountedSourceClaim,CanvasSourceSequenceBridge};
use crate::canvas_paired_native::CanvasSequenceBatchExit;
use crate::canvas_typed_layers::CanvasTypedLayerStatus;
use semio_framework_job::{OriginalNativeReceivingOutcome, OriginalTurnFailure, StepContext};
use semio_framework_value::{OriginalRetirementFailure, RetainedCloneStep, RetainedWorkOutcome, RetirementDemand, ValueError};
use semio_framework_value_native_owned::native_decoding::{NativeReceivingEffectFailure, NativeReceivingEffectPoll};

/// 🧾 Keeps both independent native refusal owners after the receiver settles.
#[derive(Default)]
pub struct CanvasSourceNativeRefusals {
    pub scope: Option<OriginalNativeReceivingOutcome>,
    pub action: Option<RetainedWorkOutcome<RetainedCloneStep,NativeReceivingEffectFailure<OriginalRetirementFailure>>>,
    pub recovery: Option<RetainedWorkOutcome<RetainedCloneStep,NativeReceivingEffectFailure<OriginalRetirementFailure>>>,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum CanvasSourceNativeStep { Pending, Ready, Refused }

impl CanvasSourceSequenceBridge {
    /// 🔂 Drives a bounded layer batch or one raster action under the exact Source.
    pub fn drive_original_step(
        &mut self,
        refusals:&mut CanvasSourceNativeRefusals,
        demand:RetirementDemand,
        work:u64,
        maximum_actions:usize,
        cx:&mut StepContext<'_>,
    ) -> Result<(CanvasSourceNativeStep,bool),OriginalTurnFailure> {
        use CanvasSourceNativeStep::{Pending,Ready,Refused};
        if refusals.scope.is_some() || refusals.action.is_some() {
            return Ok((Refused,false));
        }
        if self.ready() { return Ok((Ready,false)); }
        if demand.capacity_bytes!=0 {
            return Err(ValueError::invariant("Canvas native sequence outer demand may not allocate").into());
        }
        if maximum_actions==0 || work==0 { return Ok((Pending,false)); }
        let before=cx.retained_progress();
        let mut advanced=false;
        let pending=self.layers_mut().is_some_and(|owner|owner.pending_action())||self.rasters_mut().is_some_and(|owner|owner.pending_action());
        let entered=cx.with_native_receiving_work(&mut refusals.scope,demand,|native,offered,offered_work|{
            if !pending && (offered.maximum_items==0 || offered.maximum_copy_bytes<demand.copy_bytes || offered.maximum_capacity_bytes<demand.capacity_bytes || offered.maximum_release_bytes<demand.release_bytes || offered.maximum_depth<demand.depth || offered_work<work) { return Ok(()); }
            if let Some(layers)=self.layers_mut().filter(|owner|owner.status()==CanvasTypedLayerStatus::Running) {
                let exit=layers.step_batch(native,demand,work,if pending {1}else{maximum_actions}, &mut |_,spent| {
                    advanced|=spent!=0;
                    true
                })?;
                match exit {
                    CanvasSequenceBatchExit::Pending{work}=>advanced|=work!=0,
                    CanvasSequenceBatchExit::Failure(outcome)=>refusals.action=Some(outcome),
                    CanvasSequenceBatchExit::Stopped=>{}
                }
            } else if let Some(rasters)=self.rasters_mut() {
                match rasters.step(native,demand,work)? {
                    NativeReceivingEffectPoll::Pending{work}=>advanced|=work!=0,
                    NativeReceivingEffectPoll::Complete(outcome) if outcome.result.is_err()=>refusals.action=Some(outcome),
                    NativeReceivingEffectPoll::Complete(outcome)=>advanced|=outcome.work!=0,
                }
            }
            Ok(())
        })?;
        cx.settle_receiving_scope()?;
        advanced|=cx.retained_progress()!=before;
        if refusals.scope.as_ref().is_some_and(|scope|scope.call.is_err()||scope.source_refusal.is_some()) {
            return Ok((Refused,advanced));
        }
        refusals.scope=None;
        if refusals.action.is_some() { return Ok((Refused,advanced)); }
        Ok((if entered && self.ready(){Ready}else{Pending},advanced))
    }
}

impl CanvasSourceSequenceBridge {
    /// ♻️ Returns a recorded native action before closing any of its owned sequence state.
    pub fn recover_original_step(
        &mut self,
        refusals:&mut CanvasSourceNativeRefusals,
        demand:RetirementDemand,
        cx:&mut StepContext<'_>,
    ) -> Result<bool,OriginalTurnFailure> {
        if self.pending_layers_mut().is_none() && self.pending_rasters_mut().is_none() {
            return Ok(true);
        }
        if refusals.recovery.is_some() {
            return Err(ValueError::invariant("Canvas native recovery refusal still has an owner").into());
        }
        cx.recover_native_receiving(demand,|native|{
            let poll=if let Some(layers)=self.pending_layers_mut() {
                layers.recover(native)
            } else {
                self.pending_rasters_mut().expect("checked native Canvas action").recover(native)
            };
            match poll {
                Ok(NativeReceivingEffectPoll::Pending{work})=>RetainedWorkOutcome{result:Ok(Default::default()),work},
                Ok(NativeReceivingEffectPoll::Complete(outcome))=>{
                    let progress=outcome.result.as_ref().map_or_else(
                        NativeReceivingEffectFailure::retained_progress,|step|step.progress(),
                    );
                    let work=outcome.work;
                    if outcome.result.is_err() { refusals.recovery=Some(outcome); }
                    RetainedWorkOutcome{result:Ok(progress),work}
                }
                Err(error)=>RetainedWorkOutcome{result:Err(error.into()),work:0},
            }
        })?;
        Ok(self.pending_layers_mut().is_none() && self.pending_rasters_mut().is_none())
    }
}

use semio_framework_job::{RetainedCloneProgress,receive_original_retained_work};
use semio_framework_value::RetainedAllocationEffect;
use semio_renderer_wgpu_scene_state::{CanvasLayer,CanvasLayerRetirement};
use std::mem::size_of;

/// 📦 Receives the complete private projection before its planner may take either input.
#[derive(Default)]
pub struct CanvasDecodedSource {
    pub layers: Option<Vec<CanvasLayer>>,
    pub rasters: Option<Vec<(String,String)>>,
    retiring_layer: Option<CanvasLayerRetirement>,
    sealed: Option<CanvasMountedSourceClaim>,
}

impl CanvasSourceSequenceBridge {
    /// 📥 Transfers one fully decoded lane while keeping both original sequence cursors available for retirement.
    pub fn take_decoded_original_step(
        &mut self,
        output:&mut CanvasDecodedSource,
        cx:&mut StepContext<'_>,
    ) -> Result<(bool,bool),OriginalTurnFailure> {
        if output.sealed.is_some_and(|claim|claim!=self.claim) {
            return Err(ValueError::invariant("decoded Canvas owner reused for another candidate").into());
        }
        if output.layers.is_some() && output.rasters.is_some() { return Ok((true,false)); }
        let grant=cx.retained_grant();
        let Some((result,work))=cx.with_original_source_effect(grant,|_,effect|self.take_decoded_original(output,effect))? else {
            return Ok((false,false));
        };
        let advanced=result.as_ref().is_ok_and(|progress|*progress!=RetainedCloneProgress::default());
        if advanced || result.is_err() || work!=0 {
            receive_original_retained_work(cx,RetainedWorkOutcome{result:result.map(RetainedCloneStep::Progress),work})?;
        }
        Ok((output.layers.is_some()&&output.rasters.is_some(),advanced))
    }

    fn take_decoded_original(
        &mut self,
        output:&mut CanvasDecodedSource,
        effect:&mut RetainedAllocationEffect<'_>,
    ) -> Result<RetainedCloneProgress,ValueError> {
        if output.sealed.is_none() {
            let copy=size_of::<Option<CanvasMountedSourceClaim>>();
            if !self.ready() || !super::pay(effect,copy)? { return Ok(Default::default()); }
            output.sealed=Some(self.claim);
            return Ok(super::receipt(copy));
        }
        if output.layers.is_none() {
            let Some(layers)=self.layers_mut() else { return Err(ValueError::invariant("sealed Canvas layer owner absent")); };
            let Some((value,progress))=layers.take_ready_original(effect)? else {return Ok(Default::default());};
            output.layers=Some(value);
            return Ok(progress);
        }
        if let Some(rasters)=self.rasters_mut() {
            let Some((value,progress))=rasters.take_ready_original(effect)? else {return Ok(Default::default());};
            output.rasters=Some(value);
            return Ok(progress);
        }
        let copy=size_of::<Option<Vec<(String,String)>>>();
        if !self.raster_absent || !super::pay(effect,copy)? { return Ok(Default::default()); }
        output.rasters=Some(Vec::new());
        Ok(super::receipt(copy))
    }
}

impl CanvasDecodedSource {
    /// 🧹 Checks whether every decoded allocation has moved to the painter or retired.
    pub fn terminal_is_empty(&self) -> bool {
        self.layers.is_none() && self.rasters.is_none() && self.retiring_layer.is_none()
    }

    /// ♻️ Returns one bounded release for projections that did not reach a painter.
    pub fn close_original_step(&mut self,cx:&mut StepContext<'_>) -> Result<bool,OriginalTurnFailure> {
        if self.terminal_is_empty() { return Ok(true); }
        let grant=cx.retained_grant();
        let Some((result,work))=cx.with_original_source_effect(grant,|_,effect|self.close_original(effect))? else {
            return Ok(false);
        };
        receive_original_retained_work(cx,RetainedWorkOutcome{result:result.map(RetainedCloneStep::Progress),work})?;
        Ok(self.terminal_is_empty())
    }

    fn close_original(&mut self,effect:&mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneProgress,ValueError> {
        let grant=effect.grant();
        if let Some(layer)=self.retiring_layer.as_mut() {
            if layer.is_empty() {
                let copy=size_of::<Option<CanvasLayerRetirement>>();
                if !super::pay(effect,copy)? { return Ok(Default::default()); }
                self.retiring_layer=None;
                return Ok(super::receipt(copy));
            }
            let need=layer.next_demand().map_err(|_|ValueError::invariant("decoded Canvas layer release quote unavailable"))?;
            if grant.maximum_depth<need.maximum_depth || grant.maximum_release_bytes<need.maximum_release_bytes
                || !super::pay(effect,need.maximum_copy_bytes)?
            { return Ok(Default::default()); }
            let (_,progress)=layer.close_step(need).map_err(|_|ValueError::invariant("decoded Canvas layer release changed"))?;
            return Ok(progress);
        }
        if let Some(layers)=self.layers.as_mut() {
            if !layers.is_empty() {
                let copy=size_of::<Option<CanvasLayer>>() + size_of::<Option<CanvasLayerRetirement>>();
                if !super::pay(effect,copy)? { return Ok(Default::default()); }
                self.retiring_layer=layers.pop().map(CanvasLayerRetirement::new);
                return Ok(super::receipt(copy));
            }
            let release=layers.capacity().checked_mul(size_of::<CanvasLayer>()).ok_or_else(||ValueError::invariant("decoded layer backing extent overflow"))?;
            let copy=size_of::<Option<Vec<CanvasLayer>>>();
            if grant.maximum_release_bytes<release || !super::pay(effect,copy)? { return Ok(Default::default()); }
            self.layers=None;
            return Ok(RetainedCloneProgress{released_bytes:release,..super::receipt(copy)});
        }
        self.close_rasters_original(effect)
    }

    fn close_rasters_original(&mut self,effect:&mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneProgress,ValueError> {
        let Some(rasters)=self.rasters.as_mut() else { return Ok(Default::default()); };
        let copy=size_of::<Option<Vec<(String,String)>>>();
        let grant=effect.grant();
        if let Some((id,url))=rasters.last_mut() {
            let text=[url,id].into_iter().find(|text|text.capacity()!=0);
            let release=text.as_ref().map_or(0,|text|text.capacity());
            if grant.maximum_release_bytes<release || !super::pay(effect,copy)? { return Ok(Default::default()); }
            if let Some(text)=text { drop(std::mem::take(text)); }
            else { rasters.pop(); }
            return Ok(RetainedCloneProgress{released_bytes:release,..super::receipt(copy)});
        }
        let release=rasters.capacity().checked_mul(size_of::<(String,String)>())
            .ok_or_else(||ValueError::invariant("decoded raster backing extent overflow"))?;
        if grant.maximum_release_bytes<release || !super::pay(effect,copy)? { return Ok(Default::default()); }
        self.rasters=None;
        Ok(RetainedCloneProgress{released_bytes:release,..super::receipt(copy)})
    }
}
