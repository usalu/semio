//! 🧪️ Original native semantic authority and independent physical turn receipts.
use semio_framework_value_native_decoding_loan::NativeDecodeWithRetirement;
use super::*;
use semio_os_store_snapshot_clone::{RetainedCloneEdit,RetainedCloneEditCursor,RetainedCloneEditStep,RetainedClonePreparationFactory};
use semio_os_store_one_item::{ArtifactStoreOneItemFootprint,ArtifactStoreOneItemGrant};
use semio_os_store_command::HistoryLane;
use semio_framework_value_snapshot_read::SnapshotReadRegistryHandle;
use super::super::{ArtifactReplayPreparation,ArtifactReplayPreparationFactory};
use semio_framework_value::retained_clone::{RetainedCloneBirthDemand,RetainedCloneSource,retained_clone_grant_admits};
use crate::effect::{bank,drive_observed,finish,settled,with_effect};
use semio_framework_value_testing_admission::EffectBank;
use semio_framework_trace::observe_heap_allocations_on_this_thread as observe;
#[derive(semio_framework_value::FactoryPayloadRetirement)]
struct ScalarEdit;
struct ScalarCursor{phase:u8,inverse:ManuallyDrop<Option<Vec<u64>>>,close:RetainedCloneClose,closing:bool}
impl RetainedCloneEdit<u64,u64> for ScalarEdit{
 type Cursor=ScalarCursor;
 fn preflight(&self,value:&u64,_:HistoryLane)->Result<ArtifactStoreOneItemFootprint,&'static str>{if *value==0{return Err("scalar source must be positive")}Ok(ArtifactStoreOneItemFootprint{work_items:2,retained_bytes:4096})}
 fn begin_demand(&self)->RetainedCloneBirthDemand{RetainedCloneBirthDemand{capacity_bytes:0,depth:1}}
 fn snapshot_cursor_birth_demand(&self)->RetainedCloneBirthDemand{RetainedCloneBirthDemand{capacity_bytes:0,depth:1}}
 fn begin(&self,g:RetainedCloneGrant)->Result<(Self::Cursor,RetainedCloneProgress),ValueError>{let d=RetirementDemand{copy_bytes:size_of::<ScalarCursor>(),depth:1,..Default::default()};if !retained_clone_grant_admits(g,d){return Err(invalid("scalar edit cursor transfer not funded"));}Ok((ScalarCursor{phase:0,inverse:ManuallyDrop::new(None),close:Default::default(),closing:false},RetainedCloneProgress{copied_items:1,copied_bytes:d.copy_bytes,..Default::default()}))}
}
impl RetainedCloneEditCursor<u64,u64> for ScalarCursor{
 fn next_work_demand(&self,_:RetainedCloneRef<'_,u64>,_:&u64,_:RetainedCloneRef<'_,u64>,_:usize)->Result<u64,ValueError>{Ok(1)}
 fn advance_demands(&self,_:RetainedCloneRef<'_,u64>,_:&u64,_:RetainedCloneRef<'_,u64>,_:usize)->Result<RetirementDemand,ValueError>{Ok(match self.phase{0=>RetirementDemand{copy_bytes:size_of::<Vec<u64>>()+size_of::<u64>(),capacity_bytes:size_of::<u64>(),depth:1,..Default::default()},1=>RetirementDemand{copy_bytes:size_of::<u64>()*2+size_of::<Vec<u64>>(),depth:1,..Default::default()},_=>Default::default()})}
 fn advance(&mut self,b:RetainedCloneRef<'_,u64>,post:&mut u64,m:RetainedCloneRef<'_,u64>,body:usize,effect:Effect<'_,'_>)->Result<RetainedCloneEditStep,ValueError>{let g=effect.grant();let d=self.advance_demands(b,post,m,body)?;if self.closing||!retained_clone_grant_admits(g,d){return Ok(RetainedCloneEditStep::Progress(Default::default()));}if self.phase<2{one(effect)?;}match self.phase{0=>{let mut rows=Vec::new();rows.try_reserve_exact(1).map_err(|_|invalid("scalar inverse allocation failed"))?;rows.push(*b.get());*self.inverse=Some(rows);self.phase=1;},1=>{*post=*m.get();self.phase=2;},_=>return Ok(RetainedCloneEditStep::Complete(Default::default()))}let p=RetainedCloneProgress{copied_items:1,copied_bytes:d.copy_bytes,retained_capacity_bytes:d.capacity_bytes,..Default::default()};Ok(if self.phase==2{RetainedCloneEditStep::Complete(p)}else{RetainedCloneEditStep::Progress(p)})}
 fn take_inverse(&mut self)->Option<Vec<u64>>{self.inverse.take()}
 fn foreign_step_presence(&self)->bool{false}
 fn cancel(&mut self){self.closing=true;}
 fn begin_close(&mut self)->bool{let first=!self.closing;self.closing=true;first}
 fn close_step(&mut self,effect:Effect<'_,'_>)->Result<RetainedCloneStep,ValueError>{if !self.close.is_empty(){return semio_framework_value_snapshot_read::settle_close_poll(self.close.step_granted(effect.grant().maximum_copy_bytes,effect));}if let Some(step)=self.close.begin_granted(&mut self.inverse,effect).result?{return Ok(step);}Ok(RetainedCloneStep::Complete(Default::default()))}
 fn close_work_demand(&self,body:usize)->Result<u64,ValueError>{self.close.next_owner_work::<Vec<u64>>(self.inverse.is_some(),&None,body)}
 fn next_close_copy_byte_demand(&self)->Result<usize,ValueError>{Ok(self.close.next_owner_demands::<Vec<u64>>(self.inverse.is_some(),&None,4096)?.copy_bytes)}
 fn next_close_capacity_byte_demand(&self,b:usize)->Result<usize,ValueError>{Ok(self.close.next_owner_demands::<Vec<u64>>(self.inverse.is_some(),&None,b)?.capacity_bytes)}
 fn next_close_release_byte_demand(&self)->Result<usize,ValueError>{Ok(self.close.next_owner_demands::<Vec<u64>>(self.inverse.is_some(),&None,4096)?.release_bytes)}
 fn next_close_depth_demand(&self)->Result<usize,ValueError>{Ok(self.close.next_owner_demands::<Vec<u64>>(self.inverse.is_some(),&None,4096)?.depth)}
 fn terminal_is_empty(&self)->bool{self.closing&&self.inverse.is_none()&&self.close.is_empty()}
}
fn admit_source<T:RetireOwned+Sync>(bank:&mut EffectBank,owner:T)->RetainedCloneSource<T>{let mut admission=RetainedCloneSource::admission_owned(owner,());let mut output=None;while output.is_none()||!admission.terminal_is_empty(){let phase=admission.phase();let demand=if phase=="projectionStart"{admission.owned_projection_demand()}else{admission.next_demand()}.unwrap();let g=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:demand.copy_bytes,maximum_capacity_bytes:demand.capacity_bytes,maximum_release_bytes:demand.release_bytes,maximum_depth:demand.depth};let turn=if phase=="ready"{with_effect(bank,g,16,|e|admission.take_output(&mut output,e)).0}else if phase=="projectionStart"{with_effect(bank,g,16,|e|admission.project_owned(e)).0}else{let maximum=admission.advance_work_demand().unwrap();with_effect(bank,g,maximum,|e|admission.advance(e)).0};turn.result.unwrap();}output.unwrap()}
fn fx<R>(bank:&mut EffectBank,g:RetainedCloneGrant,run:impl FnOnce(Effect<'_,'_>)->R)->R{with_effect(bank,g,1<<20,run).0}
fn grant(d:RetirementDemand)->RetainedCloneGrant{RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:d.copy_bytes,maximum_capacity_bytes:d.capacity_bytes,maximum_release_bytes:d.release_bytes,maximum_depth:d.depth.max(1)}}
fn close_typed<T:RetireOwned>(bank:&mut EffectBank,value:T){let mut owner=semio_framework_value::retirement::controlled::ControlledRetirement::new(value).map_err(|(e,_)|e).unwrap();for _ in 0..10000{if owner.terminal_is_empty(){return;}let g=RetainedCloneGrant{maximum_copy_bytes:4096,..grant(owner.next_demand(4096).unwrap())};let(step,heap)=drive_observed(bank,g,|effect|owner.step(4096,effect));let step=step.unwrap();assert!(step.progress().fits(g));assert_eq!((heap.requested_bytes,heap.released_bytes),(step.progress().retained_capacity_bytes,step.progress().released_bytes));}panic!("typed semantic output {} did not close: {:?}",std::any::type_name::<T>(),owner.next_demand(4096));}
struct OriginalLawCaller{caller:semio_framework_job::OriginalJobFixtureCaller,decoder:semio_framework_job::OriginalJobDecodeOwner,refusal:Option<ValueError>}
impl OriginalLawCaller{
 const WORK:u64=1<<16;
 fn scope_grant()->RetainedCloneGrant{RetainedCloneGrant{maximum_items:256,maximum_copy_bytes:16<<20,maximum_capacity_bytes:1<<20,maximum_release_bytes:1<<20,maximum_depth:128}}
 const STARVED:u64=PROBE_CEILING_FLOOR+semio_framework_value::ORIGINAL_INVOCATION_WORK-1;
 fn stock()->RetainedCloneGrant{RetainedCloneGrant{maximum_items:1<<24,maximum_copy_bytes:1<<30,maximum_capacity_bytes:1<<30,maximum_release_bytes:1<<30,maximum_depth:128}}
 fn new()->Self{let mut owner=Self{caller:semio_framework_job::OriginalJobFixtureCaller::admit(semio_framework_job::OperationId(3671),semio_framework_job::Generation(7),Self::stock(),||Some(1),u64::MAX,1<<28),decoder:semio_framework_job::OriginalJobDecodeOwner::empty(),refusal:None};
  owner.caller.retain_dispatch().unwrap();
  for _ in 0..16{if owner.caller.turn(Self::stock(),|cx|Ok(owner.decoder.admit_step(cx)?)).unwrap(){break}}assert!(owner.decoder.source_loan_admitted());owner.native(RetainedCloneGrant::default(),|_|((),RetainedCloneProgress::default(),0));owner.prepare_failure_storage();owner}
 fn native<R>(&mut self,g:RetainedCloneGrant,run:impl FnOnce(&mut semio_framework_value_native_owned::native_decoding::NativeDecodeControl<'_>)->(R,RetainedCloneProgress,u64))->R{
  self.native_work(g,Self::WORK,run)
 }
 fn native_work<R>(&mut self,g:RetainedCloneGrant,fuel:u64,run:impl FnOnce(&mut semio_framework_value_native_owned::native_decoding::NativeDecodeControl<'_>)->(R,RetainedCloneProgress,u64))->R{self.native_scope(g,fuel,false,run)}
 fn native_scope<R>(&mut self,g:RetainedCloneGrant,fuel:u64,quoted:bool,run:impl FnOnce(&mut semio_framework_value_native_owned::native_decoding::NativeDecodeControl<'_>)->(R,RetainedCloneProgress,u64))->R{
  let mut run=Some(run);let mut output=None;
  let scope=Self::scope_grant();
  let quantum=if quoted{g}else{RetainedCloneGrant{maximum_capacity_bytes:g.maximum_capacity_bytes.min(scope.maximum_capacity_bytes),maximum_release_bytes:g.maximum_release_bytes.min(scope.maximum_release_bytes),..scope}};
  let (_,_,overhead)=semio_framework_job::original_receiving_scope_headroom();
  for _ in 0..4096{self.caller.turn_with_decoder(Self::stock(),&mut self.decoder,|cx|cx.with_original_work_loan(fuel.saturating_add(overhead),u64::MAX,|cx|{let mut out=None;let opened=cx.with_native_receiving_quoted(&mut out,(quantum,fuel),|control,_|{let run=run.take().expect("receiving scope runs once");let((value,p,_),heap)=observe(||run(control));assert!(p.fits(g));assert!(control.owned_bytes()<=control.maximum_bytes());assert_eq!((heap.requested_bytes,heap.released_bytes),(p.retained_capacity_bytes,p.released_bytes));output=Some(value);Ok(())})?;if opened{let source=out.expect("opened native receiving returns its source outcome");assert!(source.call.is_ok()&&source.source_refusal.is_none(),"native receiving failed: {source:?}");}Ok(())})).unwrap();if output.is_some(){break}}
  output.expect("original receiving scope opened")
 }
 fn probe_scope(&mut self,fuel:u64,run:impl FnOnce(&mut semio_framework_value_native_owned::native_decoding::NativeDecodeControl<'_>)->bool)->bool{
  let mut run=Some(run);let mut admitted=false;
  self.caller.turn_with_decoder(Self::stock(),&mut self.decoder,|cx|cx.with_original_work_loan(fuel,u64::MAX,|cx|{let mut out=None;cx.with_native_receiving_quoted(&mut out,(Self::scope_grant(),fuel),|control,_|{admitted=(run.take().expect("probe scope runs once"))(control);Ok(())})?;Ok(())})).unwrap();admitted
 }
 fn scope_floor(&mut self)->u64{(0..=PROBE_CEILING_FLOOR).find(|&fuel|self.probe_scope(fuel,|_|true)).expect("a receiving scope opens within the probe floor")}
 fn retire_with(&mut self,g:RetainedCloneGrant,loan:u64,ceiling:Option<u64>,run:impl for<'a,'b,'c,'d,'e> FnOnce(&'a mut semio_framework_value::RetainedAllocationEffect<'b>,&'c mut semio_framework_value_native_decoding_loan::NativeRetirementDecodeControl<'d,'e>)->semio_framework_value::OriginalRetirementPoll)->Option<semio_framework_value::RetainedWorkOutcome<RetainedCloneStep,semio_framework_value::OriginalRetirementFailure>>{
  let mut output=None;let mut refusal=None;self.native_work(g,loan,|control|{let turn=match ceiling{Some(ceiling)=>{let mut stash=None;let committed=control.with_effect(g,ceiling,|control,effect|{stash=Some(control.with_retirement(g,|receiving|Ok::<_,ValueError>(run(effect,receiving))));});refusal=committed.err();stash}None=>probe_effect(control,g,|control,effect|control.with_retirement(g,|receiving|Ok::<_,ValueError>(run(effect,receiving)))).unwrap()};let mut progress=RetainedCloneProgress::default();if let Some(inner)=turn{let turn=settled(inner.unwrap());progress=turn.result.as_ref().map_or_else(|error|error.retained_progress(),|step|step.progress());output=Some(turn);}((),progress,0)});self.refusal=refusal;output
 }
 fn retire(&mut self,g:RetainedCloneGrant,fuel:u64,run:impl for<'a,'b,'c,'d,'e> FnOnce(&'a mut semio_framework_value::RetainedAllocationEffect<'b>,&'c mut semio_framework_value_native_decoding_loan::NativeRetirementDecodeControl<'d,'e>)->semio_framework_value::OriginalRetirementPoll)->Option<semio_framework_value::RetainedWorkOutcome<RetainedCloneStep,semio_framework_value::OriginalRetirementFailure>>{self.retire_with(g,fuel,None,run)}
 fn prepare_failure_storage(&mut self){let d=semio_framework_value::original_failure_storage_birth_demand();let g=grant(d);self.native(g,|control|{let poll=control.with_retirement(g,|same|{let funding:&mut dyn semio_framework_value::OriginalRetirementControl=same;Ok::<_,ValueError>(semio_framework_value::refill_original_failure_storage(funding,g))}).unwrap();let step=settled(poll).result.unwrap();((),step.progress(),0)});}
 fn close<T:RetireOwned>(&mut self,value:T){let mut owner=semio_framework_value::retirement::controlled::ControlledRetirement::new(value).map_err(|(e,_)|e).unwrap();for _ in 0..10000{if owner.terminal_is_empty(){return}let d=owner.next_demand(4096).unwrap();let g=RetainedCloneGrant{maximum_copy_bytes:d.copy_bytes.max(4096),..grant(d)};let r=self.retire(g,Self::WORK,|effect,control|if owner.requires_original_birth(){control.with_original_close(|original|Ok::<_,ValueError>(owner.step_original_birth(original,g))).unwrap()}else{owner.step(4096,effect)}).unwrap();r.result.unwrap();}panic!("original semantic output did not close")}
 fn release_failure_storage(&mut self){
  let g=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:1<<16,maximum_capacity_bytes:0,maximum_release_bytes:semio_framework_value::original_failure_storage_birth_demand().capacity_bytes,maximum_depth:1};
  self.retire(g,Self::WORK,|effect,control|{let outcome=semio_framework_value::OriginalRetirementControl::failure_storage_pool(control).release_step(effect.grant(),effect.maximum_work_units());effect.performed(u64::try_from(outcome.work).unwrap()).unwrap();semio_framework_value::RetainedWorkPoll::Complete(semio_framework_value::RetainedWorkOutcome{result:outcome.result.map_err(Into::into),work:effect.performed_work()})}).unwrap().result.unwrap();
 }
 fn settle_scope_credit(&mut self){
  if !self.decoder.source_loan_admitted(){return}
  if let Ok(credit)=self.caller.turn_with_decoder(Self::stock(),&mut self.decoder,|cx|cx.adopt_original_credit(())).unwrap(){
   let mut credit=ManuallyDrop::new(credit);let mut settled=false;
   for _ in 0..16{if self.caller.turn(Self::stock(),|cx|cx.settle_original_credit(&mut credit)).unwrap(){settled=true;break}}
   assert!(settled,"adopted scope credit must settle");unsafe{ManuallyDrop::drop(&mut credit)}
  }
 }
 fn finish(mut self){self.release_failure_storage();self.settle_scope_credit();for _ in 0..10000{if self.decoder.terminal_is_empty(){self.caller.retire(Self::stock());return}let d=self.decoder.retirement_demands(4096).unwrap();let g=RetainedCloneGrant{maximum_items:2,maximum_copy_bytes:d.copy_bytes.max(4096),..grant(d)};self.caller.turn(g,|cx|{self.decoder.close_on_source(cx)?;Ok(())}).unwrap();}panic!("original semantic decoder did not close")}
}
fn close_ticket(caller:&mut OriginalLawCaller,ticket:&mut Option<Box<dyn ErasedSnapshotRetirement>>,g:RetainedCloneGrant,ceiling:Option<u64>,loan:u64,original_mode:bool)->Option<semio_framework_value::RetainedWorkOutcome<RetainedCloneStep,semio_framework_value::OriginalRetirementFailure>>{
 caller.retire_with(g,loan,ceiling,|effect,control|if original_mode{control.with_original_close(|original|Ok::<_,ValueError>(semio_framework_value::close_factory_ticket_original(ticket,original,4096,effect))).unwrap()}else{semio_framework_value::close_factory_ticket_controlled(ticket,4096,effect,control)})
}
fn close_via_reply(ticket:&mut Box<dyn ErasedSnapshotRetirement>,effect:Effect<'_,'_>)->semio_framework_value::OriginalRetirementPoll{
 let mut slot=None;
 let ran=semio_framework_value::retained_clone::OriginalEffectReply::borrow(&mut slot).and_then(|reply|ticket.close_into(4096,&mut *effect,reply).map(drop));
 let work=effect.performed_work();
 match(ran,slot.take()){(Err(error),_)=>semio_framework_value::RetainedWorkPoll::Complete(semio_framework_value::RetainedWorkOutcome{result:Err(error.into()),work}),(Ok(()),Some(result))=>semio_framework_value::RetainedWorkPoll::Complete(semio_framework_value::RetainedWorkOutcome{result,work}),(Ok(()),None)=>semio_framework_value::RetainedWorkPoll::Pending{work}}
}
fn close_active(caller:&mut OriginalLawCaller,active:&mut Option<Box<dyn ErasedSnapshotRetirement>>){
 let ticket=active.as_ref().expect("an active returned retirement");
 if ticket.terminal_is_empty(){
  if ticket.native_header_release().is_none(){*active=None;return}
  let d=semio_framework_value::factory_ticket_demands(ticket,4096).unwrap();let g=RetainedCloneGrant{maximum_copy_bytes:d.copy_bytes.max(4096),..grant(d)};
  close_ticket(caller,active,g,None,OriginalLawCaller::WORK,true).unwrap().result.unwrap();return
 }
 let d=ticket.next_demand(4096).unwrap();let g=RetainedCloneGrant{maximum_copy_bytes:d.copy_bytes.max(4096),..grant(d)};
 caller.retire(g,OriginalLawCaller::WORK,|effect,_|close_via_reply(active.as_mut().unwrap(),effect)).unwrap().result.unwrap();
}
fn drain_returned(caller:&mut OriginalLawCaller,bank:&mut EffectBank,registry:&SnapshotReadRegistryHandle,snapshots:&Arc<dyn ArtifactOwnedValueRetirementFactory<u64>>){
 let mut active:Option<Box<dyn ErasedSnapshotRetirement>>=None;
 for _ in 0..10000{
  if active.is_some(){close_active(caller,&mut active);continue}
  if !registry.has_returned(){return}
  let d=registry.returned_admission_demands::<u64>(|root|semio_framework_value::factory::ArcRootRetirement::<u64>::original_admission_demands(&Some(Arc::clone(root)))).unwrap();
  settled(fx(bank,grant(d),|e|semio_framework_value_snapshot_read::advance_returned_snapshot_read(registry,&mut active,snapshots,e))).result.unwrap();
 }
 panic!("returned snapshot reads did not drain")
}
/// 🔢️ Exact funded turns one scalar mutation source needs: capture, admission install, admission birth, three init blocks, two projection steps, source take, alias bind.
const MUTATION_SOURCE_STEPS:usize=29;
#[test]
fn original_semantic_factory_matches_neutral_outputs_and_exact_physical_turns(){
 let mut bank=bank();
 let law:serde_json::Value=serde_json::from_str(include_str!("../../🌱️derived/🧪️tests/🧫️fixtures/🔣️.json")).unwrap();
 for case in law["cases"].as_array().unwrap().iter(){for cancel_at in [None,Some(0),Some(1),Some(2),Some(8),Some(16)]{
  let snapshots:Arc<dyn ArtifactOwnedValueRetirementFactory<u64>>=Arc::new(semio_framework_value_factory::OwnedValueRetirementFactory::<u64>::default());let mutations:Arc<dyn ArtifactOwnedValueRetirementFactory<u64>>=Arc::new(semio_framework_value_factory::OwnedValueRetirementFactory::<u64>::default());
  let factory=RetainedClonePreparationFactory::new(Arc::new(ScalarEdit),Arc::clone(&mutations),Arc::new(semio_framework_value_factory::SharedValueRetirementFactory::<u64>::default()),64).unwrap();
  let before=case["base"]["n"].as_u64().unwrap();let after=case["after"]["n"].as_u64().unwrap();let accepted=case["accepted"].as_bool().unwrap();let mut original=Some(if accepted{after}else{0});let(mut source,_)=ArtifactMutationSource::admit(&mut original,&mutations,grant(ArtifactMutationSource::<u64>::constructor_demand())).unwrap().unwrap();
  let mut input=None;let mut steps=0;for _ in 0..=64{if source.ready(){let d=source.demands(4096).unwrap();let receipt=source.take(&mut input,grant(d)).unwrap().expect("funded projection handoff");assert_eq!((receipt.copied_items,receipt.copied_bytes),(1,d.copy_bytes));steps+=1;break;}steps+=1;let d=source.demands(4096).unwrap();let g=grant(d);let((step,heap),_)=with_effect(&mut bank,g,1<<20,|e|observe(||source.advance(e).unwrap()));assert_eq!((heap.requested_bytes,heap.released_bytes),(step.progress().retained_capacity_bytes,step.progress().released_bytes));}
  assert_eq!(steps,MUTATION_SOURCE_STEPS);
  let address=input.as_ref().unwrap().borrow().unwrap().get()as*const u64;
  let registry=SnapshotReadRegistryHandle::new();let root=Arc::new(before);let lease=registry.try_issue(Arc::clone(&root)).unwrap_or_else(|_|panic!("original read registry"));let context=ArtifactReplayPreparationContext{mode:super::super::ArtifactReplayPreparationMode::Prefix,operation_index:0,generation:7,base_revision:[9;32]};
  let request=ArtifactReplayPreparationRequest{base:SnapshotRead::new(Arc::clone(&root),lease),input:input.take().unwrap(),context,snapshots:Arc::clone(&snapshots),mutations:Arc::clone(&mutations)};
  let mut original_caller=OriginalLawCaller::new();let g=grant(factory.preparation_birth_demand());let(mut cursor,p)=original_caller.native(g,|control|{assert!(control.prepare_work(1).unwrap());control.admit_turn_capacity(g.maximum_capacity_bytes).unwrap();control.charge(g.maximum_capacity_bytes).unwrap();let(cursor,p)=ArtifactReplayPreparationFactory::begin(&factory,request,g).map_err(|(error,_)|error).unwrap();control.commit_work(1).unwrap();((cursor,p),p,1)});assert!(p.fits(g));
  let mut ready=false;for turn in 0..10000{if cancel_at==Some(turn){cursor.cancel();break;}let d=cursor.advance_demands(4096,OriginalLawCaller::WORK).unwrap();let g=grant(d);
   for axis in 0..5{let mut denied=g;match axis{0=>denied.maximum_items=0,1 if d.copy_bytes>0=>denied.maximum_copy_bytes=d.copy_bytes-1,2 if d.capacity_bytes>0=>denied.maximum_capacity_bytes=d.capacity_bytes-1,3 if d.release_bytes>0=>denied.maximum_release_bytes=d.release_bytes-1,4 if d.depth>0=>denied.maximum_depth=d.depth-1,_=>continue}let blocked=original_caller.native(g,|control|{let step=cursor.advance(4096,ArtifactStoreOneItemGrant{maximum_items:denied.maximum_items,maximum_copy_bytes:denied.maximum_copy_bytes,maximum_capacity_bytes:denied.maximum_capacity_bytes,maximum_release_bytes:denied.maximum_release_bytes,maximum_depth:denied.maximum_depth},control).unwrap();(step,step.progress(),cursor.last_turn_work())});assert_eq!(blocked,ArtifactReplayPreparationStep::Blocked);}
   let step=original_caller.native(g,|control|{let step=cursor.advance(4096,ArtifactStoreOneItemGrant{maximum_items:g.maximum_items,maximum_copy_bytes:g.maximum_copy_bytes,maximum_capacity_bytes:g.maximum_capacity_bytes,maximum_release_bytes:g.maximum_release_bytes,maximum_depth:g.maximum_depth},control).unwrap();(step,step.progress(),cursor.last_turn_work())});if matches!(step,ArtifactReplayPreparationStep::Prepared(_)){ready=true;break;}
  }
  if cancel_at.is_none(){assert!(ready);let mut result=cursor.take_prepared().unwrap();if accepted{assert_eq!(**result.next.as_ref().unwrap(),after);assert_eq!(result.inverse.as_ref().unwrap().first(),Some(&before));original_caller.close(Arc::into_inner(result.next.take().unwrap()).unwrap());}else{assert!(result.next.is_none());assert!(result.inverse.as_ref().unwrap().is_empty());assert_eq!(result.messages.len(),1);assert_eq!(result.messages[0].code.0,"mutation.invariant");assert_eq!(result.messages[0].message,"scalar source must be positive");assert_eq!(result.messages[0].level,semio_framework_diagnostic::Severity::Fatal);}original_caller.close(result.inverse.unwrap());original_caller.close(result.messages);}
  cursor.cancel();cursor.begin_close();for _ in 0..10000{if cursor.terminal_is_empty(){break;}let g=grant(cursor.close_demands(4096).unwrap());original_caller.retire(g,OriginalLawCaller::WORK,|effect,receiving|cursor.close_step(effect,receiving)).unwrap().result.unwrap();}assert!(cursor.terminal_is_empty());let released=std::mem::size_of_val(cursor.as_ref());let d=RetirementDemand{release_bytes:released,depth:1,..Default::default()};original_caller.native(grant(d),|control|{assert!(control.prepare_work(1).unwrap());drop(cursor);control.commit_work(1).unwrap();((),RetainedCloneProgress{copied_items:1,released_bytes:released,..Default::default()},1)});drain_returned(&mut original_caller,&mut bank,&registry,&snapshots);
  source.begin_close();for _ in 0..10000{if source.terminal_is_empty(){break;}let g=grant(source.close_demand(4096).unwrap());let((step,heap),_)=with_effect(&mut bank,g,1<<20,|e|observe(||source.close_step(e).unwrap()));assert!(step.progress().fits(g));assert_eq!((heap.requested_bytes,heap.released_bytes),(step.progress().retained_capacity_bytes,step.progress().released_bytes));}assert!(source.terminal_is_empty());assert!(!address.is_null());original_caller.close(Arc::into_inner(root).unwrap());original_caller.finish();
 }
 }
 finish(bank);
}


#[test]
fn settled_original_post_receipt_cancels_with_its_receiving_work() {
    use super::post::{PostCustody, PostWant};

    const BODY: usize = 4096;
    const MAX_TURNS: usize = 512;
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🧫️fixtures/post-cancellation.json")).unwrap();
    let poll = |caller: &mut OriginalLawCaller, custody: &mut PostCustody<u64>, want, value: &mut Option<u64>, funded| {
        caller.native(funded, |decoder| {
            let (progress, work) = custody.run_native(want, BODY, value, funded, decoder).unwrap();
            ((progress, work), progress.unwrap_or_default(), u64::try_from(work).unwrap())
        })
    };
    for row in fixture["cases"].as_array().unwrap() {
        let mut caller = OriginalLawCaller::new();
        let mut value = Some(row["candidate"].as_u64().unwrap());
        let mut custody = PostCustody::default();
        for _ in 0..MAX_TURNS {
            let demand = if custody.transfer_ready() { custody.transfer_demand().unwrap() } else { PostCustody::<u64>::capture_quote().0 };
            poll(&mut caller, &mut custody, PostWant::Capture, &mut value, grant(demand));
            if custody.captured() && !custody.pending_receiving_recovery() { break; }
        }
        assert!(custody.captured());
        assert!(value.is_none());

        let mode = PagedOneItemPostMode::Original;
        let mut received = false;
        for _ in 0..MAX_TURNS {
            let (demand, _) = custody.due(mode, BODY).unwrap().expect("unpaid original post frontier");
            let (progress, work) = poll(&mut caller, &mut custody, PostWant::Edit(mode), &mut value, grant(demand));
            if custody.transfer_ready() && progress.is_some() && work > 0 {
                received = true;
                break;
            }
        }
        assert!(received, "an original Post action must retain its paid receiving receipt before transfer");

        let mut denied_transfer = false;
        for _ in 0..MAX_TURNS {
            if custody.terminal_is_empty() { break; }
            if custody.transfer_ready() && !denied_transfer {
                let demand = custody.transfer_demand().unwrap();
                let mut short = grant(demand);
                short.maximum_copy_bytes -= 1;
                assert_eq!(poll(&mut caller, &mut custody, PostWant::Close, &mut value, short), (None, 0));
                assert_eq!(custody.transfer_demand().unwrap(), demand);
                assert!(value.is_none());
                denied_transfer = true;
            }
            let (demand, _) = custody.closing_quote(BODY).unwrap();
            caller.caller.retirement_turn_with_decoder(OriginalLawCaller::scope_grant(), &mut caller.decoder, |cx| {
                cx.recover_native_receiving(demand, |retirement| custody.recover_receiving(BODY, &mut value, retirement))
            }).unwrap();
        }
        assert!(denied_transfer, "cancellation must exercise the unpaid transfer frontier");
        assert!(!custody.pending_receiving_recovery(), "the original Post receipt must settle during cancellation");
        assert_eq!(serde_json::json!({"returned": value, "terminal": custody.terminal_is_empty()}), row["expected"]);
        caller.finish();
    }
}

/// 🔗️ Turns a wide production grant needs to finish one mutation source: actions chain per effect inside the turn, the alias bind ends it.
const WIDE_GRANT_TURNS:usize=2;
#[test]
fn original_mutation_source_chains_actions_under_a_wide_grant(){
 let mutations:Arc<dyn ArtifactOwnedValueRetirementFactory<u64>>=Arc::new(semio_framework_value_factory::OwnedValueRetirementFactory::<u64>::default());
 let mut original=Some(2u64);let(mut source,_)=ArtifactMutationSource::admit(&mut original,&mutations,grant(ArtifactMutationSource::<u64>::constructor_demand())).unwrap().unwrap();
 let wide=OriginalLawCaller::stock();let mut caller=OriginalLawCaller::new();let mut turns=0;
 while !source.ready(){turns+=1;assert!(turns<=WIDE_GRANT_TURNS,"a wide grant must finish the mutation source in {WIDE_GRANT_TURNS} turns");caller.native(wide,|control|{let step=source.advance_chained(control,wide).unwrap();(step,step.progress(),0)});}
 source.begin_close();
 for _ in 0..10000{if source.terminal_is_empty(){break}let g=grant(source.close_demand(4096).unwrap());caller.native(g,|control|{let step=probe_effect(control,g,|_,effect|source.close_step(effect)).unwrap().expect("a funded close effect opens").unwrap();(step,step.progress(),0)});}
 assert!(source.terminal_is_empty());caller.finish();
}
#[derive(semio_framework_value::RetireOwned,semio_framework_value::SnapshotProjection)]
struct BoxedSnapshot{value:u64}

#[test]
fn original_zero_work_loan_preserves_native_constructor_and_transfer_owners(){
 let mut bank=bank();
 let law:serde_json::Value=serde_json::from_str(include_str!("🧫️fixtures/birth-work.json")).unwrap();
 for cancel_projection in [false,true]{
 let snapshots:Arc<dyn ArtifactOwnedValueRetirementFactory<u64>>=Arc::new(semio_framework_value_factory::OwnedValueRetirementFactory::<u64>::default());let mutations:Arc<dyn ArtifactOwnedValueRetirementFactory<u64>>=Arc::new(semio_framework_value_factory::OwnedValueRetirementFactory::<u64>::default());let edit=Arc::new(ScalarEdit);
 let mut input_value=Some(2);let(mut source,_)=ArtifactMutationSource::admit(&mut input_value,&mutations,grant(ArtifactMutationSource::<u64>::constructor_demand())).unwrap().unwrap();let mut input=None;let mut steps=0;for _ in 0..=64{if source.ready(){let d=source.demands(4096).unwrap();let receipt=source.take(&mut input,grant(d)).unwrap().expect("funded projection handoff");assert_eq!((receipt.copied_items,receipt.copied_bytes),(1,d.copy_bytes));steps+=1;break}steps+=1;{let g=grant(source.demands(4096).unwrap());fx(&mut bank,g,|e|source.advance(e)).unwrap();}}assert_eq!(steps,MUTATION_SOURCE_STEPS);let input=input.unwrap();let address=input.borrow().unwrap().get()as*const u64;
 let registry=SnapshotReadRegistryHandle::new();let root=Arc::new(1);let lease=registry.try_issue(Arc::clone(&root)).unwrap_or_else(|_|panic!("original scalar read registry"));let context=ArtifactReplayPreparationContext{mode:super::super::ArtifactReplayPreparationMode::Prefix,operation_index:0,generation:7,base_revision:[9;32]};let request=ArtifactReplayPreparationRequest{base:SnapshotRead::new(Arc::clone(&root),lease),input,context,snapshots:Arc::clone(&snapshots),mutations:Arc::clone(&mutations)};
 type Producer=NativeSemanticPreparation<u64,u64,drivers::ClonedProjection<u64>,drivers::ClonedSemanticEdit<u64,u64,ScalarEdit>>;
 let d=RetirementDemand{copy_bytes:size_of::<Producer>()+size_of::<ArtifactReplayPreparationRequest<u64,u64>>(),capacity_bytes:size_of::<Producer>(),depth:1,..Default::default()};let g=grant(d);let mut caller=OriginalLawCaller::new();let mut cursor=caller.native(g,|control|{assert!(control.prepare_work(1).unwrap());control.admit_turn_capacity(g.maximum_capacity_bytes).unwrap();control.charge(g.maximum_capacity_bytes).unwrap();let owner=Box::new(Producer::new(request,drivers::ClonedProjection::new(RetainedCloneBirthDemand{capacity_bytes:0,depth:1}),drivers::ClonedSemanticEdit::new(edit)));control.commit_work(1).unwrap();(owner,RetainedCloneProgress{copied_items:1,copied_bytes:d.copy_bytes,retained_capacity_bytes:d.capacity_bytes,..Default::default()},1)});
 let mut denied=0;let mut projection_denied=0;let mut edit_denied=0;let mut transfer_paid=false;let mut trace:Vec<u8>=Vec::with_capacity(512);
 for _ in 0..10000{
  let d=cursor.demands(4096,OriginalLawCaller::WORK).unwrap();let g=grant(d);
  if cursor.stage==Stage::Projection&&projection_denied==0{let stage=cursor.stage;caller.native_work(g,OriginalLawCaller::STARVED,|control|{let step=cursor.advance(4096,g,control).unwrap();assert!(matches!(step,ArtifactReplayPreparationStep::Blocked));assert!(cursor.stage==stage);assert_eq!(cursor.last_turn_work(),law["deniedWork"].as_u64().unwrap());assert_eq!(step.progress(),RetainedCloneProgress::default());assert_eq!(cursor.input.as_ref().unwrap().borrow().unwrap().get()as*const u64,address);((),step.progress(),cursor.last_turn_work())});assert_eq!(cursor.demands(4096,OriginalLawCaller::WORK).unwrap(),d);projection_denied+=1;}
  if cancel_projection&&cursor.stage==Stage::Projection{cursor.cancel();break;}
  if cursor.stage==Stage::Edit&&!transfer_paid&&cursor.custody.transfer_ready(){let demand=cursor.custody.transfer_demand().unwrap();let transfer_work=cursor.custody.transfer_work();assert!(transfer_work+semio_framework_value::ORIGINAL_INVOCATION_WORK<=OriginalLawCaller::STARVED);caller.native_work(g,OriginalLawCaller::STARVED,|control|{let before=control.owned_bytes();let step=cursor.advance(4096,g,control).unwrap();assert_eq!(step.progress().copied_items,1);assert_eq!(step.progress().copied_bytes,demand.copy_bytes);assert_eq!(step.progress().retained_capacity_bytes,0);assert_eq!(control.owned_bytes(),before);assert!(cursor.last_turn_work()>=transfer_work);((),step.progress(),cursor.last_turn_work())});transfer_paid=true;continue;}
  if cursor.stage==Stage::Edit&&edit_denied==0&&cursor.custody.due(cursor.edit.post_mode(),4096).unwrap().is_none(){let stage=cursor.stage;caller.native_work(g,OriginalLawCaller::STARVED,|control|{let owned=control.owned_bytes();let step=cursor.advance(4096,g,control).unwrap();assert_eq!(step.progress(),RetainedCloneProgress::default());assert!(cursor.stage==stage);assert_eq!(control.owned_bytes(),owned,"a fuel-starved edit turn must not charge the ownership ledger");((),step.progress(),cursor.last_turn_work())});assert_eq!(cursor.demands(4096,OriginalLawCaller::WORK).unwrap(),d);edit_denied+=1;}
  let quote=match cursor.stage{Stage::ProjectionBirth=>Some((cursor.projection.birth_work_demand().unwrap(),"projectionBirth")),Stage::TakeProjection=>Some((cursor.projection.take_work_demand().unwrap(),"projectionTake")),Stage::EditBirth=>Some((cursor.edit.birth_work_demand(),"editBirth")),_=>None};
  if let Some((work,key))=quote{assert_eq!(work,law[key].as_u64().unwrap());let stage=cursor.stage;caller.native_work(g,OriginalLawCaller::STARVED,|control|{let step=cursor.advance(4096,g,control).unwrap();assert!(matches!(step,ArtifactReplayPreparationStep::Blocked));assert!(cursor.stage==stage);assert_eq!(cursor.last_turn_work(),law["deniedWork"].as_u64().unwrap());assert_eq!(step.progress().copied_items,law["deniedItems"].as_u64().unwrap()as usize);assert_eq!(step.progress().retained_capacity_bytes,law["deniedCapacity"].as_u64().unwrap()as usize);assert_eq!(cursor.input.as_ref().unwrap().borrow().unwrap().get()as*const u64,address);((),step.progress(),cursor.last_turn_work())});denied+=1;}
  let step=caller.native(g,|control|{let step=cursor.advance(4096,g,control).unwrap();(step,step.progress(),cursor.last_turn_work())});if matches!(step,ArtifactReplayPreparationStep::Prepared(_)){break}
 }
 assert_eq!(denied,if cancel_projection{1}else{3});assert_eq!(transfer_paid,!cancel_projection);assert_eq!(edit_denied,u32::from(!cancel_projection));assert_eq!(projection_denied,law["projectionAdvanceDenials"].as_u64().unwrap());if !cancel_projection{let mut output=cursor.take().unwrap();assert_eq!(**output.next.as_ref().unwrap(),2);assert_eq!(output.inverse.as_ref().unwrap().first(),Some(&1));caller.close(Arc::into_inner(output.next.take().unwrap()).unwrap());caller.close(output.inverse.unwrap());caller.close(output.messages);}
 cursor.begin_close();if cancel_projection{let before=cursor.close_demand(4096).unwrap();let g=grant(before);assert!(caller.retire(g,OriginalLawCaller::STARVED,|effect,receiving|cursor.close_step(effect,receiving)).is_none(),"a starved close turn opens no effect");assert_eq!(cursor.close_demand(4096).unwrap(),before);}for _ in 0..10000{if cursor.terminal_is_empty(){break}let g=grant(cursor.close_demand(4096).unwrap());caller.retire(g,OriginalLawCaller::WORK,|effect,receiving|cursor.close_step(effect,receiving)).unwrap().result.unwrap();}assert!(cursor.terminal_is_empty());type Retirement=super::super::ArtifactReplayPreparationRetirement<u64,u64>;let d=RetirementDemand{copy_bytes:size_of::<Retirement>()+size_of::<Box<dyn super::super::ArtifactReplayPreparation<u64,u64>>>(),depth:1,..Default::default()};let mut retirement=caller.native(grant(d),|control|{assert!(control.prepare_work(1).unwrap());let owner=Retirement::new(cursor);control.commit_work(1).unwrap();(owner,RetainedCloneProgress{copied_items:1,copied_bytes:d.copy_bytes,..Default::default()},1)});
 let d=retirement.next_demand(4096).unwrap();let g=grant(d);assert!(caller.retire(g,OriginalLawCaller::STARVED,|effect,receiving|retirement.close_step(effect,receiving)).is_none(),"a starved close turn opens no effect");assert!(retirement.cursor.is_some());assert_eq!(retirement.next_demand(4096).unwrap(),d);
 let shell=caller.retire_with(g,OriginalLawCaller::WORK,Some(law["preparationShellWork"].as_u64().unwrap()),|effect,receiving|retirement.close_step(effect,receiving)).unwrap();assert_eq!(shell.work,u128::from(law["preparationShellWork"].as_u64().unwrap()));assert_eq!(shell.result.unwrap().progress().released_bytes,size_of::<Producer>());assert!(retirement.terminal_is_empty());
 drain_returned(&mut caller,&mut bank,&registry,&snapshots);source.begin_close();for _ in 0..10000{if source.terminal_is_empty(){break}{let g=grant(source.close_demand(4096).unwrap());fx(&mut bank,g,|e|source.close_step(e)).unwrap();}}assert!(source.terminal_is_empty());caller.close(Arc::into_inner(root).unwrap());caller.finish();
 }
 finish(bank);
}

#[test]
fn original_terminal_ticket_shell_waits_for_actual_close_work(){
 let mut bank=bank();
 for original_mode in [false,true]{let mut caller=OriginalLawCaller::new();let d=semio_framework_value::retirement::controlled::controlled_retirement_birth_demand(&7u64).unwrap();let g=grant(d);
 let mut ticket=caller.native(g,|control|{assert!(control.prepare_work(1).unwrap());control.admit_turn_capacity(g.maximum_capacity_bytes).unwrap();control.charge(d.capacity_bytes).unwrap();let mut value=Some(7u64);let(turn,_)=with_effect(&mut bank,g,1<<20,|effect|semio_framework_value::retirement::admit_owned_retirement(&mut value,effect));control.commit_work(turn.work).unwrap();let(owner,p)=turn.result.unwrap().unwrap();(Some(owner),p,u64::try_from(turn.work).unwrap())});
 for _ in 0..1000{if ticket.as_ref().unwrap().terminal_is_empty(){break}let d=semio_framework_value::factory_ticket_demands(ticket.as_ref().unwrap(),4096).unwrap();let g=grant(d);{let turn=close_ticket(&mut caller,&mut ticket,g,None,OriginalLawCaller::WORK,original_mode).unwrap();turn.result.unwrap();};}
 assert!(ticket.as_ref().unwrap().terminal_is_empty());let d=semio_framework_value::factory_ticket_demands(ticket.as_ref().unwrap(),4096).unwrap();let g=grant(d);
 let quote=ticket.as_ref().unwrap().native_header_release().unwrap().work().unwrap();let floor=caller.scope_floor();assert!(close_ticket(&mut caller,&mut ticket,g,Some(floor),floor,original_mode).is_none(),"an unadmitted work quote must open no effect");assert!(ticket.is_some());
 {let turn=close_ticket(&mut caller,&mut ticket,g,Some(quote),OriginalLawCaller::WORK,original_mode).unwrap();assert_eq!(turn.work,1);turn.result.unwrap();};assert!(ticket.is_none());caller.finish();}
 finish(bank);
}
struct RefusingClose{primary:Option<ValueError>,done:bool}
impl ErasedSnapshotRetirement for RefusingClose{
 fn native_header_release(&self)->Option<semio_framework_value::RetirementHeaderRelease>{Some(unsafe{semio_framework_value::RetirementHeaderRelease::native(self,0,0)})}
 fn next_computational_work(&self,_:usize)->Result<u64,ValueError>{Ok(u64::from(!self.done))}
 fn close_step(&mut self,_body:usize,effect:Effect<'_,'_>)->semio_framework_value::OriginalRetirementPoll{type Exit=semio_framework_value::RetirementPollExit;let result=(||->Result<RetainedCloneStep,Exit>{if let Some(primary)=self.primary.take(){std::hint::black_box(1u8);std::hint::black_box(2u8);return Err(match Exit::pay(effect,2){Ok(())=>primary.into(),Err(Exit::Failed(refusal))=>semio_framework_value::OriginalRetirementFailure::from_primary_and_work(primary,refusal.primary().cloned().expect("a refused pay is typed")).into(),Err(pending)=>pending})}self.done=true;Exit::pay(effect,1)?;Ok(RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:1,..Default::default()}))})();Exit::settle(effect,result)}
 fn terminal_is_empty(&self)->bool{self.done}
 fn next_copy_byte_demand(&self)->Result<usize,ValueError>{Ok(0)}
 fn next_capacity_byte_demand(&self,_:usize)->Result<usize,ValueError>{Ok(0)}
 fn next_release_byte_demand(&self)->Result<usize,ValueError>{Ok(0)}
 fn next_depth_demand(&self)->Result<usize,ValueError>{Ok(1)}
}
#[test]
fn original_retirement_preserves_child_and_work_commit_failures(){
 let mut bank=bank();
 let law:serde_json::Value=serde_json::from_str(include_str!("../../../../../../../../🔨️modules/🌱️value/♻️retirement/🎟️tickets/⛽️failure/fixture.json")).unwrap();
 for original_mode in [false,true]{let mut caller=OriginalLawCaller::new();let error=ValueError::new(ValueRefusalKind::InvalidValue,law["primary"].as_str().unwrap().to_owned());let pointer=error.message.as_ptr();let d=RetirementDemand{capacity_bytes:size_of::<RefusingClose>(),depth:1,..Default::default()};let g=grant(d);
 let mut ticket:Option<Box<dyn ErasedSnapshotRetirement>>=caller.native(g,|control|{assert!(control.prepare_work(1).unwrap());control.admit_turn_capacity(g.maximum_capacity_bytes).unwrap();control.charge(d.capacity_bytes).unwrap();let ticket:Box<dyn ErasedSnapshotRetirement>=Box::new(RefusingClose{primary:Some(error),done:false});control.commit_work(1).unwrap();(Some(ticket),RetainedCloneProgress{copied_items:1,retained_capacity_bytes:d.capacity_bytes,..Default::default()},1)});
 let d=semio_framework_value::factory_ticket_demands(ticket.as_ref().unwrap(),4096).unwrap();let g=grant(d);let quoted=ticket.as_ref().unwrap().next_computational_work(4096).unwrap();assert_eq!(quoted,law["quotedWork"].as_u64().unwrap());let failure={let turn=close_ticket(&mut caller,&mut ticket,g,Some(quoted),OriginalLawCaller::WORK,original_mode).unwrap();assert_eq!(turn.work,u128::from(law["actualWork"].as_u64().unwrap()));let commit=caller.refusal.take().expect("an overshooting child leaves its reply handoff on the receipt, so the Work commit reports it");assert_eq!((commit.kind,commit.message.as_ref()),(ValueRefusalKind::WorkLimit,"authoring work commit was refused"));turn.result.unwrap_err()};
 assert_eq!(failure.primary().unwrap().message.as_ptr(),pointer);assert_eq!(failure.work_refusal().unwrap().message,law["workRefusal"].as_str().unwrap());caller.close(failure);
 for _ in 0..32{if ticket.is_none(){break}let d=semio_framework_value::factory_ticket_demands(ticket.as_ref().unwrap(),4096).unwrap();let g=grant(d);{let turn=close_ticket(&mut caller,&mut ticket,g,None,OriginalLawCaller::WORK,original_mode).unwrap();turn.result.unwrap();};}assert!(ticket.is_none());caller.finish();}
 finish(bank);
}
#[test]
fn paged_semantic_projection_places_boxed_output_under_the_original_grant(){
 let mut bank=bank();
 let work:serde_json::Value=serde_json::from_str(include_str!("🧫️fixtures/⛽️work.json")).unwrap();let projection=PagedProjection::<BoxedSnapshot>::default();assert_eq!(projection.birth_work_demand().unwrap(),work["declaredWork"]["projectionBirth"].as_u64().unwrap());assert!(projection.take_work_demand().is_err());let projection=ClonedProjection::<u64>::new(RetainedCloneBirthDemand{capacity_bytes:0,depth:1});assert_eq!(projection.take_work_demand().unwrap(),work["declaredWork"]["retainedCloneTake"].as_u64().unwrap());
 use super::drivers::PagedProjection;
 let law:serde_json::Value=serde_json::from_str(include_str!("🧫️fixtures/📽️projection.json")).unwrap();
 for row in law["cases"].as_array().unwrap(){
  let input=BoxedSnapshot{value:row["value"].as_u64().unwrap()};let d=RetainedCloneSource::<BoxedSnapshot>::owned_constructor_demand::<()>();
  let mut source=admit_source(&mut bank,input);
  let mut projection=PagedProjection::<BoxedSnapshot>::default();{let g=grant(projection.birth_demand());fx(&mut bank,g,|e|projection.begin(e)).unwrap();}
  for turn in 0..1000{let d=projection.demands(source.borrow(),4096,OriginalLawCaller::WORK).unwrap();let g=grant(d);let((step,heap),_)=with_effect(&mut bank,g,1<<20,|e|observe(||projection.advance(source.borrow(),4096,e).unwrap()));assert!(step.progress().fits(g));assert_eq!((heap.requested_bytes,heap.released_bytes),(step.progress().retained_capacity_bytes,step.progress().released_bytes));if matches!(step,RetainedCloneStep::Complete(_)){break}assert!(turn<999)}
  let d=projection.take_demand().unwrap();let g=grant(d);assert_eq!(d.release_bytes,size_of::<BoxedSnapshot>());
  let short=RetainedCloneGrant{maximum_release_bytes:d.release_bytes-1,..g};let((denied,heap),_)=with_effect(&mut bank,short,1<<20,|e|observe(||projection.take(e).unwrap()));assert!(denied.is_none());assert_eq!((heap.requested_bytes,heap.released_bytes),(0,0));assert_eq!(projection.take_demand().unwrap(),d);
  let((result,heap),_)=with_effect(&mut bank,g,1<<20,|e|observe(||projection.take(e).unwrap().unwrap()));let(output,progress)=result;assert!(progress.fits(g));assert_eq!((heap.requested_bytes,heap.released_bytes),(progress.retained_capacity_bytes,progress.released_bytes));assert_eq!(serde_json::json!({"value":output.value}),*row);
  projection.begin_close();for turn in 0..1000{if projection.terminal_is_empty(){break}let g=grant(projection.close_demand(4096).unwrap());let step=settled(fx(&mut bank,g,|e|projection.close_step(e))).result.unwrap();assert!(step.progress().fits(g));assert!(turn<999)}assert!(projection.terminal_is_empty());close_typed(&mut bank,output);
  for turn in 0..1000{if source.terminal_is_empty(){break}let g=RetainedCloneGrant{maximum_copy_bytes:4096,..grant(source.next_close_demand(4096).unwrap())};assert!(settled(fx(&mut bank,g,|e|source.close_step(4096,e))).result.unwrap().progress().fits(g));assert!(turn<999)}assert!(source.terminal_is_empty());
 }
 finish(bank);
}

