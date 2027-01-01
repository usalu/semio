//! 📬️ Artifact mailbox: the mailbox limits, send error, slots, state and authority and the bounded sender, receiver and close handle pair. See [`super`].

use super::*;

//#region 🔖️Protocol
pub const ARTIFACT_MAILBOX_ITEMS: usize = 64;

pub const ARTIFACT_MAILBOX_BYTES: usize = semio_os_spr::DOCUMENT_ARCHIVE_MAXIMUM_BYTES + 65_536;

#[derive(Debug)]
pub enum ArtifactMailboxSendError {
    Full { message: ArtifactActorMsg },
    Bytes { message: ArtifactActorMsg },
    Closed { message: ArtifactActorMsg },
    Stale { message: ArtifactActorMsg },
}

impl ArtifactMailboxSendError {
    pub fn into_message(self) -> ArtifactActorMsg {
        match self {
            Self::Full { message } | Self::Bytes { message } | Self::Closed { message } | Self::Stale { message } => message,
        }
    }
}

#[cfg(not(target_arch = "wasm32"))]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CatalogSourceScope {
    pub document: String,
    pub generation: u64,
    pub plugin: String,
    pub instance: u32,
    pub pick: String,
    pub operation: u64,
    pub operation_generation: u64,
}

#[cfg(not(target_arch = "wasm32"))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CatalogFileOutcome {
    Success,
    Failed,
    Uncertain,
    /// 🏁️ The host observed both the exact File terminal and its ordered backbone drain.
    Drained,
}

#[cfg(not(target_arch = "wasm32"))]
#[derive(Debug)]
pub enum CatalogMailboxMessage {
    Backbone { scope: CatalogSourceScope, source: Option<semio_framework_blob_folder::OwnedBlobSource>, allowed: Vec<semio_framework_replication_mutation::ByteReference>, message: Vec<u8> },
    Outcome { scope: CatalogSourceScope, outcome: CatalogFileOutcome },
}

#[cfg(not(target_arch = "wasm32"))]
#[derive(Debug)]
pub struct CatalogMailboxSendError { pub message: CatalogMailboxMessage, pub retryable: bool }

#[cfg(not(target_arch = "wasm32"))]
#[path = "🧩️atomic.rs"]
mod atomic;
#[cfg(not(target_arch = "wasm32"))]
pub use atomic::{native_artifact_mailbox_pair, ArtifactNativeMount, AtomicFrameSendRefusal, AtomicMailboxFrame, AtomicMailboxSendError, AtomicPortScope, ByteReference, OwnedBlobSource};

pub enum ArtifactMailboxItem {
    Command(ArtifactActorMsg),
    #[cfg(not(target_arch = "wasm32"))]
    Catalog(CatalogMailboxMessage),
    #[cfg(not(target_arch = "wasm32"))]
    Atomic(AtomicMailboxFrame),
}

struct ArtifactMailboxSlot {
    pub generation: u64,
    pub bytes: usize,
    pub message: ArtifactMailboxItem,
}

pub struct ArtifactMailboxState {
    pub slots: [Option<ArtifactMailboxSlot>; ARTIFACT_MAILBOX_ITEMS],
    pub head: usize,
    pub len: usize,
    pub bytes: usize,
    pub generation: u64,
    pub closed: bool,
    #[cfg(not(target_arch = "wasm32"))]
    atomic: semio_os_store_backbone::atomic_transport::AtomicMailboxReservation<(std::sync::Arc<AtomicPortScope>, Option<std::sync::Arc<CatalogSourceScope>>)>,
    #[cfg(not(target_arch = "wasm32"))]
    native_mount: atomic::NativeAtomicMountState,
    wake_armed: bool,
    waker: Option<std::task::Waker>,
    pub(super) wake: Option<std::sync::Arc<dyn Fn() + Send + Sync>>,
}

