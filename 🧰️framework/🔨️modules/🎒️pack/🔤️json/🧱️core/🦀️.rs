//! 🧾️ `pack_json` syntax core — an owned, spec-correct streaming JSON reader and writer.

use std::fmt;

pub use semio_framework_pack_json_canonical::{retained_alias, retained_alias_demand, retained_alias_work_demand, ArtifactCanonicalJsonText, ArtifactCanonicalOctetSource, ArtifactCanonicalJsonTextCursor, ArtifactCanonicalJsonTextStep, canonical_escape, canonical_escaped_byte, ArtifactCanonicalJsonNode, ArtifactCanonicalJsonScalarBytes, ArtifactCanonicalDecimalI64, ArtifactCanonicalDecimalU64, ArtifactCanonicalHexWordArray, ArtifactCanonicalHexWordF32, ArtifactCanonicalHexWordList, ArtifactCanonicalOctets, ArtifactCanonicalPagedOctets, ArtifactCanonicalJsonTree, ArtifactCanonicalJsonTreeCursor, ArtifactCanonicalJsonTreeStep, ArtifactCanonicalJsonTreeWireCursor, ArtifactCanonicalJsonTreeWireStep};

use semio_framework_value::{DslValue, FromValue, ValueError, ValueRefusalKind};
pub use semio_framework_value::ToValue;

#[path = "../🧩️members/🦀️.rs"]
mod members;
pub use members::JsonMemberPolicy;

#[path = "../🚨️json-error/🦀️.rs"]
mod json_error;
pub use json_error::*;

#[path = "../🔢️number/🦀️.rs"]
mod number;
pub use number::*;

#[path = "../🧱️object-and-value/🦀️.rs"]
mod object_and_value;
pub use object_and_value::*;

#[path = "../🌉️dsl-value-bridge/🦀️.rs"]
mod dsl_value_bridge;
pub use dsl_value_bridge::*;

#[path = "../🔤️lexer/🦀️.rs"]
mod lexer;
pub use lexer::*;

#[path = "../📥️decode/🔢️u32/🦀️.rs"]
mod u32_array;
pub use u32_array::{JsonNumberArraySpan, JsonU32ArrayCursor};

#[path = "../🧮️parser-and-grammar-cursor/🦀️.rs"]
mod parser_and_grammar_cursor;
pub use parser_and_grammar_cursor::*;

#[path = "../✍️text-writer/🦀️.rs"]
mod text_writer;
pub use text_writer::*;

use semio_framework_pack_json_float::{write_float_to,write_float32_to, ScalarText};

#[path = "../🎛️controlled-and-borrowed-bridge/🦀️.rs"]
mod controlled_and_borrowed_bridge;
pub use controlled_and_borrowed_bridge::*;

#[path = "../📥️decode/🫳️borrowed/🦀️.rs"]
mod borrowed_read_source;
pub use borrowed_read_source::{JsonBorrowedParseCursor,JsonBorrowedDslCursor,JsonParsedValue,JsonReadLimits,JsonSourceCursor,JsonStringTokenCursor,JsonStringTokenStep};
#[path="../📥️decode/🧵️operation/🦀️.rs"]
mod original_read_operation;
pub use original_read_operation::{JsonReadOperation,JsonReadPolicy};

pub use semio_framework_pack_json_paid_source::{JsonPaidReadWindow, JsonReadSource};

use semio_framework_value::{RetirementDemand,retained_clone::{RetainedCloneGrant,RetainedCloneProgress}};
