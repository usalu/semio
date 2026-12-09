//! 🪣️ Counts, per folded directory, the live local entries below it in two hashed arrays of `FoldedDirectories` of the replica schema (the count of a directory is the smaller of its two slots, so a collision can only raise it); twin of `FoldedDirectoriesV1`.
//! @see ../../🧬️schema/🔣️.json

use crate::path::Book;
use semio_framework_replica_boundary::fold::fold_name;
use serde_json::Value;
use std::sync::LazyLock;

static SLOT_BITS: LazyLock<u32> = LazyLock::new(|| serde_json::from_str::<Value>(include_str!("../../🧬️schema/🔣️.json")).expect("replica schema")["definitions"]["FoldedDirectories"]["const"]["slotBits"].as_u64().expect("slotBits") as u32);

/// 🪣️ The folded directory counters.
#[derive(Default)]
pub struct FoldedDirectories { slots: Vec<i32>, pub ready: bool }

fn mix(first: &mut u32, second: &mut u32, unit: u32) { *first = (*first ^ unit).wrapping_mul(16777619); *second = (*second ^ unit).wrapping_mul(0x85eb_ca6b); }

impl FoldedDirectories {
    fn mask() -> usize { (1usize << *SLOT_BITS) - 1 }

    /// 🏁️ Allocates the arrays and starts counting.
    pub fn begin(&mut self) { self.slots = vec![0; 2 << *SLOT_BITS]; self.ready = true; }

    /// 🔢️ How many live entries lie below the directory whose folded name is `key`, or more on a collision.
    pub fn count(&self, key: &str) -> i32 {
        let (mut first, mut second) = (2166136261u32, 0x9e37_79b9u32);
        for unit in key.encode_utf16() { mix(&mut first, &mut second, u32::from(unit)); }
        let mask = Self::mask();
        self.slots[first as usize & mask].min(self.slots[mask + 1 + (second as usize & mask)])
    }

    /// ➕️ Counts one entry with the folded name `key` into every directory above it (`step` 1) or takes it out again (`step` -1).
    pub fn note(&mut self, key: &str, step: i32) {
        if !self.ready { return; }
        let (mut first, mut second, mask) = (2166136261u32, 0x9e37_79b9u32, Self::mask());
        for (index, unit) in key.encode_utf16().enumerate() {
            if unit == 47 && index > 0 { self.slots[first as usize & mask] += step; self.slots[mask + 1 + (second as usize & mask)] += step; }
            mix(&mut first, &mut second, u32::from(unit));
        }
    }

    /// ➕️ Counts the path of `id` like `note` does with its folded name.
    pub fn note_id(&mut self, book: &Book, id: u32, step: i32) {
        if !self.ready { return; }
        let name = book.name(id);
        let key = if name.is_ascii() { name.to_ascii_lowercase() } else { fold_name(&name) };
        self.note(&key, step);
    }

    /// 🧹️ Drops the arrays; the next question counts afresh.
    pub fn reset(&mut self) { self.slots = Vec::new(); self.ready = false; }
}