impl ArtifactMailboxState {
    pub(super) fn new() -> Self {
        Self { slots: std::array::from_fn(|_| None), head: 0, len: 0, bytes: 0, generation: 1, closed: false, #[cfg(not(target_arch = "wasm32"))] atomic: Default::default(), #[cfg(not(target_arch = "wasm32"))] native_mount: atomic::NativeAtomicMountState::Standalone, wake_armed: false, waker: None, wake: None }
    }

    fn head_is_command(&self) -> bool {
        self.len != 0 && self.slots[self.head].as_ref().is_some_and(|slot| matches!(&slot.message, ArtifactMailboxItem::Command(_)))
    }

    fn pop_front(&mut self) -> Option<ArtifactMailboxSlot> {
        if self.len == 0 { return None; }
        let slot = self.slots[self.head].take().expect("artifact mailbox FIFO owner disappeared");
        self.head = (self.head + 1) % ARTIFACT_MAILBOX_ITEMS;
        self.len -= 1;
        self.bytes -= slot.bytes;
        if self.len == 0 { self.wake_armed = false; }
        Some(slot)
    }
}

pub(super) struct ArtifactMailboxAuthority {
    pub state: std::sync::Mutex<ArtifactMailboxState>,
}

#[derive(Clone)]
pub struct ArtifactMailboxSender {
    pub(super) authority: std::sync::Arc<ArtifactMailboxAuthority>,
    pub(super) generation: u64,
    #[cfg(not(target_arch = "wasm32"))]
    catalog_generation: Option<u64>,
}

pub struct ArtifactMailboxReceiver {
    pub(super) authority: std::sync::Arc<ArtifactMailboxAuthority>,
    pub generation: u64,
}

#[derive(Clone)]
pub struct ArtifactMailboxClose {
    pub(super) authority: std::sync::Arc<ArtifactMailboxAuthority>,
    pub(super) generation: u64,
}

impl ArtifactMailboxSender {
    pub fn send(&self, message: ArtifactActorMsg) -> Result<(), ArtifactMailboxSendError> {
        let Some(bytes) = artifact_actor_message_bytes(&message) else { return Err(ArtifactMailboxSendError::Bytes { message }) };
        self.enqueue(ArtifactMailboxItem::Command(message), bytes, #[cfg(not(target_arch = "wasm32"))] None).map_err(|(reason, item)| {
            let ArtifactMailboxItem::Command(message) = item else { unreachable!() };
            match reason { 0 => ArtifactMailboxSendError::Stale { message }, 1 => ArtifactMailboxSendError::Closed { message }, 2 => ArtifactMailboxSendError::Full { message }, _ => ArtifactMailboxSendError::Bytes { message } }
        })
    }

    #[cfg(not(target_arch = "wasm32"))]
    pub fn bind_catalog_generation(&mut self, generation: u64) { self.catalog_generation = Some(generation); }

    #[cfg(not(target_arch = "wasm32"))]
    pub fn catalog_generation(&self) -> Option<u64> { self.catalog_generation }