#[test]
fn retained_replay_projection_pays_nested_copy_and_cancellation() {
 let law:serde_json::Value=serde_json::from_str(include_str!("🧫️fixtures/📦️retained-projection.json")).unwrap();
 let body=law["bodyBytes"].as_u64().unwrap() as usize;
 let maximum=law["maximumTurns"].as_u64().unwrap() as usize;
 let mut bank=bank();
 for row in law["cases"].as_array().unwrap(){
  let input:Vec<String>=serde_json::from_value(row["input"].clone()).unwrap();
  let cancel=row["cancel"].as_bool().unwrap();
  let mut source=admit_source(&mut bank,input);
  let mut projection=ClonedProjection::new(RetainedCloneBirthDemand{capacity_bytes:0,depth:1});
  let g=grant(projection.birth_demand());
  let ((progress,heap),_)=with_effect(&mut bank,g,OriginalLawCaller::WORK,|effect|observe(||projection.begin(effect).unwrap()));
  assert_eq!(heap.requested_bytes,progress.retained_capacity_bytes);
  assert_eq!(heap.released_bytes,progress.released_bytes);
  let mut born=heap.requested_bytes;
  let mut released=heap.released_bytes;
  let mut nested_allocation=false;
  let mut complete=false;
  for _ in 0..maximum {
   let demand=projection.demands(source.borrow(),body,OriginalLawCaller::WORK).unwrap();
   let g=grant(demand);
   if demand.capacity_bytes>0 {
    let denied=RetainedCloneGrant{maximum_capacity_bytes:demand.capacity_bytes-1,..g};
    let ((step,heap),_)=with_effect(&mut bank,denied,OriginalLawCaller::WORK,|effect|observe(||projection.advance(source.borrow(),body,effect).unwrap()));
    assert_eq!(step.progress(),RetainedCloneProgress::default());
    assert_eq!((heap.requested_bytes,heap.released_bytes),(0,0));
    assert_eq!(projection.demands(source.borrow(),body,OriginalLawCaller::WORK).unwrap(),demand);
   }
   let ((step,heap),_)=with_effect(&mut bank,g,OriginalLawCaller::WORK,|effect|observe(||projection.advance(source.borrow(),body,effect).unwrap()));
   let progress=step.progress();
   assert!(progress.fits(g));
   assert_eq!((heap.requested_bytes,heap.released_bytes),(progress.retained_capacity_bytes,progress.released_bytes));
   born+=heap.requested_bytes;
   released+=heap.released_bytes;
   nested_allocation|=heap.requested_bytes>0;
   complete=matches!(step,RetainedCloneStep::Complete(_));
   if complete||cancel&&nested_allocation{break}
  }
  assert!(nested_allocation,"fixture must exercise nested heap allocation");
  if !cancel {
   assert!(complete,"funded retained snapshot completes");
   let g=grant(projection.take_demand().unwrap());
   let ((output,heap),_)=with_effect(&mut bank,g,OriginalLawCaller::WORK,|effect|observe(||projection.take(effect).unwrap().unwrap()));
   let (value,progress)=output;
   assert_eq!((heap.requested_bytes,heap.released_bytes),(progress.retained_capacity_bytes,progress.released_bytes));
   assert_eq!(serde_json::to_value(&value).unwrap(),row["expected"]);
   close_typed(&mut bank,value);
  }
  projection.begin_close();
  for _ in 0..maximum {
   if projection.terminal_is_empty(){break}
   let g=grant(projection.close_demand(body).unwrap());
   let (step,heap)=drive_observed(&mut bank,g,|effect|projection.close_step(effect));
   let progress=step.unwrap().progress();
   assert_eq!((heap.requested_bytes,heap.released_bytes),(progress.retained_capacity_bytes,progress.released_bytes));
   born+=heap.requested_bytes;
   released+=heap.released_bytes;
  }
  assert!(projection.terminal_is_empty());
  if cancel {assert_eq!(born,released,"cancelled projection releases all of its original allocations")}
  assert_eq!(serde_json::to_value(source.borrow().get()).unwrap(),row["input"]);
  for _ in 0..maximum {
   if source.terminal_is_empty(){break}
   let g=grant(source.next_close_demand(body).unwrap());
   settled(fx(&mut bank,g,|effect|source.close_step(body,effect))).result.unwrap();
  }
  assert!(source.terminal_is_empty());
 }
 finish(bank);
}

