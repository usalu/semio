//! 📮️ Reactor publication retains eight original page loans through funded receiving and cancellation.
use crate::life_instance_registry::{PLUGIN_RUNTIME_INSTANCE_SLOTS,PluginRuntime};
use semio_framework::kernel::{Effect,MessageEndpoint};
use semio_framework::Fault;
use semio_framework_actor::typed_operation_page::{ResultPageDelivery,ResultPageWireReceiver,TypedOperationResultPage,TypedOperationResultToken,TypedOperationResultLane};
use semio_plugin_reactor_app::app_runtime_helpers::plugin_internal_fault;
use semio_plugin_reactor_app::PluginApp;
use semio_framework_value::{RetainedCloneGrant,RetainedCloneProgress,RetainedCloneStep,RetainedWorkOutcome,RetirementDemand,ValueError,ValueRefusalKind};
use semio_framework_value::retirement::controlled::ControlledRetirement;
use semio_framework_job::{OriginalTurnFailure,StepContext,receive_original_retained_work};
use std::mem::{size_of,ManuallyDrop};

/// 🔁️ Units one turn may drive before it hands the host its turn back regardless of the clock.
/// A guest whose host clock is missing still terminates; 256 covers every staged work this
/// runtime admits (the heaviest measured is a 5.7 KB `registerBrushMesh` at ~84).
pub const TYPED_OPERATION_UNITS_PER_TURN: u32 = 256;
/// 📄️ Result pages ONE turn may hand the host, and therefore the widest acknowledgement batch the
/// shell posts back in one crossing.
///
/// 🐛️ A turn used to carry EXACTLY ONE page: [`advance_typed_operation_output`] took a single page
/// and [`TypedOperationGrant::spent`] ended the drive the instant it existed, so every
/// acknowledgeable publication unit of every live operation cost its own host round trip. Measured
/// on the React door of 🧊️generation3d (`📓️shard-message-crossings-2026-09-15.md` §2): **200 ack
/// crossings over 69 operations, every single one carrying exactly ONE ack** — 10.0 of a
/// `flowEvalTick` hop's 36.2 worker crossings, each a full structured-clone round trip to retire 53
/// bytes. A page's ACK is per-page by protocol; the CROSSING that carries it never had to be.
/// `Event::Message` is a list on the wire and the reactor's poll already acknowledges every entry of
/// it, so N presentable pages retire in ONE crossing — the same cardinality change
/// `📓️ui-turn-patch-batching-2026-09-15.md` made for `patch-ack`.
///
/// Each operation still retains exactly one unacknowledged page (`queue_page`), so this bound is
/// over DISTINCT live operations, never over one operation's own sequence.
pub const TYPED_OPERATION_PAGES_PER_TURN_MAXIMUM: usize = 8;

struct PageSlot{fence:Option<TypedOperationResultToken>,page:Option<TypedOperationResultPage>,delivery:Option<ResultPageDelivery>,receiver:Option<ResultPageWireReceiver>,publication:ManuallyDrop<Option<Effect>>,refused:Option<ControlledRetirement<(String,Vec<u8>)>>,closing:bool}
impl PageSlot{
 fn empty(&self)->bool{self.fence.is_none()&&self.page.is_none()&&self.delivery.is_none()&&self.receiver.is_none()&&self.publication.is_none()&&self.refused.is_none()}
 fn transfer_bytes()->usize{size_of::<Option<ResultPageDelivery>>()+size_of::<Option<ResultPageWireReceiver>>()}
 fn advance(&mut self,effect:&mut semio_framework_value::RetainedAllocationEffect<'_>)->Result<RetainedCloneProgress,ValueError>{
  let grant=effect.grant();
  if let Some(receiver)=self.receiver.as_mut(){return receiver.advance(effect).map(RetainedCloneStep::progress)}
  if let Some(delivery)=self.delivery.as_mut(){if !delivery.ready(){return delivery.advance(effect).map(RetainedCloneStep::progress)}}
  let parent=Self::transfer_bytes();if grant.maximum_items==0||grant.maximum_copy_bytes<parent||grant.maximum_depth==0{return Ok(Default::default())}
  let child=RetainedCloneGrant{maximum_copy_bytes:grant.maximum_copy_bytes-parent,..grant};
  let progress=if self.delivery.is_some(){match ResultPageWireReceiver::capture(&mut self.delivery,child)?{Some((receiver,p))=>{self.receiver=Some(receiver);p},None=>return Ok(Default::default())}}else if self.page.is_some(){match ResultPageDelivery::capture(&mut self.page,child)?{Some((delivery,p))=>{self.delivery=Some(delivery);p},None=>return Ok(Default::default())}}else{return Ok(Default::default())};
  let progress=RetainedCloneProgress{copied_items:progress.copied_items.max(1),copied_bytes:progress.copied_bytes+parent,..progress};semio_framework_value::retained_clone::admit_retained_clone_progress(grant,progress,"original Reactor page handoff")
 }
 fn ready(&self)->bool{self.receiver.as_ref().is_some_and(ResultPageWireReceiver::ready)}
 fn take_demand(&self)->Result<RetirementDemand,ValueError>{let mut d=self.receiver.as_ref().ok_or_else(||ValueError::literal(ValueRefusalKind::InvariantViolated,"original Reactor receiving cursor is absent"))?.take_demand()?;d.copy_bytes+=size_of::<Option<ResultPageWireReceiver>>();Ok(d)}
 fn take(&mut self,grant:RetainedCloneGrant)->Result<Option<(Vec<u8>,RetainedCloneProgress)>,ValueError>{let d=self.take_demand()?;if !fits(d,grant){return Ok(None)}let parent=size_of::<Option<ResultPageWireReceiver>>();let child=RetainedCloneGrant{maximum_copy_bytes:grant.maximum_copy_bytes-parent,..grant};let Some((wire,mut p))=self.receiver.as_mut().unwrap().take_wire(child)?else{return Ok(None)};self.receiver=None;p.copied_bytes+=parent;Ok(Some((wire,p)))}

