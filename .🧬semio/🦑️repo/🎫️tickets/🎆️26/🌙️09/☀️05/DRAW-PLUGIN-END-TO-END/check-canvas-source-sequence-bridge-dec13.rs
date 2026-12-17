use bridge::{CanvasSourceBridgeClose as Close,CanvasSourceSequenceBridge};
use canvas_mounted_source_acquire::{CanvasMountedSourceBundle,CanvasMountedSourceClaim};
use semio_framework_value::{RetirementDemand,OriginalRetirementFailure};
use semio_framework_value_native_owned::native_decoding::NativeReceivingEffectPoll;

fn bundle()->Option<CanvasMountedSourceBundle>{Some(CanvasMountedSourceBundle{claim:CanvasMountedSourceClaim{node:3,document:4,window_generation:5,document_generation:6,component_generation:7,content_revision:8},base:Some("[{\"id\":\"base\"}]".into()),overlay:Some("[{\"id\":\"overlay\"}]".into()),raster:Some("[[\"asset\",\"source\"]]".into())})}

#[test]
fn denied_begin_and_birth_preserve_owned_inputs_and_cancel(){
 let mut job=caller();let mut input=bundle();let denied=RetainedCloneGrant{maximum_copy_bytes:0,..STOCK};
 job.turn(denied,|cx|{let(result,work)=cx.with_original_effect(denied,|_,e|CanvasSourceSequenceBridge::begin_original(&mut input,[11,12,13],128,4,4,e))?.unwrap();assert!(result?.is_none());assert_eq!(work,0);Ok(())}).unwrap();assert!(input.as_ref().unwrap().base.is_some());
 let mut owner=None;
 job.turn(denied,|cx|{assert!(!bridge::begin_bridge_on_step(cx,&mut input,&mut owner,[11,12,13],128,4,4)?);Ok(())}).unwrap();
 assert!(owner.is_none()&&input.as_ref().unwrap().base.is_some());
 job.turn(STOCK,|cx|{assert!(bridge::begin_bridge_on_step(cx,&mut input,&mut owner,[11,12,13],128,4,4)?);Ok(())}).unwrap();let mut bridge=owner.take().unwrap();assert!(input.is_none());
 job.turn(STOCK,|cx|{assert!(bridge::birth_bridge_on_step(cx,&mut bridge)?);Ok(())}).unwrap();
 job.turn(denied,|cx|{let(result,work)=cx.with_original_effect(denied,|_,e|bridge.birth_step_original(e))?.unwrap();assert!(result?.is_none());assert_eq!(work,0);Ok(())}).unwrap();
 job.turn(STOCK,|cx|{let(result,work)=cx.with_original_effect(STOCK,|_,e|bridge.begin_close_original(e))?.unwrap();receive_original_retained_work::<ValueError>(cx,RetainedWorkOutcome{result:Ok(RetainedCloneStep::Progress(result?.unwrap())),work})?;Ok(())}).unwrap();
 let mut closed=false;for _ in 0..100000 {let done=job.turn(STOCK,|cx|{let(result,work)=cx.with_original_effect(STOCK,|_,e|bridge.close_step_original(e))?.unwrap();match result?{Close::Pending(p)=>{receive_original_retained_work::<ValueError>(cx,RetainedWorkOutcome{result:Ok(RetainedCloneStep::Progress(p)),work})?;Ok(false)},Close::Retire(RetainedWorkPoll::Pending{work:inner})=>{assert_eq!(inner,work);receive_original_retained_work::<ValueError>(cx,RetainedWorkOutcome{result:Ok(RetainedCloneStep::Progress(Default::default())),work})?;Ok(false)},Close::Retire(RetainedWorkPoll::Complete(turn))=>{assert_eq!(turn.work,work);receive_original_retained_work(cx,turn)?;Ok(false)},Close::Closed=>Ok(true)}}).unwrap();if done{closed=true;break}}
 assert!(closed);drop(bridge);job.retire(STOCK);
}

