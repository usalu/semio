//! 🧩️ Canonical VP8L Huffman owner and shared bit/retirement primitives.
#[path = "../../🦀️.rs"]
pub mod huffman;
pub use huffman::*;
#[path = "../../../♻️retire-one/🦀️.rs"]
pub mod retire_one;
/// 🔎️ Reads one least-significant-first bit from the original payload.
pub fn source_bit(payload: &[u8], position: usize) -> Option<bool> {
    payload.get(position / 8).map(|value| ((value >> (position % 8)) & 1) != 0)
}
