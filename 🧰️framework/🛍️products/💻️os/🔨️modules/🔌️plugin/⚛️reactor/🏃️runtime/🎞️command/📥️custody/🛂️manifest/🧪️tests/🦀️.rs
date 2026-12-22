//! 🧪️ Actual immutable Pack source and semantic fields stay bound to the genuine fixture Root.
use semio_plugin_decl_app::ArtifactApp;
use semio_framework_value::{DslValue, FromValue, ToValue};
use semio_framework::FaultFrom;
use semio_framework::manifest::CommandOwnerAddress as ManifestCommandOwnerAddress;
use crate::ops_ingress::original_manifest_receiving::OriginalManifestCommandReceiving;
use semio_plugin_reactor_app::PluginApp;
use semio_plugin_plugin_program::PluginProgram;
use semio_framework_value::retained_clone::RetainedCloneGrant;
use serde_json::Value;
#[doc(hidden)]

#[cfg_attr(test,test)]
pub fn original_manifest_fields_keep_paid_source_and_denied_transfer(){
 let corpus:serde_json::Value=serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).unwrap();let expected=DslValue::from(&corpus["invocation"]);let mut source=store::pack_rt::encode_wire_value(&expected);let original=source.as_ptr();
 let mut caller=semio_plugin_testing_caller::OriginalFixtureCaller::admit().unwrap();let mut cx=caller.context();let loan=semio_framework_value::RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:4096,maximum_capacity_bytes:1<<20,maximum_release_bytes:1<<20,maximum_depth:64};let mut limits=store::os_pack::PackLimits::default();limits.max_depth=16;limits.max_total_alloc=1<<20;
 let mut offered=None;let before=cx.retained_progress();let fuel=cx.fuel_remaining();let(result,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||cx.with_retained_loan(semio_framework_value::RetainedCloneGrant{maximum_copy_bytes:23,..loan},|same|{offered=OriginalManifestCommandReceiving::admit(&mut source,false,limits.clone(),same)?;Ok(offered.is_some())}));assert!(!result.unwrap());assert!(offered.is_none());assert_eq!(source.as_ptr(),original);assert_eq!(cx.retained_progress(),before);assert_eq!(cx.fuel_remaining(),fuel);assert_eq!((heap.requested_bytes,heap.released_bytes),(0,0));
 let(ready,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||cx.with_retained_loan(loan,|same|{offered=OriginalManifestCommandReceiving::admit(&mut source,false,limits,same)?;Ok(offered.is_some())}).unwrap());assert!(ready);let mut owner=offered.take().unwrap();assert_eq!((heap.requested_bytes,heap.released_bytes),(0,0));assert!(source.is_empty());assert_eq!(owner.parser.as_ref().unwrap().input().unwrap().as_ptr(),original);
 let mut transferred=false;
 for _ in 0..semio_plugin_testing_caller::OriginalFixtureCaller::maximum_turns(){
  if owner.phase==2&&!transferred{let before=cx.retained_progress();let fuel=cx.fuel_remaining();let(result,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||cx.with_retained_loan(semio_framework_value::RetainedCloneGrant{maximum_copy_bytes:23,..loan},|same|owner.advance_step(same)));assert!(!result.unwrap());assert_eq!(owner.phase,2);assert!(owner.fields[0].is_none());assert_eq!((heap.requested_bytes,heap.released_bytes),(0,0));assert_eq!(cx.retained_progress(),before);assert_eq!(cx.fuel_remaining(),fuel);transferred=true;}
  let before=cx.retained_progress();let(result,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||cx.with_retained_loan(loan,|same|owner.advance_step(same)));let ready=result.unwrap();let after=cx.retained_progress();assert_eq!((heap.requested_bytes,heap.released_bytes),(after.retained_capacity_bytes-before.retained_capacity_bytes,after.released_bytes-before.released_bytes));if ready{break}
 }
 assert!(transferred);let(address,args)=(owner.address.as_ref().unwrap(),&mut owner.args);assert_eq!(address.command_id,"setValue");assert!(matches!(&address.owner,ManifestCommandOwnerAddress::Mode{plugin_id,app_id,mode_id}if plugin_id=="fixture"&&app_id=="editor"&&mode_id=="author"));assert_eq!(serde_json::Value::from(args.as_ref().unwrap()),corpus["invocation"]["arguments"]);
 for _ in 0..semio_plugin_testing_caller::OriginalFixtureCaller::maximum_turns(){if owner.terminal_is_empty(){break}let before=cx.retained_progress();let(result,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||cx.with_retained_loan(loan,|same|owner.close_step(same)));result.unwrap();let after=cx.retained_progress();assert_eq!((heap.requested_bytes,heap.released_bytes),(after.retained_capacity_bytes-before.retained_capacity_bytes,after.released_bytes-before.released_bytes));}
 assert!(owner.terminal_is_empty());drop(owner);let fuel=cx.fuel_remaining();drop(cx);caller.retire(fuel).unwrap();
 #[cfg(not(test))]
 original_manifest_close_batches_paid_steps();
}

