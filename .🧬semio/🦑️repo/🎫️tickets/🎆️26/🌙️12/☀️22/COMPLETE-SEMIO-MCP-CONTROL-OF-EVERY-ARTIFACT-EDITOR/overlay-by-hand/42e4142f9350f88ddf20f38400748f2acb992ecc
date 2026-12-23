//! 🪣️ Pending raster upload queues, surfaces, upload cursors and authority close.

use super::*;
use semio_framework_job::{InteractiveJobCloseStep, OriginalTurnFailure, RetainedCloneGrant, StepContext, close_original_quoted_retained_step};
use semio_framework_value::{RetainedCloneProgress, RetainedCloneStep, RetainedWorkOutcome, RetirementDemand, ValueError};
use semio_framework_value_source_turn::OriginalSourceTurnIssuerIdentity;
pub use semio_ui_wgpu_raster_index::SharedRasterUri;
pub use semio_renderer_wgpu_raster_decode::{CheckedRasterSource, PendingRasterDecode, PendingRasterDecodeStatus, RASTER_DATA_URI_BYTE_CAPACITY, RASTER_UPLOAD_KEY_BYTE_CAPACITY, RasterDecodeMime, RasterRequestStamp, ReadyCanvasRasterKeys, admit_raster_request_stamp};
use semio_renderer_wgpu_raster_decode::{CachedRaster, PendingRasterOffer, ReadyRetirement, ReadyRasterPages, READY_RASTER_CAPACITY, READY_RASTER_SCAN_WORK, raster_key_has_stamp, raster_key_matches_parts};
pub use semio_renderer_wgpu_raster_decode::{PendingRasterQueue, PendingRasterQueueToken, PendingRasterDecodeSlot, RASTER_PRESSURE_SCAN_WORK, prepaint_raster_upload_pressure_demand, take_prepaint_raster_upload_pressure};
use semio_renderer_wgpu_raster_decode::note_raster_upload_pressure;
#[path = "🪪️surface.rs"]
mod surface_admission;
pub use surface_admission::{RasterSurfaceAdmission, OwnedRasterAdmission, next_owned_raster_admission_demand, advance_owned_raster_admission, close_owned_raster_admission};
pub use semio_renderer_wgpu_raster_decode::{EscapedRasterSource, close_pending_raster_producer};
use semio_renderer_wgpu_raster_decode::{close_raster_refusal, close_pending_decode, close_pending_offer, close_ready_retirement};
#[path = "🪪️row.rs"]
mod staged_row;
pub use staged_row::{OwnedMountedRasterRow, MountedRasterRowState, mounted_raster_row_work, mounted_raster_row_state, mounted_raster_row_index, mounted_raster_row_host_matches, with_mounted_raster_row, with_staged_mounted_raster_row, mounted_raster_row_stage_demand, stage_mounted_raster_row, cancel_owned_mounted_raster_row, close_owned_mounted_raster_row, reconcile_mounted_raster_host};

//#region SceneRuntime

/// 🧵️ Reports raster work that a live frame has submitted to its asset owner.
pub fn has_pending_canvas_raster_decode() -> bool {
    PENDING_RASTER_STATE.with(|surfaces| {
        let Ok(surfaces) = surfaces.try_borrow() else { return true; };
        surfaces.as_ref().is_some_and(|map| {
            !map.closing && map.values().any(|surface| surface.decode.as_ref().is_some_and(PendingRasterDecodeSlot::needs_worker_turn))
        })
    })
}

/// 🎟️ Advances one requested retained raster with the asset lane's original grant.
pub fn advance_canvas_raster_decode(cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
    if !has_pending_canvas_raster_decode() { return Ok(false); }
    let grant = cx.retained_grant();
    let Some((result, spent)) = cx.with_original_effect(grant, |_, effect| -> Result<RetainedCloneProgress, semio_framework_value::OriginalRetirementFailure> {
        let scan = SCENE_SURFACE_CAPACITY as u64 + 1;
        if !effect.funds(RetirementDemand { depth: 1, ..Default::default() }, scan)? { return Ok(Default::default()); }
        if !effect.performed(scan)? {
            return Err(ValueError::literal(semio_framework_value::ValueRefusalKind::WorkLimit, "raster asset selection exceeded its original work").into());
        }
        PENDING_RASTER_STATE.with(|surfaces| {
            let Ok(mut surfaces) = surfaces.try_borrow_mut() else { return Ok(Default::default()); };
            let Some(map) = surfaces.as_mut().filter(|map| !map.closing) else { return Ok(Default::default()); };
            let Some(decode) = map.values_mut().filter_map(|surface| surface.decode.as_mut()).find(|decode| decode.needs_worker_turn())
                else { return Ok(Default::default()); };
            decode.advance_worker(effect)
        })
    })? else { return Ok(true); };
    cx.consume_fuel(u64::try_from(spent).unwrap_or(u64::MAX));
    let progress = result.map_err(|error| OriginalTurnFailure::debit_original(error, cx))?;
    cx.consume_retained(progress)?;
    Ok(true)
}

const RASTER_SURFACE_CAPACITY: usize = 256;
#[cfg(not(target_arch = "wasm32"))]
fn raster_wake() -> Option<fn()> { Some(semio_renderer_wgpu_host_base::request_retained_image_raster_frame) }
#[cfg(target_arch = "wasm32")]
fn raster_wake() -> Option<fn()> { None }

type RasterMapBirth = crate::element_contracts::AdmittedSurfaceMapBirth<Box<PendingRasterSurface>>;

/// 📏️ Quotes the next retained global map bootstrap action.
pub fn next_pending_raster_map_demand() -> (RetirementDemand, u64) {
    if PENDING_RASTER_STATE.with(|cell| cell.borrow().is_some()) { return (RetirementDemand::default(), 0); }
    PENDING_RASTER_BOOTSTRAP.with(|cell| match cell.borrow().as_ref() {
        None => (RetirementDemand { copy_bytes: std::mem::size_of::<Option<RasterMapBirth>>(), depth: 1, ..Default::default() }, 1),
        Some(birth) if birth.is_ready() => { let (mut demand, work) = RasterMapBirth::transfer_demand(); demand.copy_bytes += std::mem::size_of::<Option<RasterMapBirth>>(); (demand, work) },
        Some(birth) => birth.next_demand(),
    })
}

/// 🌱️ Publishes the exact funded global map; partial backing remains in its bootstrap owner.
pub fn advance_pending_raster_map(effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> Result<(bool, RetainedCloneProgress), ValueError> {
    if PENDING_RASTER_MAP_CLOSING.with(|closing| *closing.borrow()) { return Err(ValueError::literal(semio_framework_value::ValueRefusalKind::OwnershipLimit, "raster map authority is closing")); }
    let (demand, work) = next_pending_raster_map_demand();
    if !effect.funds(demand, work)? { return Ok((false, Default::default())); }
    PENDING_RASTER_BOOTSTRAP.with(|cell| {
        let mut slot = cell.borrow_mut();
        if PENDING_RASTER_MAP_CLOSING.with(|closing| *closing.borrow()) { return Err(ValueError::literal(semio_framework_value::ValueRefusalKind::OwnershipLimit, "raster map authority is closing")); }
        if PENDING_RASTER_STATE.with(|state| state.borrow().is_some()) { return Ok((true, Default::default())); }
        if slot.is_none() {
            if !effect.performed(1)? { return Err(ValueError::literal(semio_framework_value::ValueRefusalKind::WorkLimit, "raster map bootstrap refused")); }
            *slot = Some(RasterMapBirth::default());
            return Ok((false, RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }));
        }
        let birth = slot.as_mut().unwrap();
        if !birth.is_ready() { return Ok((false, birth.advance(effect)?.progress())); }
        let result = PENDING_RASTER_STATE.with(|state| birth.take(&mut *state.borrow_mut(), effect));
        let Some(mut progress) = result? else { return Ok((false, Default::default())) };
        progress.copied_bytes += std::mem::size_of::<Option<RasterMapBirth>>();
        *slot = None;
        Ok((true, progress))
    })
}