 fn close_demand(&self,body:usize)->Result<RetirementDemand,ValueError>{
  fn fixed(copy_bytes:usize)->RetirementDemand{RetirementDemand{copy_bytes,depth:1,..Default::default()}}
  if self.empty(){return Ok(Default::default())}
  if !self.closing{return Ok(fixed(3*size_of::<bool>()+size_of::<Option<TypedOperationResultToken>>()))}
  if self.publication.is_some(){return Ok(fixed(size_of::<Option<Effect>>()+size_of::<Option<ControlledRetirement<(String,Vec<u8>)>>>()+size_of::<(String,Vec<u8>)>()))}
  if let Some(owner)=self.refused.as_ref(){
   return if owner.terminal_is_empty(){Ok(fixed(size_of::<Option<ControlledRetirement<(String,Vec<u8>)>>>()))}else{owner.next_demand(body)}
  }
  if let Some(owner)=self.receiver.as_ref(){
   return if owner.terminal_is_empty(){Ok(fixed(size_of::<Option<ResultPageWireReceiver>>()))}else{owner.next_close_demand(body)}
  }
  if let Some(owner)=self.delivery.as_ref(){
   return if owner.terminal_is_empty(){Ok(fixed(size_of::<Option<ResultPageDelivery>>()))}else{owner.next_close_demand(body)}
  }
  let owner=self.page.as_ref().expect("active page slot owns a Source");
  if owner.terminal_is_empty(){Ok(fixed(size_of::<Option<TypedOperationResultPage>>()))}else{owner.next_close_demand(body)}
 }
 fn close_step(&mut self,effect:&mut semio_framework_value::RetainedAllocationEffect<'_>)->Result<RetainedCloneStep,ValueError>{
  if self.empty(){return Ok(RetainedCloneStep::Complete(Default::default()))}
  let grant=effect.grant();
  let d=self.close_demand(grant.maximum_copy_bytes)?;
  if !fits(d,grant)||effect.remaining_work_units()?==0{return Ok(RetainedCloneStep::Progress(Default::default()))}
  if self.closing{
   if let Some(owner)=self.refused.as_mut().filter(|owner|!owner.terminal_is_empty()){
    return semio_framework_actor::typed_operation_page::poll_step(owner.step(grant.maximum_copy_bytes,effect))
   }
   if let Some(owner)=self.receiver.as_mut().filter(|owner|!owner.terminal_is_empty()){return owner.close_step(effect)}
   if let Some(owner)=self.delivery.as_mut().filter(|owner|!owner.terminal_is_empty()){return owner.close_step(effect)}
   if let Some(owner)=self.page.as_mut().filter(|owner|!owner.terminal_is_empty()){return owner.close_step(effect)}
  }
  if !effect.performed(1)?{return Err(ValueError::literal(ValueRefusalKind::WorkLimit,"original Reactor page cancellation exceeded its work authority"))}
  if !self.closing{
   if let Some(owner)=self.receiver.as_mut(){owner.begin_close()}
   if let Some(owner)=self.delivery.as_mut(){owner.begin_close()}
   self.fence=None;
   self.closing=true;
  }else if let Some(publication)=self.publication.take(){
   let Effect::SendMessage{target:MessageEndpoint::Shell{instance},payload, .. }=publication else{unreachable!("original receiving publishes only a typed Shell destination")};
   self.refused=Some(ControlledRetirement::retain((instance.0,payload)));
  }else if self.refused.is_some(){
   self.refused=None;
  }else if self.receiver.is_some(){
   self.receiver=None;
  }else if self.delivery.is_some(){
   self.delivery=None;
  }else{
   self.page=None;
  }
  let progress=RetainedCloneProgress{copied_items:1,copied_bytes:d.copy_bytes,..Default::default()};
  if self.empty(){self.closing=false}
  Ok(RetainedCloneStep::Progress(progress))
 }
}
impl Drop for PageSlot{fn drop(&mut self){assert!(std::thread::panicking()||self.empty(),"original Reactor publication reached Drop before receiving and refused output closed");if self.empty(){unsafe{ManuallyDrop::drop(&mut self.publication);}}}}
fn fits(d:RetirementDemand,g:RetainedCloneGrant)->bool{g.maximum_items>0&&g.maximum_copy_bytes>=d.copy_bytes&&g.maximum_capacity_bytes>=d.capacity_bytes&&g.maximum_release_bytes>=d.release_bytes&&g.maximum_depth>=d.depth}
/// 🌫️ A reduced loan is transient only if the page's full-policy quote is affordable.
pub fn close_loan_is_starved(current:RetirementDemand,grant:RetainedCloneGrant,full:RetirementDemand,policy:RetainedCloneGrant)->bool{!fits(current,grant)&&fits(full,policy)}
pub struct NativeResultPages{slots:[PageSlot;TYPED_OPERATION_PAGES_PER_TURN_MAXIMUM]}
impl NativeResultPages{
 pub fn new()->Self{Self{slots:[const{PageSlot{fence:None,page:None,delivery:None,receiver:None,publication:ManuallyDrop::new(None),refused:None,closing:false}};TYPED_OPERATION_PAGES_PER_TURN_MAXIMUM]}}
 pub fn terminal_is_empty(&self)->bool{self.slots.iter().all(PageSlot::empty)}
 /// 🪫️ Distinguishes a reduced turn loan from a page that exceeds its full close policy.
 pub fn close_loan_starved(&self,grant:RetainedCloneGrant,policy:RetainedCloneGrant)->Result<bool,ValueError>{
  let Some(slot)=self.slots.iter().find(|slot|!slot.empty())else{return Ok(false)};
  let current=slot.close_demand(grant.maximum_copy_bytes)?;
  if fits(current,grant){return Ok(false)}
  Ok(close_loan_is_starved(current,grant,slot.close_demand(policy.maximum_copy_bytes)?,policy))
 }
 pub fn capture<PA:PluginApp>(&mut self,app:&mut PA,instance:u32,cx:&mut semio_framework_job::StepContext<'_>)->Result<usize,Fault>{
  let mut admitted=0;
  for slot in self.slots.iter_mut().filter(|slot|slot.empty()){
   for _ in 0..2{
    let parent=size_of::<Option<TypedOperationResultPage>>()+size_of::<Option<TypedOperationResultToken>>();let grant=cx.retained_grant();let mut demand=app.typed_operation_result_page_demands(instance)?;if demand==RetirementDemand::default(){return Ok(admitted)}demand.copy_bytes=demand.copy_bytes.checked_add(parent).ok_or_else(||plugin_internal_fault("original page handoff quote overflows"))?;if !fits(demand,grant){return Ok(admitted)}let child=RetainedCloneGrant{maximum_copy_bytes:grant.maximum_copy_bytes-parent,..grant};
    let Some((taken,performed))=cx.with_original_source_effect(child,|_,effect|app.take_typed_operation_result_page(instance,effect)).map_err(|e|plugin_internal_fault(e.into_message()))?else{return Ok(admitted)};cx.consume_work(performed);let(page,mut progress)=taken?;
    if let Some(page)=page{if matches!(page.lane,TypedOperationResultLane::Terminal|TypedOperationResultLane::Fault|TypedOperationResultLane::Download){slot.fence=Some(page.token);}slot.page=Some(page);progress.copied_bytes+=parent;progress.copied_items=progress.copied_items.max(1);admitted+=1;cx.consume_retained(progress).map_err(|e|plugin_internal_fault(e.into_message()))?;break}
    cx.consume_retained(progress).map_err(|e|plugin_internal_fault(e.into_message()))?;if progress==RetainedCloneProgress::default(){return Ok(admitted)}
   }
  }
  Ok(admitted)
 }

