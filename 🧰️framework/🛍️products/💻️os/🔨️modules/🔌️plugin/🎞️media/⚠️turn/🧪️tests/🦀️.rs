//! 🎞️ Actual media domain owners preserve source fields across denied birth, paid projection, and cancellation close.
use semio_framework::{MediaError, MediaType};
use semio_plugin_document_media::media_operation_refusal::{MediaOperationRefusal, MediaOperationSource};
use semio_framework_job::{OriginalDomainFailure, OriginalDomainProjection, OriginalDomainView as V};
use semio_framework_value::RetainedCloneProgress;
use semio_plugin_decl_app::media_type;
use semio_framework_job::{OriginalCallerSourceParent, OperationId, Generation, StepBudget, RetainedCloneGrant, admit_original_domain_failure, original_domain_failure_demand, close_original_retained_step, close_original_effect_step};
use semio_framework_job_payload::{JobPayloadAuthority};
use semio_framework_value::retirement::controlled::ControlledRetirement;

/// 🎟️ Verifies the real media cancellation issuer against its original creation source and System heap.
#[cfg_attr(test,test)]
pub fn media_original_cancellation_issuer_birth_and_close(){semio_plugin_operation::cancellation_issuer_original_creation_physical_birth_and_close()}

/// 🚧️ An unready cancellation issuer refuses scope renewal typed after its bound, never livelocking.
#[cfg_attr(test,test)]
pub fn media_unready_cancellation_issuer_renewal_refuses_typed(){semio_plugin_operation::cancellation_issuer_unready_renewal_refuses_typed_after_its_bound()}

/// 🧪️ The neutral corpus drives the original source constructor and complete physical owner ladder.
#[cfg_attr(test,test)]
pub fn media_original_domain_pending_publication_and_cancelled_close(){
 use semio_framework_job::OriginalDomainReservation;use semio_framework_job_testing_caller::OriginalJobFixtureCaller;
 let corpus:serde_json::Value=serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).unwrap();
 for copy in [1,3,64]{
  let stock=RetainedCloneGrant{maximum_items:65536,maximum_copy_bytes:134217728,maximum_capacity_bytes:268435456,maximum_release_bytes:536870912,maximum_depth:4096};
  let((mut caller,mut source),initial)=semio_framework_trace::observe_heap_allocations_on_this_thread(||{
   let row=&corpus["cases"][0]["source"];(OriginalJobFixtureCaller::admit(OperationId(corpus["sourceIdentity"][0].as_u64().unwrap()),Generation(corpus["sourceIdentity"][1].as_u64().unwrap()),stock,||Some(1000),1500,32768),Some(MediaOperationRefusal{source:MediaOperationSource::Media(MediaError::Payload(row["port"].as_str().unwrap().into(),row["message"].as_str().unwrap().into()))}))
  });
  let(mut born,mut released)=(initial.requested_bytes,initial.released_bytes);let pointers=match &source.as_ref().unwrap().source{MediaOperationSource::Media(MediaError::Payload(port,message))=>(port.as_ptr(),message.as_ptr()),_=>unreachable!()};
  let identity=caller.turn(stock,|cx|Ok(cx.original_recipient_identity())).unwrap();let mut reservation=OriginalDomainReservation::<MediaOperationRefusal>::new();let mut failure=None;
  for row in corpus["cases"].as_array().unwrap(){
   let loan=RetainedCloneGrant{maximum_capacity_bytes:row["capacity"].as_u64().unwrap()as usize,..stock};
   caller.turn(stock,|cx|{let before=cx.retained_progress();let fuel=cx.fuel_remaining();
    let(result,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||cx.with_retained_loan(loan,|same|reservation.prepare(same)));let prepared=result?;
    assert_eq!(prepared,row["expected"]=="published");
    if prepared{assert_eq!(heap.requested_bytes,original_domain_failure_demand::<MediaOperationRefusal>().capacity_bytes);assert_eq!(heap.released_bytes,0);assert_eq!(cx.fuel_remaining(),fuel-1)}else{assert_eq!((heap.requested_bytes,heap.released_bytes),(0,0));assert_eq!(cx.retained_progress(),before);assert_eq!(cx.fuel_remaining(),fuel);match &source.as_ref().unwrap().source{MediaOperationSource::Media(MediaError::Payload(port,message))=>assert_eq!((port.as_ptr(),message.as_ptr()),pointers),_=>unreachable!()}}
    born+=heap.requested_bytes;released+=heap.released_bytes;assert_eq!(cx.original_recipient_identity(),identity);Ok(())}).unwrap();
  }
  caller.turn(stock,|cx|{assert!(reservation.with_body(cx,|_,slot|{*slot=source.take();Ok(())})?.is_some());let fuel=cx.fuel_remaining();let(result,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||admit_original_domain_failure(&mut reservation,cx));failure=result?;assert!(failure.is_some()&&source.is_none()&&reservation.terminal_is_empty());assert_eq!((heap.requested_bytes,heap.released_bytes),(0,0));assert_eq!(cx.fuel_remaining(),fuel-1);Ok(())}).unwrap();
  let failure=failure.unwrap();let domain=failure.primary_domain().unwrap();let projection=domain.projection();assert_eq!(domain.message().as_ptr(),pointers.1);assert!(matches!(projection.projection_view(&[1]).unwrap(),V::IntrinsicText(port)if port.as_ptr()==pointers.0));assert!(matches!(projection.projection_view(&[2]).unwrap(),V::IntrinsicText(message)if message.as_ptr()==pointers.1));assert!(matches!(projection.projection_view(&[3]).unwrap(),V::IntrinsicNull));assert!(matches!(projection.projection_view(&[4]).unwrap(),V::IntrinsicNull));assert_eq!(projection.projection_key(&[],4).unwrap(),"accepted");
  let(mut closing,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||ControlledRetirement::new(failure).unwrap_or_else(|_|panic!("media original domain supports controlled retirement")));assert_eq!((heap.requested_bytes,heap.released_bytes),(0,0));caller.cancel().cancel_now();
  for turn in 0..32768{if closing.terminal_is_empty(){break}let loan=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:copy.max(closing.selected_demand(copy).unwrap().copy_bytes),..stock};caller.turn(stock,|cx|{let before=cx.retained_progress();let fuel=cx.fuel_remaining();let(result,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||cx.with_retained_loan(loan,|same|close_original_effect_step(same,closing.selected_demand(copy)?,|effect|closing.step(copy,effect)).map(|step|step.progress())));let effects=result?;assert_eq!((heap.requested_bytes,heap.released_bytes),(effects.retained_capacity_bytes,effects.released_bytes));assert_eq!(cx.retained_progress(),before.checked_add(effects)?);assert_eq!(cx.fuel_remaining(),fuel-u64::try_from(closing.last_turn_work()).unwrap());born+=heap.requested_bytes;released+=heap.released_bytes;assert!(turn<32767);assert!(cx.is_cancelled());assert_eq!(cx.original_recipient_identity(),identity);Ok(())}).unwrap();}
  assert!(closing.terminal_is_empty());let(_,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||drop(closing));assert_eq!((heap.requested_bytes,heap.released_bytes),(0,0));
  for turn in 0..128{if caller.terminal_is_empty(){break}let(result,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||caller.retire_step(stock));let effects=result.unwrap().progress();assert_eq!((heap.requested_bytes,heap.released_bytes),(effects.retained_capacity_bytes,effects.released_bytes));born+=heap.requested_bytes;released+=heap.released_bytes;assert!(turn<127)}assert!(caller.terminal_is_empty());assert_eq!(born,released);let(_,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||drop(caller));assert_eq!((heap.requested_bytes,heap.released_bytes),(0,0));
 }
}