#[test]
fn original_history_source_birth_keeps_original_frame_through_zero_work_and_funded_publication(){
 use semio_framework_value_native_owned::native_decoding::{NativeReceivingEffect,NativeReceivingEffectPhase};
 use semio_os_spr::history::{OriginalHistorySource,HistoryLog};
 let law:serde_json::Value=serde_json::from_str(include_str!("../../../../../📡️spr/📜️history/🧪️tests/🔬️unit/history-source-birth.json")).unwrap();
 let mut caller=OriginalLawCaller::new();let mut input=Some(HistoryLog::default());let mut output=None;let mut frame=NativeReceivingEffect::<ValueError>::default();let demand=OriginalHistorySource::birth_demand();let admission=semio_framework_value::retirement::arc_custody::original::SharedOriginalStorage::<HistoryLog>::source_admission_demand().unwrap();assert_eq!(demand.copy_bytes,admission.copy_bytes+2*size_of::<OriginalHistorySource>());assert_eq!(demand.capacity_bytes,admission.capacity_bytes);assert_eq!(OriginalHistorySource::birth_work_demand(),law["quoteWork"].as_u64().unwrap());let g=grant(demand);
 let(_,positive)=semio_framework_trace::observe_heap_allocations_on_this_thread(||{let bytes=Vec::<u8>::with_capacity(73);std::hint::black_box(&bytes);drop(bytes)});assert_eq!(positive.requested_bytes,73);assert_eq!(positive.released_bytes,73);
 for denied in [RetainedCloneGrant{maximum_copy_bytes:0,..g}]{
  caller.native_scope(denied,OriginalLawCaller::STARVED,true,|native|{let turn=OriginalHistorySource::admit(&mut input,&mut output,&mut frame,native).unwrap();let refusal=turn.result.as_ref().err().and_then(|failure|failure.receiving.quote_refusal.as_ref()).expect("denied copy refuses at the quote before admit");assert_eq!(refusal.kind,ValueRefusalKind::OwnershipLimit);assert_eq!(turn.work,0);assert_eq!(turn.progress,Default::default());((),turn.progress,u64::try_from(turn.work).unwrap())});
  assert!(input.is_some()&&output.is_none());assert_eq!(frame.phase(),NativeReceivingEffectPhase::Empty);
 }
 let failure=caller.native_work(g,law["quoteWork"].as_u64().unwrap(),|native|{
  let before=native.owned_bytes();let(turn,refused)=semio_framework_trace_memory_testing::refuse_one_allocation_on_this_thread(||OriginalHistorySource::admit(&mut input,&mut output,&mut frame,native));assert_eq!(refused,1);
  let turn=turn.unwrap();assert_eq!(turn.work,u128::from(law["refusedWork"].as_u64().unwrap()));let failure=turn.result.unwrap_err();assert_eq!(failure.child.as_ref().unwrap().kind,ValueRefusalKind::AllocationFailed);let allocation=failure.receiving.native_allocation.as_ref().unwrap();assert_eq!(allocation.actual,Some(0));assert!(allocation.admitted);assert_eq!(native.owned_bytes()-before,demand.capacity_bytes);assert_eq!(turn.progress.retained_capacity_bytes,0);assert_eq!(turn.progress.released_bytes,0);assert_eq!(turn.progress.copied_bytes,size_of::<Option<usize>>());(failure,turn.progress,u64::try_from(turn.work).unwrap())
 });
 assert!(input.is_some()&&output.is_none());assert_eq!(frame.phase(),NativeReceivingEffectPhase::Empty);caller.close(failure);
 caller.native_work(g,law["quoteWork"].as_u64().unwrap(),|native|{let turn=OriginalHistorySource::admit(&mut input,&mut output,&mut frame,native).unwrap();assert!(turn.result.unwrap());assert_eq!(turn.work,u128::from(law["quoteWork"].as_u64().unwrap()));assert_eq!(turn.progress.retained_capacity_bytes,demand.capacity_bytes);((),turn.progress,u64::try_from(turn.work).unwrap())});
 assert!(input.is_none()&&output.is_some());assert_eq!(frame.phase(),NativeReceivingEffectPhase::Empty);
 let mut source=output.take().unwrap();let d=RetirementDemand{copy_bytes:2*size_of::<HistoryLog>()+size_of::<Option<semio_framework_value::retirement::arc_custody::original::SharedOriginalStorage<HistoryLog>>>(),release_bytes:semio_framework_value::retirement::arc_custody::original::SharedOriginalStorage::<HistoryLog>::allocation_bytes(),depth:1,..Default::default()};let g=grant(d);
 caller.native(g,|native|{assert!(native.prepare_work(1).unwrap());let turn=source.take_history(&mut input,native);native.commit_work(turn.work).unwrap();assert!(turn.receipt_refusal.is_none());assert!(turn.result.unwrap().unwrap());((),turn.progress,u64::try_from(turn.work).unwrap())});
 assert!(source.terminal_is_empty());caller.close(input.take().unwrap());caller.finish();
}

