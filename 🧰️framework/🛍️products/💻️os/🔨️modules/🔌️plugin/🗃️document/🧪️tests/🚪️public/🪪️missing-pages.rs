//! 🪪️ Missing pages preserve the original member identity.
use semio_plugin_document_media::{PendingDocumentArchiveMember,ArtifactEnvelopeDecodeOperationHandle};
use semio_framework::kernel::ActorId;
use semio_os_kernel as protocol;

#[test]
fn missing_member_pages_preserve_the_exact_identity_owner_for_retirement(){
 let reference=||protocol::DocumentArchiveArtifactRef{artifact_id:"member-identity".repeat(16),artifact_kind:"kind".into(),standard:"standard".into(),subset:"subset".into()};
 let entry=protocol::OwnedDocumentMemberPackEntry{ordinal:0,reference:reference(),owner:protocol::DocumentArchiveOwnerRef{parent:reference(),slot:"slot".into(),child_id:"child".into()},envelope_pack:Vec::new()};
 let pointer=entry.reference.artifact_id.as_ptr();let capacity=entry.reference.artifact_id.capacity();
 let mut member=match PendingDocumentArchiveMember::new(entry) { Ok(member) => member, Err(_) => panic!("member page admission") };
 member.pages=None;
 let handle=ArtifactEnvelopeDecodeOperationHandle{operation:semio_framework_job::OperationId(1),generation:semio_framework_job::Generation(1)};
 assert!(member.take_ingress(handle,ActorId("actor".into()),None).is_err());
 let retained=member.entry.as_ref().expect("original entry remains owned");assert_eq!(retained.reference.artifact_id.as_ptr(),pointer);assert_eq!(retained.reference.artifact_id.capacity(),capacity);
 let entry=member.entry.take();drop(member);drop(entry);
}
