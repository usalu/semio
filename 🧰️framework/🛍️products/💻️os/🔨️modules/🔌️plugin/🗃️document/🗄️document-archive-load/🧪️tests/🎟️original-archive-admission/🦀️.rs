//! 🎟️ Admission of an original document archive: grants, refusals and complete retirement.

use super::*;use semio_framework_job::{OriginalJobFixtureCaller,OperationId,Generation};use semio_framework_value::{RetainedCloneGrant,ValueRefusalKind};fn clock()->Option<u64>{Some(1000)}
#[test]
fn borrowed_archive_keeps_its_actual_donor_on_denial_foreign_source_cancel_and_failed_transfer(){
 let grant=RetainedCloneGrant{maximum_items:10000,maximum_copy_bytes:65536,maximum_capacity_bytes:1<<20,maximum_release_bytes:1<<20,maximum_depth:64};
 let mut caller=OriginalJobFixtureCaller::admit(OperationId(9801),Generation(1),grant,clock,1000000,1000000);let mut donor=protocol::DocumentArchivePack{parent_pack:vec![1],parent_spr:vec![2],members:Vec::new()};let mut cursor=OriginalDocumentArchiveAdmission::empty();
 let denied=RetainedCloneGrant{maximum_copy_bytes:0,..grant};assert!(!caller.turn(denied,|cx|cursor.validate_step(17,&mut donor,cx)).unwrap());assert!(cursor.source.is_none());assert_eq!(caller.receipt(),Default::default());
 let mut ready=false;for _ in 0..32{ready=caller.turn(grant,|cx|cursor.validate_step(17,&mut donor,cx)).unwrap();if ready{break}}assert!(ready);assert_eq!(donor.parent_pack,[1]);assert_eq!(donor.parent_spr,[2]);
 let mut foreign=OriginalJobFixtureCaller::admit(OperationId(9801),Generation(1),grant,clock,1000000,1000000);assert!(foreign.turn(grant,|cx|cursor.validate_step(17,&mut donor,cx)).is_err());assert_eq!(foreign.receipt(),Default::default());foreign.fund_closure(65536,0);foreign.retire(grant);
 assert!(caller.turn(grant,|cx|cursor.transfer_step(cx,|_|Err(ValueError::literal(ValueRefusalKind::WorkLimit,"retained recipient refused").into()))).is_err());assert!(!cursor.completed());assert_eq!(donor.parent_pack,[1]);assert_eq!(donor.parent_spr,[2]);
 caller.cancel().cancel_now();assert!(caller.turn(grant,|cx|cursor.validate_step(17,&mut donor,cx)).is_err());assert!(!cursor.completed());assert_eq!(donor.parent_pack,[1]);caller.fund_closure(65536,0);caller.retire(grant);
}
#[test]
fn actual_source_validation_matches_the_portable_ordinal_corpus_without_payload_allocation(){
 let law:serde_json::Value=serde_json::from_str(include_str!("../../admission.json")).unwrap();let grant=RetainedCloneGrant{maximum_items:10000,maximum_copy_bytes:65536,maximum_capacity_bytes:1<<20,maximum_release_bytes:1<<20,maximum_depth:64};
 for row in law["cases"].as_array().unwrap(){
  let reference=||protocol::DocumentArchiveArtifactRef{artifact_id:"id".into(),artifact_kind:"kind".into(),standard:"standard".into(),subset:"subset".into()};
  let members=row["ordinals"].as_array().unwrap().iter().map(|value|protocol::OwnedDocumentMemberPackEntry{ordinal:value.as_u64().unwrap()as u32,reference:reference(),owner:protocol::DocumentArchiveOwnerRef{parent:reference(),slot:"slot".into(),child_id:"child".into()},envelope_pack:vec![3]}).collect();
  let mut donor=protocol::DocumentArchivePack{parent_pack:vec![1],parent_spr:vec![2],members};let mut cursor=OriginalDocumentArchiveAdmission::empty();let mut caller=OriginalJobFixtureCaller::admit(OperationId(9802),Generation(1),RetainedCloneGrant{maximum_copy_bytes:1<<24,..grant},clock,1000000,1000000);let mut accepted=false;let mut refused=false;
  for _ in 0..4096{let(result,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||caller.turn(grant,|cx|cursor.validate_step(18,&mut donor,cx)));assert_eq!(heap.released_bytes,0);if result.is_ok(){assert_eq!(heap.requested_bytes,0,"a validating turn allocates nothing; only a refusal builds its fault");}match result{Ok(true)=>{accepted=true;break},Ok(false)=>{},Err(_)=>{refused=true;break}}}
  assert_eq!(accepted,row["accepted"].as_bool().unwrap());if accepted{assert_eq!(donor.members.iter().map(|member|u64::from(member.ordinal)).collect::<Vec<_>>(),row["expected"].as_array().unwrap().iter().map(|value|value.as_u64().unwrap()).collect::<Vec<_>>());}else{assert!(refused)}assert_eq!(donor.parent_pack,[1]);assert_eq!(donor.parent_spr,[2]);caller.fund_closure(65536,0);caller.retire(grant);
 }
}


