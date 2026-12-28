//! 🔑️ Hash tables for small keys of the drawing itself: fast and the same in every run, without protection against chosen keys.

use std::collections::{HashMap, HashSet};
use std::hash::{BuildHasherDefault, Hasher};

const FACTOR: u64 = 0xf135_7aea_2e62_a9c5;

/// 🗺️ A map over small drawing keys.
pub type Map<K, V> = HashMap<K, V, BuildHasherDefault<Mixer>>;
/// 🧺️ A set over small drawing keys.
pub type Set<K> = HashSet<K, BuildHasherDefault<Mixer>>;

/// 🌀️ Multiplies every word into one state, see https://en.wikipedia.org/wiki/Hash_function#Multiplicative_hashing.
#[derive(Default)]
pub struct Mixer(u64);

impl Hasher for Mixer {
    fn write(&mut self, bytes: &[u8]) {
        for chunk in bytes.chunks(8) {
            let mut word = [0; 8];
            word[..chunk.len()].copy_from_slice(chunk);
            self.write_u64(u64::from_ne_bytes(word));
        }
    }

    fn write_u8(&mut self, value: u8) {
        self.write_u64(u64::from(value));
    }

    fn write_u32(&mut self, value: u32) {
        self.write_u64(u64::from(value));
    }

    fn write_u64(&mut self, value: u64) {
        self.0 = self.0.wrapping_add(value).wrapping_mul(FACTOR);
    }

    fn write_i64(&mut self, value: i64) {
        self.write_u64(value as u64);
    }

    fn write_usize(&mut self, value: usize) {
        self.write_u64(value as u64);
    }

    fn finish(&self) -> u64 {
        self.0.rotate_left(26)
    }
}
