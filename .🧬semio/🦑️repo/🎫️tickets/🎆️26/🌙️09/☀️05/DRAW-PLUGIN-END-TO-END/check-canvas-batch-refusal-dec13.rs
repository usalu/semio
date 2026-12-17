
#[test]
fn paired_batch_real_source_refusal_preserves_failure(){
 use crate::paired_helper::{CanvasSequenceBox,CanvasSequenceBatchExit};
 let lifetime=RetainedCloneGrant{maximum_items:1<<22,maximum_copy_bytes:1<<26,maximum_capacity_bytes:1<<24,maximum_release_bytes:1<<24,maximum_depth:128};
 let mut job=OriginalJobFixtureCaller::admit(semio_framework_job::OperationId(101),semio_framework_job::Generation(9),lifetime,||Some(0),u64::MAX,1<<28);
 let mut decoder=job.admitted_decoder();
 let raw=std::fs::read_to_string(std::env::var("DRAW_VIEWER_LAYER_WITNESS").unwrap()).unwrap();
 let mut source=Some(raw);let mut overlay=None;
 let sequence=job.turn(STOCK,|cx|{let(result,work)=cx.with_original_effect(STOCK,|_,e|CanvasTypedLayerSequence::begin_original(&mut source,&mut overlay,[9,10],CanvasRecordLayout::LayerArray,128,1024,e))?.unwrap();let(sequence,progress)=result?.unwrap();receive_original_retained_work::<ValueError>(cx,RetainedWorkOutcome{result:Ok(RetainedCloneStep::Progress(progress)),work})?;Ok(sequence)}).unwrap();
 let mut sequence=Some(sequence);
 let value=job.turn(STOCK,|cx|{let(result,work)=cx.with_original_effect(STOCK,|_,e|CanvasSequenceBox::begin_original(&mut sequence,e))?.unwrap();let(value,progress)=result?.unwrap();receive_original_retained_work::<ValueError>(cx,RetainedWorkOutcome{result:Ok(RetainedCloneStep::Progress(progress)),work})?;Ok(value)}).unwrap();
 let mut owner=Some(value);
 let demand=RetirementDemand{copy_bytes:1<<23,capacity_bytes:0,release_bytes:1<<20,depth:128,..Default::default()};
 let mut failure=None;let mut accepted=0usize;let mut accepted_copy=0usize;
 for _ in 0..100000 {
  job.turn_with_decoder(STOCK,&mut decoder,|cx|{
   let mut outcome=None;
   assert!(cx.with_native_receiving(&mut outcome,|native,_|{
    let before=native.actual_work();let mut reported=0u128;
    let exit=owner.as_mut().unwrap().step_batch(native,demand,100000,64,&mut |step,work|{accepted+=1;accepted_copy+=step.progress().copied_bytes;reported+=work;true})?;
    match exit{CanvasSequenceBatchExit::Pending{work}=>reported+=work,CanvasSequenceBatchExit::Stopped=>{},CanvasSequenceBatchExit::Failure(turn)=>{reported+=turn.work;failure=turn.result.err();}}
    assert_eq!(native.actual_work()-before,reported);
    Ok(())
   })?);
   outcome.unwrap().into_result()?;cx.settle_receiving_scope()?;Ok(())
  }).unwrap();
  if failure.is_some(){break}
  assert_eq!(owner.as_ref().unwrap().status(),typed_sequence::CanvasTypedLayerStatus::Running);
 }
 let failure=failure.expect("actual Source stock must refuse before completion");
 assert!(failure.receiving.quote_refusal.is_some());assert!(accepted>3&&accepted_copy>0);assert!(!owner.as_ref().unwrap().pending_action());
 job.retirement_turn_with_decoder(STOCK,&mut decoder,|cx|cx.narrow_original_scope()).unwrap();
 retire(&mut job,semio_framework_value::retirement::controlled::ControlledRetirement::retain(failure));
 job.retirement_turn(STOCK,|cx|{let(result,work)=cx.with_original_effect(cx.retained_grant(),|_,e|owner.as_mut().unwrap().begin_close_original(e))?.unwrap();receive_original_retained_work::<ValueError>(cx,RetainedWorkOutcome{result:Ok(RetainedCloneStep::Progress(result?.unwrap())),work})?;Ok(())}).unwrap();
 let mut max_close_copy=0;
 for _ in 0..100000 {
  let done=job.retirement_turn(STOCK,|cx|{max_close_copy=max_close_copy.max(cx.retained_grant().maximum_copy_bytes);let(result,work)=cx.with_original_effect(cx.retained_grant(),|_,e|owner.as_mut().unwrap().close_step_original(e))?.unwrap();match result?.unwrap(){P::Pending(p)=>{receive_original_retained_work::<ValueError>(cx,RetainedWorkOutcome{result:Ok(RetainedCloneStep::Progress(p)),work})?;Ok(false)},P::Retire(R::Pending{work:inner})=>{assert_eq!(inner,work);receive_original_retained_work::<ValueError>(cx,RetainedWorkOutcome{result:Ok(RetainedCloneStep::Progress(Default::default())),work})?;Ok(false)},P::Retire(R::Complete(turn))=>{assert_eq!(turn.work,work);receive_original_retained_work(cx,turn)?;Ok(false)},P::Closed=>Ok(true),_=>panic!("unexpected close state")}}).unwrap();
  if done{break}
 }
 assert_eq!(owner.as_ref().unwrap().status(),typed_sequence::CanvasTypedLayerStatus::Closed);
 assert!(max_close_copy>=8032);println!("AUTHORIZED_CLOSE_COPY={max_close_copy}");
 job.retirement_turn(STOCK,|cx|{let(result,work)=cx.with_original_effect(cx.retained_grant(),|_,e|CanvasSequenceBox::release_original(&mut owner,e))?.unwrap();let progress=result?.unwrap();receive_original_retained_work::<ValueError>(cx,RetainedWorkOutcome{result:Ok(RetainedCloneStep::Progress(progress)),work})?;Ok(())}).unwrap();
 for _ in 0..100000 {if decoder.terminal_is_empty(){break}job.retirement_turn(STOCK,|cx|cx.with_original_retirement(|cx|{decoder.retirement_demands(cx.retained_grant().maximum_copy_bytes)?;decoder.close_on_source(cx)?;Ok(())})).unwrap();}
 assert!(decoder.terminal_is_empty());drop(decoder);
job.retire(STOCK);
}