/// 🫴️ Exact dispatch operands and enclosing artifact fields borrow the complete original enum.
#[cfg_attr(test,test)]
pub fn media_original_dispatch_and_artifact_projection_preserves_operands(){
 use semio_plugin_decl_app::MediaArtifactError;use semio_framework_job::OriginalDomainProjection;
 let corpus:serde_json::Value=serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).unwrap();
 for row in corpus["mediaSources"].as_array().unwrap(){
  let source=match row["kind"].as_str().unwrap(){"unknownPort"=>MediaError::UnknownPort(row["port"].as_str().unwrap().into()),"incompatible"=>MediaError::Incompatible{port:row["port"].as_str().unwrap().into(),produced:MediaType{class:semio_framework::MediaClass::Data,form:semio_framework::MediaForm::Value},accepted:MediaType{class:semio_framework::MediaClass::Text,form:semio_framework::MediaForm::Document}},"payload"=>MediaError::Payload(row["port"].as_str().unwrap().into(),row["message"].as_str().unwrap().into()),"notImplemented"=>MediaError::NotImplemented,_=>unreachable!()};
  let source=MediaOperationRefusal{source:MediaOperationSource::Media(source)};let(_,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||{assert!(matches!(source.projection_view(&[0]).unwrap(),V::IntrinsicText(value)if value==row["kind"].as_str().unwrap()));for(index,key)in["kind","port","message","produced","accepted"].into_iter().enumerate(){assert_eq!(source.projection_key(&[],index).unwrap(),key)}for(index,key)in[(1,"port"),(2,"message")]{match row[key].as_str(){Some(expected)=>assert!(matches!(source.projection_view(&[index]).unwrap(),V::IntrinsicText(value)if value==expected)),None=>assert!(matches!(source.projection_view(&[index]).unwrap(),V::IntrinsicNull))}}for(index,key)in[(3,"produced"),(4,"accepted")]{if row[key].is_null(){assert!(matches!(source.projection_view(&[index]).unwrap(),V::IntrinsicNull))}else{assert!(matches!(source.projection_view(&[index]).unwrap(),V::IntrinsicObject(2)));assert!(matches!(source.projection_view(&[index,0]).unwrap(),V::Enum(value)if value==row[key]["class"].as_u64().unwrap()as u32));assert!(matches!(source.projection_view(&[index,1]).unwrap(),V::Enum(value)if value==row[key]["form"].as_u64().unwrap()as u32));assert_eq!(source.projection_key(&[index],0).unwrap(),"class");assert_eq!(source.projection_key(&[index],1).unwrap(),"form")}}});assert_eq!((heap.requested_bytes,heap.released_bytes),(0,0));
 }
 for row in corpus["dispatchSources"].as_array().unwrap(){
  let controller_id=row["controllerId"].as_str().unwrap().to_owned();let source=match row["kind"].as_str().unwrap(){"unknownController"=>semio_framework::ToolDispatchError::UnknownController{controller_id},"factory"=>semio_framework::ToolDispatchError::Factory{controller_id,tool_id:row["toolId"].as_str().unwrap().into(),detail:row["detail"].as_str().unwrap().into()},"rawWireLimit"=>semio_framework::ToolDispatchError::RawWireLimit{controller_id,tool_id:row["toolId"].as_str().unwrap().into(),actual:row["actual"].as_u64().unwrap()as usize,maximum:row["maximum"].as_u64().unwrap()as usize},_=>unreachable!()};
  let source=MediaOperationRefusal{source:MediaOperationSource::Dispatch(source)};let(result,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||{assert!(matches!(source.projection_view(&[0]).unwrap(),V::IntrinsicText(value)if value==row["kind"].as_str().unwrap()));assert!(matches!(source.projection_view(&[1]).unwrap(),V::IntrinsicText(value)if value==row["controllerId"].as_str().unwrap()));if row["kind"]=="rawWireLimit"{assert!(matches!(source.projection_view(&[4]).unwrap(),V::IntrinsicNumber(semio_framework_value::Number::UInt(65537))));assert!(matches!(source.projection_view(&[5]).unwrap(),V::IntrinsicNumber(semio_framework_value::Number::UInt(65536))));}source.projection_key(&[],5).unwrap()});assert_eq!(result,"maximum");assert_eq!((heap.requested_bytes,heap.released_bytes),(0,0));
 }
 for row in corpus["artifactSources"].as_array().unwrap(){let source=match row["kind"].as_str().unwrap(){"payload"=>MediaArtifactError::Payload(row["original"].as_str().unwrap().into()),"noImporter"=>MediaArtifactError::NoImporter(row["original"].as_str().unwrap().into()),"schemaMismatch"=>MediaArtifactError::SchemaMismatch{expected:row["original"]["expected"].as_str().unwrap().into(),found:row["original"]["found"].as_str().unwrap().into()},"export"=>MediaArtifactError::Export(MediaError::Payload(row["original"]["port"].as_str().unwrap().into(),row["original"]["message"].as_str().unwrap().into())),_=>unreachable!()};let(_,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||{assert!(matches!(source.projection_view(&[0]).unwrap(),V::IntrinsicText(value)if value==row["kind"].as_str().unwrap()));assert_eq!(source.projection_key(&[],1).unwrap(),"original");match &source{MediaArtifactError::SchemaMismatch{expected,found}=>{assert!(matches!(source.projection_view(&[1,0]).unwrap(),V::IntrinsicText(value)if value.as_ptr()==expected.as_ptr()));assert!(matches!(source.projection_view(&[1,1]).unwrap(),V::IntrinsicText(value)if value.as_ptr()==found.as_ptr()));},MediaArtifactError::Export(MediaError::Payload(port,message))=>{assert!(matches!(source.projection_view(&[1,1]).unwrap(),V::IntrinsicText(value)if value.as_ptr()==port.as_ptr()));assert!(matches!(source.projection_view(&[1,2]).unwrap(),V::IntrinsicText(value)if value.as_ptr()==message.as_ptr()));},MediaArtifactError::Payload(value)|MediaArtifactError::NoImporter(value)=>assert!(matches!(source.projection_view(&[1]).unwrap(),V::IntrinsicText(projected)if projected.as_ptr()==value.as_ptr())),_=>unreachable!()}});assert_eq!((heap.requested_bytes,heap.released_bytes),(0,0));}
}

