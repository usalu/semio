//! 🫴️ WAV Pack receiving preserves paid source and destination custody.
use super::super::{WavSnapshot, WavData, WavChunkRef, RiffChunk};
use semio_os_kernel::{os_store::OriginalSnapshotRecordReceiving,PackLimits};
use pack::snapshot::ArtifactPack;
use semio_framework_job::{OriginalJobFixtureCaller,OriginalJobDecodeOwner,OriginalNativeReceivingOutcome,OperationId,Generation,StepContext,OriginalTurnFailure,close_original_effect_step,receive_original_receiving_work};
use semio_framework_value::{OriginalRetirementFailure,OriginalRetirementPoll,RetainedCloneGrant,RetainedCloneProgress,RetainedCloneStep,RetainedWorkOutcome,RetainedWorkPoll,RetirementDemand,RetireOwned,ValueError,ValueRefusalKind,retained_clone::retained_clone_grant_admits};
use semio_framework_value_native_owned::{NativeAllocationIdentity,native_decoding::{NativeDecodeControl,OriginalReceivingPrimary}};
use semio_framework_dsl_record::receiving::OwnedSlot;
use std::cell::RefCell;

type Receiver=OriginalSnapshotRecordReceiving<WavSnapshot>;
type Identity=RefCell<Option<(NativeAllocationIdentity,Option<u64>)>>;
fn stock()->RetainedCloneGrant{RetainedCloneGrant{maximum_items:100000,maximum_copy_bytes:64<<20,maximum_capacity_bytes:64<<20,maximum_release_bytes:64<<20,maximum_depth:128}}
fn phase()->RetainedCloneGrant{RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:4096,maximum_capacity_bytes:4096,maximum_release_bytes:4096,maximum_depth:128}}
fn quantum()->RetainedCloneGrant{RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:1<<16,maximum_capacity_bytes:1<<20,maximum_release_bytes:1<<20,maximum_depth:128}}
fn caller()->OriginalJobFixtureCaller{OriginalJobFixtureCaller::admit(OperationId(87),Generation(4),stock(),||Some(0),u64::MAX,1000000)}
fn fixture()->serde_json::Value { serde_json::from_str(include_str!("receiving.fixture.json")).unwrap() }
fn input(kind: &str)->(Vec<u8>, WavSnapshot) {
 let data = match kind {
  "pcm16" => WavData::Pcm16(vec![-32768,-1,0,1,32767]),
  "pcm8" => WavData::Pcm8(vec![0,127,255]),
  "float32" => WavData::Float32(vec![-1.0,0.0,0.25,1.0]),
  "raw" => WavData::Raw(vec![1,2,3,4]),
  _ => panic!("unknown fixture"),
 };
 let snapshot = WavSnapshot { data, other_chunks: vec![RiffChunk { fourcc:"LIST".into(), data:vec![3,4,5], pad_byte:7 }],
  chunk_order:vec![WavChunkRef::Format,WavChunkRef::Other(0),WavChunkRef::Samples], ..WavSnapshot::default() };
 (snapshot.encode_pack(), snapshot)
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
fn measured<R>(caller:&mut OriginalJobFixtureCaller,decoder:&mut OriginalJobDecodeOwner,grant:RetainedCloneGrant,run:impl FnOnce(&mut StepContext<'_>)->Result<R,OriginalTurnFailure>)->R {
 caller.turn_with_decoder(grant,decoder,run).unwrap()
}
fn admit(caller:&mut OriginalJobFixtureCaller,decoder:&mut OriginalJobDecodeOwner,identity:&Identity,source:&[u8])->Receiver{
 for _ in 0..64{
  let admitted=measured(caller,decoder,quantum(),|cx|receiving(cx,identity,|native,_,_|Ok(Receiver::admit(source,"stdio.wav",PackLimits::default(),&*native,phase())?)));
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
  caller.turn(grant,|cx|cx.with_original_retirement(|cx|{decoder.close_on_source(cx)?;Ok(())})).unwrap();
  turns+=1;assert!(turns<100000);
 }
 caller.retire(phase());
}
#[test]
fn original_wav_pack_receives_all_variants_under_paid_turns() {
 for kind in fixture()["variants"].as_array().unwrap() {
  let (source,expected)=input(kind.as_str().unwrap()); let pointer=source.as_ptr();
  let mut original=caller(); let mut decoder=OriginalJobDecodeOwner::empty(); let identity=Identity::new(None);
  let mut owner=admit(&mut original,&mut decoder,&identity,&source); let mut turns=0;
  while !owner.is_ready() { advance(&mut original,&mut decoder,&identity,&source,&mut owner,None); assert_eq!(source.as_ptr(),pointer); turns+=1; assert!(turns<100000); }
  let mut output=OwnedSlot::<WavSnapshot>::default();
  for _ in 0..64 {
   if output.value.is_some(){break}
   measured(&mut original,&mut decoder,quantum(),|cx|receiving(cx,&identity,|_,_,_|{let progress=owner.take_into(&mut output.value,phase())?;Ok(Some(((),progress)))}));
  }
  assert_eq!(output.value.as_ref(),Some(&expected)); assert!(turns>1);
  original.cancel().cancel_now(); close_receiver(&mut original,&mut decoder,&mut owner); close_slot(&mut original,&mut decoder,&mut output); finish(original,decoder);
 }
}
#[test]
fn cancelled_wav_pack_closes_partial_paid_frontiers() {
 let (source,_)=input("pcm16");
 for prefix in fixture()["cancel_after_turns"].as_array().unwrap() {
  let mut original=caller(); let mut decoder=OriginalJobDecodeOwner::empty(); let identity=Identity::new(None);
  let mut owner=admit(&mut original,&mut decoder,&identity,&source);
  for _ in 0..prefix.as_u64().unwrap() { if owner.is_ready(){break} advance(&mut original,&mut decoder,&identity,&source,&mut owner,None); }
  original.cancel().cancel_now(); close_receiver(&mut original,&mut decoder,&mut owner); finish(original,decoder);
 }
}

#[test]
fn tagged_receiving_rejects_mismatched_payloads() {
 use super::{DataFrame, DataKind, DataMap, ChunkFrame, ChunkKind, ChunkMap};
 use semio_framework_dsl_record::receiving::owned::OwnedReceivingMap;
 let frame=DataFrame { kind:DataKind::Pcm16, pcm16:None, pcm8:Some(vec![1]), float32:None, raw:None };
 assert!(DataMap::map_demand(&frame).is_err());
 let frame=DataFrame { kind:DataKind::Pcm8, pcm16:Some(vec![1]), pcm8:Some(vec![1]), float32:None, raw:None };
 assert!(DataMap::map_demand(&frame).is_err());
 assert!(ChunkMap::map_demand(&ChunkFrame { kind:ChunkKind::Other, index:None }).is_err());
 assert!(ChunkMap::map_demand(&ChunkFrame { kind:ChunkKind::Samples, index:Some(0) }).is_err());
}
