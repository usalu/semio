//! 📮️ MICROKERNEL-POOLED-ACTOR-PLUGIN-RUNTIME (A2, design-abi.md §4). `host::request(build) ->
//! impl Future<Output = Result<Vec<u8>, Fault>>` — allocates a `RequestId` FIRST (so `build` can
//! embed it into the `Effect` it constructs — every completable `Effect` variant carries its own
//! `req` field), pushes the effect onto the outbound queue `reactor::poll` drains into
//! `turn-result.effects`, and parks the calling task's waker until `Event::Completed{req, result}`
//! (or `Event::HttpChunk`/`JobProgress`/`JobCompleted` for the streaming variants) arrives on a
//! later `poll` call and resolves it.
//!
//! Uses the REAL `semio_framework::kernel::{Effect, RequestId}` (packet A3 landed these in
//! `🎠️kernel/🦀️.rs` while this packet was in flight — confirmed present via
//! `grep -n "^pub enum Effect" 🧰️framework/🔨️modules/🎠️kernel/🦀️.rs` before this file was
//! written) — not a stand-in.

use semio_framework::kernel::{Effect, RequestId};
use semio_framework::Fault;
use std::cell::RefCell;
use std::collections::VecDeque;
use std::future::Future;
use std::pin::Pin;
use std::rc::Rc;
use std::sync::{Arc, atomic::{AtomicU64, Ordering}};
use std::task::{Context, Poll, Waker};

#[path = "🎯️cancel-exact/🦀️.rs"]
mod cancel_exact;
#[path = "🫴️retained/🦀️.rs"]
mod retained;
pub use retained::SharedRequestReceiver;
#[path = "📨️original-ingress/🦀️.rs"]
mod original_ingress;
pub(crate) use original_ingress::{OriginalRequest, RetainedRegistryScope};
use original_ingress::OriginalRegistry;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct RequestCancellationKey { registry: u64, instance: u32, id: u64 }

/// 🎯️ The exact marked actor request and the Source authorized to retire it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RequestCancellationIdentity { registry: u64, instance: u32, id: u64, issuer: semio_framework_value::retained_clone::OriginalSourceTurnIssuerIdentity }

enum Slot {
    Shared { sender: retained::SharedRequestSender, partial: Vec<u8>, cancel_partial: Option<semio_framework_value::retirement::controlled::ControlledRetirement<Vec<u8>>>, cancel_effect: Option<semio_framework_value::retirement::controlled::ControlledRetirement<Effect>>, queue_scan: u128, queue_limit: Option<u128> },
    Receiving,
    Pending {
        waker: Option<Waker>,
        partial: Vec<u8>,
    },
    Ready {
        result: Result<Vec<u8>, Fault>,
    },
    /// 🔁️ A REDISPATCH slot instead of a parked future: no `Waker`, no `RequestFuture`, no task.
    /// `Event::Completed { req, .. }` for this id is answered by dispatching `response_action` back
    /// into the owning app instance with the outcome, not by waking anything — see
    /// `RequestRegistry::request_continuation`.
    ///
    /// 📄️ `partial` is the answer's PROLOGUE pages: a host answer larger than
    /// `GUEST_CONTIGUOUS_REQUEST_CEILING_BYTES` arrives as `Event::HttpChunk` pages
    /// (`append_continuation_chunk`) and the terminal page rides the `Event::Completed` that
    /// answers the request, so `Event::Completed` stays THE one completion door for a `req`.
    /// `Err` is a POISONED accumulator — the pages already overran
    /// `GUEST_HOST_ANSWER_CEILING_BYTES`, and that fault is what the completion delivers instead of
    /// the assembled bytes.
    Continuation {
        response_action: String,
        request_json: String,
        partial: Result<Vec<u8>, Fault>,
    },
}

#[doc(hidden)]
pub const REQUEST_SLOTS: usize = 1_024;
const REQUEST_OUTBOUND_SLOTS: usize = 1_024;
const REQUEST_SLOT_WORDS: usize = REQUEST_SLOTS / u64::BITS as usize;
static NEXT_REGISTRY_ID: AtomicU64 = AtomicU64::new(1);

/// 🪪️ An open request allocated by one exact actor registry and app instance.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OriginalOpenIdentity {
    registry: u64,
    instance: u32,
    request: RequestId,
    epoch: u64,
}

impl OriginalOpenIdentity {
    /// 🧾️ Compares a host reconciliation receipt to the issued open request number.
    pub fn matches_receipt(self, open_req: u64) -> bool { self.request.0 == open_req }
}

struct SlotEntry {
    id: u64,
    instance: u32,
    document_original: bool,
    value: Slot,
}

struct OutboundEntry { sequence: u128, value: Option<(u32, Effect)> }

struct Inner {
    identity: u64,
    slots: Box<[std::mem::MaybeUninit<SlotEntry>]>,
    occupied: [u64; REQUEST_SLOT_WORDS],
    /// 📤️ Effects allocated via `request()` since the last `drain()` — `reactor::poll` moves these
    /// into `turn-result.effects` (subject to `budget.max-effects`; overflow carries over to the
    /// next turn, see design-abi.md §4's `EffectSink` note).
    outbound: std::mem::ManuallyDrop<VecDeque<OutboundEntry>>,
    outbound_next: u128,
    pub(crate) allocation_admitted: bool,
}

