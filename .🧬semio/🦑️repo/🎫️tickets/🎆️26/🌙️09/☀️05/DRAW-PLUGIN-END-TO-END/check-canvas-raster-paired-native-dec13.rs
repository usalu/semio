use raster_sequence::{CanvasRasterSourceSequence,CanvasRasterSequencePoll as P};
use semio_framework_value::{RetainedWorkPoll as R,ValueError,RetirementDemand};
use semio_framework_value_native_owned::native_decoding::NativeReceivingEffectPoll;
#[test]
fn paired_raster_captured_paid_birth_and_release(){
 use crate::paired_raster_native::CanvasRasterSequenceBox;
 fn assert_send<T:Send>(){} assert_send::<CanvasRasterSequenceBox>();
 let mut job=caller();let mut decoder=job.admitted_decoder();
 let mut source=Some(VIEWER_RASTER.to_string());
 let sequence=job.turn(STOCK,|cx|{let(result,work)=cx.with_original_effect(STOCK,|_,e|CanvasRasterSourceSequence::begin_original(&mut source,9,128,16,e))?.unwrap();let (sequence,progress)=result?.unwrap();receive_original_retained_work::<ValueError>(cx,RetainedWorkOutcome{result:Ok(RetainedCloneStep::Progress(progress)),work})?;Ok(sequence)}).unwrap();
 let mut sequence=Some(sequence);let short=RetainedCloneGrant{maximum_capacity_bytes:0,..STOCK};
 job.turn(short,|cx|{let(result,work)=cx.with_original_effect(short,|_,e|CanvasRasterSequenceBox::begin_original(&mut sequence,e))?.unwrap();assert!(result?.is_none());assert_eq!(work,0);Ok(())}).unwrap();
 assert!(sequence.is_some());
 let value=job.turn(STOCK,|cx|{let(result,work)=cx.with_original_effect(STOCK,|_,e|CanvasRasterSequenceBox::begin_original(&mut sequence,e))?.unwrap();let(value,progress)=result?.unwrap();assert!(progress.retained_capacity_bytes>0);receive_original_retained_work::<ValueError>(cx,RetainedWorkOutcome{result:Ok(RetainedCloneStep::Progress(progress)),work})?;Ok(value)}).unwrap();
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
  if matches!(owner.as_ref().unwrap().status(),raster_sequence::CanvasRasterSequenceStatus::Ready){break}
 }
 assert_eq!(owner.as_ref().unwrap().status(),raster_sequence::CanvasRasterSequenceStatus::Ready);
 job.turn(STOCK,|cx|{let(result,work)=cx.with_original_effect(STOCK,|_,e|owner.as_mut().unwrap().begin_close_original(e))?.unwrap();receive_original_retained_work::<ValueError>(cx,RetainedWorkOutcome{result:Ok(RetainedCloneStep::Progress(result?.unwrap())),work})?;Ok(())}).unwrap();
 for _ in 0..100000 {
  let done=job.turn(STOCK,|cx|{let(result,work)=cx.with_original_effect(STOCK,|_,e|owner.as_mut().unwrap().close_step_original(e))?.unwrap();match result?.unwrap(){P::Pending(p)=>{receive_original_retained_work::<ValueError>(cx,RetainedWorkOutcome{result:Ok(RetainedCloneStep::Progress(p)),work})?;Ok(false)},P::Retire(R::Pending{work:inner})=>{assert_eq!(inner,work);receive_original_retained_work::<ValueError>(cx,RetainedWorkOutcome{result:Ok(RetainedCloneStep::Progress(Default::default())),work})?;Ok(false)},P::Retire(R::Complete(turn))=>{assert_eq!(turn.work,work);receive_original_retained_work(cx,turn)?;Ok(false)},P::Closed=>Ok(true),_=>panic!("unexpected close state")}}).unwrap();
  if done{break}
 }
 assert_eq!(owner.as_ref().unwrap().status(),raster_sequence::CanvasRasterSequenceStatus::Closed);
 job.turn(STOCK,|cx|{let(result,work)=cx.with_original_effect(STOCK,|_,e|CanvasRasterSequenceBox::release_original(&mut owner,e))?.unwrap();let progress=result?.unwrap();assert!(progress.released_bytes>0);receive_original_retained_work::<ValueError>(cx,RetainedWorkOutcome{result:Ok(RetainedCloneStep::Progress(progress)),work})?;Ok(())}).unwrap();
 assert!(owner.is_none());
 for _ in 0..100000 {if decoder.terminal_is_empty(){break}job.turn(STOCK,|cx|cx.with_original_retirement(|cx|{decoder.retirement_demands(cx.retained_grant().maximum_copy_bytes)?;decoder.close_on_source(cx)?;Ok(())})).unwrap();}
 assert!(decoder.terminal_is_empty());drop(decoder);job.retire(STOCK);
}