fn raster_ready_lookup_work(host: &str, layer: &str) -> u64 {
    let comparison = host.len().saturating_add(layer.len()).saturating_add(32) as u64;
    (READY_RASTER_CAPACITY as u64).saturating_add(comparison.saturating_mul(READY_RASTER_CAPACITY as u64 + 1))
}
pub const RASTER_UPLOADS_PER_SURFACE_CAPACITY: usize = semio_renderer_wgpu_raster_decode::RASTER_FIFO_CAPACITY;
pub const RASTER_UPLOAD_BYTE_CAPACITY: usize = 1024 * 1024;
/// 🖼️ Per-image refusals one surface parks for silent retirement between two upload-cursor passes; admission keeps room for one.
const RASTER_REFUSALS_PER_SURFACE: usize = 4;


#[derive(Default)]
pub struct PendingRasterSurface {
    pub queue: PendingRasterQueue,
    pub mounted_roster: semio_ui_wgpu_raster_index::MountedRasterRoster,
    pub escaped_source: Option<EscapedRasterSource>,
    pub roster_decode: Option<semio_framework_value::native_decoding::NativeDecodeContinuation>,
    pub roster_source: Option<OriginalSourceTurnIssuerIdentity>,
    pub roster_failure: Option<semio_framework_value::retirement::controlled::ControlledRetirement<semio_ui_wgpu_raster_index::JsonError>>,
    roster_closing: bool,
    decode: Option<PendingRasterDecodeSlot>,
    offer: Option<PendingRasterOffer>,
    ready: ReadyRasterPages,
    retiring_ready: Option<ReadyRetirement>,
    pub admission: Option<PreparedRasterReservation>,
    pub rejected: Option<PreparedRasterRejected>,
    #[cfg(any(test, feature = "testkit"))]
    #[doc(hidden)]
    pub retiring: Option<PreparedRasterRejected>,
    #[cfg(not(any(test, feature = "testkit")))]
    pub(crate) retiring: Option<PreparedRasterRejected>,
    pub closing: Option<PreparedRasterProducer>,
    /// 🖼️ Per-image refusals awaiting silent bounded retirement ([`PendingRasterSurface::park_refusal`]).
    #[cfg(any(test, feature = "testkit"))]
    #[doc(hidden)]
    pub refused: [Option<PreparedRasterRejected>; RASTER_REFUSALS_PER_SURFACE],
    #[cfg(not(any(test, feature = "testkit")))]
    pub(crate) refused: [Option<PreparedRasterRejected>; RASTER_REFUSALS_PER_SURFACE],
}

impl PendingRasterSurface {
    /// ♻️ Closes escaped pages and their original source lease without losing child authority.
    pub fn close_escaped_source(&mut self, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        semio_renderer_wgpu_raster_decode::close_escaped_raster_source(&mut self.escaped_source, cx)
    }

