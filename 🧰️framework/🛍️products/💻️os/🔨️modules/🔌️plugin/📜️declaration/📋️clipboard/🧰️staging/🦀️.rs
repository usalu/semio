//! 🧰️ Source-funded clipboard output and refusal ownership.
#[path = "📦️effect/🦀️.rs"]
pub mod effect;
#[path = "🛑️fault/🦀️.rs"]
pub mod fault;
#[path = "🧱️metadata/🦀️.rs"]
pub mod metadata;

pub use effect::ClipboardEffectStage;
pub use fault::ClipboardFaultStage;
pub use metadata::ClipboardMetadataText;
