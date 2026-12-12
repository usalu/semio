//! 🧵️ Retained borrowed Text cursors emit declared records, token text and nested frames one admitted turn at a time.
use semio_framework_dsl_record_emission::*;
use semio_framework_dsl_record_emission::{BorrowedRecordSpec as R,BorrowedShape as H,native_encoding::{FieldProjectionSource,FieldProjectionView as V}};
use semio_framework_value::{DslValue,Number,ValueError,ValueRefusalKind};
use semio_framework_value::native_encoding::NativeEncodeControl;

#[path="token.rs"]
pub mod token;
#[path="record.rs"]
pub mod record;
#[path="text-source.rs"]
pub mod text_source;
#[path="tree.rs"]
pub mod tree;
