#[test]
fn cold_registry_exact_slot_funded_admission() {
 use semio_framework::kernel::{ColdDocumentPairHeader,ColdDocumentPairFrontier};
 use crate::requests::{ActivationLease,ActivationOwner};
 struct Resident;impl ActivationOwner for Resident {fn activation_is_live(&self)->bool{true}}
 let resident=std::sync::Arc::new(Resident);let activation=ActivationLease::from_owner(&resident);
 let lifetime=ActorInstanceLifetime{activation_generation:41,instance_id:7,guest_lifetime:13};
 let pack=b"pack".to_vec();let spr=b"history".to_vec();let mut both=pack.clone();both.extend_from_slice(&spr);
 let header=ColdDocumentPairHeader{lifetime,transfer_generation:23,descriptor_sha256:[17;32],baseline_frontier:ColdDocumentPairFrontier{document_id:"doc".into(),head_edit_ordinal:7,head_edit_id:"edit".into(),last_commit_seq:5,chain_sha256:[34;32]},pack_sha256:semio_framework_hash::Sha256::digest(&pack),spr_sha256:semio_framework_hash::Sha256::digest(&spr),aggregate_sha256:semio_framework_hash::Sha256::digest(&both),pack_length:pack.len() as u64,spr_length:spr.len() as u64,page_count:1};
 let mut registry=ColdDocumentPairIngressRegistry::<1>::new();
 assert!(matches!(registry.accept_page(&ColdDocumentPairPage{header:header.clone(),page_index:0,bytes:both},Some(lifetime)),ColdPairIngressStatus::Loading(_)));
 let mut pending=ColdPairDocumentLoad::new(registry.begin_load(lifetime,23,Some(lifetime)).unwrap());
 let mut caller=crate::fixture::OriginalFixtureCaller::admit().unwrap();let mut foreign=crate::fixture::OriginalFixtureCaller::admit().unwrap();
 assert!(caller.host_turn(|cx|pending.begin_cold_turn(cx)).unwrap());
 foreign.host_turn(|cx|{assert!(registry.issue_admission_seal(&mut pending,&activation,Some(lifetime),cx).is_err());Ok(())}).unwrap();
 let empty=ColdDocumentPairIngressRegistry::<1>::new();
 caller.host_turn(|cx|{assert!(empty.issue_admission_seal(&mut pending,&activation,Some(lifetime),cx).is_err());assert!(registry.issue_admission_seal(&mut pending,&activation,None,cx).is_err());Ok(())}).unwrap();
 caller.host_turn(|cx|{let denied=semio_framework_value::RetainedCloneGrant{maximum_capacity_bytes:0,..cx.retained_grant()};cx.with_retained_loan(denied,|cx|{assert!(!registry.issue_admission_seal(&mut pending,&activation,Some(lifetime),cx)?);Ok(())})}).unwrap();
 assert!(pending.cold_admission_seal.is_none());
 assert!(caller.host_turn(|cx|cx.with_original_retirement(|cx|pending.close_unadmitted_registry_seal(cx))).unwrap());
 assert!(caller.host_turn(|cx|registry.issue_admission_seal(&mut pending,&activation,Some(lifetime),cx)).unwrap());
 assert!(caller.host_turn(|cx|registry.issue_admission_seal(&mut pending,&activation,Some(lifetime),cx)).unwrap());
 let mut installed=pending.cold_admission_seal.take().unwrap();
 caller.host_turn(|cx|{assert!(registry.issue_admission_seal(&mut pending,&activation,Some(lifetime),cx).is_err());assert!(installed.admission_matches(pending.operation,&activation,cx));Ok(())}).unwrap();
 caller.host_turn(|cx|cx.with_original_retirement(|cx|{assert!(pending.close_unadmitted_registry_seal(cx).is_err());Ok(())})).unwrap();
 pending.cold_admission_seal=Some(installed);
 foreign.host_turn(|cx|cx.with_original_retirement(|cx|{assert!(pending.close_unadmitted_registry_seal(cx).is_err());Ok(())})).unwrap();
 caller.host_turn(|cx|{let denied=semio_framework_value::RetainedCloneGrant{maximum_copy_bytes:0,..cx.retained_grant()};cx.with_retained_loan(denied,|cx|cx.with_original_retirement(|cx|{assert!(!pending.close_unadmitted_registry_seal(cx)?);Ok(())}))}).unwrap();
 let mut returned=false;for _ in 0..64 {if caller.host_turn(|cx|cx.with_original_retirement(|cx|pending.close_unadmitted_registry_seal(cx))).unwrap(){returned=true;break}}assert!(returned);
 assert!(caller.host_turn(|cx|pending.set_cold_phase(1,1,cx)).unwrap());assert!(caller.host_turn(|cx|pending.set_cold_flag(1,cx)).unwrap());
 for _ in 0..100 {if caller.host_turn(|cx|cx.with_original_retirement(|cx|pending.close_cold_turn(cx))).unwrap(){break}}
 let (kind,bytes)=caller.host_turn(|cx|cx.with_original_retirement(|cx|pending.finish_cold_turn(cx))).unwrap().unwrap();assert_eq!(kind,1);assert!(bytes.is_none());
 assert!(matches!(registry.finish_load(pending.load,Ok(()),Some(lifetime)),ColdPairIngressStatus::Applied(_)));
 let key=crate::instance_lifetime::NativeCloseKey(lifetime);registry.reserve_close_instance(key).unwrap();registry.activate_close_instance(key).unwrap();for _ in 0..20 {if registry.close_instance_complete(key).unwrap(){break}registry.advance_close_one();}assert!(registry.close_instance_complete(key).unwrap());registry.release_close_instance(key).unwrap();
 foreign.retire_host().unwrap();caller.retire_host().unwrap();
}
