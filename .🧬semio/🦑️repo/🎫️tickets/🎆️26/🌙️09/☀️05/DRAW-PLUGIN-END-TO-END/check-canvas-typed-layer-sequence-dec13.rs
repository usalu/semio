use typed_sequence::{CanvasLayerSequencePoll as P,CanvasTypedLayerSequence};
use semio_framework_value::{RetainedWorkPoll as R,ValueError as E};

fn begin2(job:&mut OriginalJobFixtureCaller,input:&str,overlay:Option<&str>,maximum:usize)->CanvasTypedLayerSequence{
 let mut source=Some(input.to_string());let mut overlay=overlay.map(str::to_string);let output=job.turn(STOCK,|cx|{let (result,work)=cx.with_original_effect(STOCK,|_,effect|CanvasTypedLayerSequence::begin_original(&mut source,&mut overlay,[9,10],CanvasRecordLayout::LayerArray,128,maximum,effect))?.unwrap();let (owner,progress)=result?.unwrap();receive_original_retained_work::<E>(cx,RetainedWorkOutcome{result:Ok(RetainedCloneStep::Progress(progress)),work})?;Ok(owner)}).unwrap();assert!(source.is_none());assert!(overlay.is_none());output
}
fn begin(job:&mut OriginalJobFixtureCaller,input:&str,maximum:usize)->CanvasTypedLayerSequence{begin2(job,input,None,maximum)}
fn turn(job:&mut OriginalJobFixtureCaller,f:impl FnOnce(&mut semio_framework_value::RetainedAllocationEffect<'_>)->Result<P,E>)->u8{
 job.turn(STOCK,|cx|{let (result,work)=cx.with_original_effect(STOCK,|_,effect|f(effect))?.unwrap();match result?{
 P::Pending(progress)=>{receive_original_retained_work::<E>(cx,RetainedWorkOutcome{result:Ok(RetainedCloneStep::Progress(progress)),work})?;Ok(0)},
 P::Retire(R::Complete(turn))=>{assert_eq!(turn.work,work);receive_original_retained_work(cx,turn)?;Ok(0)},
 P::Retire(R::Pending{work:inner})=>{assert_eq!(inner,work);receive_original_retained_work::<E>(cx,RetainedWorkOutcome{result:Ok(RetainedCloneStep::Progress(Default::default())),work})?;Ok(0)},
 P::Ready=>{assert_eq!(work,0);Ok(1)},P::Fault(_)=>{assert_eq!(work,0);Ok(2)},P::Closed=>{assert_eq!(work,0);Ok(3)}}}).unwrap()
}
fn begin_close(job:&mut OriginalJobFixtureCaller,owner:&mut CanvasTypedLayerSequence){job.turn(STOCK,|cx|{let(result,work)=cx.with_original_effect(STOCK,|_,effect|owner.begin_close_original(effect))?.unwrap();let progress=result?.unwrap();receive_original_retained_work::<E>(cx,RetainedWorkOutcome{result:Ok(RetainedCloneStep::Progress(progress)),work})?;Ok(())}).unwrap()}
fn drain(job:&mut OriginalJobFixtureCaller,owner:&mut CanvasTypedLayerSequence){for _ in 0..100_000{if turn(job,|effect|owner.close_step_original(effect))==3{return}}panic!("typed close stalled")}

#[test]
fn multiple_layers_are_private_until_complete_and_take_in_order(){
 let raw=r#"[{"kind":"path","id":"a","groups":[{"id":"g","opacity":1,"blendMode":"normal"}],"segments":[{"kind":"move","to":[1,2]}]},{"kind":"path","id":"b","visible":false}]"#;
 let mut job=caller();let mut owner=begin(&mut job,raw,10);let mut accept=|_|true;let mut control=NativeDecodeControl::new(STOCK.maximum_capacity_bytes,&mut accept);
 for _ in 0..100_000 {let state=turn(&mut job,|effect|owner.step_original(&mut control,effect));if state==1{break}assert_eq!(state,0)}
 let layers=job.turn(STOCK,|cx|{let(result,work)=cx.with_original_effect(STOCK,|_,effect|owner.take_ready_original(effect))?.unwrap();let (layers,progress)=result?.unwrap();receive_original_retained_work::<E>(cx,RetainedWorkOutcome{result:Ok(RetainedCloneStep::Progress(progress)),work})?;Ok(layers)}).unwrap();
 assert_eq!(layers.iter().map(|l|l.id.as_str()).collect::<Vec<_>>(),["a","b"]);assert_eq!(layers.capacity(),2);assert_eq!(layers[0].groups[0].id,"g");job.retire(STOCK);
}
#[test]
fn base_and_overlay_stay_separate_and_take_in_combined_order(){
 let mut job=caller();let mut owner=begin2(&mut job,r#"[{"id":"base","groups":[{"id":"g","opacity":1,"blendMode":"normal"}]}]"#,Some(r#"[{"id":"overlay","groups":[{"id":"g","opacity":1,"blendMode":"normal"}]}]"#),2);let mut accept=|_|true;let mut control=NativeDecodeControl::new(STOCK.maximum_capacity_bytes,&mut accept);
 for _ in 0..100_000 {let state=turn(&mut job,|effect|owner.step_original(&mut control,effect));if state==1{break}assert_eq!(state,0)}
 let short=RetainedCloneGrant{maximum_copy_bytes:0,..STOCK};job.turn(short,|cx|{let(result,work)=cx.with_original_effect(short,|_,effect|owner.take_ready_original(effect))?.unwrap();assert!(result?.is_none());assert_eq!(work,0);Ok(())}).unwrap();
 let layers=job.turn(STOCK,|cx|{let(result,work)=cx.with_original_effect(STOCK,|_,effect|owner.take_ready_original(effect))?.unwrap();let (layers,progress)=result?.unwrap();receive_original_retained_work::<E>(cx,RetainedWorkOutcome{result:Ok(RetainedCloneStep::Progress(progress)),work})?;Ok(layers)}).unwrap();assert_eq!(layers.iter().map(|l|l.id.as_str()).collect::<Vec<_>>(),["base","overlay"]);assert_eq!(layers.capacity(),2);assert_eq!(canvas_scope_plan(&layers,4).unwrap().len(),4);job.retire(STOCK);
}
#[test]
fn overlay_fault_or_combined_limit_never_take_ready(){
 for (overlay,limit) in [("[{\"id\":\"overlay\"}]",1),("[{\"id\":\"overlay\"},]",8)] {let mut job=caller();let mut owner=begin2(&mut job,"[{\"id\":\"base\"}]",Some(overlay),limit);let mut accept=|_|true;let mut control=NativeDecodeControl::new(STOCK.maximum_capacity_bytes,&mut accept);let mut fault=false;for _ in 0..100_000 {let state=turn(&mut job,|effect|owner.step_original(&mut control,effect));if state==2{fault=true;break}assert_eq!(state,0)}assert!(fault);begin_close(&mut job,&mut owner);drain(&mut job,&mut owner);job.retire(STOCK);}
}
#[test]
fn underfunded_begin_keeps_both_sources_and_overlay_cancel_retires_both(){
 let mut job=caller();let mut base=Some("[{\"id\":\"base\"}]".to_string());let mut overlay=Some("[{\"id\":\"overlay\"}]".to_string());let p0=base.as_ref().unwrap().as_ptr();let p1=overlay.as_ref().unwrap().as_ptr();let short=RetainedCloneGrant{maximum_copy_bytes:0,..STOCK};
 job.turn(short,|cx|{let(result,work)=cx.with_original_effect(short,|_,effect|CanvasTypedLayerSequence::begin_original(&mut base,&mut overlay,[9,10],CanvasRecordLayout::LayerArray,128,2,effect))?.unwrap();assert!(result?.is_none());assert_eq!(work,0);Ok(())}).unwrap();assert_eq!(base.as_ref().unwrap().as_ptr(),p0);assert_eq!(overlay.as_ref().unwrap().as_ptr(),p1);job.retire(STOCK);
 for cut in [1,20,60,120,250]{let mut job=caller();let mut owner=begin2(&mut job,"[{\"id\":\"base\"}]",Some("[{\"id\":\"overlay\",\"segments\":[{\"kind\":\"move\",\"to\":[1,2]}]}]"),2);let mut accept=|_|true;let mut control=NativeDecodeControl::new(STOCK.maximum_capacity_bytes,&mut accept);for _ in 0..cut{if turn(&mut job,|effect|owner.step_original(&mut control,effect))!=0{break}}begin_close(&mut job,&mut owner);drain(&mut job,&mut owner);job.retire(STOCK);}
}
#[test]
fn refusal_and_cancellation_close_all_owned_frontiers(){
 for (raw,limit,cut) in [("[{\"id\":\"a\"},{\"id\":\"b\"}]",1,10000),("[{\"id\":\"a\"},]",8,10000),("[{\"id\":\"a\"},{\"id\":\"b\"}]",8,1),("[{\"id\":\"a\"},{\"id\":\"b\"}]",8,35),("[{\"id\":\"a\"},{\"id\":\"b\"}]",8,100)]{
  let mut job=caller();let mut owner=begin(&mut job,raw,limit);let mut accept=|_|true;let mut control=NativeDecodeControl::new(STOCK.maximum_capacity_bytes,&mut accept);
  for _ in 0..cut{if turn(&mut job,|effect|owner.step_original(&mut control,effect))!=0{break}}begin_close(&mut job,&mut owner);drain(&mut job,&mut owner);job.retire(STOCK);
 }
}
