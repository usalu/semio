use semio_framework_pack_json::JsonBorrowedPagesCursor;
use semio_framework_value::NativeEncodeControl;
use semio_framework_value::{RetainedCloneGrant,RetainedCloneProgress,RetainedCloneStep,RetainedWorkOutcome,RetainedWorkPoll,ValueError,paged::PagedBytes,retirement::controlled::ControlledRetirement};
use semio_framework_value::retained_clone::{OriginalEffectAuthority,OriginalEffectProducer,OriginalEffectReply,OriginalEffectReplyComplete,OriginalSourceTurnIdentity};
use semio_framework_value::RetainedAllocationEffect;
use semio_framework_value_testing_effect_bank::{EffectBank,Wallet};
use semio_framework_value_testing_allocator::observe_retirement_allocations as observed;
struct Invoked<F,R>{op:Option<F>,out:Option<R>}
impl<F:FnOnce(&mut RetainedAllocationEffect<'_>)->R,R> OriginalEffectProducer for Invoked<F,R>{
 type Output=RetainedCloneStep;type Failure=ValueError;type Context<'a,'b>=() where 'b:'a;
 fn validate_context<'a,'b>(&self,_:&())->Result<(),ValueError>where 'b:'a{Ok(())}
 fn source_turn<'a,'b>(&self,_:&())->Option<OriginalSourceTurnIdentity>where 'b:'a{None}
 fn receive<'r,'a,'b>(&mut self,_:&mut (),effect:&mut RetainedAllocationEffect<'_>,reply:OriginalEffectReply<'r,RetainedCloneStep,ValueError>)->Result<OriginalEffectReplyComplete<'r,RetainedCloneStep,ValueError>,ValueError>where 'b:'a{self.out=Some((self.op.take().unwrap())(effect));Ok(reply.complete(Ok(RetainedCloneStep::Complete(Default::default()))))}
 fn recover<'r,'a,'b>(&mut self,_:&mut (),_:&mut RetainedAllocationEffect<'_>,_:OriginalEffectReply<'r,RetainedCloneStep,ValueError>)->Result<OriginalEffectReplyComplete<'r,RetainedCloneStep,ValueError>,ValueError>where 'b:'a{Err(ValueError::invariant("fixture recovery absent"))}
}
fn invoked<R>(effect:&mut RetainedAllocationEffect<'_>,op:impl FnOnce(&mut RetainedAllocationEffect<'_>)->R)->R{
 let mut authority=OriginalEffectAuthority::new(Invoked{op:Some(op),out:None});let mut action=None;assert!(authority.drive(&mut (),effect,&mut action).unwrap());let mut answer=None;action.as_mut().unwrap().transfer_reply(&mut answer).unwrap();authority.finish(&mut action).unwrap();assert!(answer.unwrap().is_ok());authority.into_producer().ok().unwrap().out.unwrap()
}
fn bank()->EffectBank{let stock=RetainedCloneGrant{maximum_items:10_000_000,maximum_copy_bytes:1<<34,maximum_capacity_bytes:1<<28,maximum_release_bytes:1<<28,maximum_depth:4096};EffectBank::new(Wallet::new(stock,100_000_000))}
fn grant()->RetainedCloneGrant{RetainedCloneGrant{maximum_items:2,maximum_copy_bytes:1048576,maximum_capacity_bytes:16777216,maximum_release_bytes:1048576,maximum_depth:4096}}
fn settled<T,E:std::fmt::Debug>(poll:RetainedWorkPoll<T,E>)->(T,u128){let RetainedWorkPoll::Complete(turn)=poll else{panic!("pending")};(turn.result.unwrap(),turn.work)}