impl Inner {
    pub(crate) fn new() -> Self {
        let mut slots = Vec::new();
        let slots_admitted = slots.try_reserve_exact(REQUEST_SLOTS).is_ok();
        if slots_admitted {
            slots.resize_with(REQUEST_SLOTS, std::mem::MaybeUninit::uninit);
        }
        let mut outbound = VecDeque::new();
        let outbound_admitted = outbound.try_reserve_exact(REQUEST_OUTBOUND_SLOTS).is_ok();
        let identity = NEXT_REGISTRY_ID.fetch_update(Ordering::Relaxed, Ordering::Relaxed, |id| id.checked_add(1)).expect("request registry identity exhausted");
        Self { identity, slots: slots.into_boxed_slice(), occupied: [0; REQUEST_SLOT_WORDS], outbound: std::mem::ManuallyDrop::new(outbound), outbound_next: 0, allocation_admitted: slots_admitted && outbound_admitted }
    }

    fn enqueue(&mut self, instance: u32, effect: Effect) {
        let sequence = self.outbound_next;
        self.outbound_next = sequence.checked_add(1).expect("request queue position exhausted");
        self.outbound.push_back(OutboundEntry { sequence, value: Some((instance, effect)) });
    }

    fn outbound_before(&self, sequence: u128, limit: u128) -> Option<usize> {
        let index = self.outbound.partition_point(|entry| entry.sequence < sequence);
        self.outbound.get(index).filter(|entry| entry.sequence < limit).map(|_| index)
    }

    fn index(id: u64) -> usize {
        id as usize % REQUEST_SLOTS
    }

    fn occupied(&self, index: usize) -> bool {
        self.occupied[index / u64::BITS as usize] & (1u64 << (index % u64::BITS as usize)) != 0
    }

    fn set_occupied(&mut self, index: usize, occupied: bool) {
        let word = &mut self.occupied[index / u64::BITS as usize];
        let mask = 1u64 << (index % u64::BITS as usize);
        if occupied {
            *word |= mask;
        } else {
            *word &= !mask;
        }
    }

    /// 🔎️ SAFETY: occupancy is set only after `write` and cleared before `assume_init_read`.
    fn get_at(&self, index: usize) -> Option<&SlotEntry> {
        if !self.occupied(index) {
            return None;
        }
        self.slots.get(index).map(|slot| unsafe { slot.assume_init_ref() })
    }

    /// ✏️ SAFETY: occupancy is set only after `write` and cleared before `assume_init_read`.
    fn get_at_mut(&mut self, index: usize) -> Option<&mut SlotEntry> {
        if !self.occupied(index) {
            return None;
        }
        self.slots.get_mut(index).map(|slot| unsafe { slot.assume_init_mut() })
    }

    fn get(&self, id: u64) -> Option<&SlotEntry> {
        self.get_at(Self::index(id)).filter(|entry| entry.id == id)
    }

    fn get_mut(&mut self, id: u64) -> Option<&mut SlotEntry> {
        self.get_at_mut(Self::index(id)).filter(|entry| entry.id == id)
    }

    /// 🫳️ SAFETY: exact identity and occupancy were checked, and occupancy is now cleared.
    fn take(&mut self, id: u64) -> Option<SlotEntry> {
        let index = Self::index(id);
        if self.get_at(index).is_none_or(|entry| entry.id != id) {
            return None;
        }
        self.set_occupied(index, false);
        Some(unsafe { self.slots[index].assume_init_read() })
    }

    fn insert_admitted(&mut self, entry: SlotEntry) {
        let index = Self::index(entry.id);
        debug_assert!(self.allocation_admitted && !self.occupied(index));
        self.slots[index].write(entry);
        self.set_occupied(index, true);
    }

    /// 🔁️ The replace-and-take-waker step `resolve`/`append_chunk` both need — factored out so the
    /// chunk-reassembly cap/done paths reuse the EXACT same resolution mechanics `resolve` already
    /// had, rather than a second hand-rolled copy.
    /// 🚫️async: E1 pure in-memory slot mutation consumed by `RequestRegistry`'s sync API below — R9.
    fn complete(&mut self, id: u64, result: Result<Vec<u8>, Fault>) -> Option<Waker> {
        match self.get_mut(id).filter(|entry| !entry.document_original).map(|entry| &mut entry.value) {
            Some(slot @ Slot::Pending { .. }) => {
                let Slot::Pending { waker, .. } = std::mem::replace(slot, Slot::Ready { result }) else { unreachable!() };
                waker
            }
            _ => None,
        }
    }
}

impl Drop for Inner {
    fn drop(&mut self) {}
}

/// 📮️ One shared queue per actor (today: one actor per app instance is the default granularity —
/// design-abi.md §4 — so `instance_of` is future-proofing for the opt-in multi-instance actor, not
/// a change in today's fan-out). `instance`: which instance THIS HANDLE tags newly allocated
/// requests with — `RequestRegistry::new()`/`Default` default to instance 0 (the bare per-actor
/// registry `⚛️reactor`'s `REGISTRY` thread-local holds); `for_instance` mints a handle sharing the
/// SAME underlying queue but tagging its own allocations, which is what
/// `⚛️reactor::host_for_instance(instance)` hands to each `TaskCtx`.
#[derive(Clone)]
pub struct RequestRegistry {
    inner: Rc<RefCell<Inner>>,
    retained: Arc<OriginalRegistry>,
    instance: u32,
}

