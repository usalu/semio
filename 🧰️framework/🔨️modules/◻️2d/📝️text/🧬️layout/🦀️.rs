//! 🧬️ Shared preview layout and source typography.
#[path = "📐️core.rs"]
mod core;
#[path = "🧾️metadata.rs"]
mod metadata;
pub use core::{DrawingTextAffine, DrawingTextFamily, DrawingTextLayout};
pub use metadata::{DrawingNamedFamily, DrawingSourceTextMetadata, DrawingSourceTextSize};

#[cfg(test)]
#[path = "🧪️tests/metadata.rs"]
mod tests;
