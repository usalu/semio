//! 🚫️ Every refusal of a store replacement becomes its own load fault.

use semio_os_kernel::MemberOpenDiagnostic;
use semio_plugin_document_media::ArtifactStoreReplacementRefusal;

/// 🧪️ A refused replacement ends its load with the localized `plugin.document-load.failed` fault naming the leg, a cancellation names none.
#[test]
fn a_refusal_ends_its_load_as_a_typed_fault_and_a_cancellation_does_not() {
    let rejected = ArtifactStoreReplacementRefusal::MemberOpenRejected { ordinal: 1, diagnostic: MemberOpenDiagnostic::Capacity };
    let fault = rejected.load_fault().expect("a rejected member ends the load");
    assert_eq!(fault.code.0.as_str(), semio_plugin_decl_app::DOCUMENT_LOAD_FAILED_CODE);
    assert!(fault.message.contains("members leg") && fault.message.contains("Capacity"), "{}", fault.message);
    assert!(ArtifactStoreReplacementRefusal::Cancelled.load_fault().is_none());
    assert!(ArtifactStoreReplacementRefusal::PublicationAuthorityRejected.load_fault().is_some());
}