#[cfg_attr(test,test)]
pub fn original_manifest_close_batches_paid_steps(){
 use super::{OriginalDecodedPluginCommand,retirement_slice};

 let corpus:Value=serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).unwrap();
 let policy=&corpus["retirement"];
 let wide=RetainedCloneGrant{maximum_items:policy["wideItems"].as_u64().unwrap() as usize,maximum_copy_bytes:32768,maximum_capacity_bytes:1<<20,maximum_release_bytes:1<<20,maximum_depth:64};
 let narrow=RetainedCloneGrant{maximum_items:policy["narrowItems"].as_u64().unwrap() as usize,..wide};
 let minimum=policy["minimumPaidItemsPerBatch"].as_u64().unwrap() as usize;
 let turns=policy["maximumTurns"].as_u64().unwrap();
 let mut decoded=OriginalDecodedPluginCommand::new(protocol::AppCommand::Command{seq:1,command:store::pack_rt::encode_wire_value(&DslValue::from(&corpus["invocation"])),view_state:vec![1,2,3]});
 let mut caller=semio_plugin_testing_caller::OriginalFixtureCaller::admit().unwrap();
 let mut cx=caller.context();
 let (source,_,receiving)=decoded.command_parts().unwrap();
 cx.with_retained_loan(wide,|cx|{
  let mut limits=store::os_pack::PackLimits::default();limits.max_file_len=source.len() as u64;limits.max_total_alloc=1<<20;limits.max_depth=64;
  *receiving=OriginalManifestCommandReceiving::admit(source,false,limits,cx)?;
  Ok(())
 }).unwrap();
 let owner=receiving.as_mut().unwrap();
 let mut ready=false;
 for _ in 0..semio_plugin_testing_caller::OriginalFixtureCaller::maximum_turns(){
  if cx.with_retained_loan(wide,|cx|owner.advance_step(cx)).unwrap(){ready=true;break}
 }
 assert!(ready,"manifest fixture did not finish parsing at phase {} with receipt {:?}",owner.phase,cx.retained_progress());
 let receipt=cx.retained_progress();let work=cx.original_work_units_spent();
 assert!(!cx.with_retained_loan(narrow,|cx|retirement_slice(cx,|cx|owner.close_step(cx))).unwrap());
 assert_eq!((cx.retained_progress(),cx.original_work_units_spent()),(receipt,work));
 assert!(decoded.wire.original_command().is_some());

 let mut receiving_batched=false;
 for _ in 0..turns{
  let before=cx.retained_progress();let work=cx.original_work_units_spent();
  let owner=decoded.receiving.as_mut().unwrap();
  let done=cx.with_retained_loan(wide,|cx|retirement_slice(cx,|cx|owner.close_step(cx))).unwrap();
  let paid=cx.retained_progress().copied_items-before.copied_items;
  assert!(paid<=wide.maximum_items);
  assert!(cx.retained_progress().copied_bytes-before.copied_bytes<=wide.maximum_copy_bytes);
  if paid>=minimum{assert!(cx.original_work_units_spent()>work);receiving_batched=true;}
  if done{break}
 }
 assert!(receiving_batched&&decoded.receiving.as_ref().unwrap().terminal_is_empty());
 assert!(decoded.wire.original_command().is_some());

 let mut wire_batched=false;
 for _ in 0..turns{
  let before=cx.retained_progress();let work=cx.original_work_units_spent();
  let done=cx.with_retained_loan(wide,|cx|retirement_slice(cx,|cx|decoded.wire.close_original_step(cx))).unwrap();
  let paid=cx.retained_progress().copied_items-before.copied_items;
  assert!(paid<=wide.maximum_items);
  assert!(cx.retained_progress().copied_bytes-before.copied_bytes<=wide.maximum_copy_bytes);
  if paid>=minimum{assert!(cx.original_work_units_spent()>work);wire_batched=true;}
  if done{break}
 }
 assert!(wire_batched&&decoded.wire.terminal_is_empty());
 decoded.receiving.take();
 assert!(decoded.terminal_is_empty());
 drop(decoded);let fuel=cx.fuel_remaining();drop(cx);caller.retire(fuel).unwrap();
 #[cfg(not(test))]
 original_manifest_refusal_settles_as_a_typed_outcome_and_retires_the_source();
}