#[test]
fn returned_arc_lease_quote_equals_receipt_and_a_short_axis_admits_nothing(){
 let mut bank=bank();let mut caller=OriginalLawCaller::new();
 let registry=SnapshotReadRegistryHandle::new();
 let mut lease=registry.try_issue(Arc::new(7u64)).unwrap_or_else(|_|panic!("original read registry"));assert!(lease.return_now());drop(lease);assert!(registry.has_returned());
 let quote=registry.returned_admission_demands::<u64>(|_|semio_framework_value_snapshot_read::arc_lease_admission_demand::<u64>()).unwrap();
 assert!(quote.copy_bytes>0&&quote.capacity_bytes>0);
 let admit=|bank:&mut EffectBank,g:RetainedCloneGrant|{let(turn,heap)=observe(||fx(bank,g,|e|registry.try_admit_one_returned::<u64,_>(e,|root,e|semio_framework_value_snapshot_read::admit_arc_lease(root,e))));let(owner,progress)=turn.result.ok().expect("returned admission");(owner,progress,heap)};
 for axis in 0..3{let mut denied=grant(quote);match axis{0=>denied.maximum_items=0,1=>denied.maximum_copy_bytes-=1,_=>denied.maximum_capacity_bytes-=1}let(owner,progress,heap)=admit(&mut bank,denied);assert!(owner.is_none());assert_eq!(progress,RetainedCloneProgress::default());assert_eq!((heap.requested_bytes,heap.released_bytes),(0,0));}
 let(owner,progress,heap)=admit(&mut bank,grant(quote));
 assert_eq!((progress.copied_items,progress.copied_bytes,progress.retained_capacity_bytes,progress.released_bytes),(1,quote.copy_bytes,quote.capacity_bytes,0));
 assert_eq!((heap.requested_bytes,heap.released_bytes),(quote.capacity_bytes,0));
 let mut active=owner;for _ in 0..10000{if active.is_none(){break}close_active(&mut caller,&mut active);}
 assert!(active.is_none());caller.finish();
 finish(bank);
}