#[test]
fn paged_source_matches_the_portable_ordinal_corpus_without_payload_allocation(){
 let law:serde_json::Value=serde_json::from_str(include_str!("../../admission.json")).unwrap();let grant=RetainedCloneGrant{maximum_items:10000,maximum_copy_bytes:65536,maximum_capacity_bytes:1<<20,maximum_release_bytes:1<<20,maximum_depth:64};
 for row in law["cases"].as_array().unwrap(){
  let reference=||protocol::DocumentArchiveArtifactRef{artifact_id:"id".into(),artifact_kind:"kind".into(),standard:"standard".into(),subset:"subset".into()};
  let members=row["ordinals"].as_array().unwrap().iter().map(|value|protocol::OwnedDocumentMemberPackEntry{ordinal:value.as_u64().unwrap()as u32,reference:reference(),owner:protocol::DocumentArchiveOwnerRef{parent:reference(),slot:"slot".into(),child_id:"child".into()},envelope_pack:vec![3]}).collect();
  let mut archive=protocol::DocumentArchivePack{members,..Default::default()};let mut pages=protocol::channel::archive_ingress::DocumentArchiveParentPages{pack:semio_framework_value::paged::PagedBytes::try_from_slice(&[1]).unwrap(),spr:semio_framework_value::paged::PagedBytes::try_from_slice(&[2]).unwrap()};
  let mut cursor=OriginalDocumentArchiveAdmission::empty();let mut caller=OriginalJobFixtureCaller::admit(OperationId(9803),Generation(1),RetainedCloneGrant{maximum_copy_bytes:1<<24,..grant},clock,1000000,1000000);let mut accepted=false;let mut refused=false;
  for _ in 0..4096{let(result,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||caller.turn(grant,|cx|cursor.validate_paged_step(19,&mut pages,&mut archive,cx)));assert_eq!(heap.released_bytes,0);if result.is_ok(){assert_eq!(heap.requested_bytes,0,"a validating turn allocates nothing; only a refusal builds its fault");}match result{Ok(true)=>{accepted=true;break},Ok(false)=>{},Err(_)=>{refused=true;break}}}
  assert_eq!(accepted,row["accepted"].as_bool().unwrap());if accepted{assert_eq!(archive.members.iter().map(|member|u64::from(member.ordinal)).collect::<Vec<_>>(),row["expected"].as_array().unwrap().iter().map(|value|value.as_u64().unwrap()).collect::<Vec<_>>());}else{assert!(refused)}assert_eq!((pages.pack.len(),pages.spr.len()),(1,1));caller.fund_closure(65536,0);caller.retire(grant);
 }
}

#[test]
fn archive_history_extent_matches_the_portable_transport_bound(){
   let fixture:serde_json::Value=serde_json::from_str(include_str!("../../admission.json")).unwrap();
   let law=&fixture["history"];
   let limit=law["archiveLimit"].as_u64().unwrap() as u32;
   let limits=DOCUMENT_ARCHIVE_HISTORY_LIMITS;
   assert_eq!(limits.file_bytes,limit);
   assert_eq!(limits.frame_body_bytes,limit);
   assert_eq!(limits.maximum_binary_bytes,limit);
   assert_eq!(DOCUMENT_ARCHIVE_HISTORY_ALLOCATION_BYTES,law["historyAllocationLimit"].as_u64().unwrap() as usize);
   assert_eq!(semio_framework_trace::GUEST_HOST_ANSWER_CEILING_BYTES,law["transportLimit"].as_u64().unwrap() as usize);
   for row in law["cases"].as_array().unwrap(){
       let bytes=|key:&str|row[key].as_u64().unwrap() as u32;
       let accepted=bytes("archiveBytes")<=limits.file_bytes
           &&bytes("frameBodyBytes")<=limits.frame_body_bytes
           &&bytes("binaryBytes")<=limits.maximum_binary_bytes;
       assert_eq!(accepted,row["accepted"].as_bool().unwrap(),"{}",row["name"]);
   }
}

#[test]
fn archive_history_record_bound_is_derived_from_the_byte_ceiling(){
   let law:serde_json::Value=serde_json::from_str(include_str!("../../🧫️fixtures/📚️history-records/🔣️.json")).unwrap();
   let number=|key:&str|law[key].as_u64().unwrap() as u32;
   assert_eq!(DOCUMENT_ARCHIVE_HISTORY_LIMITS.file_bytes,number("archiveMaximumBytes"));
   assert_eq!(HISTORY_MINIMUM_FRAME_BYTES,number("minimumFrameBytes"));
   assert_eq!(DOCUMENT_ARCHIVE_HISTORY_LIMITS.records,number("maximumRecords"));
   for row in law["cases"].as_array().unwrap(){
       assert_eq!(row["records"].as_u64().unwrap()<=u64::from(DOCUMENT_ARCHIVE_HISTORY_LIMITS.records),row["accepted"].as_bool().unwrap(),"{}",row["name"]);
   }
}
