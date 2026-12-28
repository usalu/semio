//! 🥣️ The receiving quote laws, compiled beside the quote alone because the library test target of typed operations has no room for them.
#![cfg(test)]

use semio_framework_value::retained_clone::RetainedCloneGrant;

#[path = "../../📥️staging/🪆️child-group/🎟️receiving-quote/🦀️.rs"]
mod receiving_quote;
use receiving_quote::child_publication_receiving_quote;

#[path = "../../📥️staging/🪆️child-group/🧪️tests/🦀️.rs"]
mod tests;
