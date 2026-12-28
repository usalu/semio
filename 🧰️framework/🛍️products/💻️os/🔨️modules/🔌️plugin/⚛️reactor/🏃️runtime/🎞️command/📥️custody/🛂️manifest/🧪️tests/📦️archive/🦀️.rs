//! 🧪️ Archive producers, abandoned archive responses and archive admission keep their owners until paid closure.
#![allow(unused_imports)]
use semio_plugin_decl_app::ArtifactApp;
use semio_framework_value::{DslValue, FromValue, ToValue};
use semio_framework::FaultFrom;
use semio_framework::manifest::CommandOwnerAddress as ManifestCommandOwnerAddress;
use crate::ops_ingress::original_manifest_receiving::OriginalManifestCommandReceiving;
use semio_plugin_reactor_app::PluginApp;
use semio_plugin_plugin_program::PluginProgram;
use semio_framework_value::retained_clone::RetainedCloneGrant;
use serde_json::Value;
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
 let fixture:Value=serde_json::from_str(include_str!("../archive-admission.json")).unwrap();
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
