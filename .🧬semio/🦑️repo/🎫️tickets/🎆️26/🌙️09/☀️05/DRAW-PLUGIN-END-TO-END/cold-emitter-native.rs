use semio_framework::kernel::{ActorInstanceLifetime,ColdDocumentPairHeader,ColdDocumentPairPage,ColdDocumentPairFrontier};
use extracted::{ColdPairAuthority,ColdPairLoadingLease};
fn mint(caller:&mut fixture::OriginalFixtureCaller,owner:&mut ColdPairAuthority,a:ActorInstanceLifetime,g:u64,live:Option<ActorInstanceLifetime>)->Option<ColdPairLoadingLease>{
 caller.host_turn(|cx|{let binding=semio_framework_job::OriginalSourceBinding::borrow(cx);let grant=cx.retained_grant();let(answer,work)=cx.with_original_source_effect(grant,|_,effect|{let (result,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||owner.begin_loading(a,g,live,binding,effect));if let Ok(Some((_,progress)))=&result{assert_eq!((heap.requested_bytes,heap.released_bytes),(progress.retained_capacity_bytes,progress.released_bytes));}else{assert_eq!((heap.requested_bytes,heap.released_bytes),(0,0));}result})?.unwrap();cx.consume_work(work);if let Some((lease,progress))=answer?{cx.consume_retained(progress)?;Ok(Some(lease))}else{Ok(None)}}).unwrap()
}
fn release(caller:&mut fixture::OriginalFixtureCaller,lease:&mut ColdPairLoadingLease){
 assert!(caller.host_turn(|cx|lease.release_source(cx)).unwrap());
}
#[test]
fn cold_authority_verified_pair_only_mints_one_live_exact_lease() {
 fn assert_send<T:Send>(){} assert_send::<ColdPairLoadingLease>();
 let mut caller=fixture::OriginalFixtureCaller::admit().unwrap();
 let a=ActorInstanceLifetime{activation_generation:41,instance_id:7,guest_lifetime:13};
 let other=ActorInstanceLifetime{guest_lifetime:14,..a};
 let pack=b"pack".to_vec();let spr=b"history".to_vec();let mut both=pack.clone();both.extend_from_slice(&spr);
 let header=ColdDocumentPairHeader{lifetime:a,transfer_generation:23,descriptor_sha256:[17;32],baseline_frontier:ColdDocumentPairFrontier{document_id:"doc".into(),head_edit_ordinal:7,head_edit_id:"edit".into(),last_commit_seq:5,chain_sha256:[34;32]},pack_sha256:semio_framework_hash::Sha256::digest(&pack),spr_sha256:semio_framework_hash::Sha256::digest(&spr),aggregate_sha256:semio_framework_hash::Sha256::digest(&both),pack_length:pack.len() as u64,spr_length:spr.len() as u64,page_count:1};
 let oracle:serde_json::Value=serde_json::from_slice(&std::fs::read(std::env::var("COLD_AUTHORITY_ORACLE").unwrap()).unwrap()).unwrap();
 let hex=|bytes:[u8;32]|bytes.iter().map(|byte|format!("{byte:02x}")).collect::<String>();
 assert_eq!(hex(header.pack_sha256),oracle["pack"].as_str().unwrap());
 assert_eq!(hex(header.spr_sha256),oracle["spr"].as_str().unwrap());
 assert_eq!(hex(header.aggregate_sha256),oracle["aggregate"].as_str().unwrap());
 let mut owner=ColdPairAuthority::reserve(header.clone()).unwrap();
 assert!(!owner.claim_loading(a,23,Some(a)));
 assert!(owner.accept(&ColdDocumentPairPage{header:header.clone(),page_index:0,bytes:both}).unwrap());
 assert!(owner.finish_receiving());
 assert!(!owner.claim_loading(a,24,Some(a)));
 assert!(!owner.claim_loading(a,23,Some(other)));
 assert!(owner.claim_loading(a,23,Some(a)));
 caller.host_turn(|cx|{let binding=semio_framework_job::OriginalSourceBinding::borrow(cx);let grant=semio_framework_value::RetainedCloneGrant{maximum_capacity_bytes:0,..cx.retained_grant()};let denied=cx.with_original_source_effect(grant,|_,effect|{let(result,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||owner.begin_loading(a,23,Some(a),binding,effect));assert_eq!((heap.requested_bytes,heap.released_bytes),(0,0));result})?;if let Some((result,work))=denied{cx.consume_work(work);assert!(result?.is_none());}Ok(())}).unwrap();
 let mut lease=caller.host_turn(|cx|owner.issue_lease(a,23,Some(a),cx)).unwrap().unwrap();
 assert!(mint(&mut caller,&mut owner,a,23,Some(a)).is_none());
 caller.host_turn(|cx|{assert_eq!(lease.operation(a,Some(a),cx),Some((1u64<<63)|23));assert_eq!(lease.operation(other,Some(a),cx),None);assert_eq!(lease.operation(a,None,cx),None);Ok(())}).unwrap();
 let mut foreign=fixture::OriginalFixtureCaller::admit().unwrap();
 foreign.host_turn(|cx|{assert_eq!(lease.operation(a,Some(a),cx),None);Ok(())}).unwrap();foreign.retire_host().unwrap();
 struct Resident;
 impl requests::ActivationOwner for Resident { fn activation_is_live(&self)->bool{true} }
 let resident=std::sync::Arc::new(Resident);let other_resident=std::sync::Arc::new(Resident);
 let expected=requests::ActivationLease::from_owner(&resident);let issuer=requests::ActivationLease::from_owner(&resident);let wrong=requests::ActivationLease::from_owner(&other_resident);
 let mut attached=attachment::ColdArchiveAttachment::empty();let mut input=Some(lease);
 caller.host_turn(|cx|{let denied=semio_framework_value::RetainedCloneGrant{maximum_copy_bytes:0,..cx.retained_grant()};cx.with_retained_loan(denied,|cx|{let(result,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||attached.attach(&mut input,(1u64<<63)|23,a,Some(a),&expected,&issuer,cx));assert!(!result?);assert_eq!((heap.requested_bytes,heap.released_bytes),(0,0));Ok(())})}).unwrap();
 assert!(input.is_some());assert!(attached.is_empty());
 caller.host_turn(|cx|{assert!(attached.attach(&mut input,(1u64<<63)|23,a,Some(a),&expected,&wrong,cx).is_err());Ok(())}).unwrap();
 assert!(input.is_some());assert!(attached.is_empty());
 assert!(caller.host_turn(|cx|attached.attach(&mut input,(1u64<<63)|23,a,Some(a),&expected,&issuer,cx)).unwrap());
 assert!(input.is_none());
 caller.host_turn(|cx|{assert_eq!(attached.operation(7,&expected,cx),Some((1u64<<63)|23));assert_eq!(attached.operation(7,&wrong,cx),None);assert_eq!(attached.operation(8,&expected,cx),None);Ok(())}).unwrap();
 let registry=semio_plugin_actor_host::requests::RequestRegistry::new().for_instance(7);
 let host=semio_plugin_actor_host::Host::new(registry.clone());
 let mut roots=plans::archive_root_index::RootIndex::default();
 caller.host_turn(|cx|{let grant=cx.retained_grant();let(answer,work)=cx.with_original_source_effect(grant,|_,effect|roots.begin(plans::archive_root_index::Root{digest:[42;32],size:4,pages:1},effect))?.unwrap();cx.consume_work(work);cx.consume_retained(answer?)?;Ok(())}).unwrap();
 while roots.is_pending(){caller.host_turn(|cx|{let grant=cx.retained_grant();let(answer,work)=cx.with_original_source_effect(grant,|_,effect|roots.step(effect))?.unwrap();cx.consume_work(work);cx.consume_retained(answer?.0)?;Ok(())}).unwrap();}
 caller.host_turn(|cx|{let grant=cx.retained_grant();let(answer,work)=cx.with_original_source_effect(grant,|_,effect|roots.seal(effect))?.unwrap();cx.consume_work(work);cx.consume_retained(answer?)?;Ok(())}).unwrap();
 let mut emitter=caller.host_turn(|cx|Ok(plans::archive_plan_emitter::ArchivePlanEmitter::new_cold(7,&attached,&expected,cx)?)).unwrap();
 let mut records=Vec::new();let mut complete=false;
 for _ in 0..20000{
  if caller.host_turn(|cx|emitter.step_cold(&roots,&host,&attached,&expected,cx)).unwrap(){complete=true;break}
  for effect in registry.drain(){
   let semio_framework::kernel::Effect::InvokeExtension{req,extension_id,capability,request_json,..}=effect else {panic!("unexpected cold plan effect")};
   assert_eq!(extension_id,"semio.framework");assert_eq!(capability,"document-archive.cold-pair-blob-plan");
   records.push(serde_json::from_str::<serde_json::Value>(&request_json).unwrap());
   assert!(registry.resolve_original(req,&mut Some(Ok(Vec::new()))));registry.release_completed(req);
  }
 }
 assert!(complete);assert_eq!(records.len(),2);
 assert_eq!(records[0],serde_json::json!({"kind":"root","operation":"9223372036854775831","ordinal":0,"root":"2a".repeat(32),"size":4,"pages":1}));
 assert_eq!(records[1],serde_json::json!({"kind":"complete","operation":"9223372036854775831","roots":1}));
 assert!(emitter.terminal_is_empty());drop(emitter);
 let mut canceled=caller.host_turn(|cx|Ok(plans::archive_plan_emitter::ArchivePlanEmitter::new_cold(7,&attached,&expected,cx)?)).unwrap();
 let mut pending=None;
 for _ in 0..20000{
  caller.host_turn(|cx|canceled.step_cold(&roots,&host,&attached,&expected,cx)).unwrap();
  for effect in registry.drain(){let semio_framework::kernel::Effect::InvokeExtension{req,..}=effect else {panic!("unexpected cold plan effect")};pending=Some(req)}
  if pending.is_some(){break}
 }
 let request=pending.expect("cold plan request must be pending");
 let mut stopped=false;
 for _ in 0..10000{if caller.host_turn(|cx|cx.with_original_retirement(|cx|canceled.close(&host,cx))).unwrap(){stopped=true;break}}
 assert!(stopped&&canceled.terminal_is_empty());
 assert!(registry.instance_of(request).is_none());
 let mut late=Some(Ok(vec![]));assert!(!registry.resolve_original(request,&mut late));assert!(late.is_some());drop(canceled);
 let mut close=semio_framework_value::retirement::controlled::ControlledRetirement::retain(roots);
 for _ in 0..10000{if close.terminal_is_empty(){break}caller.host_turn(|cx|{let grant=cx.retained_grant();let(turn,work)=cx.with_original_effect(grant,|_,effect|close.step(grant.maximum_copy_bytes,effect))?.unwrap();cx.consume_work(work);if let semio_framework_value::RetainedWorkPoll::Complete(result)=turn{cx.consume_retained(result.result?.progress())?}Ok(())}).unwrap();}
 assert!(close.terminal_is_empty());drop(close);
 assert!(!owner.close_step().closed);
 caller.host_turn(|cx|{assert_eq!(attached.operation(7,&expected,cx),None);Ok(())}).unwrap();
 assert!(caller.host_turn(|cx|attached.close(&expected,cx)).unwrap());
 assert!(caller.host_turn(|cx|owner.release_gate_source(cx)).unwrap());
 assert!(owner.close_step().closed);
 caller.retire_host().unwrap();
}
#[test]
fn cold_authority_corrupted_pair_never_mints() {
 let mut caller=fixture::OriginalFixtureCaller::admit().unwrap();
 let a=ActorInstanceLifetime{activation_generation:41,instance_id:7,guest_lifetime:13};
 let header=ColdDocumentPairHeader{lifetime:a,transfer_generation:23,descriptor_sha256:[17;32],baseline_frontier:ColdDocumentPairFrontier{document_id:"doc".into(),head_edit_ordinal:7,head_edit_id:"edit".into(),last_commit_seq:5,chain_sha256:[34;32]},pack_sha256:semio_framework_hash::Sha256::digest(&[1]),spr_sha256:semio_framework_hash::Sha256::digest(&[3]),aggregate_sha256:semio_framework_hash::Sha256::digest(&[1,3]),pack_length:1,spr_length:1,page_count:1};
 let mut owner=ColdPairAuthority::reserve(header.clone()).unwrap();
 assert!(owner.accept(&ColdDocumentPairPage{header,page_index:0,bytes:vec![1,2]}).unwrap());
 assert!(!owner.finish_receiving());assert!(!owner.claim_loading(a,23,Some(a)));assert!(owner.close_step().closed);caller.retire_host().unwrap();
}