impl Default for RequestRegistry {
    fn default() -> Self {
        let inner = Inner::new();
        let retained = Arc::new(OriginalRegistry::new(inner.identity));
        Self { inner: Rc::new(RefCell::new(inner)), retained, instance: 0 }
    }
}

/// 🔁️ What `RequestRegistry::take_continuation` hands back: the app instance that asked for the
/// extension invocation, the app command its outcome must be dispatched into, and the request
/// object that was sent (the app's only correlation handle).
#[derive(semio_framework_value::RetireOwned)]
pub struct ExtensionContinuation {
    pub instance: u32,
    pub response_action: String,
    pub request_json: String,
    #[doc(hidden)]
    pub partial: Result<Vec<u8>, Fault>,
}

impl ExtensionContinuation {
    /// 📄️ Joins the prologue pages this request already accumulated with the terminal page the
    /// completion carries. A poisoned accumulator wins over both — the answer overran the declared
    /// ceiling and the app must see that fault, not a truncated body — and an untouched accumulator
    /// hands `terminal` straight back, so the ordinary one-page answer allocates nothing extra.
    pub fn into_response(self, terminal: Result<Vec<u8>, Fault>) -> (u32, String, String, Result<Vec<u8>, Fault>) {
        let Self { instance, response_action, request_json, partial } = self;
        (instance, response_action, request_json, Self::assemble(partial, terminal))
    }

    fn assemble(partial: Result<Vec<u8>, Fault>, terminal: Result<Vec<u8>, Fault>) -> Result<Vec<u8>, Fault> {
        let pages = match partial {
            Err(poisoned) => return Err(poisoned),
            Ok(pages) if pages.is_empty() => return terminal,
            Ok(pages) => pages,
        };
        terminal.map(|tail| {
            let mut assembled = pages;
            assembled.extend_from_slice(&tail);
            assembled
        })
    }
}

fn append_body_page(partial: &mut Vec<u8>, bytes: &[u8], cap: usize) -> Result<(), Fault> {
    let total = partial.len().checked_add(bytes.len()).filter(|total| *total <= cap).ok_or_else(||
        Fault::new(semio_framework::FaultOrigin::Plugin, semio_framework::FaultCode::new("plugin.request-registry.body-too-large"), format!("http/blob body exceeded the {cap}-byte instance quota (message_bytes)"))
    )?;
    if total > partial.capacity() {
        let target = total.max(partial.capacity().saturating_mul(2).min(cap));
        partial.try_reserve_exact(target - partial.len()).map_err(|_| Fault::new(
            semio_framework::FaultOrigin::Plugin, semio_framework::FaultCode::new("plugin.request-registry.body-allocation"), "http/blob body allocation was refused",
        ))?;
    }
    partial.extend_from_slice(bytes);
    Ok(())
}

/// 📬️ Why an answer remains with its original donor.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ReplyDeliveryRefusal {
    /// ⏳️ The receiver is borrowed this turn. Retry with the same donor.
    Busy,
    /// 🚪️ This delivery has no accepting receiver.
    Unavailable,
}

/// 📄️ What [`RequestRegistry::append_continuation_chunk`] did with one prologue page.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ContinuationChunkStep {
    /// 🚫️ `id` names no continuation — the caller falls through to the parked-future chunk path.
    Foreign,
    /// 📄️ The page was accumulated (or refused into the slot's poison, which the completion reports).
    Accumulated,
}

pub struct RequestCloseCursor {
    instance: u32,
    #[doc(hidden)]
    pub index: usize,
    outbound_scan: u128,
    outbound_limit: Option<u128>,
    retained_epoch: u64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RequestCloseStep {
    Pending,
    Complete,
}

impl RequestRegistry {
    pub fn new() -> Self {
        Self::default()
    }

    /// 🏷️ Returns the actor instance whose requests this handle allocates.
    pub fn instance_id(&self) -> u32 { self.instance }

    pub(crate) fn scope_identity(&self) -> Option<(u64, u32)> { self.inner.try_borrow().ok().map(|inner| (inner.identity, self.instance)) }

    /// 🧵️ A handle over the SAME underlying queue/slots (ids stay globally unique — there is still
    /// only one counter), but every request IT allocates is tagged as belonging to `instance`. See
    /// the struct doc for why this exists instead of a per-request `instance` parameter on
    /// `request()` itself: `request()`'s signature is a live cross-crate contract
    /// (`🌐host/🦀️.rs`'s `Host::call`) this packet must not break.
    pub fn for_instance(&self, instance: u32) -> Self {
        Self { inner: self.inner.clone(), retained: self.retained.clone(), instance }
    }

    /// 🪪️ Checks actor and instance custody without allocating or waiting on a borrowed registry.
    pub fn owns_retained_receiver(&self, receiver: &SharedRequestReceiver) -> Option<bool> { self.inner.try_borrow().ok().map(|inner| receiver.belongs_to(inner.identity, self.instance)) }

    pub(crate) fn retained_scope(&self) -> RetainedRegistryScope { self.retained.scope(self.instance) }

