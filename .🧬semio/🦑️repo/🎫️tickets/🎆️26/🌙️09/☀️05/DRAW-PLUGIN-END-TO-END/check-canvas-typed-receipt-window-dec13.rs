#[test]
fn paired_count_progress_with_small_copy_window(){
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
 let short_demand=RetirementDemand{copy_bytes:4096,capacity_bytes:0,release_bytes:1<<20,depth:128,..Default::default()};
 let mut sampled=None;
 for _ in 0..100 {
  job.turn_with_decoder(STOCK,&mut decoder,|cx|{
   let mut outcome=None;
   if cx.with_native_receiving(&mut outcome,|native,_|{
    match owner.as_mut().unwrap().step(native,short_demand,100000)? {
     NativeReceivingEffectPoll::Pending{..}=>{},
     NativeReceivingEffectPoll::Complete(turn)=>{let p=turn.result.unwrap().progress();if p.copied_bytes>0{sampled=Some(p.copied_bytes)}},
    }Ok(())
   })? {outcome.unwrap().into_result()?;cx.settle_receiving_scope()?}Ok(())
  }).unwrap();
  if sampled.is_some(){break}
 }
 assert!(sampled.is_some_and(|bytes|bytes<=4096));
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
