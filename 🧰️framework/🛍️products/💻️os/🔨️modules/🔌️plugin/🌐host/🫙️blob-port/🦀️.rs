//! 🫙️ The retained blob port of a command work: each [`BlobTransfer`] writes one content blob to the host or loads one from it
//! under the caller's grant, so computing, storing, progress and cancel stay one job. [`BlobDemand`] arms the load job that a
//! surface's `pending_effects` owes after a document opened or changed.
//!
//! The effects are the ordinary `blob-write` and `blob-load`; the channel does not change.

use std::{mem::size_of, task::Waker};

use semio_framework::kernel::{Effect, RequestId};
use semio_framework::{Fault, MediaType};
use semio_framework_job::{close_original_effect_step, OriginalSourceBinding, OriginalTurnFailure, StepContext};
use semio_framework_value::retirement::controlled::ControlledRetirement;
use semio_framework_value::{RetainedCloneProgress, RetainedWorkOutcome, RetainedWorkPoll, RetirementDemand, ValueError};

use crate::requests::SharedRequestReceiver;
use crate::{Host, HostBackend};

type Reply = Result<Vec<u8>, Fault>;

impl Host {
    /// ✂️ Gives up the pending blob request `id` of this instance.
    pub fn abandon_blob_request(&self, id: RequestId) -> bool {
        match &self.backend {
            HostBackend::Poll(registry) => registry.abandon_retained(id),
        }
    }

    /// 📤️ `blob_write` for a retained worker: the reply is the blob's address as text. `wake` runs when it arrives.
    pub fn blob_write_retained(&self, media_type: MediaType, bytes: Vec<u8>, wake: Waker) -> Result<(RequestId, SharedRequestReceiver), Fault> {
        self.blob_request_retained(wake, move |req| Effect::BlobWrite { req, media_type, bytes })
    }

    /// 📥️ `blob_load` for a retained worker: the reply is the blob's bytes. `wake` runs when they arrive.
    pub fn blob_load_retained(&self, hash: String, wake: Waker) -> Result<(RequestId, SharedRequestReceiver), Fault> {
        self.blob_request_retained(wake, move |req| Effect::BlobLoad { req, hash })
    }

    /// 📖️ Issues one range against the mounted document; the host independently checks custody.
    pub fn current_byte_range_retained(&self, request: CurrentByteRangeRequest, wake: Waker) -> Result<(RequestId, SharedRequestReceiver), Fault> {
        self.blob_request_retained(wake, move |req| Effect::CurrentByteRange { req, operation: request.operation, generation: request.generation, revision: request.revision, url: request.url, offset: request.offset, length: request.length })
    }

    fn blob_request_retained(&self, wake: Waker, build: impl FnOnce(RequestId) -> Effect) -> Result<(RequestId, SharedRequestReceiver), Fault> {
        let mut id = RequestId(0);
        let receiver = match &self.backend {
            HostBackend::Poll(registry) => registry.request_retained(wake, |req| {
                id = req;
                build(req)
            }),
        }?;
        Ok((id, receiver))
    }
}

/// 📏️ One range requested by the original mounted command.
pub struct CurrentByteRangeRequest {
    pub operation: u64,
    pub generation: u64,
    pub revision: [u8; 32],
    pub url: String,
    pub offset: u64,
    pub length: u32,
}

impl CurrentByteRangeRequest {
    /// 📦️ The maximum read covers one byte-tree chunk.
    pub const MAXIMUM_BYTES: u32 = semio_os_kernel::BYTE_CHUNK_BYTES as u32;
}

