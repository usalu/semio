//! 🧪️ Original ephemeral request custody survives each denied birth and cancellation prefix.
use super::*;
use semio_framework_job::{Generation,OperationId,OriginalJobDecodeOwner,OriginalJobFixtureCaller,OriginalTurnFailure};
use store::ArtifactEphemeralOneItemPreparation;
use store::os_store::one_item::ArtifactStoreOneItemGrant as OneItemGrant;
#[derive(semio_framework_value::FactoryPayloadRetirement)]
struct Unavailable;
impl ArtifactReplayPreparationFactory<bool,bool> for Unavailable{
 fn preparation_birth_demand(&self)->RetirementDemand{Default::default()}
 fn begin(&self,request:ArtifactReplayPreparationRequest<bool,bool>,_:RetainedCloneGrant)->Result<(Box<dyn semio_os_store_replay_operation::ArtifactReplayPreparation<bool,bool>>,RetainedCloneProgress),(ValueError,ArtifactReplayPreparationRequest<bool,bool>)>{Err((ValueError::literal(ValueRefusalKind::UnsupportedOwner,"fixture has no semantic producer"),request))}
}
fn grant(d:RetirementDemand)->RetainedCloneGrant{RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:d.copy_bytes,maximum_capacity_bytes:d.capacity_bytes,maximum_release_bytes:d.release_bytes,maximum_depth:d.depth.max(1)}}
fn closing(d:RetirementDemand)->RetainedCloneGrant{RetainedCloneGrant{maximum_copy_bytes:d.copy_bytes.max(4096),maximum_items:2,maximum_depth:d.depth.max(1)+2,maximum_capacity_bytes:d.capacity_bytes+4096,maximum_release_bytes:d.release_bytes+4096,..grant(d)}}
fn close_clock()->Option<u64>{Some(1)}
fn close_turn(caller:&mut OriginalJobFixtureCaller,decoder:&mut OriginalJobDecodeOwner,owner:&mut Preparation<bool,bool>,g:RetainedCloneGrant,controlled:bool)->(Result<RetainedCloneStep,String>,(usize,usize)){
 caller.retirement_turn_with_decoder(g,decoder,|cx|{
  let issued=cx.retained_grant();let body=issued.maximum_copy_bytes;
  let(outcome,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||cx.with_original_effect(issued,|same,effect|{if controlled{same.with_native_retirement(|control|Ok(owner.close_step_controlled(body,effect,control)))}else{Ok(owner.close_step(body,effect))}}));
  let Some((poll,performed))=outcome.map_err(OriginalTurnFailure::from)? else{return Ok((Ok(RetainedCloneStep::Progress(Default::default())),(0,0)))};
  cx.consume_fuel(u64::try_from(performed).unwrap_or(u64::MAX));
  let poll=match poll{Ok(poll)=>poll,Err(error)=>return Ok((Err(format!("{error:?}")),(heap.requested_bytes,heap.released_bytes)))};
  let step=match poll{semio_framework_value::RetainedWorkPoll::Complete(turn)=>turn.result.map_err(|error|format!("{error:?}")),semio_framework_value::RetainedWorkPoll::Pending{..}=>Ok(RetainedCloneStep::Progress(Default::default()))};
  Ok((step,(heap.requested_bytes,heap.released_bytes)))
 }).unwrap()
}
#[test]
fn ephemeral_original_request_denials_and_cancellation_preserve_exact_custody(){
 ephemeral_custody(closing)
}
/// 🎯️ A close grant equal to its quote moves every close ticket.
#[test]
fn ephemeral_original_close_at_its_exact_quote_closes_the_prefix(){
 ephemeral_custody(grant)
}
fn ephemeral_custody(closing:fn(RetirementDemand)->RetainedCloneGrant){
 let law:serde_json::Value=serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).unwrap();
 let stock=RetainedCloneGrant{maximum_items:1000000,maximum_copy_bytes:4194304,maximum_capacity_bytes:4194304,maximum_release_bytes:4194304,maximum_depth:128};
 let factory=Factory{snapshots:Arc::new(semio_framework_value_factory::OwnedValueRetirementFactory::<bool>::default()),mutations:Arc::new(semio_framework_value_factory::OwnedValueRetirementFactory::<bool>::default()),semantics:Arc::new(Unavailable)};
 for cut in law["cancelBeforeStages"].as_array().unwrap(){
  let registry=semio_framework_value_snapshot_read::SnapshotReadRegistryHandle::new();let root=Arc::new(law["source"].as_bool().unwrap());let lease=registry.try_issue(Arc::clone(&root)).unwrap();let pointer=Arc::as_ptr(&root);
  let request=store::ArtifactEphemeralOneItemPreparationRequest{operation:semio_framework_job::OperationId(7),generation:semio_framework_job::Generation(11),base:store::ArtifactEphemeralBaseRead(store::ArtifactEphemeralBaseOwner::TransientRead(SnapshotRead::new(root,lease))),mutation:true};
  let mut owner=factory.construct(request).map_err(|_|()).unwrap();
  let mut caller=OriginalJobFixtureCaller::admit(OperationId(7),Generation(11),stock,close_clock,600000000,1000000);let mut decoder=caller.admitted_decoder();
  for _ in 0..cut.as_u64().unwrap(){
   let d=owner.demands(4096).unwrap();let funded=grant(d);let mut receiving=None;
   caller.turn_with_decoder(stock,&mut decoder,|cx|{
    let ran=cx.with_native_receiving(&mut receiving,|native,_|{
     for axis in law["deniedAxes"].as_array().unwrap(){let mut denied=funded;match axis.as_str().unwrap(){"items"=>denied.maximum_items=0,"copyBytes" if d.copy_bytes>0=>denied.maximum_copy_bytes-=1,"capacityBytes" if d.capacity_bytes>0=>denied.maximum_capacity_bytes-=1,"depth"=>denied.maximum_depth=0,_=>continue};let before=owner.phase;let(step,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||owner.advance(OneItemGrant::from_retained(denied),native).unwrap());assert_eq!(step.ownership_progress(),Default::default());assert_eq!(owner.phase,before);assert_eq!((heap.requested_bytes,heap.released_bytes),(0,0));}
     let(step,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||owner.advance(OneItemGrant::from_retained(funded),native).unwrap());let receipt=step.ownership_progress();assert!(receipt.fits(funded));assert_eq!((heap.requested_bytes,heap.released_bytes),(receipt.retained_capacity_bytes,receipt.released_bytes));
     Ok(())
    })?;
    assert!(ran,"the original receiving scope was admitted");Ok(())
   }).unwrap();
  }
  assert_eq!(owner.base.as_ref().unwrap().get()as*const bool,pointer);assert_eq!(serde_json::to_value(owner.base.as_ref().unwrap().get()).unwrap(),law["source"]);
  drop(registry);
  owner.begin_close();
  if owner.original.is_some(){
   let d=owner.close_demand(4096).unwrap();let before=owner.phase;
   let(missing,heap)=close_turn(&mut caller,&mut decoder,&mut owner,closing(d),false);assert!(missing.unwrap_err().contains(law["missingControl"].as_str().unwrap()));assert_eq!(owner.phase,before);assert_eq!((heap.0,heap.1),(0,0));
   let mut foreign=caller.admitted_decoder();let mut spent=None;caller.turn_with_decoder(stock,&mut foreign,|cx|{assert!(cx.with_native_receiving(&mut spent,|_,_|Ok(()))?);Ok(())}).unwrap();
   let(refused,heap)=close_turn(&mut caller,&mut foreign,&mut owner,closing(d),true);assert!(refused.unwrap_err().contains(law["foreignControl"].as_str().unwrap()));assert_eq!(owner.phase,before);assert_eq!((heap.0,heap.1),(0,0));
   while !foreign.terminal_is_empty(){caller.turn(stock,|cx|{foreign.close_on_source(cx)?;Ok(())}).unwrap();}
  }
  for turn in 0..100000{
   if owner.empty(){break;}assert!(turn<99999,"original ephemeral prefix failed to close");let d=owner.close_demand(4096).unwrap();let g=closing(d);
   let controlled=owner.requires_original_control();let(step,heap)=close_turn(&mut caller,&mut decoder,&mut owner,g,controlled);let step=step.unwrap();assert!(step.progress().fits(g));assert_eq!(heap,(step.progress().retained_capacity_bytes,step.progress().released_bytes));
   if law["completeRequiresEmpty"].as_bool().unwrap()&&matches!(step,RetainedCloneStep::Complete(_)){assert!(owner.empty(),"ephemeral preparation completed on close turn {turn} with retained owners after {cut} advance turns");}
  }
  assert_eq!(owner.empty(),law["terminal"].as_bool().unwrap());let controlled=owner.requires_original_control();let(step,heap)=close_turn(&mut caller,&mut decoder,&mut owner,closing(Default::default()),controlled);assert!(matches!(step.unwrap(),RetainedCloneStep::Complete(_)));assert_eq!(heap,(0,0));let(_,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||drop(owner));assert_eq!((heap.requested_bytes,heap.released_bytes),(0,0));
  while !decoder.terminal_is_empty(){caller.turn(stock,|cx|{decoder.close_on_source(cx)?;Ok(())}).unwrap();}
  caller.retire(stock);
 }
}

