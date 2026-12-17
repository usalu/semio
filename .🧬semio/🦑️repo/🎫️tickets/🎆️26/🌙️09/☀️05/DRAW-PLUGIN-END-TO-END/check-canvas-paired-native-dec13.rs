use typed_sequence::{CanvasLayerSequencePoll as P,CanvasTypedLayerSequence};
use semio_framework_value::{RetainedAllocationEffect,OriginalRetirementFailure,RetainedWorkPoll as R,ValueError};
use semio_framework_value_native_owned::native_decoding::{NativeDecodeControl,NativeReceivingEffect,NativeReceivingEffectPoll,OriginalEffectAuthority};
use semio_framework_value::RetirementDemand;
use semio_framework_value_native_owned::{OriginalEffectProducer,OriginalEffectReply,OriginalEffectReplyComplete,OriginalSourceTurnIdentity};

struct Call<'a,'b>{sequence:&'a mut CanvasTypedLayerSequence,control:&'a mut NativeDecodeControl<'b>,turn:Option<OriginalSourceTurnIdentity>,ready:&'a mut bool,retirement:&'a mut bool}
struct Producer;
impl Producer {
 fn run<'r>(call:&mut Call<'_,'_>,effect:&mut RetainedAllocationEffect<'_>,reply:OriginalEffectReply<'r,RetainedCloneStep,OriginalRetirementFailure>)->Result<OriginalEffectReplyComplete<'r,RetainedCloneStep,OriginalRetirementFailure>,ValueError>{
  Ok(match call.sequence.step_original(call.control,effect)?{
   P::Pending(progress)=>{reply.complete(Ok(RetainedCloneStep::Progress(progress)))},
   P::Retire(R::Pending{..})=>reply.pending(),
   P::Retire(R::Complete(turn))=>{*call.retirement=true;reply.complete(turn.result)},
   P::Ready=>{*call.ready=true;reply.complete(Ok(RetainedCloneStep::Progress(Default::default())))},
   P::Fault(_)|P::Closed=>panic!("unexpected sequence state"),
  })
 }
}
impl OriginalEffectProducer for Producer{
 type Output=RetainedCloneStep;type Failure=OriginalRetirementFailure;
 type Context<'a,'b>=Call<'a,'b> where 'b:'a;
 fn validate_context<'a,'b>(&self,_:&Self::Context<'a,'b>)->Result<(),ValueError> where 'b:'a{Ok(())}
 fn source_turn<'a,'b>(&self,c:&Self::Context<'a,'b>)->Option<OriginalSourceTurnIdentity> where 'b:'a{c.turn}
 fn receive<'r,'a,'b>(&mut self,c:&mut Self::Context<'a,'b>,e:&mut RetainedAllocationEffect<'_>,r:OriginalEffectReply<'r,Self::Output,Self::Failure>)->Result<OriginalEffectReplyComplete<'r,Self::Output,Self::Failure>,ValueError> where 'b:'a{Self::run(c,e,r)}
 fn recover<'r,'a,'b>(&mut self,c:&mut Self::Context<'a,'b>,e:&mut RetainedAllocationEffect<'_>,r:OriginalEffectReply<'r,Self::Output,Self::Failure>)->Result<OriginalEffectReplyComplete<'r,Self::Output,Self::Failure>,ValueError> where 'b:'a{Self::run(c,e,r)}
}

#[test]
fn paired_original_sequence(){
 let mut job=caller();let mut decoder=job.admitted_decoder();
 let mut source=Some("[{\"id\":\"base\"}]".to_string());let mut overlay=None;
 let mut sequence=job.turn(STOCK,|cx|{let(result,work)=cx.with_original_effect(STOCK,|_,e|CanvasTypedLayerSequence::begin_original(&mut source,&mut overlay,[9,10],CanvasRecordLayout::LayerArray,128,2,e))?.unwrap();let (sequence,progress)=result?.unwrap();receive_original_retained_work::<ValueError>(cx,RetainedWorkOutcome{result:Ok(RetainedCloneStep::Progress(progress)),work})?;Ok(sequence)}).unwrap();
 let mut frame=NativeReceivingEffect::<OriginalRetirementFailure>::default();
 let mut authority=OriginalEffectAuthority::new(Producer);
 let demand=RetirementDemand{copy_bytes:1<<20,capacity_bytes:0,release_bytes:1<<20,depth:128,..Default::default()};
 let mut ready=false;let mut retirement=false;
 for _ in 0..100000 {
  job.turn_with_decoder(STOCK,&mut decoder,|cx|{
   let mut outcome=None;
   assert!(cx.with_native_receiving(&mut outcome,|native,_|{
    let poll=native.receive_original_effect(demand,100000,&mut frame,&mut authority,|control,effect,authority,action|{
     let turn=effect.work_source_turn();authority.drive(&mut Call{sequence:&mut sequence,control,turn,ready:&mut ready,retirement:&mut retirement},effect,action)
    })?;
    match poll {NativeReceivingEffectPoll::Pending{..}=>{},NativeReceivingEffectPoll::Complete(turn)=>{if let Err(error)=turn.result {panic!("paired receiving failure: {:?}",error)}}}
    Ok(())
   })?);
   let scope=outcome.unwrap();assert!(scope.call.is_ok()&&scope.source_refusal.is_none(),"{}",scope.message());
   cx.settle_receiving_scope()?;Ok(())
  }).unwrap();
  if ready{break}
 }
 assert!(ready);
 let _=authority.into_producer().ok().unwrap();
 job.turn(STOCK,|cx|{let(result,work)=cx.with_original_effect(STOCK,|_,e|sequence.begin_close_original(e))?.unwrap();receive_original_retained_work::<ValueError>(cx,RetainedWorkOutcome{result:Ok(RetainedCloneStep::Progress(result?.unwrap())),work})?;Ok(())}).unwrap();
 let mut closed=false;
 for _ in 0..100000 {let done=job.turn(STOCK,|cx|{let(result,work)=cx.with_original_effect(STOCK,|_,e|sequence.close_step_original(e))?.unwrap();match result?{P::Pending(p)=>{receive_original_retained_work::<ValueError>(cx,RetainedWorkOutcome{result:Ok(RetainedCloneStep::Progress(p)),work})?;Ok(false)},P::Retire(R::Pending{work:inner})=>{assert_eq!(inner,work);receive_original_retained_work::<ValueError>(cx,RetainedWorkOutcome{result:Ok(RetainedCloneStep::Progress(Default::default())),work})?;Ok(false)},P::Retire(R::Complete(turn))=>{assert_eq!(turn.work,work);receive_original_retained_work(cx,turn)?;Ok(false)},P::Closed=>Ok(true),_=>panic!("unexpected close state")}}).unwrap();if done{closed=true;break}}
 assert!(closed);drop(sequence);
 for _ in 0..100000 {if decoder.terminal_is_empty(){break}job.turn(STOCK,|cx|cx.with_original_retirement(|cx|{decoder.retirement_demands(cx.retained_grant().maximum_copy_bytes)?;decoder.close_on_source(cx)?;Ok(())})).unwrap();}
 assert!(decoder.terminal_is_empty());drop(decoder);job.retire(STOCK);
}

#[test]
fn paired_retirement_receipt_recovers_after_cancel(){
 let mut job=caller();let mut decoder=job.admitted_decoder();job.retain_dispatch().unwrap();
 let mut source=Some("[{\"id\":\"base\"}]".to_string());let mut overlay=None;
 let mut sequence=job.turn(STOCK,|cx|{let(result,work)=cx.with_original_effect(STOCK,|_,e|CanvasTypedLayerSequence::begin_original(&mut source,&mut overlay,[9,10],CanvasRecordLayout::LayerArray,128,2,e))?.unwrap();let (sequence,progress)=result?.unwrap();receive_original_retained_work::<ValueError>(cx,RetainedWorkOutcome{result:Ok(RetainedCloneStep::Progress(progress)),work})?;Ok(sequence)}).unwrap();
 let mut frame=NativeReceivingEffect::<OriginalRetirementFailure>::default();
 let mut authority=OriginalEffectAuthority::new(Producer);
 let demand=RetirementDemand{copy_bytes:1<<20,capacity_bytes:0,release_bytes:1<<20,depth:128,..Default::default()};
 let mut ready=false;let mut retirement=false;let mut interrupted=false;
 for _ in 0..100000 {
  job.turn_with_decoder(STOCK,&mut decoder,|cx|{
   let mut outcome=None;
   assert!(cx.with_native_receiving(&mut outcome,|native,_|{
    let caught=std::panic::catch_unwind(std::panic::AssertUnwindSafe(||native.receive_original_effect(demand,100000,&mut frame,&mut authority,|control,effect,authority,action|{
     let turn=effect.work_source_turn();let result=authority.drive(&mut Call{sequence:&mut sequence,control,turn,ready:&mut ready,retirement:&mut retirement},effect,action)?;
     if retirement {panic!("interrupt the recorded retirement receipt")};Ok(result)
    })));
    match caught {Err(_)=>interrupted=true,Ok(Ok(_))=>{},Ok(Err(e))=>panic!("native receiving: {:?}",e)}
    Ok(())
   })?);
   let scope=outcome.unwrap();assert!(scope.call.is_ok()&&scope.source_refusal.is_none(),"{}",scope.message());
   cx.settle_receiving_scope()?;Ok(())
  }).unwrap();
  if interrupted{break}
 }
 assert!(interrupted);assert!(frame.has_pending_recovery());job.cancel().cancel_now();
 for _ in 0..100000 {
  if !frame.has_pending_recovery(){break}
  job.turn_with_decoder(STOCK,&mut decoder,|cx|cx.with_original_retirement(|cx|cx.recover_native_receiving(demand,|native|{
   match native.recover_original_effect(&mut frame,&mut authority,|control,effect,authority,action|{let turn=effect.work_source_turn();authority.drive(&mut Call{sequence:&mut sequence,control,turn,ready:&mut ready,retirement:&mut retirement},effect,action)}) {
    Ok(NativeReceivingEffectPoll::Pending{work})=>RetainedWorkOutcome{result:Ok(Default::default()),work},
    Ok(NativeReceivingEffectPoll::Complete(turn))=>RetainedWorkOutcome{result:Ok(turn.result.unwrap().progress()),work:turn.work},
    Err(error)=>RetainedWorkOutcome{result:Err(error.into()),work:0},
   }
  }))).unwrap();
 }
 assert!(!frame.has_pending_recovery());let _=authority.into_producer().ok().unwrap();
 job.turn(STOCK,|cx|cx.with_original_retirement(|cx|{let(result,work)=cx.with_original_effect(STOCK,|_,e|sequence.begin_close_original(e))?.unwrap();receive_original_retained_work::<ValueError>(cx,RetainedWorkOutcome{result:Ok(RetainedCloneStep::Progress(result?.unwrap())),work})?;Ok(())})).unwrap();
 let mut closed=false;
 for _ in 0..100000 {let done=job.turn(STOCK,|cx|cx.with_original_retirement(|cx|{let(result,work)=cx.with_original_effect(STOCK,|_,e|sequence.close_step_original(e))?.unwrap();match result?{P::Pending(p)=>{receive_original_retained_work::<ValueError>(cx,RetainedWorkOutcome{result:Ok(RetainedCloneStep::Progress(p)),work})?;Ok(false)},P::Retire(R::Pending{work:inner})=>{assert_eq!(inner,work);receive_original_retained_work::<ValueError>(cx,RetainedWorkOutcome{result:Ok(RetainedCloneStep::Progress(Default::default())),work})?;Ok(false)},P::Retire(R::Complete(turn))=>{assert_eq!(turn.work,work);receive_original_retained_work(cx,turn)?;Ok(false)},P::Closed=>Ok(true),_=>panic!("unexpected close state")}})).unwrap();if done{closed=true;break}}
 assert!(closed);drop(sequence);
 for _ in 0..100000 {if decoder.terminal_is_empty(){break}job.turn(STOCK,|cx|cx.with_original_retirement(|cx|{decoder.retirement_demands(cx.retained_grant().maximum_copy_bytes)?;decoder.close_on_source(cx)?;Ok(())})).unwrap();}
 assert!(decoder.terminal_is_empty());drop(decoder);job.retire(STOCK);
}

#[test]
fn paired_helper_sequence(){
 let mut job=caller();let mut decoder=job.admitted_decoder();
 let mut source=Some("[{\"id\":\"base\"}]".to_string());let mut overlay=None;
 let mut sequence=job.turn(STOCK,|cx|{let(result,work)=cx.with_original_effect(STOCK,|_,e|CanvasTypedLayerSequence::begin_original(&mut source,&mut overlay,[9,10],CanvasRecordLayout::LayerArray,128,2,e))?.unwrap();let (sequence,progress)=result?.unwrap();receive_original_retained_work::<ValueError>(cx,RetainedWorkOutcome{result:Ok(RetainedCloneStep::Progress(progress)),work})?;Ok(sequence)}).unwrap();
 let mut frame=NativeReceivingEffect::<OriginalRetirementFailure>::default();
 let mut authority=OriginalEffectAuthority::new(crate::paired_helper::CanvasSequenceProducer::new(&sequence));
 let demand=RetirementDemand{copy_bytes:1<<20,capacity_bytes:0,release_bytes:1<<20,depth:128,..Default::default()};
 let mut ready=false;let mut capacity_checked=false;
 for _ in 0..100000 {
  job.turn_with_decoder(STOCK,&mut decoder,|cx|{
   let mut outcome=None;
   assert!(cx.with_native_receiving(&mut outcome,|native,_|{
    if !capacity_checked{let wrong=RetirementDemand{capacity_bytes:1,..demand};assert!(crate::paired_helper::CanvasSequenceProducer::step(native,&mut sequence,wrong,100000,&mut frame,&mut authority).is_err());assert!(!authority.has_pending_action());capacity_checked=true;}
    let poll=crate::paired_helper::CanvasSequenceProducer::step(native,&mut sequence,demand,100000,&mut frame,&mut authority)?;
    match poll {NativeReceivingEffectPoll::Pending{..}=>{},NativeReceivingEffectPoll::Complete(turn)=>{if let Err(error)=turn.result {panic!("paired receiving failure: {:?}",error)}}}
    Ok(())
   })?);
   let scope=outcome.unwrap();assert!(scope.call.is_ok()&&scope.source_refusal.is_none(),"{}",scope.message());
   cx.settle_receiving_scope()?;Ok(())
  }).unwrap();
  if matches!(sequence.status(),typed_sequence::CanvasTypedLayerStatus::Ready){ready=true;break}
 }
 assert!(ready&&capacity_checked);
 let _=authority.into_producer().ok().unwrap();
 job.turn(STOCK,|cx|{let(result,work)=cx.with_original_effect(STOCK,|_,e|sequence.begin_close_original(e))?.unwrap();receive_original_retained_work::<ValueError>(cx,RetainedWorkOutcome{result:Ok(RetainedCloneStep::Progress(result?.unwrap())),work})?;Ok(())}).unwrap();
 let mut closed=false;
 for _ in 0..100000 {let done=job.turn(STOCK,|cx|{let(result,work)=cx.with_original_effect(STOCK,|_,e|sequence.close_step_original(e))?.unwrap();match result?{P::Pending(p)=>{receive_original_retained_work::<ValueError>(cx,RetainedWorkOutcome{result:Ok(RetainedCloneStep::Progress(p)),work})?;Ok(false)},P::Retire(R::Pending{work:inner})=>{assert_eq!(inner,work);receive_original_retained_work::<ValueError>(cx,RetainedWorkOutcome{result:Ok(RetainedCloneStep::Progress(Default::default())),work})?;Ok(false)},P::Retire(R::Complete(turn))=>{assert_eq!(turn.work,work);receive_original_retained_work(cx,turn)?;Ok(false)},P::Closed=>Ok(true),_=>panic!("unexpected close state")}}).unwrap();if done{closed=true;break}}
 assert!(closed);drop(sequence);
 for _ in 0..100000 {if decoder.terminal_is_empty(){break}job.turn(STOCK,|cx|cx.with_original_retirement(|cx|{decoder.retirement_demands(cx.retained_grant().maximum_copy_bytes)?;decoder.close_on_source(cx)?;Ok(())})).unwrap();}
 assert!(decoder.terminal_is_empty());drop(decoder);job.retire(STOCK);
}


#[test]
fn paired_helper_receipt_recovers_after_cancel(){
 let mut job=caller();let mut decoder=job.admitted_decoder();job.retain_dispatch().unwrap();
 let mut source=Some("[{\"id\":\"base\"}]".to_string());let mut overlay=None;
 let mut sequence=job.turn(STOCK,|cx|{let(result,work)=cx.with_original_effect(STOCK,|_,e|CanvasTypedLayerSequence::begin_original(&mut source,&mut overlay,[9,10],CanvasRecordLayout::LayerArray,128,2,e))?.unwrap();let (sequence,progress)=result?.unwrap();receive_original_retained_work::<ValueError>(cx,RetainedWorkOutcome{result:Ok(RetainedCloneStep::Progress(progress)),work})?;Ok(sequence)}).unwrap();
 let mut frame=NativeReceivingEffect::<OriginalRetirementFailure>::default();
 let mut authority=OriginalEffectAuthority::new(crate::paired_helper::CanvasSequenceProducer::new(&sequence));
 let demand=RetirementDemand{copy_bytes:1<<20,capacity_bytes:0,release_bytes:1<<20,depth:128,..Default::default()};
 let mut ready=false;let mut retirement=false;let mut interrupted=false;
 for _ in 0..100000 {
  job.turn_with_decoder(STOCK,&mut decoder,|cx|{
   let mut outcome=None;
   assert!(cx.with_native_receiving(&mut outcome,|native,_|{
    let caught=std::panic::catch_unwind(std::panic::AssertUnwindSafe(||native.receive_original_effect(demand,100000,&mut frame,&mut authority,|control,effect,authority,action|{
     let turn=effect.work_source_turn();let result=authority.drive(&mut crate::paired_helper::CanvasSequenceCall{sequence:&mut sequence,control,source:turn},effect,action)?;
     retirement=action.as_ref().and_then(|a|a.recorded_reply()).is_some_and(|r|r.as_ref().is_ok_and(|s|s.progress().released_bytes>0));
     if retirement {panic!("interrupt the recorded retirement receipt")};Ok(result)
    })));
    match caught {Err(_)=>interrupted=true,Ok(Ok(_))=>{},Ok(Err(e))=>panic!("native receiving: {:?}",e)}
    Ok(())
   })?);
   let scope=outcome.unwrap();assert!(scope.call.is_ok()&&scope.source_refusal.is_none(),"{}",scope.message());
   cx.settle_receiving_scope()?;Ok(())
  }).unwrap();
  if interrupted{break}
 }
 assert!(interrupted);assert!(frame.has_pending_recovery());job.cancel().cancel_now();
 for _ in 0..100000 {
  if !frame.has_pending_recovery(){break}
  job.turn_with_decoder(STOCK,&mut decoder,|cx|cx.with_original_retirement(|cx|cx.recover_native_receiving(demand,|native|{
   match crate::paired_helper::CanvasSequenceProducer::recover(native,&mut sequence,&mut frame,&mut authority) {
    Ok(NativeReceivingEffectPoll::Pending{work})=>RetainedWorkOutcome{result:Ok(Default::default()),work},
    Ok(NativeReceivingEffectPoll::Complete(turn))=>RetainedWorkOutcome{result:Ok(turn.result.unwrap().progress()),work:turn.work},
    Err(error)=>RetainedWorkOutcome{result:Err(error.into()),work:0},
   }
  }))).unwrap();
 }
 assert!(!frame.has_pending_recovery());let _=authority.into_producer().ok().unwrap();
 job.turn(STOCK,|cx|cx.with_original_retirement(|cx|{let(result,work)=cx.with_original_effect(STOCK,|_,e|sequence.begin_close_original(e))?.unwrap();receive_original_retained_work::<ValueError>(cx,RetainedWorkOutcome{result:Ok(RetainedCloneStep::Progress(result?.unwrap())),work})?;Ok(())})).unwrap();
 let mut closed=false;
 for _ in 0..100000 {let done=job.turn(STOCK,|cx|cx.with_original_retirement(|cx|{let(result,work)=cx.with_original_effect(STOCK,|_,e|sequence.close_step_original(e))?.unwrap();match result?{P::Pending(p)=>{receive_original_retained_work::<ValueError>(cx,RetainedWorkOutcome{result:Ok(RetainedCloneStep::Progress(p)),work})?;Ok(false)},P::Retire(R::Pending{work:inner})=>{assert_eq!(inner,work);receive_original_retained_work::<ValueError>(cx,RetainedWorkOutcome{result:Ok(RetainedCloneStep::Progress(Default::default())),work})?;Ok(false)},P::Retire(R::Complete(turn))=>{assert_eq!(turn.work,work);receive_original_retained_work(cx,turn)?;Ok(false)},P::Closed=>Ok(true),_=>panic!("unexpected close state")}})).unwrap();if done{closed=true;break}}
 assert!(closed);drop(sequence);
 for _ in 0..100000 {if decoder.terminal_is_empty(){break}job.turn(STOCK,|cx|cx.with_original_retirement(|cx|{decoder.retirement_demands(cx.retained_grant().maximum_copy_bytes)?;decoder.close_on_source(cx)?;Ok(())})).unwrap();}
 assert!(decoder.terminal_is_empty());drop(decoder);job.retire(STOCK);
}


#[test]
fn paired_stable_owner_paid_birth_turns_and_release(){
 use crate::paired_helper::CanvasSequenceBox;
 fn assert_send<T:Send>(){} assert_send::<CanvasSequenceBox>();
 let mut job=caller();let mut decoder=job.admitted_decoder();
 let mut source=Some("[{\"id\":\"base\"}]".to_string());let mut overlay=None;
 let sequence=job.turn(STOCK,|cx|{let(result,work)=cx.with_original_effect(STOCK,|_,e|CanvasTypedLayerSequence::begin_original(&mut source,&mut overlay,[9,10],CanvasRecordLayout::LayerArray,128,2,e))?.unwrap();let (sequence,progress)=result?.unwrap();receive_original_retained_work::<ValueError>(cx,RetainedWorkOutcome{result:Ok(RetainedCloneStep::Progress(progress)),work})?;Ok(sequence)}).unwrap();
 let mut sequence=Some(sequence);let short=RetainedCloneGrant{maximum_capacity_bytes:0,..STOCK};
 job.turn(short,|cx|{let(result,work)=cx.with_original_effect(short,|_,e|CanvasSequenceBox::begin_original(&mut sequence,e))?.unwrap();assert!(result?.is_none());assert_eq!(work,0);Ok(())}).unwrap();
 assert!(sequence.is_some());
 let value=job.turn(STOCK,|cx|{let(result,work)=cx.with_original_effect(STOCK,|_,e|CanvasSequenceBox::begin_original(&mut sequence,e))?.unwrap();let(value,progress)=result?.unwrap();assert!(progress.retained_capacity_bytes>0);receive_original_retained_work::<ValueError>(cx,RetainedWorkOutcome{result:Ok(RetainedCloneStep::Progress(progress)),work})?;Ok(value)}).unwrap();
 assert!(sequence.is_none());let mut owner=Some(std::hint::black_box(value));
 let demand=RetirementDemand{copy_bytes:1<<20,capacity_bytes:0,release_bytes:1<<20,depth:128,..Default::default()};
 for _ in 0..100000 {
  job.turn_with_decoder(STOCK,&mut decoder,|cx|{
   let mut outcome=None;
   assert!(cx.with_native_receiving(&mut outcome,|native,_|{
    match owner.as_mut().unwrap().step(native,demand,100000)?{NativeReceivingEffectPoll::Pending{..}=>{},NativeReceivingEffectPoll::Complete(turn)=>{turn.result.unwrap();}}
    Ok(())
   })?);
   outcome.unwrap().into_result()?;cx.settle_receiving_scope()?;Ok(())
  }).unwrap();
  if matches!(owner.as_ref().unwrap().status(),typed_sequence::CanvasTypedLayerStatus::Ready){break}
 }
 assert_eq!(owner.as_ref().unwrap().status(),typed_sequence::CanvasTypedLayerStatus::Ready);
 job.turn(STOCK,|cx|{let(result,work)=cx.with_original_effect(STOCK,|_,e|owner.as_mut().unwrap().begin_close_original(e))?.unwrap();receive_original_retained_work::<ValueError>(cx,RetainedWorkOutcome{result:Ok(RetainedCloneStep::Progress(result?.unwrap())),work})?;Ok(())}).unwrap();
 for _ in 0..100000 {
  let done=job.turn(STOCK,|cx|{let(result,work)=cx.with_original_effect(STOCK,|_,e|owner.as_mut().unwrap().close_step_original(e))?.unwrap();match result?.unwrap(){P::Pending(p)=>{receive_original_retained_work::<ValueError>(cx,RetainedWorkOutcome{result:Ok(RetainedCloneStep::Progress(p)),work})?;Ok(false)},P::Retire(R::Pending{work:inner})=>{assert_eq!(inner,work);receive_original_retained_work::<ValueError>(cx,RetainedWorkOutcome{result:Ok(RetainedCloneStep::Progress(Default::default())),work})?;Ok(false)},P::Retire(R::Complete(turn))=>{assert_eq!(turn.work,work);receive_original_retained_work(cx,turn)?;Ok(false)},P::Closed=>Ok(true),_=>panic!("unexpected close state")}}).unwrap();
  if done{break}
 }
 assert_eq!(owner.as_ref().unwrap().status(),typed_sequence::CanvasTypedLayerStatus::Closed);
 job.turn(STOCK,|cx|{let(result,work)=cx.with_original_effect(STOCK,|_,e|CanvasSequenceBox::release_original(&mut owner,e))?.unwrap();let progress=result?.unwrap();assert!(progress.released_bytes>0);receive_original_retained_work::<ValueError>(cx,RetainedWorkOutcome{result:Ok(RetainedCloneStep::Progress(progress)),work})?;Ok(())}).unwrap();
 assert!(owner.is_none());
 for _ in 0..100000 {if decoder.terminal_is_empty(){break}job.turn(STOCK,|cx|cx.with_original_retirement(|cx|{decoder.retirement_demands(cx.retained_grant().maximum_copy_bytes)?;decoder.close_on_source(cx)?;Ok(())})).unwrap();}
 assert!(decoder.terminal_is_empty());drop(decoder);job.retire(STOCK);
}

#[test]
fn paired_stable_owner_interrupted_receipt_recovers(){
 use crate::paired_helper::CanvasSequenceBox;
 let mut job=caller();let mut decoder=job.admitted_decoder();job.retain_dispatch().unwrap();
 let mut source=Some("[{\"id\":\"base\"}]".to_string());let mut overlay=None;
 let sequence=job.turn(STOCK,|cx|{let(result,work)=cx.with_original_effect(STOCK,|_,e|CanvasTypedLayerSequence::begin_original(&mut source,&mut overlay,[9,10],CanvasRecordLayout::LayerArray,128,2,e))?.unwrap();let (sequence,progress)=result?.unwrap();receive_original_retained_work::<ValueError>(cx,RetainedWorkOutcome{result:Ok(RetainedCloneStep::Progress(progress)),work})?;Ok(sequence)}).unwrap();
 let mut sequence=Some(sequence);let short=RetainedCloneGrant{maximum_capacity_bytes:0,..STOCK};
 job.turn(short,|cx|{let(result,work)=cx.with_original_effect(short,|_,e|CanvasSequenceBox::begin_original(&mut sequence,e))?.unwrap();assert!(result?.is_none());assert_eq!(work,0);Ok(())}).unwrap();
 assert!(sequence.is_some());
 let value=job.turn(STOCK,|cx|{let(result,work)=cx.with_original_effect(STOCK,|_,e|CanvasSequenceBox::begin_original(&mut sequence,e))?.unwrap();let(value,progress)=result?.unwrap();assert!(progress.retained_capacity_bytes>0);receive_original_retained_work::<ValueError>(cx,RetainedWorkOutcome{result:Ok(RetainedCloneStep::Progress(progress)),work})?;Ok(value)}).unwrap();
 assert!(sequence.is_none());let mut owner=Some(std::hint::black_box(value));
 let demand=RetirementDemand{copy_bytes:1<<20,capacity_bytes:0,release_bytes:1<<20,depth:128,..Default::default()};
 let mut interrupted=false;let mut original_source=None;let mut recovered_release=0;
 for _ in 0..100000 {
  job.turn_with_decoder(STOCK,&mut decoder,|cx|{
   let mut outcome=None;
   assert!(cx.with_native_receiving(&mut outcome,|native,_|{
    let result=std::panic::catch_unwind(std::panic::AssertUnwindSafe(||owner.as_mut().unwrap().interrupt_after_release_for_test(native,demand,100000)));
    match result {Err(_)=>interrupted=true,Ok(Ok(_))=>{},Ok(Err(e))=>panic!("owned receive: {:?}",e)}
    Ok(())
   })?);
   outcome.unwrap().into_result()?;cx.settle_receiving_scope()?;if interrupted{original_source=cx.original_source_turn_identity();}Ok(())
  }).unwrap();
  if interrupted{break}
 }
 assert!(interrupted);assert!(original_source.is_some());assert!(owner.as_ref().unwrap().pending_action());
 let short=STOCK;job.turn(short,|cx|{let(result,work)=cx.with_original_effect(short,|_,e|CanvasSequenceBox::release_original(&mut owner,e))?.unwrap();assert!(result?.is_none());assert_eq!(work,0);Ok(())}).unwrap();
 job.turn(STOCK,|cx|{let(result,work)=cx.with_original_effect(STOCK,|_,e|owner.as_mut().unwrap().begin_close_original(e))?.unwrap();assert!(result?.is_none());assert_eq!(work,0);Ok(())}).unwrap();
 assert!(owner.as_ref().unwrap().pending_action());
 job.cancel().cancel_now();
 for _ in 0..100000 {
  if !owner.as_ref().unwrap().pending_action(){break}
  job.turn_with_decoder(STOCK,&mut decoder,|cx|{assert_eq!(cx.original_source_turn_identity(),original_source);cx.with_original_retirement(|cx|cx.recover_native_receiving(demand,|native|{
   match owner.as_mut().unwrap().recover(native){
    Ok(NativeReceivingEffectPoll::Pending{work})=>RetainedWorkOutcome{result:Ok(Default::default()),work},
    Ok(NativeReceivingEffectPoll::Complete(turn))=>{let progress=turn.result.unwrap().progress();recovered_release=progress.released_bytes;RetainedWorkOutcome{result:Ok(progress),work:turn.work}},
    Err(error)=>RetainedWorkOutcome{result:Err(error.into()),work:0},
   }
  }))}).unwrap();
 }
 assert!(!owner.as_ref().unwrap().pending_action());assert!(recovered_release>0);
 job.turn(STOCK,|cx|cx.with_original_retirement(|cx|{let(result,work)=cx.with_original_effect(STOCK,|_,e|owner.as_mut().unwrap().begin_close_original(e))?.unwrap();receive_original_retained_work::<ValueError>(cx,RetainedWorkOutcome{result:Ok(RetainedCloneStep::Progress(result?.unwrap())),work})?;Ok(())})).unwrap();
 for _ in 0..100000 {
  let done=job.turn(STOCK,|cx|cx.with_original_retirement(|cx|{let(result,work)=cx.with_original_effect(STOCK,|_,e|owner.as_mut().unwrap().close_step_original(e))?.unwrap();match result?.unwrap(){P::Pending(p)=>{receive_original_retained_work::<ValueError>(cx,RetainedWorkOutcome{result:Ok(RetainedCloneStep::Progress(p)),work})?;Ok(false)},P::Retire(R::Pending{work:inner})=>{assert_eq!(inner,work);receive_original_retained_work::<ValueError>(cx,RetainedWorkOutcome{result:Ok(RetainedCloneStep::Progress(Default::default())),work})?;Ok(false)},P::Retire(R::Complete(turn))=>{assert_eq!(turn.work,work);receive_original_retained_work(cx,turn)?;Ok(false)},P::Closed=>Ok(true),_=>panic!("unexpected close state")}})).unwrap();
  if done{break}
 }
 assert_eq!(owner.as_ref().unwrap().status(),typed_sequence::CanvasTypedLayerStatus::Closed);
 job.turn(STOCK,|cx|cx.with_original_retirement(|cx|{let(result,work)=cx.with_original_effect(STOCK,|_,e|CanvasSequenceBox::release_original(&mut owner,e))?.unwrap();let progress=result?.unwrap();assert!(progress.released_bytes>0);receive_original_retained_work::<ValueError>(cx,RetainedWorkOutcome{result:Ok(RetainedCloneStep::Progress(progress)),work})?;Ok(())})).unwrap();
 assert!(owner.is_none());
 for _ in 0..100000 {if decoder.terminal_is_empty(){break}job.turn(STOCK,|cx|cx.with_original_retirement(|cx|{decoder.retirement_demands(cx.retained_grant().maximum_copy_bytes)?;decoder.close_on_source(cx)?;Ok(())})).unwrap();}
 assert!(decoder.terminal_is_empty());drop(decoder);job.retire(STOCK);
}

#[test]
fn paired_sizes_for_receipt_audit(){
 use std::mem::size_of;
 println!("CANVAS_SIZES owner={} sequence={} cursor={} record={} target={} projection={} layer={}", size_of::<typed_sequence::CanvasTypedLayerSequence>(),size_of::<sequence::CanvasRecordSequence>(),size_of::<canvas_layer_records::CanvasRecordCursor>(),size_of::<Option<semio_framework_value::retirement::controlled::ControlledRetirement<semio_framework_value::DslValue>>>(),size_of::<Option<CanvasLayer>>(),size_of::<CanvasLayerProjection>(),size_of::<CanvasLayer>());
}
