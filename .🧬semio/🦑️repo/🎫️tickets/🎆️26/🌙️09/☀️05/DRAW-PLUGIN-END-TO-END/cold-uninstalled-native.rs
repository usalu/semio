mod uninstalled_test {
 use semio_framework_value::ValueError;
 struct Active {operation:u64,mounted_activation:Option<crate::requests::ActivationLease>,cold_attachment:crate::attachment::ColdArchiveAttachment,ready:bool,empty:bool,cold_fault_taken:bool,fault:Vec<u8>}
 impl Active {fn terminal(&self)->bool{self.ready}fn inputs_are_empty(&self)->bool{self.empty} REPLACE_UNINSTALLED_METHOD }
 #[test] fn cold_verified_uninstalled_fault_moves_without_active_binding() {
  use semio_framework::kernel::{ActorInstanceLifetime,ColdDocumentPairHeader,ColdDocumentPairFrontier,ColdDocumentPairPage};
  let lifetime=ActorInstanceLifetime{activation_generation:41,instance_id:7,guest_lifetime:13};let pack=b"pack".to_vec();let spr=b"history".to_vec();let mut both=pack.clone();both.extend_from_slice(&spr);
  let header=ColdDocumentPairHeader{lifetime,transfer_generation:23,descriptor_sha256:[17;32],baseline_frontier:ColdDocumentPairFrontier{document_id:"doc".into(),head_edit_ordinal:7,head_edit_id:"edit".into(),last_commit_seq:5,chain_sha256:[34;32]},pack_sha256:semio_framework_hash::Sha256::digest(&pack),spr_sha256:semio_framework_hash::Sha256::digest(&spr),aggregate_sha256:semio_framework_hash::Sha256::digest(&both),pack_length:pack.len() as u64,spr_length:spr.len() as u64,page_count:1};
  let mut owner=crate::cold_authority::ColdPairAuthority::reserve(header.clone()).unwrap();assert!(owner.accept(&ColdDocumentPairPage{header,page_index:0,bytes:both}).unwrap());assert!(owner.finish_receiving());assert!(owner.claim_loading(lifetime,23,Some(lifetime)));
  let mut caller=crate::fixture::OriginalFixtureCaller::admit().unwrap();let operation=(1u64<<63)|23;
  caller.host_turn(|cx|{assert!(owner.uninstalled_claim(lifetime,23,None,cx).is_err());Ok(())}).unwrap();
  let claim=caller.host_turn(|cx|owner.uninstalled_claim(lifetime,23,Some(lifetime),cx)).unwrap().unwrap();
  struct Resident;impl crate::requests::ActivationOwner for Resident {fn activation_is_live(&self)->bool{true}}let resident=std::sync::Arc::new(Resident);let other=std::sync::Arc::new(Resident);let activation=crate::requests::ActivationLease::from_owner(&resident);let issuer=crate::requests::ActivationLease::from_owner(&resident);let wrong=crate::requests::ActivationLease::from_owner(&other);
  let bytes=vec![0,255,42,128,0,9];let ptr=bytes.as_ptr();let mut active=Active{operation,mounted_activation:Some(activation),cold_attachment:crate::attachment::ColdArchiveAttachment::empty(),ready:true,empty:true,cold_fault_taken:false,fault:bytes};let mut output=None;
  caller.host_turn(|cx|{assert!(active.take_uninstalled_terminal_fault(operation,&claim,&wrong,&mut output,cx).is_err());Ok(())}).unwrap();
  let mut foreign=crate::fixture::OriginalFixtureCaller::admit().unwrap();foreign.host_turn(|cx|{assert!(active.take_uninstalled_terminal_fault(operation,&claim,&issuer,&mut output,cx).is_err());Ok(())}).unwrap();foreign.retire_host().unwrap();
  caller.host_turn(|cx|{let denied=semio_framework_value::RetainedCloneGrant{maximum_copy_bytes:0,..cx.retained_grant()};cx.with_retained_loan(denied,|cx|cx.with_original_retirement(|cx|{assert!(!active.take_uninstalled_terminal_fault(operation,&claim,&issuer,&mut output,cx)?);Ok(())}))}).unwrap();assert_eq!(active.fault.as_ptr(),ptr);
  assert!(caller.host_turn(|cx|cx.with_original_retirement(|cx|active.take_uninstalled_terminal_fault(operation,&claim,&issuer,&mut output,cx))).unwrap());let bytes=output.take().unwrap();assert_eq!(bytes.as_ptr(),ptr);assert_eq!(bytes,[0,255,42,128,0,9]);
  let mut retire=semio_framework_value::retirement::controlled::ControlledRetirement::retain(bytes);for _ in 0..10000 {if retire.terminal_is_empty(){break}caller.host_turn(|cx|cx.with_original_retirement(|cx|{let grant=cx.retained_grant();let(turn,work)=cx.with_original_effect(grant,|_,effect|retire.step(grant.maximum_copy_bytes,effect))?.unwrap();cx.consume_work(work);if let semio_framework_value::RetainedWorkPoll::Complete(result)=turn{cx.consume_retained(result.result?.progress())?}Ok(())})).unwrap()}assert!(retire.terminal_is_empty());drop(retire);assert!(owner.close_step().closed);caller.retire_host().unwrap();
 }
}