/// ♻️ Complete queued output, completion and credit aliases retire under the original cancelled recipient.
#[cfg_attr(test,test)]
pub fn media_original_publication_parts_complete_physical_close(){
 use semio_plugin_document_media::media_export::MediaExportOwnedParts;use semio_plugin_decl_media::{ArtifactOutputChunks,ArtifactMediaExportCredit,ArtifactMediaExportCompletion,ArtifactMediaExportHandle,ArtifactMediaExportResult};use semio_framework_job_testing_caller::OriginalJobFixtureCaller;
 let corpus:serde_json::Value=serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).unwrap();let row=&corpus["closing"];
 for copy in row["copyWidths"].as_array().unwrap(){let copy=copy.as_u64().unwrap()as usize;let stock=RetainedCloneGrant{maximum_items:65536,maximum_copy_bytes:134217728,maximum_capacity_bytes:268435456,maximum_release_bytes:536870912,maximum_depth:4096};
  let(mut caller,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||OriginalJobFixtureCaller::admit(OperationId(71),Generation(3),stock,media_snapshot_now_us,1500,32768));let(mut born,mut released)=(heap.requested_bytes,heap.released_bytes);let identity=caller.turn(stock,|cx|Ok(cx.original_recipient_identity())).unwrap();
  let(parts,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||caller.turn(stock,|cx|{let(mut chunks,mut completion,mut credit)=(None,None,None);ArtifactOutputChunks::original_birth_admit(4096,&mut chunks,cx)?;ArtifactMediaExportCompletion::original_birth_admit(&mut completion,cx)?;ArtifactMediaExportCredit::original_birth_admit(4096,&mut credit,cx)?;let chunks=chunks.unwrap();let completion=completion.unwrap();let credit=credit.unwrap();
  let payload=row["payload"].as_array().unwrap();
  assert_eq!(chunks.physical_progress(), (0,0));
  chunks.declare_total(payload.len());
  assert_eq!(chunks.physical_progress(), (0,payload.len() as u64));
  chunks.push(payload.iter().map(|byte|byte.as_u64().unwrap()as u8).collect()).unwrap();
  assert_eq!(chunks.physical_progress(), (payload.len() as u64,payload.len() as u64));
  chunks.seal().unwrap();let media_type=semio_framework::MediaType{class:semio_framework::MediaClass::Data,form:semio_framework::MediaForm::Value};let mut result=Some(Ok(ArtifactMediaExportResult{media_type,schema:row["schema"].as_str().unwrap().into(),mime_type:row["mimeType"].as_str().unwrap().into(),chunks:chunks.clone()}));let mut published=false;assert!(completion.complete_original(&mut result,&mut published,cx).unwrap());assert!(result.is_none()&&published);credit.credit(5).unwrap();Ok(MediaExportOwnedParts{handle:ArtifactMediaExportHandle{app_instance_id:71,parent_document_id:"Original document 源".into(),operation_id:OperationId(31),base_revision:semio_framework_job::RevisionId(1),generation:Generation(9)},port:"港🌊".into(),commit_window_id:Some("native-export-pane".into()),retained_result:None,output_credit:credit,output_chunks:chunks,completion})}).unwrap());born+=heap.requested_bytes;released+=heap.released_bytes;
  let(mut owner,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||ControlledRetirement::new(parts).unwrap_or_else(|_|panic!("complete media parts support original controlled retirement")));assert_eq!((heap.requested_bytes,heap.released_bytes),(0,0));caller.cancel().cancel_now();
  for turn in 0..32768{if owner.terminal_is_empty(){break}caller.turn(stock,|cx|{let before=cx.retained_progress();let narrow=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:copy,..stock};let demand=owner.selected_demand(copy).unwrap();let loan=if demand.copy_bytes>copy{let fuel=cx.fuel_remaining();let(result,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||cx.with_retained_loan(narrow,|same|close_original_effect_step(same,demand,|effect|owner.step(copy,effect)).map(|step|step.progress())));assert_eq!(result?,Default::default());assert_eq!((heap.requested_bytes,heap.released_bytes),(0,0));assert_eq!(cx.retained_progress(),before);assert_eq!(cx.fuel_remaining(),fuel);RetainedCloneGrant{maximum_copy_bytes:demand.copy_bytes,..narrow}}else{narrow};let(result,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||cx.with_retained_loan(loan,|same|close_original_effect_step(same,demand,|effect|owner.step(copy,effect)).map(|step|step.progress())));let effects=result?;assert_eq!((heap.requested_bytes,heap.released_bytes),(effects.retained_capacity_bytes,effects.released_bytes));assert_eq!(cx.retained_progress(),before.checked_add(effects)?);born+=heap.requested_bytes;released+=heap.released_bytes;assert!(turn<32767,"original queued media close stalled copy={copy} progress={:?} fuel={} demand={demand:?} loan={loan:?}",effects,cx.fuel_remaining());assert_eq!(cx.original_recipient_identity(),identity);Ok(())}).unwrap();}assert!(owner.terminal_is_empty());let(_,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||drop(owner));assert_eq!((heap.requested_bytes,heap.released_bytes),(0,0));
  for turn in 0..128{if caller.terminal_is_empty(){break}let(result,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||caller.retire_step(stock));let effects=result.unwrap().progress();assert_eq!((heap.requested_bytes,heap.released_bytes),(effects.retained_capacity_bytes,effects.released_bytes));born+=heap.requested_bytes;released+=heap.released_bytes;assert!(turn<127)}assert!(caller.terminal_is_empty());assert_eq!(born,released);let(_,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||drop(caller));assert_eq!((heap.requested_bytes,heap.released_bytes),(0,0));
 }
}

