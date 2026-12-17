//! 🧺 Counts, decodes and projects private Canvas layers into one exact final vector.

use std::{alloc::{Layout,alloc},mem::{ManuallyDrop,size_of}};
use semio_framework_job::{RetainedCloneGrant,RetainedCloneProgress};
use semio_framework_value::{DslValue,OriginalRetirementPoll,RetainedAllocationEffect,ValueError};
use semio_framework_value::retirement::controlled::ControlledRetirement;
use semio_framework_value_native_owned::native_decoding::NativeDecodeControl;
use semio_renderer_wgpu_scene_state::{CanvasLayer,CanvasLayerProjection,CanvasLayerProjectionStep,CanvasLayerRetirement};
use crate::canvas_layer_records::{CanvasRecordCursor,CanvasRecordFault,CanvasRecordLayout,CanvasRecordStep};
use crate::canvas_record_sequence::{CanvasRecordSequence,CanvasRecordSequencePoll,CanvasRecordSequenceStep};

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum CanvasLayerSequenceFault { Framing(CanvasRecordFault),Limit,Grammar,Projection,Allocation,Invariant }
pub enum CanvasLayerSequencePoll { Pending(RetainedCloneProgress),Retire(OriginalRetirementPoll),Ready,Fault(CanvasLayerSequenceFault),Closed }
#[derive(Clone,Copy,PartialEq,Eq)]
enum Phase { Count, MoveSource, Begin, Reserve, Read, Target, Project, RetireRecord, Append, DrainSequence, Ready, Closing, Taken, Closed, Fault(CanvasLayerSequenceFault) }

/// 🧮 Owns one immutable source, at most one generic record and the exact private typed vector.
pub struct CanvasTypedLayerSequence {
    source: ManuallyDrop<ControlledRetirement<String>>, overlay: ManuallyDrop<ControlledRetirement<String>>, pending_source: ManuallyDrop<Option<String>>, epochs:[u64;2], has_overlay:bool, lane:u8, first_count:usize, layout:CanvasRecordLayout, depth:u8,
    count_cursor:CanvasRecordCursor, count:usize, maximum:usize, sequence:ManuallyDrop<Option<CanvasRecordSequence>>,
    record:ManuallyDrop<Option<ControlledRetirement<DslValue>>>, target:ManuallyDrop<Option<CanvasLayer>>, projection:CanvasLayerProjection,
    layers:ManuallyDrop<Vec<CanvasLayer>>, backing:bool, layer_close:ManuallyDrop<Option<CanvasLayerRetirement>>, phase:Phase,
}

fn pay(effect:&mut RetainedAllocationEffect<'_>,bytes:usize)->Result<bool,ValueError>{let g=effect.grant();if g.maximum_items==0||g.maximum_copy_bytes<bytes||g.maximum_depth==0{return Ok(false)}effect.performed(1)}
fn receipt(bytes:usize)->RetainedCloneProgress{RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()}}
fn pending()->CanvasLayerSequencePoll{CanvasLayerSequencePoll::Pending(Default::default())}
fn with_outer_work(poll:OriginalRetirementPoll)->OriginalRetirementPoll{use semio_framework_value::RetainedWorkPoll;match poll{RetainedWorkPoll::Pending{work}=>RetainedWorkPoll::Pending{work:work+1},RetainedWorkPoll::Complete(mut outcome)=>{outcome.work+=1;RetainedWorkPoll::Complete(outcome)}}}

