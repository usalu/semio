//! 🧫️ Actual original receiving turns reconstruct the independent serde owner from complete Pack framing.
use super::*;
use crate::original_close::{funded,funded_invoked,retire};
use semio_framework_value::RetireOwned;
use protocol::PackLimits;
#[derive(Debug,PartialEq,serde::Deserialize,semio_framework_dsl_record_derive::DslRecord,semio_framework_dsl_record_derive::DslReceiving,semio_framework_value::RetireOwned)]
struct OriginalRecord{text:String,items:Vec<String>}
impl OriginalArtifactPackReceiving for OriginalRecord{
 type Receiving=OriginalSnapshotRecordReceiving<Self>;
 fn original_pack_birth_demand()->RetirementDemand{Default::default()}
 fn admit_original_pack(_:&[u8],_:PackLimits,_:&NativeDecodeControl<'_>,_:RetainedCloneGrant)->Result<Option<(Self::Receiving,RetainedCloneProgress)>,ValueError>{Err(ValueError::invariant("staged pair birth must not start decoding"))}
}
#[test]
fn staged_pair_prefixes_preserve_source_and_pay_allocation_and_cancellation(){
 let limits=OriginalArtifactHistoryReadLimits{file_bytes:1024,frame_body_bytes:1024,records:16,maximum_fields:16,maximum_text_bytes:1024,maximum_binary_bytes:1024,maximum_json_bytes:1024,maximum_json_allocation_bytes:1024,maximum_json_items:16,maximum_json_depth:16};
 let grant=RetainedCloneGrant{maximum_copy_bytes:32768,..stock()};let pack=b"pack";let spr=b"spr";
 for cut in [0,1,2,9,29,1000]{
  let mut observer=|_|true;let mut native=NativeDecodeControl::new(1<<20,&mut observer);
  let mut birth=OriginalArtifactPairBirth::<OriginalRecord>::new(pack,spr,PackLimits::default(),limits,&native).unwrap();let mut output=None;
  let foreign=b"PACK";assert!(birth.demands(foreign,spr,&native,4096).is_err());
  for _ in 0..cut{
   if output.is_some(){break}
   let d=birth.demands(pack,spr,&native,4096).unwrap();assert!(d.copy_bytes<=grant.maximum_copy_bytes,"pair birth quote {d:?}");
   let(turn,born,released)=funded_invoked(grant,|effect|semio_framework_trace_memory_testing::observe_backing(||birth.step(pack,spr,&native,4096,&mut output,effect)));
   let p=turn.result.unwrap();assert!(p.copied_items>0,"funded pair birth stalled at {d:?}");assert!(p.fits(grant));assert_eq!((born,released),(p.retained_capacity_bytes,p.released_bytes));
  }
  if cut==1000{assert!(output.is_some(),"funded pair birth did not publish")}
  if !birth.terminal_is_empty(){let(turn,born,released)=funded_invoked(grant,|effect|semio_framework_trace_memory_testing::observe_backing(||birth.close_step(pack,spr,&native,effect)));let p=turn.result.unwrap();assert_eq!((born,released),(p.retained_capacity_bytes,p.released_bytes));}
  if let Some(mut pair)=output.take(){
   for _ in 0..1000{if pair.terminal_is_empty(){break}let(poll,born,released)=funded_invoked(grant,|effect|semio_framework_trace_memory_testing::observe_backing(||pair.close_step(pack,spr,&mut native,effect)));let p=match poll{RetainedWorkPoll::Complete(turn)=>turn.result.unwrap().progress(),RetainedWorkPoll::Pending{..}=>Default::default()};assert_eq!((born,released),(p.retained_capacity_bytes,p.released_bytes));}
   assert!(pair.terminal_is_empty());let(p,born,released)=funded_invoked(grant,|effect|semio_framework_trace_memory_testing::observe_backing(||{assert!(effect.performed(1).unwrap());drop(pair);RetainedCloneProgress{copied_items:1,copied_bytes:2*std::mem::size_of::<Box<OriginalArtifactPairReceiving<OriginalRecord>>>(),released_bytes:std::mem::size_of::<OriginalArtifactPairReceiving<OriginalRecord>>(),..Default::default()}}));assert_eq!((born,released),(p.retained_capacity_bytes,p.released_bytes));
  }
  assert!(birth.terminal_is_empty());assert!(output.is_none());
 }
}
fn stock()->RetainedCloneGrant{RetainedCloneGrant{maximum_items:100000,maximum_copy_bytes:64<<20,maximum_capacity_bytes:64<<20,maximum_release_bytes:64<<20,maximum_depth:128}}
fn wire(expected:&OriginalRecord)->Vec<u8>{let body=semio_os_pack::record::encode_document(&OriginalRecord::__dsl_spec(),&expected.__dsl_to_record(),&Default::default()).unwrap();let envelope=semio_os_semio::SemioEnvelope::from_envelope_id("test.original",semio_os_semio::Component::Pack,1).unwrap();semio_os_semio::wrap_binary(&envelope,&body)}
fn step_once<S:RetainedWireByteSource+?Sized>(owner:&mut OriginalSnapshotRecordReceiving<OriginalRecord>,source:&S,native:&mut NativeDecodeControl<'_>)->(RetainedCloneProgress,usize,usize){
 let(poll,born,released)=funded_invoked(stock(),|effect|semio_framework_trace_memory_testing::observe_backing(||owner.step_local_poll(source,native,4096,effect)));
 let progress=match poll{RetainedWorkPoll::Complete(turn)=>turn.result.unwrap(),RetainedWorkPoll::Pending{..}=>Default::default()};
 (progress,born,released)
}
#[test]
fn original_snapshot_pack_receives_paged_source_against_neutral_record(){
 let neutral=include_str!("../../../../../../../../🔨️modules/🎒️pack/🌱️value/🛬️decode/🫴️receiving/🧪️tests/🧫️fixtures/🔣️.json");let row:serde_json::Value=serde_json::from_str(neutral).unwrap();let expected:OriginalRecord=serde_json::from_value(serde_json::json!({"text":row["text"],"items":row["items"]})).unwrap();let bytes=wire(&expected);
 let source=semio_framework_value::paged::PagedBytes::<{isize::MAX as usize}>::try_from_slice(&bytes).unwrap();let identity=source.original_source_identity();let mut observer=|_|true;let mut native=NativeDecodeControl::new(64<<20,&mut observer);
 let(mut owner,_)=OriginalSnapshotRecordReceiving::<OriginalRecord>::admit(&source,"test.original",PackLimits::default(),&native,stock()).unwrap().unwrap();
 for turn in 0..100000{if owner.is_ready(){break}let(progress,born,released)=step_once(&mut owner,&source,&mut native);assert_eq!((born,released),(progress.retained_capacity_bytes,progress.released_bytes));assert_eq!(source.original_source_identity(),identity);assert!(turn<99999)}
 let mut output=None;owner.take_into(&mut output,stock()).unwrap();assert_eq!(output.as_ref(),Some(&expected));while !owner.terminal_is_empty(){close_once(&mut owner);}retire(output.take().unwrap(),stock());
}
#[test]
fn original_snapshot_parser_batches_with_exact_issued_currencies(){
 let law:serde_json::Value=serde_json::from_str(include_str!("../../../../../../../../🔨️modules/🎒️pack/🌱️value/🛬️decode/🫴️receiving/🧪️tests/🧫️fixtures/🔣️.json")).unwrap();
 let batch=&law["snapshotBatch"];let body=batch["copyBytes"].as_u64().unwrap() as usize;let work=batch["workUnits"].as_u64().unwrap();
 let text=law["text"].as_str().unwrap().repeat(batch["textRepeats"].as_u64().unwrap() as usize);
 let expected:OriginalRecord=serde_json::from_value(serde_json::json!({"text":text,"items":law["items"]})).unwrap();let bytes=wire(&expected);
 let source=semio_framework_value::paged::PagedBytes::<{isize::MAX as usize}>::try_from_slice(&bytes).unwrap();let identity=source.original_source_identity();let mut observer=|_|true;let mut native=NativeDecodeControl::new(64<<20,&mut observer);
 let(mut owner,_)=OriginalSnapshotRecordReceiving::<OriginalRecord>::admit(&source,"test.original",PackLimits::default(),&native,stock()).unwrap().unwrap();let(mut turns,mut parser_turns,mut denied)=(0usize,0usize,false);
 while !owner.is_ready(){
  let demand=owner.demands(&source,body).unwrap();let OwnedAdvanceSelection::Local{work:selected}=owner.select_advance(&source,body,work).unwrap() else{panic!("fixture selects local receiving")};assert!(selected<=work);
  let issued=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:demand.copy_bytes,maximum_capacity_bytes:demand.capacity_bytes,maximum_release_bytes:demand.release_bytes,maximum_depth:demand.depth};
  if owner.phase==2&&demand.copy_bytes>0&&!denied{
   let original=owner.record.as_ref().unwrap().demands(&source).unwrap();let maximum=owner.demands(&source,usize::MAX).unwrap();assert_eq!(maximum.copy_bytes,original.copy_bytes.max(body));assert_eq!(maximum.capacity_bytes,original.capacity_bytes);assert_eq!(maximum.release_bytes,original.release_bytes);assert_eq!(owner.select_advance(&source,body,u64::MAX).unwrap(),OwnedAdvanceSelection::Local{work});
   let short=RetainedCloneGrant{maximum_copy_bytes:demand.copy_bytes-1,..issued};let(poll,born,released)=funded_invoked(short,|effect|{let mut exact=effect.reborrow(short,selected).unwrap();semio_framework_trace_memory_testing::observe_backing(||owner.step_local_poll(&source,&mut native,body,&mut exact))});let turn=match poll{RetainedWorkPoll::Complete(turn)=>turn,RetainedWorkPoll::Pending{..}=>panic!("denied batch parked")};assert_eq!(turn.work,0);assert_eq!(turn.result.unwrap(),Default::default());assert_eq!((born,released),(0,0));assert_eq!(owner.demands(&source,body).unwrap(),demand);
   let short_work=RetainedRecordReceiving::action_work_ceiling()-1;let OwnedAdvanceSelection::Local{work:minimum}=owner.select_advance(&source,body,short_work).unwrap() else{panic!("parser is local")};assert!(minimum>short_work);
   let(poll,born,released)=semio_framework_value::AuthoringWallet::new(issued,1<<24).run_invoked(issued,short_work,|effect|{let mut exact=effect.reborrow(issued,short_work).unwrap();semio_framework_trace_memory_testing::observe_backing(||owner.step_local_poll(&source,&mut native,body,&mut exact))}).unwrap().unwrap().output;let turn=match poll{RetainedWorkPoll::Complete(turn)=>turn,RetainedWorkPoll::Pending{..}=>panic!("short Work batch parked")};assert_eq!(turn.work,0);assert_eq!(turn.result.unwrap(),Default::default());assert_eq!((born,released),(0,0));assert_eq!(owner.demands(&source,body).unwrap(),demand);denied=true;
  }
  let phase=owner.phase;let(poll,born,released)=funded_invoked(issued,|effect|{let mut exact=effect.reborrow(issued,selected).unwrap();semio_framework_trace_memory_testing::observe_backing(||owner.step_local_poll(&source,&mut native,body,&mut exact))});
  let turn=match poll{RetainedWorkPoll::Complete(turn)=>turn,RetainedWorkPoll::Pending{..}=>panic!("fixture has only local turns")};let progress=turn.result.unwrap();assert!(turn.work<=u128::from(selected));assert!(progress.fits(issued));assert_eq!((born,released),(progress.retained_capacity_bytes,progress.released_bytes));assert_eq!(source.original_source_identity(),identity);
  turns+=1;if phase==2{parser_turns+=1}assert!(turns<100000);
 }
 assert!(denied);assert!(parser_turns<expected.text.len()/(batch["maximumTurnsPerByteDivisor"].as_u64().unwrap() as usize),"parser used {parser_turns} one-action turns");
 let mut output=None;owner.take_into(&mut output,stock()).unwrap();assert_eq!(output.as_ref(),Some(&expected));while !owner.terminal_is_empty(){close_once(&mut owner);}retire(output.take().unwrap(),stock());
}
#[test]
fn validated_snapshot_keeps_output_until_every_checkpoint_is_funded(){
 fn checkpoint(value:&OriginalRecord,index:usize)->Result<bool,ValueError>{match index{0=>{assert!(!value.text.is_empty());Ok(false)},1=>{assert!(!value.items.is_empty());Ok(false)},2=>Ok(true),_=>Err(ValueError::invariant("unexpected checkpoint"))}}
 let law:serde_json::Value=serde_json::from_str(include_str!("../../../../../../../../🔨️modules/🎒️pack/🌱️value/🛬️decode/🫴️receiving/🧪️tests/🧫️fixtures/🔣️.json")).unwrap();let expected:OriginalRecord=serde_json::from_value(serde_json::json!({"text":law["text"],"items":law["items"]})).unwrap();let source=wire(&expected);let mut observer=|_|true;let mut native=NativeDecodeControl::new(64<<20,&mut observer);
 let(mut owner,_)=ValidatedSnapshotRecordReceiving::<OriginalRecord>::admit(&source,"test.original",PackLimits::default(),&native,stock(),checkpoint).unwrap().unwrap();let mut output=None;
 for turn in 0..100000{if owner.is_ready(){break}assert_eq!(owner.take_into(&mut output,stock()).unwrap(),Default::default());let(poll,born,released)=funded_invoked(stock(),|effect|semio_framework_trace_memory_testing::observe_backing(||owner.step_poll(&source,&mut native,4096,effect)));let progress=match poll{RetainedWorkPoll::Complete(turn)=>turn.result.unwrap(),RetainedWorkPoll::Pending{..}=>Default::default()};assert_eq!((born,released),(progress.retained_capacity_bytes,progress.released_bytes));assert!(turn<99999)}
 assert_eq!(owner.policy.position,2);owner.take_into(&mut output,stock()).unwrap();assert_eq!(output.as_ref(),Some(&expected));while !owner.terminal_is_empty(){let poll=funded_invoked(stock(),|effect|owner.close_poll(4096,effect));if let RetainedWorkPoll::Complete(turn)=poll{turn.result.unwrap();}}retire(output.take().unwrap(),stock());
}