/// 🚪️ A refused input settles as the typed `Err(Fault)` outcome beside invocation results: the source retires through paid steps and returns the refusal intact, so the turn and every later input stay healthy.
#[cfg_attr(test,test)]
pub fn original_manifest_refusal_settles_as_a_typed_outcome_and_retires_the_source(){
 use super::ManifestOutcome;
 use semio_framework::{Fault,FaultCode,FaultOrigin};
 let corpus:Value=serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).unwrap();let law=&corpus["refusal"];
 let mut source=store::pack_rt::encode_wire_value(&DslValue::from(&corpus["invocation"]));
 let mut caller=semio_plugin_testing_caller::OriginalFixtureCaller::admit().unwrap();let mut cx=caller.context();
 let loan=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:4096,maximum_capacity_bytes:1<<20,maximum_release_bytes:1<<20,maximum_depth:64};
 let mut limits=store::os_pack::PackLimits::default();limits.max_depth=16;limits.max_total_alloc=1<<20;
 let mut offered=None;
 cx.with_retained_loan(loan,|same|{offered=OriginalManifestCommandReceiving::admit(&mut source,false,limits,same)?;Ok(offered.is_some())}).unwrap();
 let mut owner=offered.take().unwrap();
 let turns=semio_plugin_testing_caller::OriginalFixtureCaller::maximum_turns();
 let mut ready=false;
 for _ in 0..turns{if cx.with_retained_loan(loan,|same|owner.advance_step(same)).unwrap(){ready=true;break}}
 assert!(ready&&!owner.finished());
 assert!(owner.begin_dispatch()&&!owner.begin_dispatch());
 owner.finish_refusal(Fault::new(FaultOrigin::Framework,FaultCode::new(law["code"].as_str().unwrap()),law["message"].as_str().unwrap()).with_retryable(law["retryable"].as_bool().unwrap()));
 assert!(owner.finished()&&!owner.terminal_is_empty());
 let mut outcome:Option<ManifestOutcome>=None;
 for _ in 0..turns{
  cx.with_retained_loan(loan,|same|owner.close_step(same)).unwrap();
  let taken=cx.with_retained_loan(loan,|same|{outcome=owner.take_result(same)?;Ok(outcome.is_some())}).unwrap();
  if taken{break}
 }
 let Some(Err(fault))=outcome else{panic!("a refused input settles as its typed refusal, never as a result or a turn failure")};
 assert_eq!(fault.code.0,law["code"].as_str().unwrap());assert_eq!(fault.message,law["message"].as_str().unwrap());assert_eq!(fault.retryable,law["retryable"].as_bool().unwrap());
 assert!(owner.terminal_is_empty());
 drop(owner);let fuel=cx.fuel_remaining();drop(cx);caller.retire(fuel).unwrap();
}

