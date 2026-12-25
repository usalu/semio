//! 🚰️ Water volume of the ledger: one `f64` per month directly after the energy book.

use super::*;

pub const WATER_BYTES: usize = 12 * 8;

impl Ledger {
    /// 🚰️ Books water drawn in the open hour, zone multipliers already applied.
    pub fn book_water(&mut self, volume_m3: f64) {
        if self.hours_filled() >= self.hours || self.month == 0 {
            return;
        }
        let offset = self.offsets.book + BOOK_BYTES + usize::from(self.month - 1) * 8;
        self.add_f64(offset, volume_m3);
    }
}

/// 💧️ Monthly water volumes of an image, zero for anything that is not a ledger.
pub fn water_monthly_m3(image: &[u8]) -> [f64; 12] {
    let book = image.get(BOOK_OFFSET_AT..BOOK_OFFSET_AT + 4).and_then(|word| word.try_into().ok()).map_or(0, |word| u32::from_le_bytes(word) as usize);
    let mut months = [0.0; 12];
    if let Some(block) = image.get(book + BOOK_BYTES..book + BOOK_BYTES + WATER_BYTES) {
        if image.starts_with(&LEDGER_MAGIC) && book >= LEDGER_HEADER_BYTES {
            for (month, bytes) in months.iter_mut().zip(block.chunks_exact(8)) {
                *month = f64::from_le_bytes(bytes.try_into().unwrap_or_default());
            }
        }
    }
    months
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
