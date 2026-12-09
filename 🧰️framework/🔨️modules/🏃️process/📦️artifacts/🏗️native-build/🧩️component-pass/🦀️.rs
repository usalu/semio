//! 🧩️ The cargo component pass of the native build: the arguments of one pass, the reading of its Cargo messages, the classification of a warden cancellation, the storage gate decisions and the `ComponentPass` that runs one Cargo pass through a launcher port (the `repo cargo` session in production, so admission, capacity and the warden stay the session's own).
//! @see 🧬️schema/🔣️.json
//! @see 🧪️tests/🧫️fixtures/🔣️rust-pass.json (vectors recorded from the TypeScript component pass)

#[path = "🧾️messages/🦀️.rs"]
pub mod messages;
#[path = "../🧯️warden-retry/🦀️.rs"]
pub mod warden;
#[path = "💾️storage-gate/🦀️.rs"]
pub mod storage;
#[path = "🏃️cargo-pass/🦀️.rs"]
pub mod cargo_pass;

pub use semio_plugin_build_driver_stages::{Json, Refusal, Stop, Text};

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
