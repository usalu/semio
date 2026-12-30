//! 🧾️ The exact mesh preview publication and its ordered presentation receipt.

use std::sync::{Arc, atomic::{AtomicU64, AtomicUsize, Ordering}};
use semio_framework_value::{RetainedAllocationEffect, RetainedCloneProgress, RetirementDemand, ValueError, ValueRefusalKind};
use semio_framework_value::retirement::allocation_return::{admit_shared_allocation, shared_allocation_value_demand, shared_allocation_work_demand};

const KEY_BYTES: usize = 256;
const KEY_PREFIX: &str = "@world-preview/";
const PAGES: u64 = (1 << 60) - 1;
const PRESENTED: u64 = 1 << 60;
const CANCELLED: u64 = 1 << 61;
const SEALED: u64 = 1 << 62;
const INVALID: u64 = 1 << 63;

/// 🪪️ A bounded gesture and exact base mesh generation for one preview sample.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct PreparedMeshPreviewIdentity {
    key: [u8; KEY_BYTES],
    key_len: u16,
    version: u64,
    base: [u8; KEY_BYTES],
    base_len: u16,
    base_version: u64,
}

impl PreparedMeshPreviewIdentity {
    /// 🗝️ What every preview alias begins with.
    pub const KEY_PREFIX: &'static str = KEY_PREFIX;

    /// 🗝️ Whether `key` names a preview alias, which no original mesh may use.
    pub fn is_preview_key(key: &str) -> bool { key.strip_prefix(KEY_PREFIX).is_some_and(|gesture| !gesture.is_empty()) }

    /// 🔖️ Constructs an identity of a preview alias over an original mesh without truncating either UTF-8 key.
    pub fn new(key: &str, version: u64, base: &str, base_version: u64) -> Option<Self> {
        if !Self::is_preview_key(key) || base.is_empty() || base.starts_with(KEY_PREFIX) || key.len() > KEY_BYTES || base.len() > KEY_BYTES || key.chars().chain(base.chars()).any(char::is_control) { return None; }
        let mut key_bytes = [0; KEY_BYTES];
        let mut base_bytes = [0; KEY_BYTES];
        key_bytes[..key.len()].copy_from_slice(key.as_bytes());
        base_bytes[..base.len()].copy_from_slice(base.as_bytes());
        Some(Self { key: key_bytes, key_len: key.len() as u16, version, base: base_bytes, base_len: base.len() as u16, base_version })
    }

    pub fn key(&self) -> &str { std::str::from_utf8(&self.key[..usize::from(self.key_len)]).expect("validated preview key") }
    pub fn version(&self) -> u64 { self.version }
    pub fn base_key(&self) -> &str { std::str::from_utf8(&self.base[..usize::from(self.base_len)]).expect("validated preview base") }
    pub fn base_version(&self) -> u64 { self.base_version }
}

/// 📈️ The acknowledged prefix and terminal state of the exact preview.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PreparedMeshPreviewStatus {
    Pending { next_page: u64 },
    Sealed { next_page: u64 },
    Invalid { next_page: u64 },
}

/// 🤝️ The presenter custody required for an exact staged candidate.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PreparedMeshPreviewHandoffState { AlreadyAccepted, NeedFork, Ready }

/// 📨️ How a presenter's page acknowledgement was received.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PreparedMeshPreviewAcknowledgement { Accepted, Cancelled, Refused }

struct Receipt {
    identity: PreparedMeshPreviewIdentity,
    state: AtomicU64,
    presenters: AtomicUsize,
    wake: fn(),
}

impl Receipt {
    fn born(identity: PreparedMeshPreviewIdentity, wake: fn()) -> Self { Self { identity, state: AtomicU64::new(0), presenters: AtomicUsize::new(1), wake } }

    fn status(state: Option<&Self>) -> PreparedMeshPreviewStatus {
        match state.map(|state| state.state.load(Ordering::Acquire)) {
            None => PreparedMeshPreviewStatus::Invalid { next_page: 0 },
            Some(value) if value & INVALID != 0 => PreparedMeshPreviewStatus::Invalid { next_page: value & PAGES },
            Some(value) if value & SEALED != 0 => PreparedMeshPreviewStatus::Sealed { next_page: value & PAGES },
            Some(value) => PreparedMeshPreviewStatus::Pending { next_page: value & PAGES },
        }
    }

    fn raise(&self, flag: u64) {
        if self.state.fetch_or(flag, Ordering::AcqRel) & flag == 0 { (self.wake)(); }
    }

