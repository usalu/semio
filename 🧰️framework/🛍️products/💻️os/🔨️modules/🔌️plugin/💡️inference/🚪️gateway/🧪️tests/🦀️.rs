//! ♻️ Live callback closure preserves source while its original execution is fully retired.
#[cfg(test)]
use semio_plugin_decl_registry::ArtifactInferenceServiceMetadata;
#[cfg(test)]
use semio_plugin_decl_registry::ArtifactInferenceExecutionStep;
use semio_plugin_plugin_program::{ARTIFACT_INFERENCE_WIRE_VERSION, WireArtifactInferenceRequest};
use semio_plugin_decl_registry::{ArtifactInferenceExecution, ArtifactInferenceExecutionError, ArtifactInferenceExecutionRequest, WireArtifactInferenceBudget, WireArtifactInferenceCacheMode};
use semio_plugin_decl_registry::artifact_inference::ArtifactInferenceService;
use semio_framework_value::{ErasedSnapshotRetirement, RetirementDemand, ValueError};
use semio_framework_pack_json::JsonWriteSource;
use semio_framework_value::retained_clone::{RetainedCloneGrant,RetainedCloneProgress};

fn item()->RetainedCloneProgress{RetainedCloneProgress{copied_items:1,..Default::default()}}
use semio_framework_value::retirement::RetireOwned;
use std::cell::Cell;
use semio_plugin_extension::inference_gateway::ArtifactInferenceGateway;

