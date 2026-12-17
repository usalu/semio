//! 🌉 Transfers a witnessed Canvas source bundle into two stationary paired decoders.

use std::mem::{ManuallyDrop,size_of};
use semio_framework_job::RetainedCloneProgress;
use semio_framework_value::{OriginalRetirementPoll,RetainedAllocationEffect,ValueError};
use semio_framework_value::retirement::controlled::ControlledRetirement;
use crate::canvas_mounted_source_acquire::{CanvasMountedSourceBundle,CanvasMountedSourceClaim};
use crate::canvas_layer_records::CanvasRecordLayout;
use crate::canvas_typed_layers::{CanvasTypedLayerSequence,CanvasTypedLayerStatus,CanvasLayerSequencePoll};
use crate::canvas_paired_native::CanvasSequenceBox;
use crate::canvas_raster_source_sequence::{CanvasRasterSourceSequence,CanvasRasterSequenceStatus,CanvasRasterSequencePoll};
use crate::canvas_raster_paired_native::CanvasRasterSequenceBox;

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
enum Phase { Birth, Running, Closing, Taken, Closed }

/// 🧺 Keeps partially transferred inputs and stationary decoder owners together.
pub struct CanvasSourceSequenceBridge {
    bundle:ManuallyDrop<Option<CanvasMountedSourceBundle>>,
    claim:CanvasMountedSourceClaim,
    epochs:[u64;3], depth:u8, maximum_layers:usize, maximum_rasters:usize,
    layer_raw:ManuallyDrop<Option<CanvasTypedLayerSequence>>,
    raster_raw:ManuallyDrop<Option<CanvasRasterSourceSequence>>,
    layers:ManuallyDrop<Option<CanvasSequenceBox>>,
    rasters:ManuallyDrop<Option<CanvasRasterSequenceBox>>,
    raster_absent:bool, layer_closing:bool, raster_closing:bool,
    retiring:ManuallyDrop<Option<ControlledRetirement<String>>>, phase:Phase,
}

/// 📤 Gives the caller the same claim and both stable paid decoder owners.
pub struct CanvasSourceSequenceOwners {
    pub claim:CanvasMountedSourceClaim,
    pub layers:CanvasSequenceBox,
    pub rasters:Option<CanvasRasterSequenceBox>,
}

pub enum CanvasSourceBridgeClose {
    Pending(RetainedCloneProgress),
    Retire(OriginalRetirementPoll),
    Closed,
}

fn pay(effect:&mut RetainedAllocationEffect<'_>,bytes:usize)->Result<bool,ValueError>{
    let g=effect.grant();
    if g.maximum_items==0||g.maximum_copy_bytes<bytes||g.maximum_depth==0{return Ok(false)}
    effect.performed(1)
}
fn receipt(bytes:usize)->RetainedCloneProgress{RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()}}