    /// ♻️ Closes the same roster, parser continuation and owned failure under the original caller.
    pub fn close_mounted_roster(&mut self, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        if let Some(issuer) = self.roster_source {
            let current = cx.original_source_turn_identity().ok_or_else(|| ValueError::invariant("mounted raster close requires original source"))?.issuer();
            if current != issuer { return Ok(false); }
        }
        if !self.close_escaped_source(cx)? { return Ok(false); }
        if let Some(owner) = self.roster_failure.as_mut() {
            if !owner.terminal_is_empty() {
                let body = cx.retained_grant().maximum_copy_bytes;
                let demand = owner.next_demand(body)?;
                semio_framework_job::close_original_effect_step(cx, demand, |effect| owner.step(body, effect))?;
                return Ok(false);
            }
            let bytes = std::mem::size_of::<Option<semio_framework_value::retirement::controlled::ControlledRetirement<semio_ui_wgpu_raster_index::JsonError>>>();
            close_original_quoted_retained_step(cx, RetirementDemand { copy_bytes: bytes, depth: 1, ..Default::default() }, 1, |_| {
                self.roster_failure = None;
                RetainedWorkOutcome::<RetainedCloneStep, ValueError> { result: Ok(RetainedCloneStep::Progress(RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, ..Default::default() })), work: 1 }
            })?;
            return Ok(false);
        }
        if !self.mounted_roster.terminal_is_empty() {
            if !self.roster_closing {
                let bytes = (2 + usize::from(self.mounted_roster.is_born())) * std::mem::size_of::<bool>();
                close_original_quoted_retained_step(cx, RetirementDemand { copy_bytes: bytes, depth: 1, ..Default::default() }, 1, |_| {
                    self.mounted_roster.cancel(); self.roster_closing = true;
                    RetainedWorkOutcome::<RetainedCloneStep, ValueError> { result: Ok(RetainedCloneStep::Progress(RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, ..Default::default() })), work: 1 }
                })?;
            } else {
                let body = cx.retained_grant().maximum_copy_bytes;
                let demand = self.mounted_roster.close_demand(body)?;
                semio_framework_job::close_original_effect_step(cx, demand, |effect| self.mounted_roster.close_step(body, effect))?;
            }
            return Ok(false);
        }
        if self.roster_decode.is_some() || self.roster_source.is_some() || self.roster_closing {
            let bytes = std::mem::size_of::<Option<semio_framework_value::native_decoding::NativeDecodeContinuation>>() + std::mem::size_of::<Option<OriginalSourceTurnIssuerIdentity>>() + std::mem::size_of::<bool>();
            close_original_quoted_retained_step(cx, RetirementDemand { copy_bytes: bytes, depth: 1, ..Default::default() }, 1, |_| {
                self.roster_decode = None; self.roster_source = None; self.roster_closing = false;
                RetainedWorkOutcome::<RetainedCloneStep, ValueError> { result: Ok(RetainedCloneStep::Progress(RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, ..Default::default() })), work: 1 }
            })?;
            return Ok(false);
        }
        Ok(true)
    }

    /// 🔑️ Lends only keys belonging to the currently indexed source and generation.
    pub fn lend_canvas_raster_keys<'a>(&'a self, host: &str, source: &semio_framework_value::SharedUtf8, generation: u64, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> Result<Option<(ReadyCanvasRasterKeys<'a>, RetainedCloneProgress)>, ValueError> {
        let length = self.mounted_roster.len(source, generation).ok_or_else(|| ValueError::invariant("mounted raster roster is unavailable"))?;
        ReadyCanvasRasterKeys::lend(&self.ready, host, source, generation, length, effect)
    }
    /// 📏️ Quotes the original funded FIFO-to-surface transfer without allocating.
    pub fn funded_fifo_demand() -> RetirementDemand {
        RetirementDemand { copy_bytes: std::mem::size_of::<Self>() + std::mem::size_of::<Option<Self>>() + std::mem::size_of::<Option<Box<semio_renderer_wgpu_raster_decode::RasterFifoSlots>>>(), depth: 1, ..Default::default() }
    }
    /// 🪣️ Installs the preadmitted FIFO into an empty surface slot under the original effect.
    pub fn from_funded_fifo(slots: &mut Option<Box<semio_renderer_wgpu_raster_decode::RasterFifoSlots>>, output: &mut Option<Self>, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> Result<Option<RetainedCloneProgress>, ValueError> {
        if slots.is_none() || output.is_some() { return Err(ValueError::invariant("funded surface FIFO or output is unavailable")); }
        let demand = Self::funded_fifo_demand();
        if !effect.funds(demand, 1)? { return Ok(None); }
        if !effect.performed(1)? { return Err(ValueError::literal(semio_framework_value::ValueRefusalKind::WorkLimit, "funded surface transfer refused")); }
        *output = Some(Self { queue: PendingRasterQueue { slots: slots.take(), epochs: [0; RASTER_UPLOADS_PER_SURFACE_CAPACITY], head: 0, len: 0, checked_out: None }, mounted_roster: Default::default(), escaped_source: None, roster_decode: None, roster_source: None, roster_failure: None, roster_closing: false, decode: None, offer: None, ready: Default::default(), retiring_ready: None, admission: None, rejected: None, retiring: None, closing: None, refused: std::array::from_fn(|_| None) });
        Ok(Some(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }))
    }
    /// 🚦️ Whether one more image may be admitted: a free FIFO slot, no admission in flight, no authority owner retained or
    /// retiring, and room in the refusal ring for the refusal the admission could end in.
    pub fn admits_upload(&self) -> bool {
        !self.queue.is_full() && self.decode.is_none() && self.offer.is_none() && self.retiring_ready.is_none() && self.admission.is_none() && self.rejected.is_none() && self.retiring.is_none() && self.closing.is_none() && self.refused.iter().any(Option::is_none)
    }

    /// 📏️ Quotes the next retained Canvas offer action and its original work before ingress.
    pub fn next_canvas_raster_demand(&self, host: &str, layer: &str, source: &semio_framework_value::SharedUtf8, range: &std::ops::Range<usize>, mime: RasterDecodeMime, generation: u64, body: usize) -> Result<(RetirementDemand, u64), ValueError> {
        if let Some(decode) = self.decode.as_ref().filter(|decode| decode.has_transferred()) {
            if !decode.terminal_is_empty() { return decode.next_close_demand(body); }
            let copy_bytes = std::mem::size_of::<Option<PendingRasterDecodeSlot>>();
            return Ok((RetirementDemand { copy_bytes, depth: 1, ..Default::default() }, 1));
        }
        let lookup = if self.ready.iter().any(Option::is_some) { raster_ready_lookup_work(host, layer) } else { 0 };
        let mut stale = false;
        if lookup != 0 {
            if self.ready.iter().any(|entry| entry.as_ref().is_some_and(|entry| entry.generation != generation || !entry.source.same_allocation(source))) { stale = true; }
            else if let Some(entry) = self.ready.iter().flatten().find(|entry| entry.same_layer(host, layer)) {
                if entry.matches(host, layer, source, range, mime, generation) && entry.disposition() != semio_ui_prepared::RasterUploadDisposition::Retry { return Ok((RetirementDemand { depth: 1, ..Default::default() }, lookup)); }
                stale = true;
            } else if self.ready.iter().all(Option::is_some) { return Ok((RetirementDemand { depth: 1, ..Default::default() }, lookup)); }
        }
        if let Some(owner) = self.retiring_ready.as_ref() {
            let (demand, work) = if owner.terminal_is_empty() { (RetirementDemand { copy_bytes: std::mem::size_of::<Option<ReadyRetirement>>(), depth: 1, ..Default::default() }, 1) } else { owner.next_demand(body)? };
            return Ok((demand, lookup.saturating_add(work)));
        }
        if stale { return Ok((RetirementDemand { copy_bytes: std::mem::size_of::<CachedRaster>() + std::mem::size_of::<ReadyRetirement>(), depth: 1, ..Default::default() }, lookup + 1)); }
        if let Some(decode) = self.decode.as_ref() {
            if decode.is_enqueued() && self.ready.needs_page() {
                let demand = self.ready.birth_demand().ok_or_else(|| ValueError::invariant("ready raster page quote disappeared"))?;
                return Ok((demand, lookup.saturating_add(PendingRasterDecodeSlot::identity_work()).saturating_add(RASTER_UPLOADS_PER_SURFACE_CAPACITY as u64 + 1)));
            }
            if decode.is_enqueued() { return Ok((PendingRasterDecodeSlot::ready_transfer_demand(), lookup.saturating_add(PendingRasterDecodeSlot::identity_work()).saturating_add(READY_RASTER_SCAN_WORK + 1))); }
            let (demand, work) = decode.next_demand(&self.queue, host, layer, source, range, mime, generation, body)?;
            return Ok((demand, lookup.saturating_add(work)));
        }
        if let Some(offer) = self.offer.as_ref() {
            if let Some(escaped) = self.escaped_source.as_ref() {
                if !escaped.boxed_attached() {
                    let (original, original_generation, original_range) = escaped.source_identity().ok_or_else(|| ValueError::invariant("escaped raster source is retiring"))?;
                    if !original.same_allocation(source) || original_generation != generation || original_range != *range || !escaped.boxed_ready() { return Err(ValueError::invariant("escaped raster offer changed its original source")); }
                    return Ok((RetirementDemand { copy_bytes: 2 * std::mem::size_of::<Option<Box<semio_renderer_wgpu_raster_decode::PagedRasterUri>>>(), depth: 1, ..Default::default() }, lookup.saturating_add(1)));
                }
            }
            let handoff = std::mem::size_of::<Option<PendingRasterOffer>>() + std::mem::size_of::<PendingRasterDecodeSlot>();
            let (demand, work) = offer.next_demand(host, layer, source, range, mime, generation, handoff)?;
            return Ok((demand, lookup.saturating_add(work)));
        }
        if !self.admits_upload() { let signal = self.queue.is_full(); return Ok((RetirementDemand { copy_bytes: if signal { std::mem::size_of::<Option<OriginalSourceTurnIssuerIdentity>>() } else { 0 }, depth: usize::from(signal), ..Default::default() }, lookup + if signal { RASTER_PRESSURE_SCAN_WORK * 2 + 1 } else { 0 })); }
        let length = host.len().checked_add(layer.len()).ok_or_else(|| ValueError::invariant("raster offer identity overflow"))?;
        let escaped = self.escaped_source.as_ref().is_some_and(|owner| owner.source_identity().is_some_and(|(held, original_generation, original_range)| held.same_allocation(source) && original_generation == generation && original_range == *range) && (owner.boxed_ready() || owner.boxed_attached()));
        if length > RASTER_UPLOAD_KEY_BYTE_CAPACITY || !source.has_owner() || range.start >= range.end || (!escaped && range.end.saturating_sub(range.start) > RASTER_UPLOAD_BYTE_CAPACITY.saturating_mul(2)) || source.as_str().get(range.clone()).is_none() {
            return Err(ValueError::literal(semio_framework_value::ValueRefusalKind::InvalidValue, "invalid raster offer source or identity"));
        }
        let (demand, work) = PendingRasterOffer::admission_demand(host, layer);
        Ok((demand, lookup.saturating_add(work)))
    }

    /// 🧾️ Settles an offer against the caller's original effect, preserving pending and failed child receipts.
    pub fn offer_canvas_raster_poll(&mut self, host: &str, layer: &str, source: &semio_framework_value::SharedUtf8, range: std::ops::Range<usize>, mime: RasterDecodeMime, generation: u64, status: &mut Option<PendingRasterDecodeStatus>, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> semio_framework_value::OriginalRetirementPoll {
        let result = (|| {
            if status.is_some() { return Err(ValueError::invariant("raster offer status slot is occupied").into()); }
            let bytes = std::mem::size_of::<Option<PendingRasterDecodeStatus>>();
            let mut child_grant = effect.grant();
            child_grant.maximum_copy_bytes = child_grant.maximum_copy_bytes.saturating_sub(bytes);
            let (mut demand, work) = self.next_canvas_raster_demand(host, layer, source, &range, mime, generation, child_grant.maximum_copy_bytes)?;
            demand.copy_bytes = demand.copy_bytes.checked_add(bytes).ok_or_else(|| ValueError::invariant("raster offer receipt quote overflow"))?;
            demand.depth = demand.depth.max(1);
            if !effect.funds(demand, work.saturating_add(1))? { return Ok(RetainedCloneStep::Progress(Default::default())); }
            if !effect.performed(1)? { return Err(ValueError::literal(semio_framework_value::ValueRefusalKind::WorkLimit, "raster offer status work refused").into()); }
            let (next, mut progress) = self.offer_canvas_raster(host, layer, source, range, mime, generation, &mut effect.nested(child_grant))?;
            progress.copied_items = progress.copied_items.max(1);
            progress.copied_bytes = progress.copied_bytes.checked_add(bytes).ok_or_else(|| ValueError::invariant("raster offer receipt overflow"))?;
            *status = Some(next);
            Ok(RetainedCloneStep::Progress(progress))
        })();
        semio_framework_value::RetirementPollExit::settle(effect, result)
    }

    /// 📨 Stages and advances a borrowed Canvas raster offer under the live caller's original effect.
    pub fn offer_canvas_raster(&mut self, host: &str, layer: &str, source: &semio_framework_value::SharedUtf8, range: std::ops::Range<usize>, mime: RasterDecodeMime, generation: u64, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> Result<(PendingRasterDecodeStatus, RetainedCloneProgress), semio_framework_value::RetirementPollExit> {
        if let Some(decode) = self.decode.as_mut().filter(|decode| decode.has_transferred()) {
            let progress = if decode.terminal_is_empty() {
                let copy_bytes = std::mem::size_of::<Option<PendingRasterDecodeSlot>>();
                let demand = RetirementDemand { copy_bytes, depth: 1, ..Default::default() };
                if !effect.funds(demand, 1)? { return Ok((PendingRasterDecodeStatus::Pending, Default::default())); }
                if !effect.performed(1)? { return Err(ValueError::literal(semio_framework_value::ValueRefusalKind::WorkLimit, "completed raster decoder unlink refused").into()); }
                self.decode = None;
                RetainedCloneProgress { copied_items: 1, copied_bytes: copy_bytes, ..Default::default() }
            } else {
                decode.close_step(effect.grant().maximum_copy_bytes, effect)?.progress()
            };
            return Ok((PendingRasterDecodeStatus::Pending, progress));
        }
        let mut stale = None;
        if self.ready.iter().any(Option::is_some) {
            let work = raster_ready_lookup_work(host, layer);
            if !effect.funds(RetirementDemand { depth: 1, ..Default::default() }, work)? { return Ok((PendingRasterDecodeStatus::Pending, Default::default())); }
            if !effect.performed(work)? { return Err(ValueError::literal(semio_framework_value::ValueRefusalKind::WorkLimit, "raster ready lookup refused").into()); }
            if let Some(index) = self.ready.iter().position(|entry| entry.as_ref().is_some_and(|entry| entry.generation != generation || !entry.source.same_allocation(source))) {
                stale = Some(index);
            } else if let Some((index, entry)) = self.ready.iter().enumerate().find_map(|(index, entry)| entry.as_ref().filter(|entry| entry.same_layer(host, layer)).map(|entry| (index, entry))) {
                if entry.matches(host, layer, source, &range, mime, generation) && entry.disposition() != semio_ui_prepared::RasterUploadDisposition::Retry {
                    let issuer = effect.work_source_turn().map(|turn| turn.issuer());
                    return Ok((if entry.usable_by(issuer) { PendingRasterDecodeStatus::Ready } else { PendingRasterDecodeStatus::Pending }, Default::default()));
                }
                stale = Some(index);
            } else if self.ready.iter().all(Option::is_some) { return Ok((PendingRasterDecodeStatus::Refused, Default::default())); }
        }
        if self.retiring_ready.is_some() {
            let progress = self.advance_ready_retirement(effect)?;
            return Ok((PendingRasterDecodeStatus::Pending, progress));
        }
        if let Some(index) = stale {
            let bytes = std::mem::size_of::<CachedRaster>() + std::mem::size_of::<ReadyRetirement>();
            if !effect.funds(RetirementDemand { copy_bytes: bytes, depth: 1, ..Default::default() }, 1)? { return Ok((PendingRasterDecodeStatus::Pending, Default::default())); }
            if !effect.performed(1)? { return Err(ValueError::literal(semio_framework_value::ValueRefusalKind::WorkLimit, "raster ready eviction refused").into()); }
            self.retiring_ready = Some(ReadyRetirement::new(self.ready[index].take().unwrap()));
            return Ok((PendingRasterDecodeStatus::Pending, RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, ..Default::default() }));
        }
        if self.decode.is_some() {
            if self.decode.as_ref().is_some_and(PendingRasterDecodeSlot::is_enqueued) {
                let (status, progress) = self.advance_decode(host, layer, source, range.clone(), mime, generation, effect)?.ok_or_else(|| ValueError::invariant("raster decode slot disappeared"))?;
                if status != PendingRasterDecodeStatus::Ready { return Ok((status, progress)); }
                if self.ready.needs_page() {
                    let step = self.ready.birth_step(effect)?;
                    return Ok((PendingRasterDecodeStatus::Pending, step.progress()));
                }
                let progress = self.take_ready(host, layer, source, range, mime, generation, effect)?.map_or_else(Default::default, |(_, progress)| progress);
                return Ok((PendingRasterDecodeStatus::Pending, progress));
            }
            return self.advance_decode(host, layer, source, range, mime, generation, effect)?.ok_or_else(|| ValueError::invariant("raster decode slot disappeared").into());
        }
        if self.offer.is_none() {
            if !self.admits_upload() {
                let progress = if self.queue.is_full() { note_raster_upload_pressure(effect)?.unwrap_or_default() } else { Default::default() };
                return Ok((PendingRasterDecodeStatus::Pending, progress));
            }
            let Some((offer, progress)) = PendingRasterOffer::admit(host, layer, source, range, mime, generation, effect)? else { return Ok((PendingRasterDecodeStatus::Pending, Default::default())) };
            self.offer = Some(offer);
            return Ok((PendingRasterDecodeStatus::Pending, progress));
        }
        if let Some(escaped) = self.escaped_source.as_mut() {
            if !escaped.boxed_attached() {
                let slot = escaped.boxed_slot(effect)?.ok_or_else(|| ValueError::invariant("escaped raster page owner is unavailable"))?;
                let progress = self.offer.as_mut().unwrap().attach_decoded(source, &range, generation, slot, effect)?.unwrap_or_default();
                return Ok((PendingRasterDecodeStatus::Pending, progress));
            }
        }
        let offer = self.offer.as_mut().unwrap();
        let (status, progress) = offer.advance(host, layer, source, &range, mime, generation, effect)?;
        if status != PendingRasterDecodeStatus::Pending || progress != RetainedCloneProgress::default() || !offer.ready() { return Ok((status, progress)); }
        let bytes = std::mem::size_of::<Option<PendingRasterOffer>>() + std::mem::size_of::<PendingRasterDecodeSlot>();
        if !effect.funds(RetirementDemand { copy_bytes: bytes, depth: 1, ..Default::default() }, 1)? { return Ok((PendingRasterDecodeStatus::Pending, Default::default())); }
        if !effect.performed(1)? { return Err(ValueError::literal(semio_framework_value::ValueRefusalKind::WorkLimit, "raster offer handoff refused").into()); }
        let offer = self.offer.take().unwrap();
        let (decoder, reservation, original_generation) = match offer.into_parts() {
            Ok(parts) => parts,
            Err(offer) => { self.offer = Some(offer); return Err(ValueError::invariant("ready raster offer lost its owners").into()); }
        };
        self.decode = Some(PendingRasterDecodeSlot::new(decoder, reservation, original_generation, raster_wake(), effect.work_source_turn().map(|turn| turn.issuer())));
        Ok((PendingRasterDecodeStatus::Pending, RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, ..Default::default() }))
    }

    /// 📥️ Admits one already funded decoder and reservation into this surface's retained slot.
    pub fn offer_decode(&mut self, decoder: &mut Option<PendingRasterDecode>, reservation: &mut Option<PreparedRasterReservation>, stamp: &mut Option<RasterRequestStamp>, generation: u64, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> Result<Option<RetainedCloneProgress>, ValueError> {
        if !self.admits_upload() { return Ok(None); }
        if decoder.is_none() || reservation.is_none() || stamp.is_none() { return Err(ValueError::invariant("raster offer lost its original owners")); }
        if !raster_key_has_stamp(reservation.as_ref().unwrap().key(), stamp.as_ref().unwrap().value()) { return Err(ValueError::literal(semio_framework_value::ValueRefusalKind::InvalidValue, "raster texture key lacks its unique request stamp")); }
        let bytes = std::mem::size_of::<PendingRasterDecodeSlot>() + std::mem::size_of::<Option<RasterRequestStamp>>();
        if !effect.funds(RetirementDemand { copy_bytes: bytes, depth: 1, ..Default::default() }, 1)? { return Ok(None); }
        if !effect.performed(1)? { return Err(ValueError::literal(semio_framework_value::ValueRefusalKind::WorkLimit, "raster offer work refused")); }
        self.decode = Some(PendingRasterDecodeSlot::new(decoder.take().unwrap(), reservation.take().unwrap(), generation, raster_wake(), effect.work_source_turn().map(|turn| turn.issuer())));
        *stamp = None;
        Ok(Some(RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, ..Default::default() }))
    }

    /// ⏱️ Advances the retained surface request under the live caller's effect.
    pub fn advance_decode(&mut self, host: &str, layer: &str, source: &semio_framework_value::SharedUtf8, range: std::ops::Range<usize>, mime: RasterDecodeMime, generation: u64, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> Result<Option<(PendingRasterDecodeStatus, RetainedCloneProgress)>, semio_framework_value::RetirementPollExit> {
        self.decode.as_mut().map(|decode| decode.advance(&mut self.queue, host, layer, source, &range, mime, generation, effect)).transpose()
    }

    /// 🤝️ Retains the queued producer's key and source lease after funded finalization.
    pub fn take_ready(&mut self, host: &str, layer: &str, source: &semio_framework_value::SharedUtf8, range: std::ops::Range<usize>, mime: RasterDecodeMime, generation: u64, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> Result<Option<((u32, u32), RetainedCloneProgress)>, ValueError> {
        if !effect.funds(PendingRasterDecodeSlot::ready_transfer_demand(), READY_RASTER_SCAN_WORK + 1)? { return Ok(None); }
        if !effect.performed(READY_RASTER_SCAN_WORK)? { return Err(ValueError::literal(semio_framework_value::ValueRefusalKind::WorkLimit, "ready raster transfer scan refused")); }
        if self.ready.needs_page() { return Ok(None); }
        let Some(index) = self.ready.iter().position(Option::is_none) else { return Ok(None) };
        let Some(decode) = self.decode.as_mut() else { return Ok(None) };
        let Some((entry, progress)) = decode.take_ready(host, layer, source, &range, mime, generation, effect)? else { return Ok(None) };
        let dimensions = entry.dimensions;
        self.ready[index] = Some(entry);
        Ok(Some((dimensions, progress)))
    }

    /// 📏️ Quotes the bounded borrowed-key lookup and its output metadata.
    pub fn next_ready_key_demand(&self, host: &str, layer: &str) -> (RetirementDemand, u64) {
        if self.ready.iter().all(Option::is_none) { return (RetirementDemand::default(), 0); }
        (RetirementDemand { copy_bytes: std::mem::size_of::<(&str, (u32, u32))>(), depth: 1, ..Default::default() }, raster_ready_lookup_work(host, layer))
    }

    /// 🔑️ Borrows a ready key only for its exact mounted source, range, MIME and generation.
    pub fn ready_key<'a>(&'a self, host: &str, layer: &str, source: &semio_framework_value::SharedUtf8, range: std::ops::Range<usize>, mime: RasterDecodeMime, generation: u64, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> Result<Option<(&'a str, (u32, u32), RetainedCloneProgress)>, ValueError> {
        let (demand, work) = self.next_ready_key_demand(host, layer);
        if work == 0 || !effect.funds(demand, work)? { return Ok(None); }
        if !effect.performed(work)? { return Err(ValueError::literal(semio_framework_value::ValueRefusalKind::WorkLimit, "cached raster key lookup refused")); }
        let issuer = effect.work_source_turn().map(|turn| turn.issuer());
        Ok(self.ready.iter().flatten().find(|entry| entry.matches(host, layer, source, &range, mime, generation) && entry.usable_by(issuer)).map(|entry| (entry.key.as_str(), entry.dimensions, RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })))
    }

    /// 📏️ Quotes the next stale-source retirement action for an image-free or replaced scene.
    pub fn next_stale_ready_demand(&self, generation: u64, source: Option<&semio_framework_value::SharedUtf8>, body: usize) -> Result<(RetirementDemand, u64), ValueError> {
        if let Some(owner) = self.retiring_ready.as_ref() {
            if owner.terminal_is_empty() { return Ok((RetirementDemand { copy_bytes: std::mem::size_of::<Option<ReadyRetirement>>(), depth: 1, ..Default::default() }, 1)); }
            return owner.next_demand(body);
        }
        if self.ready.iter().all(Option::is_none) { return Ok((RetirementDemand::default(), 0)); }
        let scan = READY_RASTER_CAPACITY as u64;
        if self.ready.iter().any(|entry| entry.as_ref().is_some_and(|entry| entry.generation != generation || source.is_none_or(|source| !entry.source.same_allocation(source)))) {
            return Ok((RetirementDemand { copy_bytes: std::mem::size_of::<CachedRaster>() + std::mem::size_of::<ReadyRetirement>(), depth: 1, ..Default::default() }, scan + 1));
        }
        Ok((RetirementDemand { depth: 1, ..Default::default() }, scan))
    }

    /// ♻️ Retires one cache owner from a replaced source lane or component generation, including image-free scenes.
    pub fn retire_stale_ready(&mut self, generation: u64, source: Option<&semio_framework_value::SharedUtf8>, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> Result<(bool, RetainedCloneProgress), semio_framework_value::RetirementPollExit> {
        if self.retiring_ready.is_some() { return Ok((true, self.advance_ready_retirement(effect)?)); }
        if self.ready.iter().all(Option::is_none) { return Ok((false, Default::default())); }
        let work = READY_RASTER_CAPACITY as u64;
        if !effect.funds(RetirementDemand { depth: 1, ..Default::default() }, work)? { return Ok((true, Default::default())); }
        if !effect.performed(work)? { return Err(ValueError::literal(semio_framework_value::ValueRefusalKind::WorkLimit, "raster generation scan refused").into()); }
        let Some(index) = self.ready.iter().position(|entry| entry.as_ref().is_some_and(|entry| entry.generation != generation || source.is_none_or(|source| !entry.source.same_allocation(source)))) else { return Ok((false, Default::default())) };
        let bytes = std::mem::size_of::<CachedRaster>() + std::mem::size_of::<ReadyRetirement>();
        if !effect.funds(RetirementDemand { copy_bytes: bytes, depth: 1, ..Default::default() }, 1)? { return Ok((true, Default::default())); }
        if !effect.performed(1)? { return Err(ValueError::literal(semio_framework_value::ValueRefusalKind::WorkLimit, "raster generation retirement refused").into()); }
        self.retiring_ready = Some(ReadyRetirement::new(self.ready[index].take().unwrap()));
        Ok((true, RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, ..Default::default() }))
    }

    fn advance_ready_retirement(&mut self, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> Result<RetainedCloneProgress, semio_framework_value::RetirementPollExit> {
        let Some(owner) = self.retiring_ready.as_mut() else { return Ok(Default::default()) };
        if !owner.terminal_is_empty() { return owner.close_step(effect.grant().maximum_copy_bytes, effect).map(|step| step.progress()); }
        let bytes = std::mem::size_of::<Option<ReadyRetirement>>();
        if !effect.funds(RetirementDemand { copy_bytes: bytes, depth: 1, ..Default::default() }, 1)? { return Ok(Default::default()); }
        if !effect.performed(1)? { return Err(ValueError::literal(semio_framework_value::ValueRefusalKind::WorkLimit, "cached raster unlink refused").into()); }
        self.retiring_ready = None;
        Ok(RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, ..Default::default() })
    }

    /// ♻️ Cancels and retires the retained surface request under the live caller's original context.
    pub fn cancel_decode(&mut self, cx: &mut StepContext<'_>) -> Result<InteractiveJobCloseStep, OriginalTurnFailure> {
        if self.offer.is_some() { return close_pending_offer(&mut self.offer, cx); }
        close_pending_decode(&mut self.decode, cx)
    }

    /// 🖼️ Parks one refused owner for silent retirement and answers the typed outcome; admission reserved the ring slot (a full
    /// ring falls back to the authority slot).
    pub fn park_refusal(&mut self, refusal: PreparedRasterRejected) -> RasterUploadRefusal {
        let outcome = if refusal.is_content_refusal() { RasterUploadRefusal::Invalid(refusal.fault()) } else { RasterUploadRefusal::Busy };
        match self.refused.iter_mut().find(|slot| slot.is_none()) {
            Some(slot) => *slot = Some(refusal),
            None => self.rejected = Some(refusal),
        }
        outcome
    }

    /// 🖼️ One bounded retirement step of the first parked refusal; `false` when the ring is empty.
    pub fn retire_refusal_step(&mut self, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        let Some(slot) = self.refused.iter_mut().find(|slot| slot.is_some()) else { return Ok(false) };
        close_raster_refusal(slot, cx)?;
        Ok(true)
    }
}

