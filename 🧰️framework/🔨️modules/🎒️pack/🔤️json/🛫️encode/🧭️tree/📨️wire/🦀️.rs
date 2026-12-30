//! 📨️ A canonical wire owns one original typed source through paid measurement, direct encoding and complete retirement.
use super::{ArtifactCanonicalJsonTree as Tree,ArtifactCanonicalJsonTreeCursor,retained_alias as alias,retained_alias_demand as alias_demand,settled,work_u64};
type Effect<'a,'b>=&'a mut semio_framework_value::RetainedAllocationEffect<'b>;
use semio_framework_value::{RetirementDemand,ValueError,ValueRefusalKind,RetainedCloneGrant,RetainedCloneProgress};
use semio_framework_value::retirement::{RetireOwned,controlled::ControlledRetirement};
use semio_framework_value::retained_clone::{RetainedCloneSource,RetainedCloneSourceAdmission,RetainedOwnedProjection};
use std::mem::ManuallyDrop;
fn header()->RetirementDemand{RetirementDemand{depth:1,..Default::default()}}
fn progress()->RetainedCloneProgress{RetainedCloneProgress{copied_items:1,..Default::default()}}
/// 💰️ Performs the one paid unit of a turn that delegates to no nested owner.
fn pay(effect:Effect<'_,'_>)->Result<(),ValueError>{if effect.performed(1)?{Ok(())}else{Err(refuses("original canonical wire exceeded its work authority"))}}
fn refuses(reason:&'static str)->ValueError{ValueError::literal(ValueRefusalKind::InvariantViolated,reason)}
fn permits(grant:RetainedCloneGrant,demand:RetirementDemand)->bool{grant.maximum_items>0&&grant.maximum_copy_bytes>=demand.copy_bytes&&grant.maximum_capacity_bytes>=demand.capacity_bytes&&grant.maximum_release_bytes>=demand.release_bytes&&grant.maximum_depth>=demand.depth}
pub struct ArtifactCanonicalJsonTreeWireStep{pub output:Option<Vec<u8>>,pub progress:RetainedCloneProgress}
pub struct ArtifactCanonicalJsonTreeWireCursor<T:Tree+RetireOwned>{original:ManuallyDrop<Option<T>>,original_close:ManuallyDrop<Option<ControlledRetirement<T>>>,admission:ManuallyDrop<Option<RetainedCloneSourceAdmission<T,T>>>,#[doc(hidden)] pub source:ManuallyDrop<Option<RetainedCloneSource<T>>>,projection:ManuallyDrop<Option<RetainedOwnedProjection<dyn Tree>>>,tree:ManuallyDrop<Option<ArtifactCanonicalJsonTreeCursor>>,#[doc(hidden)] pub wire:ManuallyDrop<Vec<u8>>,scratch:[u8;64],pretty:bool,maximum:Option<usize>,#[doc(hidden)] pub length:usize,written:usize,#[doc(hidden)] pub phase:u8,#[doc(hidden)] pub closing:bool,last_turn_work:u64}
impl<T:Tree+RetireOwned> ArtifactCanonicalJsonTreeWireCursor<T>{
 pub fn new(original:T)->Self{Self{original:ManuallyDrop::new(Some(original)),original_close:ManuallyDrop::new(None),admission:ManuallyDrop::new(None),source:ManuallyDrop::new(None),projection:ManuallyDrop::new(None),tree:ManuallyDrop::new(None),wire:ManuallyDrop::new(Vec::new()),scratch:[0;64],pretty:false,maximum:None,length:0,written:0,phase:0,closing:false,last_turn_work:0}}
 /// 🎀️ Collects two-space JSON only when its measured UTF-8 bytes fit the admitted limit.
 pub fn new_pretty_bounded(original:T,maximum:usize)->Self{let mut cursor=Self::new(original);cursor.pretty=true;cursor.maximum=Some(maximum);cursor}
 pub fn original(&self)->Option<&T>{self.original.as_ref().or_else(||self.admission.as_ref().and_then(RetainedCloneSourceAdmission::original_authority)).or_else(||self.source.as_ref().and_then(|source|source.try_borrow().ok().map(|loan|loan.get())))}
 pub fn last_turn_work(&self)->u64{self.last_turn_work}
 pub fn output_bytes_written(&self)->usize{self.written}
 pub fn measured_byte_length(&self)->usize{self.length}
 pub fn phase(&self)->&'static str{if self.closing{"closing"}else{match self.phase{0..=3=>"measure",4=>"allocate",5=>"initialize",6..=8=>"encode",9=>"sourceClose",10=>"handoff",_=>"complete"}}}
 pub fn begin_close(&mut self){self.closing=true;if let Some(tree)=self.tree.as_mut(){tree.begin_close()}}
 /// 📫️ Quotes handback of the actual typed root after both immutable traversal aliases have closed.
 pub fn original_return_demands(&self,body:usize)->Result<RetirementDemand,ValueError>{
  if self.closing||self.phase!=9||self.tree.is_some()||self.projection.is_some(){return Err(refuses("canonical wire original return requires its completed immutable traversals"))}
  self.source.as_ref().ok_or_else(||refuses("canonical wire original return has no source"))?.next_take_demand(body)
 }
 /// 🫴️ Returns the original typed owner without a clone while retaining the independently funded wire.
 pub fn return_original(&mut self,receiving:&mut Option<T>,effect:Effect<'_,'_>)->semio_framework_value::RetainedWorkOutcome{
  use semio_framework_value::{RetainedCloneStep,RetainedWorkOutcome};
  let grant=effect.grant();self.last_turn_work=0;
  let demand=match self.original_return_demands(grant.maximum_copy_bytes){Ok(demand)=>demand,Err(error)=>return RetainedWorkOutcome{result:Err(error),work:0}};
  if !permits(grant,demand){return RetainedWorkOutcome{result:Ok(RetainedCloneStep::Progress(Default::default())),work:0}}
  let Some(source)=self.source.as_mut()else{return RetainedWorkOutcome{result:Err(refuses("canonical wire original return has no source")),work:0}};
  let started=effect.performed_work();let mut slot=None;
  let reply=match semio_framework_value::retained_clone::OriginalEffectReply::borrow(&mut slot){Ok(reply)=>reply,Err(error)=>return RetainedWorkOutcome{result:Err(error),work:0}};let replied=match source.take_authority_into(receiving,grant.maximum_copy_bytes,effect,reply){Ok(reply)=>reply,Err(error)=>return RetainedWorkOutcome{result:Err(error),work:0}};drop(replied);
  let work=effect.performed_work().saturating_sub(started);self.last_turn_work=work_u64(work).unwrap_or(u64::MAX);
  let poll=match slot.take(){Some(result)=>semio_framework_value::RetainedWorkPoll::Complete(RetainedWorkOutcome{result,work}),None=>semio_framework_value::RetainedWorkPoll::Pending{work}};
  let step=match settled(poll){Ok((step,_))=>step,Err(error)=>return RetainedWorkOutcome{result:Err(error),work}};
  let step=match step{RetainedCloneStep::Complete(progress)if receiving.is_some()=>{assert!(self.source.as_ref().is_some_and(RetainedCloneSource::terminal_is_empty));self.source.take();self.phase=10;RetainedCloneStep::Complete(progress)},other=>RetainedCloneStep::Progress(other.progress())};
  RetainedWorkOutcome{result:Ok(step),work}
 }
 pub fn terminal_is_empty(&self)->bool{self.original.is_none()&&self.original_close.is_none()&&self.admission.is_none()&&self.source.is_none()&&self.projection.is_none()&&self.tree.is_none()&&self.wire.capacity()==0}
 /// ♻️ Quotes paid closure without changing the current encoding intent or original custody.
 pub fn retirement_demands(&self,body:usize)->Result<RetirementDemand,ValueError>{self.close_demands(body)}
 fn close_demands(&self,body:usize)->Result<RetirementDemand,ValueError>{
  if let Some(admission)=self.admission.as_ref(){return admission.next_return_demand()}
  if let Some(tree)=self.tree.as_ref(){return if tree.terminal_is_empty(){Ok(header())}else{tree.next_demand()}}
  if let Some(projection)=self.projection.as_ref(){return if projection.terminal_is_empty(){Ok(header())}else{projection.next_close_demand(body)}}
  if let Some(source)=self.source.as_ref(){return if source.terminal_is_empty(){Ok(header())}else{source.next_close_demand(body)}}
  if let Some(owner)=self.original_close.as_ref(){return if owner.terminal_is_empty(){Ok(header())}else{owner.selected_demand(body)}}
  if self.original.is_some(){return Ok(header())}
  Ok(RetirementDemand{release_bytes:self.wire.capacity(),depth:usize::from(self.wire.capacity()!=0),..Default::default()})
 }
 pub fn next_demand(&self,body:usize)->Result<RetirementDemand,ValueError>{
  if self.closing{return self.close_demands(body)}
  Ok(match self.phase{
   0=>match self.admission.as_ref(){
    Some(admission)if admission.phase()=="projectionStart"=>admission.owned_projection_demand()?,
    Some(admission)if admission.phase()=="ready"=>admission.take_output_demand(),
    Some(admission)=>admission.next_demand()?,
    None=>header(),
   },
   1|6=>self.root_alias_demand()?,
   2|7|10=>header(),
   3|8=>self.tree.as_ref().map_or(Ok(header()),|tree|if tree.terminal_is_empty(){Ok(header())}else{tree.next_demand()})?,
   4=>RetirementDemand{capacity_bytes:self.length,depth:1,..Default::default()},
   5 if self.wire.len()<self.length=>RetirementDemand{copy_bytes:(self.length-self.wire.len()).min(body).min(64),depth:1,..Default::default()},
   5=>header(),
   9=>self.source.as_ref().map_or(Ok(header()),|source|if source.terminal_is_empty(){Ok(header())}else{source.next_close_demand(body)})?,
   _=>Default::default(),
  })
 }
 fn root_alias_demand(&self)->Result<RetirementDemand,ValueError>{let source=self.source.as_ref().ok_or_else(||refuses("original canonical wire source is absent"))?;alias_demand(source.try_borrow()?.project(0,|root|root as&dyn Tree))}
 fn project(&mut self,effect:Effect<'_,'_>)->Result<RetainedCloneProgress,ValueError>{let source=self.source.as_ref().ok_or_else(||refuses("original canonical wire source is absent"))?;let root=source.try_borrow()?.project(0,|root|root as&dyn Tree);let Some((projection,receipt))=alias(root,effect)?else{return Ok(Default::default())};*self.projection=Some(projection);self.phase+=1;Ok(receipt)}
 fn admit_tree(&mut self,grant:RetainedCloneGrant)->Result<RetainedCloneProgress,ValueError>{let projection=self.projection.take().ok_or_else(||refuses("original canonical wire projection is absent"))?;match if self.pretty{ArtifactCanonicalJsonTreeCursor::admit_pretty(projection,grant)}else{ArtifactCanonicalJsonTreeCursor::admit(projection,grant)}{Ok((tree,receipt))=>{*self.tree=Some(tree);self.phase+=1;Ok(receipt)},Err((error,projection))=>{*self.projection=Some(projection);Err(error)}}}
 fn advance_one(&mut self,effect:Effect<'_,'_>)->Result<ArtifactCanonicalJsonTreeWireStep,ValueError>{
  let grant=effect.grant();let none=|progress|ArtifactCanonicalJsonTreeWireStep{output:None,progress};if self.terminal_is_empty()||grant.maximum_items==0||grant.maximum_depth==0||effect.remaining_work_units()?==0{return Ok(none(Default::default()))}let demand=self.next_demand(grant.maximum_copy_bytes)?;if !permits(grant,demand){return Ok(none(Default::default()))}if self.closing{return self.close_one(effect).map(none)}
  match self.phase{
   0=>{
    if self.admission.is_none(){pay(effect)?;let original=self.original.take().ok_or_else(||refuses("original canonical wire root is absent"))?;*self.admission=Some(RetainedCloneSource::<T>::admission_owned(original,()));return Ok(none(progress()))}
    let admission=self.admission.as_mut().ok_or_else(||refuses("original canonical wire admission is absent"))?;
    let turn=match admission.phase(){
     "ready"=>admission.take_output(&mut self.source,effect),
     "projectionStart"=>admission.project_owned(effect),
     _=>admission.advance(effect),
    };
    let step=turn.result?;
    if admission.terminal_is_empty(){self.admission.take();self.phase=1;}
    Ok(none(step.progress()))
   },
   1|6=>self.project(effect).map(none),
   2|7=>{pay(effect)?;self.admit_tree(grant).map(none)},
   3|8=>{
    let tree=self.tree.as_mut().ok_or_else(||refuses("original canonical wire tree is absent"))?;if tree.terminal_is_empty(){pay(effect)?;assert!(tree.is_complete());self.tree.take();if self.phase==8&&self.written!=self.length{return Err(refuses("original canonical wire source changed its measured length"))}self.phase+=1;return Ok(none(progress()))}
    let step=if self.phase==3{tree.advance(&mut self.scratch,effect)}else{let end=self.written.saturating_add(64).min(self.length);tree.advance(&mut self.wire[self.written..end],effect)}?;let receipt=step.ownership.progress();if self.phase==3{self.length=self.length.checked_add(step.written_bytes).ok_or_else(||refuses("original canonical wire measured length overflow").with_retained_progress(receipt))?;if self.maximum.is_some_and(|maximum|self.length>maximum){return Err(ValueError::literal(ValueRefusalKind::OwnershipLimit,"canonical wire exceeds its admitted byte limit").with_retained_progress(receipt))}}else{self.written=self.written.checked_add(step.written_bytes).filter(|length|*length<=self.length).ok_or_else(||refuses("original canonical wire source exceeded its measured output").with_retained_progress(receipt))?}Ok(none(receipt))
   },
   4=>{pay(effect)?;self.wire.try_reserve_exact(self.length).map_err(|_|ValueError::literal(ValueRefusalKind::AllocationFailed,"original canonical wire destination allocation refused"))?;self.phase=5;Ok(none(RetainedCloneProgress{retained_capacity_bytes:self.wire.capacity(),..progress()}))},
   5=>{let count=(self.length-self.wire.len()).min(grant.maximum_copy_bytes).min(64);if self.wire.len()==self.length{pay(effect)?;self.phase=6;return Ok(none(progress()))}if count==0{return Ok(none(Default::default()))}pay(effect)?;let length=self.wire.len()+count;self.wire.resize(length,0);Ok(none(RetainedCloneProgress{copied_bytes:count,..progress()}))},
   9=>{let source=self.source.as_mut().ok_or_else(||refuses("original canonical wire source close is absent"))?;if source.terminal_is_empty(){pay(effect)?;self.source.take();self.phase=10;return Ok(none(progress()))}Ok(none(settled(source.close_step(grant.maximum_copy_bytes,effect))?.0.progress()))},
   10=>{pay(effect)?;self.phase=11;Ok(ArtifactCanonicalJsonTreeWireStep{output:Some(std::mem::take(&mut*self.wire)),progress:progress()})},
   _=>Ok(none(Default::default())),
  }
 }
 pub fn advance(&mut self,effect:Effect<'_,'_>)->Result<ArtifactCanonicalJsonTreeWireStep,ValueError>{let started=effect.performed_work();let result=self.advance_one(effect);self.last_turn_work=work_u64(effect.performed_work()-started)?;if result.is_err(){self.begin_close()}result}
 fn close_one(&mut self,effect:Effect<'_,'_>)->Result<RetainedCloneProgress,ValueError>{
  let grant=effect.grant();
  if let Some(admission)=self.admission.as_mut(){let mut returned=None;let turn=admission.return_inputs(&mut returned,effect);if let Some((original,()))=returned{*self.original=Some(original);}if admission.terminal_is_empty(){self.admission.take();}return turn.result.map(|step|step.progress())}
  if let Some(tree)=self.tree.as_mut(){if tree.terminal_is_empty(){pay(effect)?;self.tree.take();return Ok(progress())}return tree.close_step(effect).map(|step|step.progress())}
  if let Some(projection)=self.projection.as_mut(){if projection.terminal_is_empty(){pay(effect)?;self.projection.take();return Ok(progress())}return Ok(settled(projection.close_step(grant.maximum_copy_bytes,effect))?.0.progress())}
  if let Some(source)=self.source.as_mut(){if source.terminal_is_empty(){pay(effect)?;self.source.take();return Ok(progress())}return Ok(settled(source.close_step(grant.maximum_copy_bytes,effect))?.0.progress())}
  if let Some(owner)=self.original_close.as_mut(){if owner.terminal_is_empty(){pay(effect)?;self.original_close.take();return Ok(progress())}return Ok(settled(owner.step(grant.maximum_copy_bytes,effect))?.0.progress())}
  if self.original.is_some(){pay(effect)?;let original=self.original.take().unwrap();*self.original_close=Some(ControlledRetirement::retain(original));return Ok(progress())}
  if self.wire.capacity()!=0{let bytes=self.wire.capacity();pay(effect)?;drop(std::mem::take(&mut*self.wire));return Ok(RetainedCloneProgress{released_bytes:bytes,..progress()})}Ok(Default::default())
 }
 pub fn close_step(&mut self,effect:Effect<'_,'_>)->Result<RetainedCloneProgress,ValueError>{
  self.begin_close();let started=effect.performed_work();
  let result=(||{let grant=effect.grant();if self.terminal_is_empty()||grant.maximum_items==0||grant.maximum_depth==0||effect.remaining_work_units()?==0{return Ok(Default::default())}let demand=self.close_demands(grant.maximum_copy_bytes)?;if !permits(grant,demand){return Ok(Default::default())}self.close_one(effect)})();
  self.last_turn_work=work_u64(effect.performed_work()-started)?;result
 }
}
impl<T:Tree+RetireOwned> Drop for ArtifactCanonicalJsonTreeWireCursor<T>{fn drop(&mut self){assert!(std::thread::panicking()||self.terminal_is_empty(),"original canonical wire dropped before complete paid source and partial output closure")}}

#[cfg(feature = "testkit")]
#[doc(hidden)]
pub mod testkit {
    use super::*;
    pub fn refuses(reason:&'static str) ->ValueError {
        super::refuses(reason)
    }
}