    /// 🔮️ Allocates a `RequestId`, calls `build(id)` to construct the `Effect` (every completable
    /// variant embeds its own `req: RequestId`), queues it for the next `turn-result.effects`
    /// drain, and returns a future that resolves once `resolve(id, ...)` is called from the
    /// `Event::Completed` (or job/http-chunk) routing step of `poll`.
    /// 📨️ Mints one actor-owned request whose reply can be received by a Send retained job.
    pub fn request_retained(&self, wake: Waker, build: impl FnOnce(RequestId) -> Effect) -> Result<SharedRequestReceiver, Fault> {
        self.request_retained_with_wake(Some(wake), build)
    }

    /// 💤️ Mints a retained request without a wake callback, permitting exact cancellation.
    pub fn request_retained_inert(&self, build: impl FnOnce(RequestId) -> Effect) -> Result<SharedRequestReceiver, Fault> {
        self.request_retained_with_wake(None, build)
    }

    fn request_retained_with_wake(&self, wake: Option<Waker>, build: impl FnOnce(RequestId) -> Effect) -> Result<SharedRequestReceiver, Fault> {
        let mut inner = self.inner.borrow_mut();
        let raw = self.retained.next_request();
        if raw == 0 || !inner.allocation_admitted || inner.outbound.len() >= REQUEST_OUTBOUND_SLOTS || inner.occupied(Inner::index(raw)) {
            return Err(Fault::new(semio_framework::FaultOrigin::Plugin, semio_framework::FaultCode::new("plugin.request-registry.capacity"), "fixed request authority is saturated"));
        }
        let effect = build(RequestId(raw));
        let document_original = matches!(effect, Effect::DocumentOriginalOpen { .. } | Effect::DocumentOriginalPoll { .. } | Effect::DocumentOriginalRead { .. } | Effect::DocumentOriginalClose { .. } | Effect::DocumentOriginalAbandon { .. });
        let open = matches!(effect, Effect::DocumentOriginalOpen { .. })
            .then_some(OriginalOpenIdentity { registry: inner.identity, instance: self.instance, request: RequestId(raw), epoch: 0 });
        let key = (!document_original && wake.is_none() && cancel_exact::request_id(&effect) == Some(raw)).then_some(RequestCancellationKey { registry: inner.identity, instance: self.instance, id: raw });
        let (sender, receiver) = retained::pair(wake, open, open, key);
        inner.insert_admitted(SlotEntry { id: raw, instance: self.instance, document_original, value: Slot::Shared { sender, partial: Vec::new(), cancel_partial: None, cancel_effect: None, queue_scan: 0, queue_limit: None } });
        inner.enqueue(self.instance, effect);
        Ok(receiver)
    }

    pub fn request(&self, build: impl FnOnce(RequestId) -> Effect) -> RequestFuture {
        let mut inner = self.inner.borrow_mut();
        let raw = self.retained.next_request();
        if raw == 0 || !inner.allocation_admitted || inner.outbound.len() >= REQUEST_OUTBOUND_SLOTS || inner.occupied(Inner::index(raw)) {
            return RequestFuture { registry: self.inner.clone(), id: 0, admission_failed: true };
        }
        let effect = build(RequestId(raw));
        inner.insert_admitted(SlotEntry { id: raw, instance: self.instance, document_original: false, value: Slot::Pending { waker: None, partial: Vec::new() } });
        inner.enqueue(self.instance, effect);
        RequestFuture { registry: self.inner.clone(), id: raw, admission_failed: false }
    }

    /// 🔁️ The REDISPATCH twin of [`RequestRegistry::request`]: allocates a `RequestId` from the
    /// SAME counter (so a continuation id can never collide with a parked future's), calls
    /// `build(id)` to construct the effect, queues it for the next `turn-result.effects` drain, and
    /// records `response_action`/`request_json` against the id instead of parking a future.
    ///
    /// 🎯️ Why this exists rather than `request(..).await` inside a guest task: `ArtifactApp::handle`
    /// is a pure synchronous reducer and the `AsyncTask` lane it would need is fail-closed
    /// (`dispatch_emit` rejects a non-empty `Emit::tasks`), so a plugin has no place to hold a
    /// `RequestFuture` across turns. The continuation carries the SAME semantics — one effect out,
    /// one `Event::Completed` back, exactly once — with the resumption expressed as a follow-up
    /// dispatch (Elm's Msg-from-Cmd) instead of a parked waker.
    ///
    /// `request_json` is retained because it is the ONLY correlation the app gets: the response
    /// action is dispatched with the original request object's own fields (a `nodeHash`, a handle,
    /// an operator id) merged with the outcome — see `reactor::extension_response_args`.
    pub fn request_continuation(&self, response_action: String, request_json: String, build: impl FnOnce(RequestId) -> Effect) -> Result<RequestId, Fault> {
        let mut inner = self.inner.borrow_mut();
        let raw = self.retained.next_request();
        if raw == 0 || !inner.allocation_admitted || inner.outbound.len() >= REQUEST_OUTBOUND_SLOTS || inner.occupied(Inner::index(raw)) {
            return Err(Fault::new(semio_framework::FaultOrigin::Plugin, semio_framework::FaultCode::new("plugin.request-registry.capacity"), "fixed request authority is saturated"));
        }
        let effect = build(RequestId(raw));
        inner.insert_admitted(SlotEntry { id: raw, instance: self.instance, document_original: false, value: Slot::Continuation { response_action, request_json, partial: Ok(Vec::new()) } });
        inner.enqueue(self.instance, effect);
        Ok(RequestId(raw))
    }

