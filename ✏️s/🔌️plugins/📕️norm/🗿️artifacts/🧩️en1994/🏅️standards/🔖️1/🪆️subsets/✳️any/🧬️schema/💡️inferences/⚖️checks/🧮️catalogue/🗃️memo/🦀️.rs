//! 🗃️ Kept results of the expensive pure solutions of the catalogue (fire temperature fields, moment–curvature curves), keyed by exactly the numbers they depend on: an edit elsewhere in the document finds the solution again instead of repeating it. The number of kept results is fixed, so the memory stays bounded.

use semio_s_plugin_norm_compliance::{ndp_common, record_ndp_reads};
use std::collections::VecDeque;
use std::sync::{Mutex, PoisonError};

struct Kept<T> {
    key: Vec<u64>,
    value: T,
    reads: Vec<&'static str>,
}

/// 🗃️ At most `capacity` kept results, the least recently used one leaves first.
pub struct Memo<T> {
    capacity: usize,
    kept: Mutex<VecDeque<Kept<T>>>,
}

impl<T: Clone> Memo<T> {
    pub const fn new(capacity: usize) -> Self {
        Self { capacity, kept: Mutex::new(VecDeque::new()) }
    }

    /// 🔎️ The result for `key`, kept or solved now. The registry rows the solution read are logged either way, so a check cites the same rows whether its numbers were kept or not; every such row has equal numbers in both annexes.
    pub fn get(&self, key: &[f64], solve: impl FnOnce() -> T) -> T {
        let key: Vec<u64> = key.iter().map(|number| number.to_bits()).collect();
        let (value, reads) = self.find(&key).unwrap_or_else(|| {
            let (value, reads) = record_ndp_reads(solve);
            let mut kept = self.kept.lock().unwrap_or_else(PoisonError::into_inner);
            if kept.iter().all(|entry| entry.key != key) {
                if kept.len() >= self.capacity {
                    kept.pop_front();
                }
                kept.push_back(Kept { key, value: value.clone(), reads: reads.clone() });
            }
            (value, reads)
        });
        for id in reads {
            ndp_common(id);
        }
        value
    }

    fn find(&self, key: &[u64]) -> Option<(T, Vec<&'static str>)> {
        let mut kept = self.kept.lock().unwrap_or_else(PoisonError::into_inner);
        let at = kept.iter().position(|entry| entry.key == key)?;
        let entry = kept.remove(at)?;
        let found = (entry.value.clone(), entry.reads.clone());
        kept.push_back(entry);
        Some(found)
    }
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