    /// 🪪️ Returns catalog identity only while this sender's exact mailbox epoch remains open.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn live_catalog_generation(&self) -> Option<u64> {
        let state = self.authority.state.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        if state.closed || state.generation != self.generation { return None; }
        self.catalog_generation
    }

    #[cfg(not(target_arch = "wasm32"))]
    pub fn send_catalog(&self, port: Option<&std::sync::Arc<AtomicPortScope>>, message: CatalogMailboxMessage) -> Result<(), CatalogMailboxSendError> {
        let scope = match &message { CatalogMailboxMessage::Backbone { scope, .. } | CatalogMailboxMessage::Outcome { scope, .. } => scope };
        if port.is_some_and(|port| scope.document != port.document || scope.generation != port.actor_generation
            || scope.plugin != port.plugin || scope.instance != port.instance) { return Err(CatalogMailboxSendError { message, retryable: false }); }
        let bytes = scope.document.len().checked_add(scope.plugin.len()).and_then(|n| n.checked_add(scope.pick.len())).and_then(|n| n.checked_add(128)).and_then(|n| match &message {
            CatalogMailboxMessage::Backbone { source, allowed, message, .. } => allowed.len().checked_mul(40).and_then(|m| n.checked_add(m)).and_then(|n| n.checked_add(message.len())).filter(|_| source.is_some() != allowed.is_empty() && message.len() <= BACKBONE_HOT_MESSAGE_MAXIMUM_BYTES && decode_document_backbone_message_exact(message).is_ok()),
            CatalogMailboxMessage::Outcome { .. } => Some(n),
        });
        if scope.document.is_empty() || scope.plugin.is_empty() || scope.pick.is_empty() || self.catalog_generation != Some(scope.generation) || bytes.is_none() || bytes.unwrap() > ARTIFACT_MAILBOX_BYTES { return Err(CatalogMailboxSendError { message, retryable: false }); }
        self.enqueue(ArtifactMailboxItem::Catalog(message), bytes.unwrap(), port).map_err(|(reason, item)| {
            let ArtifactMailboxItem::Catalog(message) = item else { unreachable!() };
            CatalogMailboxSendError { message, retryable: matches!(reason, 2 | 3) }
        })
    }

    fn enqueue(
        &self, item: ArtifactMailboxItem, bytes: usize,
        #[cfg(not(target_arch = "wasm32"))] port: Option<&std::sync::Arc<AtomicPortScope>>,
    ) -> Result<(), (u8, ArtifactMailboxItem)> {
        let (waker, wake) = {
            let mut state = self.authority.state.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
            #[cfg(not(target_arch = "wasm32"))]
            if matches!(&item, ArtifactMailboxItem::Catalog(_)) && !state.native_mount.admits(port) { return Err((0, item)); }
            let reason = if self.generation != state.generation { Some(0) } else if state.closed { Some(1) } else if state.len == ARTIFACT_MAILBOX_ITEMS { Some(2) } else if bytes > ARTIFACT_MAILBOX_BYTES.saturating_sub(state.bytes) { Some(3) } else { None };
            if let Some(reason) = reason { return Err((reason, item)); }
            let index = (state.head + state.len) % ARTIFACT_MAILBOX_ITEMS;
            state.slots[index] = Some(ArtifactMailboxSlot { generation: self.generation, bytes, message: item });
            state.len += 1;
            state.bytes += bytes;
            let first_ready = !state.wake_armed;
            state.wake_armed = true;
            (state.waker.take(), first_ready.then(|| state.wake.clone()).flatten())
        };
        if let Some(waker) = waker { waker.wake(); }
        if let Some(wake) = wake { wake(); }
        Ok(())
    }

}

impl ArtifactMailboxReceiver {
    /// 📥️ Receives only a command at the FIFO head, retaining every other owner in place.
    pub fn try_recv(&self) -> Option<ArtifactActorMsg> {
        let (slot, waker) = {
            let mut state = self.authority.state.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
            if self.generation != state.generation || !state.head_is_command() { return None; }
            let slot = state.pop_front()?;
            let waker = if state.head_is_command() { state.waker.take() } else { None };
            (slot, waker)
        };
        if let Some(waker) = waker { waker.wake(); }
        if slot.generation != self.generation { return None; }
        match slot.message {
            ArtifactMailboxItem::Command(message) => Some(message),
            #[cfg(not(target_arch = "wasm32"))]
            _ => unreachable!("checked command FIFO head"),
        }
    }

    pub fn try_recv_item(&self) -> Option<ArtifactMailboxItem> {
        let (slot, waker) = {
            let mut state = self.authority.state.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
            if self.generation != state.generation { return None; }
            let slot = state.pop_front()?;
            let waker = if state.head_is_command() { state.waker.take() } else { None };
            (slot, waker)
        };
        if let Some(waker) = waker { waker.wake(); }
        (slot.generation == self.generation).then_some(slot.message)
    }

