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
 assert_eq!(owner.position,2);owner.take_into(&mut output,stock()).unwrap();assert_eq!(output.as_ref(),Some(&expected));while !owner.terminal_is_empty(){let poll=funded_invoked(stock(),|effect|owner.close_poll(4096,effect));if let RetainedWorkPoll::Complete(turn)=poll{turn.result.unwrap();}}retire(output.take().unwrap(),stock());
}
/// 🧮 Validates every authored checkpoint before yielding output from the originally allocated box.
#[test]
fn boxed_validated_snapshot_keeps_output_until_every_checkpoint_is_funded() {
 fn checkpoint(value:&OriginalRecord, position:usize)->Result<bool,ValueError>{
  match position {
   0 => { assert_eq!(value.text,"boxed checkpoint"); Ok(false) },
   1 => { assert_eq!(value.items.first().map(String::as_str),Some("retained")); Ok(false) },
   2 => Ok(true),
   _ => Err(ValueError::invariant("unexpected boxed validation checkpoint")),
  }
 }
 let case:serde_json::Value=serde_json::from_str(include_str!("🔣️checkpoint.json")).unwrap();
 let positions:Vec<usize>=serde_json::from_value(case["positions"].clone()).unwrap();
 let ready_after=case["readyAfter"].as_u64().unwrap() as usize;
 let value=OriginalRecord{text:"boxed checkpoint".into(),items:vec!["retained".into()]};
 let source=wire(&value);
 let mut observer=|_|true;
 let mut native=NativeDecodeControl::new(64<<20,&mut observer);
 let admission=funded_invoked(stock(),|effect|ValidatedSnapshotRecordReceiving::admit_box(&source,"test.original",PackLimits::default(),&native,effect,checkpoint));
 let (mut owner,_)=admission.result.unwrap().unwrap();
 let mut output=None;
 let mut observed=Vec::new();
 let denied=RetainedCloneGrant{maximum_copy_bytes:0,..stock()};
 for _ in 0..100000 {
  if owner.is_ready(){break}
  assert_eq!(owner.take_into(&mut output,stock()).unwrap(),Default::default());
  if owner.receiver.is_ready(){
   let position=owner.position;
   let refused=funded_invoked(denied,|effect|owner.step_poll(&source,&mut native,4096,effect));
   assert_eq!(owner.position,position);
   assert!(!owner.is_ready());
   if let RetainedWorkPoll::Complete(turn)=refused{assert_eq!(turn.result.unwrap(),Default::default());}
   observed.push(position);
  }
  let paid=funded_invoked(stock(),|effect|owner.step_poll(&source,&mut native,4096,effect));
  if let RetainedWorkPoll::Complete(turn)=paid{turn.result.unwrap();}
 }
 assert!(owner.is_ready());
 assert_eq!(observed,positions);
 assert_eq!(observed.len(),ready_after);
 owner.take_into(&mut output,stock()).unwrap();
 assert_eq!(output.as_ref(),Some(&value));
 while !owner.terminal_is_empty(){
  let poll=funded_invoked(stock(),|effect|owner.close_poll(4096,effect));
  if let RetainedWorkPoll::Complete(turn)=poll{turn.result.unwrap();}
 }
 retire(output.take().unwrap(),stock());
 let release=ValidatedSnapshotRecordReceiving::<OriginalRecord>::box_birth_demand().capacity_bytes;
 let ((),born,released)=funded_invoked(stock(),|effect|semio_framework_trace_memory_testing::observe_backing(||{
  assert!(effect.performed(1).unwrap());
  drop(owner);
 }));
 assert_eq!((born,released),(0,release));
}

#[test]
fn validated_snapshot_box_birth_denial_and_release_match_real_backing(){
 fn checkpoint(_:&OriginalRecord,_:usize)->Result<bool,ValueError>{Ok(true)}
 let source=wire(&OriginalRecord{text:"box".into(),items:Vec::new()});let mut observer=|_|true;let native=NativeDecodeControl::new(64<<20,&mut observer);let demand=ValidatedSnapshotRecordReceiving::<OriginalRecord>::box_birth_demand();let denied=RetainedCloneGrant{maximum_capacity_bytes:demand.capacity_bytes-1,..stock()};
 let(turn,born,released)=funded_invoked(denied,|effect|semio_framework_trace_memory_testing::observe_backing(||ValidatedSnapshotRecordReceiving::<OriginalRecord>::admit_box(&source,"test.original",PackLimits::default(),&native,effect,checkpoint)));assert!(turn.result.unwrap().is_none());assert_eq!((born,released),(0,0));
 let(turn,born,released)=funded_invoked(stock(),|effect|semio_framework_trace_memory_testing::observe_backing(||ValidatedSnapshotRecordReceiving::<OriginalRecord>::admit_box(&source,"test.original",PackLimits::default(),&native,effect,checkpoint)));let(mut owner,progress)=turn.result.unwrap().unwrap();assert_eq!((born,released),(progress.retained_capacity_bytes,progress.released_bytes));assert!(progress.fits(stock()));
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
 owner.phase=3;*owner.generic.value=Some(FieldValue::Record(Default::default()));
 let(poll,born,released)=funded_invoked(stock(),|effect|semio_framework_trace_memory_testing::observe_backing(||owner.step_local_poll(&source,&mut native,4096,effect)));
 assert!(matches!(poll,RetainedWorkPoll::Pending{work:7}));assert_eq!((born,released),(0,0));assert_eq!(owner.phase,3);
 let(poll,born,released)=funded_invoked(stock(),|effect|semio_framework_trace_memory_testing::observe_backing(||owner.step_poll(&source,&mut native,4096,effect)));
 assert!(matches!(poll,RetainedWorkPoll::Pending{work:7}));assert_eq!((born,released),(0,0));assert_eq!(owner.phase,3);
 retire(owner,stock());
}
