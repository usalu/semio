//! 🧬️ Shared preview layout and source typography.
#[path = "📐️core.rs"]
mod core;
#[path = "🧾️metadata.rs"]
mod metadata;
#[path = "🪆️binding.rs"]
mod binding;
pub use core::{DrawingTextAffine, DrawingTextFamily, DrawingTextLayout};
pub use metadata::{DrawingNamedFamily, DrawingSourceTextMetadata, DrawingSourceTextSize};

#[cfg(test)]
#[path = "🧪️tests/metadata.rs"]
mod tests;
