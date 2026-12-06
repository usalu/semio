//! 🧿️ Companion tests of the reactor turn: the quiet slice contract and the original publication receipt collection.
//!
//! 🧭️ The tests are mounted unchanged from the production tree and reach the production crate through its public API only.
#![cfg(test)]

#[path = "../.."]
pub mod quiet_slice {
    use semio_plugin_reactor_turn::*;

    #[path = "⏱️quiet-slice-turn/🧪️tests/🦀️.rs"]
    mod tests;
}

#[path = "../.."]
pub mod publication_receipts {
    use semio_plugin_reactor_turn::*;

    #[path = "🎟️receipt/🧪️tests/🦀️.rs"]
    mod tests;
}