    /// 🕳️ Invalidates a preview that lost its last presenter before it was sealed.
    fn abandon(&self) {
        let mut current = self.state.load(Ordering::Acquire);
        while current & (SEALED | INVALID) == 0 {
            match self.state.compare_exchange_weak(current, current | INVALID, Ordering::AcqRel, Ordering::Acquire) {
                Ok(_) => { (self.wake)(); return; }
                Err(next) => current = next,
            }
        }
    }
}

/// 👓️ Observes the exact prepared preview without owning its presenter.
pub struct PreparedMeshPreviewReceipt(Option<Arc<Receipt>>);

/// 🖥️ Acknowledges only consecutive pages of the associated preview.
pub struct PreparedMeshPreviewAcknowledger(Option<Arc<Receipt>>);

impl std::fmt::Debug for PreparedMeshPreviewAcknowledger {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { formatter.debug_struct("PreparedMeshPreviewAcknowledger").finish_non_exhaustive() }
}

impl PartialEq for PreparedMeshPreviewAcknowledger {
    fn eq(&self, other: &Self) -> bool {
        match (&self.0, &other.0) { (Some(left), Some(right)) => Arc::ptr_eq(left, right), (None, None) => true, _ => false }
    }
}
impl Eq for PreparedMeshPreviewAcknowledger {}

impl PreparedMeshPreviewReceipt {
    /// 🧪️ Creates a receipt pair for an isolated test.
    #[cfg(test)]
    pub fn new_test(identity: PreparedMeshPreviewIdentity, wake: fn()) -> (Self, PreparedMeshPreviewAcknowledger) {
        let state = Arc::new(Receipt::born(identity, wake));
        (Self(Some(Arc::clone(&state))), PreparedMeshPreviewAcknowledger(Some(state)))
    }

    /// 📏️ Quotes the shared receipt and its two original handles.
    pub fn admission_demand() -> Result<(RetirementDemand, u64), ValueError> {
        let mut demand = shared_allocation_value_demand::<Receipt>()?;
        demand.copy_bytes = demand.copy_bytes.checked_add(std::mem::size_of::<Self>() + std::mem::size_of::<PreparedMeshPreviewAcknowledger>() + 2 * std::mem::size_of::<usize>()).ok_or_else(|| ValueError::literal(ValueRefusalKind::OwnershipLimit, "mesh preview receipt admission extent overflow"))?;
        Ok((demand, shared_allocation_work_demand() + 1))
    }