#[test]
fn viewer_lanes_drive_paired_owners_to_ready_then_cancel(){
 for absent in [false,true] {
 let mut job=caller();let mut decoder=job.admitted_decoder();let mut input=bundle();let source=input.as_mut().unwrap();source.base=Some(VIEWER_LAYERS.to_owned());source.overlay=Some("[]".into());source.raster=(!absent).then(||VIEWER_RASTER.to_owned());
 let mut bridge=job.turn(STOCK,|cx|{let(result,work)=cx.with_original_effect(STOCK,|_,e|CanvasSourceSequenceBridge::begin_original(&mut input,[11,12,13],128,100,100,e))?.unwrap();let(owner,p)=result?.unwrap();receive_original_retained_work::<ValueError>(cx,RetainedWorkOutcome{result:Ok(RetainedCloneStep::Progress(p)),work})?;Ok(owner)}).unwrap();
 for _ in 0..8{let done=job.turn(STOCK,|cx|{let(result,work)=cx.with_original_effect(STOCK,|_,e|bridge.birth_step_original(e))?.unwrap();if let Some(p)=result?{receive_original_retained_work::<ValueError>(cx,RetainedWorkOutcome{result:Ok(RetainedCloneStep::Progress(p)),work})?;}Ok(bridge.layers_mut().is_some())}).unwrap();if done{break}}
 let demand=RetirementDemand{copy_bytes:1<<20,capacity_bytes:0,release_bytes:1<<20,depth:128,..Default::default()};
 for _ in 0..100000 {if bridge.ready(){break}job.turn_with_decoder(STOCK,&mut decoder,|cx|{let mut outcome=None;assert!(cx.with_native_receiving(&mut outcome,|native,_|{let poll=if let Some(owner)=bridge.layers_mut().filter(|o|o.status()==canvas_typed_layers::CanvasTypedLayerStatus::Running){owner.step(native,demand,100000)?}else{bridge.rasters_mut().expect("raster owner").step(native,demand,100000)?};match poll{NativeReceivingEffectPoll::Pending{..}=>{},NativeReceivingEffectPoll::Complete(turn)=>{if let Err(error)=turn.result{panic!("paired turn failed: {error:?}")}}}Ok(())})?);let scope=outcome.unwrap();assert!(scope.call.is_ok()&&scope.source_refusal.is_none(),"{}",scope.message());cx.settle_receiving_scope()?;Ok(())}).unwrap();}
 assert!(bridge.ready());assert_eq!(bridge.rasters_mut().is_none(),absent);
 job.turn(STOCK,|cx|{let(result,work)=cx.with_original_effect(STOCK,|_,e|bridge.begin_close_original(e))?.unwrap();receive_original_retained_work::<ValueError>(cx,RetainedWorkOutcome{result:Ok(RetainedCloneStep::Progress(result?.unwrap())),work})?;Ok(())}).unwrap();
 let mut closed=false;for _ in 0..100000 {let done=job.turn(STOCK,|cx|{let(result,work)=cx.with_original_effect(STOCK,|_,e|bridge.close_step_original(e))?.unwrap();match result?{Close::Pending(p)=>{receive_original_retained_work::<ValueError>(cx,RetainedWorkOutcome{result:Ok(RetainedCloneStep::Progress(p)),work})?;Ok(false)},Close::Retire(RetainedWorkPoll::Pending{work:inner})=>{assert_eq!(inner,work);receive_original_retained_work::<ValueError>(cx,RetainedWorkOutcome{result:Ok(RetainedCloneStep::Progress(Default::default())),work})?;Ok(false)},Close::Retire(RetainedWorkPoll::Complete(turn))=>{assert_eq!(turn.work,work);receive_original_retained_work(cx,turn)?;Ok(false)},Close::Closed=>Ok(true)}}).unwrap();if done{closed=true;break}}
 assert!(closed);drop(bridge);
 for _ in 0..100000{if decoder.terminal_is_empty(){break}job.turn(STOCK,|cx|cx.with_original_retirement(|cx|{decoder.retirement_demands(cx.retained_grant().maximum_copy_bytes)?;decoder.close_on_source(cx)?;Ok(())})).unwrap()}assert!(decoder.terminal_is_empty());drop(decoder);job.retire(STOCK);
 }
}