/// 🐣️ The production media owners deny cold allocation and conserve every admitted physical byte.
#[cfg_attr(test,test)]
pub fn media_original_output_cold_birth_and_close(){
 use semio_plugin_decl_media::{ArtifactOutputChunks, ArtifactMediaExportCredit, ArtifactMediaExportCompletion, ArtifactMediaExportHandle};use semio_framework_job_testing_caller::OriginalJobFixtureCaller;
 let corpus:serde_json::Value=serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).unwrap();let row=&corpus["birth"];let stock=RetainedCloneGrant{maximum_items:65536,maximum_copy_bytes:134217728,maximum_capacity_bytes:268435456,maximum_release_bytes:536870912,maximum_depth:4096};let phase=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:row["maximumCopyBytes"].as_u64().unwrap()as usize,maximum_capacity_bytes:row["maximumCapacityBytes"].as_u64().unwrap()as usize,maximum_release_bytes:16777216,maximum_depth:4096};let maximum=row["maximumOutputBytes"].as_u64().unwrap()as usize;
 let(mut caller,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||OriginalJobFixtureCaller::admit(OperationId(7146),Generation(17),stock,||Some(1000),1500,32768));let(mut born,mut released)=(heap.requested_bytes,heap.released_bytes);let identity=caller.turn(stock,|cx|Ok(cx.original_recipient_identity())).unwrap();
 let(mut chunks,mut completion,mut credit)=(None,None,None);
 for lane in 0..3{
  for denied in row["cases"].as_array().unwrap().iter().filter(|case|case["expected"]==false){let loan=RetainedCloneGrant{maximum_items:denied["items"].as_u64().unwrap()as usize,maximum_capacity_bytes:denied["capacityBytes"].as_u64().unwrap()as usize,maximum_copy_bytes:denied["copyBytes"].as_u64().unwrap()as usize,maximum_depth:denied["depth"].as_u64().unwrap()as usize,..phase};caller.turn(stock,|cx|{let before=cx.retained_progress();let fuel=cx.fuel_remaining();let(result,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||cx.with_retained_loan(loan,|same|{match lane{0=>{let _=ArtifactOutputChunks::original_birth_admit(maximum,&mut chunks,same)?;Ok(chunks.is_none())},1=>{let _=ArtifactMediaExportCompletion::original_birth_admit(&mut completion,same)?;Ok(completion.is_none())},_=>{let _=ArtifactMediaExportCredit::original_birth_admit(maximum,&mut credit,same)?;Ok(credit.is_none())}}}));assert!(result?);assert_eq!((heap.requested_bytes,heap.released_bytes),(0,0));assert_eq!(cx.retained_progress(),before);assert_eq!(cx.fuel_remaining(),fuel);Ok(())}).unwrap();}
  caller.turn(stock,|cx|{let before=cx.retained_progress();let(result,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||cx.with_retained_loan(phase,|same|->Result<(),semio_framework_job::OriginalTurnFailure>{match lane{0=>{ArtifactOutputChunks::original_birth_admit(maximum,&mut chunks,same)?;},1=>{ArtifactMediaExportCompletion::original_birth_admit(&mut completion,same)?;},_=>{ArtifactMediaExportCredit::original_birth_admit(maximum,&mut credit,same)?;}}Ok(())}));result?;let after=cx.retained_progress();assert_eq!((heap.requested_bytes,heap.released_bytes),(after.retained_capacity_bytes-before.retained_capacity_bytes,after.released_bytes-before.released_bytes));born+=heap.requested_bytes;released+=heap.released_bytes;assert_eq!(cx.original_recipient_identity(),identity);Ok(())}).unwrap();
 }
 let parts=semio_plugin_document_media::media_export::MediaExportOwnedParts{handle:ArtifactMediaExportHandle{app_instance_id:71,parent_document_id:String::new(),operation_id:OperationId(7146),base_revision:semio_framework_job::RevisionId(1),generation:Generation(17)},port:String::new(),commit_window_id:None,retained_result:None,output_credit:credit.unwrap(),output_chunks:chunks.unwrap(),completion:completion.unwrap()};let(mut close,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||ControlledRetirement::new(parts).unwrap_or_else(|_|panic!("original admitted output owners have exact terminal retirement")));assert_eq!((heap.requested_bytes,heap.released_bytes),(0,0));
 for turn in 0..256{if close.terminal_is_empty(){break}caller.turn(stock,|cx|{let before=cx.retained_progress();let(result,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||cx.with_retained_loan(phase,|same|close_original_effect_step(same,close.selected_demand(phase.maximum_copy_bytes)?,|effect|close.step(phase.maximum_copy_bytes,effect)).map(|step|step.progress())));let progress=result?;assert_eq!((heap.requested_bytes,heap.released_bytes),(progress.retained_capacity_bytes,progress.released_bytes));assert_eq!(cx.retained_progress(),before.checked_add(progress)?);born+=heap.requested_bytes;released+=heap.released_bytes;assert_eq!(cx.original_recipient_identity(),identity);assert!(turn<255);Ok(())}).unwrap();}assert!(close.terminal_is_empty());let(_,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||drop(close));assert_eq!((heap.requested_bytes,heap.released_bytes),(0,0));
 for turn in 0..128{if caller.terminal_is_empty(){break}let(result,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||caller.retire_step(phase));let progress=result.unwrap().progress();assert_eq!((heap.requested_bytes,heap.released_bytes),(progress.retained_capacity_bytes,progress.released_bytes));born+=heap.requested_bytes;released+=heap.released_bytes;assert!(turn<127)}assert!(caller.terminal_is_empty());assert_eq!(born,released);let(_,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||drop(caller));assert_eq!((heap.requested_bytes,heap.released_bytes),(0,0));
}