    /// 🎟️ Creates the observer and unique acknowledger under the original funded effect.
    pub fn new_funded(identity: PreparedMeshPreviewIdentity, wake: fn(), effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<(Self, PreparedMeshPreviewAcknowledger, RetainedCloneProgress)>, ValueError> {
        let (demand, work) = Self::admission_demand()?;
        if !effect.funds(demand, work)? { return Ok(None); }
        if effect.actual().is_some() { return Err(ValueError::invariant("mesh preview receipt allocation marker is occupied")); }
        if !effect.performed(work)? { return Err(ValueError::literal(ValueRefusalKind::WorkLimit, "mesh preview receipt admission exceeded its original work")); }
        let turn = admit_shared_allocation(Receipt::born(identity, wake), effect.grant(), effect.actual());
        let (state, mut progress) = turn.result.map_err(|(error, _)| error)?;
        let observer = Self(Some(Arc::clone(&state)));
        progress.copied_bytes = demand.copy_bytes;
        Ok(Some((observer, PreparedMeshPreviewAcknowledger(Some(state)), progress)))
    }

    pub fn identity(&self) -> Option<PreparedMeshPreviewIdentity> { self.0.as_ref().map(|state| state.identity) }

    /// 📈️ The acknowledged prefix and terminal state the presenters have reached.
    pub fn status(&self) -> PreparedMeshPreviewStatus { Receipt::status(self.0.as_deref()) }

    /// 🖼️ Whether a frame has shown the sealed preview and nobody has withdrawn it since.
    pub fn presented(&self) -> bool { self.0.as_ref().is_some_and(|state| state.state.load(Ordering::Acquire) & (PRESENTED | CANCELLED | INVALID) == PRESENTED) }

    /// 🛑️ Withdraws the preview for its producer; presenters stop accepting and drawing it.
    pub fn cancel(&self) {
        if let Some(state) = &self.0 { state.raise(CANCELLED); }
    }

    /// 📏️ Quotes one further presenter handle of this receipt.
    pub fn fork_demand(&self) -> RetirementDemand { RetirementDemand { copy_bytes: std::mem::size_of::<PreparedMeshPreviewAcknowledger>() + std::mem::size_of::<usize>(), depth: 1, ..Default::default() } }

    /// 🍴️ Lends a further presenter handle, for the next page of the same preview, under the original funded effect.
    pub fn fork_funded(&self, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<(PreparedMeshPreviewAcknowledger, RetainedCloneProgress)>, ValueError> {
        let state = self.0.as_ref().ok_or_else(|| ValueError::invariant("closed mesh preview receipt has no presenter to lend"))?;
        let demand = self.fork_demand();
        if !effect.funds(demand, 1)? { return Ok(None); }
        if !effect.performed(1)? { return Err(ValueError::literal(ValueRefusalKind::WorkLimit, "mesh preview presenter fork exceeded its original work")); }
        state.presenters.fetch_add(1, Ordering::AcqRel);
        Ok(Some((PreparedMeshPreviewAcknowledger(Some(Arc::clone(state))), RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })))
    }

    /// 📏️ Quotes one frame marker of this receipt.
    pub fn frame_observer_demand(&self) -> RetirementDemand { RetirementDemand { copy_bytes: std::mem::size_of::<PreparedMeshPreviewFrameMarker>() + std::mem::size_of::<usize>(), depth: 1, ..Default::default() } }

    /// 📏️ Quotes releasing the observer, including the shared allocation if it is last.
    pub fn close_demand(&self) -> RetirementDemand {
        if self.0.is_none() { return RetirementDemand::default(); }
        RetirementDemand { copy_bytes: std::mem::size_of::<Self>() + 2 * std::mem::size_of::<usize>(), release_bytes: semio_framework_value::retirement::allocation_return::shared_allocation_bytes::<Receipt>(), depth: 1, ..Default::default() }
    }

    /// ♻️ Returns the observer through its funded owner.
    pub fn close_step(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<RetainedCloneProgress>, ValueError> {
        if self.0.is_none() { return Ok(Some(Default::default())); }
        let demand = self.close_demand();
        if !effect.funds(demand, 1)? { return Ok(None); }
        if !effect.performed(1)? { return Err(ValueError::literal(ValueRefusalKind::WorkLimit, "mesh preview receipt close exceeded its original work")); }
        let released = if self.0.take().and_then(Arc::into_inner).is_some() { demand.release_bytes } else { 0 };
        Ok(Some(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, released_bytes: released, ..Default::default() }))
    }
}

impl PreparedMeshPreviewAcknowledger {
    /// 🪪️ Returns the exact identity shared with the receipt.
    pub fn identity(&self) -> Option<PreparedMeshPreviewIdentity> { self.0.as_ref().map(|state| state.identity) }

    /// ✅️ Advances exactly one page, sealing only when its final page is presented.
    pub fn acknowledge(&self, page: u32, final_page: bool) -> PreparedMeshPreviewAcknowledgement {
        let Some(state) = &self.0 else { return PreparedMeshPreviewAcknowledgement::Refused };
        let current = state.state.load(Ordering::Acquire);
        if current & CANCELLED != 0 { return PreparedMeshPreviewAcknowledgement::Cancelled; }
        if current & (SEALED | INVALID) != 0 || current & PAGES != u64::from(page) { return PreparedMeshPreviewAcknowledgement::Refused; }
        let next = u64::from(page) + 1;
        let replacement = if final_page { next | SEALED } else { next };
        if state.state.compare_exchange(current, replacement, Ordering::AcqRel, Ordering::Acquire).is_err() { return PreparedMeshPreviewAcknowledgement::Refused; }
        (state.wake)();
        PreparedMeshPreviewAcknowledgement::Accepted
    }

    /// 📈️ The same state the producer observes.
    pub fn status(&self) -> PreparedMeshPreviewStatus { Receipt::status(self.0.as_deref()) }

    /// 🛑️ Whether the producer has withdrawn the preview.
    pub fn is_cancelled(&self) -> bool { self.0.as_ref().is_some_and(|state| state.state.load(Ordering::Acquire) & CANCELLED != 0) }

    /// 🖼️ Records that a frame has shown the sealed preview; refuses one that is unsealed, invalid or withdrawn.
    pub fn acknowledge_presented(&self) -> bool {
        let Some(state) = &self.0 else { return false };
        if state.state.load(Ordering::Acquire) & (SEALED | INVALID | CANCELLED) != SEALED { return false; }
        state.raise(PRESENTED);
        true
    }

