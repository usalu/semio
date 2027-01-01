//! 📨️ Bounded original document requests shared with retained workers.

use super::{Effect, Fault, OriginalOpenIdentity, ReplyDeliveryRefusal, RequestId, SharedRequestReceiver, Waker, retained};
use semio_framework::{FaultCode, FaultOrigin};
use semio_framework_value::{RetainedAllocationEffect, RetainedCloneProgress, RetainedCloneStep, RetirementDemand, ValueError};
use semio_framework_value::retained_clone::retained_clone_grant_admits;
use std::collections::{HashMap, VecDeque};
use std::mem::size_of;
use std::sync::{Arc, Weak, atomic::{AtomicU64, Ordering}};

const ORIGINAL_REQUESTS: usize = 64;
const ORIGINAL_RECEIPT_BYTES: usize = semio_framework::kernel::document_original::DOCUMENT_ORIGINAL_PAGE_BYTES + 19;

#[derive(Clone, Copy, PartialEq, Eq)]
enum OriginalEpochState { Open, Closing }

#[derive(Clone, Copy)]
struct OriginalEpoch {
    id: u64,
    state: OriginalEpochState,
}

/// 🪪️ A live range slot minted by one exact original registry and actor epoch.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) struct CurrentRangeRegistration(OriginalOpenIdentity);

#[derive(Clone, Copy, PartialEq, Eq)]
enum RangePublication { Queued, Published }

struct OriginalSlot {
    request: RequestId,
    instance: u32,
    epoch: u64,
    abandon: bool,
    sender: Option<retained::SharedRequestSender>,
    partial: Vec<u8>,
    overflowed: bool,
    receipt_limit: usize,
    range: Option<RangePublication>,
}

struct OriginalInbox {
    slots: Vec<OriginalSlot>,
    outgoing: VecDeque<(u32, Effect)>,
    epochs: HashMap<u32, OriginalEpoch>,
    next_epoch: u64,
    admitted: bool,
}

impl OriginalInbox {
    fn new() -> Self {
        let mut slots = Vec::new();
        let mut outgoing = VecDeque::new();
        let mut epochs = HashMap::new();
        let admitted = slots.try_reserve_exact(ORIGINAL_REQUESTS).is_ok()
            && outgoing.try_reserve_exact(ORIGINAL_REQUESTS).is_ok()
            && epochs.try_reserve(super::REQUEST_SLOTS).is_ok();
        Self { slots, outgoing, epochs, next_epoch: 0, admitted }
    }

    fn open_epoch(&self, instance: u32) -> Option<u64> {
        self.epochs.get(&instance).filter(|epoch| epoch.state == OriginalEpochState::Open).map(|epoch| epoch.id)
    }

    fn range_is_pending(&self, slot: &OriginalSlot) -> bool {
        slot.range == Some(RangePublication::Published) && slot.sender.is_some()
            && self.open_epoch(slot.instance) == Some(slot.epoch)
    }
}

pub(super) struct OriginalRegistry {
    identity: u64,
    next_request: AtomicU64,
    inbox: retained::Lock<OriginalInbox>,
}

impl OriginalRegistry {
    pub(super) fn new(identity: u64) -> Self {
        Self { identity, next_request: AtomicU64::new(1), inbox: retained::Lock::new(OriginalInbox::new()) }
    }

    pub(super) fn next_request(&self) -> u64 {
        self.next_request.fetch_update(Ordering::Relaxed, Ordering::Relaxed, |id| id.checked_add(1)).unwrap_or(0)
    }

    pub(super) fn scope(self: &Arc<Self>, instance: u32) -> RetainedRegistryScope {
        let mut inbox = self.inbox.lock();
        let epoch = if let Some(epoch) = inbox.epochs.get(&instance) {
            epoch.id
        } else if inbox.admitted && inbox.epochs.len() < super::REQUEST_SLOTS && inbox.next_epoch < u64::MAX {
            inbox.next_epoch += 1;
            let id = inbox.next_epoch;
            inbox.epochs.insert(instance, OriginalEpoch { id, state: OriginalEpochState::Open });
            id
        } else { 0 };
        RetainedRegistryScope { registry: Arc::downgrade(self), instance, epoch }
    }

    pub(super) fn drain(&self, output: &mut Vec<Effect>) {
        let mut inbox = self.inbox.lock();
        while let Some((owner, effect)) = inbox.outgoing.pop_front() {
            if let Effect::CurrentByteRange { req, .. } = &effect {
                let Some(epoch) = inbox.open_epoch(owner) else { continue; };
                let Some(slot) = inbox.slots.iter_mut().find(|slot| {
                    slot.request == *req && slot.instance == owner && slot.epoch == epoch
                        && slot.range == Some(RangePublication::Queued) && slot.sender.is_some()
                }) else { continue; };
                slot.range = Some(RangePublication::Published);
            }
            output.push(effect);
        }
    }

