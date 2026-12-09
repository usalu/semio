//! 🪶️ The bytes a backing file may allocate.

/// 📐️ Reports the bytes a backing file may allocate, which is its declared extent: the physical identity pinned by receipts, equal to the former block count when the backing was preallocated and stable while a sparse backing grows.
pub fn backing_allocated_bytes(declared_size: u64) -> u64 { declared_size }

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