fn media_snapshot_now_us()->Option<u64>{Some(1000)}
/// 📥️ Installed snapshot and supplier retain their actual initiating source through every physical phase.
#[cfg_attr(test,test)]
pub fn media_original_installed_snapshot_source_and_paid_close(){
 use semio_plugin_store_lifecycle::store_lifecycle::ArtifactMediaSnapshotSource;
 use semio_framework_value::{ArtifactOwnedValueRetirementFactory,ErasedSnapshotRetirement};use semio_framework_value::factory::FactorySharedRetirement;use std::sync::Arc;use semio_framework_job_testing_caller::OriginalJobFixtureCaller;use semio_framework_value_allocation_return::original::SharedOriginalStorage;
 let corpus:serde_json::Value=serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).unwrap();let stock=RetainedCloneGrant{maximum_items:65536,maximum_copy_bytes:134217728,maximum_capacity_bytes:268435456,maximum_release_bytes:536870912,maximum_depth:4096};
 let(operation,generation)=(OperationId(corpus["sourceIdentity"][0].as_u64().unwrap()),Generation(corpus["sourceIdentity"][1].as_u64().unwrap()));
 let((mut caller,snapshot,factory),heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||{let snapshot=Arc::new(String::from("original installed snapshot 源"));let factory:Arc<dyn ArtifactOwnedValueRetirementFactory<String>>=Arc::new(semio_framework_value::factory::OwnedValueRetirementFactory::<String>::default());(OriginalJobFixtureCaller::admit(operation,generation,stock,media_snapshot_now_us,1500,32768),snapshot,factory)});
 let(mut born,mut released)=(heap.requested_bytes,heap.released_bytes);let identity=caller.turn(stock,|cx|Ok(cx.original_recipient_identity())).unwrap();
 let(mut producer,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(ArtifactMediaSnapshotSource::<String>::empty);assert_eq!((heap.requested_bytes,heap.released_bytes),(0,0));
 for turn in 0..16{if producer.ready(){break}caller.turn(stock,|cx|{let denied=RetainedCloneGrant{maximum_items:0,..stock};let before=cx.retained_progress();let fuel=cx.fuel_remaining();let(result,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||cx.with_retained_loan(denied,|same|producer.admit_step(&factory,||Arc::clone(&snapshot),same)));assert!(!result?);assert_eq!((heap.requested_bytes,heap.released_bytes),(0,0));assert_eq!(cx.retained_progress(),before);assert_eq!(cx.fuel_remaining(),fuel);
  let before=cx.retained_progress();let(result,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||producer.admit_step(&factory,||Arc::clone(&snapshot),cx));assert!(!result?);let after=cx.retained_progress();assert_eq!((heap.requested_bytes,heap.released_bytes),(after.retained_capacity_bytes-before.retained_capacity_bytes,after.released_bytes-before.released_bytes));born+=heap.requested_bytes;released+=heap.released_bytes;assert_eq!(cx.original_recipient_identity(),identity);assert!(turn<15,"snapshot source admission stalled");Ok(())}).unwrap();
 }
 assert!(producer.ready());
 let(mut foreign,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||OriginalJobFixtureCaller::admit(operation,generation,stock,media_snapshot_now_us,1500,32768));born+=heap.requested_bytes;released+=heap.released_bytes;
 foreign.turn(stock,|foreign_cx|{let before=foreign_cx.retained_progress();let fuel=foreign_cx.fuel_remaining();let(result,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||producer.admit_step(&factory,||panic!("foreign original root cannot capture snapshot"),foreign_cx));assert!(result.is_err());assert_eq!((heap.requested_bytes,heap.released_bytes),(0,0));assert_eq!(foreign_cx.retained_progress(),before);assert_eq!(foreign_cx.fuel_remaining(),fuel);assert!(producer.ready());Ok(())}).unwrap();
 let(mut received,mut lease,mut retention)=(None,None,None);
 caller.turn(stock,|cx|{let before=cx.retained_progress();let(result,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||producer.handoff(&mut received,&mut lease,&mut retention,cx));assert!(result?);assert_eq!((heap.requested_bytes,heap.released_bytes),(0,0));assert!(cx.retained_progress().copied_bytes>before.copied_bytes);assert!(Arc::ptr_eq(received.as_ref().unwrap(),&snapshot));assert!(producer.terminal_is_empty());retention.as_ref().unwrap().validate(cx)?;
 let demand=semio_framework_value::RetirementDemand{copy_bytes:size_of::<Arc<String>>(),depth:1,..Default::default()};let(result,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||close_original_retained_step(cx,demand,|_|{assert!(lease.as_ref().unwrap().can_release(received.as_ref().unwrap()));received.take();semio_framework_value::RetainedWorkOutcome{result:Ok(semio_framework_value::RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()})),work:1}}));result?;assert_eq!((heap.requested_bytes,heap.released_bytes),(0,0));Ok(())}).unwrap();
 let law:serde_json::Value=serde_json::from_str(include_str!("🧫️fixtures/source-borrow.json")).unwrap();
 assert_eq!(law["sameSource"],"accept");assert_eq!(law["foreignSource"],"refuse");assert_eq!(law["loanAfterBorrow"],"retained");
 caller.turn(stock,|cx|{let before=cx.retained_progress();let result=retention.as_ref().unwrap().with_original_source(cx,|loan,same|{loan.validate_context(same)?;Ok(41)});assert_eq!(result?,41);assert_eq!(cx.retained_progress(),before);Ok(())}).unwrap();
 let expected:Vec<u8>=law["intrinsic"]["bytes"].as_array().unwrap().iter().map(|n|n.as_u64().unwrap() as u8).collect();
 let chunks=semio_plugin_decl_media::ArtifactOutputChunks::new(4096);chunks.push(expected.clone()).unwrap();chunks.seal().unwrap();
 let intrinsic=semio_plugin_decl_media::ArtifactIntrinsicMediaExportResult::bytes(MediaType{class:semio_framework::MediaClass::Kit,form:semio_framework::MediaForm::Type},law["intrinsic"]["schema"].as_str().unwrap(),"application/zip",chunks).unwrap();
 caller.turn(stock,|cx|retention.as_ref().unwrap().with_original_source(cx,|loan,same|{let mut cursor=None;assert!(semio_plugin_decl_media::OriginalMediaCursor::admit_intrinsic(&intrinsic,loan,&mut cursor,same)?);let mut cursor=cursor.unwrap();let mut seen=false;assert!(!cursor.advance(same,|offset,bytes,_|{assert_eq!(offset,0);assert_eq!(bytes,expected.as_slice());seen=true;Ok(true)})?);assert!(seen);assert!(cursor.advance(same,|_,_,_|panic!("EOF must not emit a page"))?);Ok(())})).unwrap();
 let checkpoint_pages=semio_plugin_decl_media::ArtifactOutputChunks::new(4096);
 for page in law["intrinsic"]["pages"].as_array().unwrap(){checkpoint_pages.push(page.as_array().unwrap().iter().map(|n|n.as_u64().unwrap() as u8).collect()).unwrap();}
 checkpoint_pages.seal().unwrap();
 let mut checkpoint=None;
 caller.turn(stock,|cx|retention.as_ref().unwrap().with_original_source(cx,|loan,same|semio_plugin_decl_media::OriginalMediaPageCheckpoint::admit(&checkpoint_pages,loan,&mut checkpoint,same))).unwrap();
 let mut checkpoint=checkpoint.expect("captured page checkpoint");
 let denied=RetainedCloneGrant{maximum_copy_bytes:0,..stock};
 assert!(!caller.turn(denied,|cx|retention.as_ref().unwrap().with_original_source(cx,|loan,same|checkpoint.advance(loan,same,|_,_,_|panic!("unpaid checkpoint")))).unwrap());
 let mut offset=0usize;
 for page in law["intrinsic"]["pages"].as_array().unwrap(){
  let bytes:Vec<u8>=page.as_array().unwrap().iter().map(|n|n.as_u64().unwrap() as u8).collect();
  assert!(!caller.turn(stock,|cx|retention.as_ref().unwrap().with_original_source(cx,|loan,same|checkpoint.advance(loan,same,|at,actual,_|{assert_eq!(at,offset);assert_eq!(actual,bytes.as_slice());offset+=actual.len();Ok(true)}))).unwrap());
 }
 assert_eq!(offset,expected.len());
 assert!(caller.turn(stock,|cx|retention.as_ref().unwrap().with_original_source(cx,|loan,same|checkpoint.advance(loan,same,|_,_,_|panic!("checkpoint EOF")))).unwrap());
 foreign.turn(stock,|cx|{let mut called=false;let result=retention.as_ref().unwrap().with_original_source(cx,|_,_|{called=true;Ok(())});assert!(result.is_err());assert!(!called);Ok(())}).unwrap();
 assert_eq!(law["checkpoint"]["denied"],"retry");assert_eq!(law["checkpoint"]["foreign"],"refuse");assert_eq!(law["checkpoint"]["eof"],"exact");assert_eq!(law["checkpoint"]["close"],"sameSource");
 checkpoint.begin_close();
 for _ in 0..1024{if checkpoint.terminal_is_empty(){break}caller.retirement_turn(stock,|cx|retention.as_ref().unwrap().with_original_source_retirement(cx,|loan,same|checkpoint.close_step(loan,same).map(|_|()))).unwrap();}
 assert!(checkpoint.terminal_is_empty());drop(checkpoint);
 for turn in 0..128{if foreign.terminal_is_empty(){break}let(result,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||foreign.retire_step(stock));let progress=result.unwrap().progress();assert_eq!((heap.requested_bytes,heap.released_bytes),(progress.retained_capacity_bytes,progress.released_bytes));born+=heap.requested_bytes;released+=heap.released_bytes;assert!(turn<127)}assert!(foreign.terminal_is_empty());let(_,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||drop(foreign));assert_eq!((heap.requested_bytes,heap.released_bytes),(0,0));
 for turn in 0..16{if lease.as_ref().unwrap().terminal_is_empty(){break}caller.turn(stock,|cx|{let owner=lease.as_mut().unwrap();let demand=owner.retirement_demands();let(result,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||close_original_retained_step(cx,demand,|grant|semio_framework_value::RetainedWorkOutcome{result:owner.close_step(grant),work:1}));let progress=result?.progress();assert_eq!((heap.requested_bytes,heap.released_bytes),(progress.retained_capacity_bytes,progress.released_bytes));assert!(turn<15);Ok(())}).unwrap();}assert!(lease.as_ref().unwrap().terminal_is_empty());lease.take();
 for turn in 0..128{if retention.as_ref().unwrap().terminal_is_empty(){break}caller.turn(stock,|cx|{let owner=retention.as_mut().unwrap();let demand=owner.retirement_demands(stock.maximum_copy_bytes)?;let before=cx.retained_progress();let(result,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||semio_plugin_ownership::bounded_ownership::original_lifecycle_step(cx,stock,demand,|same,grant|owner.close_step(same,grant).map(|step|(step,false)).map_err(Into::into)));let progress=result?.progress();assert_eq!((heap.requested_bytes,heap.released_bytes),(progress.unwrap().retained_capacity_bytes,progress.unwrap().released_bytes));assert_eq!(cx.retained_progress(),before.checked_add(progress.unwrap())?);born+=heap.requested_bytes;released+=heap.released_bytes;assert!(turn<127,"published snapshot source close stalled");Ok(())}).unwrap();}
 assert!(retention.as_ref().unwrap().terminal_is_empty());retention.take();let(_,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||drop(producer));assert_eq!((heap.requested_bytes,heap.released_bytes),(0,0));
 let(mut supplied,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||FactorySharedRetirement::new(SharedOriginalStorage::from_cold(String::clone(&snapshot)),Arc::clone(&factory)));born+=heap.requested_bytes;released+=heap.released_bytes;let(_,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||drop(snapshot));born+=heap.requested_bytes;released+=heap.released_bytes;
 for turn in 0..128{if supplied.terminal_is_empty(){break}caller.turn(stock,|cx|{let demand=supplied.next_demand(stock.maximum_copy_bytes)?;let(result,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||close_original_effect_step(cx,demand,|effect|semio_framework_value::close_owner(&mut supplied,stock.maximum_copy_bytes,effect)));let progress=result?.progress();assert_eq!((heap.requested_bytes,heap.released_bytes),(progress.retained_capacity_bytes,progress.released_bytes));born+=heap.requested_bytes;released+=heap.released_bytes;assert!(turn<127);Ok(())}).unwrap();}assert!(supplied.terminal_is_empty());let(_,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||drop(supplied));born+=heap.requested_bytes;released+=heap.released_bytes;
 for turn in 0..128{if caller.terminal_is_empty(){break}let(result,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||caller.retire_step(stock));let progress=result.unwrap().progress();assert_eq!((heap.requested_bytes,heap.released_bytes),(progress.retained_capacity_bytes,progress.released_bytes));born+=heap.requested_bytes;released+=heap.released_bytes;assert!(turn<127)}assert!(caller.terminal_is_empty());assert_eq!(born,released);let(_,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||drop(caller));assert_eq!((heap.requested_bytes,heap.released_bytes),(0,0));
}