    /// 🔕️ Queues a fire-and-forget effect under [`semio_framework::kernel::extension_routing::EXTENSION_NOTIFICATION_REQUEST`]: no slot waits for an answer.
    pub fn request_notification(&self, build: impl FnOnce(RequestId) -> Effect) -> Result<RequestId, Fault> {
        let mut inner = self.inner.borrow_mut();
        if !inner.allocation_admitted || inner.outbound.len() >= REQUEST_OUTBOUND_SLOTS {
            return Err(Fault::new(semio_framework::FaultOrigin::Plugin, semio_framework::FaultCode::new("plugin.request-registry.capacity"), "fixed request authority is saturated"));
        }
        let id = RequestId(semio_framework::kernel::extension_routing::EXTENSION_NOTIFICATION_REQUEST);
        inner.enqueue(self.instance, build(id));
        Ok(id)
    }

    /// 📄️ Accumulates ONE prologue page of `id`'s answer, refusing a page over
    /// [`semio_framework_trace::GUEST_CONTIGUOUS_REQUEST_CEILING_BYTES`] and an assembled body over
    /// [`semio_framework_trace::GUEST_HOST_ANSWER_CEILING_BYTES`] into the slot's poison rather than
    /// growing the guest further. Returns [`ContinuationChunkStep::Foreign`] when `id` is not a
    /// continuation, which is the caller's signal to fall through to [`Self::append_chunk`].
    ///
    /// 🧨️ The page bound is the reason this exists: the host lowers a `pack` into the guest with
    /// ONE `cabi_realloc`, and a block the guest allocator refuses is not a fault anybody can
    /// report — it aborts the actor before guest code runs
    /// (ticket 26/09/09/PROCEDURAL-3D-END-TO-END). A refused page here is a fault the app SEES.
    pub fn append_continuation_chunk(&self, id: RequestId, bytes: &[u8]) -> ContinuationChunkStep {
        let mut inner = self.inner.borrow_mut();
        let Some(Slot::Continuation { partial, .. }) = inner.get_mut(id.0).map(|entry| &mut entry.value) else {
            return ContinuationChunkStep::Foreign;
        };
        let refusal = if bytes.len() > semio_framework_trace::GUEST_CONTIGUOUS_REQUEST_CEILING_BYTES {
            Some(format!("answer page of {} B exceeds the {}-byte contiguous-request ceiling", bytes.len(), semio_framework_trace::GUEST_CONTIGUOUS_REQUEST_CEILING_BYTES))
        } else if partial.as_ref().map_or(0, |pages| pages.len()).saturating_add(bytes.len()) > semio_framework_trace::GUEST_HOST_ANSWER_CEILING_BYTES {
            Some(format!("assembled answer exceeds the {}-byte host-answer ceiling", semio_framework_trace::GUEST_HOST_ANSWER_CEILING_BYTES))
        } else {
            None
        };
        match refusal {
            Some(reason) => *partial = Err(Fault::new(semio_framework::FaultOrigin::Plugin, semio_framework::FaultCode::new("plugin.request-registry.answer-too-large"), reason)),
            None => {
                if let Ok(pages) = partial {
                    pages.extend_from_slice(bytes);
                }
            }
        }
        ContinuationChunkStep::Accumulated
    }

    /// 🔁️ Removes and returns `id`'s continuation, if it has one. `None` for a parked-future slot,
    /// an already-taken continuation, an unknown id, or one swept by `cancel_instance_step` — all
    /// of which the caller answers by falling through to the ordinary `resolve` path.
    pub fn take_continuation(&self, id: RequestId) -> Option<ExtensionContinuation> {
        let mut inner = self.inner.borrow_mut();
        if !matches!(inner.get(id.0).map(|entry| &entry.value), Some(Slot::Continuation { .. })) {
            return None;
        }
        let entry = inner.get_mut(id.0)?;
        let instance = entry.instance;
        match std::mem::replace(&mut entry.value,Slot::Receiving) {
            Slot::Continuation { response_action, request_json, partial } => Some(ExtensionContinuation { instance, response_action, request_json, partial }),
            _ => None,
        }
    }

    /// 🔎️ Quotes the resident continuation identity without transferring its original fields.
    #[doc(hidden)]
    pub fn continuation_instance(&self,id:RequestId)->Option<u32>{
        let inner=self.inner.borrow();
        inner.get(id.0).filter(|entry|matches!(entry.value,Slot::Continuation{..})).map(|entry|entry.instance)
    }

    /// 🧾️ Quotes a parked request without consuming its original prologue or waker.
    #[doc(hidden)]
    pub fn pending_instance(&self,id:RequestId)->Option<u32>{self.inner.borrow().get(id.0).filter(|entry|!entry.document_original&&matches!(entry.value,Slot::Pending{..}|Slot::Shared{..})).map(|entry|entry.instance)}

    /// 📥️ Transfers only the admitted request prologue while its original slot remains occupied.
    #[doc(hidden)]
    pub fn take_pending_partial(&self,id:RequestId)->Option<Vec<u8>>{match &mut self.inner.borrow_mut().get_mut(id.0).filter(|entry| !entry.document_original)?.value{Slot::Pending{partial,..}=>Some(std::mem::take(partial)),Slot::Shared{sender,partial,..} if !sender.is_cancelled()=>Some(std::mem::take(partial)),_=>None}}

