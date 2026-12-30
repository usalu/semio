# Archive public test linkage

The document-media integration manifest names public_document_contract at 🧪️tests/🚪️public/🦀️.rs. Its admission and intent paths referred to absent sibling files. The archive module already linked a reduced admission file containing only two history-bound laws.

The archive module now links the original five admission cases from 🗄️document-archive-load/🧪️tests/🎟️admission/🦀️.rs under document_archive_load::original_archive_admission_laws. This is a unit-test module because the donor-denial case checks the private cursor source; no public API was added. It covers denial, foreign source, cancellation and failed transfer, allocation-free actual and paged ordinal validation, history extent, and the history record bound. The existing JSON fixtures remain in their original locations.

The public integration root now links 🗄️document-archive-load/🧪️tests/🔀️intent/🦀️.rs as intent_laws, with imports from the public crate. Its ten portable text rows cover restore/merge routing, copy identities and destination generation fencing. No companion files were created or overwritten.

All referenced fixture paths were checked to exist. Separate narrow repo test-rust requests for the library and integration targets remained pending during repository preparation and machine capacity contention; they were cancelled without a result to avoid competing with release work. No execution result is claimed. A combined request was rejected before execution because it mixed library and integration targets. The old cached library binary predates these links and is not evidence that the restored cases run.

Suggested exact selectors (run separately):

    repo test-rust --no-merge -- semio-plugin-document-media::document_archive_load::original_archive_admission_laws::borrowed_archive_keeps_its_actual_donor_on_denial_foreign_source_cancel_and_failed_transfer semio-plugin-document-media::document_archive_load::original_archive_admission_laws::actual_source_validation_matches_the_portable_ordinal_corpus_without_payload_allocation semio-plugin-document-media::document_archive_load::original_archive_admission_laws::paged_source_matches_the_portable_ordinal_corpus_without_payload_allocation semio-plugin-document-media::document_archive_load::original_archive_admission_laws::archive_history_extent_matches_the_portable_transport_bound semio-plugin-document-media::document_archive_load::original_archive_admission_laws::archive_history_record_bound_is_derived_from_the_byte_ceiling
    repo test-rust --no-merge -- semio-plugin-document-media::public_document_contract::intent_laws::archive_intent_preserves_exact_copy_identity
