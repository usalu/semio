//! 🥣️ Companion tests of `semio-framework-pack-record-encode-cursor`: companion tests of the borrowed pack encode cursor: cursor, paged-text rig and document laws.
#![cfg(test)]

pub use semio_framework_pack_record_encode_cursor::*;

#[path = "."]
mod w_tests {
    use semio_framework_value::{Number, ValueError, ValueRefusalKind};
    use std::cmp::Ordering;
    use std::mem::size_of;
    use std::task::Poll;
    use semio_framework_pack_record_schema::{ELEM_BOOL, ELEM_ENUM, ELEM_F64, ELEM_FALLBACK, ELEM_INT, ELEM_STR, ELEM_UINT, TAG_ABSENT, TAG_BLOCK, TAG_BYTES, TAG_BYTES_CHUNKED, TAG_ENUM, TAG_EXPR, TAG_F64, TAG_FALSE, TAG_INT, TAG_LIST, TAG_MAP, TAG_NULL, TAG_PACKED_F64, TAG_PACKED_VARINT, TAG_RECORD, TAG_STATEMENTS, TAG_STR, TAG_STR_INLINE, TAG_TABLE_SOA, TAG_TRUE, TAG_TUPLE, TAG_UINT, TAG_VALUE, TAG_WIRE};
    use semio_framework_value::{DslValue, native_encoding::NativeEncodeControl};
    use semio_framework_dsl_record::{BorrowedRecordSpec, BorrowedShape as B};
    use semio_framework_dsl_record::native_encoding::{FieldProjectionSource, FieldProjectionView as V};
    use semio_framework_dsl_record::native_encoding::RetainedExpressionCursor;
    use semio_framework_value::retained_clone::{RetainedAllocationEffect, RetainedCloneGrant, RetainedCloneProgress};
    use semio_framework_value_persistent::list::PagedList;
    use semio_framework_value_paged_text::paged_text::{TextReadCursor, TextReadView};
    use semio_framework_value_testing_allocator as _;
    use borrowed_document::{BorrowedPackDocumentCursor, BorrowedPackDocumentFailure, BorrowedPackDocumentProgress};
    use owned_wire::{OwnedProjectedPackWireCursor, OwnedProjectedPackWireReady, OwnedProjectedPackWireStep};
    #[path = "../🦀️.rs"]
    mod tests;
}
#[path = "."]
mod w_borrowed_document_tests {
    pub use semio_framework_pack_record_encode_cursor::borrowed_document::*;
    use semio_framework_pack_record_encode_cursor::{BorrowedProjectedPackCursor,BorrowedPackSection};
    use semio_framework_pack_record_preflight::BorrowedSchemaHashCursor;
    use semio_framework_replication_codec::{RetainedDeflateEncoder,Crc32cCursor};
    use semio_framework_pack_format::retained_encoding::{self as grammar,RetainedCanonicalLayout,RetainedChunkEntry};
    use semio_framework_dsl_record::{BorrowedRecordSpec,native_encoding::FieldProjectionSource};
    use semio_framework_value::{RetainedAllocationEffect,RetainedCloneGrant,RetainedCloneProgress,RetainedCloneStep,RetirementDemand,ValueError,ValueRefusalKind,retirement::RetireOwned};
    use semio_framework_value_persistent::{list::PagedList, list::PagedListError, list::{PagedListReleaseFailure,PagedListReleaseOutcome,PagedListReservationFailure,PagedListReservationOutcome}};
    use semio_framework_pack_record_encode_cursor::{reserve_list as reserve,release_list as release};
    #[path = "../../../🎒️document/⏳️cursor/🧪️tests/🦀️.rs"]
    mod tests;
}