#[test]
fn paired_raster_captured_interrupted_receipt_recovers(){
 use crate::paired_raster_native::CanvasRasterSequenceBox;
 let mut job=caller();let mut decoder=job.admitted_decoder();job.retain_dispatch().unwrap();
 let mut source=Some(VIEWER_RASTER.to_string());
 let sequence=job.turn(STOCK,|cx|{let(result,work)=cx.with_original_effect(STOCK,|_,e|CanvasRasterSourceSequence::begin_original(&mut source,9,128,16,e))?.unwrap();let (sequence,progress)=result?.unwrap();receive_original_retained_work::<ValueError>(cx,RetainedWorkOutcome{result:Ok(RetainedCloneStep::Progress(progress)),work})?;Ok(sequence)}).unwrap();
 let mut sequence=Some(sequence);let short=RetainedCloneGrant{maximum_capacity_bytes:0,..STOCK};
 job.turn(short,|cx|{let(result,work)=cx.with_original_effect(short,|_,e|CanvasRasterSequenceBox::begin_original(&mut sequence,e))?.unwrap();assert!(result?.is_none());assert_eq!(work,0);Ok(())}).unwrap();
 assert!(sequence.is_some());
 let value=job.turn(STOCK,|cx|{let(result,work)=cx.with_original_effect(STOCK,|_,e|CanvasRasterSequenceBox::begin_original(&mut sequence,e))?.unwrap();let(value,progress)=result?.unwrap();assert!(progress.retained_capacity_bytes>0);receive_original_retained_work::<ValueError>(cx,RetainedWorkOutcome{result:Ok(RetainedCloneStep::Progress(progress)),work})?;Ok(value)}).unwrap();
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
 let short=STOCK;job.turn(short,|cx|{let(result,work)=cx.with_original_effect(short,|_,e|CanvasRasterSequenceBox::release_original(&mut owner,e))?.unwrap();assert!(result?.is_none());assert_eq!(work,0);Ok(())}).unwrap();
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
 assert_eq!(owner.as_ref().unwrap().status(),raster_sequence::CanvasRasterSequenceStatus::Closed);
 job.turn(STOCK,|cx|cx.with_original_retirement(|cx|{let(result,work)=cx.with_original_effect(STOCK,|_,e|CanvasRasterSequenceBox::release_original(&mut owner,e))?.unwrap();let progress=result?.unwrap();assert!(progress.released_bytes>0);receive_original_retained_work::<ValueError>(cx,RetainedWorkOutcome{result:Ok(RetainedCloneStep::Progress(progress)),work})?;Ok(())})).unwrap();
 assert!(owner.is_none());
 for _ in 0..100000 {if decoder.terminal_is_empty(){break}job.turn(STOCK,|cx|cx.with_original_retirement(|cx|{decoder.retirement_demands(cx.retained_grant().maximum_copy_bytes)?;decoder.close_on_source(cx)?;Ok(())})).unwrap();}
 assert!(decoder.terminal_is_empty());drop(decoder);job.retire(STOCK);
}

#[test]
fn paired_raster_captured_take_and_sorted_output(){
 use crate::paired_raster_native::CanvasRasterSequenceBox;
 fn assert_send<T:Send>(){} assert_send::<CanvasRasterSequenceBox>();
 let mut job=caller();let mut decoder=job.admitted_decoder();
 let mut source=Some(VIEWER_RASTER.to_string());
 let sequence=job.turn(STOCK,|cx|{let(result,work)=cx.with_original_effect(STOCK,|_,e|CanvasRasterSourceSequence::begin_original(&mut source,9,128,16,e))?.unwrap();let (sequence,progress)=result?.unwrap();receive_original_retained_work::<ValueError>(cx,RetainedWorkOutcome{result:Ok(RetainedCloneStep::Progress(progress)),work})?;Ok(sequence)}).unwrap();
 let mut sequence=Some(sequence);let short=RetainedCloneGrant{maximum_capacity_bytes:0,..STOCK};
 job.turn(short,|cx|{let(result,work)=cx.with_original_effect(short,|_,e|CanvasRasterSequenceBox::begin_original(&mut sequence,e))?.unwrap();assert!(result?.is_none());assert_eq!(work,0);Ok(())}).unwrap();
 assert!(sequence.is_some());
 let value=job.turn(STOCK,|cx|{let(result,work)=cx.with_original_effect(STOCK,|_,e|CanvasRasterSequenceBox::begin_original(&mut sequence,e))?.unwrap();let(value,progress)=result?.unwrap();assert!(progress.retained_capacity_bytes>0);receive_original_retained_work::<ValueError>(cx,RetainedWorkOutcome{result:Ok(RetainedCloneStep::Progress(progress)),work})?;Ok(value)}).unwrap();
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
  if matches!(owner.as_ref().unwrap().status(),raster_sequence::CanvasRasterSequenceStatus::Ready){break}
 }
 assert_eq!(owner.as_ref().unwrap().status(),raster_sequence::CanvasRasterSequenceStatus::Ready);
 let pairs=job.turn(STOCK,|cx|{let(result,work)=cx.with_original_effect(STOCK,|_,e|owner.as_mut().unwrap().take_ready_original(e))?.unwrap();let(pairs,progress)=result?.unwrap();receive_original_retained_work::<ValueError>(cx,RetainedWorkOutcome{result:Ok(RetainedCloneStep::Progress(progress)),work})?;Ok(pairs)}).unwrap();
 let mut expected:Vec<(String,String)>=serde_json::from_str(VIEWER_RASTER).unwrap();expected.sort_by(|a,b|a.0.cmp(&b.0));assert_eq!(pairs,expected);
 retire(&mut job,semio_framework_value::retirement::controlled::ControlledRetirement::retain(pairs));
 job.turn(STOCK,|cx|{let(result,work)=cx.with_original_effect(STOCK,|_,e|CanvasRasterSequenceBox::release_original(&mut owner,e))?.unwrap();let progress=result?.unwrap();assert!(progress.released_bytes>0);receive_original_retained_work::<ValueError>(cx,RetainedWorkOutcome{result:Ok(RetainedCloneStep::Progress(progress)),work})?;Ok(())}).unwrap();
 assert!(owner.is_none());
 for _ in 0..100000 {if decoder.terminal_is_empty(){break}job.turn(STOCK,|cx|cx.with_original_retirement(|cx|{decoder.retirement_demands(cx.retained_grant().maximum_copy_bytes)?;decoder.close_on_source(cx)?;Ok(())})).unwrap();}
 assert!(decoder.terminal_is_empty());drop(decoder);job.retire(STOCK);
}

