//! 🧮️ The incremental manifest digest of the shared files, twin of the term functions of `🩺️attest`: a term is the sha256 of `path\0operation\0value`, the digest is the XOR of all terms (its own inverse), and 256 buckets by path keep the first two bytes of each term.
//! @see ../../../🩺️attest/🟦️.ts

use semio_framework_hash::{hex_lower, Sha256};
use semio_framework_replica_boundary::normalize::nfc;

/// 🪣️ The number of buckets a digest is split into by path.
pub const BUCKETS: usize = 256;
const WIDTH: usize = 2;

/// 🧱️ The 32-byte term of one shared path, or `None` for a delete or a realm path, which contribute nothing.
pub fn manifest_term(path: &str, operation: &str, value: &str) -> Option<[u8; 32]> {
    if operation == "delete" || crate::path::index_realm(path) { return None; }
    let mut hash = Sha256::new();
    for part in [path.as_bytes(), b"\0", operation.as_bytes(), b"\0", value.as_bytes()] { hash.update(part); }
    Some(hash.finalize())
}

/// ✖️ Folds a term into a running digest; adding and removing use the same call.
pub fn fold_term(digest: &mut [u8; 32], term: &[u8; 32]) { for (byte, other) in digest.iter_mut().zip(term) { *byte ^= other; } }

/// 🔤️ Spells a running digest as lower-case hex.
pub fn digest_hex(digest: &[u8; 32]) -> String { hex_lower(digest) }

/// 🪣️ The bucket of a path: the low eight bits of the FNV-1a hash over the UTF-8 bytes of the NFC spelling.
pub fn bucket_of(path: &str) -> usize { (crate::path::fnv(nfc(path).as_bytes()) as usize) & (BUCKETS - 1) }

/// 🆕 Creates empty buckets.
pub fn empty_buckets() -> Vec<u8> { vec![0; BUCKETS * WIDTH] }

/// ✖️ Folds the first two bytes of a term into the bucket of its path.
pub fn fold_bucket(buckets: &mut [u8], bucket: usize, term: &[u8; 32]) { for index in 0..WIDTH { buckets[bucket * WIDTH + index] ^= term[index]; } }

/// 🔤️ Spells buckets as lower-case hex.
pub fn buckets_hex(buckets: &[u8]) -> String { hex_lower(buckets) }
