//! 📚️ The paged JSON sink obeys the shared neutral wire and every funding boundary.
use super::*;
use semio_framework_pack_json::JsonBorrowedPagedOutput;
use semio_framework_value::{RetainedAllocationEffect,RetainedCloneProgress,RetainedCloneStep,RetainedWorkOutcome,ValueError};

fn wide()->RetainedCloneGrant{RetainedCloneGrant{maximum_items:4096,maximum_copy_bytes:1<<20,maximum_capacity_bytes:1<<20,maximum_release_bytes:1<<20,maximum_depth:4096}}
fn tick(owner:&mut JsonBorrowedPagedOutput,source:&impl semio_framework_pack_json::JsonWriteSource,payer:&mut Authorities,g:RetainedCloneGrant)->Result<RetainedCloneStep,ValueError>{
 let mut callback=|_|true;let mut decode=semio_framework_value::NativeDecodeControl::new(1<<20,&mut callback);let mut accept=|_|true;let mut control=NativeEncodeControl::new_retained(&mut accept);
 let(result,heap)=observe_heap(||payer.effect(&mut decode,g,WORK,|_,effect|owner.advance(source,4096,effect,&mut control)));
 let p=match &result{Ok(step)=>step.progress(),Err(error)=>error.retained_progress()};assert!(p.fits(g));assert_eq!((heap.requested_bytes,heap.released_bytes),(p.retained_capacity_bytes,p.released_bytes));result
}
struct PagedCloser<'a>{owner:&'a mut JsonBorrowedPagedOutput,turn:semio_framework_value_testing_admission::OriginalSourceTurnIdentity}
impl semio_framework_value_testing_admission::OriginalEffectProducer for PagedCloser<'_>{
 type Output=RetainedCloneStep;type Failure=semio_framework_value::OriginalRetirementFailure;type Context<'turn,'source>=() where 'source:'turn;
 fn validate_context<'turn,'source>(&self,_:&())->Result<(),ValueError>where 'source:'turn{Ok(())}
 fn source_turn<'turn,'source>(&self,_:&())->Option<semio_framework_value_testing_admission::OriginalSourceTurnIdentity>where 'source:'turn{Some(self.turn)}
 fn receive<'r,'turn,'source>(&mut self,_:&mut (),effect:&mut RetainedAllocationEffect<'_>,reply:semio_framework_value_testing_admission::OriginalEffectReply<'r,Self::Output,Self::Failure>)->Result<semio_framework_value_testing_admission::OriginalEffectReplyComplete<'r,Self::Output,Self::Failure>,ValueError>where 'source:'turn{match self.owner.close_step(4096,effect){RetainedWorkPoll::Complete(turn)=>Ok(reply.complete(turn.result)),RetainedWorkPoll::Pending{..}=>Ok(reply.pending())}}
 fn recover<'r,'turn,'source>(&mut self,_:&mut (),_:&mut RetainedAllocationEffect<'_>,_:semio_framework_value_testing_admission::OriginalEffectReply<'r,Self::Output,Self::Failure>)->Result<semio_framework_value_testing_admission::OriginalEffectReplyComplete<'r,Self::Output,Self::Failure>,ValueError>where 'source:'turn{Err(ValueError::invariant("synchronous paged close has no pending action"))}
}
fn close(owner:&mut JsonBorrowedPagedOutput,payer:&mut Authorities){
 let mut callback=|_|true;let mut control=semio_framework_value::NativeDecodeControl::new(1<<20,&mut callback);
 let cancellation=payer.effect(&mut control,wide(),WORK,|_,effect|owner.cancel(effect)).unwrap().expect("funded cancellation");assert_eq!(cancellation.copied_items,1);
 type Producer<'o>=semio_framework_value_testing_admission::OriginalEffectAuthority<PagedCloser<'o>>;
 for _ in 0..65536{if owner.terminal_is_empty(){return}let turn=payer.turn.identity();let result=payer.effect(&mut control,wide(),WORK,|_,effect|{let mut authority=Some(Producer::new(PagedCloser{owner:&mut *owner,turn}));let mut action=None;assert!(authority.as_mut().unwrap().drive(&mut (),effect,&mut action)?);let mut output=None;let _=authority.as_mut().unwrap().transfer_reply_into(&(),&mut action,&mut output,effect).result?.expect("close reply");let mut producer=None;let _=Producer::transfer_producer(&mut authority,&(),&mut producer,effect).result?.expect("close producer");drop(producer.take());output.expect("close result").map_err(|_|ValueError::invariant("close refusal"))});result.unwrap();}panic!("paged JSON did not close")
}
#[test]
fn paged_output_matches_shared_wire_with_denials_and_cancel(){
 let law:serde_json::Value=serde_json::from_str(include_str!("../../../🧪️tests/🫗️sink/🔣️.json")).unwrap();
 for row in law["cases"].as_array().unwrap(){let json=serde_json::to_string(&row["input"]).unwrap();let source=semio_framework_pack_json::to_dsl_value(&semio_framework_pack_json::parse(&json,semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap());let mut owner=JsonBorrowedPagedOutput::new(8,4096).unwrap();let mut payer=Authorities::new();
  for denied in [RetainedCloneGrant{maximum_items:0,..wide()},RetainedCloneGrant{maximum_copy_bytes:0,..wide()},RetainedCloneGrant{maximum_capacity_bytes:0,..wide()},RetainedCloneGrant{maximum_depth:0,..wide()}]{assert_eq!(tick(&mut owner,&source,&mut payer,denied).unwrap().progress(),Default::default());assert_eq!(owner.written_bytes(),0);}
  for _ in 0..65536{if owner.output_ready(){break}tick(&mut owner,&source,&mut payer,wide()).unwrap();}assert!(owner.output_ready());let bytes=owner.completed().unwrap();let actual:Vec<_>=(0..bytes.len()).map(|i|*bytes.retained_bytes().get(i).unwrap()).collect();assert_eq!(actual,row["expected"].as_str().unwrap().as_bytes());close(&mut owner,&mut payer);
 }
}

#[test]
fn canceled_prefix_and_source_failure_remain_private_until_close(){
 let source=semio_framework_value::DslValue::String("snow 雪 ".repeat(12));
 for cut in [0,1,2,7,30,100]{let mut owner=JsonBorrowedPagedOutput::new(8,4096).unwrap();let mut payer=Authorities::new();for _ in 0..cut{if owner.output_ready(){break}tick(&mut owner,&source,&mut payer,wide()).unwrap();}assert!(!owner.output_ready());assert!(owner.completed().is_none());close(&mut owner,&mut payer);}
 let mut owner=JsonBorrowedPagedOutput::new(8,3).unwrap();let mut payer=Authorities::new();let mut refused=false;for _ in 0..1000{match tick(&mut owner,&source,&mut payer,wide()){Ok(_)=>{},Err(_)=>{refused=true;break}}}assert!(refused);assert!(!owner.output_ready());assert!(owner.completed().is_none());close(&mut owner,&mut payer);
}

#[test]
fn cursor_action_pays_exact_original_work(){
 let source=semio_framework_value::DslValue::Null;let mut owner=JsonBorrowedPagedOutput::new(8,4096).unwrap();let mut payer=Authorities::new();let mut callback=|_|true;let mut decode=semio_framework_value::NativeDecodeControl::new(1<<20,&mut callback);let mut accept=|_|true;let mut control=NativeEncodeControl::new_retained(&mut accept);
 let ((result,actual_work),heap)=observe_heap(||payer.effect(&mut decode,wide(),WORK,|_,effect|{let before=effect.performed_boundary();let result=owner.advance(&source,1,effect,&mut control);(result,effect.performed_since(before).unwrap())}));let p=result.unwrap().progress();assert_eq!(actual_work,2);assert!(p.retained_capacity_bytes>0);assert_eq!((heap.requested_bytes,heap.released_bytes),(p.retained_capacity_bytes,p.released_bytes));
 close(&mut owner,&mut payer);
}
