//! 🎟️ Public admission of original document archives.

use semio_plugin_document_media::OriginalDocumentArchiveAdmission;
use semio_os_kernel as protocol;
use semio_framework_job::{OriginalJobFixtureCaller,OperationId,Generation};
use semio_framework_value::{RetainedCloneGrant,ValueError,ValueRefusalKind};
fn clock()->Option<u64>{Some(1000)}
#[test]
fn borrowed_archive_keeps_its_actual_donor_on_denial_foreign_source_cancel_and_failed_transfer(){
 let grant=RetainedCloneGrant{maximum_items:10000,maximum_copy_bytes:65536,maximum_capacity_bytes:1<<20,maximum_release_bytes:1<<20,maximum_depth:64};
 let mut caller=OriginalJobFixtureCaller::admit(OperationId(9801),Generation(1),grant,clock,1000000,1000000);let mut donor=protocol::DocumentArchivePack{parent_pack:vec![1],parent_spr:vec![2],members:Vec::new()};let mut cursor=OriginalDocumentArchiveAdmission::empty();
 let denied=RetainedCloneGrant{maximum_copy_bytes:0,..grant};assert!(!caller.turn(denied,|cx|cursor.validate_step(17,&mut donor,cx)).unwrap());assert_eq!(caller.receipt(),Default::default());assert_eq!(donor.parent_pack,[1]);assert_eq!(donor.parent_spr,[2]);
 let mut ready=false;for _ in 0..32{ready=caller.turn(grant,|cx|cursor.validate_step(17,&mut donor,cx)).unwrap();if ready{break}}assert!(ready);assert_eq!(donor.parent_pack,[1]);assert_eq!(donor.parent_spr,[2]);
 let mut foreign=OriginalJobFixtureCaller::admit(OperationId(9801),Generation(1),grant,clock,1000000,1000000);assert!(foreign.turn(grant,|cx|cursor.validate_step(17,&mut donor,cx)).is_err());assert_eq!(foreign.receipt(),Default::default());foreign.fund_closure(65536,0);foreign.retire(grant);
 assert!(caller.turn(grant,|cx|cursor.transfer_step(cx,|_|Err(ValueError::literal(ValueRefusalKind::WorkLimit,"retained recipient refused").into()))).is_err());assert!(!cursor.completed());assert_eq!(donor.parent_pack,[1]);assert_eq!(donor.parent_spr,[2]);
 caller.cancel().cancel_now();assert!(caller.turn(grant,|cx|cursor.validate_step(17,&mut donor,cx)).is_err());assert!(!cursor.completed());assert_eq!(donor.parent_pack,[1]);caller.fund_closure(65536,0);caller.retire(grant);
}
#[test]
fn actual_source_validation_matches_the_portable_ordinal_corpus_without_payload_allocation(){
 let law:serde_json::Value=serde_json::from_str(include_str!("../../🗄️document-archive-load/admission.json")).unwrap();let grant=RetainedCloneGrant{maximum_items:10000,maximum_copy_bytes:65536,maximum_capacity_bytes:1<<20,maximum_release_bytes:1<<20,maximum_depth:64};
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
 let law:serde_json::Value=serde_json::from_str(include_str!("../../🗄️document-archive-load/admission.json")).unwrap();let grant=RetainedCloneGrant{maximum_items:10000,maximum_copy_bytes:65536,maximum_capacity_bytes:1<<20,maximum_release_bytes:1<<20,maximum_depth:64};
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
fn paged_member_extent_admission_matches_the_shared_boundary() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../📡️spr/🧵️channel/📦️archive/🧪️tests/🧫️fixtures/📏️member-bytes.json")).unwrap();
    let grant = RetainedCloneGrant { maximum_items: 10_000, maximum_copy_bytes: 65_536, maximum_capacity_bytes: 1 << 20, maximum_release_bytes: 1 << 20, maximum_depth: 64 };
    for case in fixture["cases"].as_array().unwrap() {
        let bytes = case["bytes"].as_u64().unwrap() as usize;
        let allowed = case["allowed"].as_bool().unwrap();
        let reference = protocol::DocumentArchiveArtifactRef { artifact_id: "drawing".into(), artifact_kind: "cad".into(), standard: "1".into(), subset: "shape".into() };
        let member = protocol::OwnedDocumentMemberPackEntry {
            ordinal: 0,
            reference: reference.clone(),
            owner: protocol::DocumentArchiveOwnerRef { parent: reference, slot: "drawing".into(), child_id: "shape".into() },
            envelope_pack: vec![0; bytes],
        };
        let mut archive = protocol::DocumentArchivePack { members: vec![member], ..Default::default() };
        let mut pages = protocol::channel::archive_ingress::DocumentArchiveParentPages {
            pack: semio_framework_value::paged::PagedBytes::try_from_slice(&[1]).unwrap(),
            spr: semio_framework_value::paged::PagedBytes::try_from_slice(&[2]).unwrap(),
        };
        let mut caller = OriginalJobFixtureCaller::admit(OperationId(9804), Generation(1), grant, clock, 1_000_000, 1_000_000);
        let mut cursor = OriginalDocumentArchiveAdmission::empty();
        let mut accepted = None;
        for _ in 0..32 {
            let (step, heap) = semio_framework_trace::observe_heap_allocations_on_this_thread(|| {
                caller.turn(grant, |cx| cursor.validate_paged_step(20, &mut pages, &mut archive, cx))
            });
            assert_eq!(heap.released_bytes, 0);
            if step.is_ok() {
                assert_eq!(heap.requested_bytes, 0, "validating {bytes} bytes must not allocate the payload");
            }
            match step {
                Ok(false) => continue,
                Ok(true) => accepted = Some(true),
                Err(_) => accepted = Some(false),
            }
            break;
        }
        assert_eq!(accepted, Some(allowed), "{bytes} bytes");
        assert_eq!(archive.members[0].envelope_pack.len(), bytes);
        caller.fund_closure(65_536, 0);
        caller.retire(grant);
    }
}
