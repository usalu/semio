
#[test]
fn cold_registry_pre_attachment_cancel_retires_own_source() {
 use semio_framework::kernel::{ColdDocumentPairHeader,ColdDocumentPairFrontier};
 let lifetime=ActorInstanceLifetime{activation_generation:41,instance_id:7,guest_lifetime:13};
 let pack=b"pack".to_vec();let spr=b"history".to_vec();let mut both=pack.clone();both.extend_from_slice(&spr);
 let header=ColdDocumentPairHeader{lifetime,transfer_generation:23,descriptor_sha256:[17;32],baseline_frontier:ColdDocumentPairFrontier{document_id:"doc".into(),head_edit_ordinal:7,head_edit_id:"edit".into(),last_commit_seq:5,chain_sha256:[34;32]},pack_sha256:semio_framework_hash::Sha256::digest(&pack),spr_sha256:semio_framework_hash::Sha256::digest(&spr),aggregate_sha256:semio_framework_hash::Sha256::digest(&both),pack_length:pack.len() as u64,spr_length:spr.len() as u64,page_count:1};
 let mut registry=ColdDocumentPairIngressRegistry::<1>::new();assert!(matches!(registry.accept_page(&ColdDocumentPairPage{header:header.clone(),page_index:0,bytes:both},Some(lifetime)),ColdPairIngressStatus::Loading(_)));
 let load=registry.begin_load(lifetime,23,Some(lifetime)).unwrap();let mut pending=ColdPairDocumentLoad::new(load);pending.admitted=true;let op=pending.operation;
 let mut caller=crate::fixture::OriginalFixtureCaller::admit().unwrap();assert!(caller.host_turn(|cx|pending.begin_cold_turn(cx)).unwrap());
 let mut prepared=false;for _ in 0..50 {if caller.host_turn(|cx|pending.prepare_cold_witness(Some(lifetime),cx)).unwrap(){prepared=true;break}}assert!(prepared);assert!(pending.cold_witness.is_some());assert!(!pending.cold_attached);
 assert!(caller.host_turn(|cx|cx.with_original_retirement(|cx|pending.set_cold_phase(0,2,cx))).unwrap());
 for _ in 0..100 {if caller.host_turn(|cx|cx.with_original_retirement(|cx|pending.cold_fault.write_literal(op,crate::early_refusals::CANCELLED,cx))).unwrap(){break}}
 assert!(caller.host_turn(|cx|cx.with_original_retirement(|cx|pending.cold_fault.take_bytes(op,&mut pending.cold_output,cx))).unwrap());
 assert!(caller.host_turn(|cx|cx.with_original_retirement(|cx|pending.set_cold_flag(1,cx))).unwrap());
 let mut closed=false;for _ in 0..10000 {if caller.host_turn(|cx|cx.with_original_retirement(|cx|pending.close_cold_turn(cx))).unwrap(){closed=true;break}}assert!(closed);
 let(kind,output)=caller.host_turn(|cx|cx.with_original_retirement(|cx|pending.finish_cold_turn(cx))).unwrap().unwrap();assert_eq!(kind,2);let bytes=output.unwrap();assert_eq!(bytes,crate::early_refusals::CANCELLED);
 let status=registry.finish_load(pending.load,Err(bytes),Some(lifetime));let ColdPairIngressStatus::Fault{fault,..}=status else{panic!("expected cancellation receipt")};assert_eq!(fault,crate::early_refusals::CANCELLED);
 let mut retire=semio_framework_value::retirement::controlled::ControlledRetirement::retain(fault);for _ in 0..10000 {if retire.terminal_is_empty(){break}caller.host_turn(|cx|cx.with_original_retirement(|cx|{let grant=cx.retained_grant();let(turn,work)=cx.with_original_effect(grant,|_,effect|retire.step(grant.maximum_copy_bytes,effect))?.unwrap();cx.consume_work(work);if let semio_framework_value::RetainedWorkPoll::Complete(result)=turn{cx.consume_retained(result.result?.progress())?}Ok(())})).unwrap()}assert!(retire.terminal_is_empty());drop(retire);
 let key=crate::instance_lifetime::NativeCloseKey(lifetime);registry.reserve_close_instance(key).unwrap();registry.activate_close_instance(key).unwrap();for _ in 0..20 {if registry.close_instance_complete(key).unwrap(){break}registry.advance_close_one();}assert!(registry.close_instance_complete(key).unwrap());registry.release_close_instance(key).unwrap();caller.retire_host().unwrap();
}

