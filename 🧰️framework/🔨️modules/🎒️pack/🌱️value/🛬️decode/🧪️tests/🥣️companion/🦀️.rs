//! 🥣️ Companion tests of `semio-framework-pack-record-retained`: companion tests of the pack record retained decoder: record receiving, storage and source laws.
#![cfg(test)]

pub use semio_framework_pack_record_retained::*;

#[path = "."]
mod w_tests {
    use semio_framework_value::{DslValue, Number, ValueError, ValueRefusalKind};
    use semio_framework_pack_error::PackRefusal;
    use semio_framework_dsl_record::{FieldValue, RecordValue, WireNode};
    use semio_framework_replication_codec::PackLimits;
    use semio_framework_pack_record_schema::{ELEM_BOOL, ELEM_ENUM, ELEM_F64, ELEM_FALLBACK, ELEM_INT, ELEM_STR, ELEM_UINT, TAG_ABSENT, TAG_BLOCK, TAG_BYTES, TAG_BYTES_CHUNKED, TAG_ENUM, TAG_EXPR, TAG_F64, TAG_FALSE, TAG_INT, TAG_LIST, TAG_MAP, TAG_NULL, TAG_PACKED_F64, TAG_PACKED_VARINT, TAG_RECORD, TAG_STATEMENTS, TAG_STR, TAG_STR_INLINE, TAG_TABLE_SOA, TAG_TRUE, TAG_TUPLE, TAG_UINT, TAG_VALUE, TAG_WIRE};
    use semio_framework_value_testing_allocator as _;
    use original_record_source::{RetainedRecordBodySourceDecode,RetainedRecordBodyReadLimits,RetainedRecordBodySourceStep};
    use driver::{RetainedValueDriver,retained_pack_close_progress};
    use document::{RetainedDocumentDriver,INTRINSIC_SCHEMA_GRAPH};
    use original_record_receiving::RetainedRecordReceiving;
    use value_tokens_and_parsers::*;
    use value_cursor::*;
    use record_body_cursor::*;
    #[path = "../🔬️unit/🦀️.rs"]
    mod tests;
}
#[path = "."]
mod w_original_record_receiving_tests {
    pub use semio_framework_pack_record_retained::original_record_receiving::*;
    use semio_framework_dsl_record::{BorrowedRecordSpec,BorrowedShape,RecordFields};
    use semio_framework_value::{DslValue, Number, RetainedCloneGrant, RetainedCloneProgress, RetainedCloneStep, RetirementDemand, ValueError, ValueRefusalKind, retirement::controlled::ControlledRetirement};
    use semio_framework_value_native_owned::native_decoding::{NativeDecodeControl,OriginalReceivingPrimary};
    use semio_framework_value::{RetainedAllocationEffect,RetainedWorkOutcome};
    use std::mem::{ManuallyDrop,size_of};
    use semio_framework_replication_wire_core::{RetainedWireByteSource,OriginalWireSourceIdentity};
    use semio_framework_pack_record_retained::{RetainedDocumentDriver,RetainedValueDriver};
    use document_cursor::RecordCursor;
    #[path = "../../🫴️receiving/🧪️tests/🦀️.rs"]
    mod tests;
}
#[path = "."]
mod w_original_storage_tests {
    use semio_framework_value::{DslValue, Number, ValueError, ValueRefusalKind};
    use semio_framework_pack_error::PackRefusal;
    use semio_framework_dsl_record::{FieldValue, RecordValue, WireNode};
    use semio_framework_replication_codec::PackLimits;
    use semio_framework_pack_record_schema::{ELEM_BOOL, ELEM_ENUM, ELEM_F64, ELEM_FALLBACK, ELEM_INT, ELEM_STR, ELEM_UINT, TAG_ABSENT, TAG_BLOCK, TAG_BYTES, TAG_BYTES_CHUNKED, TAG_ENUM, TAG_EXPR, TAG_F64, TAG_FALSE, TAG_INT, TAG_LIST, TAG_MAP, TAG_NULL, TAG_PACKED_F64, TAG_PACKED_VARINT, TAG_RECORD, TAG_STATEMENTS, TAG_STR, TAG_STR_INLINE, TAG_TABLE_SOA, TAG_TRUE, TAG_TUPLE, TAG_UINT, TAG_VALUE, TAG_WIRE};
    use semio_framework_value_testing_allocator as _;
    use original_record_source::{RetainedRecordBodySourceDecode,RetainedRecordBodyReadLimits,RetainedRecordBodySourceStep};
    use driver::{RetainedValueDriver,retained_pack_close_progress};
    use document::{RetainedDocumentDriver,INTRINSIC_SCHEMA_GRAPH};
    use original_record_receiving::RetainedRecordReceiving;
    use value_tokens_and_parsers::*;
    use value_cursor::*;
    use record_body_cursor::*;
    #[path = "../../../🎟️storage/🧪️tests/🦀️.rs"]
    mod original_storage_tests;
}
#[path = "."]
mod w_original_record_source_tests {
    pub use semio_framework_pack_record_retained::original_record_source::*;
    use semio_framework_replication_codec::PackLimits;
    use semio_framework_replication_wire_core::{RetainedWireByteSource,OriginalWireSourceIdentity};
    use semio_framework_pack_error::PackRefusal;
    use semio_framework_value::{RetainedCloneGrant,RetainedCloneProgress,RetirementDemand,ValueRefusalKind};
    use std::mem::ManuallyDrop;
    #[path = "../../📖️source/🧪️tests/🦀️.rs"]
    mod tests;
}
