//! 🚮️ Lets a retained worker give up one blob request without waiting for the host.
//!
//! A closing instance discards the completions addressed to it, and its requests are only swept once its jobs retired: a job
//! that waited for such a reply would hold the close for ever.

use semio_framework::kernel::{Effect, RequestId};

use super::{RequestRegistry, Slot};

impl RequestRegistry {
    /// ✂️ Disconnects the pending receiver of `id`, minted for this instance, and withdraws the effect if it is still queued.
    /// A reply that arrives later finds no request and is dropped.
    pub fn abandon_retained(&self, id: RequestId) -> bool {
        let Ok(mut inner) = self.inner.try_borrow_mut() else { return false };
        if !inner.get(id.0).is_some_and(|entry| entry.instance == self.instance && matches!(entry.value, Slot::Shared { .. })) {
            return false;
        }
        inner.outbound.retain(|(_, effect)| !matches!(effect, Effect::BlobWrite { req, .. } | Effect::BlobLoad { req, .. } | Effect::CurrentByteRange { req, .. } | Effect::LinkResolve { req, .. } if *req == id));
        let entry = inner.take(id.0);
        drop(inner);
        drop(entry);
        true
    }
}