impl CanvasSourceSequenceBridge {
    pub fn begin_original(bundle:&mut Option<CanvasMountedSourceBundle>,epochs:[u64;3],depth:u8,maximum_layers:usize,maximum_rasters:usize,effect:&mut RetainedAllocationEffect<'_>)->Result<Option<(Self,RetainedCloneProgress)>,ValueError>{
        let Some(source)=bundle.as_ref() else{return Ok(None)};
        if source.base.is_none()||epochs[0]==epochs[1]||epochs[0]==epochs[2]||epochs[1]==epochs[2]{return Err(ValueError::invariant("Canvas source bundle identity invalid"))}
        let bytes=size_of::<Self>()+size_of::<CanvasMountedSourceBundle>();if !pay(effect,bytes)?{return Ok(None)}
        let source=bundle.take().expect("funded Canvas bundle");let claim=source.claim;let raster_absent=source.raster.is_none();
        Ok(Some((Self{bundle:ManuallyDrop::new(Some(source)),claim,epochs,depth,maximum_layers,maximum_rasters,layer_raw:ManuallyDrop::new(None),raster_raw:ManuallyDrop::new(None),layers:ManuallyDrop::new(None),rasters:ManuallyDrop::new(None),raster_absent,layer_closing:false,raster_closing:false,retiring:ManuallyDrop::new(None),phase:Phase::Birth},receipt(bytes))))
    }
    /// 🌱 Advances exactly one sequence birth or stable allocation under the original effect.
    pub fn birth_step_original(&mut self,effect:&mut RetainedAllocationEffect<'_>)->Result<Option<RetainedCloneProgress>,ValueError>{
        if self.phase!=Phase::Birth{return Ok(None)}
        if self.layers.is_none(){
            if self.layer_raw.is_none(){let source=self.bundle.as_mut().expect("bundle");if let Some((owner,p))=CanvasTypedLayerSequence::begin_original(&mut source.base,&mut source.overlay,[self.epochs[0],self.epochs[1]],CanvasRecordLayout::LayerArray,self.depth,self.maximum_layers,effect)?{*self.layer_raw=Some(owner);return Ok(Some(p))}return Ok(None)}
            if let Some((owner,p))=CanvasSequenceBox::begin_original(&mut self.layer_raw,effect)?{*self.layers=Some(owner);return Ok(Some(p))}return Ok(None)
        }
        if !self.raster_absent&&self.rasters.is_none(){
            if self.raster_raw.is_none(){let source=self.bundle.as_mut().expect("bundle");if let Some((owner,p))=CanvasRasterSourceSequence::begin_original(&mut source.raster,self.epochs[2],self.depth,self.maximum_rasters,effect)?{*self.raster_raw=Some(owner);return Ok(Some(p))}return Ok(None)}
            if let Some((owner,p))=CanvasRasterSequenceBox::begin_original(&mut self.raster_raw,effect)?{*self.rasters=Some(owner);return Ok(Some(p))}return Ok(None)
        }
        let bytes=size_of::<Self>();if !pay(effect,bytes)?{return Ok(None)}self.phase=Phase::Running;Ok(Some(receipt(bytes)))
    }
    pub fn layers_mut(&mut self)->Option<&mut CanvasSequenceBox>{if self.phase!=Phase::Running{return None}self.layers.as_mut()}
    pub fn rasters_mut(&mut self)->Option<&mut CanvasRasterSequenceBox>{if self.phase!=Phase::Running{return None}self.rasters.as_mut()}
    pub fn pending_layers_mut(&mut self)->Option<&mut CanvasSequenceBox>{self.layers.as_mut().filter(|owner|owner.pending_action())}
    pub fn pending_rasters_mut(&mut self)->Option<&mut CanvasRasterSequenceBox>{self.rasters.as_mut().filter(|owner|owner.pending_action())}
    pub fn ready(&self)->bool{self.phase==Phase::Running&&self.layers.as_ref().is_some_and(|x|x.status()==CanvasTypedLayerStatus::Ready&&!x.pending_action())&&(self.raster_absent||self.rasters.as_ref().is_some_and(|x|x.status()==CanvasRasterSequenceStatus::Ready&&!x.pending_action()))}
    pub fn take_ready_original(&mut self,effect:&mut RetainedAllocationEffect<'_>)->Result<Option<(CanvasSourceSequenceOwners,RetainedCloneProgress)>,ValueError>{
        if !self.ready(){return Ok(None)}let bytes=size_of::<Self>()+size_of::<CanvasSourceSequenceOwners>();if !pay(effect,bytes)?{return Ok(None)}
        let source=self.bundle.as_ref().expect("empty source bundle");if source.base.is_some()||source.overlay.is_some()||source.raster.is_some(){return Err(ValueError::invariant("Canvas source bundle not fully consumed"))}self.bundle.take();
        self.phase=Phase::Taken;Ok(Some((CanvasSourceSequenceOwners{claim:self.claim,layers:self.layers.take().expect("ready layers"),rasters:self.rasters.take()},receipt(bytes))))
    }
    pub fn begin_close_original(&mut self,effect:&mut RetainedAllocationEffect<'_>)->Result<Option<RetainedCloneProgress>,ValueError>{
        if matches!(self.phase,Phase::Taken|Phase::Closed|Phase::Closing){return Ok(None)}let bytes=size_of::<Self>();if !pay(effect,bytes)?{return Ok(None)}self.phase=Phase::Closing;Ok(Some(receipt(bytes)))
    }
    /// ♻️ Exposes at most one retirement unit; pending paired actions must be recovered first.
    pub fn close_step_original(&mut self,effect:&mut RetainedAllocationEffect<'_>)->Result<CanvasSourceBridgeClose,ValueError>{
        use CanvasSourceBridgeClose as C;
        if self.phase==Phase::Closed{return Ok(C::Closed)}if self.phase!=Phase::Closing{return Err(ValueError::invariant("Canvas bridge close not begun"))}
        if let Some(owner)=self.layers.as_mut(){
            if owner.pending_action(){return Ok(C::Pending(Default::default()))}
            if !self.layer_closing&&owner.status()!=CanvasTypedLayerStatus::Closed{if let Some(p)=owner.begin_close_original(effect)?{self.layer_closing=true;return Ok(C::Pending(p))}return Ok(C::Pending(Default::default()))}
            if owner.status()!=CanvasTypedLayerStatus::Closed{return match owner.close_step_original(effect)?{Some(CanvasLayerSequencePoll::Pending(p))=>Ok(C::Pending(p)),Some(CanvasLayerSequencePoll::Retire(p))=>Ok(C::Retire(p)),Some(CanvasLayerSequencePoll::Closed)|None=>Ok(C::Pending(Default::default())),_=>Err(ValueError::invariant("Canvas layer bridge close state"))}}
            return Ok(C::Pending(CanvasSequenceBox::release_original(&mut self.layers,effect)?.unwrap_or_default()))
        }
        if let Some(owner)=self.rasters.as_mut(){
            if owner.pending_action(){return Ok(C::Pending(Default::default()))}
            if !self.raster_closing&&owner.status()!=CanvasRasterSequenceStatus::Closed{if let Some(p)=owner.begin_close_original(effect)?{self.raster_closing=true;return Ok(C::Pending(p))}return Ok(C::Pending(Default::default()))}
            if owner.status()!=CanvasRasterSequenceStatus::Closed{return match owner.close_step_original(effect)?{Some(CanvasRasterSequencePoll::Pending(p))=>Ok(C::Pending(p)),Some(CanvasRasterSequencePoll::Retire(p))=>Ok(C::Retire(p)),Some(CanvasRasterSequencePoll::Closed)|None=>Ok(C::Pending(Default::default())),_=>Err(ValueError::invariant("Canvas raster bridge close state"))}}
            return Ok(C::Pending(CanvasRasterSequenceBox::release_original(&mut self.rasters,effect)?.unwrap_or_default()))
        }
        if let Some(owner)=self.layer_raw.as_mut(){
            if !self.layer_closing{if let Some(p)=owner.begin_close_original(effect)?{self.layer_closing=true;return Ok(C::Pending(p))}return Ok(C::Pending(Default::default()))}
            return match owner.close_step_original(effect)?{CanvasLayerSequencePoll::Pending(p)=>Ok(C::Pending(p)),CanvasLayerSequencePoll::Retire(p)=>Ok(C::Retire(p)),CanvasLayerSequencePoll::Closed=>{let bytes=size_of::<Self>();if !pay(effect,bytes)?{return Ok(C::Pending(Default::default()))}*self.layer_raw=None;Ok(C::Pending(receipt(bytes)))},_=>Err(ValueError::invariant("Canvas layer raw close state"))}
        }
        if let Some(owner)=self.raster_raw.as_mut(){
            if !self.raster_closing{if let Some(p)=owner.begin_close_original(effect)?{self.raster_closing=true;return Ok(C::Pending(p))}return Ok(C::Pending(Default::default()))}
            return match owner.close_step_original(effect)?{CanvasRasterSequencePoll::Pending(p)=>Ok(C::Pending(p)),CanvasRasterSequencePoll::Retire(p)=>Ok(C::Retire(p)),CanvasRasterSequencePoll::Closed=>{let bytes=size_of::<Self>();if !pay(effect,bytes)?{return Ok(C::Pending(Default::default()))}*self.raster_raw=None;Ok(C::Pending(receipt(bytes)))},_=>Err(ValueError::invariant("Canvas raster raw close state"))}
        }
        if let Some(owner)=self.retiring.as_mut(){if !owner.terminal_is_empty(){return Ok(C::Retire(owner.step(effect.grant().maximum_copy_bytes.min(1024),effect)))}let bytes=size_of::<Self>();if !pay(effect,bytes)?{return Ok(C::Pending(Default::default()))}*self.retiring=None;return Ok(C::Pending(receipt(bytes)))}
        if let Some(bundle)=self.bundle.as_mut(){if bundle.base.is_some()||bundle.overlay.is_some()||bundle.raster.is_some(){let bytes=size_of::<Self>()+size_of::<ControlledRetirement<String>>();if !pay(effect,bytes)?{return Ok(C::Pending(Default::default()))}let source=bundle.base.take().or_else(||bundle.overlay.take()).or_else(||bundle.raster.take()).expect("owned source");*self.retiring=Some(ControlledRetirement::retain(source));return Ok(C::Pending(receipt(bytes)))}}
        let bytes=size_of::<Self>();if !pay(effect,bytes)?{return Ok(C::Pending(Default::default()))}*self.bundle=None;self.phase=Phase::Closed;Ok(C::Pending(receipt(bytes)))
    }
}
impl Drop for CanvasSourceSequenceBridge{fn drop(&mut self){if !matches!(self.phase,Phase::Taken|Phase::Closed){assert!(std::thread::panicking(),"Canvas bridge must close");return}unsafe{ManuallyDrop::drop(&mut self.bundle);ManuallyDrop::drop(&mut self.layer_raw);ManuallyDrop::drop(&mut self.raster_raw);ManuallyDrop::drop(&mut self.layers);ManuallyDrop::drop(&mut self.rasters);ManuallyDrop::drop(&mut self.retiring);}}}