    pub async fn recv(&self) -> Option<ArtifactActorMsg> {
        std::future::poll_fn(|context| {
            let mut state = self.authority.state.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
            if self.generation != state.generation { return std::task::Poll::Ready(None); }
            if state.head_is_command() {
                let slot = state.pop_front().expect("checked command FIFO head");
                let waker = if state.head_is_command() { state.waker.take() } else { None };
                drop(state);
                if let Some(waker) = waker { waker.wake(); }
                if slot.generation != self.generation { return std::task::Poll::Ready(None); }
                return match slot.message {
                    ArtifactMailboxItem::Command(message) => std::task::Poll::Ready(Some(message)),
                    #[cfg(not(target_arch = "wasm32"))]
                    _ => unreachable!("checked command FIFO head"),
                };
            }
            if state.closed { return std::task::Poll::Ready(None); }
            state.waker = Some(context.waker().clone());
            std::task::Poll::Pending
        }).await
    }

    #[cfg(not(target_arch = "wasm32"))]
    pub fn set_wake(&self, wake: std::sync::Arc<dyn Fn() + Send + Sync>) {
        let ready = {
            let mut state = self.authority.state.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
            if self.generation != state.generation || state.closed {
                return;
            }
            state.wake = Some(wake.clone());
            state.len != 0
        };
        if ready {
            wake();
        }
    }

    pub fn close(&self) {
        self.close_handle().close();
    }

    pub fn close_one(&self) -> bool {
        self.close_handle().close_one()
    }

    pub fn close_handle(&self) -> ArtifactMailboxClose {
        ArtifactMailboxClose { authority: self.authority.clone(), generation: self.generation }
    }
}

impl ArtifactMailboxClose {
    pub fn close(&self) {
        let waker = {
            let mut state = self.authority.state.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
            if self.generation != state.generation {
                return;
            }
            state.closed = true;
            state.generation = state.generation.wrapping_add(1);
            state.wake_armed = false;
            state.wake = None;
            state.waker.take()
        };
        if let Some(waker) = waker {
            waker.wake();
        }
    }

    /// 🧹️ Closes one command while retaining every catalog or atomic owner for explicit handback.
    pub fn close_one(&self) -> bool {
        let owner = {
            let mut state = self.authority.state.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
            if !state.closed || state.generation != self.generation.wrapping_add(1) || !state.head_is_command() || state.slots[state.head].as_ref().is_none_or(|slot| slot.generation != self.generation) { return false; }
            state.pop_front()
        };
        drop(owner);
        true
    }

    /// 📤️ Moves one retained non-command FIFO owner to an empty recipient after this exact epoch closes.
    pub fn take_retained_item(&self, output: &mut Option<ArtifactMailboxItem>) -> bool {
        if output.is_some() { return false; }
        let mut state = self.authority.state.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        if !state.closed || state.generation != self.generation.wrapping_add(1) || state.len == 0 || state.head_is_command() || state.slots[state.head].as_ref().is_none_or(|slot| slot.generation != self.generation) { return false; }
        let Some(slot) = state.pop_front() else { return false };
        *output = Some(slot.message);
        true
    }

    pub fn has_pending(&self) -> bool {
        self.authority.state.lock().unwrap_or_else(std::sync::PoisonError::into_inner).len != 0
    }
}

pub fn artifact_mailbox_pair() -> (ArtifactMailboxSender, ArtifactMailboxReceiver) {
    let authority = std::sync::Arc::new(ArtifactMailboxAuthority { state: std::sync::Mutex::new(ArtifactMailboxState::new()) });
    (ArtifactMailboxSender { authority: authority.clone(), generation: 1, #[cfg(not(target_arch = "wasm32"))] catalog_generation: None }, ArtifactMailboxReceiver { authority, generation: 1 })
}
//#endregion 🔖️Protocol

#[cfg(all(test, not(target_arch = "wasm32")))]
#[path = "🧪️catalog.rs"]
mod catalog_tests;
