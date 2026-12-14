//! 🧾️ A single raster upload attempt shared by its source and presentation owners.

use std::sync::{Arc, atomic::{AtomicU8, Ordering}};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(u8)]
pub enum RasterUploadDisposition {
    Pending = 0,
    Presented = 1,
    Retry = 2,
}

struct Receipt {
    disposition: AtomicU8,
    wake: fn(),
}

/// 📥️ Observes exactly one upload attempt. A retry creates a new receipt.
pub struct RasterUploadReceipt(Arc<Receipt>);

/// 🎟️ Follows the exact upload until it is presented or withdrawn.
pub struct RasterUploadAttempt(Option<Arc<Receipt>>);

impl std::fmt::Debug for RasterUploadAttempt {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.debug_struct("RasterUploadAttempt").finish_non_exhaustive()
    }
}

impl PartialEq for RasterUploadAttempt {
    fn eq(&self, other: &Self) -> bool {
        match (&self.0, &other.0) {
            (Some(left), Some(right)) => Arc::ptr_eq(left, right),
            (None, None) => true,
            _ => false,
        }
    }
}

impl Eq for RasterUploadAttempt {}

impl RasterUploadReceipt {
    /// 🔗️ Creates an observer and its unique upload attempt.
    pub fn new(wake: fn()) -> (Self, RasterUploadAttempt) {
        let state = Arc::new(Receipt { disposition: AtomicU8::new(RasterUploadDisposition::Pending as u8), wake });
        (Self(state.clone()), RasterUploadAttempt(Some(state)))
    }

    pub fn disposition(&self) -> RasterUploadDisposition {
        match self.0.disposition.load(Ordering::Acquire) {
            1 => RasterUploadDisposition::Presented,
            2 => RasterUploadDisposition::Retry,
            _ => RasterUploadDisposition::Pending,
        }
    }
}

impl RasterUploadAttempt {
    /// 🖥️ Resolves the exact attempt after its candidate acquires presented raster custody.
    pub fn commit(&self) {
        self.resolve(RasterUploadDisposition::Presented);
    }

    /// ↪️ Requests a new attempt when the packet did not acquire exact displayed custody.
    pub fn retry(&self) {
        self.resolve(RasterUploadDisposition::Retry);
    }

    /// 📏️ Quotes the shared backing even if the source drops its observer concurrently.
    pub fn release_byte_ceiling(&self) -> usize {
        semio_framework_value::retirement::allocation_return::shared_allocation_bytes::<Receipt>()
    }

    /// ♻️ Releases this attempt and reports whether it freed the shared backing.
    pub fn retire(mut self) -> usize {
        self.release()
    }

    fn release(&mut self) -> usize {
        self.retry();
        let ceiling = self.release_byte_ceiling();
        if self.0.take().and_then(Arc::into_inner).is_some() { ceiling } else { 0 }
    }

    fn resolve(&self, disposition: RasterUploadDisposition) {
        let Some(state) = &self.0 else { return };
        if state.disposition.compare_exchange(
            RasterUploadDisposition::Pending as u8,
            disposition as u8,
            Ordering::AcqRel,
            Ordering::Acquire,
        ).is_ok() {
            (state.wake)();
        }
    }
}

impl Drop for RasterUploadAttempt {
    fn drop(&mut self) {
        let _ = self.release();
    }
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
    use super::*;
    use std::sync::atomic::AtomicUsize;

    #[test]
    fn raster_upload_receipt_has_one_cross_thread_terminal_outcome() {
        static WAKEUPS: AtomicUsize = AtomicUsize::new(0);
        let fixture: Vec<serde_json::Value> = serde_json::from_str(include_str!("🧪️tests/🔣️raster-upload-receipt.json")).unwrap();
        for row in fixture {
            WAKEUPS.store(0, Ordering::Relaxed);
            let (receipt, attempt) = RasterUploadReceipt::new(|| { WAKEUPS.fetch_add(1, Ordering::Relaxed); });
            assert_eq!(receipt.disposition(), RasterUploadDisposition::Pending);
            std::thread::scope(|scope| {
                let receipt = &receipt;
                scope.spawn(move || {
                    let mut attempt = Some(attempt);
                    for (action, outcome) in row["actions"].as_array().unwrap().iter().zip(row["outcomes"].as_array().unwrap()) {
                        match action.as_str().unwrap() {
                            "commit" => attempt.as_ref().unwrap().commit(),
                            "drop" => drop(attempt.take().unwrap()),
                            action => panic!("unknown receipt action {action}"),
                        }
                        let expected = match outcome.as_str().unwrap() {
                            "presented" => RasterUploadDisposition::Presented,
                            "retry" => RasterUploadDisposition::Retry,
                            outcome => panic!("unknown receipt outcome {outcome}"),
                        };
                        assert_eq!(receipt.disposition(), expected);
                    }
                    assert_eq!(WAKEUPS.load(Ordering::Relaxed), row["wakeups"].as_u64().unwrap() as usize);
                });
            });
        }
    }
}
