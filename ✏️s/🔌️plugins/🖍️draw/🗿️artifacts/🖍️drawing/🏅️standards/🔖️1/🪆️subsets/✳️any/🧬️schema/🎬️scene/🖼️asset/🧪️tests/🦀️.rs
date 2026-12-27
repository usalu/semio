//! 🧪️ Candidate URI work stays with the original raster across same-ID replacement and cancellation.
use super::*;
use semio_framework_job::{OriginalJobFixtureCaller,OperationId,Generation,StepContext,OriginalTurnFailure};
use semio_framework_value::{retained_clone::RetainedCloneClose,RetainedWorkPoll};
use std::{mem::ManuallyDrop,sync::Arc};

fn grant()->RetainedCloneGrant{RetainedCloneGrant{maximum_items:64,maximum_copy_bytes:32768,maximum_capacity_bytes:1<<20,maximum_release_bytes:1<<20,maximum_depth:4096}}
fn caller()->OriginalJobFixtureCaller{OriginalJobFixtureCaller::admit(OperationId(731),Generation(1),RetainedCloneGrant{maximum_items:1_000_000,maximum_copy_bytes:1<<28,maximum_capacity_bytes:1<<26,maximum_release_bytes:1<<26,maximum_depth:4096},||Some(1),u64::MAX,1_000_000)}
fn effected<R>(cx:&mut StepContext<'_>,run:impl FnOnce(&mut RetainedAllocationEffect<'_>)->R)->Result<Option<(R,u128)>,OriginalTurnFailure>{cx.with_original_effect(cx.retained_grant(),|_,effect|run(effect))}
fn outcome<E>(poll:RetainedWorkPoll<RetainedCloneStep,E>)->RetainedWorkOutcome<RetainedCloneStep,E>{match poll{RetainedWorkPoll::Complete(turn)=>turn,RetainedWorkPoll::Pending{work}=>RetainedWorkOutcome{result:Ok(RetainedCloneStep::Progress(Default::default())),work}}}
fn advance(job:&mut PreparedRasterSourceWork,body:usize,cx:&mut StepContext<'_>)->Result<(),OriginalTurnFailure>{let grant=cx.retained_grant();let Some((result,performed))=cx.with_original_source_effect(grant,|_,effect|job.advance(body,effect))?else{return Ok(())};cx.consume_fuel(u64::try_from(performed).unwrap_or(u64::MAX));let step=result.map_err(|error|OriginalTurnFailure::debit_original(error,cx))?;cx.consume_retained(step.progress())?;Ok(())}
fn close(job:&mut PreparedRasterSourceWork,caller:&mut OriginalJobFixtureCaller){job.cancel();for _ in 0..10000{if job.terminal_is_empty(){return}caller.turn(grant(),|cx|{let _=job.close_demands(4096)?;let Some((poll,performed))=effected(cx,|effect|job.close_step(4096,effect))? else{return Ok(())};semio_framework_job::receive_original_retained_work(cx,RetainedWorkOutcome{result:outcome(poll).result,work:performed})?;Ok(())}).unwrap();}panic!("finite source close")}
fn retire<T:RetireOwned>(caller:&mut OriginalJobFixtureCaller,value:T){let mut value=ManuallyDrop::new(Some(value));let mut close=RetainedCloneClose::default();for _ in 0..10000{if value.is_none()&&close.is_empty(){return}caller.turn(grant(),|cx|{let Some((poll,performed))=effected(cx,|effect|if close.is_empty(){let turn=close.begin_granted(&mut value,effect);RetainedWorkPoll::Complete(RetainedWorkOutcome{result:turn.result.map(|step|step.unwrap()).map_err(Into::into),work:turn.work})}else{close.step_granted(4096,effect)})? else{return Ok(())};semio_framework_job::receive_original_retained_work(cx,RetainedWorkOutcome{result:outcome(poll).result,work:performed})?;Ok(())}).unwrap();}panic!("finite URI retirement")}
fn fixture()->(SceneIdentity,usize,RasterSceneAsset,RasterSceneAsset){let data:serde_json::Value=serde_json::from_str(include_str!("🔣️.json")).unwrap();let image=|key|{let pixels:Vec<u8>=serde_json::from_value(data[key].clone()).unwrap();let samples=semio_framework_value_persistent::list::PagedList::try_from_iter(pixels.chunks_exact(4).map(|p|[p[0],p[1],p[2],p[3]])).unwrap();PagedRaster{width:data["width"].as_u64().unwrap() as u32,height:data["height"].as_u64().unwrap() as u32,samples}};let asset=|key|RasterSceneAsset{picture:None,id:data["id"].as_str().unwrap().into(),image:Arc::new(image(key))};(SceneIdentity{instance:data["instance"].as_u64().unwrap() as u32,base:data["base"].as_u64().unwrap(),generation:data["generation"].as_u64().unwrap(),revision:[data["revisionByte"].as_u64().unwrap() as u8;32]},data["index"].as_u64().unwrap() as usize,asset("original"),asset("replacement"))}

#[test]
fn exact_candidate_keeps_the_captured_raster_and_gates_publication(){
 let (identity,index,asset,replacement)=fixture();let pointer=Arc::as_ptr(&asset.image);for denied in [RetainedCloneGrant{maximum_items:0,..grant()},RetainedCloneGrant{maximum_items:1,..grant()},RetainedCloneGrant{maximum_items:2,..grant()},RetainedCloneGrant{maximum_copy_bytes:PreparedRasterSourceWork::admission_copy_bytes()-1,..grant()}]{let turn=PreparedRasterSourceWork::admit(identity,index,&asset,67_108_864,100_000_000,denied);assert!(turn.result.unwrap().is_none());assert_eq!(turn.work,0);assert_eq!(Arc::strong_count(&asset.image),1);}
 let mut caller=caller();let mut candidate=None;caller.turn(grant(),|cx|{let turn=PreparedRasterSourceWork::admit(identity,index,&asset,67_108_864,100_000_000,cx.retained_grant());let result=turn.result.map(|value|{let(job,progress)=value.unwrap();candidate=Some(job);RetainedCloneStep::Progress(progress)});semio_framework_job::receive_original_retained_work(cx,RetainedWorkOutcome{result,work:turn.work})?;Ok(())}).unwrap();let mut candidate=candidate.unwrap();assert_eq!(std::ptr::from_ref(candidate.source().unwrap()),pointer);assert_ne!(std::ptr::from_ref(candidate.source().unwrap()),Arc::as_ptr(&replacement.image));assert!(candidate.take_output(identity,index,grant()).result.is_err());
 for _ in 0..10000{if candidate.output_ready(){break}caller.turn(grant(),|cx|{advance(&mut candidate,4096,cx)?;Ok(())}).unwrap();}assert!(candidate.output_ready());let changed=SceneIdentity{generation:identity.generation+1,..identity};assert!(candidate.take_output(changed,index,grant()).result.is_err());assert!(candidate.take_output(identity,index+1,grant()).result.is_err());let mut output=None;caller.turn(grant(),|cx|{let turn=candidate.take_output(identity,index,cx.retained_grant());let result=turn.result.map(|value|{let(uri,progress)=value.unwrap();output=Some(uri);RetainedCloneStep::Progress(progress)});semio_framework_job::receive_original_retained_work(cx,RetainedWorkOutcome{result,work:turn.work})?;Ok(())}).unwrap();let output=output.unwrap();assert!(output.bytes(changed,index).is_none());assert!(output.bytes(identity,index+1).is_none());assert!(output.bytes(identity,index).unwrap().retained_bytes().contiguous_at(0).unwrap().starts_with(b"data:image/png;base64,"));close(&mut candidate,&mut caller);retire(&mut caller,output);assert_eq!(Arc::strong_count(&asset.image),1);retire(&mut caller,asset);retire(&mut caller,replacement);caller.retire(grant());
}

#[test]
fn cancellation_and_refused_encoder_hold_the_lease_until_funded_close(){
 let (identity,index,asset,replacement)=fixture();let data:serde_json::Value=serde_json::from_str(include_str!("🔣️.json")).unwrap();let mut cases=data["cancelTurns"].as_array().unwrap().iter().map(|value|(67_108_864,value.as_u64().unwrap() as usize)).collect::<Vec<_>>();cases.push((1,0));for (limit,turns) in cases{let mut caller=caller();let mut candidate=None;caller.turn(grant(),|cx|{let turn=PreparedRasterSourceWork::admit(identity,index,&asset,limit,100_000_000,cx.retained_grant());let result=turn.result.map(|value|{let(job,progress)=value.unwrap();candidate=Some(job);RetainedCloneStep::Progress(progress)});semio_framework_job::receive_original_retained_work(cx,RetainedWorkOutcome{result,work:turn.work})?;Ok(())}).unwrap();let mut candidate=candidate.unwrap();assert_eq!(candidate.failure().is_some(),limit==1);for _ in 0..turns{if candidate.output_ready(){break}caller.turn(grant(),|cx|{advance(&mut candidate,1,cx)?;Ok(())}).unwrap();}candidate.cancel();assert!(candidate.take_output(identity,index,grant()).result.is_err());close(&mut candidate,&mut caller);assert_eq!(Arc::strong_count(&asset.image),1);caller.retire(grant());}let mut caller=caller();retire(&mut caller,asset);retire(&mut caller,replacement);caller.retire(grant());
}

#[test]
fn same_raster_uri_rebind_is_funded_and_rejects_replacement() {
 let (old,index,asset,replacement)=fixture();
 let same=RasterSceneAsset{picture:None,id:asset.id.clone(),image:Arc::clone(&asset.image)};
 let next=SceneIdentity{generation:old.generation+1,revision:[18;32],..old};
 let mut caller=caller();let mut candidate=None;
 caller.turn(grant(),|cx|{
  let turn=PreparedRasterSourceWork::admit(old,index,&asset,67_108_864,100_000_000,cx.retained_grant());
  let result=turn.result.map(|value|{let(job,progress)=value.unwrap();candidate=Some(job);RetainedCloneStep::Progress(progress)});
  semio_framework_job::receive_original_retained_work(cx,RetainedWorkOutcome{result,work:turn.work})?;Ok(())
 }).unwrap();
 let mut candidate=candidate.unwrap();
 for _ in 0..10000 {
  if candidate.output_ready(){break}
  caller.turn(grant(),|cx|{advance(&mut candidate,4096,cx)?;Ok(())}).unwrap();
 }
 assert!(candidate.output_ready());let mut output=None;
 caller.turn(grant(),|cx|{
  let turn=candidate.take_output(old,index,cx.retained_grant());
  let result=turn.result.map(|value|{let(uri,progress)=value.unwrap();output=Some(uri);RetainedCloneStep::Progress(progress)});
  semio_framework_job::receive_original_retained_work(cx,RetainedWorkOutcome{result,work:turn.work})?;Ok(())
 }).unwrap();
 let mut output=output.unwrap();
 close(&mut candidate,&mut caller);
 assert_eq!(Arc::strong_count(&asset.image),3);
 let bytes=std::mem::size_of::<SceneIdentity>()+std::mem::size_of::<usize>();
 for denied in [RetainedCloneGrant{maximum_items:0,..grant()},RetainedCloneGrant{maximum_copy_bytes:bytes-1,..grant()}] {
  let turn=output.rebind(old,index,&asset,next,index,&same,denied);
  assert_eq!(turn.work,0);assert!(turn.result.unwrap().is_none());
  assert!(output.bytes(old,index).is_some());
 }
 assert!(output.rebind(old,index,&asset,next,index,&replacement,grant()).result.is_err());
 assert!(output.bytes(old,index).is_some());
 caller.turn(grant(),|cx|{
  let turn=output.rebind(old,index,&asset,next,index,&same,cx.retained_grant());
  let result=turn.result.map(|progress|RetainedCloneStep::Progress(progress.unwrap()));
  semio_framework_job::receive_original_retained_work(cx,RetainedWorkOutcome{result,work:turn.work})?;Ok(())
 }).unwrap();
 assert!(output.bytes(old,index).is_none());
 assert!(output.bytes(next,index).unwrap().retained_bytes().contiguous_at(0).unwrap().starts_with(b"data:image/png;base64,"));
 let witness=Arc::downgrade(&asset.image);
 retire(&mut caller,same);retire(&mut caller,asset);
 assert!(witness.upgrade().is_some());
 retire(&mut caller,output);
 assert!(witness.upgrade().is_none());
 retire(&mut caller,replacement);
 caller.retire(grant());
}