    /// 📨️ Hands the funded result to the same parked request without consuming a refused donor.
    #[doc(hidden)]
    pub fn resolve_original(&self, id: RequestId, result: &mut Option<Result<Vec<u8>, Fault>>) -> Result<(), ReplyDeliveryRefusal> {
        let wake = {
            let mut inner = self.inner.borrow_mut();
            let entry = inner.get_mut(id.0).filter(|entry| !entry.document_original).ok_or(ReplyDeliveryRefusal::Unavailable)?;
            match &mut entry.value {
                Slot::Shared { sender, partial, .. } if partial.is_empty() => {
                    let wake = sender.receive_deferred(result)?;
                    entry.value = Slot::Receiving;
                    wake
                }
                Slot::Pending { partial, waker } if partial.is_empty() => {
                    let result = result.take().ok_or(ReplyDeliveryRefusal::Unavailable)?;
                    let wake = waker.take();
                    entry.value = Slot::Ready { result };
                    wake
                }
                _ => return Err(ReplyDeliveryRefusal::Unavailable),
            }
        };
        if let Some(wake) = wake { wake.wake(); }
        Ok(())
    }

    /// ♻️ Releases the original redispatch occupancy after decoder, publication and source return.
    #[doc(hidden)]
    pub fn release_completed(&self,id:RequestId){let mut inner=self.inner.borrow_mut();if inner.get(id.0).is_some_and(|entry|!entry.document_original&&matches!(entry.value,Slot::Receiving)){inner.take(id.0);}}

    /// 📖️ Identifies the instance awaiting a document-original completion.
    /// 🎯️ Identifies a live single-completion byte range owned by the original ingress.
    pub fn current_range_pending_instance(&self, id: RequestId) -> Option<u32> { self.retained.current_range_instance(id) }

    pub fn original_pending_instance(&self, id: RequestId) -> Option<u32> {
        self.retained.instance(id, true).or_else(|| {
            self.inner.borrow().get(id.0).filter(|entry| entry.document_original && matches!(entry.value, Slot::Shared { .. })).map(|entry| entry.instance)
        })
    }

    /// 📄️ Transfers the prologue held by the exact document-original slot.
    pub fn take_original_pending_partial(&self, id: RequestId) -> Option<Vec<u8>> {
        if self.retained.instance(id, true).is_some() { return Some(Vec::new()); }
        let mut inner = self.inner.borrow_mut();
        let entry = inner.get_mut(id.0).filter(|entry| entry.document_original)?;
        let Slot::Shared { partial, .. } = &mut entry.value else { return None };
        Some(std::mem::take(partial))
    }

    fn handoff_document_original(&self, id: RequestId, result: &mut Option<Result<Vec<u8>, Fault>>) -> Result<Option<Waker>, ReplyDeliveryRefusal> {
        if let Some(outcome) = self.retained.accept(id, result) { return outcome; }
        let mut inner = self.inner.borrow_mut();
        let entry = inner.get_mut(id.0).filter(|entry| entry.document_original).ok_or(ReplyDeliveryRefusal::Unavailable)?;
        let Slot::Shared { sender, partial, .. } = &mut entry.value else { return Err(ReplyDeliveryRefusal::Unavailable); };
        if !partial.is_empty() { return Err(ReplyDeliveryRefusal::Unavailable); }
        let wake = sender.receive_deferred(result)?;
        entry.value = Slot::Receiving;
        Ok(wake)
    }

    /// 🧾️ Moves an original receipt to its exact parked worker and returns its deferred wake.
    pub fn accept_document_original(&self, id: RequestId, result: &mut Option<Result<Vec<u8>, Fault>>) -> Result<Option<Waker>, Fault> {
        self.handoff_document_original(id, result).map_err(|refusal| {
            let (code, message) = match refusal {
                ReplyDeliveryRefusal::Busy => ("plugin.document-original.receipt-busy", "document original reply receiver is borrowed"),
                ReplyDeliveryRefusal::Unavailable => ("plugin.document-original.receipt-refused", "document original reply has no accepting request"),
            };
            Fault::new(semio_framework::FaultOrigin::Plugin, semio_framework::FaultCode::new(code), message)
        })
    }

    /// 🔔️ Delivers an original receipt and wakes its exact parked worker.
    pub fn resolve_document_original(&self, id: RequestId, result: &mut Option<Result<Vec<u8>, Fault>>) -> Result<(), ReplyDeliveryRefusal> {
        if let Some(wake) = self.handoff_document_original(id, result)? { wake.wake(); }
        Ok(())
    }

    /// ♻️ Returns the completed original slot when its donated input is retired.
    pub fn release_document_original(&self, id: RequestId) {
        self.retained.release(id);
        let mut inner = self.inner.borrow_mut();
        if inner.get(id.0).is_some_and(|entry| entry.document_original && matches!(entry.value, Slot::Receiving)) {
            inner.take(id.0);
        }
    }

    /// ✅️ Called from `poll`'s event-routing step when `Event::Completed{req, result}` (or an
    /// equivalent streaming completion) arrives. Wakes the parked task if one was already polled
    /// once (a request resolved before its future is ever polled just sits `Ready`).
    pub fn resolve(&self, id: RequestId, result: Result<Vec<u8>, Fault>) {
        if matches!(self.inner.borrow().get(id.0).map(|entry| &entry.value), Some(Slot::Shared { .. })) {
            let mut result=Some(result);
            if self.resolve_original(id,&mut result).is_ok() { self.release_completed(id); }
            return;
        }
        let mut inner = self.inner.borrow_mut();
        let waker = inner.complete(id.0, result);
        drop(inner);
        if let Some(waker) = waker {
            waker.wake();
        }
    }