    pub(super) fn instance(&self, req: RequestId, pending: bool) -> Option<u32> {
        self.inbox.lock().slots.iter().find(|slot| slot.request == req && (!pending || slot.sender.is_some())).map(|slot| slot.instance)
    }

    pub(super) fn current_range_registration(&self, req: RequestId) -> Option<CurrentRangeRegistration> {
        let inbox = self.inbox.lock();
        let slot = inbox.slots.iter().find(|slot| slot.request == req && inbox.range_is_pending(slot))?;
        Some(CurrentRangeRegistration(OriginalOpenIdentity { registry: self.identity, instance: slot.instance, request: slot.request, epoch: slot.epoch }))
    }

    pub(super) fn current_range_registration_is_pending(&self, registration: &CurrentRangeRegistration) -> bool {
        let identity = registration.0;
        let inbox = self.inbox.lock();
        identity.registry == self.identity && inbox.slots.iter().any(|slot| {
            slot.request == identity.request && slot.instance == identity.instance && slot.epoch == identity.epoch
                && inbox.range_is_pending(slot)
        })
    }

    pub(super) fn current_range_instance(&self, req: RequestId) -> Option<u32> {
        let registration = self.current_range_registration(req)?;
        self.current_range_registration_is_pending(&registration).then_some(registration.0.instance)
    }

    pub(super) fn pending_ids(&self, output: &mut Vec<RequestId>) {
        output.extend(self.inbox.lock().slots.iter().filter(|slot| slot.sender.is_some()).map(|slot| slot.request));
    }

    pub(super) fn append_chunk(&self, req: RequestId, bytes: &[u8], cap: usize) -> bool {
        let mut inbox = self.inbox.lock();
        let Some(slot) = inbox.slots.iter_mut().find(|slot| slot.request == req) else { return false; };
        if slot.range.is_some() { return false; }
        if slot.sender.is_some() && !slot.overflowed {
            let cap = cap.min(slot.receipt_limit);
            if bytes.len() > cap.saturating_sub(slot.partial.len()) || slot.partial.try_reserve_exact(bytes.len()).is_err() {
                slot.overflowed = true;
            } else {
                slot.partial.extend_from_slice(bytes);
            }
        }
        true
    }

    pub(super) fn take_partial(&self, req: RequestId) -> Option<Vec<u8>> {
        let mut inbox = self.inbox.lock();
        let slot = inbox.slots.iter_mut().find(|slot| slot.request == req && slot.sender.is_some())?;
        Some(std::mem::take(&mut slot.partial))
    }

    pub(super) fn accept(&self, req: RequestId, donor: &mut Option<Result<Vec<u8>, Fault>>) -> Option<Result<Option<Waker>, ReplyDeliveryRefusal>> {
        let Some(mut inbox) = self.inbox.try_lock() else { return Some(Err(ReplyDeliveryRefusal::Busy)); };
        let index = inbox.slots.iter().position(|slot| slot.request == req)?;
        let slot = &inbox.slots[index];
        if slot.range.is_some() && !inbox.range_is_pending(slot) {
            return Some(Err(ReplyDeliveryRefusal::Unavailable));
        }
        let slot = &mut inbox.slots[index];
        let receiver = match slot.sender.as_mut() {
            Some(receiver) if slot.overflowed || slot.partial.is_empty() => receiver,
            _ => return Some(Err(ReplyDeliveryRefusal::Unavailable)),
        };
        let received_bytes = donor.as_ref().and_then(|result| result.as_ref().ok()).map(Vec::len);
        let invalid_range = slot.range.is_some() && received_bytes.is_some_and(|size| size != slot.receipt_limit);
        let fault = if invalid_range {
            Some(("plugin.current-byte-range.receipt-extent", "document range receipt differs from the requested extent"))
        } else if slot.overflowed || received_bytes.is_some_and(|size| size > slot.receipt_limit) {
            Some(("plugin.document-original.receipt-capacity", "document original receipt exceeds its bounded frame"))
        } else {
            None
        };
        let accepted = if let Some((code, message)) = fault {
            let mut fault = Some(Err(Fault::new(FaultOrigin::Plugin, FaultCode::new(code), message)));
            receiver.receive_deferred(&mut fault)
        } else {
            receiver.receive_deferred(donor)
        };
        if accepted.is_ok() {
            slot.sender.take();
        }
        Some(accepted)
    }

    pub(super) fn release(&self, req: RequestId) {
        let mut inbox = self.inbox.lock();
        if let Some(index) = inbox.slots.iter().position(|slot| slot.request == req && slot.sender.is_none()) {
            inbox.slots.swap_remove(index);
        }
    }