/// 🎚️ A probe opens at most [`PROBE_CEILING_CAP`] units whatever the turn holds (the browser shard grants 50,000,000), still starts at the turn's own remaining fuel when that is smaller, and never opens below the floor.
#[test]
fn the_probe_ceiling_never_reserves_a_whole_shard_turn() {
    assert_eq!(probe_ceiling(Some(50_000_000-5)),PROBE_CEILING_CAP);
    assert_eq!(probe_ceiling(Some(u64::MAX)),PROBE_CEILING_CAP);
    assert_eq!(probe_ceiling(None),PROBE_CEILING_CAP);
    assert_eq!(probe_ceiling(Some(1_044_891)),1_044_890);
    assert_eq!(probe_ceiling(Some(4_096)),4_095);
    assert_eq!(probe_ceiling(Some(0)),PROBE_CEILING_FLOOR);
    assert_eq!(probe_ceiling(Some(3)),PROBE_CEILING_FLOOR);
}

#[test]
fn post_custody_completes_each_ready_projection_in_its_original_work_action() {
 let law:serde_json::Value=serde_json::from_str(include_str!("../../🧪️tests/🧫️fixtures/👁️post-turns.json")).unwrap();
 let mut caller=OriginalLawCaller::new();let mut custody=PostCustody::<u64>::default();let mut post=Some(law["value"].as_u64().unwrap());let limit=law["maximumTurns"].as_u64().unwrap();
 let mut turn=|want,quote:(RetirementDemand,u64),custody:&mut PostCustody<u64>,post:&mut Option<u64>|{
  let g=grant(quote.0);caller.native(g,|control|{
   let(result,work)=custody.run_native(want,4096,post,g,control).unwrap();
   let p=result.unwrap_or_default();(result.is_some(),p,u64::try_from(work).unwrap())
  })
 };
 for index in 0..limit{if custody.captured()&&!custody.pending_receiving_recovery(){break}assert!(index+1<limit,"post capture did not settle");let quote=(custody.capture_due().unwrap(),1);turn(PostWant::Capture,quote,&mut custody,&mut post);}
 assert!(custody.captured());assert!(post.is_none());
 for mode in [PagedOneItemPostMode::Original,PagedOneItemPostMode::Mutable]{
  for index in 0..limit{let Some(quote)=custody.due(mode,4096).unwrap() else{break};assert!(index+1<limit,"post preparation did not settle");let drive=custody.projection_drive_required(mode).unwrap();let settled=turn(PostWant::Edit(mode),quote,&mut custody,&mut post);if drive&&!custody.projection_drive_required(mode).unwrap(){assert!(settled||custody.pending_receiving_recovery(),"a completed projection retains its original receipt until settlement");}}
  assert_eq!(*custody.read(mode).unwrap().get(),law["value"].as_u64().unwrap());
 }
 for index in 0..limit{if custody.terminal_is_empty(){break}assert!(index+1<limit,"post custody did not close");let quote=custody.closing_quote(4096).unwrap();turn(PostWant::Close,quote,&mut custody,&mut post);}
 assert!(custody.terminal_is_empty());assert_eq!(post,Some(law["value"].as_u64().unwrap()));drop(turn);caller.finish();
}