pub enum PendingRasterUploadStep {
    Pending,
    Upload(PendingRasterCheckedOut),
    Complete,
    Fault(&'static str),
}

pub struct PendingRasterCheckedOut {
    pub surface: AdmittedSurfaceToken,
    pub queue: PendingRasterQueueToken,
    pub(crate) active: bool,
}

impl PendingRasterCheckedOut {
    pub fn take(mut self) -> Result<PreparedRasterProducer, Self> {
        let producer = PENDING_RASTER_STATE.with(|cell| cell.borrow_mut().as_mut().and_then(|map| map.get_token_mut(self.surface)).and_then(|surface| surface.queue.take_checked_out(self.queue)));
        let Some(producer) = producer else { return Err(self) };
        self.active = false;
        Ok(producer)
    }
}

impl Drop for PendingRasterCheckedOut {
    fn drop(&mut self) {
        if !self.active {
            return;
        }
        let returned = PENDING_RASTER_STATE.with(|cell| cell.borrow_mut().as_mut().and_then(|map| map.get_token_mut(self.surface)).is_some_and(|surface| surface.queue.hand_back(self.queue)));
        debug_assert!(returned || std::thread::panicking(), "checked-out raster producer must return to its exact FIFO slot");
    }
}

#[derive(Default)]
pub struct PendingRasterUploadCursor {
    surface_index: usize,
    pub closing: Option<PreparedRasterProducer>,
}

impl PendingRasterUploadCursor {
    pub fn step(&mut self, cx: &mut StepContext<'_>) -> Result<PendingRasterUploadStep, OriginalTurnFailure> {
        if self.closing.is_some() {
            if !matches!(close_pending_raster_producer(&mut self.closing, cx)?, InteractiveJobCloseStep::Complete { .. }) {
                return Ok(PendingRasterUploadStep::Pending);
            }
            return Ok(PendingRasterUploadStep::Fault("raster producer handoff was rejected"));
        }
        PENDING_RASTER_STATE.with(|cell| {
            let mut states = cell.borrow_mut();
            let Some(states) = states.as_mut() else { return Ok(PendingRasterUploadStep::Complete) };
            if states.len() > RASTER_SURFACE_CAPACITY {
                return Ok(PendingRasterUploadStep::Fault("raster surface credits exceeded"));
            }
            if let Some(fault) = states.take_fault() {
                return Ok(PendingRasterUploadStep::Fault(fault));
            }
            let Some(surface_id) = states.id_at(self.surface_index).map(str::to_owned) else { return Ok(PendingRasterUploadStep::Complete) };
            let Some(surface_token) = states.token(&surface_id) else { return Ok(PendingRasterUploadStep::Fault("raster surface token lost ownership")) };
            let Some(state) = states.get_mut(&surface_id) else { return Ok(PendingRasterUploadStep::Fault("raster surface order lost ownership")) };
            if state.offer.as_ref().is_some_and(PendingRasterOffer::needs_close) {
                close_pending_offer(&mut state.offer, cx)?;
                return Ok(PendingRasterUploadStep::Pending);
            }
            if state.decode.as_ref().is_some_and(PendingRasterDecodeSlot::needs_close) {
                close_pending_decode(&mut state.decode, cx)?;
                return Ok(PendingRasterUploadStep::Pending);
            }
            if let Some(reservation) = state.admission.take() {
                state.rejected = Some(reservation.reject("raster reservation was abandoned before publication", Vec::new()));
                return Ok(PendingRasterUploadStep::Pending);
            }
            if state.retire_refusal_step(cx)? {
                return Ok(PendingRasterUploadStep::Pending);
            }
            if state.retiring.is_some() {
                close_raster_refusal(&mut state.retiring, cx)?;
                return Ok(PendingRasterUploadStep::Pending);
            }
            if let Some(rejected) = state.rejected.as_ref() {
                let fault = rejected.fault();
                if !matches!(close_raster_refusal(&mut state.rejected, cx)?, InteractiveJobCloseStep::Complete { .. }) {
                    return Ok(PendingRasterUploadStep::Pending);
                }
                return Ok(PendingRasterUploadStep::Fault(fault));
            }
            if state.closing.is_some() {
                if !matches!(close_pending_raster_producer(&mut state.closing, cx)?, InteractiveJobCloseStep::Complete { .. }) {
                    return Ok(PendingRasterUploadStep::Pending);
                }
                return Ok(PendingRasterUploadStep::Fault("raster producer admission changed before FIFO publication"));
            }
            if let Some(queue) = state.queue.checkout_front() {
                return Ok(PendingRasterUploadStep::Upload(PendingRasterCheckedOut { surface: surface_token, queue, active: true }));
            }
            self.surface_index += 1;
            Ok(PendingRasterUploadStep::Pending)
        })
    }