/// 🎟️ Admits the bundle from the actual original job turn, retaining the owner before receipt settlement.
pub fn begin_bridge_on_step(cx:&mut semio_framework_job::StepContext<'_>,bundle:&mut Option<CanvasMountedSourceBundle>,owner:&mut Option<CanvasSourceSequenceBridge>,epochs:[u64;3],depth:u8,maximum_layers:usize,maximum_rasters:usize)->Result<bool,semio_framework_job::OriginalTurnFailure>{
    use semio_framework_value::{RetainedCloneStep,RetainedWorkOutcome};
    if owner.is_some(){return Ok(true)}let grant=cx.retained_grant();
    let Some((result,work))=cx.with_original_effect(grant,|_,effect|CanvasSourceSequenceBridge::begin_original(bundle,epochs,depth,maximum_layers,maximum_rasters,effect))? else{return Ok(false)};
    match result {
        Ok(Some((bridge,progress)))=>{*owner=Some(bridge);semio_framework_job::receive_original_retained_work::<ValueError>(cx,RetainedWorkOutcome{result:Ok(RetainedCloneStep::Progress(progress)),work})?;Ok(true)}
        Ok(None)=>{if work!=0{semio_framework_job::receive_original_retained_work::<ValueError>(cx,RetainedWorkOutcome{result:Ok(RetainedCloneStep::Progress(Default::default())),work})?;}Ok(false)}
        Err(error)=>{semio_framework_job::receive_original_retained_work(cx,RetainedWorkOutcome{result:Err(error),work})?;Ok(false)}
    }
}

/// 🌱 Pays one original sequence-birth turn without discarding a partially created owner.
pub fn birth_bridge_on_step(cx:&mut semio_framework_job::StepContext<'_>,bridge:&mut CanvasSourceSequenceBridge)->Result<bool,semio_framework_job::OriginalTurnFailure>{
    use semio_framework_value::{RetainedCloneStep,RetainedWorkOutcome};
    let grant=cx.retained_grant();let Some((result,work))=cx.with_original_effect(grant,|_,effect|bridge.birth_step_original(effect))? else{return Ok(false)};
    match result {
        Ok(Some(progress))=>{semio_framework_job::receive_original_retained_work::<ValueError>(cx,RetainedWorkOutcome{result:Ok(RetainedCloneStep::Progress(progress)),work})?;Ok(true)}
        Ok(None)=>{if work!=0{semio_framework_job::receive_original_retained_work::<ValueError>(cx,RetainedWorkOutcome{result:Ok(RetainedCloneStep::Progress(Default::default())),work})?;}Ok(false)}
        Err(error)=>{semio_framework_job::receive_original_retained_work(cx,RetainedWorkOutcome{result:Err(error),work})?;Ok(false)}
    }
}