/// 📬️ The owned completion receiver retains exact donor fields through every denied turn.
#[cfg_attr(test,test)]
pub fn media_original_completion_result_receiving_and_physical_close(){crate::media_publication_tests_host::original_tests::original_completion_result_receiving_and_physical_close()}

pub fn media_original_handle_receiving_and_physical_close(){crate::media_publication_tests_host::original_tests::original_handle_receiving_and_physical_close()}

pub fn media_original_download_receiving_chunk_and_physical_close(){crate::media_publication_tests_host::original_tests::original_download_receiving_chunk_and_physical_close()}

/// 🧪️ Distinguishes equal wire revision prefixes from exact document and window authority.
#[cfg_attr(test, test)]
pub fn media_export_commit_requires_exact_document_and_window_authority() {
    use semio_plugin_decl_app::media_contract::WindowConfigAuthorityIdentity;
    use semio_plugin_document_media::media_export::{MediaExportCommitWitness, MediaExportWindowStamp};

    fn revision(value: &serde_json::Value) -> [u8; 32] {
        let hex = value.as_str().unwrap();
        assert_eq!(hex.len(), 64);
        std::array::from_fn(|index| u8::from_str_radix(&hex[2 * index..2 * index + 2], 16).unwrap())
    }

    let authorities = [WindowConfigAuthorityIdentity::issue().unwrap(), WindowConfigAuthorityIdentity::issue().unwrap()];
    let stamp = |value: &serde_json::Value| {
        if value.is_null() { return None; }
        let kind = match value["kind"].as_str().unwrap() { "ifc" => "ifc", "other" => "other", _ => unreachable!() };
        let authority = match value["authority"].as_str().unwrap() {
            "authority-a" => authorities[0], "authority-b" => authorities[1], _ => unreachable!(),
        };
        Some(MediaExportWindowStamp { kind, generation: value["generation"].as_u64().unwrap(), revision: revision(&value["revision"]), authority })
    };
    let corpus: serde_json::Value = serde_json::from_str(include_str!("🧫️fixtures/export-fence-cases.json")).unwrap();
    for row in corpus.as_array().unwrap() {
        let captured = &row["captured"];
        let current = &row["current"];
        let witness = MediaExportCommitWitness {
            revision: revision(&captured["revision"]), generation: captured["generation"].as_u64().unwrap(), window: stamp(&captured["window"]),
        };
        let current_window = current["window"]["id"].as_str().zip(stamp(&current["window"]));
        assert_eq!(
            witness.matches(revision(&current["revision"]), current["generation"].as_u64().unwrap(), captured["window"]["id"].as_str(), current_window),
            row["expected"].as_bool().unwrap(), "{}", row["id"],
        );
    }
}

