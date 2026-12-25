//! 📤️ Byte limits for the schema-owned segmented-download wire contract.

pub const SEGMENTED_DOWNLOAD_CHUNK_BYTES: usize = 4_096;
pub const SEGMENTED_DOWNLOAD_MAXIMUM_TOTAL_BYTES: usize = 805_306_368;

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