#[test]
fn cold_registry_not_live_receipt_preserves_prepared_owner() {
 use semio_framework::kernel::{ColdDocumentPairHeader,ColdDocumentPairFrontier};
 let lifetime=ActorInstanceLifetime{activation_generation:41,instance_id:7,guest_lifetime:13};let pack=b"pack".to_vec();let spr=b"history".to_vec();let mut both=pack.clone();both.extend_from_slice(&spr);
 let header=ColdDocumentPairHeader{lifetime,transfer_generation:23,descriptor_sha256:[17;32],baseline_frontier:ColdDocumentPairFrontier{document_id:"doc".into(),head_edit_ordinal:7,head_edit_id:"edit".into(),last_commit_seq:5,chain_sha256:[34;32]},pack_sha256:semio_framework_hash::Sha256::digest(&pack),spr_sha256:semio_framework_hash::Sha256::digest(&spr),aggregate_sha256:semio_framework_hash::Sha256::digest(&both),pack_length:pack.len() as u64,spr_length:spr.len() as u64,page_count:1};
 let mut registry=ColdDocumentPairIngressRegistry::<1>::new();assert!(matches!(registry.accept_page(&ColdDocumentPairPage{header:header.clone(),page_index:0,bytes:both},Some(lifetime)),ColdPairIngressStatus::Loading(_)));let load=registry.begin_load(lifetime,23,Some(lifetime)).unwrap();let mut pending=ColdPairDocumentLoad::new(load);pending.admitted=true;let op=pending.operation;
 let mut caller=crate::fixture::OriginalFixtureCaller::admit().unwrap();assert!(caller.host_turn(|cx|pending.begin_cold_turn(cx)).unwrap());for _ in 0..50 {if caller.host_turn(|cx|pending.prepare_cold_witness(Some(lifetime),cx)).unwrap(){break}}
 let key=crate::instance_lifetime::NativeCloseKey(lifetime);registry.reserve_close_instance(key).unwrap();registry.activate_close_instance(key).unwrap();assert!(!registry.advance_close_one());
 assert!(caller.host_turn(|cx|cx.with_original_retirement(|cx|pending.set_cold_phase(0,1,cx))).unwrap());
 for _ in 0..100 {if caller.host_turn(|cx|cx.with_original_retirement(|cx|pending.cold_fault.write_literal(op,crate::early_refusals::NOT_LIVE,cx))).unwrap(){break}}
 assert!(caller.host_turn(|cx|cx.with_original_retirement(|cx|pending.cold_fault.take_bytes(op,&mut pending.cold_output,cx))).unwrap());assert!(caller.host_turn(|cx|cx.with_original_retirement(|cx|pending.set_cold_flag(1,cx))).unwrap());
 let mut closed=false;for _ in 0..10000 {if caller.host_turn(|cx|cx.with_original_retirement(|cx|pending.close_cold_turn(cx))).unwrap(){closed=true;break}}assert!(closed);
 let ptr=pending.cold_output.as_ref().unwrap().as_ptr();let mut foreign=crate::fixture::OriginalFixtureCaller::admit().unwrap();foreign.host_turn(|cx|{assert!(registry.finish_not_live_retained(&mut pending,None,cx).is_err());Ok(())}).unwrap();foreign.retire_host().unwrap();
 caller.host_turn(|cx|{assert!(registry.finish_not_live_retained(&mut pending,Some(lifetime),cx).is_err());Ok(())}).unwrap();
 caller.host_turn(|cx|{let denied=semio_framework_value::RetainedCloneGrant{maximum_copy_bytes:0,..cx.retained_grant()};cx.with_retained_loan(denied,|cx|cx.with_original_retirement(|cx|{assert!(registry.finish_not_live_retained(&mut pending,None,cx)?.is_none());Ok(())}))}).unwrap();assert_eq!(pending.cold_output.as_ref().unwrap().as_ptr(),ptr);
 let status=caller.host_turn(|cx|cx.with_original_retirement(|cx|registry.finish_not_live_retained(&mut pending,None,cx))).unwrap().unwrap();let ColdPairIngressStatus::Fault{fault,..}=status else{panic!("expected not-live receipt")};assert_eq!(fault.as_ptr(),ptr);assert_eq!(fault,crate::early_refusals::NOT_LIVE);drop(pending);
 let mut retire=semio_framework_value::retirement::controlled::ControlledRetirement::retain(fault);for _ in 0..10000 {if retire.terminal_is_empty(){break}caller.host_turn(|cx|cx.with_original_retirement(|cx|{let grant=cx.retained_grant();let(turn,work)=cx.with_original_effect(grant,|_,effect|retire.step(grant.maximum_copy_bytes,effect))?.unwrap();cx.consume_work(work);if let semio_framework_value::RetainedWorkPoll::Complete(result)=turn{cx.consume_retained(result.result?.progress())?}Ok(())})).unwrap()}assert!(retire.terminal_is_empty());drop(retire);
 for _ in 0..20 {if registry.close_instance_complete(key).unwrap(){break}registry.advance_close_one();}assert!(registry.close_instance_complete(key).unwrap());registry.release_close_instance(key).unwrap();caller.retire_host().unwrap();
}