/// 🔏️ The native mounted manifest admits the same revision fields as the browser actor and neutral schema.
#[test]
fn original_manifest_action_revision_matches_the_browser_contract() {
    use super::{expected_action_document_revision, verify_manifest_invocation_fields};

    let rows: Value = serde_json::from_str(include_str!("../../../../../../../🏪️store/👷️worker/🧩️actor-wire-helpers/🧪️tests/🔣️revision.json")).unwrap();
    for row in rows.as_array().unwrap() {
        let action = row["kind"] == "action";
        let fields = row["fields"].as_object().unwrap();
        let address = if action { serde_json::json!({"actionId":"select"}) } else { serde_json::json!({"commandId":"read"}) };
        let mut invocation = serde_json::json!({"address":address,"arguments":{}});
        invocation.as_object_mut().unwrap().extend(fields.clone());
        let bytes = store::pack_rt::encode_wire_value(&DslValue::from(&invocation));
        let value = store::pack_rt::decode_wire_value(&bytes).unwrap();
        let admitted = verify_manifest_invocation_fields(&value, action).and_then(|()| {
            if action { expected_action_document_revision(Some(&value)) } else { Ok(None) }
        });
        assert_eq!(admitted.is_ok(), row["admitted"].as_bool().unwrap(), "{row}");
        if let Ok(Some(expected)) = admitted {
            let meta = semio_plugin_decl_emission::ActionMeta {
                expected_document_revision: Some(expected),
                actor: "fixture".into(),
                instance_id: 3,
                view_state: None,
            };
            assert!(meta.admit_document_revision(&expected, Some(3)).is_ok());
            let mut changed = expected;
            changed[0] ^= 1;
            assert_eq!(meta.admit_document_revision(&changed, Some(3)).unwrap_err().message, "staging.document-revision");
            assert_eq!(meta.admit_document_revision(&expected, Some(4)).unwrap_err().message, "staging.instance");
        }
    }
}