struct Receiving{closing:bool,recovered:bool}
impl semio_os_store_replay_operation::ArtifactReplayPreparation<bool,bool> for Receiving{
 fn advance_demands(&self,_:usize,_:u64)->Result<RetirementDemand,ValueError>{Ok(RetirementDemand{depth:1,..Default::default()})}
 fn last_turn_work(&self)->u64{0}
 fn advance(&mut self,_:usize,_:OneItemGrant,_:&mut semio_framework_value_native_owned::native_decoding::NativeDecodeControl<'_>)->Result<semio_os_store_replay_operation::ArtifactReplayPreparationStep,semio_framework_value::OriginalRetirementFailure>{Ok(semio_os_store_replay_operation::ArtifactReplayPreparationStep::Blocked)}
 fn pending_receiving_recovery(&self)->bool{self.closing&&!self.recovered}
 fn pending_receiving_demand(&self)->Option<RetirementDemand>{Some(RetirementDemand{depth:1,..Default::default()})}
 fn recover_receiving(&mut self,_:usize,_:&mut semio_framework_value_native_decoding_loan::NativeRetirementDecodeControl<'_,'_>)->semio_framework_value::RetainedWorkOutcome<RetainedCloneProgress,semio_framework_value::OriginalRetirementFailure>{self.recovered=true;semio_framework_value::RetainedWorkOutcome{result:Ok(Default::default()),work:0}}
 fn take_prepared(&mut self)->Option<semio_os_store_replay_operation::ArtifactReplayPrepared<bool,bool>>{None}
 fn cancel(&mut self){}
 fn begin_close(&mut self){self.closing=true;}
 fn close_demands(&self,_:usize)->Result<RetirementDemand,ValueError>{Ok(RetirementDemand{depth:1,..Default::default()})}
 fn close_work_demand(&self,_:usize)->Result<u64,ValueError>{Ok(0)}
 fn next_close_copy_byte_demand(&self)->Result<usize,ValueError>{Ok(0)}
 fn next_close_capacity_byte_demand(&self,_:usize)->Result<usize,ValueError>{Ok(0)}
 fn next_close_release_byte_demand(&self)->Result<usize,ValueError>{Ok(0)}
 fn next_close_depth_demand(&self)->Result<usize,ValueError>{Ok(1)}
 fn close_step(&mut self,effect:&mut semio_framework_value::RetainedAllocationEffect<'_>,_:&mut dyn OriginalRetirementControl)->semio_framework_value::OriginalRetirementPoll{semio_framework_value::RetirementPollExit::settle(effect,Ok(RetainedCloneStep::Complete(Default::default())))}
 fn terminal_is_empty(&self)->bool{self.closing&&self.recovered}
}
/// 🛟️ LAW: an ephemeral preparation whose semantic producer retains a native receiving frame names it, refuses the plain
/// close while it is pending and closes clean once the frame recovered on the caller's decoder, for both ephemeral bases.
#[test]
fn a_close_recovers_the_retained_receiving_frame_of_an_ephemeral_preparation(){
 let law:serde_json::Value=serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).unwrap();
 let stock=RetainedCloneGrant{maximum_items:1000000,maximum_copy_bytes:4194304,maximum_capacity_bytes:4194304,maximum_release_bytes:4194304,maximum_depth:128};
 let factory=Factory{snapshots:Arc::new(semio_framework_value_factory::OwnedValueRetirementFactory::<bool>::default()),mutations:Arc::new(semio_framework_value_factory::OwnedValueRetirementFactory::<bool>::default()),semantics:Arc::new(Unavailable)};
 for presence in [false,true]{
  let registry=semio_framework_value_snapshot_read::SnapshotReadRegistryHandle::new();let root=Arc::new(law["source"].as_bool().unwrap());let lease=registry.try_issue(Arc::clone(&root)).unwrap();let read=SnapshotRead::new(root,lease);
  let base=store::ArtifactEphemeralBaseRead(if presence{store::ArtifactEphemeralBaseOwner::Presence(read)}else{store::ArtifactEphemeralBaseOwner::TransientRead(read)});
  let mut owner=factory.construct(store::ArtifactEphemeralOneItemPreparationRequest{operation:semio_framework_job::OperationId(7),generation:semio_framework_job::Generation(11),base,mutation:true}).map_err(|_|()).unwrap();
  let task=ArtifactReplayPreparationTask::new(owner.context,Box::new(Receiving{closing:false,recovered:false}));
  owner.native=ManuallyDrop::new(Some(ArtifactDerivedOperation{last_work:0,base:ManuallyDrop::new(None),producer:ManuallyDrop::new(None),registry:None,context:owner.context,failed_read:ManuallyDrop::new(None),failed_input:ManuallyDrop::new(None),registry_close:ManuallyDrop::new(None),mode:ArtifactDerivedOperationMode::Provisional,policy:protocol::MergePolicy::default(),task:ManuallyDrop::new(Some(task)),task_close:ManuallyDrop::new(None),prepared:ManuallyDrop::new(None),mutation:ManuallyDrop::new(None),retirement:ManuallyDrop::new(None),snapshots:ManuallyDrop::new(None),mutations:ManuallyDrop::new(None),factory_pending:Default::default(),factory_close:None,message:0,accepted:true,ready:false,finished:false,closing:false,progress:Default::default()}));
  let mut caller=OriginalJobFixtureCaller::admit(OperationId(7),Generation(11),stock,close_clock,600000000,1000000);let mut decoder=caller.admitted_decoder();
  drop(registry);
  let mut opened=None;caller.turn_with_decoder(stock,&mut decoder,|cx|{assert!(cx.with_native_receiving(&mut opened,|_,_|Ok(()))?);Ok(())}).unwrap();
  owner.begin_close();
  assert!(!owner.has_pending_receiving_recovery());
  let d=owner.close_demand(4096).unwrap();let(retired,_)=close_turn(&mut caller,&mut decoder,&mut owner,closing(d),true);retired.unwrap();
  assert!(owner.has_pending_receiving_recovery(),"the retiring producer names its receiving frame");
  let d=owner.close_demand(4096).unwrap();let(refused,_)=close_turn(&mut caller,&mut decoder,&mut owner,closing(d),true);
  assert!(refused.unwrap_err().contains(law["pendingReceiving"].as_str().unwrap()));
  let demand=owner.pending_receiving_demand().unwrap();
  let recovered=(0..16).any(|_|caller.retirement_turn_with_decoder(stock,&mut decoder,|cx|{
   let mut received=None;
   let ran=cx.with_original_retirement(|cx|cx.with_native_retirement_receiving_value(&mut received,semio_framework_job::StepContext::native_retirement_quote(demand,1),|native,grant,_|{let turn=owner.finish_receiving_recovery(grant.maximum_copy_bytes,native);Ok(turn.result.map(|_|()))}))?;
   if !ran{return Ok(false)}
   let outcome=received.expect("an admitted recovery posts its outcome");
   assert!(outcome.source_refusal.is_none(),"{}",outcome.message());
   assert!(outcome.call.is_ok_and(|child|child.is_ok()));
   Ok(true)
  }).unwrap());
  assert!(recovered,"the retained frame was never admitted for recovery");
  assert!(!owner.has_pending_receiving_recovery());
  for turn in 0..100000{
   if owner.empty(){break;}assert!(turn<99999,"the recovered preparation failed to close");let d=owner.close_demand(4096).unwrap();
   let controlled=owner.native.is_some();let(step,_)=close_turn(&mut caller,&mut decoder,&mut owner,closing(d),controlled);step.unwrap();
  }
  drop(owner);
  while !decoder.terminal_is_empty(){caller.turn(stock,|cx|{decoder.close_on_source(cx)?;Ok(())}).unwrap();}
  caller.retire(stock);
 }
}