#[test]
fn paged_sink_matches_independent_canonical_json_and_closes_under_original_wallet(){
 let law:serde_json::Value=serde_json::from_str(include_str!("🔣️.json")).unwrap();let source=law["prefix"].as_str().unwrap().repeat(law["prefixRepeat"].as_u64().unwrap() as usize)+&law["suffix"].as_str().unwrap().repeat(law["suffixRepeat"].as_u64().unwrap() as usize);let expected=serde_json::to_string(&source).unwrap().into_bytes();let cuts=law["cancelCuts"].as_array().unwrap().iter().map(|v|v.as_u64().unwrap() as usize).chain([usize::MAX]);
 for cut in cuts{
  let input=semio_framework_value::DslValue::String(source.clone());let mut output=PagedBytes::<{usize::MAX}>::default();let mut cursor=JsonBorrowedPagesCursor::empty(8).unwrap();let mut wallet=bank();let mut callback=|_|true;let mut control=NativeEncodeControl::new_retained(&mut callback);let mut turns=0;
  while !cursor.is_complete()&&turns<cut&&turns<200000{
   if [0,5,100,8192].contains(&turns){let d=cursor.next_demands(&output,grant().maximum_copy_bytes).unwrap();for axis in 0..4{let mut denied=grant();match axis{0=>denied.maximum_items=0,1 if d.copy_bytes>0=>denied.maximum_copy_bytes=d.copy_bytes-1,2 if d.capacity_bytes>0=>denied.maximum_capacity_bytes=d.capacity_bytes-1,3 if d.depth>0=>denied.maximum_depth=d.depth-1,_=>continue}let quote=cursor.next_demands(&output,denied.maximum_copy_bytes).unwrap();if semio_framework_value::retained_clone::retained_clone_grant_admits(denied,quote){continue}let before=output.len();let ((poll,_),heap)=observed(||wallet.run(denied,4096,|effect|invoked(effect,|effect|RetainedWorkPoll::Complete(cursor.step(&input,&mut output,&mut control,effect)))));let(step,work)=settled(poll);assert_eq!(work,0);assert_eq!(step.progress,Default::default());assert_eq!(heap,(0,0));assert_eq!(output.len(),before);wallet.post(step.progress,denied,heap);assert_eq!(wallet.take_admitted(),None);}}
   turns+=1;let g=grant();let ((poll,_),heap)=observed(||wallet.run(g,4096,|effect|invoked(effect,|effect|{let turn=cursor.step(&input,&mut output,&mut control,effect);RetainedWorkPoll::Complete(turn)})));let (step,_)=settled(poll);let p=step.progress;wallet.post(p,g,heap);assert_eq!(wallet.take_admitted(),Some(true));}
  if cut==usize::MAX{assert!(cursor.is_complete());assert_eq!(output.iter().collect::<Vec<_>>(),expected)}else{assert!(expected.starts_with(&output.iter().collect::<Vec<_>>()))}
  let mut closed=0;while !cursor.terminal_is_empty()&&closed<100000{closed+=1;let g=grant();let ((poll,_),heap)=observed(||wallet.run(g,4096,|effect|invoked(effect,|effect|cursor.close_step(effect))));let(step,_)=settled(poll);wallet.post(step.progress(),g,heap);assert_eq!(wallet.take_admitted(),Some(true));}assert!(cursor.terminal_is_empty());
  let mut owner=ControlledRetirement::new(output).unwrap_or_else(|_|panic!("output"));let mut closed=0;while !owner.terminal_is_empty()&&closed<100000{closed+=1;let g=grant();let ((poll,_),heap)=observed(||wallet.run(g,4096,|effect|invoked(effect,|effect|owner.step(g.maximum_copy_bytes,effect))));let(step,_)=settled(poll);wallet.post(step.progress(),g,heap);assert_eq!(wallet.take_admitted(),Some(true));}assert!(owner.terminal_is_empty());
 }
}