/// 🪪️ Cancellation reaches the registered child only after paid execution cleanup under fixed copy.
#[test]
fn original_inference_gateway_closes_execution_before_same_child(){
 struct Child{source:usize,calls:Cell<usize>}
 fn cancel(request:&ArtifactInferenceExecutionRequest<'_>,context:&dyn std::any::Any, cx:&mut semio_plugin_decl_registry::ArtifactInferenceStepContext<'_>)->Result<ArtifactInferenceExecutionStep,ArtifactInferenceExecutionError>{let child=context.downcast_ref::<Child>().unwrap();assert_eq!((request.operation,request.generation),(97146,17));assert_eq!(request.canonical_payload.as_ptr()as usize,child.source);assert!(request.cancelled);child.calls.set(child.calls.get()+1);Ok(ArtifactInferenceExecutionStep{execution:None,retained_progress:item(),terminal:true})}
 fn demand(request:&ArtifactInferenceExecutionRequest<'_>,context:&dyn std::any::Any,_copy:usize)->Result<RetirementDemand,ValueError>{let child=context.downcast_ref::<Child>().unwrap();assert_eq!(request.canonical_payload.as_ptr()as usize,child.source);Ok(RetirementDemand{depth:1,..Default::default()})}
 let metadata=ArtifactInferenceServiceMetadata{owner:"test.gateway.close",artifact_kind:"test.gateway.close",artifact_schema:"test.gateway.close",artifact_schema_version:1,inference_schema:"test.gateway.close",inference_schema_version:1,algorithm_version:1,policy_version:1,payload:None};semio_plugin_extension::artifact_inference::register_artifact_inference_service(ArtifactInferenceService::new_contextual(metadata,cancel,demand)).unwrap();
 for copy in [1,3,64]{
  let raw=b"same original raw caller";let grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:copy,maximum_capacity_bytes:1048576,maximum_release_bytes:1048576,maximum_depth:128};let request=WireArtifactInferenceRequest{wire_version:ARTIFACT_INFERENCE_WIRE_VERSION,owner:metadata.owner.into(),artifact_kind:metadata.artifact_kind.into(),artifact_schema:metadata.artifact_schema.into(),artifact_schema_version:1,inference_schema:metadata.inference_schema.into(),inference_schema_version:1,algorithm_version:1,policy_version:1,revision:11,generation:17,source_dialect:"same original dialect".into(),policy:b"same original policy".to_vec(),budgets:WireArtifactInferenceBudget{allocation_bytes:1048576,work_units:1,recursion_depth:128},retained:grant,cancellation_id:"same original cancellation".into(),previous_state:Some(b"same original checkpoint".to_vec()),requested_cache_mode:WireArtifactInferenceCacheMode::Cold,canonical_payload:Vec::new(),dependencies:vec![("same original dependency".into(),b"same dependency payload".to_vec())]};let child=Child{source:raw.as_ptr()as usize,calls:Cell::new(0)};
  let mut caller=semio_plugin_testing_laws::OriginalFixtureCaller::admit().unwrap();let mut cx=caller.context();let recipient=cx.original_recipient_identity();let maximum_turns=semio_plugin_testing_laws::OriginalFixtureCaller::maximum_turns();let mut owner=ArtifactInferenceGateway::new(cx.operation().0,cx.generation().0,raw);owner.request=Some(request);owner.stage=3;owner.payload=(0,raw.len());owner.child_live=true;owner.discarded_execution=Some(ArtifactInferenceExecution{retirement_progress:Default::default(),canonical_payload:Some(b"same retained execution".to_vec()),diagnostics:Vec::new(),validity:"valid".into(),quality:"same original quality".into(),complete:false,actual_cache_mode:WireArtifactInferenceCacheMode::Cold});owner.begin_close();
  for turn in 0..maximum_turns{
   let(discarded,active,calls)=(owner.discarded_execution.is_some(),owner.active.is_some(),child.calls.get());let(quoted,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||owner.retirement_demands_with_context(Some(&child),raw,copy));let quote=quoted.unwrap();assert_eq!((heap.requested_bytes,heap.released_bytes),(0,0));assert!(quote.capacity_bytes<=grant.maximum_capacity_bytes&&quote.release_bytes<=grant.maximum_release_bytes&&quote.depth<=grant.maximum_depth);let grant=RetainedCloneGrant{maximum_copy_bytes:copy.max(quote.copy_bytes),..grant};let before=cx.retained_progress();let fuel=cx.fuel_remaining();let mut stepped=None;let(loan,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||cx.with_retained_loan(RetainedCloneGrant{maximum_items:0,..grant},|same|{stepped=Some(owner.step(raw,same,Some(&child)));Ok(())}));loan.unwrap();let result=stepped.unwrap();assert!(result.refusal.is_none()&&result.payload.is_none());assert_eq!((heap.requested_bytes,heap.released_bytes),(0,0));assert_eq!(cx.retained_progress(),before);assert_eq!(cx.fuel_remaining(),fuel);
   let before=cx.retained_progress();let mut stepped=None;let(loan,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||cx.with_retained_loan(grant,|same|{stepped=Some(owner.step(raw,same,Some(&child)));Ok(())}));loan.unwrap();let result=stepped.unwrap();let after=cx.retained_progress();assert_eq!(cx.original_recipient_identity(),recipient);assert_eq!(after.copied_items-before.copied_items,result.retained_progress.copied_items);assert_eq!(after.retained_capacity_bytes-before.retained_capacity_bytes,result.retained_progress.retained_capacity_bytes);assert_eq!(after.released_bytes-before.released_bytes,result.retained_progress.released_bytes);assert!(result.refusal.is_none()&&result.payload.is_none());assert_eq!((heap.requested_bytes,heap.released_bytes),(result.retained_progress.retained_capacity_bytes,result.retained_progress.released_bytes));assert!(result.retained_progress.fits(grant));if discarded||(active&&calls==0){assert_eq!(child.calls.get(),0);}assert_eq!(owner.canonical(raw).as_ptr()as usize,child.source);if owner.terminal_is_empty(){break}assert!(turn+1<maximum_turns,"original gateway close stalled copy={copy} live={} discarded={} active={}",owner.child_live,owner.discarded_execution.is_some(),owner.active.is_some());
  }
  assert_eq!(child.calls.get(),1);let(_,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||drop(owner));assert_eq!((heap.requested_bytes,heap.released_bytes),(0,0));let fuel=cx.fuel_remaining();drop(cx);caller.retire(fuel).unwrap();
 }
}