    pub fn retain_rejected(&mut self, mut producer: PreparedRasterProducer) -> Result<(), PreparedRasterProducer> {
        if self.closing.is_some() {
            return Err(producer);
        }
        producer.begin_close();
        self.closing = Some(producer);
        Ok(())
    }

    pub fn close_step(&mut self, cx: &mut StepContext<'_>) -> Result<InteractiveJobCloseStep, OriginalTurnFailure> {
        close_pending_raster_producer(&mut self.closing, cx)
    }
}

enum RasterSurfaceRetirement { Inline(PendingRasterSurface), Boxed(Option<Box<PendingRasterSurface>>) }
impl std::ops::Deref for RasterSurfaceRetirement { type Target=PendingRasterSurface; fn deref(&self)->&Self::Target { match self { Self::Inline(value)=>value, Self::Boxed(value)=>value.as_deref().expect("retained raster surface") } } }
impl std::ops::DerefMut for RasterSurfaceRetirement { fn deref_mut(&mut self)->&mut Self::Target { match self { Self::Inline(value)=>value, Self::Boxed(value)=>value.as_deref_mut().expect("retained raster surface") } } }

pub struct PendingRasterSurfaceRetirement {
    pub(crate) id: String,
    surface: RasterSurfaceRetirement,
    producer: Option<PreparedRasterProducer>,
    id_released: bool,
    scalars_released: bool,
    ready_scanned: bool,
}

impl PendingRasterSurfaceRetirement {
    pub(crate) fn new(owner: AdmittedSurfaceCloseOwner<PendingRasterSurface>) -> Self {
        Self { id: owner.id, surface: RasterSurfaceRetirement::Inline(owner.value), producer: None, id_released: false, scalars_released: false, ready_scanned: false }
    }

