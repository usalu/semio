//! 🫴️ Text Pack fields receive under one original caller; no destination or cancellation cursor is replaced.
use semio_s_artifact_stdio_semio_text_model::schema::snapshot::{SemioTextSnapshot,SemioTextRun,SemioTextMark,SemioTextMarkKind};
use semio_os_kernel::{os_store::OriginalSnapshotRecordReceiving,PackLimits};
use pack::snapshot::ArtifactPack;
use semio_framework_job::{OriginalJobFixtureCaller,OriginalJobDecodeOwner,OriginalNativeReceivingOutcome,OperationId,Generation,StepContext,OriginalTurnFailure,close_original_effect_step,receive_original_receiving_work};
use semio_framework_value::{OriginalRetirementFailure,OriginalRetirementPoll,RetainedCloneGrant,RetainedCloneProgress,RetainedCloneStep,RetainedWorkOutcome,RetainedWorkPoll,RetirementDemand,RetireOwned,ValueError,ValueRefusalKind,retained_clone::retained_clone_grant_admits};
use semio_framework_value_native_owned::{NativeAllocationIdentity,native_decoding::{NativeDecodeControl,OriginalReceivingPrimary}};
use semio_framework_dsl_record::receiving::OwnedSlot;
use std::cell::RefCell;

type Receiver=OriginalSnapshotRecordReceiving<SemioTextSnapshot>;
type Identity=RefCell<Option<(NativeAllocationIdentity,Option<u64>)>>;
fn stock()->RetainedCloneGrant{RetainedCloneGrant{maximum_items:100000,maximum_copy_bytes:64<<20,maximum_capacity_bytes:64<<20,maximum_release_bytes:64<<20,maximum_depth:128}}
fn phase()->RetainedCloneGrant{RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:4096,maximum_capacity_bytes:4096,maximum_release_bytes:4096,maximum_depth:128}}
fn quantum()->RetainedCloneGrant{RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:1<<16,maximum_capacity_bytes:1<<20,maximum_release_bytes:1<<20,maximum_depth:128}}
fn caller()->OriginalJobFixtureCaller{OriginalJobFixtureCaller::admit(OperationId(87),Generation(4),stock(),||Some(0),u64::MAX,1000000)}
fn fixture()->serde_json::Value{serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).unwrap()}
fn input()->(Vec<u8>,serde_json::Value){
 let expected=fixture()["snapshot"].clone();
 let runs=expected["runs"].as_array().unwrap().iter().map(|run|SemioTextRun{
  language:run["language"].as_str().unwrap().into(),content:run["content"].as_str().unwrap().into(),
  marks:run["marks"].as_array().unwrap().iter().map(|mark|SemioTextMark{kind:match mark["kind"].as_str().unwrap(){"bold"=>SemioTextMarkKind::Bold,"italic"=>SemioTextMarkKind::Italic,"code"=>SemioTextMarkKind::Code,"link"=>SemioTextMarkKind::Link,_=>unreachable!()},href:mark["href"].as_str().unwrap().into()}).collect()
 }).collect();
 let snapshot=SemioTextSnapshot{schema:expected["schema"].as_str().unwrap().into(),runs};
 (snapshot.encode_pack(),expected)
}
fn receiving<R>(cx:&mut StepContext<'_>,identity:&Identity,run:impl FnOnce(&mut NativeDecodeControl<'_>,RetainedCloneGrant,u64)->Result<Option<(R,RetainedCloneProgress)>,OriginalReceivingPrimary>)->Result<Option<R>,OriginalTurnFailure>{
 let mut scope:Option<OriginalNativeReceivingOutcome>=None;let mut ran=None;let mut work=0;
 let opened=cx.with_native_receiving_work(&mut scope,RetirementDemand::default(),|native,grant,units|{
  let actual=(native.ledger_identity(),native.retirement_recipient_identity());assert!(actual.1.is_some());
  let previous=identity.borrow_mut().get_or_insert_with(||actual.clone()).clone();assert_eq!(actual,previous);
  let before=native.actual_work();ran=Some(run(native,grant,units));work=u64::try_from(native.actual_work().saturating_sub(before)).unwrap();Ok(())
 })?;
 if !opened{assert!(ran.is_none());return Ok(None)}
 let(output,result)=match ran.expect("opened receiving scope ran its callback"){Ok(Some((output,progress)))=>(Some(output),Ok(RetainedCloneStep::Progress(progress))),Ok(None)=>(None,Ok(RetainedCloneStep::Progress(Default::default()))),Err(primary)=>(None,Err(primary))};
 let receipt=receive_original_receiving_work(cx,RetainedWorkOutcome{result,work:0});
 let fuel=cx.fuel_remaining();cx.consume_fuel(work);assert_eq!(fuel-cx.fuel_remaining(),work);
 receipt?;
 let scope=scope.expect("opened receiving scope reports its outcome");
 if scope.is_refused(){return Err(ValueError::literal(ValueRefusalKind::InvalidValue,"original Text receiving scope refused").with_retained_progress(scope.retained_progress()).into())}
 Ok(output)
}
fn measured<R>(caller:&mut OriginalJobFixtureCaller,decoder:&mut OriginalJobDecodeOwner,grant:RetainedCloneGrant,run:impl FnOnce(&mut StepContext<'_>)->Result<R,OriginalTurnFailure>)->R{
 let original=caller.stock();
 let(value,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||caller.turn_with_decoder(grant,decoder,run));
 let receipt=caller.receipt();assert_eq!((heap.requested_bytes,heap.released_bytes),(receipt.retained_capacity_bytes,receipt.released_bytes));
 assert_eq!(caller.stock(),original);assert!(caller.cumulative_receipt().fits(stock()));value.unwrap()
}
fn admit(caller:&mut OriginalJobFixtureCaller,decoder:&mut OriginalJobDecodeOwner,identity:&Identity,source:&[u8])->Receiver{
 for _ in 0..64{
  let admitted=measured(caller,decoder,quantum(),|cx|receiving(cx,identity,|native,_,_|Ok(Receiver::admit(source,"stdio.semio.text",PackLimits::default(),&*native,phase())?)));
  if let Some(owner)=admitted{return owner}
 }
 panic!("original Text receiver admitted")
}
fn advance(caller:&mut OriginalJobFixtureCaller,decoder:&mut OriginalJobDecodeOwner,identity:&Identity,source:&[u8],owner:&mut Receiver,denied:Option<usize>)->RetainedCloneProgress{
 for _ in 0..64{
  let progress=measured(caller,decoder,quantum(),|cx|receiving(cx,identity,|native,_,units|{
   let demand=owner.demands(source,4096)?;assert!(retained_clone_grant_admits(phase(),demand));
   let mut issued=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:demand.copy_bytes,maximum_capacity_bytes:demand.capacity_bytes,maximum_release_bytes:demand.release_bytes,maximum_depth:demand.depth};
   match denied{None=>{},Some(0)=>issued.maximum_items=0,Some(1)=>issued.maximum_copy_bytes=0,Some(2)=>issued.maximum_capacity_bytes=0,Some(3)=>issued.maximum_release_bytes=0,Some(4)=>issued.maximum_depth=0,Some(_)=>unreachable!()}
   let mut turn=None;
   native.with_allocated_effect(demand,units/2,|native,effect|{turn=Some(owner.step(source,native,4096,&mut effect.nested(issued)));})?;
   let Some(turn)=turn else{return Ok(None)};let progress=turn.result?;Ok(Some((progress,progress)))
  }));
  if let Some(progress)=progress{return progress}
 }
 panic!("funded receiving turn reaches the original receiver")
}
fn stepped(poll:OriginalRetirementPoll<RetainedCloneProgress>)->OriginalRetirementPoll{match poll{RetainedWorkPoll::Pending{work}=>RetainedWorkPoll::Pending{work},RetainedWorkPoll::Complete(turn)=>RetainedWorkPoll::Complete(RetainedWorkOutcome{result:turn.result.map(RetainedCloneStep::Progress),work:turn.work})}}
fn close_slot<T:RetireOwned>(caller:&mut OriginalJobFixtureCaller,decoder:&mut OriginalJobDecodeOwner,slot:&mut OwnedSlot<T>){
 let mut turns=0;
 while !slot.terminal_is_empty(){
  let demand=slot.close_demands(4096).unwrap();
  if demand.release_bytes>0{let mut denied=phase();denied.maximum_release_bytes=0;let refused=measured(caller,decoder,denied,|cx|cx.with_original_retirement(|cx|close_original_effect_step::<OriginalRetirementFailure>(cx,demand,|effect|stepped(slot.close_step(effect)))));assert_eq!(refused.progress(),RetainedCloneProgress::default());assert_eq!(slot.close_demands(4096).unwrap(),demand);}
  measured(caller,decoder,phase(),|cx|cx.with_original_retirement(|cx|close_original_effect_step::<OriginalRetirementFailure>(cx,demand,|effect|stepped(slot.close_step(effect)))));
  turns+=1;assert!(turns<100000);
 }
}
fn close_receiver(caller:&mut OriginalJobFixtureCaller,decoder:&mut OriginalJobDecodeOwner,owner:&mut Receiver){
 let mut turns=0;
 while !owner.terminal_is_empty(){
  let demand=owner.close_demands(4096).unwrap();
  measured(caller,decoder,phase(),|cx|cx.with_original_retirement(|cx|close_original_effect_step::<OriginalRetirementFailure>(cx,demand,|effect|owner.close_poll(4096,effect))));
  turns+=1;assert!(turns<100000);
 }
}
fn finish(mut caller:OriginalJobFixtureCaller,mut decoder:OriginalJobDecodeOwner){
 let mut turns=0;
 while !decoder.terminal_is_empty(){
  let grant=RetainedCloneGrant{maximum_items:4,..quantum()};
  let (result,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||caller.turn(grant,|cx|cx.with_original_retirement(|cx|{decoder.close_on_source(cx)?;Ok(())})));
  result.unwrap();let receipt=caller.receipt();assert_eq!((heap.requested_bytes,heap.released_bytes),(receipt.retained_capacity_bytes,receipt.released_bytes));
  turns+=1;assert!(turns<100000);
 }
 caller.retire(phase());
}
#[test]
fn original_text_pack_receives_all_nested_fields_with_exact_original_receipts(){
 let(source,expected)=input();let pointer=source.as_ptr();let extent=source.len();
 let mut original=caller();let mut decoder=OriginalJobDecodeOwner::empty();let identity=Identity::new(None);
 let mut owner=admit(&mut original,&mut decoder,&identity,&source);let mut turns=0;
 while !owner.is_ready(){advance(&mut original,&mut decoder,&identity,&source,&mut owner,None);assert_eq!((source.as_ptr(),source.len()),(pointer,extent));turns+=1;assert!(turns<100000);}
 let mut output=OwnedSlot::<SemioTextSnapshot>::default();
 for _ in 0..64{
  if output.value.is_some(){break}
  measured(&mut original,&mut decoder,quantum(),|cx|receiving(cx,&identity,|_,_,_|{let progress=owner.take_into(&mut output.value,phase())?;Ok(Some(((),progress)))}));
 }
 let actual:serde_json::Value=serde_json::from_str(&semio_framework_pack_json::to_json_string(output.value.as_ref().unwrap())).unwrap();
 assert_eq!(actual,expected);assert!(turns>1);
 original.cancel().cancel_now();close_receiver(&mut original,&mut decoder,&mut owner);close_slot(&mut original,&mut decoder,&mut output);finish(original,decoder);
}
#[test]
fn original_text_pack_partial_frontiers_cancel_and_close_under_the_same_stock(){
 let(source,_)=input();
 for prefix in fixture()["cancelAfterTurns"].as_array().unwrap(){
  let mut original=caller();let mut decoder=OriginalJobDecodeOwner::empty();let identity=Identity::new(None);
  let mut owner=admit(&mut original,&mut decoder,&identity,&source);
  for _ in 0..prefix.as_u64().unwrap(){if owner.is_ready(){break}advance(&mut original,&mut decoder,&identity,&source,&mut owner,None);}
  original.cancel().cancel_now();close_receiver(&mut original,&mut decoder,&mut owner);finish(original,decoder);
 }
}
#[test]
fn original_text_pack_denies_only_unfunded_selected_frontiers_without_progress(){
 let(source,_)=input();let mut original=caller();let mut decoder=OriginalJobDecodeOwner::empty();let identity=Identity::new(None);
 let mut owner=admit(&mut original,&mut decoder,&identity,&source);let mut seen=[false;5];let mut turns=0;
 while !owner.is_ready(){
  let demand=owner.demands(&source,4096).unwrap();
  for (axis,positive) in [true,demand.copy_bytes>0,demand.capacity_bytes>0,demand.release_bytes>0,demand.depth>0].into_iter().enumerate(){
   if !positive{continue}
   let receipt=advance(&mut original,&mut decoder,&identity,&source,&mut owner,Some(axis));
   assert_eq!(receipt,RetainedCloneProgress::default());assert_eq!(owner.demands(&source,4096).unwrap(),demand);seen[axis]=true;
  }
  advance(&mut original,&mut decoder,&identity,&source,&mut owner,None);turns+=1;assert!(turns<100000);
 }
 assert!(seen[0]&&seen[1]&&seen[2]&&seen[4]);
 original.cancel().cancel_now();close_receiver(&mut original,&mut decoder,&mut owner);finish(original,decoder);
}
