//! 🧩️ Disabled-until-wired atomic mailbox admission.

use super::*;
use semio_os_store_backbone::atomic_transport::{AtomicFrameSendError, AtomicGroupRefusal};
pub use semio_os_store_backbone::atomic_transport::{AtomicFrameSendRefusal, AtomicPortScope};
pub use semio_framework_blob_folder::OwnedBlobSource;
pub use semio_framework_replication_mutation::ByteReference;
pub type AtomicMailboxFrame = semio_os_store_backbone::atomic_transport::AtomicMailboxFrame<CatalogSourceScope, OwnedBlobSource, ByteReference>;
pub type AtomicMailboxSendError = AtomicFrameSendError<CatalogSourceScope, OwnedBlobSource, ByteReference>;

pub(super) enum NativeAtomicMountState {
    Standalone,
    Waiting,
    Mounted(std::sync::Arc<AtomicPortScope>),
}

impl NativeAtomicMountState {
    pub(super) fn admits(&self, port: Option<&std::sync::Arc<AtomicPortScope>>) -> bool {
        match self {
            Self::Standalone => true,
            Self::Waiting => false,
            Self::Mounted(bound) => port.is_some_and(|port| std::sync::Arc::ptr_eq(bound, port)),
        }
    }
}

/// 🎫️ Single-use authority retained by the native artifact host that created the mailbox.
pub struct ArtifactNativeMount {
    authority: std::sync::Weak<ArtifactMailboxAuthority>,
    mailbox_epoch: u64,
    actor_generation: u64,
    document: ArtifactDocumentKey,
}

impl ArtifactNativeMount {
    /// 🔒️ Installs the immutable port accepted by this live mailbox after the host's confirmed guest bind.
    pub fn seal(self, port: AtomicPortScope) -> Option<std::sync::Arc<AtomicPortScope>> {
        if port.actor_generation != self.actor_generation
            || port.document != self.document.document_id()
            || port.document_key != self.document.binding_key()
            || port.actor_uri.strip_prefix("actor://") != Some(self.document.document_id())
            || port.plugin.is_empty() || port.app.is_empty() || port.binding_generation == 0 { return None; }
        let authority = self.authority.upgrade()?;
        let port = std::sync::Arc::new(port);
        let mut state = authority.state.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        if state.closed || state.generation != self.mailbox_epoch || !matches!(&state.native_mount, NativeAtomicMountState::Waiting) { return None; }
        state.native_mount = NativeAtomicMountState::Mounted(port.clone());
        Some(port)
    }
}

/// 📬️ Creates a native actor mailbox and the only authority that can seal its mounted port.
pub fn native_artifact_mailbox_pair(document: ArtifactDocumentKey, actor_generation: u64) -> (ArtifactMailboxSender, ArtifactMailboxReceiver, ArtifactNativeMount) {
    let (mut sender, receiver) = artifact_mailbox_pair();
    sender.bind_catalog_generation(actor_generation);
    sender.authority.state.lock().unwrap_or_else(std::sync::PoisonError::into_inner).native_mount = NativeAtomicMountState::Waiting;
    let mount = ArtifactNativeMount { authority: std::sync::Arc::downgrade(&sender.authority), mailbox_epoch: sender.generation, actor_generation, document };
    (sender, receiver, mount)
}

impl ArtifactMailboxClose {
    /// 🪪️ Checks the original sealed port against this exact closed mailbox epoch.
    pub fn matches_closed_mount(&self, port: &std::sync::Arc<AtomicPortScope>) -> bool {
        let state = self.authority.state.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        state.closed && state.generation == self.generation.wrapping_add(1)
            && matches!(&state.native_mount, NativeAtomicMountState::Mounted(bound) if std::sync::Arc::ptr_eq(bound, port))
    }
}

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
            let reason = if self.generation != state.generation || !state.native_mount.admits(Some(&frame.port)) { Some(AtomicFrameSendRefusal::Stale) } else if state.closed { Some(AtomicFrameSendRefusal::Closed) } else if !state.atomic.enabled { Some(AtomicFrameSendRefusal::Busy) } else if state.len == ARTIFACT_MAILBOX_ITEMS { Some(AtomicFrameSendRefusal::Full) } else if bytes > ARTIFACT_MAILBOX_BYTES.saturating_sub(state.bytes) { Some(AtomicFrameSendRefusal::Bytes) } else { state.atomic.order.check(&identity, part).err().map(|error| match error { AtomicGroupRefusal::Busy => AtomicFrameSendRefusal::Busy, AtomicGroupRefusal::Invalid => AtomicFrameSendRefusal::Invalid }) };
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

    pub fn atomic_available(&self) -> bool {
        let state = self.authority.state.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        self.generation == state.generation && !state.closed && state.atomic.enabled
            && !matches!(&state.native_mount, NativeAtomicMountState::Waiting)
    }
}

#[cfg(feature = "testing")]
impl ArtifactMailboxReceiver {
    /// 🧪️ Exercises the dormant queue without enabling the production actor.
    pub fn enable_atomic_test(&self) { self.authority.state.lock().unwrap_or_else(std::sync::PoisonError::into_inner).atomic.enabled = true; }
}