 /// ♻️ Returns one held page under the closing instance's retained caller before producer teardown.
 pub fn close_original(&mut self,cx:&mut StepContext<'_>)->Result<RetainedCloneStep,OriginalTurnFailure>{
  let Some(slot)=self.slots.iter_mut().find(|slot|!slot.empty())else{return Ok(RetainedCloneStep::Complete(Default::default()))};
  cx.with_original_retirement(|cx|{
   let grant=cx.retained_grant();
   let demand=slot.close_demand(grant.maximum_copy_bytes)?;
   if cx.retirement_should_yield()||!fits(demand,grant){return Ok(RetainedCloneStep::Progress(Default::default()))}
   let Some((result,work))=cx.with_original_source_effect(grant,|_,effect|slot.close_step(effect))?else{return Ok(RetainedCloneStep::Progress(Default::default()))};
   let step=receive_original_retained_work(cx,RetainedWorkOutcome{result,work})?;
   Ok(RetainedCloneStep::Progress(step.progress()))
  })
 }
}

/// 🎛️ Each destination action consumes the same caller receipt before any renderer effect becomes visible.
pub fn plugin_drive_result_pages<PA:PluginApp>(runtime:&PluginRuntime<PA>,effects:&mut Vec<Effect>,maximum_effects:usize,cx:&mut semio_framework_job::StepContext<'_>)->Result<bool,Fault>{
 let instances=runtime.instances.try_borrow().map_err(|_|plugin_internal_fault("runtime instance authority is busy"))?;let mut cursor=runtime.typed_continuation_cursor.get();let mut first=None;let mut pending=false;
 while let Some((index,id,cell))=instances.next_entry_from(cursor){
  if first==Some(index){break}first.get_or_insert(index);cursor=(index+1)%PLUGIN_RUNTIME_INSTANCE_SLOTS;
  if runtime.guest_lifetimes.try_borrow().map_err(|_|plugin_internal_fault("lifecycle authority is busy"))?.get(id).is_some_and(|slot|!slot.cell.is_live()){continue}
  let mut pages=match cell.result_pages.try_lock(){Ok(pages)=>pages,Err(std::sync::TryLockError::WouldBlock)=>{pending=true;continue},Err(std::sync::TryLockError::Poisoned(_))=>return Err(plugin_internal_fault("original receiving authority is poisoned"))};
  for slot in &mut pages.slots{
   for _ in 0..TYPED_OPERATION_UNITS_PER_TURN{
    if slot.empty(){break}if slot.publication.is_some()||slot.refused.is_some()||cx.should_yield(){pending=true;break}
    if let Some(token)=slot.fence {
     let mut active=match cell.instance.try_lock(){Ok(active)=>active,Err(std::sync::TryLockError::WouldBlock)=>{pending=true;break},Err(std::sync::TryLockError::Poisoned(_))=>return Err(plugin_internal_fault("picker fence authority is poisoned"))};
     let parent=size_of::<Option<TypedOperationResultToken>>();let grant=cx.retained_grant();
     if grant.maximum_items==0||grant.maximum_copy_bytes<parent||grant.maximum_depth==0 {pending=true;break}
     let child=RetainedCloneGrant{maximum_copy_bytes:grant.maximum_copy_bytes-parent,..grant};
     let Some((result,work))=cx.with_original_source_effect(child,|_,effect|{
      if !effect.performed(1)? {return Ok((false,RetainedCloneProgress::default()))}
      active.app.admit_picker_outbound_fence(token,effect)
     }).map_err(|error|plugin_internal_fault(error.into_message()))? else {pending=true;break};
     cx.consume_work(work);let(done,mut progress)=match result{Ok(value)=>value,Err(error)=>{cx.consume_retained(error.retained_progress()).map_err(|failure|plugin_internal_fault(failure.into_message()))?;return Err(plugin_internal_fault(error.into_message()))}};
     if done{slot.fence=None;pending=true;progress.copied_items=progress.copied_items.max(1);progress.copied_bytes+=parent;}
     cx.consume_retained(progress).map_err(|error|plugin_internal_fault(error.into_message()))?;
     if !done&&progress==RetainedCloneProgress::default(){pending=true;break}
     continue
    }
    let result=if slot.ready(){publish(slot,id,effects,maximum_effects,cx)}else{let grant=cx.retained_grant();match cx.with_original_source_effect(grant,|_,effect|slot.advance(effect)){Ok(Some((advanced,performed)))=>{cx.consume_work(performed);advanced.map(|p|(false,p))},Ok(None)=>Ok((false,Default::default())),Err(error)=>Err(error)}};
    match result{Ok((published,p))=>{cx.consume_retained(p).map_err(|e|plugin_internal_fault(e.into_message()))?;if published{effects.push(slot.publication.take().expect("accepted original publication remains in its receiving owner"))}if p==RetainedCloneProgress::default(){pending=true;break}},Err(error)=>{cx.consume_retained(error.retained_progress()).map_err(|e|plugin_internal_fault(e.into_message()))?;return Err(plugin_internal_fault(error.into_message()))}}
   }
  }
  pending|=!pages.terminal_is_empty();
 }
 Ok(pending)
}
fn publish(slot:&mut PageSlot,instance:u32,effects:&mut Vec<Effect>,maximum:usize,cx:&semio_framework_job::StepContext<'_>)->Result<(bool,RetainedCloneProgress),ValueError>{
 if effects.len()>=maximum{return Ok((false,Default::default()))}let grant=cx.retained_grant();let mut digits=[0u8;10];let mut n=instance;let mut start=digits.len();loop{start-=1;digits[start]=b'0'+(n%10)as u8;n/=10;if n==0{break}}
 let name=&digits[start..];let capacity=if effects.len()==effects.capacity(){effects.len().checked_add(1).and_then(|len|len.checked_mul(size_of::<Effect>())).ok_or_else(||ValueError::literal(ValueRefusalKind::InvariantViolated,"renderer effect capacity quote overflows"))?}else{0};let relocation=if capacity>0{effects.len()*size_of::<Effect>()}else{0};let parent=relocation+name.len()+size_of::<Effect>()+size_of::<Option<Effect>>()*2;let mut d=slot.take_demand()?;d.copy_bytes=d.copy_bytes.checked_add(parent).ok_or_else(||ValueError::literal(ValueRefusalKind::InvariantViolated,"renderer effect copy quote overflows"))?;d.capacity_bytes=d.capacity_bytes.checked_add(capacity+name.len()).ok_or_else(||ValueError::literal(ValueRefusalKind::InvariantViolated,"renderer effect capacity quote overflows"))?;if !fits(d,grant){return Ok((false,Default::default()))}
 let old_capacity=if capacity>0{effects.capacity()*size_of::<Effect>()}else{0};if grant.maximum_release_bytes<old_capacity{return Ok((false,Default::default()))}let mut retained=0;let mut released=0;if capacity>0{effects.try_reserve_exact(1).map_err(|_|ValueError::literal(ValueRefusalKind::AllocationFailed,"renderer effect destination allocation failed"))?;retained+=effects.capacity()*size_of::<Effect>();released+=old_capacity;}
 let mut target=String::new();if target.try_reserve_exact(name.len()).is_err(){return Err(ValueError::literal(ValueRefusalKind::AllocationFailed,"renderer target allocation failed").with_retained_progress(RetainedCloneProgress{copied_items:1,copied_bytes:relocation,retained_capacity_bytes:retained,released_bytes:released}))}target.push_str(std::str::from_utf8(name).unwrap());retained+=target.capacity();
 let child=RetainedCloneGrant{maximum_copy_bytes:grant.maximum_copy_bytes-parent,maximum_capacity_bytes:grant.maximum_capacity_bytes-retained,maximum_release_bytes:grant.maximum_release_bytes-released,..grant};let Some((payload,mut p))=slot.take(child)?else{unreachable!("original receiving transfer was preflighted")};p.copied_items=p.copied_items.max(1);p.copied_bytes+=parent;p.retained_capacity_bytes+=retained;p.released_bytes+=released;*slot.publication=Some(Effect::SendMessage{target:MessageEndpoint::Shell{instance:semio_framework::kernel::PluginInstanceId(target)},payload, origin: None });Ok((true,p))
}
#[cfg(test)]
#[path="🧪️tests/🦀️.rs"]
mod tests;