use semio_framework_pack_json::{JsonBorrowedTextPairs,JsonTextPairSource};
use semio_framework_value::paged::{PagedUtf8,Utf8Text};
struct PairFixture(Vec<(String,PagedUtf8<{usize::MAX}>)>);
impl JsonTextPairSource for PairFixture{fn pair_count(&self)->usize{self.0.len()}fn pair_at(&self,index:usize)->Option<(&str,&dyn Utf8Text)>{self.0.get(index).map(|(key,value)|(key.as_str(),value as &dyn Utf8Text))}}
#[test]fn borrowed_text_pairs_emit_canonical_ordered_tuple_arrays(){
 let law:serde_json::Value=serde_json::from_str(include_str!("📃pairs.json")).unwrap();
 for row in law["cases"].as_array().unwrap(){let entries=PairFixture(row.as_array().unwrap().iter().map(|pair|(pair[0].as_str().unwrap().to_owned(),PagedUtf8::try_from_str(pair[1].as_str().unwrap()).unwrap())).collect());let input=JsonBorrowedTextPairs::new(&entries);let expected=serde_json::to_vec(row).unwrap();
  for cut in [0,5,50,usize::MAX]{let mut output=PagedBytes::<{usize::MAX}>::default();let mut cursor=JsonBorrowedPagesCursor::empty(8).unwrap();let mut wallet=bank();let mut callback=|_|true;let mut control=NativeEncodeControl::new_retained(&mut callback);let mut turns=0;
   while !cursor.is_complete()&&turns<cut&&turns<100000{turns+=1;let g=grant();let((poll,_),heap)=observed(||wallet.run(g,4096,|effect|invoked(effect,|effect|RetainedWorkPoll::Complete(cursor.step(&input,&mut output,&mut control,effect)))));let(step,_)=settled(poll);wallet.post(step.progress,g,heap);assert_eq!(wallet.take_admitted(),Some(true));}
   if cut==usize::MAX{assert!(cursor.is_complete());assert_eq!(output.iter().collect::<Vec<_>>(),expected)}else{assert!(expected.starts_with(&output.iter().collect::<Vec<_>>()))}
   while !cursor.terminal_is_empty(){let g=grant();let((poll,_),heap)=observed(||wallet.run(g,4096,|effect|invoked(effect,|effect|cursor.close_step(effect))));let(step,_)=settled(poll);wallet.post(step.progress(),g,heap);assert_eq!(wallet.take_admitted(),Some(true));}
   let mut owner=ControlledRetirement::new(output).unwrap_or_else(|_|panic!("output"));while !owner.terminal_is_empty(){let g=grant();let((poll,_),heap)=observed(||wallet.run(g,4096,|effect|invoked(effect,|effect|owner.step(g.maximum_copy_bytes,effect))));let(step,_)=settled(poll);wallet.post(step.progress(),g,heap);assert_eq!(wallet.take_admitted(),Some(true));}
  }
 }
}

#[test]fn batched_writer_honors_yield_and_cancellation(){
 let source="plain safe bytes 雪 \"\\\n".repeat(16);let input=semio_framework_value::DslValue::String(source.clone());let expected=serde_json::to_vec(&source).unwrap();
 for cancel in [false,true]{let mut output=PagedBytes::<{usize::MAX}>::default();let mut cursor=JsonBorrowedPagesCursor::empty(8).unwrap();let mut wallet=bank();let alive=std::cell::Cell::new(true);let mut callback=|_|alive.get();let mut control=NativeEncodeControl::new_retained(&mut callback);let mut turns=0;
  while !cursor.is_complete()&&turns<10000{turns+=1;let mut g=grant();g.maximum_items=64;let mut allowed=2usize;if cancel&&output.len()>64{alive.set(false)}let((poll,_),heap)=observed(||wallet.run(g,4096,|effect|invoked(effect,|effect|RetainedWorkPoll::Complete(cursor.step_batch(&input,&mut output,&mut control,effect,256,&mut ||{if allowed==0{false}else{allowed-=1;true}})))));let RetainedWorkPoll::Complete(turn)=poll else{panic!("pending")};let progress=match &turn.result{Ok(step)=>step.progress,Err(error)=>error.retained_progress()};wallet.post(progress,g,heap);assert_eq!(wallet.take_admitted(),Some(true));if turn.result.is_err(){assert!(cancel);break}}
  if !cancel{assert!(cursor.is_complete());assert_eq!(output.iter().collect::<Vec<_>>(),expected)}else{assert!(!alive.get());assert!(expected.starts_with(&output.iter().collect::<Vec<_>>()))}
  while !cursor.terminal_is_empty(){let g=grant();let((poll,_),heap)=observed(||wallet.run(g,4096,|effect|invoked(effect,|effect|cursor.close_step(effect))));let(step,_)=settled(poll);wallet.post(step.progress(),g,heap);assert_eq!(wallet.take_admitted(),Some(true));}
  let mut owner=ControlledRetirement::new(output).unwrap_or_else(|_|panic!("output"));while !owner.terminal_is_empty(){let g=grant();let((poll,_),heap)=observed(||wallet.run(g,4096,|effect|invoked(effect,|effect|owner.step(g.maximum_copy_bytes,effect))));let(step,_)=settled(poll);wallet.post(step.progress(),g,heap);assert_eq!(wallet.take_admitted(),Some(true));}
 }
}
