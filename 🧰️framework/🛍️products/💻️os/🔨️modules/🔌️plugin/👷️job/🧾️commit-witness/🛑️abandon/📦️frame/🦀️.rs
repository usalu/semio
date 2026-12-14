//! 📦️ Paid receiving and cancellation of one bounded control frame.
use semio_framework_value::{RetainedAllocationEffect,RetainedCloneGrant,RetainedCloneProgress,RetainedCloneStep,RetainedWorkPoll,RetirementDemand,ValueError,ValueRefusalKind};
use semio_framework_value::retirement::controlled::ControlledRetirement;
use std::mem::size_of;

#[derive(Clone,Copy,PartialEq,Eq)]
enum Stage { Allocate, Copy, Ready, Closed }
/// 📥️ Keeps the inline frame and its partially allocated wire until paid transfer or close.
pub struct ControlFrameReceiver<const N:usize> { frame:[u8;N], len:usize, wire:Option<Vec<u8>>, retiring:Option<ControlledRetirement<Vec<u8>>>, stage:Stage, closing:bool }
fn fits(d:RetirementDemand,g:RetainedCloneGrant)->bool{g.maximum_items>0&&g.maximum_copy_bytes>=d.copy_bytes&&g.maximum_capacity_bytes>=d.capacity_bytes&&g.maximum_release_bytes>=d.release_bytes&&g.maximum_depth>=d.depth}
fn invalid(message:&'static str)->ValueError{ValueError::literal(ValueRefusalKind::InvariantViolated,message)}
impl<const N:usize> ControlFrameReceiver<N> {
 /// 📏️ Quotes taking custody of the fixed frame without allocating.
 pub fn capture_demand()->RetirementDemand{RetirementDemand{copy_bytes:2*size_of::<Self>(),depth:1,..Default::default()}}
 /// 🎟️ Captures a fixed frame only when its inline custody is funded.
 pub fn capture(frame:&[u8;N],grant:RetainedCloneGrant)->Option<(Self,RetainedCloneProgress)>{Self::capture_slice(frame,grant)}
 /// 🎟️ Captures a bounded variable-length frame without publishing padding.
 pub fn capture_slice(frame:&[u8],grant:RetainedCloneGrant)->Option<(Self,RetainedCloneProgress)>{let d=Self::capture_demand();if frame.len()>N||!fits(d,grant){return None}let mut bytes=[0;N];bytes[..frame.len()].copy_from_slice(frame);Some((Self{frame:bytes,len:frame.len(),wire:Some(Vec::new()),retiring:None,stage:Stage::Allocate,closing:false},RetainedCloneProgress{copied_items:1,copied_bytes:d.copy_bytes,..Default::default()}))}
 /// 📏️ Identifies the exact backing extent that must be born under its original Source.
 pub fn allocation_needed(&self)->Option<usize>{(self.stage==Stage::Allocate&&!self.closing).then_some(self.len)}
 /// 📏️ Quotes the original backing handoff before either owner changes.
 pub fn install_backing_demand(&self)->RetirementDemand{RetirementDemand{copy_bytes:2*size_of::<Option<Vec<u8>>>()+size_of::<Stage>(),depth:1,..Default::default()}}
 /// 🎟️ Moves an already admitted empty backing into this receiver under its own grant.
 pub fn install_backing(&mut self,backing:&mut Option<Vec<u8>>,grant:RetainedCloneGrant)->Result<RetainedCloneStep,ValueError>{
  if self.stage!=Stage::Allocate||self.closing{return Err(invalid("control frame is not awaiting its original backing"))}
  let Some(candidate)=backing.as_ref()else{return Ok(RetainedCloneStep::Progress(Default::default()))};
  if !candidate.is_empty()||candidate.capacity()<self.len{return Err(invalid("control frame backing has the wrong extent"))}
  let demand=self.install_backing_demand();let copy=demand.copy_bytes;if !fits(demand,grant){return Ok(RetainedCloneStep::Progress(Default::default()))}
  self.wire=backing.take();self.stage=if self.len==0{Stage::Ready}else{Stage::Copy};Ok(RetainedCloneStep::Complete(RetainedCloneProgress{copied_items:1,copied_bytes:copy,..Default::default()}))
 }
 fn parent()->usize{size_of::<Stage>()+size_of::<Option<Vec<u8>>>()+size_of::<bool>()}
 /// 🔭️ Reports whether the complete wire is available for paid transfer.
 pub fn ready(&self)->bool{self.stage==Stage::Ready&&!self.closing}
 /// 🏁️ Confirms that no allocation or retirement owner remains.
 pub fn terminal_is_empty(&self)->bool{self.stage==Stage::Closed&&self.wire.is_none()&&self.retiring.is_none()}
 /// 📏️ Quotes the next allocation or bounded copy.
 pub fn next_demand(&self,body:usize)->Result<RetirementDemand,ValueError>{if self.closing{return self.close_demand(body)}let parent=Self::parent();let mut d=match self.stage{Stage::Allocate=>RetirementDemand{capacity_bytes:self.len,depth:1,..Default::default()},Stage::Copy=>RetirementDemand{copy_bytes:self.len.saturating_sub(self.wire.as_ref().unwrap().len()).min(body.saturating_sub(parent)),depth:1,..Default::default()},Stage::Ready|Stage::Closed=>return Ok(Default::default())};d.copy_bytes=d.copy_bytes.checked_add(parent).ok_or_else(||invalid("control frame quote overflows"))?;Ok(d)}
 /// 🪜️ Allocates or copies a bounded prefix under the original receiving effect.
 pub fn advance(&mut self,effect:&mut RetainedAllocationEffect<'_>)->Result<RetainedCloneStep,ValueError>{let grant=effect.grant();if self.closing{return self.close_step(effect)}if self.ready()||self.terminal_is_empty(){return Ok(RetainedCloneStep::Complete(Default::default()))}if self.stage==Stage::Allocate{return Err(invalid("control frame backing requires original construction admission"))}let d=self.next_demand(grant.maximum_copy_bytes)?;if !fits(d,grant){return Ok(RetainedCloneStep::Progress(Default::default()))}let parent=Self::parent();let mut p=match self.stage{Stage::Copy=>{let wire=self.wire.as_mut().unwrap();let count=d.copy_bytes-parent;if count==0{return Ok(RetainedCloneStep::Progress(Default::default()))}let start=wire.len();wire.extend_from_slice(&self.frame[start..start+count]);if wire.len()==self.len{self.stage=Stage::Ready}RetainedCloneProgress{copied_items:1,copied_bytes:count,..Default::default()}},_=>unreachable!()};p.copied_bytes+=parent;let p=semio_framework_value::retained_clone::admit_retained_clone_progress(grant,p,"original control frame receiving")?;Ok(if self.ready(){RetainedCloneStep::Complete(p)}else{RetainedCloneStep::Progress(p)})}
 /// 📏️ Quotes the exact output owner transfer.
 pub fn take_demand(&self)->RetirementDemand{RetirementDemand{copy_bytes:size_of::<Option<Vec<u8>>>()+size_of::<Vec<u8>>()+size_of::<Stage>(),depth:1,..Default::default()}}
 /// 📤️ Transfers a complete wire only under the caller's retained grant.
 pub fn take_wire(&mut self,grant:RetainedCloneGrant)->Result<Option<(Vec<u8>,RetainedCloneProgress)>,ValueError>{if !self.ready(){return Err(invalid("control frame is not ready"))}let d=self.take_demand();if !fits(d,grant){return Ok(None)}self.stage=Stage::Closed;Ok(Some((self.wire.take().unwrap(),RetainedCloneProgress{copied_items:1,copied_bytes:d.copy_bytes,..Default::default()})))}
 /// 🛑️ Starts cancellation while keeping the partial allocation in custody.
 pub fn begin_close(&mut self){self.closing=true}
 /// 📏️ Quotes one bounded cancellation action.
 pub fn close_demand(&self,body:usize)->Result<RetirementDemand,ValueError>{if self.terminal_is_empty(){return Ok(Default::default())}let parent=Self::parent();let mut d=if let Some(owner)=self.retiring.as_ref().filter(|owner|!owner.terminal_is_empty()){owner.next_demand(body.saturating_sub(parent))?}else{RetirementDemand{depth:1,..Default::default()}};d.copy_bytes=d.copy_bytes.checked_add(parent).ok_or_else(||invalid("control frame close quote overflows"))?;Ok(d)}
 /// ♻️ Retires partial or complete backing under the original allocation effect.
 pub fn close_step(&mut self,effect:&mut RetainedAllocationEffect<'_>)->Result<RetainedCloneStep,ValueError>{if !self.closing{return Err(invalid("control frame close was not requested"))}if self.terminal_is_empty(){return Ok(RetainedCloneStep::Complete(Default::default()))}let grant=effect.grant();let d=self.close_demand(grant.maximum_copy_bytes)?;if !fits(d,grant){return Ok(RetainedCloneStep::Progress(Default::default()))}let parent=Self::parent();let child=RetainedCloneGrant{maximum_copy_bytes:grant.maximum_copy_bytes-parent,..grant};let mut p=if let Some(owner)=self.retiring.as_mut(){if owner.terminal_is_empty(){self.retiring=None;self.stage=Stage::Closed;RetainedCloneProgress{copied_items:1,..Default::default()}}else{match owner.step(child.maximum_copy_bytes,&mut effect.nested(child)){RetainedWorkPoll::Complete(turn)=>turn.result.map_err(|e|e.into_value_error())?.progress(),RetainedWorkPoll::Pending{..}=>return Ok(RetainedCloneStep::Progress(Default::default()))}}}else{let wire=self.wire.take().ok_or_else(||invalid("control frame backing is absent"))?;self.retiring=Some(ControlledRetirement::retain(wire));RetainedCloneProgress{copied_items:1,..Default::default()}};p.copied_items=p.copied_items.max(1);p.copied_bytes+=parent;let p=semio_framework_value::retained_clone::admit_retained_clone_progress(grant,p,"original control frame cleanup")?;Ok(if self.terminal_is_empty(){RetainedCloneStep::Complete(p)}else{RetainedCloneStep::Progress(p)})}
}
impl<const N:usize> Drop for ControlFrameReceiver<N>{fn drop(&mut self){assert!(std::thread::panicking()||self.terminal_is_empty(),"control frame reached Drop before paid transfer or close")}}
#[cfg(test)]
#[path="🧪️tests/🦀️.rs"]
mod tests;
