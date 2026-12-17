//! 🎟️ Bounded fallible backing for primitive lanes spanning a retained scene's layers.

use std::mem::size_of;

#[derive(Clone, Copy)]
pub(super) struct PrimitiveBacking {
    remaining: usize,
}

impl PrimitiveBacking {
    pub fn new(bytes: usize) -> Self {
        Self { remaining: bytes }
    }

    /// 📈 Reserves an amortized extent within the physical budget and falls back to the exact need.
    pub fn reserve<T>(&mut self, values: &mut Vec<T>, count: usize) -> bool {
        let Some(required) = values.len().checked_add(count) else { return false };
        let current = values.capacity();
        if required <= current {
            return true;
        }
        let unit = size_of::<T>();
        let maximum = current.saturating_add(self.remaining / unit);
        if required > maximum {
            return false;
        }
        let target = required.max(current.saturating_mul(2)).min(maximum);
        if values.try_reserve_exact(target - values.len()).is_err() {
            return false;
        }
        self.charge(values.capacity().saturating_sub(current).saturating_mul(unit))
    }

    /// 🔑 Copies a raster key only when its byte allocation fits the same budget.
    pub fn copy_key(&mut self, key: &str) -> Option<String> {
        if key.len() > self.remaining {
            return None;
        }
        let mut owned = String::new();
        owned.try_reserve_exact(key.len()).ok()?;
        if !self.charge(owned.capacity()) {
            return None;
        }
        owned.push_str(key);
        Some(owned)
    }

    pub fn charge(&mut self, bytes: usize) -> bool {
        let Some(remaining) = self.remaining.checked_sub(bytes) else {
            return false;
        };
        self.remaining = remaining;
        true
    }
}
