//! 🧷️ Original view bytes and typed metadata remain in one caller-bound receiving continuation.
use semio_framework_value_native_receiving_original::NativeReceivingOriginal;
use super::*;
use semio_framework_value::{RetirementDemand,SharedUtf8,retained_clone::{RetainedCloneSource,RetainedCloneSourceAdmission,RetainedCloneClose,retained_clone_grant_admits}};
use semio_framework_value_native_owned::{NativeReceive,native_decoding::{NativeDecodeControl,NativeConstructionStepFailure}};
use semio_framework_job::{OriginalConstructionAdmission,OriginalSourceBinding,OriginalConstructionDemand,OriginalNativeReceivingOutcome,OriginalTurnPrimary,receive_original_receiving_work};
use semio_framework_value::{RetainedCloneStep,RetainedWorkOutcome,RetainedWorkPoll,retained_clone::NativeAllocationIdentity};
use semio_framework_value::native_decoding::NativeSharedAdmission;
use semio_plugin_decl_emission::ViewLease;
use semio_plugin_job_receiving::original_steps::{begun,fixed,funded,receipt,receiver_close,receiving,receiving_primary,retired,retired_poll,retired_receiving_poll};
use crate::{adopted,built,built_with,unbuilt};

pub(super) struct OriginalManifestMetadata{
 binding:OriginalSourceBinding,decoder:(NativeAllocationIdentity,u64),body:usize,units:Option<u64>,bytes:ManuallyDrop<Option<Vec<u8>>>,limits:store::os_pack::PackLimits,maximum:usize,parser:ManuallyDrop<Option<RetainedIntrinsicBody<'static>>>,failure:ManuallyDrop<Option<OriginalCommandPackFailure>>,place:ManuallyDrop<Option<semio_framework_job::OriginalDomainReservation<OriginalCommandPackFailure>>>,admission:ManuallyDrop<Option<RetainedCloneSourceAdmission<DslValue,DslValue,()>>>,parsed:ManuallyDrop<Option<DslValue>>,source:ManuallyDrop<Option<RetainedCloneSource<DslValue>>>,receiver:ManuallyDrop<Option<NativeReceivingOriginal<DslValue,ViewModel>>>,owned_view:ManuallyDrop<Option<ViewModel>>,allocation:NativeSharedAdmission<ViewModel>,view:ManuallyDrop<Option<ViewLease>>,actor:ManuallyDrop<Option<String>>,pub meta:ManuallyDrop<Option<ActionMeta>>,retirement:RetainedCloneClose,construction:OriginalConstructionAdmission,actor_source:Option<(usize,usize)>,offset:usize,phase:u8,closing:bool,pub(super) view_key:Option<[u8;32]>,view_armed:bool,charged:usize,
}
fn bad(message:&'static str)->ValueError{ValueError::literal(ValueRefusalKind::InvariantViolated,message)}
fn fold(primary:semio_framework_job::OriginalReceivingPrimary)->ValueError{primary.primary.or(primary.quote_refusal).or(primary.allocation_refusal).unwrap_or_else(||ValueError::literal(ValueRefusalKind::InvariantViolated,"original native construction refused"))}
fn header<T>()->RetirementDemand{RetirementDemand{copy_bytes:2*size_of::<T>(),depth:1,..Default::default()}}
pub(super) fn unit(d:RetirementDemand)->semio_framework_value::RetainedCloneStep{semio_framework_value::RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:1,copied_bytes:d.copy_bytes,retained_capacity_bytes:d.capacity_bytes,released_bytes:d.release_bytes})}
fn construction(d:RetirementDemand)->OriginalConstructionDemand{OriginalConstructionDemand{items:1,copy_bytes:d.copy_bytes,capacity_bytes:d.capacity_bytes,release_bytes:d.release_bytes,depth:d.depth}}
/// 🚧️ Refuses only what no turn can ever serve, naming the axis; a need a whole turn covers is waited for.
fn whole_turn(cx:&StepContext<'_>,d:RetirementDemand,items:usize,work:u64)->Result<(),ValueError>{
 let(grant,fuel)=cx.original_turn_ceiling();
 let axes=[("items",items as u64,grant.maximum_items as u64),("copy bytes",d.copy_bytes as u64,grant.maximum_copy_bytes as u64),("capacity bytes",d.capacity_bytes as u64,grant.maximum_capacity_bytes as u64),("release bytes",d.release_bytes as u64,grant.maximum_release_bytes as u64),("depth levels",d.depth as u64,grant.maximum_depth as u64),("work units",work,fuel)];
 match axes.into_iter().find(|(_,need,offered)|need>offered){Some((axis,need,offered))=>Err(ValueError::new(ValueRefusalKind::WorkLimit,format!("original metadata receiving needs {need} {axis} at once, but a whole turn offers only {offered}"))),None=>Ok(())}
}
pub(super) fn receive(cx:&mut StepContext<'_>,d:RetirementDemand,run:impl FnOnce(&mut NativeDecodeControl<'_>,RetainedCloneGrant)->Result<semio_framework_value::RetainedCloneStep,ValueError>)->Result<bool,OriginalTurnFailure>{
 whole_turn(cx,d,1,1)?;if cx.should_yield()||!retained_clone_grant_admits(cx.retained_grant(),d){return Ok(false)}
 let mut scope:Option<OriginalNativeReceivingOutcome>=None;let mut stepped=None;
 let quote=semio_framework_value::invocation_extent(semio_framework_job::original_receiving_scope_quote(d),1)?;
 if !cx.with_native_receiving_exact(&mut scope,quote,|control,_|{stepped=Some(control.receive_construction_step(d,|control,g|RetainedWorkOutcome{result:run(control,g),work:1}));Ok(())})?{return Ok(false)}
 let scope=scope.ok_or_else(||bad("original metadata receiving scope vanished"))?;if scope.source_refusal.is_some()||scope.call.is_err(){return Err(OriginalTurnPrimary::NativeSource(scope).into())}
 let turn=stepped.ok_or_else(||bad("original metadata receiving step vanished"))?;
 match turn.result{Ok(step)=>{receive_original_receiving_work(cx,RetainedWorkOutcome{work:turn.work,result:Ok::<_,ValueError>(step)})?;Ok(true)},Err(failure)=>{cx.consume_work(turn.work);Err(failure.into())}}
}
impl OriginalManifestMetadata{
 pub fn admit(view:Option<&mut Vec<u8>>,limits:store::os_pack::PackLimits,cx:&mut StepContext<'_>,admission:&mut OriginalConstructionAdmission,slot:&mut Option<Box<Self>>)->Result<bool,OriginalTurnFailure>{
  let before=cx.decoder_owned_bytes();let result=Self::admit_owned(view,limits,cx,admission,slot);if let Some(owner)=slot.as_mut(){owner.charged=owner.charged.saturating_add(cx.decoder_owned_bytes().saturating_sub(before));}result
 }
 fn admit_owned(view:Option<&mut Vec<u8>>,mut limits:store::os_pack::PackLimits,cx:&mut StepContext<'_>,admission:&mut OriginalConstructionAdmission,slot:&mut Option<Box<Self>>)->Result<bool,OriginalTurnFailure>{
  if slot.is_some()&&admission.terminal_is_empty(){return Err(refusal("original metadata destination is occupied"))}let d=RetirementDemand{capacity_bytes:size_of::<Self>(),..header::<Self>()};let binding=OriginalSourceBinding::borrow(cx);let maximum=usize::try_from(limits.max_total_alloc).map_err(|_|refusal("original metadata allocation limit exceeds target"))?;
  let body=cx.retained_grant().maximum_copy_bytes;let settled=built_with(cx,admission,slot,construction(d),|control|{let decoder=(control.ledger_identity(),control.retirement_recipient_identity().ok_or_else(||ValueError::literal(ValueRefusalKind::InvariantViolated,"original metadata requires its actual decoder recipient"))?);let bytes=view.filter(|bytes|!bytes.is_empty()).map(|bytes|{limits.max_file_len=bytes.len()as u64;std::mem::take(bytes)});let phase=if bytes.is_some(){11}else{8};Ok((Box::new(Self{binding,decoder,body,units:None,bytes:ManuallyDrop::new(bytes),limits,maximum,parser:ManuallyDrop::new(None),failure:ManuallyDrop::new(None),place:ManuallyDrop::new(None),admission:ManuallyDrop::new(None),parsed:ManuallyDrop::new(None),source:ManuallyDrop::new(None),receiver:ManuallyDrop::new(None),owned_view:ManuallyDrop::new(None),allocation:Default::default(),view:ManuallyDrop::new(None),actor:ManuallyDrop::new(None),meta:ManuallyDrop::new(None),retirement:Default::default(),construction:Default::default(),actor_source:None,offset:0,phase,closing:false,view_key:None,view_armed:false,charged:0}),unit(d).progress()))})?;Ok(adopted(settled,admission,slot,|owner|&mut owner.construction))
 }
 fn admit_failure(&mut self,cx:&mut StepContext<'_>)->Result<Option<OriginalTurnFailure>,OriginalTurnFailure>{if !self.place.as_ref().is_some_and(|place|place.ready()){if self.place.is_none(){*self.place=Some(Default::default());}self.place.as_mut().ok_or_else(||refusal("original metadata failure place"))?.prepare(cx)?;return Ok(None)}let place=self.place.as_mut().ok_or_else(||refusal("original metadata failure place"))?;if !place.pending(){let original=&mut *self.failure;place.with_body(cx,|_,slot|{*slot=original.take();Ok(())})?;}let admitted=semio_framework_job::admit_original_domain_failure(place,cx)?;if self.place.as_ref().is_some_and(|place|place.terminal_is_empty()){*self.place=None;}Ok(admitted)}
 fn validate(&self,cx:&StepContext<'_>)->Result<(),OriginalTurnFailure>{if !self.binding.matches(cx)||cx.native_receiving_identity()!=Some(self.decoder){return Err(refusal("original metadata requires its exact caller and decoder"))}Ok(())}
 pub fn ready(&self)->bool{!self.closing&&self.phase==13}
 /// 🧠️ Once per metadata owner, while its view bytes are still unparsed: keys them by their digest (action and command invocations; an action's window binding rewrites the same three fields every time and a command's view is never rewritten) and parks the owner at the cache probe.
 pub(super) fn arm_view_cache(&mut self,cacheable:bool){
  if self.view_armed{return}self.view_armed=true;
  if !cacheable||self.phase!=11{return}
  let Some(bytes)=self.bytes.as_ref()else{return};self.view_key=Some(semio_framework_hash::Sha256::digest(bytes));self.phase=14;
 }
 pub(super) fn view_cache_probe_pending(&self)->bool{self.phase==14&&!self.closing}
 /// 🧠️ Looks the decoded view of the previous identical command up: a hit adopts it and skips the parse, the owned view and its admission; a miss parses as before.
 pub(super) fn probe_view_cache(&mut self,take:impl FnOnce(&[u8;32])->Option<std::sync::Arc<ViewModel>>){
  let Some(key)=self.view_key else{self.phase=11;return};
  match take(&key){Some(view)=>{*self.view=Some(ViewLease::new(view));self.phase=8},None=>self.phase=11}
 }
 /// 🧠️ Shares the command's view (bound and refreshed, never mutated afterwards) and its digest with the instance cache once, before the dispatch moves the metadata into whatever owns the command: a typed operation keeps its metadata, and so its view, until its own retirement, so only the dispatch point sees it for every command kind.
 pub(super) fn share_view_with_cache(&mut self)->Option<([u8;32],std::sync::Arc<ViewModel>)>{
  let key=self.view_key.take()?;let view=self.meta.as_ref()?.view_state.clone()?;Some((key,view))
 }
 pub fn advance(&mut self,actor:&str,instance_id:u32,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
  let mut charged=self.charged;let result=cx.charge_decoder(&mut charged,|cx|self.advance_owned(actor,instance_id,cx));self.charged=charged;result
 }
 fn advance_owned(&mut self,actor:&str,instance_id:u32,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
  self.validate(cx)?;if self.closing{return Err(refusal("original metadata is closing"))}if cx.is_cancelled(){return Err(ValueError::literal(ValueRefusalKind::Canceled,"original metadata receiving cancelled").into())}if self.failure.is_some()||self.place.is_some(){return match self.admit_failure(cx)?{Some(error)=>Err(error),None=>Ok(false)}}if self.ready(){return Ok(true)}let body=self.body;
  match self.phase{
   11=>{let d=fixed::<Option<RetainedIntrinsicBody<'static>>>();let limits=self.limits.clone();let maximum=self.maximum;funded(cx,d,|effect|{let Some(bytes)=self.bytes.take()else{return RetainedWorkPoll::Complete(RetainedWorkOutcome{result:Err(bad("original metadata lost its source bytes")),work:0})};match RetainedIntrinsicBody::new(RetainedIntrinsicInput::OwnedBytes(bytes),limits,maximum,effect){Ok(parser)=>*self.parser=Some(parser),Err((original,RetainedIntrinsicInput::OwnedBytes(bytes)))=>{*self.bytes=Some(bytes);*self.failure=Some(OriginalCommandPackFailure{original})},Err(_)=>unreachable!()}RetainedWorkPoll::Complete(RetainedWorkOutcome{result:Ok(RetainedCloneStep::Progress(receipt(d))),work:1})})?;if self.parser.is_some(){self.phase=0}},
   0=>{let parser=self.parser.as_mut().unwrap();let d=match parser.original_step_demands(){Ok(d)=>d,Err(original)=>{*self.failure=Some(OriginalCommandPackFailure{original});return Ok(false)}};let cancelled=cx.is_cancelled();let mut call=None;funded(cx,d,|effect|{let turn=parser.advance_original_step(effect,cancelled);let work=effect.performed_work();call=Some(turn.result);RetainedWorkPoll::Complete(RetainedWorkOutcome{result:Ok::<_,ValueError>(RetainedCloneStep::Progress(turn.progress)),work})})?;match call{Some(Err(original))=>*self.failure=Some(OriginalCommandPackFailure{original}),Some(Ok(step))if step.complete=>self.phase=1,_=>{}}},
   1=>{if paid(cx,size_of::<DslValue>())?{*self.parsed=self.parser.as_mut().unwrap().take_output();self.phase=2}},
   2=>{if paid(cx,size_of::<Option<RetainedCloneSourceAdmission<DslValue,DslValue,()>>>())?{*self.admission=Some(RetainedCloneSource::admission_owned(self.parsed.take().ok_or_else(||refusal("original metadata lost its parsed value"))?,()));self.phase=3}},
   3=>{
    let admission=self.admission.as_mut().ok_or_else(||refusal("original metadata lost its source admission"))?;
    let phase=admission.phase();
    let demand=match phase{"ready"=>admission.take_output_demand(),"projectionStart"=>admission.owned_projection_demand()?,_=>admission.next_demand()?};
    funded(cx,demand,|effect|RetainedWorkPoll::Complete(match phase{
     "ready"=>admission.take_output(&mut self.source,effect),
     "projectionStart"=>admission.project_owned(effect),
     _=>admission.advance(effect),
    }))?;
    if admission.terminal_is_empty()&&self.source.as_ref().is_some_and(|source|!source.publication_pending()){
     *self.admission=None;self.phase=4;
    }
   },
   4=>{if self.source.as_ref().is_some_and(|source|source.publication_pending()){return Ok(false)}if paid(cx,size_of::<Option<NativeReceivingOriginal<DslValue,ViewModel>>>())?{*self.receiver=Some(NativeReceivingOriginal::new(self.source.take().ok_or_else(||refusal("original metadata lost its source"))?));self.phase=6}},
   6=>{let receiver=self.receiver.as_mut().ok_or_else(||bad("manifest metadata receiver is absent"))?;
    let pinned=self.units;let next=match pinned{Some(units)=>units,None=>receiver.selected_advance_work_demand(body).unwrap_or(1)};
    let requested=pinned.unwrap_or_else(||cx.fuel_remaining());let d=receiver.demands(body,requested.max(next))?;let items=receiver.minimum_advance_items(body,requested.max(next))?;whole_turn(cx,d,items,next)?;
    let available=cx.retained_grant();if cx.should_yield()||next>requested||items>available.maximum_items||!retained_clone_grant_admits(available,d){return Ok(false)}
    let share=RetainedCloneGrant{maximum_items:(available.maximum_items/2).max(items),maximum_copy_bytes:(available.maximum_copy_bytes/2).max(d.copy_bytes),maximum_capacity_bytes:(available.maximum_capacity_bytes/2).max(d.capacity_bytes),maximum_release_bytes:(available.maximum_release_bytes/2).max(d.release_bytes),maximum_depth:available.maximum_depth};
    let mut scope:Option<OriginalNativeReceivingOutcome>=None;let mut stepped=None;let mut units=requested;let mut work_refusal=None;
    if !cx.with_native_receiving_adaptive_work(&mut scope,(share,requested),&mut work_refusal,|control,grant,offered|{if pinned.is_some_and(|pinned|offered<pinned){return Ok(())}units=pinned.unwrap_or(offered);stepped=Some(match control.source_witness(){Ok(witness)=>receiver.advance(control,witness,body,units,grant),Err(error)=>RetainedWorkPoll::Complete(RetainedWorkOutcome{result:Err(error.into()),work:0})});Ok(())})?{return Ok(false)}
    if let Some((required,true))=work_refusal{return Err(ValueError::new(ValueRefusalKind::WorkLimit,format!("original metadata receiving needs {required} work units, more than its Source can ever offer")).into())}
    let scope=scope.ok_or_else(||bad("original metadata receiving scope vanished"))?;if scope.source_refusal.is_some()||scope.call.is_err(){if work_refusal.is_some(){return Ok(false)}return Err(OriginalTurnPrimary::NativeSource(scope).into())}
    if stepped.is_none(){return Ok(false)}
    self.units=receiver.advance_pending().then_some(units);
    match stepped.ok_or_else(||bad("original metadata receiving step vanished"))?{RetainedWorkPoll::Pending{work}=>{self.units=Some(units);cx.consume_fuel(u64::try_from(work).unwrap_or(u64::MAX))},RetainedWorkPoll::Complete(turn)=>{receive_original_receiving_work(cx,RetainedWorkOutcome{work:turn.work,result:turn.result.map_err(|failure|OriginalTurnPrimary::Receiving(receiving_primary(failure)))})?;}}
    if self.receiver.as_ref().is_some_and(|receiver|receiver.output_ready()){self.phase=7}},
   7=>{let receiver=self.receiver.as_mut().ok_or_else(||bad("manifest metadata receiver is absent"))?;let d=receiver.take_demand()?;funded(cx,d,|effect|receiving(receiver.take(&mut self.owned_view,effect)))?;if self.owned_view.is_some(){self.phase=12}},
   12=>{let mut arc=None;if ActionMeta::admit_view_root(&mut self.owned_view,&mut arc,&mut self.allocation,cx)?{*self.view=arc.map(ViewLease::new);self.phase=8}},
   8=>{let d=RetirementDemand{capacity_bytes:actor.len(),..header::<String>()};let source=(actor.as_ptr()as usize,actor.len());if receive(cx,d,|control,_|{control.charge(d.capacity_bytes)?;*self.actor=Some(String::with_capacity(actor.len()));self.actor_source=Some(source);self.phase=9;Ok(unit(d))})?{}},
   9=>{if self.actor_source!=Some((actor.as_ptr()as usize,actor.len())){return Err(refusal("original metadata actor authority changed"))}let mut end=(self.offset+64).min(actor.len());while !actor.is_char_boundary(end){end-=1}let copied=end-self.offset;if paid(cx,copied+size_of::<usize>())?{self.actor.as_mut().unwrap().push_str(&actor[self.offset..end]);self.offset=end;if end==actor.len(){self.phase=10}}},
   10=>{let mut d=SharedUtf8::admission_demand();d.copy_bytes=2*size_of::<ActionMeta>()+size_of::<String>();if receive(cx,d,|control,g|{control.charge(d.capacity_bytes)?;let text=self.actor.take().unwrap();let mut actual=None;let(shared,_)=SharedUtf8::admit(text,g,&mut actual).result.unwrap_or_else(|_|unreachable!());*self.meta=Some(ActionMeta{ expected_document_revision:None,actor:shared,instance_id,view_state:self.view.take().map(ViewLease::into_arc)});self.phase=13;Ok(unit(d))})?{}},_=>return Err(refusal("original metadata receiving phase is invalid"))
  }Ok(self.ready())
 }
 /// ♻️ Closes the metadata and, once it is empty, credits its decoder admission back.
 pub fn close_step(&mut self,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
  let mut charged=self.charged;let result=cx.charge_decoder(&mut charged,|cx|self.close_owned(cx));self.charged=charged;if result.is_ok()&&self.terminal_is_empty(){cx.release_decoder_ownership(std::mem::take(&mut self.charged))?;}result
 }
 fn close_owned(&mut self,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
  self.validate(cx)?;self.closing=true;if self.failure.is_some()||self.place.is_some(){return match self.admit_failure(cx)?{Some(error)=>Err(error),None=>Ok(false)}}let body=self.body;
  if let Some(parser)=self.parser.as_mut(){if !parser.terminal_is_empty(){let d=match parser.original_close_demands(body){Ok(d)=>d,Err(original)=>{*self.failure=Some(OriginalCommandPackFailure{original});return Ok(false)}};let mut call=None;retired_poll(cx,d,|effect|{let turn=parser.close_original_step(effect);let work=effect.performed_work();call=Some(turn.result);RetainedWorkPoll::Complete(RetainedWorkOutcome{result:Ok(RetainedCloneStep::Progress(turn.progress)),work})})?;if let Some(Err(original))=call{*self.failure=Some(OriginalCommandPackFailure{original})}return Ok(false)}if paid(cx,size_of::<usize>())?{self.parser.take();}return Ok(false)}
  if let Some(admission)=self.admission.as_mut(){
   if admission.phase()=="ready"{
    let demand=admission.take_output_demand();
    retired(cx,demand,|effect|Ok(RetainedCloneStep::Progress(admission.take_output(&mut self.source,effect).result?.progress())))?;
   }else if admission.projection_result()==Some(true){
    let demand=admission.discard_projection_demand();
    retired(cx,demand,|effect|Ok(RetainedCloneStep::Progress(admission.discard_projection(effect).result?.progress())))?;
   }else{
    let demand=admission.next_return_demand()?;
    retired(cx,demand,|effect|{
     let mut returned=None;
     let step=admission.return_inputs(&mut returned,effect).result?;
     if let Some((original,()))=returned{*self.parsed=Some(original)}
     Ok(RetainedCloneStep::Progress(step.progress()))
    })?;
   }
   if admission.terminal_is_empty(){self.admission.take();}
   return Ok(false)
  }
  if let Some(receiver)=self.receiver.as_mut(){if !receiver.terminal_is_empty(){let d=if receiver.is_closing(){receiver.close_demands(body)?}else{receiver.begin_close_demand()?};retired_receiving_poll(cx,d,|effect|receiver_close(receiver,body,effect))?;return Ok(false)}if paid(cx,size_of::<usize>())?{self.receiver.take();}return Ok(false)}
  if !self.allocation.terminal_is_empty(){let d=self.allocation.close_demand()?;retired_poll(cx,d,|effect|self.allocation.close_step(effect))?;return Ok(false)}
  if !self.retirement.is_empty(){let d=self.retirement.demands(body)?;retired_poll(cx,d,|effect|self.retirement.step_granted(body,effect))?;return Ok(false)}
  macro_rules! close{($field:ident,$ty:ty)=>{if self.$field.is_some(){let d=self.retirement.next_owner_demands::<$ty>(true,&None,body)?;begun(cx,d,|effect|self.retirement.begin_granted(&mut self.$field,effect))?;return Ok(false)}}}close!(bytes,Vec<u8>);close!(parsed,DslValue);close!(source,RetainedCloneSource<DslValue>);close!(owned_view,ViewModel);close!(view,ViewLease);close!(actor,String);close!(meta,ActionMeta);unbuilt(cx,&mut self.construction)
 }
 pub fn terminal_is_empty(&self)->bool{self.parser.is_none()&&self.failure.is_none()&&self.place.is_none()&&self.admission.is_none()&&self.parsed.is_none()&&self.source.is_none()&&self.receiver.is_none()&&self.owned_view.is_none()&&self.allocation.terminal_is_empty()&&self.bytes.is_none()&&self.view.is_none()&&self.actor.is_none()&&self.meta.is_none()&&self.retirement.is_empty()&&self.construction.terminal_is_empty()}
 pub fn release_demand()->RetirementDemand{RetirementDemand{release_bytes:size_of::<Self>(),depth:1,..Default::default()}}
}
impl Drop for OriginalManifestMetadata{fn drop(&mut self){assert!(std::thread::panicking()||self.terminal_is_empty(),"original metadata requires complete paid closure")}}
#[doc(hidden)]
#[cfg(feature="original-actor-context-testing")]
#[path="metadata-tests.rs"]pub mod tests;