impl CanvasTypedLayerSequence {
    pub fn begin_original(source:&mut Option<String>,overlay:&mut Option<String>,epochs:[u64;2],layout:CanvasRecordLayout,depth:u8,maximum:usize,effect:&mut RetainedAllocationEffect<'_>)->Result<Option<(Self,RetainedCloneProgress)>,ValueError>{
        let Some(len)=source.as_ref().map(String::len) else{return Ok(None)};let bytes=size_of::<Self>();if !pay(effect,bytes)?{return Ok(None)}
        let source=source.take().expect("funded source");let overlay=overlay.take();let has_overlay=overlay.is_some();Ok(Some((Self{source:ManuallyDrop::new(ControlledRetirement::retain(source)),overlay:ManuallyDrop::new(overlay.map_or_else(ControlledRetirement::empty,ControlledRetirement::retain)),pending_source:ManuallyDrop::new(None),epochs,has_overlay,lane:0,first_count:0,layout,depth,count_cursor:CanvasRecordCursor::new(layout,epochs[0],len,depth),count:0,maximum,sequence:ManuallyDrop::new(None),record:ManuallyDrop::new(None),target:ManuallyDrop::new(None),projection:CanvasLayerProjection::new(),layers:ManuallyDrop::new(Vec::new()),backing:false,layer_close:ManuallyDrop::new(None),phase:Phase::Count},receipt(bytes))))
    }
    pub fn step_original(&mut self,control:&mut NativeDecodeControl<'_>,effect:&mut RetainedAllocationEffect<'_>)->Result<CanvasLayerSequencePoll,ValueError>{
        let index=match self.phase {Phase::Count=>0,Phase::MoveSource=>1,Phase::Begin=>2,Phase::Reserve=>3,Phase::Read=>4,Phase::Target=>5,Phase::Project=>6,Phase::RetireRecord=>7,Phase::Append=>8,Phase::DrainSequence=>9,_=>10};
        PROFILE_LAST.store(index,std::sync::atomic::Ordering::Relaxed);
        let result=self.profiled_step(control,effect);
        let progress=match &result {Ok(CanvasLayerSequencePoll::Pending(p))=>*p,Ok(CanvasLayerSequencePoll::Retire(semio_framework_value::RetainedWorkPoll::Complete(turn)))=>turn.result.as_ref().map(|step|step.progress()).unwrap_or_default(),_=>Default::default()};
        PROFILE_COUNT[index].fetch_add(1,std::sync::atomic::Ordering::Relaxed);
        PROFILE_COPY[index].fetch_add(progress.copied_bytes as u64,std::sync::atomic::Ordering::Relaxed);
        PROFILE_ALLOC[index].fetch_add(progress.retained_capacity_bytes as u64,std::sync::atomic::Ordering::Relaxed);
        result
    }
    fn profiled_step(&mut self,control:&mut NativeDecodeControl<'_>,effect:&mut RetainedAllocationEffect<'_>)->Result<CanvasLayerSequencePoll,ValueError>{
        use CanvasLayerSequencePoll as P;use CanvasLayerSequenceFault as F;
        match self.phase {
            Phase::Fault(fault)=>Ok(P::Fault(fault)),Phase::Ready=>Ok(P::Ready),Phase::Taken|Phase::Closed=>Ok(P::Closed),Phase::Closing=>self.close_step_original(effect),
            Phase::Count=>{
                let overhead=size_of::<CanvasRecordCursor>()+2*size_of::<usize>()+size_of::<u8>()+size_of::<Phase>();let grant=effect.grant();if grant.maximum_items<2||grant.maximum_copy_bytes<overhead||!effect.performed(1)?{return Ok(pending())}let child=RetainedCloneGrant{maximum_items:grant.maximum_items-1,maximum_copy_bytes:grant.maximum_copy_bytes-overhead,..grant};
                let Some(source)=(if self.lane==0{self.source.original()}else{self.overlay.original()}) else{return Err(ValueError::invariant("Canvas count source absent"))};
                let (step,mut progress)=self.count_cursor.step(self.epochs[self.lane as usize],source.as_bytes(),&mut effect.nested(child))?;
                if matches!(step,CanvasRecordStep::Pending) && progress==Default::default(){return Ok(pending())}
                progress.copied_items+=1;progress.copied_bytes+=overhead;
                match step {CanvasRecordStep::Record(_)=>{if self.count==self.maximum {self.phase=Phase::Fault(F::Limit)}else{self.count+=1}},CanvasRecordStep::Complete=>{if self.lane==0&&self.has_overlay{self.first_count=self.count;self.lane=1;let len=self.overlay.original().expect("overlay").len();self.count_cursor=CanvasRecordCursor::new(self.layout,self.epochs[1],len,self.depth)}else{if self.lane==0{self.first_count=self.count}self.lane=0;self.phase=Phase::MoveSource}},CanvasRecordStep::Fault(f)=>self.phase=Phase::Fault(F::Framing(f)),CanvasRecordStep::Pending=>{}}
                Ok(P::Pending(progress))
            }
            Phase::MoveSource=>{let bytes=size_of::<Self>();if !pay(effect,bytes)?{return Ok(pending())}*self.pending_source=if self.lane==0{self.source.take_original()}else{self.overlay.take_original()};if self.pending_source.is_none(){self.phase=Phase::Fault(F::Invariant)}else{self.phase=Phase::Begin}Ok(P::Pending(receipt(bytes)))}
            Phase::Begin=>{let overhead=size_of::<Self>();let grant=effect.grant();if grant.maximum_items<2||grant.maximum_copy_bytes<overhead||!effect.performed(1)?{return Ok(pending())}let child=RetainedCloneGrant{maximum_items:grant.maximum_items-1,maximum_copy_bytes:grant.maximum_copy_bytes-overhead,..grant};let Some((sequence,mut progress))=CanvasRecordSequence::begin(&mut self.pending_source,self.epochs[self.lane as usize],self.layout,self.depth,&mut effect.nested(child))? else{return Ok(pending())};*self.sequence=Some(sequence);self.phase=if self.backing{Phase::Read}else{Phase::Reserve};progress.copied_items+=1;progress.copied_bytes+=overhead;Ok(P::Pending(progress))}
            Phase::Reserve=>{
                if self.count==0 {if !pay(effect,size_of::<Self>())?{return Ok(pending())}self.backing=true;self.phase=Phase::Read;return Ok(P::Pending(receipt(size_of::<Self>()))) }
                let Ok(layout)=Layout::array::<CanvasLayer>(self.count) else {if !pay(effect,size_of::<Self>())?{return Ok(pending())}self.phase=Phase::Fault(F::Limit);return Ok(P::Pending(receipt(size_of::<Self>()))) };let g=effect.grant();if g.maximum_items==0||g.maximum_capacity_bytes<layout.size()||g.maximum_copy_bytes<size_of::<Self>()||g.maximum_depth==0||effect.actual().is_some()||!effect.performed(1)?{return Ok(pending())}
                let pointer=unsafe{alloc(layout)}.cast::<CanvasLayer>();*effect.actual()=Some(if pointer.is_null(){0}else{layout.size()});if pointer.is_null(){self.phase=Phase::Fault(F::Allocation);return Ok(P::Pending(receipt(size_of::<Self>()))) }
                *self.layers=unsafe{Vec::from_raw_parts(pointer,0,self.count)};self.backing=true;self.phase=Phase::Read;Ok(P::Pending(RetainedCloneProgress{retained_capacity_bytes:layout.size(),..receipt(size_of::<Self>())}))
            }
            Phase::Read=>{
                let overhead=size_of::<CanvasRecordSequence>()+size_of::<Option<ControlledRetirement<DslValue>>>()+size_of::<Phase>();let grant=effect.grant();if grant.maximum_items<2||grant.maximum_copy_bytes<overhead||!effect.performed(1)?{return Ok(pending())}let child=RetainedCloneGrant{maximum_items:grant.maximum_items-1,maximum_copy_bytes:grant.maximum_copy_bytes-overhead,..grant};
                match self.sequence.as_mut().expect("sequence").step(control,&mut effect.nested(child))? {
                    CanvasRecordSequencePoll::Retire(poll)=>Ok(P::Retire(with_outer_work(poll))),
                    CanvasRecordSequencePoll::Advance(step,mut progress)=>{progress.copied_items+=1;progress.copied_bytes+=overhead;match step{CanvasRecordSequenceStep::PrivateRecord(record)=>{let expected=if self.lane==0{self.first_count}else{self.count};if self.layers.len()==expected {*self.record=Some(record);self.phase=Phase::Fault(F::Invariant)}else{*self.record=Some(record);self.phase=Phase::Target}},CanvasRecordSequenceStep::Complete=>{let expected=if self.lane==0{self.first_count}else{self.count};if self.layers.len()!=expected{self.phase=Phase::Fault(F::Invariant)}else{self.sequence.as_mut().unwrap().begin_close();self.phase=Phase::DrainSequence}},CanvasRecordSequenceStep::Fault(_)=>self.phase=Phase::Fault(F::Grammar),CanvasRecordSequenceStep::Closed=>self.phase=Phase::Fault(F::Invariant),CanvasRecordSequenceStep::Pending=>{}}Ok(P::Pending(progress))}
                }
            }
            Phase::Target=>{let overhead=size_of::<Self>();let grant=effect.grant();if grant.maximum_items<2||grant.maximum_copy_bytes<overhead||!effect.performed(1)?{return Ok(pending())}let child=RetainedCloneGrant{maximum_items:grant.maximum_items-1,maximum_copy_bytes:grant.maximum_copy_bytes-overhead,..grant};let Some((target,mut progress))=CanvasLayerProjection::new_target(&mut effect.nested(child))? else{return Ok(pending())};*self.target=Some(target);self.projection=CanvasLayerProjection::new();self.phase=Phase::Project;progress.copied_items+=1;progress.copied_bytes+=overhead;Ok(P::Pending(progress))}
            Phase::Project=>{let overhead=size_of::<Phase>();let grant=effect.grant();if grant.maximum_items<2||grant.maximum_copy_bytes<overhead||!effect.performed(1)?{return Ok(pending())}let child=RetainedCloneGrant{maximum_items:grant.maximum_items-1,maximum_copy_bytes:grant.maximum_copy_bytes-overhead,..grant};let (step,mut progress)=self.projection.step(self.record.as_mut().expect("record"),self.target.as_mut().expect("target"),&mut effect.nested(child))?;match step{CanvasLayerProjectionStep::Complete=>self.phase=Phase::RetireRecord,CanvasLayerProjectionStep::Invalid|CanvasLayerProjectionStep::Unsupported=>self.phase=Phase::Fault(F::Projection),CanvasLayerProjectionStep::Pending=>{}}progress.copied_items+=1;progress.copied_bytes+=overhead;Ok(P::Pending(progress))}
            Phase::RetireRecord=>{let record=self.record.as_mut().expect("record");if !record.terminal_is_empty(){return Ok(P::Retire(record.step(effect.grant().maximum_copy_bytes.min(1024),effect)))}let bytes=size_of::<Self>();if !pay(effect,bytes)?{return Ok(pending())}*self.record=None;self.phase=Phase::Append;Ok(P::Pending(receipt(bytes)))}
            Phase::Append=>{let bytes=size_of::<CanvasLayer>()+size_of::<Self>();if !pay(effect,bytes)?{return Ok(pending())}if !self.projection.is_complete()||self.layers.len()>=self.count{self.phase=Phase::Fault(F::Invariant)}else{self.layers.push(self.target.take().expect("target"));self.phase=Phase::Read}Ok(P::Pending(receipt(bytes)))}
            Phase::DrainSequence=>{let overhead=size_of::<Self>();let grant=effect.grant();if grant.maximum_items<2||grant.maximum_copy_bytes<overhead||!effect.performed(1)?{return Ok(pending())}let child=RetainedCloneGrant{maximum_items:grant.maximum_items-1,maximum_copy_bytes:grant.maximum_copy_bytes-overhead,..grant};match self.sequence.as_mut().expect("sequence").close_step(&mut effect.nested(child))?{CanvasRecordSequencePoll::Retire(p)=>Ok(P::Retire(with_outer_work(p))),CanvasRecordSequencePoll::Advance(step,mut progress)=>{progress.copied_items+=1;progress.copied_bytes+=overhead;if matches!(step,CanvasRecordSequenceStep::Closed){if self.lane==0&&self.has_overlay{*self.sequence=None;self.lane=1;self.phase=Phase::MoveSource}else{self.phase=Phase::Ready}}Ok(P::Pending(progress))}}}
        }
    }
    pub fn take_ready_original(&mut self,effect:&mut RetainedAllocationEffect<'_>)->Result<Option<(Vec<CanvasLayer>,RetainedCloneProgress)>,ValueError>{let bytes=size_of::<Vec<CanvasLayer>>()+size_of::<Self>();if self.phase!=Phase::Ready||!pay(effect,bytes)?{return Ok(None)}self.phase=Phase::Taken;self.backing=false;Ok(Some((std::mem::take(&mut *self.layers),receipt(bytes))))}
    pub fn begin_close_original(&mut self,effect:&mut RetainedAllocationEffect<'_>)->Result<Option<RetainedCloneProgress>,ValueError>{if matches!(self.phase,Phase::Taken|Phase::Closing|Phase::Closed){return Ok(None)}if !pay(effect,size_of::<Self>())?{return Ok(None)}if let Some(sequence)=self.sequence.as_mut(){sequence.begin_close()}self.phase=Phase::Closing;Ok(Some(receipt(size_of::<Self>())))}
    pub fn close_step_original(&mut self,effect:&mut RetainedAllocationEffect<'_>)->Result<CanvasLayerSequencePoll,ValueError>{
        use CanvasLayerSequencePoll as P;if self.phase==Phase::Closed{return Ok(P::Closed)}if self.phase!=Phase::Closing{return Err(ValueError::invariant("Canvas layer close not begun"))}
        if let Some(record)=self.record.as_mut(){if !record.terminal_is_empty(){return Ok(P::Retire(record.step(effect.grant().maximum_copy_bytes.min(1024),effect)))}if !pay(effect,size_of::<Self>())?{return Ok(pending())}*self.record=None;return Ok(P::Pending(receipt(size_of::<Self>())))}
        if let Some(owner)=self.layer_close.as_mut(){let demand=owner.next_demand().map_err(|_|ValueError::invariant("Canvas layer close quote refused"))?;let g=effect.grant();let bytes=size_of::<Self>();if g.maximum_items<demand.maximum_items+1||g.maximum_copy_bytes<bytes||g.maximum_release_bytes<demand.maximum_release_bytes||g.maximum_depth<demand.maximum_depth||!effect.performed(1)?{return Ok(pending())}let child=RetainedCloneGrant{maximum_items:g.maximum_items-1,maximum_copy_bytes:g.maximum_copy_bytes-bytes,..g};let (done,mut progress)=owner.close_step(child).map_err(|_|ValueError::invariant("Canvas layer close refused"))?;if done{*self.layer_close=None}progress.copied_items+=1;progress.copied_bytes+=bytes;return Ok(P::Pending(progress))}
        if self.target.is_some()||!self.layers.is_empty(){let bytes=size_of::<CanvasLayerRetirement>()+size_of::<Self>();if !pay(effect,bytes)?{return Ok(pending())}let target=self.target.take().or_else(||self.layers.pop()).expect("owned layer");*self.layer_close=Some(CanvasLayerRetirement::new(target));return Ok(P::Pending(receipt(bytes)))}
        if self.backing {let bytes=self.layers.capacity().checked_mul(size_of::<CanvasLayer>()).ok_or_else(||ValueError::invariant("Canvas backing overflow"))?;let g=effect.grant();let copied=size_of::<Self>();if g.maximum_items==0||g.maximum_copy_bytes<copied||g.maximum_release_bytes<bytes||g.maximum_depth==0||!effect.performed(1)?{return Ok(pending())}drop(std::mem::take(&mut *self.layers));self.backing=false;return Ok(P::Pending(RetainedCloneProgress{copied_items:1,copied_bytes:copied,released_bytes:bytes,..Default::default()}))}
        if let Some(sequence)=self.sequence.as_mut(){return match sequence.close_step(effect)?{CanvasRecordSequencePoll::Retire(p)=>Ok(P::Retire(p)),CanvasRecordSequencePoll::Advance(CanvasRecordSequenceStep::Closed,_)=>{if !pay(effect,size_of::<Self>())?{return Ok(pending())}*self.sequence=None;Ok(P::Pending(receipt(size_of::<Self>())))},CanvasRecordSequencePoll::Advance(_,progress)=>Ok(P::Pending(progress))}}
        if self.pending_source.is_some(){let bytes=size_of::<ControlledRetirement<String>>();if !pay(effect,bytes)?{return Ok(pending())}if self.lane==0{*self.source=ControlledRetirement::retain(self.pending_source.take().unwrap())}else{*self.overlay=ControlledRetirement::retain(self.pending_source.take().unwrap())}return Ok(P::Pending(receipt(bytes)))}
        if !self.source.terminal_is_empty(){return Ok(P::Retire(self.source.step(effect.grant().maximum_copy_bytes.min(1024),effect)))}
        if !self.overlay.terminal_is_empty(){return Ok(P::Retire(self.overlay.step(effect.grant().maximum_copy_bytes.min(1024),effect)))}
        if !pay(effect,size_of::<Self>())?{return Ok(pending())}self.phase=Phase::Closed;Ok(P::Pending(receipt(size_of::<Self>())))
    }
}

impl Drop for CanvasTypedLayerSequence {fn drop(&mut self){if !matches!(self.phase,Phase::Taken|Phase::Closed){assert!(std::thread::panicking(),"Canvas typed sequence must be taken or closed");return}unsafe{ManuallyDrop::drop(&mut self.source);ManuallyDrop::drop(&mut self.overlay);ManuallyDrop::drop(&mut self.pending_source);ManuallyDrop::drop(&mut self.sequence);ManuallyDrop::drop(&mut self.record);ManuallyDrop::drop(&mut self.target);ManuallyDrop::drop(&mut self.layers);ManuallyDrop::drop(&mut self.layer_close);}}}

#[cfg(test)] static PROFILE_COUNT:[std::sync::atomic::AtomicU64;11]=[const {std::sync::atomic::AtomicU64::new(0)};11];
#[cfg(test)] static PROFILE_COPY:[std::sync::atomic::AtomicU64;11]=[const {std::sync::atomic::AtomicU64::new(0)};11];
#[cfg(test)] static PROFILE_ALLOC:[std::sync::atomic::AtomicU64;11]=[const {std::sync::atomic::AtomicU64::new(0)};11];
#[cfg(test)] pub fn print_profile(){for i in 0..11{println!("CANVAS_PHASE index={} calls={} copy={} alloc={}",i,PROFILE_COUNT[i].load(std::sync::atomic::Ordering::Relaxed),PROFILE_COPY[i].load(std::sync::atomic::Ordering::Relaxed),PROFILE_ALLOC[i].load(std::sync::atomic::Ordering::Relaxed));}}

#[cfg(test)] static PROFILE_LAST:std::sync::atomic::AtomicUsize=std::sync::atomic::AtomicUsize::new(10);
#[cfg(test)] static PROFILE_OUTER:[std::sync::atomic::AtomicU64;11]=[const {std::sync::atomic::AtomicU64::new(0)};11];
#[cfg(test)] pub fn note_outer(before:RetainedCloneProgress,after:RetainedCloneProgress){let i=PROFILE_LAST.load(std::sync::atomic::Ordering::Relaxed);PROFILE_OUTER[i].fetch_add(after.copied_bytes.saturating_sub(before.copied_bytes) as u64,std::sync::atomic::Ordering::Relaxed);}
#[cfg(test)] pub fn print_outer(){for i in 0..11{println!("CANVAS_OUTER index={} copy={}",i,PROFILE_OUTER[i].load(std::sync::atomic::Ordering::Relaxed));}}

#[cfg(test)] static PROFILE_STOCK:[std::sync::atomic::AtomicU64;11]=[const {std::sync::atomic::AtomicU64::new(0)};11];
#[cfg(test)] pub fn note_stock(bytes:usize){let i=PROFILE_LAST.load(std::sync::atomic::Ordering::Relaxed);PROFILE_STOCK[i].fetch_add(bytes as u64,std::sync::atomic::Ordering::Relaxed);}
#[cfg(test)] pub fn print_stock(){for i in 0..11{println!("CANVAS_STOCK index={} copy={}",i,PROFILE_STOCK[i].load(std::sync::atomic::Ordering::Relaxed));}}

#[cfg(test)] static PROFILE_BIRTH:[std::sync::atomic::AtomicU64;11]=[const {std::sync::atomic::AtomicU64::new(0)};11];
#[cfg(test)] pub fn note_birth(bytes:usize){let i=PROFILE_LAST.load(std::sync::atomic::Ordering::Relaxed);PROFILE_BIRTH[i].fetch_add(bytes as u64,std::sync::atomic::Ordering::Relaxed);}
#[cfg(test)] pub fn print_birth(){for i in 0..11{println!("CANVAS_BIRTH index={} copy={}",i,PROFILE_BIRTH[i].load(std::sync::atomic::Ordering::Relaxed));}}
