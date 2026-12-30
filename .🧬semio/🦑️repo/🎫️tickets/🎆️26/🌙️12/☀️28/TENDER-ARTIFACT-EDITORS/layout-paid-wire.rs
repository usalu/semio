//! 🧪️ Original-source PDF attachment copy into the actual bounded JSON receiver.
use layout_paged_projection::product_natural_json::{NaturalJsonAdvance,NaturalJsonOwner,NoValidation};
use pdf_attachment_copy_proof::AttachmentCopy;
use semio_framework_job::{default_now_us,receive_original_retained_work,Generation,OperationId,OriginalJobFixtureCaller};
use semio_framework_pack_json::ArtifactCanonicalJsonTree;
use semio_framework_value::{DslValue,RetainedCloneGrant,RetainedWorkPoll,paged::PagedBytes,retirement::controlled::ControlledRetirement};

fn grant()->RetainedCloneGrant{RetainedCloneGrant{maximum_items:4096,maximum_copy_bytes:65536,maximum_capacity_bytes:4<<20,maximum_release_bytes:4<<20,maximum_depth:128}}
fn stock()->RetainedCloneGrant{RetainedCloneGrant{maximum_items:usize::MAX/4,maximum_copy_bytes:usize::MAX/4,maximum_capacity_bytes:usize::MAX/4,maximum_release_bytes:usize::MAX/4,maximum_depth:128}}

#[test]
fn actual_export_paid_copy_to_bound_json_receive_and_cancel(){
 let input=include_bytes!("🗑️generated/layout-en.json");assert!(input.len()>65536);
 for cancel in [false,true] {
  let source=PagedBytes::<{isize::MAX as usize}>::try_from_slice(input).unwrap();
  let mut caller=OriginalJobFixtureCaller::admit(OperationId(1012),Generation(1),stock(),default_now_us,u64::MAX,u64::MAX);caller.retain_dispatch().unwrap();
  let mut copy=AttachmentCopy::new(2<<20);
  for _ in 0..100000 {if copy.completed().is_some(){break}caller.turn(grant(),|cx|{
   let d=copy.next_demand_bound()?;cx.admit_supply(d)?;
   let Some((turn,work))=cx.with_original_source_effect(cx.retained_grant(),|_,effect|copy.advance(&source,effect))? else{return Ok(())};
   assert_eq!(turn.work,work);receive_original_retained_work(cx,turn)?;Ok(())
  }).unwrap();}
  assert_eq!(copy.completed(),Some(input.as_slice()));
  let mut transferred=None;caller.turn(grant(),|cx|{
   let Some((turn,work))=cx.with_original_source_effect(cx.retained_grant(),|_,effect|copy.take(&mut transferred,effect))? else{return Ok(())};
   assert_eq!(turn.work,work);receive_original_retained_work(cx,turn)?;Ok(())
  }).unwrap();
  let bytes=transferred.take().expect("copied attachment transferred");
  let mut owner=NaturalJsonOwner::<DslValue>::with_owned_bytes_and_budget(bytes,2<<20,32<<20,|value|value as &dyn ArtifactCanonicalJsonTree,NoValidation);
  caller.turn(grant(),|cx|{cx.admit_supply(NaturalJsonOwner::<DslValue>::original_binding_demand())?;assert!(owner.bind_original_source(cx)?);Ok(())}).unwrap();
  let mut decoder=caller.receipted_decoder(grant());let mut interrupted=false;let mut observed_work=0;
  for step in 0..100000 {
   if cancel&&step==40 {caller.cancel().cancel_now();interrupted=true;break}
   if owner.output().is_some(){break}
   let turn=caller.turn_with_decoder(grant(),&mut decoder,|cx|{
    owner.check_original_source(cx)?;if let Some(d)=owner.next_work_demand()?{cx.admit_supply(d)?;if !cx.retained_work_can_enter(d){return Ok(NaturalJsonAdvance::Yield)}}owner.advance_measured(cx)
   }).unwrap();
   match turn {NaturalJsonAdvance::Progress(progress)|NaturalJsonAdvance::Ready(progress)=>observed_work=progress.completed_work_units,NaturalJsonAdvance::Yield=>{}}
  }
  if cancel {assert!(interrupted);assert!(observed_work>0);assert!(owner.output().is_none())}else{
   let expected:serde_json::Value=serde_json::from_slice(input).unwrap();assert_eq!(owner.output(),Some(&DslValue::from(expected)));
  }
  let mut output=None;if !cancel {for _ in 0..1000{if output.is_some(){break}caller.turn_with_decoder(grant(),&mut decoder,|cx|owner.take_output(&mut output,cx)).unwrap();}assert!(output.is_some());}
  owner.begin_close();for _ in 0..100000{if owner.terminal_is_empty(){break}caller.retirement_turn_with_decoder(grant(),&mut decoder,|cx|owner.close_measured(cx)).unwrap();}assert!(owner.terminal_is_empty());caller.close_decoder(&mut decoder,grant());
  for _ in 0..100000{if copy.terminal_is_empty(){break}caller.retirement_turn(grant(),|cx|{
   let Some((poll,work))=cx.with_original_source_effect(cx.retained_grant(),|_,effect|copy.close_step(65536,effect))? else{return Ok(())};
   match poll{RetainedWorkPoll::Complete(turn)=>{assert_eq!(turn.work,work);receive_original_retained_work(cx,turn)?;},RetainedWorkPoll::Pending{work:pending}=>{assert_eq!(pending,work);cx.consume_work(work);}}Ok(())
  }).unwrap();}assert!(copy.terminal_is_empty());
  if let Some(value)=output{let mut retired=ControlledRetirement::new(value).unwrap_or_else(|_|panic!("DslValue retirement"));for _ in 0..100000{if retired.terminal_is_empty(){break}caller.retirement_turn(grant(),|cx|{let body=cx.retained_grant().maximum_copy_bytes;semio_framework_job::close_original_effect_step(cx,retired.next_demand(body)?,|effect|retired.step(body,effect))?;Ok(())}).unwrap();}assert!(retired.terminal_is_empty());}
  caller.retire(stock());
 }
}