    /// 🚫️ Refuses all further pages and wakes the observer once.
    pub fn invalidate(&self) {
        if let Some(state) = &self.0 { state.raise(INVALID); }
    }

    /// 📏️ Quotes releasing this owner even when it is the last shared handle.
    pub fn close_demand(&self) -> RetirementDemand {
        if self.0.is_none() { return RetirementDemand::default(); }
        RetirementDemand { copy_bytes: std::mem::size_of::<Self>() + 2 * std::mem::size_of::<usize>(), release_bytes: semio_framework_value::retirement::allocation_return::shared_allocation_bytes::<Receipt>(), depth: 1, ..Default::default() }
    }

    /// ♻️ Returns this handle through its funded owner; the last one invalidates an unsealed preview.
    pub fn close_step(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<RetainedCloneProgress>, ValueError> {
        if self.0.is_none() { return Ok(Some(Default::default())); }
        let demand = self.close_demand();
        if !effect.funds(demand, 1)? { return Ok(None); }
        if !effect.performed(1)? { return Err(ValueError::literal(ValueRefusalKind::WorkLimit, "mesh preview acknowledger close exceeded its original work")); }
        let released = if self.release() { demand.release_bytes } else { 0 };
        Ok(Some(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, released_bytes: released, ..Default::default() }))
    }

    fn release(&mut self) -> bool {
        let Some(state) = self.0.take() else { return false };
        if state.presenters.fetch_sub(1, Ordering::AcqRel) == 1 { state.abandon(); }
        Arc::into_inner(state).is_some()
    }
}

impl Drop for PreparedMeshPreviewAcknowledger {
    fn drop(&mut self) { self.release(); }
}

/// 📌️ Names a sealed preview inside one frame's resources, only for as long as it stays presentable.
#[derive(Debug)]
pub struct PreparedMeshPreviewFrameMarker(Option<FrameObserver>);

struct FrameObserver(Arc<Receipt>);

impl std::fmt::Debug for FrameObserver {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { formatter.debug_struct("FrameObserver").finish_non_exhaustive() }
}

impl PreparedMeshPreviewFrameMarker {
    /// 🎟️ Creates a marker of a live receipt under the original funded effect.
    pub fn new_funded(receipt: &PreparedMeshPreviewReceipt, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<(Self, RetainedCloneProgress)>, ValueError> {
        let state = receipt.0.as_ref().ok_or_else(|| ValueError::invariant("closed mesh preview receipt has no frame marker"))?;
        let demand = receipt.frame_observer_demand();
        if !effect.funds(demand, 1)? { return Ok(None); }
        if !effect.performed(1)? { return Err(ValueError::literal(ValueRefusalKind::WorkLimit, "mesh preview frame marker exceeded its original work")); }
        Ok(Some((Self(Some(FrameObserver(Arc::clone(state)))), RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })))
    }

    /// 🪪️ The identity of the preview while it is sealed, valid and not withdrawn.
    pub fn identity(&self) -> Option<PreparedMeshPreviewIdentity> {
        let state = &self.0.as_ref()?.0;
        (state.state.load(Ordering::Acquire) & (SEALED | INVALID | CANCELLED) == SEALED).then_some(state.identity)
    }

    /// 📏️ Quotes releasing this marker even when it is the last shared handle.
    pub fn close_demand(&self) -> RetirementDemand {
        if self.0.is_none() { return RetirementDemand::default(); }
        RetirementDemand { copy_bytes: std::mem::size_of::<Self>() + std::mem::size_of::<usize>(), release_bytes: semio_framework_value::retirement::allocation_return::shared_allocation_bytes::<Receipt>(), depth: 1, ..Default::default() }
    }

    /// ♻️ Returns the marker through its funded owner.
    pub fn close_step(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<RetainedCloneProgress>, ValueError> {
        if self.0.is_none() { return Ok(Some(Default::default())); }
        let demand = self.close_demand();
        if !effect.funds(demand, 1)? { return Ok(None); }
        if !effect.performed(1)? { return Err(ValueError::literal(ValueRefusalKind::WorkLimit, "mesh preview frame marker close exceeded its original work")); }
        let released = if self.0.take().and_then(|observer| Arc::into_inner(observer.0)).is_some() { demand.release_bytes } else { 0 };
        Ok(Some(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, released_bytes: released, ..Default::default() }))
    }
}
