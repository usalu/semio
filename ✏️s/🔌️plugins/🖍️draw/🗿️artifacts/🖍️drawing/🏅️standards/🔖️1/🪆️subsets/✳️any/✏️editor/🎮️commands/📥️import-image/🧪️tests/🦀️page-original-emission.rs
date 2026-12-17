//! 🧪️ Image emission pages preserve retained mutations and cancellation.
 use super::*;
 use semio_framework_job::{OriginalJobFixtureCaller,OperationId,Generation};
 use semio_framework_value::{RetainedCloneGrant,retained_clone::RetainedCloneClose};
 use semio_s_artifact_draw_drawing_model::snapshot::DrawingSnapshot;

 fn grant()->RetainedCloneGrant{RetainedCloneGrant{maximum_items:64,maximum_copy_bytes:1<<20,maximum_capacity_bytes:16<<20,maximum_release_bytes:1<<20,maximum_depth:4096}}
 fn caller()->OriginalJobFixtureCaller{OriginalJobFixtureCaller::admit(OperationId(7311),Generation(1),RetainedCloneGrant{maximum_items:1_000_000,maximum_copy_bytes:1<<28,maximum_capacity_bytes:1<<27,maximum_release_bytes:1<<27,maximum_depth:4096},||Some(1),u64::MAX,1_000_000)}
 fn source()->Emission{
  let data:serde_json::Value=serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).unwrap();
  let asset:DrawingImageAsset=serde_json::from_value(data["cases"][0]["expected"].clone()).unwrap();
  let operation=ImagePublicationOperation{canonical_base_revision:&[0;32],app_instance_id:1,operation_id:7311,generation:1,authoring_seed:"image"};
  let input=ImagePublicationInput{name:Some("image.png"),parent_id:None,insert_index:None};
  let mut job=DrawingImagePublicationJob::new_original(asset,operation);
  for _ in 0..20000{if job.ready(){break}job.advance_original(&DrawingSnapshot::default(),&input,&operation,grant()).unwrap();}
  assert!(job.ready());
  let (output,_)=job.take_result_original(&input,&operation,grant()).unwrap().unwrap();
  let mut emit=Emit::default();emit.artifact_mutations=output.mutations;emit.interaction_writes=output.selection;
  (Ok(emit),EphemeralEmit::default())
 }
 fn checked(emission:&mut Emission,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
  let before=cx.retained_progress();let (result,physical)=semio_framework_trace::observe_heap_allocations_on_this_thread(||page_original_emission(emission,cx));let after=cx.retained_progress();
  assert!(!physical.overflowed);assert_eq!(physical.requested_bytes,after.retained_capacity_bytes-before.retained_capacity_bytes);assert_eq!(physical.released_bytes,after.released_bytes-before.released_bytes);result
 }
 fn close(mut emission:Option<Emission>,caller:&mut OriginalJobFixtureCaller){
  let mut retirement=RetainedCloneClose::default();
  for _ in 0..100000{
   if emission.is_none()&&retirement.is_empty(){return}
   caller.turn(grant(),|cx|{
    let body=cx.retained_grant().maximum_copy_bytes;
    let demand=retirement.next_owner_demands::<Emission>(emission.is_some(),&None,body)?;
    close_original_effect_step(cx,demand,|effect|if retirement.is_empty(){let turn=retirement.begin_granted(&mut emission,effect);RetainedWorkPoll::Complete(RetainedWorkOutcome{work:turn.work,result:turn.result.map(|step|step.unwrap_or(RetainedCloneStep::Complete(Default::default()))).map_err(OriginalRetirementFailure::from)})}else{retirement.step_granted(body,effect)})?;
    Ok(())
   }).unwrap();
  }
  panic!("image page test retirement stalled")
 }
 #[test]
 fn original_image_mutations_remain_owned_through_denial_transfer_and_cancel(){
  for stop in 0..=5{
   let mut caller=caller();let mut emission=source();
   for _ in 0..stop{
    caller.turn(grant(),|cx|{assert!(!checked(&mut emission,cx)?);Ok(())}).unwrap();
   }
   let emit=emission.0.as_ref().unwrap();
   let remaining=emit.artifact_mutations.len();let written=emit.artifact_mutation_pages.as_ref().map_or(0,|p|p.len());assert_eq!(remaining+written,2);assert_eq!(emit.interaction_writes.len(),1);
   for denied in [RetainedCloneGrant{maximum_items:0,..grant()},RetainedCloneGrant{maximum_copy_bytes:0,..grant()},RetainedCloneGrant{maximum_depth:0,..grant()}]{
    if stop==5{break}caller.turn(denied,|cx|{assert!(!checked(&mut emission,cx)?);Ok(())}).unwrap();
    let emit=emission.0.as_ref().unwrap();assert_eq!(emit.artifact_mutations.len(),remaining);assert_eq!(emit.artifact_mutation_pages.as_ref().map_or(0,|p|p.len()),written);
   }
   if stop==5{
    caller.turn(grant(),|cx|{assert!(checked(&mut emission,cx)?);Ok(())}).unwrap();
    let emit=emission.0.as_ref().unwrap();let pages=emit.artifact_mutation_pages.as_ref().unwrap();let mut iter=pages.iter();assert!(matches!(iter.next(),Some(DrawingMutation::ImportImageAsset(_))));assert!(matches!(iter.next(),Some(DrawingMutation::CreateLayer(_))));assert!(iter.next().is_none());assert_eq!(emit.artifact_mutations.capacity(),0);
   }
   close(Some(emission),&mut caller);caller.retire(grant());
  }
 }
