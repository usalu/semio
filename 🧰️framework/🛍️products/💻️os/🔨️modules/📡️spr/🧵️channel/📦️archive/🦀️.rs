//! 📦 Document archive contract of the app channel: the flat recursive-document schema, and its controlled decoding, split from `semio-os-channel` along the archive domain.

#[path = "🧬️schema/🦀️.rs"]
pub mod archive_schema;
#[path = "🛬️decode/🦀️.rs"]
pub mod archive_decoding;
#[path = "🧭️reopen-route/🦀️.rs"]
pub mod archive_reopen_route;
#[cfg(test)]
#[path="../../../🏪️store/📜️space-history/🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🪙️close/🦀️.rs"]
pub(crate) mod original_close;
#[cfg(test)]
use semio_framework_value_testing_allocator as _;

#[path = "📋️load-status/🦀️.rs"]
pub mod load_status;
#[path = "../🪓️chunked-read/🦀️.rs"]
pub mod chunked_read;

#[path = "📦️portable/🦀️.rs"]
pub mod portable;

#[path = "📜️replay-coverage-wire/🦀️.rs"]
pub mod replay_coverage_wire;

#[path = "📂️wire-records/🦀️.rs"]
pub mod wire_records;