/// 🧹️ A cancelled archive producer must close before its original media allocation retires.
#[cfg_attr(test,test)]
pub fn original_archive_producer_closes_before_media_source(){
 use super::OriginalDecodedPluginCommand;
 use semio_plugin_reactor_app::OriginalMediaArchiveProducer;
 struct Producer{pending:bool}
 impl OriginalMediaArchiveProducer for Producer{
  fn advance(&mut self,_:semio_plugin_decl_app::OriginalMediaArchiveTarget<'_>,_:&semio_framework::Media,_:&mut Option<protocol::DocumentArchivePack>,_:&mut semio_framework_job::StepContext<'_>)->Result<bool,semio_framework_job::OriginalTurnFailure>{Ok(false)}
  fn close_demands(&self,_:usize)->Result<semio_framework_value::RetirementDemand,semio_framework_value::ValueError>{Ok(Default::default())}
  fn close_step(&mut self,_:&mut semio_framework_job::StepContext<'_>)->Result<bool,semio_framework_job::OriginalTurnFailure>{if self.pending{self.pending=false;Ok(false)}else{Ok(true)}}
  fn release_demand(&self)->semio_framework_value::RetirementDemand{semio_framework_value::RetirementDemand{release_bytes:std::mem::size_of::<Self>(),depth:1,..Default::default()}}
 }
 let mut owner=OriginalDecodedPluginCommand::new(protocol::AppCommand::MediaIn{seq:1,port:String::new(),descriptor:Vec::new(),data:Vec::new()});
 let bytes=vec![1,2,3];let ptr=bytes.as_ptr();
 *owner.media_source=Some(semio_framework::Media{media_type:semio_framework::MediaType{class:semio_framework::MediaClass::Data,form:semio_framework::MediaForm::Value},payload:semio_framework::MediaPayload::Intrinsic{schema:String::new(),value:DslValue::Bytes(bytes)}});
 owner.media_import.archive_producer=Some(Box::new(Producer{pending:true}));
 let mut caller=semio_plugin_testing_caller::OriginalFixtureCaller::admit().unwrap();let mut cx=caller.context();
 let loan=RetainedCloneGrant{maximum_items:16,maximum_copy_bytes:32768,maximum_capacity_bytes:1<<20,maximum_release_bytes:1<<20,maximum_depth:64};
 assert!(cx.with_retained_loan(loan,|cx|owner.close_original_media_source(cx)).is_err());
 assert!(!cx.with_retained_loan(loan,|cx|cx.with_original_retirement(|cx|owner.close_original_step(cx))).unwrap());
 assert!(owner.media_import.archive_producer.is_some());
 assert!(matches!(&owner.media_source.as_ref().unwrap().payload,semio_framework::MediaPayload::Intrinsic{value:DslValue::Bytes(bytes),..} if bytes.as_ptr()==ptr));
 for _ in 0..semio_plugin_testing_caller::OriginalFixtureCaller::maximum_turns(){if owner.terminal_is_empty(){break}cx.with_retained_loan(loan,|cx|cx.with_original_retirement(|cx|owner.close_original_step(cx))).unwrap();}
 assert!(owner.terminal_is_empty());drop(owner);let fuel=cx.fuel_remaining();drop(cx);caller.retire(fuel).unwrap();
}

/// 🧷️ A refused response retains its exact archive recovery owner until paid cancellation.
#[cfg_attr(test,test)]
pub fn abandoned_archive_response_keeps_its_recovery_lease(){
 use super::OriginalDecodedPluginCommand;
 use semio_plugin_reactor_app::OriginalArchiveAbandon;
 use std::sync::{Arc,atomic::{AtomicUsize,Ordering}};
 struct Lease{calls:Arc<AtomicUsize>,admitted:bool}
 impl OriginalArchiveAbandon for Lease{
  fn set_admitted(&mut self,admitted:bool){self.admitted=admitted}
  fn is_admitted(&self)->bool{self.admitted}
  fn close_step(&mut self,_:&mut semio_framework_job::StepContext<'_>)->Result<bool,semio_framework_job::OriginalTurnFailure>{if self.admitted{Ok(self.calls.fetch_add(1,Ordering::SeqCst)>0)}else{Ok(true)}}
  fn release_demand(&self)->semio_framework_value::RetirementDemand{semio_framework_value::RetirementDemand{release_bytes:std::mem::size_of::<Self>(),depth:1,..Default::default()}}
 }
 let calls=Arc::new(AtomicUsize::new(0));let mut owner=OriginalDecodedPluginCommand::new(protocol::AppCommand::MediaIn{seq:47,port:String::new(),descriptor:Vec::new(),data:Vec::new()});
 owner.media_import.archive_abandon=Some(Box::new(Lease{calls:calls.clone(),admitted:true}));
 let mut caller=semio_plugin_testing_caller::OriginalFixtureCaller::admit().unwrap();let mut cx=caller.context();let loan=RetainedCloneGrant{maximum_items:16,maximum_copy_bytes:32768,maximum_capacity_bytes:1<<20,maximum_release_bytes:1<<20,maximum_depth:64};
 for _ in 0..semio_plugin_testing_caller::OriginalFixtureCaller::maximum_turns(){if cx.with_retained_loan(loan,|cx|cx.with_original_retirement(|cx|owner.close_original_success_step(cx))).unwrap(){break}}
 assert!(owner.media_import.archive_abandon.is_some());assert_eq!(calls.load(Ordering::SeqCst),0);
 assert!(!cx.with_retained_loan(loan,|cx|cx.with_original_retirement(|cx|owner.close_original_step(cx))).unwrap());assert_eq!(calls.load(Ordering::SeqCst),1);assert!(owner.media_import.archive_abandon.is_some());
 for _ in 0..semio_plugin_testing_caller::OriginalFixtureCaller::maximum_turns(){if owner.terminal_is_empty(){break}cx.with_retained_loan(loan,|cx|cx.with_original_retirement(|cx|owner.close_original_step(cx))).unwrap();}
 assert!(owner.terminal_is_empty());assert_eq!(calls.load(Ordering::SeqCst),2);drop(owner);let fuel=cx.fuel_remaining();drop(cx);caller.retire(fuel).unwrap();
}

/// 🧷️ Archive preflight preserves the grant boundary and an existing recovery owner.
#[cfg_attr(test,test)]
pub fn archive_admission_preflight_observes_grants_and_typed_faults(){
 use super::OriginalDecodedPluginCommand;
 use semio_plugin_reactor_app::OriginalArchiveAbandon;
 use std::cell::Cell;
 struct Lease;
 impl OriginalArchiveAbandon for Lease{
  fn set_admitted(&mut self,_:bool){}
  fn is_admitted(&self)->bool{false}
  fn close_step(&mut self,_:&mut semio_framework_job::StepContext<'_>)->Result<bool,semio_framework_job::OriginalTurnFailure>{Ok(true)}
  fn release_demand(&self)->semio_framework_value::RetirementDemand{semio_framework_value::RetirementDemand{release_bytes:std::mem::size_of::<Self>(),depth:1,..Default::default()}}
 }
 type Factory=fn()->Box<dyn OriginalArchiveAbandon>;
 let fixture:Value=serde_json::from_str(include_str!("archive-admission.json")).unwrap();
 let mut caller=semio_plugin_testing_caller::OriginalFixtureCaller::admit().unwrap();let mut cx=caller.context();
 let wide=RetainedCloneGrant{maximum_items:16,maximum_copy_bytes:32768,maximum_capacity_bytes:1<<20,maximum_release_bytes:1<<20,maximum_depth:64};
 for row in fixture["cases"].as_array().unwrap(){
  let state=row["state"].as_str().unwrap();let calls=Cell::new(0);let mut owner=OriginalDecodedPluginCommand::new(protocol::AppCommand::MediaIn{seq:1,port:String::new(),descriptor:Vec::new(),data:Vec::new()});
  if state=="existing"{owner.media_import.archive_abandon=Some(Box::new(Lease));}
  let grant=if state=="denied"{RetainedCloneGrant{maximum_capacity_bytes:0,..wide}}else{wide};
  let result=cx.with_retained_loan(grant,|cx|owner.admit_archive_abandon(std::mem::size_of::<Lease>(),||{calls.set(calls.get()+1);Err::<Factory,_>(semio_plugin_reactor_app::app_runtime_helpers::plugin_internal_fault("fixture authority fault").into())},cx));
  let observed=match result{Ok(true)=>"ready",Ok(false)=>"pending",Err(error)=>{assert!(error.primary_fault().is_some());"fault"}};
  assert_eq!(observed,row["result"].as_str().unwrap());assert_eq!(calls.get(),row["prepareCalls"].as_u64().unwrap());
  for _ in 0..semio_plugin_testing_caller::OriginalFixtureCaller::maximum_turns(){if owner.terminal_is_empty(){break}cx.with_retained_loan(wide,|cx|cx.with_original_retirement(|cx|owner.close_original_step(cx))).unwrap();}
  assert!(owner.terminal_is_empty());drop(owner);
 }
 let fuel=cx.fuel_remaining();drop(cx);caller.retire(fuel).unwrap();
}
