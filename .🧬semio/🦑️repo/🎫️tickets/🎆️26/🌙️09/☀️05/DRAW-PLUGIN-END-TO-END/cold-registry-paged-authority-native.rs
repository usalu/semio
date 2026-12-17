#[test]
fn cold_registry_paged_owner_rejects_foreign_identical_slot() {
 use semio_framework::kernel::{ColdDocumentPairHeader,ColdDocumentPairFrontier};
 let lifetime=ActorInstanceLifetime{activation_generation:41,instance_id:7,guest_lifetime:13};
 let pack=b"pack".to_vec();let spr=b"history".to_vec();let mut both=pack.clone();both.extend_from_slice(&spr);
 let header=ColdDocumentPairHeader{lifetime,transfer_generation:23,descriptor_sha256:[17;32],baseline_frontier:ColdDocumentPairFrontier{document_id:"doc".into(),head_edit_ordinal:7,head_edit_id:"edit".into(),last_commit_seq:5,chain_sha256:[34;32]},pack_sha256:semio_framework_hash::Sha256::digest(&pack),spr_sha256:semio_framework_hash::Sha256::digest(&spr),aggregate_sha256:semio_framework_hash::Sha256::digest(&both),pack_length:pack.len() as u64,spr_length:spr.len() as u64,page_count:1};
 let page=ColdDocumentPairPage{header:header.clone(),page_index:0,bytes:both};
 let mut registry=ColdDocumentPairIngressRegistry::<1>::new();let mut foreign_registry=ColdDocumentPairIngressRegistry::<1>::new();
 assert!(matches!(registry.accept_page(&page,Some(lifetime)),ColdPairIngressStatus::Loading(_)));
 assert!(matches!(foreign_registry.accept_page(&page,Some(lifetime)),ColdPairIngressStatus::Loading(_)));
 let mut pending=ColdPairDocumentLoad::new(registry.begin_load(lifetime,23,Some(lifetime)).unwrap());
 let mut foreign_pending=ColdPairDocumentLoad::new(foreign_registry.begin_load(lifetime,23,Some(lifetime)).unwrap());
 let mut caller=crate::fixture::OriginalFixtureCaller::admit().unwrap();let mut foreign=crate::fixture::OriginalFixtureCaller::admit().unwrap();
 assert!(caller.host_turn(|cx|pending.begin_cold_turn(cx)).unwrap());
 foreign.host_turn(|cx|{assert!(registry.start_paged_pair(&mut pending,Some(lifetime),cx).is_err());Ok(())}).unwrap();
 caller.host_turn(|cx|{let(result,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||foreign_registry.start_paged_pair(&mut pending,Some(lifetime),cx));assert!(result.is_err());assert_eq!(heap.requested_bytes,0);Ok(())}).unwrap();assert!(pending.paged_owner.is_none());
 caller.host_turn(|cx|{let denied=semio_framework_value::RetainedCloneGrant{maximum_copy_bytes:0,..cx.retained_grant()};cx.with_retained_loan(denied,|cx|{assert!(!registry.start_paged_pair(&mut pending,Some(lifetime),cx)?);Ok(())})}).unwrap();assert!(pending.paged_owner.is_none());
 assert!(caller.host_turn(|cx|registry.start_paged_pair(&mut pending,Some(lifetime),cx)).unwrap());
 caller.host_turn(|cx|{assert!(foreign_registry.step_paged_pair(&mut pending,&page,Some(lifetime),cx).is_err());Ok(())}).unwrap();
 std::mem::swap(&mut pending.load,&mut foreign_pending.load);
 caller.host_turn(|cx|{assert!(foreign_registry.step_paged_pair(&mut pending,&page,Some(lifetime),cx).is_err());Ok(())}).unwrap();
 std::mem::swap(&mut pending.load,&mut foreign_pending.load);
 for _ in 0..1000 {if caller.host_turn(|cx|registry.step_paged_pair(&mut pending,&page,Some(lifetime),cx)).unwrap(){break}}
 assert!(pending.paged_owner.as_ref().unwrap().pair.verified());
 caller.host_turn(|cx|{let held=pending.paged_owner.as_ref().unwrap().pair.pages(cx).unwrap();assert_eq!(semio_framework_value::ByteReadSource::byte_len(&held.pack),pack.len());Ok(())}).unwrap();
 caller.host_turn(|cx|cx.with_original_retirement(|cx|{assert!(foreign_registry.cancel_paged_pair(&mut pending,cx).is_err());Ok(())})).unwrap();
 let pages=loop {if let Some(pages)=caller.host_turn(|cx|cx.with_original_retirement(|cx|registry.cancel_paged_pair(&mut pending,cx))).unwrap(){break pages}};
 assert!(pending.paged_owner.is_none());let mut retire=semio_framework_value::retirement::controlled::ControlledRetirement::retain(pages);
 for _ in 0..10000 {if retire.terminal_is_empty(){break}caller.host_turn(|cx|cx.with_original_retirement(|cx|{let grant=cx.retained_grant();let(turn,work)=cx.with_original_effect(grant,|_,effect|retire.step(grant.maximum_copy_bytes,effect))?.unwrap();cx.consume_work(work);if let semio_framework_value::RetainedWorkPoll::Complete(result)=turn{cx.consume_retained(result.result?.progress())?}Ok(())})).unwrap()}assert!(retire.terminal_is_empty());drop(retire);
 assert!(caller.host_turn(|cx|pending.set_cold_phase(1,1,cx)).unwrap());assert!(caller.host_turn(|cx|pending.set_cold_flag(1,cx)).unwrap());
 for _ in 0..100 {if caller.host_turn(|cx|cx.with_original_retirement(|cx|pending.close_cold_turn(cx))).unwrap(){break}}
 let _=caller.host_turn(|cx|cx.with_original_retirement(|cx|pending.finish_cold_turn(cx))).unwrap().unwrap();
 assert!(matches!(registry.finish_load(pending.load,Ok(()),Some(lifetime)),ColdPairIngressStatus::Applied(_)));
 assert!(matches!(foreign_registry.finish_load(foreign_pending.load,Ok(()),Some(lifetime)),ColdPairIngressStatus::Applied(_)));
 for store in [&mut registry,&mut foreign_registry] {let key=crate::instance_lifetime::NativeCloseKey(lifetime);store.reserve_close_instance(key).unwrap();store.activate_close_instance(key).unwrap();for _ in 0..20 {if store.close_instance_complete(key).unwrap(){break}store.advance_close_one();}assert!(store.close_instance_complete(key).unwrap());store.release_close_instance(key).unwrap();}
 foreign.retire_host().unwrap();caller.retire_host().unwrap();
}
