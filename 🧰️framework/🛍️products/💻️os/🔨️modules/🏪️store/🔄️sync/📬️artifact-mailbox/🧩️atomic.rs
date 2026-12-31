//! 🧩️ Disabled-until-wired atomic mailbox admission.

use super::*;
use semio_os_store_backbone::atomic_transport::{AtomicFrameSendError, AtomicGroupRefusal};
pub use semio_os_store_backbone::atomic_transport::{AtomicFrameSendRefusal, AtomicPortScope};
pub use semio_framework_blob_folder::OwnedBlobSource;
pub use semio_framework_replication_mutation::ByteReference;
pub type AtomicMailboxFrame = semio_os_store_backbone::atomic_transport::AtomicMailboxFrame<CatalogSourceScope, OwnedBlobSource, ByteReference>;
pub type AtomicMailboxSendError = AtomicFrameSendError<CatalogSourceScope, OwnedBlobSource, ByteReference>;

impl ArtifactMailboxSender {
    /// 📩️ Reserves one scoped group only while the native receiver is enabled and queue capacity is held.
    pub fn send_atomic(&self, frame: AtomicMailboxFrame) -> Result<(), AtomicMailboxSendError> {
        let refuse = |reason, frame| Err(AtomicFrameSendError { reason, frame });
        let scoped = frame.catalog.as_ref().is_none_or(|scope| scope.document == frame.port.document && scope.generation == frame.port.actor_generation && scope.plugin == frame.port.plugin && scope.instance == frame.port.instance && !scope.pick.is_empty());
        if frame.port.document.is_empty() || frame.port.plugin.is_empty() || frame.port.app.is_empty() || frame.port.actor_uri.is_empty() || frame.port.document_key.is_empty() || !scoped { return refuse(AtomicFrameSendRefusal::Invalid, frame); }
        if self.catalog_generation != Some(frame.port.actor_generation) { return refuse(AtomicFrameSendRefusal::Stale, frame); }
        let Some(catalog_bytes) = frame.catalog.as_ref().map_or(Some(0), |scope| scope.document.capacity().checked_add(scope.plugin.capacity()).and_then(|n| n.checked_add(scope.pick.capacity()))) else { return refuse(AtomicFrameSendRefusal::Invalid, frame); };
        let (part, bytes) = match frame.part_and_cost(catalog_bytes, ARTIFACT_MAILBOX_BYTES) { Ok(accepted) => accepted, Err(reason) => return refuse(reason, frame) };
        let identity = (frame.port.clone(), frame.catalog.clone());
        let (waker, wake) = {
            let mut state = self.authority.state.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
            let reason = if self.generation != state.generation { Some(AtomicFrameSendRefusal::Stale) } else if state.closed { Some(AtomicFrameSendRefusal::Closed) } else if !state.atomic.enabled { Some(AtomicFrameSendRefusal::Busy) } else if state.len == ARTIFACT_MAILBOX_ITEMS { Some(AtomicFrameSendRefusal::Full) } else if bytes > ARTIFACT_MAILBOX_BYTES.saturating_sub(state.bytes) { Some(AtomicFrameSendRefusal::Bytes) } else { state.atomic.order.check(&identity, part).err().map(|error| match error { AtomicGroupRefusal::Busy => AtomicFrameSendRefusal::Busy, AtomicGroupRefusal::Invalid => AtomicFrameSendRefusal::Invalid }) };
            if let Some(reason) = reason { return refuse(reason, frame); }
            state.atomic.order.commit(identity, part).expect("atomic reservation changed while locked");
            let index = (state.head + state.len) % ARTIFACT_MAILBOX_ITEMS;
            state.slots[index] = Some(ArtifactMailboxSlot { generation: self.generation, bytes, message: ArtifactMailboxItem::Atomic(frame) });
            state.len += 1; state.bytes += bytes;
            let first_ready = !state.wake_armed; state.wake_armed = true;
            (state.waker.take(), first_ready.then(|| state.wake.clone()).flatten())
        };
        if let Some(waker) = waker { waker.wake(); }
        if let Some(wake) = wake { wake(); }
        Ok(())
    }

    pub fn atomic_available(&self) -> bool { let state = self.authority.state.lock().unwrap_or_else(std::sync::PoisonError::into_inner); self.generation == state.generation && !state.closed && state.atomic.enabled }
}

#[cfg(feature = "testing")]
impl ArtifactMailboxReceiver {
    /// 🧪️ Exercises the dormant queue without enabling the production actor.
    pub fn enable_atomic_test(&self) { self.authority.state.lock().unwrap_or_else(std::sync::PoisonError::into_inner).atomic.enabled = true; }
}