    pub(crate) fn new_boxed(owner: AdmittedSurfaceCloseOwner<Box<PendingRasterSurface>>) -> Self {
        Self { id: owner.id, surface: RasterSurfaceRetirement::Boxed(Some(owner.value)), producer: None, id_released: false, scalars_released: false, ready_scanned: false }
    }

    pub(crate) fn close_step(&mut self, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        if matches!(&self.surface, RasterSurfaceRetirement::Boxed(None)) { return Ok(true); }
        if !self.surface.close_mounted_roster(cx)? { return Ok(false); }
        if self.producer.is_some() {
            close_pending_raster_producer(&mut self.producer, cx)?;
            return Ok(false);
        }
        if self.surface.offer.is_some() {
            close_pending_offer(&mut self.surface.offer, cx)?;
            return Ok(false);
        }
        if self.surface.decode.is_some() {
            close_pending_decode(&mut self.surface.decode, cx)?;
            return Ok(false);
        }
        if self.surface.retiring_ready.is_some() {
            close_ready_retirement(&mut self.surface.retiring_ready, cx)?;
            return Ok(false);
        }
        if !self.ready_scanned {
            let bytes = std::mem::size_of::<CachedRaster>() + std::mem::size_of::<ReadyRetirement>() + std::mem::size_of::<bool>();
            let work = READY_RASTER_CAPACITY as u64 + 1;
            close_original_quoted_retained_step(cx, RetirementDemand { copy_bytes: bytes, depth: 1, ..Default::default() }, work, |_| {
                let index = self.surface.ready.iter().position(Option::is_some);
                if let Some(index) = index {
                    let ready = self.surface.ready[index].take().unwrap();
                    self.surface.retiring_ready = Some(ReadyRetirement::new(ready));
                } else { self.ready_scanned = true; }
                RetainedWorkOutcome::<RetainedCloneStep, ValueError> { result: Ok(RetainedCloneStep::Progress(RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, ..Default::default() })), work: work as u128 }
            })?;
            return Ok(false);
        }
        if let Some(demand) = self.surface.ready.close_demand() {
            semio_framework_job::close_original_effect_step(cx, demand, |effect| {
                let result = self.surface.ready.close_step(effect).map_err(semio_framework_value::RetirementPollExit::from);
                semio_framework_value::RetirementPollExit::settle(effect, result)
            })?;
            return Ok(false);
        }
        if self.surface.retiring.is_some() {
            close_raster_refusal(&mut self.surface.retiring, cx)?;
            return Ok(false);
        }
        if let Some(reservation) = self.surface.admission.take() {
            self.surface.retiring = Some(reservation.reject("realm closed pending raster reservation", Vec::new()));
            return Ok(false);
        }
        if self.surface.retire_refusal_step(cx)? {
            return Ok(false);
        }
        if self.surface.rejected.is_some() {
            close_raster_refusal(&mut self.surface.rejected, cx)?;
            return Ok(false);
        }
        if let Some(mut producer) = self.surface.closing.take() {
            producer.begin_close();
            self.producer = Some(producer);
            return Ok(false);
        }
        if self.surface.queue.checked_out.is_some() {
            return Ok(false);
        }
        if let Some(mut producer) = self.surface.queue.pop_front_for_close() {
            producer.begin_close();
            self.producer = Some(producer);
            return Ok(false);
        }
        if self.surface.queue.slots.is_some() {
            let bytes = std::mem::size_of::<Option<Box<semio_renderer_wgpu_raster_decode::RasterFifoSlots>>>();
            let released = std::mem::size_of::<semio_renderer_wgpu_raster_decode::RasterFifoSlots>();
            let work = RASTER_UPLOADS_PER_SURFACE_CAPACITY as u64 + 1;
            close_original_quoted_retained_step(cx, RetirementDemand { copy_bytes: bytes, release_bytes: released, depth: 1, ..Default::default() }, work, |_| {
                drop(self.surface.queue.slots.take());
                RetainedWorkOutcome::<RetainedCloneStep, ValueError> { result: Ok(RetainedCloneStep::Progress(RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, released_bytes: released, ..Default::default() })), work: work as u128 }
            })?;
            return Ok(false);
        }
        if self.id.pop().is_some() {
            return Ok(false);
        }
        if !self.id_released {
            self.id = String::new();
            self.id_released = true;
            return Ok(false);
        }
        if !self.scalars_released {
            self.surface.queue.head = 0;
            self.surface.queue.len = 0;
            self.surface.queue.checked_out = None;
            self.surface.queue.epochs = [0; RASTER_UPLOADS_PER_SURFACE_CAPACITY];
            self.scalars_released = true;
            return Ok(false);
        }
        if let RasterSurfaceRetirement::Boxed(value) = &mut self.surface {
            let bytes = std::mem::size_of::<Option<Box<PendingRasterSurface>>>();
            let released = std::mem::size_of::<PendingRasterSurface>();
            close_original_quoted_retained_step(cx, RetirementDemand { copy_bytes: bytes, release_bytes: released, depth: 1, ..Default::default() }, 1, |_| {
                drop(value.take());
                RetainedWorkOutcome::<RetainedCloneStep, ValueError> { result: Ok(RetainedCloneStep::Progress(RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, released_bytes: released, ..Default::default() })), work: 1 }
            })?;
            return Ok(false);
        }
        Ok(true)
    }

    pub(crate) fn terminal_is_empty(&self) -> bool {
        if matches!(&self.surface, RasterSurfaceRetirement::Boxed(None)) { return true; }
        self.id.is_empty()
            && self.id.capacity() == 0
            && self.id_released
            && self.producer.is_none()
            && self.surface.escaped_source.is_none()
            && self.surface.mounted_roster.terminal_is_empty()
            && self.surface.roster_decode.is_none()
            && self.surface.roster_source.is_none()
            && self.surface.roster_failure.is_none()
            && !self.surface.roster_closing
            && self.surface.offer.is_none()
            && self.surface.decode.is_none()
            && self.surface.retiring_ready.is_none()
            && self.surface.ready.terminal_is_empty()
            && self.surface.retiring.is_none()
            && self.surface.admission.is_none()
            && self.surface.rejected.is_none()
            && self.surface.refused.iter().all(Option::is_none)
            && self.surface.closing.is_none()
            && self.surface.queue.len == 0
            && self.surface.queue.checked_out.is_none()
            && self.surface.queue.slots.is_none()
            && self.scalars_released
    }
}

