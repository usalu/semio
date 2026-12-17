mod exact_active {
 use semio_framework_value::ValueError;
 struct Active { operation:u64, ready:bool, empty:bool, cold_fault_taken:bool, mounted_activation:Option<crate::requests::ActivationLease>, cold_admission_seal:Option<crate::funded_seal::InstalledSeal>, fault:Vec<u8> }
 impl Active {
  fn terminal(&self)->bool { self.ready }
  fn inputs_are_empty(&self)->bool { self.empty }
  REPLACE_ACTIVE_REGISTRY_METHOD
  REPLACE_ACTIVE_RELEASE_METHOD
 }
 #[test]
 fn cold_registry_exact_active_fault_transfer() {
  use super::*;
  use semio_framework::kernel::{ColdDocumentPairHeader,ColdDocumentPairFrontier};
  use crate::requests::{ActivationLease,ActivationOwner};
  struct Resident;impl ActivationOwner for Resident {fn activation_is_live(&self)->bool{true}}
  let resident=std::sync::Arc::new(Resident);let activation=ActivationLease::from_owner(&resident);
  let other=std::sync::Arc::new(Resident);let wrong=ActivationLease::from_owner(&other);
  let lifetime=ActorInstanceLifetime{activation_generation:41,instance_id:7,guest_lifetime:13};
  let pack=b"pack".to_vec();let spr=b"history".to_vec();let mut both=pack.clone();both.extend_from_slice(&spr);
  let header=ColdDocumentPairHeader{lifetime,transfer_generation:23,descriptor_sha256:[17;32],baseline_frontier:ColdDocumentPairFrontier{document_id:"doc".into(),head_edit_ordinal:7,head_edit_id:"edit".into(),last_commit_seq:5,chain_sha256:[34;32]},pack_sha256:semio_framework_hash::Sha256::digest(&pack),spr_sha256:semio_framework_hash::Sha256::digest(&spr),aggregate_sha256:semio_framework_hash::Sha256::digest(&both),pack_length:pack.len() as u64,spr_length:spr.len() as u64,page_count:1};
  let mut registry=ColdDocumentPairIngressRegistry::<1>::new();assert!(matches!(registry.accept_page(&ColdDocumentPairPage{header:header.clone(),page_index:0,bytes:both},Some(lifetime)),ColdPairIngressStatus::Loading(_)));
  let mut pending=ColdPairDocumentLoad::new(registry.begin_load(lifetime,23,Some(lifetime)).unwrap());
  let mut caller=crate::fixture::OriginalFixtureCaller::admit().unwrap();let mut foreign=crate::fixture::OriginalFixtureCaller::admit().unwrap();
  assert!(caller.host_turn(|cx|pending.begin_cold_turn(cx)).unwrap());assert!(caller.host_turn(|cx|registry.issue_admission_seal(&mut pending,&activation,Some(lifetime),cx)).unwrap());
  let fault=vec![0,255,42,128,0,9];let ptr=fault.as_ptr();let operation=pending.operation;
  let mut active=Active{operation,ready:true,empty:true,cold_fault_taken:false,mounted_activation:Some(activation.clone()),cold_admission_seal:pending.cold_admission_seal.take(),fault};let mut output=None;
  foreign.host_turn(|cx|{assert!(registry.with_transferred_admission(&pending,&activation,Some(lifetime),cx,|_,_|()).is_err());Ok(())}).unwrap();
  caller.host_turn(|cx|{assert!(registry.with_transferred_admission(&pending,&wrong,None,cx,|_,_|()).is_err());Ok(())}).unwrap();
  caller.host_turn(|cx|{let denied=semio_framework_value::RetainedCloneGrant{maximum_copy_bytes:0,..cx.retained_grant()};cx.with_retained_loan(denied,|cx|cx.with_original_retirement(|cx|{let result=registry.with_transferred_admission(&pending,&activation,Some(lifetime),cx,|proof,cx|active.take_registry_terminal_fault(operation,&proof,&mut output,cx))?.unwrap()?;assert!(!result);Ok(())}))}).unwrap();
  assert!(output.is_none());assert_eq!(active.fault.as_ptr(),ptr);
  assert!(caller.host_turn(|cx|cx.with_original_retirement(|cx|registry.with_transferred_admission(&pending,&activation,Some(lifetime),cx,|proof,cx|active.take_registry_terminal_fault(operation,&proof,&mut output,cx))?.unwrap())).unwrap());
  let moved=output.take().unwrap();assert_eq!(moved.as_ptr(),ptr);assert_eq!(moved,[0,255,42,128,0,9]);drop(moved);
  caller.host_turn(|cx|{let denied=semio_framework_value::RetainedCloneGrant{maximum_copy_bytes:0,..cx.retained_grant()};cx.with_retained_loan(denied,|cx|cx.with_original_retirement(|cx|{let result=registry.with_transferred_admission(&pending,&activation,Some(lifetime),cx,|proof,cx|active.release_cold_admission_seal(&proof,cx))?.unwrap()?;assert!(!result);Ok(())}))}).unwrap();
  assert!(active.cold_admission_seal.is_some());
  assert!(caller.host_turn(|cx|cx.with_original_retirement(|cx|registry.with_transferred_admission(&pending,&activation,Some(lifetime),cx,|proof,cx|active.release_cold_admission_seal(&proof,cx))?.unwrap())).unwrap());
  assert!(active.cold_admission_seal.is_none());
  assert!(caller.host_turn(|cx|cx.with_original_retirement(|cx|pending.cold_registry_seal.close(cx))).unwrap());
  assert!(caller.host_turn(|cx|pending.set_cold_phase(1,1,cx)).unwrap());assert!(caller.host_turn(|cx|pending.set_cold_flag(1,cx)).unwrap());
  for _ in 0..100 {if caller.host_turn(|cx|cx.with_original_retirement(|cx|pending.close_cold_turn(cx))).unwrap(){break}}
  let _=caller.host_turn(|cx|cx.with_original_retirement(|cx|pending.finish_cold_turn(cx))).unwrap().unwrap();
  assert!(matches!(registry.finish_load(pending.load,Ok(()),Some(lifetime)),ColdPairIngressStatus::Applied(_)));
  let key=crate::instance_lifetime::NativeCloseKey(lifetime);registry.reserve_close_instance(key).unwrap();registry.activate_close_instance(key).unwrap();for _ in 0..20 {if registry.close_instance_complete(key).unwrap(){break}registry.advance_close_one();}assert!(registry.close_instance_complete(key).unwrap());registry.release_close_instance(key).unwrap();
  foreign.retire_host().unwrap();caller.retire_host().unwrap();
 }
}