    /// 🌊️ Accumulates a bounded chunk and keeps the terminal event's bytes borrowed while its receiver is busy.
    pub fn append_chunk(&self, id: RequestId, bytes: &[u8], done: bool, cap: usize) -> Result<(), ReplyDeliveryRefusal> {
        let mut inner = self.inner.borrow_mut();
        let wake = match inner.get_mut(id.0).map(|entry| &mut entry.value) {
            Some(Slot::Pending { partial, .. }) => {
                let result = match append_body_page(partial, bytes, cap) {
                    Ok(()) if !done => return Ok(()),
                    Ok(()) => Ok(std::mem::take(partial)),
                    Err(fault) => Err(fault),
                };
                inner.complete(id.0, result)
            }
            Some(Slot::Shared { sender, partial, .. }) if !sender.is_cancelled() => {
                let wake = if done {
                    sender.deliver_deferred(|| Some(append_body_page(partial, bytes, cap).map(|()| std::mem::take(partial))))?
                } else {
                    let Err(fault) = append_body_page(partial, bytes, cap) else { return Ok(()); };
                    sender.deliver_deferred(|| Some(Err(fault)))?
                };
                inner.take(id.0);
                wake
            }
            _ => return Ok(()),
        };
        drop(inner);
        if let Some(waker) = wake { waker.wake(); }
        Ok(())
    }

    /// 🏷️ Which instance's `for_instance` handle allocated `id` — `append_chunk`'s caller
    /// (`⚛️reactor/🦀️.rs`'s `Event::HttpChunk` routing step) uses this to look up the
    /// owning instance's `QuotaSchema.message_bytes` cap. `None` once the slot is gone (already
    /// resolved or cancelled), same lifetime as every other per-id lookup here.
    pub fn instance_of(&self, id: RequestId) -> Option<u32> {
        self.retained.instance(id, false).or_else(|| self.inner.borrow().get(id.0).map(|entry| entry.instance))
    }

    /// 🔥️ Fire-and-forget: queues `effect` (a variant with no `req`/no completion — `Notify`,
    /// `ClipboardWrite`, `Navigate`, ...) without allocating a `RequestId` or parking anything.
    pub fn emit(&self, effect: Effect) {
        let mut inner = self.inner.borrow_mut();
        if inner.allocation_admitted && inner.outbound.len() < REQUEST_OUTBOUND_SLOTS {
            inner.enqueue(self.instance, effect);
        }
    }

    /// 📤️ Drains and returns every effect queued since the last drain, in request order —
    /// `reactor::poll` calls this once per turn after the executor idles.
    pub fn drain(&self) -> Vec<Effect> {
        let mut inner = self.inner.borrow_mut();
        let count = inner.outbound.len();
        let mut output = Vec::new();
        for index in 0..count {
            let hold = inner.outbound.get(index).and_then(|entry| entry.value.as_ref()).and_then(|(_, effect)| cancel_exact::request_id(effect)).and_then(|id| inner.get(id)).is_some_and(|entry| {
                matches!(&entry.value, Slot::Shared { sender, .. } if sender.is_cancelled())
            });
            if !hold { if let Some((_, effect)) = inner.outbound.get_mut(index).and_then(|entry| entry.value.take()) { output.push(effect); } }
        }
        inner.outbound.retain(|entry| entry.value.is_some());
        drop(inner);
        self.retained.drain(&mut output);
        output
    }

    /// 📸️ `⚛️reactor/📸️checkpoint`'s `pending_requests`: the ids still `Pending` — carried in the
    /// checkpoint pack so a restored actor's host round-trips can be identified as stale/re-run
    /// (see design-abi.md §4: async tasks are never serialised, only marked re-run-on-restore).
    pub fn pending_ids(&self) -> Vec<RequestId> {
        let inner = self.inner.borrow();
        let mut output = (0..REQUEST_SLOTS).filter_map(|index| inner.get_at(index)).filter(|entry| matches!(entry.value, Slot::Pending { .. } | Slot::Shared { .. })).map(|entry| RequestId(entry.id)).collect();
        self.retained.pending_ids(&mut output);
        output
    }

    /// 🚫️ MICROKERNEL-POOLED-ACTOR-PLUGIN-RUNTIME (design-abi.md §4): `Event::InstanceClose`
    /// cancellation — removes every slot (`Pending` or an already-`Ready`-but-never-polled result)
    /// tagged as belonging to `instance`. No wake/notify: `⚛️reactor::cancel_instance_tasks` drops
    /// that instance's owning `AsyncTask` futures from the `LocalExecutor` in the SAME step (see
    /// that function's call site in `poll`'s `Event::InstanceClose` handling), so nothing is left
    /// to observe a "cancelled" resolution — this is cleanup, not notification. Returns the number
    /// of slots removed (diagnostic only). Idempotent: an instance with no pending requests removes
    /// nothing.
    pub fn begin_cancel_instance(&self, instance: u32) -> RequestCloseCursor {
        RequestCloseCursor { instance, index: 0, outbound_scan: 0, outbound_limit: None, retained_epoch: self.retained.begin_close(instance) }
    }