/** 🚦️ Holds a cancelled download until its original poll can close or acknowledge it. */
#[cfg_attr(test,test)]
pub fn media_download_completion_retains_original_poll_after_cancellation() {
    use semio_plugin_document_media::media_export::MediaDownloadCompletion as Phase;
    let corpus: serde_json::Value = serde_json::from_str(include_str!("🧫️fixtures/download-cancellation.json")).unwrap();
    let phase = |value: &serde_json::Value| match value.as_str().unwrap() {
        "idle" => Phase::Idle,
        "pending" => Phase::Pending,
        "cancelled" => Phase::Cancelled,
        _ => panic!("unknown download phase"),
    };
    for row in corpus["cases"].as_array().unwrap() {
        let mut current = phase(&row["before"]);
        let exact = row["exact"].as_bool().unwrap();
        let was_waiting = current.awaits_original_poll();
        assert_eq!(current.cancel_pending(exact), was_waiting && exact, "{}", row["id"]);
        assert!(current == phase(&row["after"]), "{}", row["id"]);
        assert_eq!(current.awaits_original_poll(), was_waiting, "{}", row["id"]);
        assert_eq!(current.refuses_publication(row["posted"].as_bool().unwrap(), row["recipient"].as_bool().unwrap()), row["refuses"].as_bool().unwrap(), "{}", row["id"]);
    }
}