/// 🧾️ What one transfer asks of the host. The owned input leaves its slot only when the request is admitted.
pub enum BlobOrder<'a> {
    Write { media_type: MediaType, bytes: &'a mut Option<Vec<u8>> },
    Load { hash: &'a mut Option<String> },
    Link { address: &'a mut Option<String> },
    CurrentRange { request: &'a mut Option<CurrentByteRangeRequest> },
}

/// 📬️ One request and its reply, from [`Self::send`] through [`Self::settle`] and [`Self::reply`] to [`Self::close`].
///
/// A work that waits answers `ArtifactCommandWorkStep::Pending`. A cancelled or closing work calls [`Self::close`] until it
/// answers `true`: a pending request is given up at once. A transfer must be idle before it is dropped.
#[derive(Default)]
pub struct BlobTransfer {
    scope: Option<(OriginalSourceBinding, u64, u32)>,
    request: Option<RequestId>,
    receiver: Option<SharedRequestReceiver>,
    reply: Option<Reply>,
    retiring: Option<ControlledRetirement<Reply>>,
}

impl BlobTransfer {
    fn validate(&self, cx: &StepContext<'_>) -> Result<(), ValueError> {
        cx.original_source_parent()?;
        if self.scope.is_some_and(|(source, _, _)| !source.matches(cx)) { return Err(ValueError::invariant("blob transfer changed original Source")); }
        Ok(())
    }

    pub fn is_idle(&self) -> bool {
        self.receiver.is_none() && self.reply.is_none() && self.retiring.is_none()
    }

    /// ⏳️ Whether the host still owes the reply.
    pub fn waiting(&self) -> bool {
        self.reply.is_none() && self.receiver.as_ref().is_some_and(SharedRequestReceiver::is_pending)
    }

    /// 📨️ Issues the request on `host`. `false` leaves the input in its slot for a later turn.
    pub fn send(&mut self, host: &Host, order: BlobOrder<'_>, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        if !self.is_idle() {
            return Err(ValueError::invariant("blob transfer already holds a request").into());
        }
        cx.original_source_parent()?;
        let Some((registry, instance)) = (match &host.backend { HostBackend::Poll(registry) => registry.scope_identity() }) else { return Ok(false) };
        let moved = match &order {
            BlobOrder::Write { bytes, .. } => bytes.as_ref().map(Vec::capacity),
            BlobOrder::Load { hash } => hash.as_ref().map(String::capacity),
            BlobOrder::Link { address } => address.as_ref().map(String::capacity),
            BlobOrder::CurrentRange { request } => request.as_ref().map(|request| request.url.capacity()),
        }
        .ok_or_else(|| ValueError::invariant("blob transfer input is absent"))?;
        if let BlobOrder::Link { address } = &order {
            let address = address.as_ref().ok_or_else(|| ValueError::invariant("linked snapshot address is absent"))?;
            crate::validate_retained_link_address(address)?;
        }
        let input_copy = if matches!(&order, BlobOrder::CurrentRange { .. }) { size_of::<Option<CurrentByteRangeRequest>>() } else { 0 };
        let demand = RetirementDemand { copy_bytes: size_of::<Option<SharedRequestReceiver>>() + size_of::<Option<(OriginalSourceBinding, u64, u32)>>() + input_copy, capacity_bytes: SharedRequestReceiver::admission_capacity_bytes(), release_bytes: moved, depth: 1, ..Default::default() };
        if cx.is_cancelled() || cx.should_yield() || !cx.retained_work_can_enter(demand) {
            return Ok(false);
        }
        let wake = Waker::noop().clone();
        let (request, receiver) = match order {
            BlobOrder::Write { media_type, bytes } => host.blob_write_retained(media_type, bytes.take().unwrap_or_default(), wake),
            BlobOrder::Load { hash } => host.blob_load_retained(hash.take().unwrap_or_default(), wake),
            BlobOrder::Link { address } => {
                let link = address.take().ok_or_else(|| ValueError::invariant("linked snapshot address is absent"))?;
                host.blob_request_retained(wake, move |req| Effect::LinkResolve { req, link })
            },
            BlobOrder::CurrentRange { request } => host.current_byte_range_retained(request.take().ok_or_else(|| ValueError::invariant("byte range request is absent"))?, wake),
        }
        .map_err(|_| ValueError::invariant("blob request was refused"))?;
        self.request = Some(request);
        self.receiver = Some(receiver);
        self.scope = Some((OriginalSourceBinding::borrow(cx), registry, instance));
        spend(cx, demand, demand.capacity_bytes, demand.release_bytes)?;
        Ok(true)
    }

    /// 📥️ Advances toward the reply; `true` once [`Self::reply`] answers and the receiver is closed.
    pub fn settle(&mut self, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        if !self.is_idle() { self.validate(cx)?; }
        if self.reply.is_none() {
            let Some(receiver) = self.receiver.as_mut() else { return Ok(false) };
            self.reply = receiver.take_original(cx)?;
            if self.reply.is_none() && receiver.is_disconnected() {
                return Err(ValueError::invariant("blob reply was disconnected").into());
            }
            return Ok(false);
        }
        self.close_receiver(cx)?;
        Ok(self.receiver.is_none() && self.reply.is_some())
    }

    pub fn reply(&self) -> Option<Result<&[u8], &Fault>> {
        self.reply.as_ref().map(|reply| reply.as_ref().map(Vec::as_slice))
    }

    /// 📦️ Moves the settled reply to the exact original caller before this transfer retires.
    pub fn take_reply(&mut self, cx: &mut StepContext<'_>) -> Result<Option<Result<Vec<u8>, Fault>>, OriginalTurnFailure> {
        self.validate(cx)?;
        let demand = fixed(size_of::<Option<Reply>>());
        if self.receiver.is_some() || self.retiring.is_some() || self.reply.is_none() || cx.should_yield() || !cx.retained_work_can_enter(demand) {
            return Ok(None);
        }
        spend(cx, demand, 0, 0)?;
        self.request = None;
        self.scope = None;
        Ok(self.reply.take())
    }

    /// 📏️ Quotes the next [`Self::close`] action.
    pub fn close_demand(&self, body: usize) -> Result<RetirementDemand, ValueError> {
        if self.waiting() {
            return Ok(fixed(size_of::<Option<RequestId>>()));
        }
        if let Some(receiver) = self.receiver.as_ref() {
            return if receiver.terminal_is_empty() { Ok(fixed(size_of::<Option<SharedRequestReceiver>>())) } else { receiver.close_demands(body) };
        }
        if let Some(retiring) = self.retiring.as_ref() {
            return if retiring.terminal_is_empty() { Ok(fixed(size_of::<Option<ControlledRetirement<Reply>>>())) } else { retiring.next_demand(body) };
        }
        if self.reply.is_some() {
            return Ok(fixed(size_of::<Option<Reply>>() + size_of::<Option<ControlledRetirement<Reply>>>())); 
        }
        Ok(Default::default())
    }

    /// ♻️ One funded action toward an idle transfer; `true` once idle. Also the cancel path. `host` is the sending instance's.
    pub fn close(&mut self, host: &Host, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        if !self.is_idle() {
            self.validate(cx)?;
            let Some((registry, instance)) = (match &host.backend { HostBackend::Poll(registry) => registry.scope_identity() }) else { return Ok(false) };
            if self.scope.is_none_or(|(_, expected, owner)| (registry, instance) != (expected, owner)) { return Err(ValueError::invariant("blob transfer changed actor registry or instance").into()); }
        }
        if self.waiting() {
            let demand = self.close_demand(0)?;
            if cx.retirement_should_yield() || !cx.retained_work_can_enter(demand) {
                return Ok(false);
            }
            if self.request.is_some_and(|request| host.abandon_blob_request(request)) {
                self.request = None;
                spend(cx, demand, 0, 0)?;
            }
            return Ok(false);
        }
        if self.receiver.is_some() {
            self.close_receiver(cx)?;
            return Ok(self.is_idle());
        }
        let body = cx.retained_grant().maximum_copy_bytes;
        let demand = self.close_demand(body)?;
        if cx.retirement_should_yield() || !cx.retained_work_can_enter(demand) {
            return Ok(self.is_idle());
        }
        if let Some(retiring) = self.retiring.as_mut() {
            if retiring.terminal_is_empty() {
                self.retiring = None;
                spend(cx, demand, 0, 0)?;
            } else {
                close_original_effect_step(cx, demand, |effect| retiring.step(body, effect))?;
            }
        } else if let Some(reply) = self.reply.take() {
            self.retiring = Some(ControlledRetirement::retain(reply));
            spend(cx, demand, 0, 0)?;
        }
        Ok(self.is_idle())
    }

    fn close_receiver(&mut self, cx: &mut StepContext<'_>) -> Result<(), OriginalTurnFailure> {
        let body = cx.retained_grant().maximum_copy_bytes;
        let Some(receiver) = self.receiver.as_mut() else { return Ok(()) };
        let demand = if receiver.terminal_is_empty() { fixed(size_of::<Option<SharedRequestReceiver>>()) } else { receiver.close_demands(body)? };
        if cx.retirement_should_yield() || !cx.retained_work_can_enter(demand) {
            return Ok(());
        }
        if receiver.terminal_is_empty() {
            self.receiver = None;
            return spend(cx, demand, 0, 0);
        }
        close_original_effect_step(cx, demand, |effect| {
            let result = receiver.close_step(effect);
            RetainedWorkPoll::Complete(RetainedWorkOutcome { result, work: effect.performed_work() })
        })?;
        Ok(())
    }
}

/// 🔔️ Arms one load job per document revision. A cancelled load stays armed, so it does not restart by itself.
#[derive(Clone, Copy, Debug, Default)]
pub struct BlobDemand {
    armed: Option<[u8; 32]>,
}

impl BlobDemand {
    /// 🎯️ `true` exactly when the caller has to dispatch its load command now.
    pub fn arm(&mut self, revision: [u8; 32], missing: bool) -> bool {
        if !missing || self.armed == Some(revision) {
            return false;
        }
        self.armed = Some(revision);
        true
    }

    /// 🔁️ The user asks again after a cancel or a failure.
    pub fn retry(&mut self) {
        self.armed = None;
    }
}

fn fixed(copy_bytes: usize) -> RetirementDemand {
    RetirementDemand { copy_bytes, depth: 1, ..Default::default() }
}

fn spend(cx: &mut StepContext<'_>, demand: RetirementDemand, capacity: usize, release: usize) -> Result<(), OriginalTurnFailure> {
    cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, retained_capacity_bytes: capacity, released_bytes: release })?;
    cx.consume_fuel(1);
    Ok(())
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
