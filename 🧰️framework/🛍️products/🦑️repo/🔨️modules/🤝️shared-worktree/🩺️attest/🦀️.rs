//! 🩺️ What a machine of a shared-worktree fleet attests about itself and how the fleet is judged: the digest of the code, the attestation and retirement records of the store, the gaps between cuts, the fleet verdict and the attester of the daemon. Twin of `🟦️.ts`; both play `🧪️tests/🧫️fixtures/🔣️.json`.
//! @see ./🧬️schema/🔣️.json

#[path = "🩺️attester/🦀️.rs"]
pub mod attester;
#[path = "🧬️code/🦀️.rs"]
pub mod code;
#[path = "🕳️gap/🦀️.rs"]
pub mod gap;
#[path = "⚖️fleet/🦀️.rs"]
pub mod fleet;
#[path = "📮️record/🦀️.rs"]
pub mod record;
#[path = "🔤️text/🦀️.rs"]
pub(crate) mod text;

use semio_framework_replica_book::terms::{bucket_of, buckets_hex, empty_buckets, fold_bucket, fold_term, manifest_term, digest_hex, BUCKETS};
use semio_framework_hash::{hex_lower, Sha256};

/// 🧮️ The manifest digest and the number of terms of entries `(path, operation, value)`, from scratch.
pub fn recompute_manifest<'a>(terms: impl IntoIterator<Item = (&'a str, &'a str, &'a str)>) -> (String, u64) {
    let (mut digest, mut files) = ([0u8; 32], 0);
    for (path, operation, value) in terms { if let Some(term) = manifest_term(path, operation, value) { fold_term(&mut digest, &term); files += 1; } }
    (digest_hex(&digest), files)
}

/// 🧮️ The buckets of the manifest terms, from scratch, as 1024 hex characters.
pub fn recompute_buckets<'a>(terms: impl IntoIterator<Item = (&'a str, &'a str, &'a str)>) -> String {
    let mut buckets = empty_buckets();
    for (path, operation, value) in terms { if let Some(term) = manifest_term(path, operation, value) { fold_bucket(&mut buckets, bucket_of(path), &term); } }
    buckets_hex(&buckets)
}

/// 🪟️ The buckets of the lines of a working-tree view (`XY path`, bucket by the path after the third character, term = sha256 of the line).
pub fn view_buckets(lines: &[String]) -> String {
    let mut buckets = empty_buckets();
    for line in lines {
        let mut hash = Sha256::new();
        hash.update(line.as_bytes());
        let path: String = line.chars().skip(3).collect();
        fold_bucket(&mut buckets, bucket_of(&path), &hash.finalize());
    }
    buckets_hex(&buckets)
}

/// 🎭️ Spells a set of buckets as a 256-bit mask in 64 hex characters (bit i is bucket i).
pub fn bucket_mask(buckets: impl IntoIterator<Item = usize>) -> String {
    let mut bytes = [0u8; BUCKETS / 8];
    for bucket in buckets { bytes[BUCKETS / 8 - 1 - bucket / 8] |= 1 << (bucket % 8); }
    hex_lower(&bytes)
}

/// 🎭️ The mask of every bucket: a view in which nothing can be compared.
pub fn every_bucket_mask() -> String { "f".repeat(BUCKETS / 4) }

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