    pub(super) fn begin_close(&self, instance: u32) -> u64 {
        let mut inbox = self.inbox.lock();
        if let Some(epoch) = inbox.epochs.get_mut(&instance) {
            epoch.state = OriginalEpochState::Closing;
            epoch.id
        } else if inbox.admitted && inbox.epochs.len() < super::REQUEST_SLOTS && inbox.next_epoch < u64::MAX {
            inbox.next_epoch += 1;
            let id = inbox.next_epoch;
            inbox.epochs.insert(instance, OriginalEpoch { id, state: OriginalEpochState::Closing });
            id
        } else { 0 }
    }

    pub(super) fn close_step(&self, instance: u32, epoch: u64) -> bool {
        let slot;
        {
            let mut inbox = self.inbox.lock();
            if inbox.epochs.get(&instance).is_none_or(|current| current.id != epoch) { return true; }
            if inbox.slots.iter().any(|slot| slot.instance == instance && slot.epoch == epoch && slot.abandon) { return false; }
            if inbox.outgoing.iter().any(|(owner, _)| *owner == instance) { return false; }
            if let Some(index) = inbox.slots.iter().position(|slot| slot.instance == instance && slot.epoch == epoch) {
                slot = inbox.slots.swap_remove(index);
            } else {
                inbox.epochs.remove(&instance);
                return true;
            }
        }
        drop(slot);
        false
    }
}

pub(crate) enum OriginalRequest {
    Open { document_id: String, link: String, expected_hash: [u8; 32] },
    Poll(u64),
    Read { owner: u64, offset: u64, length: u32 },
    Close(u64),
    Abandon(OriginalOpenIdentity),
    UploadOpen { document_id: String, length: u64, media_type: String },
    UploadPoll(u64),
    UploadPage { owner: u64, offset: u64, bytes: Vec<u8> },
    UploadCommit(u64),
    UploadCancel(u64),
}

#[derive(Clone)]
pub(crate) struct RetainedRegistryScope {
    registry: Weak<OriginalRegistry>,
    instance: u32,
    epoch: u64,
}

fn request_refused() -> Fault {
    Fault::new(FaultOrigin::Plugin, FaultCode::new("plugin.document-original.admission"), "document original request has no active capacity or owner")
}

impl RetainedRegistryScope {
    pub(crate) fn instance_id(&self) -> u32 { self.instance }

    pub(crate) fn release_bound() -> usize {
        semio_framework_value::retirement::arc_custody::shared_retirement_allocation_bytes::<OriginalRegistry>()
    }

    pub(crate) fn issue(&self, request: OriginalRequest, wake: Waker) -> Result<SharedRequestReceiver, Fault> {
        let registry = self.registry.upgrade().ok_or_else(request_refused)?;
        let mut inbox = registry.inbox.lock();
        let epoch = inbox.epochs.get(&self.instance).filter(|epoch| epoch.id == self.epoch).ok_or_else(request_refused)?;
        let abandon = matches!(request, OriginalRequest::Abandon(_));
        let cleanup = abandon || matches!(request, OriginalRequest::Poll(_) | OriginalRequest::Close(_) | OriginalRequest::UploadPoll(_) | OriginalRequest::UploadCancel(_));
        if !inbox.admitted || inbox.slots.len() >= ORIGINAL_REQUESTS || inbox.outgoing.len() >= ORIGINAL_REQUESTS
            || (epoch.state == OriginalEpochState::Closing && !cleanup) {
            return Err(request_refused());
        }
        let req = RequestId(registry.next_request());
        if req.0 == 0 { return Err(request_refused()); }
        let identity = OriginalOpenIdentity { registry: registry.identity, instance: self.instance, request: req, epoch: self.epoch };
        let open = matches!(request, OriginalRequest::Open { .. }).then_some(identity);
        let receipt_limit = ORIGINAL_RECEIPT_BYTES;
        let effect = match request {
            OriginalRequest::Open { document_id, link, expected_hash } => Effect::DocumentOriginalOpen { req, document_id, link, expected_hash: expected_hash.to_vec() },
            OriginalRequest::UploadOpen { document_id, length, media_type } => Effect::DocumentOriginalUploadOpen { req, document_id, length, media_type },
            OriginalRequest::UploadPoll(owner) => Effect::DocumentOriginalUploadPoll { req, owner },
            OriginalRequest::UploadPage { owner, offset, bytes } => Effect::DocumentOriginalUploadPage { req, owner, offset, bytes },
            OriginalRequest::UploadCommit(owner) => Effect::DocumentOriginalUploadCommit { req, owner },
            OriginalRequest::UploadCancel(owner) => Effect::DocumentOriginalUploadCancel { req, owner },
            OriginalRequest::Poll(owner) => Effect::DocumentOriginalPoll { req, owner },
            OriginalRequest::Read { owner, offset, length } => Effect::DocumentOriginalRead { req, owner, offset, length },
            OriginalRequest::Close(owner) => Effect::DocumentOriginalClose { req, owner },
            OriginalRequest::Abandon(open) if (open.registry, open.instance, open.epoch) == (registry.identity, self.instance, self.epoch) => {
                let completion = semio_framework::kernel::HostRequestCompletionId;
                Effect::DocumentOriginalAbandon { req: completion(req.0), open_req: completion(open.request.0) }
            }
            OriginalRequest::Abandon(_) => return Err(request_refused()),
        };
        let (sender, receiver) = retained::pair(Some(wake), open, Some(identity), None);
        inbox.slots.push(OriginalSlot {
            request: req, instance: self.instance, epoch: self.epoch, abandon, sender: Some(sender),
            partial: Vec::new(), overflowed: false, receipt_limit, range: None,
        });
        inbox.outgoing.push_back((self.instance, effect));
        Ok(receiver)
    }