pub struct PendingRasterAuthorityClose {
    complete: bool,
}

pub fn begin_pending_raster_authority_close() -> PendingRasterAuthorityClose {
    PENDING_RASTER_MAP_CLOSING.with(|closing| *closing.borrow_mut() = true);
    PENDING_RASTER_ROW.with(|row| drop(row.borrow_mut()));
    PENDING_RASTER_ADMISSION.with(|lane| { let _lane = lane.borrow_mut(); PENDING_RASTER_BOOTSTRAP.with(|cell| { let _guard = cell.borrow_mut(); PENDING_RASTER_STATE.with(|state| { if let Some(map) = state.borrow_mut().as_mut() { map.begin_close(); } }); }); });
    PendingRasterAuthorityClose { complete: false }
}

impl PendingRasterAuthorityClose {
    pub fn close_step(&mut self, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        if self.complete {
            return Ok(true);
        }
        if PENDING_RASTER_ROW.with(|cell| cell.borrow().is_some()) {
            staged_row::cancel_any_mounted_raster_row(cx)?;
            return Ok(false);
        }
        if PENDING_RASTER_ADMISSION.with(|cell| cell.borrow().is_some()) {
            surface_admission::close_any_raster_admission(cx)?;
            return Ok(false);
        }
        if PENDING_RASTER_BOOTSTRAP.with(|cell| cell.borrow().is_some()) {
            PENDING_RASTER_BOOTSTRAP.with(|cell| -> Result<(), OriginalTurnFailure> {
                let mut slot = cell.borrow_mut();
                let Some(birth) = slot.as_mut() else { return Ok(()) };
                if birth.is_empty() {
                    let bytes = std::mem::size_of::<Option<RasterMapBirth>>();
                    close_original_quoted_retained_step(cx, RetirementDemand { copy_bytes: bytes, depth: 1, ..Default::default() }, 1, |_| {
                        *slot = None;
                        RetainedWorkOutcome::<RetainedCloneStep, ValueError> { result: Ok(RetainedCloneStep::Progress(RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, ..Default::default() })), work: 1 }
                    })?;
                } else {
                    let demand = birth.close_demand();
                    semio_framework_job::close_original_source_effect_step(cx, demand, |effect| { let result = birth.close_step(effect).map_err(Into::into); semio_framework_value::RetirementPollExit::settle(effect, result) })?;
                }
                Ok(())
            })?;
            return Ok(false);
        }
        let active = PENDING_RASTER_CLOSE_OWNER.with(|cell| -> Result<bool, OriginalTurnFailure> {
            let mut owner = cell.borrow_mut();
            let Some(surface) = owner.as_mut() else { return Ok(false) };
            if !surface.close_step(cx)? {
                return Ok(true);
            }
            assert!(surface.terminal_is_empty(), "pending raster surface must be terminal-empty before realm release");
            *owner = None;
            Ok(true)
        })?;
        if active {
            return Ok(false);
        }
        if PENDING_RASTER_STATE.with(|cell| cell.borrow().as_ref().is_some_and(|map| map.close_transfer_pending())) {
            let extra = std::mem::size_of::<Option<PendingRasterSurfaceRetirement>>();
            let mut demand = AdmittedSurfaceMap::<Box<PendingRasterSurface>>::close_transfer_demand(); demand.copy_bytes += extra;
            semio_framework_job::close_original_effect_step(cx, demand, |effect| {
                let result = PENDING_RASTER_CLOSE_OWNER.with(|owner| -> Result<RetainedCloneStep, semio_framework_value::RetirementPollExit> {
                    let mut retained = owner.borrow_mut();
                    if retained.is_some() { return Ok(RetainedCloneStep::Progress(Default::default())); }
                    PENDING_RASTER_STATE.with(|cell| {
                        let mut state = cell.borrow_mut();
                        let Some(map) = state.as_mut() else { return Ok(RetainedCloneStep::Progress(Default::default())) };
                        let mut transferred = None;
                        let Some(mut progress) = map.close_transfer_funded(&mut transferred, effect)? else { return Ok(RetainedCloneStep::Progress(Default::default())) };
                        *retained = transferred.map(PendingRasterSurfaceRetirement::new_boxed);
                        progress.copied_bytes += extra;
                        Ok(RetainedCloneStep::Progress(progress))
                    })
                });
                semio_framework_value::RetirementPollExit::settle(effect, result)
            })?;
            return Ok(false);
        }
        let empty = PENDING_RASTER_STATE.with(|cell| cell.borrow().as_ref().is_none_or(|map| map.terminal_is_empty()));
        if empty && PENDING_RASTER_STATE.with(|cell| cell.borrow().is_some()) {
            let bytes = std::mem::size_of::<Option<AdmittedSurfaceMap<Box<PendingRasterSurface>>>>();
            let released = std::mem::size_of::<[Option<AdmittedSurfaceEntry<Box<PendingRasterSurface>>>; SCENE_SURFACE_CAPACITY]>();
            let work = 3 * SCENE_SURFACE_CAPACITY as u64 + 1;
            close_original_quoted_retained_step(cx, RetirementDemand { copy_bytes: bytes, release_bytes: released, depth: 1, ..Default::default() }, work, |_| {
                let removed = PENDING_RASTER_STATE.with(|cell| { let mut state = cell.borrow_mut(); if state.as_ref().is_some_and(|map| map.terminal_is_empty()) { drop(state.take()); true } else { false } });
                RetainedWorkOutcome::<RetainedCloneStep, ValueError> { result: Ok(RetainedCloneStep::Progress(if removed { RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, released_bytes: released, ..Default::default() } } else { Default::default() })), work: work as u128 }
            })?;
            return Ok(false);
        }
        self.complete = empty && PENDING_RASTER_CLOSE_OWNER.with(|cell| cell.borrow().is_none());
        if self.complete { PENDING_RASTER_MAP_CLOSING.with(|cell| *cell.borrow_mut() = false); }
        Ok(self.complete)
    }

    pub fn terminal_is_empty(&self) -> bool {
        self.complete && PENDING_RASTER_STATE.with(|cell| cell.borrow().is_none()) && PENDING_RASTER_BOOTSTRAP.with(|cell| cell.borrow().is_none()) && PENDING_RASTER_ADMISSION.with(|cell| cell.borrow().is_none()) && PENDING_RASTER_ROW.with(|cell| cell.borrow().is_none()) && PENDING_RASTER_CLOSE_OWNER.with(|cell| cell.borrow().is_none())
    }
}

#[cfg(any(test, feature = "testkit"))]
pub const RASTER_FIXTURE_GRANT: RetainedCloneGrant = RetainedCloneGrant {
    maximum_items: 1_000_000,
    maximum_copy_bytes: 32_000_000,
    maximum_capacity_bytes: 32_000_000,
    maximum_release_bytes: 32_000_000,
    maximum_depth: 128,
};

/// 🧪️ Funds raster ownership laws through an actual original caller.
#[cfg(any(test, feature = "testkit"))]
pub fn pending_raster_fixture_caller() -> semio_framework_job::OriginalJobFixtureCaller {
    semio_framework_job::OriginalJobFixtureCaller::admit(
        semio_framework_trace::allocate_operation_id(), semio_framework_trace::Generation(1),
        RASTER_FIXTURE_GRANT, || Some(1), u64::MAX, 10_000_000,
    )
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
//#endregion SceneRuntime