struct CountValidation { target: usize, position: usize, verified: bool, closed: bool }
impl SnapshotValidationPolicy<OriginalRecord> for CountValidation {
 type Config = usize;
 fn empty(target:usize)->Self{Self{target,position:0,verified:false,closed:false}}
 fn demands(&self,_:&OriginalRecord,_:usize)->Result<RetirementDemand,ValueError>{Ok(RetirementDemand{depth:1,..Default::default()})}
 fn select_advance(&self,_:&OriginalRecord,_:usize,_:u64)->Result<OwnedAdvanceSelection,ValueError>{Ok(OwnedAdvanceSelection::Local{work:1})}
 fn step_local(&mut self,_:&OriginalRecord,_:usize,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkPoll<RetainedCloneProgress,OriginalReceivingPrimary>{
  if effect.grant().maximum_items==0||effect.grant().maximum_depth==0||effect.maximum_work_units()==0{return RetainedWorkPoll::Complete(RetainedWorkOutcome{result:Ok(Default::default()),work:0})}
  let result=perform(effect,1).map(|()|{self.position+=1;self.verified=self.position==self.target;RetainedCloneProgress{copied_items:1,..Default::default()}}).map_err(Into::into);
  RetainedWorkPoll::Complete(RetainedWorkOutcome{result,work:effect.performed_work()})
 }
 fn is_verified(&self)->bool{self.verified}
 fn close_demands(&self,_:usize)->Result<RetirementDemand,ValueError>{Ok(if self.closed{Default::default()}else{RetirementDemand{depth:1,..Default::default()}})}
 fn close_work_demand(&self,_:usize)->Result<u64,ValueError>{Ok(u64::from(!self.closed))}
 fn close_step(&mut self,effect:&mut RetainedAllocationEffect<'_>)->OriginalRetirementPoll{
  if self.closed{return RetainedWorkPoll::Complete(RetainedWorkOutcome{result:Ok(RetainedCloneStep::Complete(Default::default())),work:0})}
  if effect.grant().maximum_items==0||effect.grant().maximum_depth==0||effect.maximum_work_units()==0{return RetainedWorkPoll::Complete(RetainedWorkOutcome{result:Ok(RetainedCloneStep::Progress(Default::default())),work:0})}
  let result=perform(effect,1).map(|()|{self.closed=true;RetainedCloneStep::Complete(RetainedCloneProgress{copied_items:1,..Default::default()})}).map_err(Into::into);
  RetainedWorkPoll::Complete(RetainedWorkOutcome{result,work:effect.performed_work()})
 }
 fn terminal_is_empty(&self)->bool{self.closed}
}

#[test]
fn stateful_validation_waits_for_paid_policy_retirement_and_closes_cancelled_frontiers(){
 let rows:serde_json::Value=serde_json::from_str(include_str!("🧫️fixtures/stateful-validation.json")).unwrap();
 for row in rows.as_array().unwrap(){let target=row["steps"].as_u64().unwrap()as usize;let expected:OriginalRecord=serde_json::from_value(row["record"].clone()).unwrap();let source=wire(&expected);
  for cut in [0,1,7,usize::MAX]{let mut observer=|_|true;let mut native=NativeDecodeControl::new(64<<20,&mut observer);let(mut owner,_)=StatefulValidatedSnapshotRecordReceiving::<OriginalRecord,CountValidation>::admit(&source,"test.original",PackLimits::default(),&native,stock(),target).unwrap().unwrap();let mut output=None;
   for _ in 0..cut.min(100000){if owner.is_ready(){break}let denied=RetainedCloneGrant{maximum_items:0,..stock()};let before=owner.policy.position;let(poll,born,released)=funded_invoked(denied,|effect|semio_framework_trace_memory_testing::observe_backing(||owner.step_poll(&source,&mut native,4096,effect)));assert!(matches!(poll,RetainedWorkPoll::Complete(RetainedWorkOutcome{result:Ok(progress),work:0})if progress==Default::default()));assert_eq!((born,released),(0,0));assert_eq!(owner.policy.position,before);
    let(poll,born,released)=funded_invoked(stock(),|effect|semio_framework_trace_memory_testing::observe_backing(||owner.step_poll(&source,&mut native,4096,effect)));let progress=match poll{RetainedWorkPoll::Complete(turn)=>turn.result.unwrap(),RetainedWorkPoll::Pending{..}=>Default::default()};assert_eq!((born,released),(progress.retained_capacity_bytes,progress.released_bytes));if owner.policy.verified&&!owner.policy.closed{assert!(!owner.is_ready());assert_eq!(owner.take_into(&mut output,stock()).unwrap(),Default::default())}
   }
   if cut==usize::MAX{assert!(owner.is_ready());owner.take_into(&mut output,stock()).unwrap();assert_eq!(output.as_ref(),Some(&expected))}
   while !owner.terminal_is_empty(){let poll=funded_invoked(stock(),|effect|owner.close_poll(4096,effect));if let RetainedWorkPoll::Complete(turn)=poll{turn.result.unwrap();}}
   if let Some(output)=output.take(){retire(output,stock())}
  }
 }
}

#[test]
fn stateful_validation_box_birth_and_early_cancel_are_funded(){
 let source=wire(&OriginalRecord{text:"box".into(),items:Vec::new()});let mut observer=|_|true;let mut native=NativeDecodeControl::new(64<<20,&mut observer);
 let demand=StatefulValidatedSnapshotRecordReceiving::<OriginalRecord,CountValidation>::box_birth_demand();
 let denied=RetainedCloneGrant{maximum_capacity_bytes:demand.capacity_bytes-1,..stock()};
 let(turn,born,released)=funded_invoked(denied,|effect|semio_framework_trace_memory_testing::observe_backing(||StatefulValidatedSnapshotRecordReceiving::<OriginalRecord,CountValidation>::admit_box(&source,"test.original",PackLimits::default(),&native,effect,3)));
 assert!(turn.result.unwrap().is_none());assert_eq!((born,released),(0,0));
 let(turn,born,released)=funded_invoked(stock(),|effect|semio_framework_trace_memory_testing::observe_backing(||StatefulValidatedSnapshotRecordReceiving::<OriginalRecord,CountValidation>::admit_box(&source,"test.original",PackLimits::default(),&native,effect,3)));
 let(mut owner,progress)=turn.result.unwrap().unwrap();assert_eq!((born,released),(progress.retained_capacity_bytes,progress.released_bytes));
 for _ in 0..7{let poll=funded_invoked(stock(),|effect|owner.step_poll(&source,&mut native,4096,effect));if let RetainedWorkPoll::Complete(turn)=poll{turn.result.unwrap();}}
 while !owner.terminal_is_empty(){let poll=funded_invoked(stock(),|effect|owner.close_poll(4096,effect));if let RetainedWorkPoll::Complete(turn)=poll{turn.result.unwrap();}}
 let(progress,born,released)=funded_invoked(stock(),|effect|semio_framework_trace_memory_testing::observe_backing(||{assert!(effect.performed(1).unwrap());drop(owner);RetainedCloneProgress{copied_items:1,released_bytes:demand.capacity_bytes,..Default::default()}}));assert_eq!((born,released),(progress.retained_capacity_bytes,progress.released_bytes));
}
#[test]
fn validated_snapshot_box_birth_denial_and_release_match_real_backing(){
 fn checkpoint(value:&OriginalRecord,index:usize)->Result<bool,ValueError>{assert_eq!(value.text,"box");Ok(index==2)}
 let source=wire(&OriginalRecord{text:"box".into(),items:Vec::new()});let mut observer=|_|true;let mut native=NativeDecodeControl::new(64<<20,&mut observer);let demand=ValidatedSnapshotRecordReceiving::<OriginalRecord>::box_birth_demand();let denied=RetainedCloneGrant{maximum_capacity_bytes:demand.capacity_bytes-1,..stock()};
 let(turn,born,released)=funded_invoked(denied,|effect|semio_framework_trace_memory_testing::observe_backing(||ValidatedSnapshotRecordReceiving::<OriginalRecord>::admit_box(&source,"test.original",PackLimits::default(),&native,effect,checkpoint)));assert!(turn.result.unwrap().is_none());assert_eq!((born,released),(0,0));
 let(turn,born,released)=funded_invoked(stock(),|effect|semio_framework_trace_memory_testing::observe_backing(||ValidatedSnapshotRecordReceiving::<OriginalRecord>::admit_box(&source,"test.original",PackLimits::default(),&native,effect,checkpoint)));let(mut owner,progress)=turn.result.unwrap().unwrap();assert_eq!((born,released),(progress.retained_capacity_bytes,progress.released_bytes));assert!(progress.fits(stock()));
 for turn in 0..100000{if owner.is_ready(){break}let poll=funded_invoked(stock(),|effect|owner.step_poll(&source,&mut native,4096,effect));if let RetainedWorkPoll::Complete(turn)=poll{turn.result.unwrap();}assert!(turn<99999)}
 assert_eq!(owner.policy.position,2);
 while !owner.terminal_is_empty(){let poll=funded_invoked(stock(),|effect|owner.close_poll(4096,effect));if let RetainedWorkPoll::Complete(turn)=poll{turn.result.unwrap();}}
 let(progress,born,released)=funded_invoked(stock(),|effect|semio_framework_trace_memory_testing::observe_backing(||{assert!(effect.performed(1).unwrap());drop(owner);RetainedCloneProgress{copied_items:1,released_bytes:demand.capacity_bytes,..Default::default()}}));assert_eq!((born,released),(progress.retained_capacity_bytes,progress.released_bytes));
}
fn close_once(owner:&mut OriginalSnapshotRecordReceiving<OriginalRecord>)->(RetainedCloneProgress,usize,usize){
 let(poll,born,released)=funded_invoked(stock(),|effect|semio_framework_trace_memory_testing::observe_backing(||owner.close_poll(4096,effect)));
 let progress=match poll{RetainedWorkPoll::Complete(turn)=>turn.result.unwrap().progress(),RetainedWorkPoll::Pending{..}=>Default::default()};
 (progress,born,released)
}
#[test]
fn original_snapshot_pack_receiving_preserves_same_source_control_and_paid_close(){
 let neutral=include_str!("../../../../../../../../🔨️modules/🎒️pack/🌱️value/🛬️decode/🫴️receiving/🧪️tests/🧫️fixtures/🔣️.json");let row:serde_json::Value=serde_json::from_str(neutral).unwrap();let expected:OriginalRecord=serde_json::from_value(serde_json::json!({"text":row["text"],"items":row["items"]})).unwrap();let source=wire(&expected);let pointer=source.as_ptr();
 let mut observer=|_|true;let mut native=NativeDecodeControl::new(64<<20,&mut observer);
 let(mut owner,_)=OriginalSnapshotRecordReceiving::<OriginalRecord>::admit(&source,"test.original",PackLimits::default(),&native,stock()).unwrap().unwrap();let mut turns=0;
 while !owner.is_ready(){let(progress,born,released)=step_once(&mut owner,&source,&mut native);assert_eq!((born,released),(progress.retained_capacity_bytes,progress.released_bytes));assert_eq!(source.as_ptr(),pointer);turns+=1;assert!(turns<100000);}
 let mut output=None;owner.take_into(&mut output,stock()).unwrap();assert_eq!(output.as_ref(),Some(&expected));
 while !owner.terminal_is_empty(){let(progress,born,released)=close_once(&mut owner);assert_eq!((born,released),(progress.retained_capacity_bytes,progress.released_bytes));}
 retire(output.take().unwrap(),stock());drop(owner);
}

#[test]
fn original_snapshot_record_prefixes_retire_through_the_same_original_snapshot_recipient(){
 let expected=OriginalRecord{text:"original retained record 雪".repeat(40),items:vec!["one".into(),"two".into()]};let source=wire(&expected);
 for prefix in[0,1,8,64,512,4096,usize::MAX]{
  let mut observer=|_|true;let mut native=NativeDecodeControl::new(64<<20,&mut observer);
  let(mut owner,_)=OriginalSnapshotRecordReceiving::<OriginalRecord>::admit(&source,"test.original",PackLimits::default(),&native,stock()).unwrap().unwrap();let mut turns=0;
  while turns<prefix&&!owner.is_ready(){step_once(&mut owner,&source,&mut native);turns+=1;assert!(turns<100000);}
  retire(owner,stock());
 }
}

#[test]
fn original_owned_record_receiving_moves_text_backing_into_the_typed_result(){
 let expected:OriginalRecord=serde_json::from_str(r#"{"text":"owned source remains the same 雪","items":["one","two"]}"#).unwrap();let source=wire(&expected);
 let mut observer=|_|true;let mut native=NativeDecodeControl::new(64<<20,&mut observer);
 let(mut owner,_)=OriginalSnapshotRecordReceiving::<OriginalRecord>::admit(&source,"test.original",PackLimits::default(),&native,stock()).unwrap().unwrap();
 for turn in 0..100000{if owner.record_is_ready(){break}step_once(&mut owner,&source,&mut native);assert!(turn<99999,"record parsing did not settle")}
 let original={
  let Some(FieldValue::Record(record))=owner.generic.value.as_ref()else{panic!("the exact parsed record is retained")};
  let mut matching=record.fields.values().filter_map(|field|match field{FieldValue::Text(text)if text==&expected.text=>Some(text.as_ptr()),_=>None});
  let original=matching.next().expect("the parsed record owns the expected text");assert!(matching.next().is_none(),"the observed field is unique");original
 };
 for turn in 0..100000{if owner.is_ready(){break}step_once(&mut owner,&source,&mut native);assert!(turn<99999,"owned field receiving did not settle")}
 let mut output=None;owner.take_into(&mut output,stock()).unwrap();let output=output.expect("typed output");assert_eq!(output,expected);assert_eq!(output.text.as_ptr(),original,"owned binding must transfer the actual string allocation");
 while !owner.terminal_is_empty(){close_once(&mut owner);}retire(output,stock());
}

#[derive(semio_framework_dsl_record_derive::DslRecord,semio_framework_value::RetireOwned)]
struct PendingRecord{text:String}
#[derive(Default)]
struct PendingCursor;
impl semio_framework_dsl_record::receiving::owned::DslOwnedReceivingField for PendingRecord{
 type Cursor=PendingCursor;
 fn receiving_cursor()->Self::Cursor{PendingCursor}
}
impl semio_framework_dsl_record::receiving::owned::DslOwnedReceivingRecord for PendingRecord{}
impl semio_framework_dsl_record::receiving::owned::OwnedFieldReceiving<PendingRecord> for PendingCursor{
 fn demands(&self,_:&Option<FieldValue>,_:usize)->Result<RetirementDemand,ValueError>{Ok(RetirementDemand{depth:1,..Default::default()})}
 fn select_advance(&self,_:&Option<FieldValue>,_:usize,_:u64)->Result<OwnedAdvanceSelection,ValueError>{Ok(OwnedAdvanceSelection::Local{work:7})}
 fn advance_local(&mut self,_:&mut Option<FieldValue>,_:usize,_:&mut RetainedAllocationEffect<'_>)->semio_framework_dsl_record::receiving::owned::OwnedPoll{RetainedWorkPoll::Pending{work:7}}
 fn is_ready(&self)->bool{false}
 fn take_into(&mut self,_:&mut Option<PendingRecord>,_:&mut RetainedAllocationEffect<'_>)->semio_framework_dsl_record::receiving::owned::OwnedTake{RetainedWorkPoll::Pending{work:0}}
 fn close_demands(&self,_:usize)->Result<RetirementDemand,ValueError>{Ok(Default::default())}
 fn close_work_demand(&self,_:usize)->Result<u64,ValueError>{Ok(0)}
 fn close_step(&mut self,_:&mut RetainedAllocationEffect<'_>)->semio_framework_dsl_record::receiving::owned::OwnedClose{RetainedWorkPoll::Complete(RetainedWorkOutcome{result:Ok(Default::default()),work:0})}
 fn terminal_is_empty(&self)->bool{true}
}
#[test]
fn local_snapshot_relay_preserves_pending_work(){
 let expected=OriginalRecord{text:"pending".into(),items:Vec::new()};let source=wire(&expected);let mut observer=|_|true;let mut native=NativeDecodeControl::new(64<<20,&mut observer);
 let(mut owner,_)=OriginalSnapshotRecordReceiving::<PendingRecord>::admit(&source,"test.original",PackLimits::default(),&native,stock()).unwrap().unwrap();
 owner.phase=3;owner.binding=Some(PendingCursor);*owner.generic.value=Some(FieldValue::Record(Default::default()));
 let(poll,born,released)=funded_invoked(stock(),|effect|semio_framework_trace_memory_testing::observe_backing(||owner.step_local_poll(&source,&mut native,4096,effect)));
 assert!(matches!(poll,RetainedWorkPoll::Pending{work:7}));assert_eq!((born,released),(0,0));assert_eq!(owner.phase,3);
 let(poll,born,released)=funded_invoked(stock(),|effect|semio_framework_trace_memory_testing::observe_backing(||owner.step_poll(&source,&mut native,4096,effect)));
 assert!(matches!(poll,RetainedWorkPoll::Pending{work:7}));assert_eq!((born,released),(0,0));assert_eq!(owner.phase,3);
 let((poll,_),born,released)=funded_invoked(stock(),|effect|semio_framework_trace_memory_testing::observe_backing(||owner.step_local_batch(&source,&mut native,4096,effect)));
 assert!(matches!(poll,RetainedWorkPoll::Pending{..}));assert_eq!((born,released),(0,0));assert_eq!(owner.phase,3);
 for _ in 0..1000{if owner.terminal_is_empty(){break}let(poll,born,released)=funded_invoked(stock(),|effect|semio_framework_trace_memory_testing::observe_backing(||owner.close_poll(4096,effect)));let progress=match poll{RetainedWorkPoll::Complete(turn)=>turn.result.unwrap().progress(),RetainedWorkPoll::Pending{..}=>Default::default()};assert_eq!((born,released),(progress.retained_capacity_bytes,progress.released_bytes));}
 assert!(owner.terminal_is_empty());
}

#[derive(semio_framework_dsl_record_derive::DslRecord,semio_framework_value::RetireOwned)]
struct CancelRecord{text:String}
#[derive(Default)]
struct CancelCursor;
static CANCEL_ACTIONS:std::sync::atomic::AtomicUsize=std::sync::atomic::AtomicUsize::new(0);
impl semio_framework_dsl_record::receiving::owned::DslOwnedReceivingField for CancelRecord{
 type Cursor=CancelCursor;
 fn receiving_cursor()->Self::Cursor{CancelCursor}
}
impl semio_framework_dsl_record::receiving::owned::DslOwnedReceivingRecord for CancelRecord{}
impl semio_framework_dsl_record::receiving::owned::OwnedFieldReceiving<CancelRecord> for CancelCursor{
 fn demands(&self,_:&Option<FieldValue>,_:usize)->Result<RetirementDemand,ValueError>{Ok(RetirementDemand{depth:1,..Default::default()})}
 fn select_advance(&self,_:&Option<FieldValue>,_:usize,_:u64)->Result<OwnedAdvanceSelection,ValueError>{Ok(OwnedAdvanceSelection::Local{work:1})}
 fn advance_local(&mut self,_:&mut Option<FieldValue>,_:usize,effect:&mut RetainedAllocationEffect<'_>)->semio_framework_dsl_record::receiving::owned::OwnedPoll{assert!(effect.performed(1).unwrap());CANCEL_ACTIONS.fetch_add(1,std::sync::atomic::Ordering::SeqCst);RetainedWorkPoll::Complete(RetainedWorkOutcome{result:Ok(RetainedCloneProgress{copied_items:1,..Default::default()}),work:1})}
 fn is_ready(&self)->bool{false}
 fn take_into(&mut self,_:&mut Option<CancelRecord>,_:&mut RetainedAllocationEffect<'_>)->semio_framework_dsl_record::receiving::owned::OwnedTake{RetainedWorkPoll::Pending{work:0}}
 fn close_demands(&self,_:usize)->Result<RetirementDemand,ValueError>{Ok(Default::default())}
 fn close_work_demand(&self,_:usize)->Result<u64,ValueError>{Ok(0)}
 fn close_step(&mut self,_:&mut RetainedAllocationEffect<'_>)->semio_framework_dsl_record::receiving::owned::OwnedClose{RetainedWorkPoll::Complete(RetainedWorkOutcome{result:Ok(Default::default()),work:0})}
 fn terminal_is_empty(&self)->bool{true}
}
#[test]
fn local_snapshot_batch_cancels_between_settled_typed_actions(){
 let law:serde_json::Value=serde_json::from_str(include_str!("🔣️cancel-batch.json")).unwrap();let expected=law["completedActions"].as_u64().unwrap() as usize;
 CANCEL_ACTIONS.store(0,std::sync::atomic::Ordering::SeqCst);let source=wire(&OriginalRecord{text:"cancel".into(),items:Vec::new()});let mut observer=|_|false;let mut native=NativeDecodeControl::new(64<<20,&mut observer);
 let(mut owner,_)=OriginalSnapshotRecordReceiving::<CancelRecord>::admit(&source,"test.original",PackLimits::default(),&native,stock()).unwrap().unwrap();owner.phase=3;owner.binding=Some(CancelCursor);*owner.generic.value=Some(FieldValue::Record(Default::default()));
 let((poll,_),born,released)=funded_invoked(stock(),|effect|semio_framework_trace_memory_testing::observe_backing(||owner.step_local_batch(&source,&mut native,4096,effect)));
 let turn=match poll{RetainedWorkPoll::Complete(turn)=>turn,RetainedWorkPoll::Pending{..}=>panic!("completed action was parked")};let failure=turn.result.unwrap_err();assert_eq!(failure.refusal_kind(),Some(ValueRefusalKind::Canceled));assert_eq!(CANCEL_ACTIONS.load(std::sync::atomic::Ordering::SeqCst),expected);assert_eq!(turn.work,expected as u128);assert_eq!(failure.retained_progress().copied_items,expected);assert_eq!((born,released),(failure.retained_progress().retained_capacity_bytes,failure.retained_progress().released_bytes));assert!(!owner.is_ready());
 for _ in 0..1000{if owner.terminal_is_empty(){break}let(poll,born,released)=funded_invoked(stock(),|effect|semio_framework_trace_memory_testing::observe_backing(||owner.close_poll(4096,effect)));let progress=match poll{RetainedWorkPoll::Complete(turn)=>turn.result.unwrap().progress(),RetainedWorkPoll::Pending{..}=>Default::default()};assert_eq!((born,released),(progress.retained_capacity_bytes,progress.released_bytes));}
 assert!(owner.terminal_is_empty());
}

#[derive(semio_framework_dsl_record_derive::DslRecord,semio_framework_value::RetireOwned)]
struct ScopedRecord{text:String}
#[derive(Default)]
struct ScopedCursor{boxes:[Option<Box<u8>>;2]}
impl semio_framework_dsl_record::receiving::owned::DslOwnedReceivingField for ScopedRecord{type Cursor=ScopedCursor;fn receiving_cursor()->Self::Cursor{Self::Cursor::default()}}
impl semio_framework_dsl_record::receiving::owned::DslOwnedReceivingRecord for ScopedRecord{}
impl semio_framework_dsl_record::receiving::owned::OwnedFieldReceiving<ScopedRecord> for ScopedCursor{
 fn demands(&self,_:&Option<FieldValue>,_:usize)->Result<RetirementDemand,ValueError>{Ok(RetirementDemand{capacity_bytes:1,depth:1,..Default::default()})}
 fn select_advance(&self,_:&Option<FieldValue>,_:usize,_:u64)->Result<OwnedAdvanceSelection,ValueError>{Ok(if self.boxes.iter().all(Option::is_some){OwnedAdvanceSelection::Nested{work:1,items:1}}else{OwnedAdvanceSelection::Local{work:1}})}
 fn advance_local(&mut self,_:&mut Option<FieldValue>,_:usize,effect:&mut RetainedAllocationEffect<'_>)->semio_framework_dsl_record::receiving::owned::OwnedPoll{assert!(effect.actual().is_none());assert!(effect.performed(1).unwrap());let slot=self.boxes.iter_mut().find(|value|value.is_none()).unwrap();*slot=Some(Box::new(1));*effect.actual()=Some(1);RetainedWorkPoll::Complete(RetainedWorkOutcome{result:Ok(RetainedCloneProgress{copied_items:1,retained_capacity_bytes:1,..Default::default()}),work:1})}
 fn is_ready(&self)->bool{false}
 fn take_into(&mut self,_:&mut Option<ScopedRecord>,_:&mut RetainedAllocationEffect<'_>)->semio_framework_dsl_record::receiving::owned::OwnedTake{RetainedWorkPoll::Pending{work:0}}
 fn close_demands(&self,_:usize)->Result<RetirementDemand,ValueError>{Ok(RetirementDemand{release_bytes:1,depth:1,..Default::default()})}
 fn close_work_demand(&self,_:usize)->Result<u64,ValueError>{Ok(1)}
 fn close_step(&mut self,effect:&mut RetainedAllocationEffect<'_>)->semio_framework_dsl_record::receiving::owned::OwnedClose{assert!(effect.performed(1).unwrap());drop(self.boxes.iter_mut().find(|value|value.is_some()).unwrap().take());RetainedWorkPoll::Complete(RetainedWorkOutcome{result:Ok(RetainedCloneProgress{copied_items:1,released_bytes:1,..Default::default()}),work:1})}
 fn terminal_is_empty(&self)->bool{self.boxes.iter().all(Option::is_none)}
}
struct ScopedWork;
impl semio_framework_value_native_owned::native_decoding::OriginalWorkRecipient for ScopedWork{
 type Context<'turn,'source>=() where 'source:'turn;
 fn source_turn<'turn,'source>(&self,_:&())->Option<semio_framework_value_native_owned::native_decoding::OriginalSourceTurnIdentity> where 'source:'turn{None}
 fn validate_context<'turn,'source>(&self,_:&())->Result<(),ValueError> where 'source:'turn{Ok(())}
 fn admits<'reply,'turn,'source>(&mut self,_:&mut (),reply:semio_framework_value_native_owned::native_decoding::OriginalWorkQuote<'reply>,_:u64,_:u64)->semio_framework_value_native_owned::native_decoding::OriginalWorkQuoteComplete<'reply> where 'source:'turn{reply.complete(Ok(true))}
 fn settle_partial<'reply,'turn,'source>(&mut self,_:&mut (),reply:semio_framework_value_native_owned::native_decoding::OriginalWorkPartialCheck<'reply>)->semio_framework_value_native_owned::native_decoding::OriginalWorkPartialCheckComplete<'reply> where 'source:'turn{reply.complete(Ok(()))}
 fn recover_partial<'reply,'turn,'source>(&mut self,_:&mut (),reply:semio_framework_value_native_owned::native_decoding::OriginalWorkPartialCheck<'reply>)->semio_framework_value_native_owned::native_decoding::OriginalWorkPartialCheckComplete<'reply> where 'source:'turn{reply.pending()}
}
#[test]
fn scoped_snapshot_batch_uses_separate_paid_effects(){
 let law:serde_json::Value=serde_json::from_str(include_str!("🔣️cancel-batch.json")).unwrap();let count=law["scopedEffects"].as_u64().unwrap() as usize;let source=wire(&OriginalRecord{text:"scoped".into(),items:Vec::new()});let mut observer=|_|true;let mut native=NativeDecodeControl::new(64<<20,&mut observer);let(mut owner,_)=OriginalSnapshotRecordReceiving::<ScopedRecord>::admit(&source,"test.original",PackLimits::default(),&native,stock()).unwrap().unwrap();owner.phase=3;owner.binding=Some(ScopedCursor::default());*owner.generic.value=Some(FieldValue::Record(Default::default()));
 let mut work=semio_framework_value_native_owned::native_decoding::OriginalWorkAuthority::new(ScopedWork);let((poll,held),born,released)=semio_framework_trace_memory_testing::observe_backing(||work.with_loan(&mut (),|loan|native.with_work_recipient(loan,|native|Ok::<_,ValueError>(owner.step_scoped_local_batch(&source,native,4096,stock(),16)))).unwrap().unwrap());
 let turn=match poll{RetainedWorkPoll::Complete(turn)=>turn,RetainedWorkPoll::Pending{..}=>panic!("fixture unexpectedly parked")};let progress=turn.result.unwrap();assert!(held.is_none());assert_eq!(progress.copied_items,count);assert_eq!((born,released),(count,0));assert_eq!(progress.retained_capacity_bytes,count);assert_eq!(turn.work,(count*2) as u128);
 for _ in 0..1000{if owner.terminal_is_empty(){break}let(poll,born,released)=funded_invoked(stock(),|effect|semio_framework_trace_memory_testing::observe_backing(||owner.close_poll(4096,effect)));let progress=match poll{RetainedWorkPoll::Complete(turn)=>turn.result.unwrap().progress(),RetainedWorkPoll::Pending{..}=>Default::default()};assert_eq!((born,released),(progress.retained_capacity_bytes,progress.released_bytes));}assert!(owner.terminal_is_empty());
}
#[test]
fn scoped_snapshot_batch_yields_paid_prefix_and_resumes(){
 let source=wire(&OriginalRecord{text:"yield".into(),items:Vec::new()});let mut observer=|_|true;let mut native=NativeDecodeControl::new(64<<20,&mut observer);let(mut owner,_)=OriginalSnapshotRecordReceiving::<ScopedRecord>::admit(&source,"test.original",PackLimits::default(),&native,stock()).unwrap().unwrap();owner.phase=3;owner.binding=Some(ScopedCursor::default());*owner.generic.value=Some(FieldValue::Record(Default::default()));
 let mut work=semio_framework_value_native_owned::native_decoding::OriginalWorkAuthority::new(ScopedWork);
 for expected in [1,2]{let((poll,held),born,released)=semio_framework_trace_memory_testing::observe_backing(||work.with_loan(&mut (),|loan|native.with_work_recipient(loan,|native|Ok::<_,ValueError>(owner.step_scoped_local_batch_until(&source,native,4096,stock(),16,&mut |_|Ok(false))))).unwrap().unwrap());let turn=match poll{RetainedWorkPoll::Complete(turn)=>turn,RetainedWorkPoll::Pending{..}=>panic!("settled prefix was parked")};let progress=turn.result.unwrap();assert!(held.is_none());assert_eq!((progress.copied_items,progress.retained_capacity_bytes,born,released),(1,1,1,0));assert_eq!(owner.binding.as_ref().unwrap().boxes.iter().filter(|value|value.is_some()).count(),expected);}
 for _ in 0..1000{if owner.terminal_is_empty(){break}let(poll,born,released)=funded_invoked(stock(),|effect|semio_framework_trace_memory_testing::observe_backing(||owner.close_poll(4096,effect)));let progress=match poll{RetainedWorkPoll::Complete(turn)=>turn.result.unwrap().progress(),RetainedWorkPoll::Pending{..}=>Default::default()};assert_eq!((born,released),(progress.retained_capacity_bytes,progress.released_bytes));}assert!(owner.terminal_is_empty());
}
#[test]
fn scoped_snapshot_batch_preserves_first_pending(){
 let source=wire(&OriginalRecord{text:"pending".into(),items:Vec::new()});let mut observer=|_|true;let mut native=NativeDecodeControl::new(64<<20,&mut observer);let(mut owner,_)=OriginalSnapshotRecordReceiving::<PendingRecord>::admit(&source,"test.original",PackLimits::default(),&native,stock()).unwrap().unwrap();owner.phase=3;owner.binding=Some(PendingCursor);*owner.generic.value=Some(FieldValue::Record(Default::default()));
 let mut work=semio_framework_value_native_owned::native_decoding::OriginalWorkAuthority::new(ScopedWork);let(poll,held)=work.with_loan(&mut (),|loan|native.with_work_recipient(loan,|native|Ok::<_,ValueError>(owner.step_scoped_local_batch(&source,native,4096,stock(),16)))).unwrap().unwrap();assert!(matches!(poll,RetainedWorkPoll::Pending{..}));assert!(held.is_none());
 for _ in 0..1000{if owner.terminal_is_empty(){break}let(poll,born,released)=funded_invoked(stock(),|effect|semio_framework_trace_memory_testing::observe_backing(||owner.close_poll(4096,effect)));let progress=match poll{RetainedWorkPoll::Complete(turn)=>turn.result.unwrap().progress(),RetainedWorkPoll::Pending{..}=>Default::default()};assert_eq!((born,released),(progress.retained_capacity_bytes,progress.released_bytes));}assert!(owner.terminal_is_empty());
}
#[derive(semio_framework_dsl_record_derive::DslRecord,semio_framework_value::RetireOwned)]
struct LaterPendingRecord{text:String}
#[derive(Default)]
struct LaterPendingCursor(ScopedCursor);
impl semio_framework_dsl_record::receiving::owned::DslOwnedReceivingField for LaterPendingRecord{type Cursor=LaterPendingCursor;fn receiving_cursor()->Self::Cursor{Self::Cursor::default()}}
impl semio_framework_dsl_record::receiving::owned::DslOwnedReceivingRecord for LaterPendingRecord{}
impl semio_framework_dsl_record::receiving::owned::OwnedFieldReceiving<LaterPendingRecord> for LaterPendingCursor{
 fn demands(&self,_:&Option<FieldValue>,_:usize)->Result<RetirementDemand,ValueError>{Ok(RetirementDemand{capacity_bytes:usize::from(self.0.boxes[0].is_none()),depth:1,..Default::default()})}
 fn select_advance(&self,_:&Option<FieldValue>,_:usize,_:u64)->Result<OwnedAdvanceSelection,ValueError>{Ok(OwnedAdvanceSelection::Local{work:1})}
 fn advance_local(&mut self,source:&mut Option<FieldValue>,body:usize,effect:&mut RetainedAllocationEffect<'_>)->semio_framework_dsl_record::receiving::owned::OwnedPoll{if self.0.boxes[0].is_some(){RetainedWorkPoll::Pending{work:0}}else{self.0.advance_local(source,body,effect)}}
 fn is_ready(&self)->bool{false}
 fn take_into(&mut self,_:&mut Option<LaterPendingRecord>,_:&mut RetainedAllocationEffect<'_>)->semio_framework_dsl_record::receiving::owned::OwnedTake{RetainedWorkPoll::Pending{work:0}}
 fn close_demands(&self,body:usize)->Result<RetirementDemand,ValueError>{self.0.close_demands(body)}
 fn close_work_demand(&self,body:usize)->Result<u64,ValueError>{self.0.close_work_demand(body)}
 fn close_step(&mut self,effect:&mut RetainedAllocationEffect<'_>)->semio_framework_dsl_record::receiving::owned::OwnedClose{self.0.close_step(effect)}
 fn terminal_is_empty(&self)->bool{self.0.terminal_is_empty()}
}
#[test]
fn scoped_snapshot_batch_keeps_later_pending_quote(){
 let source=wire(&OriginalRecord{text:"pending later".into(),items:Vec::new()});let mut observer=|_|true;let mut native=NativeDecodeControl::new(64<<20,&mut observer);let(mut owner,_)=OriginalSnapshotRecordReceiving::<LaterPendingRecord>::admit(&source,"test.original",PackLimits::default(),&native,stock()).unwrap().unwrap();owner.phase=3;owner.binding=Some(LaterPendingCursor::default());*owner.generic.value=Some(FieldValue::Record(Default::default()));
 let grant=stock();let mut work=semio_framework_value_native_owned::native_decoding::OriginalWorkAuthority::new(ScopedWork);let((poll,held),born,released)=semio_framework_trace_memory_testing::observe_backing(||work.with_loan(&mut (),|loan|native.with_work_recipient(loan,|native|Ok::<_,ValueError>(owner.step_scoped_local_batch(&source,native,4096,grant,16)))).unwrap().unwrap());let turn=match poll{RetainedWorkPoll::Complete(turn)=>turn,RetainedWorkPoll::Pending{..}=>panic!("prefix was lost")};let progress=turn.result.unwrap();let(remaining,body,units,demand)=held.expect("later Pending keeps its exact quote");assert_eq!((progress.copied_items,progress.retained_capacity_bytes,born,released),(1,1,1,0));assert_eq!(remaining.maximum_items,grant.maximum_items-1);assert_eq!(remaining.maximum_capacity_bytes,grant.maximum_capacity_bytes-1);assert_eq!((body,units),(4096,14));assert_eq!(demand.capacity_bytes,0);
 for _ in 0..1000{if owner.terminal_is_empty(){break}let(poll,born,released)=funded_invoked(stock(),|effect|semio_framework_trace_memory_testing::observe_backing(||owner.close_poll(4096,effect)));let progress=match poll{RetainedWorkPoll::Complete(turn)=>turn.result.unwrap().progress(),RetainedWorkPoll::Pending{..}=>Default::default()};assert_eq!((born,released),(progress.retained_capacity_bytes,progress.released_bytes));}assert!(owner.terminal_is_empty());
}
#[test]
fn scoped_record_marker_is_a_proven_part_of_the_batch(){
 let law:serde_json::Value=serde_json::from_str(include_str!("🔣️cancel-batch.json")).unwrap();let marked=law["allocationMarker"].as_u64().unwrap() as usize;let total=law["allocationTotal"].as_u64().unwrap() as usize;let reported=RetainedCloneProgress{retained_capacity_bytes:total,..Default::default()};
 assert!(validate_record_allocation(Some(marked),Default::default(),reported,Some(total)).is_ok());assert!(validate_record_allocation(Some(total+1),Default::default(),reported,Some(total)).is_err());assert!(validate_record_allocation(Some(marked),Default::default(),reported,Some(total-1)).is_err());assert!(validate_record_allocation(Some(marked),RetainedCloneProgress{retained_capacity_bytes:1,..Default::default()},reported,Some(total)).is_err());
}
#[test]
fn scoped_record_pack_charges_its_full_observed_backing_once(){
 let source=wire(&OriginalRecord{text:"scoped Pack backing".into(),items:vec!["one".into(),"two".into()]});let mut observer=|_|true;let mut native=NativeDecodeControl::new(64<<20,&mut observer);let(mut owner,_)=OriginalSnapshotRecordReceiving::<OriginalRecord>::admit(&source,"test.original",PackLimits::default(),&native,stock()).unwrap().unwrap();let mut work=semio_framework_value_native_owned::native_decoding::OriginalWorkAuthority::new(ScopedWork);let mut physical=semio_framework_value_native_owned::native_decoding::OriginalConstructionAuthority::new(crate::original_close::ConstructionStock::new(stock()));let(mut charged,mut observed)=(0usize,0usize);
 for _ in 0..10000{if owner.record_is_ready(){break}let before=native.owned_bytes();let(turn,born,released)=semio_framework_trace_memory_testing::observe_backing(||work.with_loan(&mut (),|loan|native.with_work_recipient(loan,|native|physical.with_loan(&mut (),|loan|native.with_construction_recipient(loan,|native|Ok::<_,ValueError>(owner.step_scoped_record(&source,native,4096,65536))))?)).unwrap().unwrap());let progress=turn.result.unwrap();assert_eq!((born,released),(progress.retained_capacity_bytes,progress.released_bytes));assert_eq!(native.owned_bytes()-before,progress.retained_capacity_bytes);charged+=progress.retained_capacity_bytes;observed+=born;}
 assert!(owner.record_is_ready());assert!(charged>0);assert_eq!(charged,observed);assert_eq!(physical.into_recipient().ok().unwrap().submitted.retained_capacity_bytes,charged);
 for _ in 0..10000{if owner.record.as_ref().is_some_and(|record|record.terminal_is_empty())&&owner.generic.terminal_is_empty(){break}let(progress,born,released)=close_once(&mut owner);assert_eq!((born,released),(progress.retained_capacity_bytes,progress.released_bytes));}
 assert!(owner.record.as_ref().is_some_and(|record|record.terminal_is_empty()));let demand=owner.close_demands(1).unwrap();assert_eq!(demand.copy_bytes,std::mem::size_of::<bool>());let exact=RetainedCloneGrant{maximum_copy_bytes:demand.copy_bytes,..stock()};let(poll,born,released)=funded_invoked(exact,|effect|{let mut effect=effect.reborrow(exact,1).unwrap();semio_framework_trace_memory_testing::observe_backing(||owner.close_poll(1,&mut effect))});let progress=match poll{RetainedWorkPoll::Complete(turn)=>turn.result.unwrap().progress(),RetainedWorkPoll::Pending{..}=>panic!("terminal header clear parked")};assert_eq!((progress.copied_items,progress.copied_bytes,born,released),(1,demand.copy_bytes,0,0));assert!(owner.record.is_none());
 for _ in 0..10000{if owner.terminal_is_empty(){break}let(progress,born,released)=close_once(&mut owner);assert_eq!((born,released),(progress.retained_capacity_bytes,progress.released_bytes));}assert!(owner.terminal_is_empty());
}
#[derive(semio_framework_dsl_record_derive::DslRecord,semio_framework_value::RetireOwned)]
struct LazyRecord{text:String}
struct LazyCursor{closed:bool}
static LAZY_BIRTHS:std::sync::atomic::AtomicUsize=std::sync::atomic::AtomicUsize::new(0);
static LAZY_CLOSES:std::sync::atomic::AtomicUsize=std::sync::atomic::AtomicUsize::new(0);
impl semio_framework_dsl_record::receiving::owned::DslOwnedReceivingField for LazyRecord{type Cursor=LazyCursor;fn receiving_cursor()->Self::Cursor{LAZY_BIRTHS.fetch_add(1,std::sync::atomic::Ordering::SeqCst);LazyCursor{closed:false}}}
impl semio_framework_dsl_record::receiving::owned::DslOwnedReceivingRecord for LazyRecord{}
impl semio_framework_dsl_record::receiving::owned::OwnedFieldReceiving<LazyRecord> for LazyCursor{
 fn demands(&self,_:&Option<FieldValue>,_:usize)->Result<RetirementDemand,ValueError>{Ok(Default::default())}
 fn select_advance(&self,_:&Option<FieldValue>,_:usize,_:u64)->Result<OwnedAdvanceSelection,ValueError>{Ok(OwnedAdvanceSelection::Local{work:1})}
 fn advance_local(&mut self,_:&mut Option<FieldValue>,_:usize,_:&mut RetainedAllocationEffect<'_>)->semio_framework_dsl_record::receiving::owned::OwnedPoll{RetainedWorkPoll::Pending{work:0}}
 fn is_ready(&self)->bool{false}
 fn take_into(&mut self,_:&mut Option<LazyRecord>,_:&mut RetainedAllocationEffect<'_>)->semio_framework_dsl_record::receiving::owned::OwnedTake{RetainedWorkPoll::Pending{work:0}}
 fn close_demands(&self,_:usize)->Result<RetirementDemand,ValueError>{Ok(RetirementDemand{depth:1,..Default::default()})}
 fn close_work_demand(&self,_:usize)->Result<u64,ValueError>{Ok(1)}
 fn close_step(&mut self,effect:&mut RetainedAllocationEffect<'_>)->semio_framework_dsl_record::receiving::owned::OwnedClose{assert!(effect.performed(1).unwrap());self.closed=true;LAZY_CLOSES.fetch_add(1,std::sync::atomic::Ordering::SeqCst);RetainedWorkPoll::Complete(RetainedWorkOutcome{result:Ok(RetainedCloneProgress{copied_items:1,..Default::default()}),work:1})}
 fn terminal_is_empty(&self)->bool{self.closed}
}
#[test]
fn typed_cursor_birth_is_paid_and_skipped_for_generic_paths(){
 let law:serde_json::Value=serde_json::from_str(include_str!("🔣️cancel-batch.json")).unwrap();let births=law["lazyBirths"].as_u64().unwrap() as usize;LAZY_BIRTHS.store(0,std::sync::atomic::Ordering::SeqCst);LAZY_CLOSES.store(0,std::sync::atomic::Ordering::SeqCst);let source=wire(&OriginalRecord{text:"lazy".into(),items:Vec::new()});let mut observer=|_|true;let mut native=NativeDecodeControl::new(64<<20,&mut observer);
 for projection in [false,true]{let(mut owner,_)=OriginalSnapshotRecordReceiving::<LazyRecord>::admit(&source,"test.original",PackLimits::default(),&native,stock()).unwrap().unwrap();if projection{owner.phase=3;*owner.generic.value=Some(FieldValue::Record(Default::default()));let mut record=None;owner.take_record_into(&mut record,stock()).unwrap();assert!(record.is_some());retire(record.take().unwrap(),stock());}for _ in 0..1000{if owner.terminal_is_empty(){break}let(poll,born,released)=funded_invoked(stock(),|effect|semio_framework_trace_memory_testing::observe_backing(||owner.close_poll(4096,effect)));let progress=match poll{RetainedWorkPoll::Complete(turn)=>turn.result.unwrap().progress(),RetainedWorkPoll::Pending{..}=>Default::default()};assert_eq!((born,released),(progress.retained_capacity_bytes,progress.released_bytes));}assert!(owner.terminal_is_empty());}assert_eq!(LAZY_BIRTHS.load(std::sync::atomic::Ordering::SeqCst),0);assert_eq!(LAZY_CLOSES.load(std::sync::atomic::Ordering::SeqCst),0);
 let(mut owner,_)=OriginalSnapshotRecordReceiving::<LazyRecord>::admit(&source,"test.original",PackLimits::default(),&native,stock()).unwrap().unwrap();owner.phase=3;*owner.generic.value=Some(FieldValue::Record(Default::default()));let demand=owner.demands(&source,4096).unwrap();let denied=RetainedCloneGrant{maximum_copy_bytes:demand.copy_bytes-1,..stock()};let turn=funded_invoked(denied,|effect|{let mut exact=effect.reborrow(denied,1).unwrap();owner.step_local_poll(&source,&mut native,4096,&mut exact)});assert!(matches!(turn,RetainedWorkPoll::Complete(RetainedWorkOutcome{result:Ok(progress),..}) if progress==Default::default()));assert_eq!(LAZY_BIRTHS.load(std::sync::atomic::Ordering::SeqCst),0);
 let(poll,born,released)=funded_invoked(stock(),|effect|semio_framework_trace_memory_testing::observe_backing(||owner.step_local_poll(&source,&mut native,4096,effect)));let turn=match poll{RetainedWorkPoll::Complete(turn)=>turn,RetainedWorkPoll::Pending{..}=>panic!("header birth parked")};let progress=turn.result.unwrap();assert_eq!((progress.copied_items,progress.copied_bytes,turn.work),(1,demand.copy_bytes,1));assert_eq!((born,released),(0,0));assert_eq!(LAZY_BIRTHS.load(std::sync::atomic::Ordering::SeqCst),births);
 for _ in 0..1000{if owner.terminal_is_empty(){break}let(poll,born,released)=funded_invoked(stock(),|effect|semio_framework_trace_memory_testing::observe_backing(||owner.close_poll(4096,effect)));let progress=match poll{RetainedWorkPoll::Complete(turn)=>turn.result.unwrap().progress(),RetainedWorkPoll::Pending{..}=>Default::default()};assert_eq!((born,released),(progress.retained_capacity_bytes,progress.released_bytes));}assert!(owner.terminal_is_empty());assert_eq!(LAZY_CLOSES.load(std::sync::atomic::Ordering::SeqCst),births);
}
