//! 📊️ Observes committed retained receipts and execution fuel per work category for the retained-work tests.
use super::*;

#[cfg(feature = "testkit")]
impl CoreInstanceOpening {
    /// 🏊️ Fills every free pool slot so the next returned frame must release its storage instead of recycling it.
    pub fn testkit_fill_pool(&mut self) {
        if let Some(core) = self.core.as_mut() {
            for class in 0..POOL_CLASSES {
                core.pool.locals[class].resize_with(POOL_LIMIT, || Vec::with_capacity(1 << class));
                core.pool.controls[class].resize_with(POOL_LIMIT, || Vec::with_capacity(1 << class));
                core.pool.types[class].resize_with(POOL_LIMIT, || Vec::with_capacity(1 << class));
            }
        }
    }
}

#[cfg(test)]
#[path = "🧪️observation/🦀️.rs"]
mod observation;
#[cfg(test)]
pub(crate) use observation::*;