#[test]
fn paired_raster_multiple_sources_sort_in_order(){
 use crate::paired_raster_native::CanvasRasterSequenceBox;
 fn assert_send<T:Send>(){} assert_send::<CanvasRasterSequenceBox>();
 let mut job=caller();let mut decoder=job.admitted_decoder();
 let raw=r#"[["z","url-z"],["ä","url-umlaut"],["a","url-a"],["aa","url-aa"]]"#;let mut source=Some(raw.to_string());
 let sequence=job.turn(STOCK,|cx|{let(result,work)=cx.with_original_effect(STOCK,|_,e|CanvasRasterSourceSequence::begin_original(&mut source,9,128,16,e))?.unwrap();let (sequence,progress)=result?.unwrap();receive_original_retained_work::<ValueError>(cx,RetainedWorkOutcome{result:Ok(RetainedCloneStep::Progress(progress)),work})?;Ok(sequence)}).unwrap();
 let mut sequence=Some(sequence);let short=RetainedCloneGrant{maximum_capacity_bytes:0,..STOCK};
 job.turn(short,|cx|{let(result,work)=cx.with_original_effect(short,|_,e|CanvasRasterSequenceBox::begin_original(&mut sequence,e))?.unwrap();assert!(result?.is_none());assert_eq!(work,0);Ok(())}).unwrap();
 assert!(sequence.is_some());
 let value=job.turn(STOCK,|cx|{let(result,work)=cx.with_original_effect(STOCK,|_,e|CanvasRasterSequenceBox::begin_original(&mut sequence,e))?.unwrap();let(value,progress)=result?.unwrap();assert!(progress.retained_capacity_bytes>0);receive_original_retained_work::<ValueError>(cx,RetainedWorkOutcome{result:Ok(RetainedCloneStep::Progress(progress)),work})?;Ok(value)}).unwrap();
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
  if matches!(owner.as_ref().unwrap().status(),raster_sequence::CanvasRasterSequenceStatus::Ready){break}
 }
 assert_eq!(owner.as_ref().unwrap().status(),raster_sequence::CanvasRasterSequenceStatus::Ready);
 let pairs=job.turn(STOCK,|cx|{let(result,work)=cx.with_original_effect(STOCK,|_,e|owner.as_mut().unwrap().take_ready_original(e))?.unwrap();let(pairs,progress)=result?.unwrap();receive_original_retained_work::<ValueError>(cx,RetainedWorkOutcome{result:Ok(RetainedCloneStep::Progress(progress)),work})?;Ok(pairs)}).unwrap();
 let mut expected:Vec<(String,String)>=serde_json::from_str(raw).unwrap();expected.sort_by(|a,b|a.0.cmp(&b.0));assert_eq!(pairs,expected);
 retire(&mut job,semio_framework_value::retirement::controlled::ControlledRetirement::retain(pairs));
 job.turn(STOCK,|cx|{let(result,work)=cx.with_original_effect(STOCK,|_,e|CanvasRasterSequenceBox::release_original(&mut owner,e))?.unwrap();let progress=result?.unwrap();assert!(progress.released_bytes>0);receive_original_retained_work::<ValueError>(cx,RetainedWorkOutcome{result:Ok(RetainedCloneStep::Progress(progress)),work})?;Ok(())}).unwrap();
 assert!(owner.is_none());
 for _ in 0..100000 {if decoder.terminal_is_empty(){break}job.turn(STOCK,|cx|cx.with_original_retirement(|cx|{decoder.retirement_demands(cx.retained_grant().maximum_copy_bytes)?;decoder.close_on_source(cx)?;Ok(())})).unwrap();}
 assert!(decoder.terminal_is_empty());drop(decoder);job.retire(STOCK);
}