    pub(crate) fn issue_range(&self, request: &mut Option<crate::CurrentByteRangeRequest>, wake: Waker) -> Option<SharedRequestReceiver> {
        let candidate = request.as_ref()?;
        if !(1..=crate::CurrentByteRangeRequest::MAXIMUM_BYTES).contains(&candidate.length) { return None; }
        let registry = self.registry.upgrade()?;
        let mut inbox = registry.inbox.try_lock()?;
        let epoch = inbox.epochs.get(&self.instance).filter(|epoch| epoch.id == self.epoch)?;
        if !inbox.admitted || inbox.slots.len() >= ORIGINAL_REQUESTS || inbox.outgoing.len() >= ORIGINAL_REQUESTS || epoch.state != OriginalEpochState::Open { return None; }
        let req = RequestId(registry.next_request());
        if req.0 == 0 { return None; }
        let identity = OriginalOpenIdentity { registry: registry.identity, instance: self.instance, request: req, epoch: self.epoch };
        let value = request.take()?;
        let length = value.length;
        let effect = Effect::CurrentByteRange { req, operation: value.operation, generation: value.generation, revision: value.revision, url: value.url, offset: value.offset, length };
        let (sender, receiver) = retained::pair(Some(wake), None, Some(identity), None);
        inbox.slots.push(OriginalSlot { request: req, instance: self.instance, epoch: self.epoch, abandon: false, sender: Some(sender), partial: Vec::new(), overflowed: false, receipt_limit: length as usize, range: Some(RangePublication::Queued) });
        inbox.outgoing.push_back((self.instance, effect));
        Some(receiver)
    }

    pub(crate) fn cancel_receiver_demand() -> RetirementDemand { Self::cancel_receiver_bounded_demand(ORIGINAL_RECEIPT_BYTES) }

    pub(crate) fn cancel_receiver_bounded_demand(limit: usize) -> RetirementDemand {
        RetirementDemand { copy_bytes: size_of::<OriginalSlot>(), release_bytes: limit, depth: 1, ..Default::default() }
    }

    pub(crate) fn cancel_receiver(&self, receiver: &SharedRequestReceiver, wake: &Waker, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, ValueError> {
        let empty = RetainedCloneProgress::default();
        let Some(registry) = self.registry.upgrade() else { return Ok(RetainedCloneStep::Complete(empty)); };
        let Some(identity) = receiver.issued_original_identity() else { return Ok(RetainedCloneStep::Complete(empty)); };
        if (identity.registry, identity.instance, identity.epoch) != (registry.identity, self.instance, self.epoch) {
            return Err(ValueError::invariant("document original cancellation changed issuer"));
        }
        let slot;
        {
            let mut inbox = registry.inbox.lock();
            let Some(index) = inbox.slots.iter().position(|slot| slot.request == identity.request && slot.sender.is_some()) else {
                return Ok(RetainedCloneStep::Complete(empty));
            };
            let entry = &inbox.slots[index];
            let demand = Self::cancel_receiver_bounded_demand(if entry.range.is_some() { entry.partial.capacity() } else { ORIGINAL_RECEIPT_BYTES });
            if entry.abandon || !entry.sender.as_ref().is_some_and(|sender| sender.owned_by_wake(wake))
                || !retained_clone_grant_admits(effect.grant(), demand) || !effect.performed(1)? {
                return Ok(RetainedCloneStep::Progress(empty));
            }
            slot = inbox.slots.swap_remove(index);
        }
        let released_bytes = slot.partial.capacity();
        drop(slot);
        Ok(RetainedCloneStep::Complete(RetainedCloneProgress { copied_items: 1, copied_bytes: size_of::<OriginalSlot>(), released_bytes, ..Default::default() }))
    }
}