    pub fn cancel_instance_step(&self, cursor: &mut RequestCloseCursor) -> RequestCloseStep {
        if cursor.index < REQUEST_SLOTS {
            let detached = {
                let Ok(mut inner) = self.inner.try_borrow_mut() else { return RequestCloseStep::Pending };
                let index = cursor.index;
                cursor.index += 1;
                if inner.get_at(index).is_some_and(|entry| entry.instance == cursor.instance) {
                    let id = inner.get_at(index).expect("checked request close slot").id;
                    inner.take(id)
                } else {
                    None
                }
            };
            drop(detached);
            return RequestCloseStep::Pending;
        }
        if cursor.outbound_limit.is_none() {
            let Ok(inner) = self.inner.try_borrow() else { return RequestCloseStep::Pending };
            cursor.outbound_scan = inner.outbound.front().map_or(inner.outbound_next, |entry| entry.sequence);
            cursor.outbound_limit = Some(inner.outbound_next);
            return RequestCloseStep::Pending;
        }
        let limit = cursor.outbound_limit.expect("queue close bound captured");
        let detached = {
            let Ok(mut inner) = self.inner.try_borrow_mut() else { return RequestCloseStep::Pending };
            match inner.outbound_before(cursor.outbound_scan, limit) {
                None => { cursor.outbound_scan = limit; None }
                Some(index) => {
                    let entry = inner.outbound.get_mut(index).expect("queue index remains occupied");
                    cursor.outbound_scan = entry.sequence.checked_add(1).expect("request queue position exhausted");
                    if entry.value.as_ref().is_some_and(|(owner, _)| *owner == cursor.instance) { entry.value.take().map(|(_, effect)| effect) } else { None }
                }
            }
        };
        if cursor.outbound_scan < limit || detached.is_some() { drop(detached); return RequestCloseStep::Pending; }
        if self.retained.close_step(cursor.instance, cursor.retained_epoch) { RequestCloseStep::Complete } else { RequestCloseStep::Pending }
    }
}

/// ⏳️ Awaiting this future is how a `host::*` call parks — see `pure.wit`'s doc comment for why
/// only `log`/`now-ms`/`trace-span` stay synchronous and everything else goes through here.
pub struct RequestFuture {
    registry: Rc<RefCell<Inner>>,
    id: u64,
    admission_failed: bool,
}

impl Future for RequestFuture {
    type Output = Result<Vec<u8>, Fault>;

    /// 🔁️ Unreachable by construction — `request_continuation` returns a bare `RequestId` and
    /// never a future, so no `RequestFuture` can name a continuation slot. Reinstated rather
    /// than consumed: taking it here would silently cancel a live redispatch someone else owns.
    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        if self.admission_failed {
            return Poll::Ready(Err(Fault::new(semio_framework::FaultOrigin::Plugin, semio_framework::FaultCode::new("plugin.request-registry.capacity"), "fixed request authority is saturated".to_string())));
        }
        let mut inner = self.registry.borrow_mut();
        match inner.take(self.id) {
            Some(SlotEntry { value: Slot::Ready { result }, .. }) => Poll::Ready(result),
            Some(SlotEntry { instance, value: Slot::Pending { partial, .. }, .. }) => {
                inner.insert_admitted(SlotEntry { id: self.id, instance, document_original: false, value: Slot::Pending { waker: Some(cx.waker().clone()), partial } });
                Poll::Pending
            }
            Some(entry @ SlotEntry { value: Slot::Continuation { .. } | Slot::Shared { .. }, .. }) => {
                inner.insert_admitted(entry);
                Poll::Ready(Err(Fault::new(semio_framework::FaultOrigin::Plugin, semio_framework::FaultCode::new("plugin.request-registry.continuation"), "a redispatch continuation id can never back a parked future".to_string())))
            }
            Some(entry @ SlotEntry{value:Slot::Receiving,..})=>{inner.insert_admitted(entry);Poll::Pending},
            None => Poll::Ready(Err(Fault::new(semio_framework::FaultOrigin::Plugin, semio_framework::FaultCode::new("plugin.request-registry"), "request already consumed or unknown".to_string()))),
        }
    }
}

/// 🚫️ Drop-is-cancellation: releasing a `RequestFuture` without ever resolving it frees its slot
/// and its instance tag. This is what makes dropping a task's future a COMPLETE cancellation —
/// `⚛️reactor::cancel_instance_tasks` and the key-dedupe replacement path both cancel purely by
/// dropping the owning future, and without this impl each one silently leaked a `Pending` slot plus
/// one unit of the instance's `outstanding_requests` quota, so a plugin that re-keyed a task often
/// enough would eventually be refused its own quota with nothing pending. Mirrors the host side's
/// `CancelOnDrop` guard and the reference architecture's "guest future-drop => cancellation".
///
/// 🔒️ `borrow_mut` is sound here because no code path holds a registry borrow across a point where
/// a `RequestFuture` can be dropped — `resolve` deliberately releases its guard before `wake()`,
/// and `poll` returns its guard before the caller can drop the future.
impl Drop for RequestFuture {
    fn drop(&mut self) {
        if !self.admission_failed {
            drop(self.registry.borrow_mut().take(self.id));
        }
    }
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
