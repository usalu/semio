#[test]
fn paired_batch_callback_interrupt_keeps_scope_custody(){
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
 let mut interrupted=false;let mut original_source=None;let mut accepted=0;let mut accepted_work=0u128;let mut accepted_copy=0usize;
 for _ in 0..100000 {
  job.turn_with_decoder(STOCK,&mut decoder,|cx|{
   let mut outcome=None;
   assert!(cx.with_native_receiving(&mut outcome,|native,_|{
    let before_work=native.actual_work();let before_reported=accepted_work;
    let result=std::panic::catch_unwind(std::panic::AssertUnwindSafe(||owner.as_mut().unwrap().step_batch(native,demand,100000,64,&mut |step,work|{accepted+=1;accepted_work+=work;accepted_copy+=step.progress().copied_bytes;if accepted==3{panic!("interrupt the consumer between completed actions")}true})));
    match result {Err(_)=>interrupted=true,Ok(Ok(_))=>{},Ok(Err(e))=>panic!("batch: {:?}",e)}
    assert_eq!(native.actual_work()-before_work,accepted_work-before_reported);
    Ok(())
   })?);
   outcome.unwrap().into_result()?;if interrupted{assert!(cx.receiving_child_progress().copied_bytes>=accepted_copy);}cx.settle_receiving_scope()?;if interrupted{original_source=cx.original_source_turn_identity();}Ok(())
  }).unwrap();
  if interrupted{break}
 }
 assert!(interrupted);assert!(original_source.is_some());assert_eq!(accepted,3);assert!(accepted_work>0&&accepted_copy>0);assert!(!owner.as_ref().unwrap().pending_action());
 job.cancel().cancel_now();
 job.retirement_turn(STOCK,|cx|cx.with_original_retirement(|cx|{let(result,work)=cx.with_original_effect(cx.retained_grant(),|_,e|owner.as_mut().unwrap().begin_close_original(e))?.unwrap();receive_original_retained_work::<ValueError>(cx,RetainedWorkOutcome{result:Ok(RetainedCloneStep::Progress(result?.unwrap())),work})?;Ok(())})).unwrap();
 for _ in 0..100000 {
  let done=job.retirement_turn(STOCK,|cx|cx.with_original_retirement(|cx|{let(result,work)=cx.with_original_effect(cx.retained_grant(),|_,e|owner.as_mut().unwrap().close_step_original(e))?.unwrap();match result?.unwrap(){P::Pending(p)=>{receive_original_retained_work::<ValueError>(cx,RetainedWorkOutcome{result:Ok(RetainedCloneStep::Progress(p)),work})?;Ok(false)},P::Retire(R::Pending{work:inner})=>{assert_eq!(inner,work);receive_original_retained_work::<ValueError>(cx,RetainedWorkOutcome{result:Ok(RetainedCloneStep::Progress(Default::default())),work})?;Ok(false)},P::Retire(R::Complete(turn))=>{assert_eq!(turn.work,work);receive_original_retained_work(cx,turn)?;Ok(false)},P::Closed=>Ok(true),_=>panic!("unexpected close state")}})).unwrap();
  if done{break}
 }
 assert_eq!(owner.as_ref().unwrap().status(),typed_sequence::CanvasTypedLayerStatus::Closed);
 job.retirement_turn(STOCK,|cx|cx.with_original_retirement(|cx|{let(result,work)=cx.with_original_effect(cx.retained_grant(),|_,e|CanvasSequenceBox::release_original(&mut owner,e))?.unwrap();let progress=result?.unwrap();assert!(progress.released_bytes>0);receive_original_retained_work::<ValueError>(cx,RetainedWorkOutcome{result:Ok(RetainedCloneStep::Progress(progress)),work})?;Ok(())})).unwrap();
 assert!(owner.is_none());
 for _ in 0..100000 {if decoder.terminal_is_empty(){break}job.retirement_turn(STOCK,|cx|cx.with_original_retirement(|cx|{decoder.retirement_demands(cx.retained_grant().maximum_copy_bytes)?;decoder.close_on_source(cx)?;Ok(())})).unwrap();}
 assert!(decoder.terminal_is_empty());drop(decoder);job.retire(STOCK);
}