/// 🖼️ A published or final frame as its header record with the canonical payload read back from the body.
fn record(frame:&[u8])->serde_json::Value{
 let(header,body)=semio_framework::split_inference_frame(frame).expect("the output is framed");
 let mut header:serde_json::Value=serde_json::from_slice(header).unwrap();
 if let Some(length)=header["canonicalPayload"].as_u64(){assert_eq!(length as usize,body.len());header["canonicalPayload"]=serde_json::json!(body);}
 header
}

/// 🧩️ Intermediate results reach the caller while the child stays live; cancellation during or after a hand-over releases request and child.
#[test]
fn original_inference_gateway_publishes_partials_before_the_final_result(){
 struct Script{steps:Vec<serde_json::Value>,cursor:Cell<usize>,cancelled:Cell<usize>}
 fn run(request:&ArtifactInferenceExecutionRequest<'_>,context:&dyn std::any::Any, _cx:&mut semio_plugin_decl_registry::ArtifactInferenceStepContext<'_>)->Result<ArtifactInferenceExecutionStep,ArtifactInferenceExecutionError>{
  let script=context.downcast_ref::<Script>().unwrap();
  if request.cancelled{script.cancelled.set(script.cancelled.get()+1);return Ok(ArtifactInferenceExecutionStep{execution:None,retained_progress:item(),terminal:true})}
  let step=&script.steps[script.cursor.get()];script.cursor.set(script.cursor.get()+1);
  let payload=match step["oversizedBy"].as_u64(){Some(excess)=>vec![7;semio_plugin_extension::inference_gateway::ARTIFACT_INFERENCE_PARTIAL_MAXIMUM_BYTES+excess as usize],None=>step["payload"].as_str().unwrap().as_bytes().to_vec()};
  let complete=step["complete"].as_bool().unwrap();
  Ok(ArtifactInferenceExecutionStep{execution:Some(ArtifactInferenceExecution{retirement_progress:Default::default(),canonical_payload:Some(payload),diagnostics:Vec::new(),validity:"valid".into(),quality:"exact".into(),complete,actual_cache_mode:WireArtifactInferenceCacheMode::Cold}),retained_progress:item(),terminal:complete})
 }
 fn demand(_request:&ArtifactInferenceExecutionRequest<'_>,_context:&dyn std::any::Any,_copy:usize)->Result<RetirementDemand,ValueError>{Ok(RetirementDemand{depth:1,..Default::default()})}
 let fixture:serde_json::Value=serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).unwrap();
 assert_eq!(fixture["maximumPartialBytes"],semio_plugin_extension::inference_gateway::ARTIFACT_INFERENCE_PARTIAL_MAXIMUM_BYTES);
 let metadata=ArtifactInferenceServiceMetadata{owner:"test.gateway.partial",artifact_kind:"test.gateway.partial",artifact_schema:"test.gateway.partial",artifact_schema_version:1,inference_schema:"test.gateway.partial",inference_schema_version:1,algorithm_version:1,policy_version:1,payload:None};
 semio_plugin_extension::artifact_inference::register_artifact_inference_service(ArtifactInferenceService::new_contextual(metadata,run,demand)).unwrap();
 let grant=RetainedCloneGrant{maximum_items:64,maximum_copy_bytes:1<<20,maximum_capacity_bytes:4<<20,maximum_release_bytes:4<<20,maximum_depth:128};
 for case in fixture["cases"].as_array().unwrap(){
  let name=case["name"].as_str().unwrap();let raw=b"one raw caller";
  let script=Script{steps:case["steps"].as_array().unwrap().clone(),cursor:Cell::new(0),cancelled:Cell::new(0)};
  let request=WireArtifactInferenceRequest{wire_version:ARTIFACT_INFERENCE_WIRE_VERSION,owner:metadata.owner.into(),artifact_kind:metadata.artifact_kind.into(),artifact_schema:metadata.artifact_schema.into(),artifact_schema_version:1,inference_schema:metadata.inference_schema.into(),inference_schema_version:1,algorithm_version:1,policy_version:1,revision:11,generation:17,source_dialect:"dialect".into(),policy:Vec::new(),budgets:WireArtifactInferenceBudget{allocation_bytes:1048576,work_units:1_000_000,recursion_depth:128},retained:grant,cancellation_id:name.into(),previous_state:None,requested_cache_mode:WireArtifactInferenceCacheMode::Cold,canonical_payload:Vec::new(),dependencies:Vec::new()};
  let mut caller=semio_plugin_testing_laws::OriginalFixtureCaller::admit().unwrap();let mut cx=caller.context();
  let mut owner=ArtifactInferenceGateway::new(cx.operation().0,cx.generation().0,raw);owner.request=Some(request);owner.stage=3;
  let mut partials=Vec::new();let mut chunks=Vec::new();let mut final_result=None;let mut cancelled=false;
  for _ in 0..semio_plugin_testing_laws::OriginalFixtureCaller::maximum_turns(){
   if !cancelled&&(case["cancelAtStage"].as_u64()==Some(u64::from(owner.stage))||case["cancelAfterPartials"].as_u64()==Some(partials.len()as u64)){owner.begin_close();cancelled=true;}
   let mut stepped=None;cx.with_retained_loan(grant,|same|{stepped=Some(owner.step(raw,same,Some(&script)));Ok(())}).unwrap();let answer=stepped.unwrap();
   assert!(answer.refusal.is_none(),"{name}");
   if let Some(partial)=answer.partial{assert!(!cancelled,"{name}");match partial.strip_prefix(&semio_framework::INFERENCE_CHUNK_MAGIC){Some(piece)=>{assert!(piece.len()<=semio_framework::INFERENCE_CHUNK_BYTES,"{name}");chunks.extend_from_slice(piece);}None=>partials.push(record(&partial))}}
   if let Some(payload)=answer.payload{assert!(payload.len()<=semio_framework::INFERENCE_CHUNK_BYTES,"{name}");chunks.extend_from_slice(&payload);final_result=Some(record(&chunks));}
   if owner.terminal_is_empty()&&(cancelled||final_result.is_some()){break}
  }
  assert!(owner.terminal_is_empty(),"{name}");
  assert_eq!(script.cancelled.get(),usize::from(cancelled),"{name}");
  let expected=case["partials"].as_array().unwrap();assert_eq!(partials.len(),expected.len(),"{name}");
  for(partial,expected)in partials.iter().zip(expected){
   assert_eq!(partial["complete"],false,"{name}");
   match expected["payload"].as_str(){
    Some(text)=>assert_eq!(partial["canonicalPayload"],serde_json::json!(text.as_bytes()),"{name}"),
    None=>{assert!(partial["canonicalPayload"].is_null(),"{name}");assert_eq!(partial["diagnostics"][0]["code"],expected["diagnostic"],"{name}");}
   }
  }
  match (case["final"].as_str(),case["finalOversizedBy"].as_u64()){
   (Some(text),_)=>{let result=final_result.unwrap();assert_eq!(result["complete"],true,"{name}");assert_eq!(result["canonicalPayload"],serde_json::json!(text.as_bytes()),"{name}");}
   (None,Some(excess))=>{let result=final_result.unwrap();assert!(chunks.len()>semio_framework::INFERENCE_CHUNK_BYTES,"{name}");assert_eq!(result["canonicalPayload"],serde_json::json!(vec![7u8;semio_plugin_extension::inference_gateway::ARTIFACT_INFERENCE_PARTIAL_MAXIMUM_BYTES+excess as usize]),"{name}");}
   (None,None)=>assert!(final_result.is_none(),"{name}"),
  }
  let fuel=cx.fuel_remaining();drop(owner);drop(cx);caller.retire(fuel).unwrap();
 }
}

/// 🐘️ A member no turn could hold is refused by name and size; one that fits passes.
#[test]
fn a_member_larger_than_a_turn_grant_is_refused_by_name_and_size() {
    ArtifactInferenceGateway::fits_one_turn("document:pack", 64, 64).expect("fits exactly");
    let error = ArtifactInferenceGateway::fits_one_turn("document:pack", 65, 64).expect_err("too large");
    assert!(error.message.starts_with(semio_framework::INFERENCE_MEMBER_TOO_LARGE) && error.message.contains("document:pack") && error.message.contains("65") && error.message.contains("64"), "{}", error.message);
}
