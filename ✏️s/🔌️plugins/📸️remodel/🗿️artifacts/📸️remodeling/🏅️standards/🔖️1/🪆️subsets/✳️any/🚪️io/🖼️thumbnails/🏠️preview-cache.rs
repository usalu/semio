//! 🏠️ Paid instance-local custody for prepared Model photo previews.
use semio_framework_value::{OriginalRetirementPoll, RetainedAllocationEffect, RetainedCloneGrant, RetainedCloneProgress, RetainedCloneStep, RetirementDemand, RetirementPollExit, ValueError, ValueRefusalKind, retirement::controlled::ControlledRetirement};
use std::mem::size_of;

const SLOTS: usize = super::SLOTS;
const PNG_BYTES_MAX: usize = 65_536;
const PNG_CAPACITY_MAX: usize = 131_072;

const WINDOW_BYTES_MAX: usize = 1024;
const SOURCE_BYTES_MAX: usize = 256;
const VIEW_WINDOWS_MAX: usize = 64;

#[derive(Clone, Copy)]
struct ExhaustedPlan {
    window: [u8; WINDOW_BYTES_MAX],
    window_len: usize,
    document: PreviewDocumentStamp,
    config_revision: [u8; 32],
}
impl ExhaustedPlan {
    fn new(document: PreviewDocumentStamp, window_id: &str, config_revision: [u8; 32]) -> Self {
        let mut window = [0; WINDOW_BYTES_MAX];
        window[..window_id.len()].copy_from_slice(window_id.as_bytes());
        Self { window, window_len: window_id.len(), document, config_revision }
    }
    fn matches(&self, document: PreviewDocumentStamp, window_id: &str, config_revision: [u8; 32]) -> bool {
        self.document == document && self.config_revision == config_revision && &self.window[..self.window_len] == window_id.as_bytes()
    }
}



#[derive(Clone, Copy)]
struct FixedSource { bytes: [u8; SOURCE_BYTES_MAX], len: usize }
impl FixedSource {
    const EMPTY: Self = Self { bytes: [0; SOURCE_BYTES_MAX], len: 0 };
    fn new(source: &str) -> Self {
        let mut bytes = [0; SOURCE_BYTES_MAX];
        bytes[..source.len()].copy_from_slice(source.as_bytes());
        Self { bytes, len: source.len() }
    }
    fn matches(&self, source: &str) -> bool { &self.bytes[..self.len] == source.as_bytes() }
}

#[derive(Clone, Copy)]
struct ModelSelection {
    window: [u8; WINDOW_BYTES_MAX],
    window_len: usize,
    camera: FixedSource,
    document: PreviewDocumentStamp,
    revision: [u8; 32],
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum RequestPhase { Offered, Retry, Pending, Attempted }

#[derive(Clone, Copy)]
struct Request {
    window: [u8; WINDOW_BYTES_MAX],
    window_len: usize,
    source: [u8; SOURCE_BYTES_MAX],
    source_len: usize,
    visible: [FixedSource; SLOTS],
    visible_len: usize,
    document: PreviewDocumentStamp,
    request_epoch: [u8; 32],
    ticket: u64,
    offered_at: Option<u64>,
    dispatches: u8,
    phase: RequestPhase,
}

impl Request {
    fn new(claim: &PreviewClaim<'_>, visible: &[&str], now_us: Option<u64>) -> Self {
        let mut window = [0; WINDOW_BYTES_MAX];
        let mut source = [0; SOURCE_BYTES_MAX];
        window[..claim.window_id.len()].copy_from_slice(claim.window_id.as_bytes());
        source[..claim.source_id.len()].copy_from_slice(claim.source_id.as_bytes());
        let mut protected = [FixedSource::EMPTY; SLOTS];
        for (slot, source) in protected.iter_mut().zip(visible) { *slot = FixedSource::new(source); }
        Self { window, window_len: claim.window_id.len(), source, source_len: claim.source_id.len(), visible: protected, visible_len: visible.len(), document: claim.document, request_epoch: claim.request_epoch, ticket: 0, offered_at: now_us, dispatches: 1, phase: RequestPhase::Offered }
    }
    fn matches(&self, claim: &PreviewClaim<'_>) -> bool {
        self.document == claim.document && self.request_epoch == claim.request_epoch
            && &self.window[..self.window_len] == claim.window_id.as_bytes()
            && &self.source[..self.source_len] == claim.source_id.as_bytes()
    }
}

/// 🔍️ The current exact-key request or prepared result.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PreviewRequestStatus { Missing, Offered, InFlight, Attempted, Ready }

/// 📬️ Result of an allocation-free inline offer from the pending hook.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PreviewOffer { Offered, Existing, Busy, Attempted, Ready, Exhausted, Full, Invalid }

/// 🎟️ Result of a funded worker claim.
#[derive(Debug, PartialEq, Eq)]
pub enum PreviewReserve { Reserved(RetainedCloneProgress), Denied, Stale, NotOffered }

/// 🛑️ A worker can record a terminal miss or release its exact ticket for retry.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PreviewSettlement { Missing, Cancelled }


/// 🧭️ Exact immutable document version observed by a preview request.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PreviewDocumentStamp {
    pub generation: u64,
    pub revision: [u8; 32],
    pub provisional: u64,
}

/// 🎟️ Original request authority that must still match the caller's current live context.
pub struct PreviewClaim<'a> {
    pub window_id: &'a str,
    pub source_id: &'a str,
    pub document: PreviewDocumentStamp,
    pub request_epoch: [u8; 32],
}

impl PreviewClaim<'_> {
    /// 🔒️ Rejects a changed document, source, absent window, or foreign window kind.
    pub fn matches(&self, view: &semio_plugin::ViewModel, current: PreviewDocumentStamp, source_id: &str) -> bool {
        ModelPreviewCache::key_valid(self) && view.window_instances.len() <= VIEW_WINDOWS_MAX && self.document == current && self.source_id == source_id
            && view.window_instances.iter().any(|window| window.id == self.window_id && super::accepts_window_kind(&window.window_kind_id))
    }
}

/// 🖼️ A producer-owned PNG and its exact immutable source identity.
#[derive(semio_framework_value::RetireOwned)]
pub struct PreviewCacheEntry {
    pub document_generation: u64,
    pub source: String,
    pub png: Vec<u8>,
}

/// 🧾️ Admission either moves one original owner or leaves it entirely with the caller.
#[derive(Debug, PartialEq, Eq)]
pub enum PreviewInsert {
    Inserted(RetainedCloneProgress),
    AlreadyPresent,
    Full,
    Denied,
    Stale,
    Invalid,
}

type EntryOwner = ControlledRetirement<PreviewCacheEntry>;

/// 🧳️ Eight instance-local entries, with one controlled eviction frontier.
pub struct ModelPreviewCache {
    entries: [Option<EntryOwner>; SLOTS],
    requests: [Option<Request>; SLOTS],
    exhausted: [Option<ExhaustedPlan>; SLOTS],
    model_selections: [Option<ModelSelection>; SLOTS],
    observed_document: Option<PreviewDocumentStamp>,
    retiring: Option<EntryOwner>,
    closing: bool,
}

impl ModelPreviewCache {
    /// 🌱️ Creates an empty cache without allocating entry backing.
    pub fn new() -> Self { Self { entries: std::array::from_fn(|_| None), requests: [None; SLOTS], exhausted: [None; SLOTS], model_selections: [None; SLOTS], observed_document: None, retiring: None, closing: false } }

    /// 📏️ Bounded copy and work required to record a Model window's current camera.
    pub fn model_selection_cost(window_id: &str, camera: &str) -> (usize, u64) {
        (size_of::<Option<ModelSelection>>() + size_of::<Option<ExhaustedPlan>>(), (SLOTS * window_id.len().min(WINDOW_BYTES_MAX) * 2 + camera.len().min(SOURCE_BYTES_MAX) + SOURCE_BYTES_MAX + WINDOW_BYTES_MAX) as u64)
    }

    /// 🎯️ Records a render's selected camera without allocating, invalidating a drained plan when it changes.
    pub fn observe_model_selection(&mut self, document: PreviewDocumentStamp, window_id: &str, revision: [u8; 32], camera: &str) -> bool {
        if self.closing || window_id.is_empty() || window_id.len() > WINDOW_BYTES_MAX || camera.len() > SOURCE_BYTES_MAX { return false; }
        let index = self.model_selections.iter().position(|slot| slot.as_ref().is_some_and(|selection| &selection.window[..selection.window_len] == window_id.as_bytes()))
            .or_else(|| self.model_selections.iter().position(Option::is_none));
        let Some(index) = index else { return false };
        if self.model_selections[index].as_ref().is_some_and(|selection| selection.document == document && selection.revision == revision && selection.camera.matches(camera)) { return true; }
        let mut window = [0; WINDOW_BYTES_MAX];
        window[..window_id.len()].copy_from_slice(window_id.as_bytes());
        self.model_selections[index] = Some(ModelSelection { window, window_len: window_id.len(), camera: FixedSource::new(camera), document, revision });
        for slot in &mut self.exhausted {
            if slot.as_ref().is_some_and(|plan| &plan.window[..plan.window_len] == window_id.as_bytes()) { *slot = None; }
        }
        true
    }

    /// 🔍️ The camera last observed for this exact document and window revision.
    pub fn model_selection(&self, document: PreviewDocumentStamp, window_id: &str, revision: [u8; 32]) -> Option<&str> {
        let selection = self.model_selections.iter().flatten().find(|selection| selection.document == document && selection.revision == revision && &selection.window[..selection.window_len] == window_id.as_bytes())?;
        std::str::from_utf8(&selection.camera.bytes[..selection.camera.len]).ok()
    }


    fn key_valid(claim: &PreviewClaim<'_>) -> bool {
        !claim.window_id.is_empty() && claim.window_id.len() <= WINDOW_BYTES_MAX
            && !claim.source_id.is_empty() && claim.source_id.len() <= SOURCE_BYTES_MAX
    }

    fn guard_work(claim: &PreviewClaim<'_>, view: &semio_plugin::ViewModel) -> Option<u64> {
        if !Self::key_valid(claim) || view.window_instances.len() > VIEW_WINDOWS_MAX { return None; }
        Some((16 + view.window_instances.len() * (claim.window_id.len() + super::WINDOW_KIND_MAX_LEN) + SLOTS * (claim.window_id.len() + 2 * claim.source_id.len() + 8)) as u64)
    }

    fn request_index(&self, claim: &PreviewClaim<'_>) -> Option<usize> {
        self.requests.iter().position(|slot| slot.as_ref().is_some_and(|request| request.matches(claim)))
    }

    /// 🔍️ Inspects one exact key without allocating or cloning a prepared image.
    pub fn inspect(&self, claim: &PreviewClaim<'_>) -> PreviewRequestStatus {
        if self.closing || !Self::key_valid(claim) { return PreviewRequestStatus::Missing; }
        if self.lookup(claim.document.generation, claim.source_id).is_some() { return PreviewRequestStatus::Ready; }
        self.request_index(claim).map_or(PreviewRequestStatus::Missing, |index| match self.requests[index].as_ref().unwrap().phase {
            RequestPhase::Offered | RequestPhase::Retry => PreviewRequestStatus::Offered,
            RequestPhase::Pending => PreviewRequestStatus::InFlight,
            RequestPhase::Attempted => PreviewRequestStatus::Attempted,
        })
    }

    /// 📬️ Offers one fixed-size key without allocation; at most one offer or worker is active.
    pub fn offer(&mut self, claim: &PreviewClaim<'_>, visible: &[&str], now_us: Option<u64>) -> PreviewOffer {
        if self.closing || self.observed_document != Some(claim.document) || !Self::key_valid(claim) || visible.len() > SLOTS || visible.iter().any(|source| source.is_empty() || source.len() > SOURCE_BYTES_MAX) || !visible.contains(&claim.source_id) { return PreviewOffer::Invalid; }
        if self.requests.iter().flatten().any(|request| matches!(request.phase, RequestPhase::Offered | RequestPhase::Pending)) { return PreviewOffer::Busy; }
        if let Some(index) = self.request_index(claim) {
            let request = self.requests[index].as_mut().unwrap();
            if request.phase == RequestPhase::Retry {
                request.phase = RequestPhase::Offered;
                request.dispatches += 1;
                request.offered_at = now_us;
                return PreviewOffer::Offered;
            }
        }
        if self.requests.iter().flatten().any(|request| request.phase == RequestPhase::Retry && request.document == claim.document && request.request_epoch == claim.request_epoch && &request.window[..request.window_len] == claim.window_id.as_bytes()) { return PreviewOffer::Busy; }
        match self.inspect(claim) {
            PreviewRequestStatus::Ready => return PreviewOffer::Ready,
            PreviewRequestStatus::Offered | PreviewRequestStatus::InFlight => return PreviewOffer::Existing,
            PreviewRequestStatus::Attempted => return PreviewOffer::Attempted,
            PreviewRequestStatus::Missing => {}
        }
        if self.requests.iter().flatten().any(|request| matches!(request.phase, RequestPhase::Offered | RequestPhase::Pending)) { return PreviewOffer::Busy; }
        if self.exhausted.iter().flatten().any(|plan| plan.matches(claim.document, claim.window_id, claim.request_epoch)) { return PreviewOffer::Exhausted; }
        let index = self.requests.iter().position(Option::is_none).or_else(|| self.requests.iter().position(|slot| slot.as_ref().is_some_and(|request| matches!(request.phase, RequestPhase::Attempted | RequestPhase::Retry) && !request.matches(claim) && (&request.window[..request.window_len] != claim.window_id.as_bytes() || request.document != claim.document || request.request_epoch != claim.request_epoch))));
        let Some(index) = index else { return PreviewOffer::Full };
        self.requests[index] = Some(Request::new(claim, visible, now_us));
        PreviewOffer::Offered
    }



    /// ⏱️ Expires only unclaimed dispatches using the host's observed clock.
    pub fn refresh_unclaimed_offer(&mut self, now_us: Option<u64>) {
        let Some(now) = now_us else { return };
        for request in self.requests.iter_mut().flatten() {
            if request.phase != RequestPhase::Offered { continue; }
            let Some(start) = request.offered_at else { request.offered_at = Some(now); continue };
            if now.checked_sub(start).is_some_and(|elapsed| elapsed >= 2_000_000) {
                request.phase = if request.dispatches >= 3 { RequestPhase::Attempted } else { RequestPhase::Retry };
            }
        }
    }

    /// 👥️ Observes the document and live roster even when no Model window is focused.
    pub fn refresh_roster(&mut self, document: PreviewDocumentStamp, view: &semio_plugin::ViewModel) -> bool {
        if self.closing || view.window_instances.len() > VIEW_WINDOWS_MAX { return false; }
        self.observed_document = Some(document);
        for slot in &mut self.requests { if slot.as_ref().is_some_and(|request| request.document != document) { *slot = None; } }
        for slot in &mut self.exhausted { if slot.as_ref().is_some_and(|plan| plan.document != document) { *slot = None; } }
        for slot in &mut self.requests {
            if slot.as_ref().is_some_and(|request| !view.window_instances.iter().any(|window| window.id.as_bytes() == &request.window[..request.window_len] && super::accepts_window_kind(&window.window_kind_id))) { *slot = None; }
        }
        for slot in &mut self.model_selections {
            if slot.as_ref().is_some_and(|selection| selection.document != document || !view.window_instances.iter().any(|window| window.id.as_bytes() == &selection.window[..selection.window_len] && super::accepts_window_kind(&window.window_kind_id))) { *slot = None; }
        }
        true
    }

    /// 🔒️ Reports whether a worker still owns the single exact active ticket.
    pub fn is_ticket_current(&self, ticket: u64) -> bool {
        !self.closing && self.requests.iter().flatten().any(|request| request.phase == RequestPhase::Pending && request.ticket == ticket)
    }

    /// 🛑️ Reports that instance retirement owns the remaining slots.
    pub fn is_closing(&self) -> bool { self.closing }

    /// 👁️ Observes the latest document and this live Model window's exact configuration revision.
    pub fn refresh_context(&mut self, document: PreviewDocumentStamp, window_id: &str, config_revision: [u8; 32], view: &semio_plugin::ViewModel) -> bool {
        if !self.refresh_roster(document, view) || window_id.is_empty() || window_id.len() > WINDOW_BYTES_MAX || view.window_id.as_deref().or(view.focused_window_id.as_deref()) != Some(window_id) { return false; }
        if !view.window_instances.iter().any(|window| window.id == window_id && super::accepts_window_kind(&window.window_kind_id)) { return false; }
        for slot in &mut self.requests {
            if slot.as_ref().is_some_and(|request| request.document != document || (&request.window[..request.window_len] == window_id.as_bytes() && request.request_epoch != config_revision)) { *slot = None; }
        }
        for slot in &mut self.exhausted {
            if slot.as_ref().is_some_and(|plan| plan.document != document || (&plan.window[..plan.window_len] == window_id.as_bytes() && plan.config_revision != config_revision)) { *slot = None; }
        }
        true
    }

    /// 🚦️ Avoids traversing candidates while a worker is active or this exact plan is drained.
    pub fn needs_visible_candidates(&self, document: PreviewDocumentStamp, window_id: &str, config_revision: [u8; 32]) -> bool {
        !self.closing && self.observed_document == Some(document) && !window_id.is_empty() && window_id.len() <= WINDOW_BYTES_MAX
            && !self.requests.iter().flatten().any(|request| matches!(request.phase, RequestPhase::Offered | RequestPhase::Pending))
            && !self.exhausted.iter().flatten().any(|plan| plan.matches(document, window_id, config_revision))
    }

    /// 🏁️ Records that the bounded candidate scan found no further source for this plan.
    pub fn mark_exhausted(&mut self, document: PreviewDocumentStamp, window_id: &str, config_revision: [u8; 32]) -> bool {
        if self.closing || self.observed_document != Some(document) || window_id.is_empty() || window_id.len() > WINDOW_BYTES_MAX || self.requests.iter().flatten().any(|request| matches!(request.phase, RequestPhase::Offered | RequestPhase::Pending)) { return false; }
        for slot in &mut self.requests {
            if slot.as_ref().is_some_and(|request| request.phase == RequestPhase::Attempted && request.document == document && request.request_epoch == config_revision && &request.window[..request.window_len] == window_id.as_bytes()) { *slot = None; }
        }
        let index = self.exhausted.iter().position(|slot| slot.as_ref().is_some_and(|plan| &plan.window[..plan.window_len] == window_id.as_bytes()))
            .or_else(|| self.exhausted.iter().position(Option::is_none)).unwrap_or(0);
        self.exhausted[index] = Some(ExhaustedPlan::new(document, window_id, config_revision));
        true
    }

    /// 📐️ Quotes bounded authority checks and one inline request transition.
    pub fn reserve_demand(claim: &PreviewClaim<'_>, view: &semio_plugin::ViewModel) -> Option<(RetirementDemand, u64)> {
        Some((RetirementDemand { copy_bytes: size_of::<Option<Request>>(), depth: 1, ..Default::default() }, Self::guard_work(claim, view)?))
    }

    /// 🎟️ Claims the exact offered key under a unique operation ticket and live authority.
    pub fn try_reserve(&mut self, claim: &PreviewClaim<'_>, ticket: u64, view: &semio_plugin::ViewModel, current: PreviewDocumentStamp, current_source_id: &str, effect: &mut RetainedAllocationEffect<'_>) -> Result<PreviewReserve, ValueError> {
        let Some((demand, work)) = Self::reserve_demand(claim, view) else { return Ok(PreviewReserve::Stale) };
        if self.closing || self.observed_document != Some(current) || current_source_id.len() > SOURCE_BYTES_MAX { return Ok(PreviewReserve::Stale); }
        if !effect.funds(demand, work)? { return Ok(PreviewReserve::Denied); }
        if !effect.performed(work)? { return Err(ValueError::literal(ValueRefusalKind::WorkLimit, "preview request check refused")); }
        if !claim.matches(view, current, current_source_id) { return Ok(PreviewReserve::Stale); }
        let Some(index) = self.request_index(claim) else { return Ok(PreviewReserve::NotOffered) };
        let request = self.requests[index].as_mut().unwrap();
        if request.phase != RequestPhase::Offered { return Ok(PreviewReserve::NotOffered); }
        request.phase = RequestPhase::Pending;
        request.ticket = ticket;
        Ok(PreviewReserve::Reserved(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }))
    }


    /// 📐️ Quotes terminal settlement for a claimed exact key.
    pub fn settle_demand(claim: &PreviewClaim<'_>) -> Option<(RetirementDemand, u64)> {
        if !Self::key_valid(claim) { return None; }
        Some((RetirementDemand { copy_bytes: size_of::<Option<Request>>(), depth: 1, ..Default::default() }, (8 + SLOTS * (claim.window_id.len() + claim.source_id.len() + 8)) as u64))
    }

    /// 📐️ Quotes bounded recovery of an active ticket without a borrowed command.
    pub fn settle_ticket_demand() -> (RetirementDemand, u64) {
        (RetirementDemand { copy_bytes: size_of::<Option<Request>>(), depth: 1, ..Default::default() }, (SLOTS + 1) as u64)
    }

    /// ♻️ Releases or settles one exact operation ticket when its command is closing.
    pub fn settle_by_ticket(&mut self, ticket: u64, outcome: PreviewSettlement, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<RetainedCloneProgress>, ValueError> {
        if self.closing { return Ok(None); }
        let (demand, work) = Self::settle_ticket_demand();
        if !effect.funds(demand, work)? { return Ok(None); }
        if !effect.performed(work)? { return Err(ValueError::literal(ValueRefusalKind::WorkLimit, "preview ticket close refused")); }
        let Some(index) = self.requests.iter().position(|slot| slot.as_ref().is_some_and(|request| request.phase == RequestPhase::Pending && request.ticket == ticket)) else { return Ok(None) };
        match outcome { PreviewSettlement::Missing => self.requests[index].as_mut().unwrap().phase = RequestPhase::Attempted, PreviewSettlement::Cancelled => self.requests[index] = None }
        Ok(Some(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }))
    }

    /// 🛑️ Settles only the matching active ticket; cancellation makes the key retryable.
    pub fn settle(&mut self, claim: &PreviewClaim<'_>, ticket: u64, outcome: PreviewSettlement, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<RetainedCloneProgress>, ValueError> {
        if self.closing { return Ok(None); }
        let Some((demand, work)) = Self::settle_demand(claim) else { return Ok(None) };
        if !effect.funds(demand, work)? { return Ok(None); }
        if !effect.performed(work)? { return Err(ValueError::literal(ValueRefusalKind::WorkLimit, "preview settlement check refused")); }
        let Some(index) = self.request_index(claim) else { return Ok(None) };
        let request = self.requests[index].as_mut().unwrap();
        if request.phase != RequestPhase::Pending || request.ticket != ticket { return Ok(None); }
        match outcome { PreviewSettlement::Missing => request.phase = RequestPhase::Attempted, PreviewSettlement::Cancelled => self.requests[index] = None }
        Ok(Some(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }))
    }

    /// 🔎️ Borrows a PNG by its exact document generation and content identifier.
    pub fn lookup(&self, generation: u64, source: &str) -> Option<&[u8]> {
        if self.closing { return None; }
        self.entries.iter().flatten().filter_map(EntryOwner::original).find(|entry| entry.document_generation == generation && entry.source == source).map(|entry| entry.png.as_slice())
    }

    /// 📏️ Quotes the fixed metadata move into an already empty slot.
    pub fn insert_demand(claim: &PreviewClaim<'_>, view: &semio_plugin::ViewModel) -> Option<(RetirementDemand, u64)> {
        Some((RetirementDemand { copy_bytes: size_of::<Option<PreviewCacheEntry>>() + size_of::<Option<EntryOwner>>() + size_of::<Option<Request>>(), depth: 1, ..Default::default() }, Self::guard_work(claim, view)?))
    }

    /// 📥️ Moves an already-funded PNG only while its exact request still matches the live context.
    pub fn insert(&mut self, input: &mut Option<PreviewCacheEntry>, claim: &PreviewClaim<'_>, ticket: u64, view: &semio_plugin::ViewModel, current: PreviewDocumentStamp, current_source_id: &str, effect: &mut RetainedAllocationEffect<'_>) -> Result<PreviewInsert, ValueError> {
        let Some((demand, work)) = Self::insert_demand(claim, view) else { return Ok(PreviewInsert::Stale) };
        if self.closing || self.observed_document != Some(current) || current_source_id.len() > SOURCE_BYTES_MAX { return Ok(PreviewInsert::Stale); }
        if !effect.funds(demand, work)? { return Ok(PreviewInsert::Denied); }
        if !effect.performed(work)? { return Err(ValueError::literal(ValueRefusalKind::WorkLimit, "preview insertion check refused")); }
        if !claim.matches(view, current, current_source_id) { return Ok(PreviewInsert::Stale); }
        let Some(request_index) = self.request_index(claim) else { return Ok(PreviewInsert::Stale) };
        if !self.requests[request_index].as_ref().is_some_and(|request| request.phase == RequestPhase::Pending && request.ticket == ticket) { return Ok(PreviewInsert::Stale); }
        let Some(entry) = input.as_ref() else { return Ok(PreviewInsert::Invalid) };
        if entry.document_generation != current.generation || entry.source != current_source_id || entry.source.is_empty() || entry.source.len() > 256 || entry.source.capacity() > 1024 || entry.png.len() > PNG_BYTES_MAX || entry.png.capacity() > PNG_CAPACITY_MAX || !entry.png.starts_with(b"\x89PNG\r\n\x1a\n") { return Ok(PreviewInsert::Invalid); }
        if self.lookup(current.generation, current_source_id).is_some() { return Ok(PreviewInsert::AlreadyPresent); }
        let Some(index) = self.entries.iter().position(Option::is_none) else { return Ok(PreviewInsert::Full) };
        let entry = input.take().ok_or_else(|| ValueError::invariant("preview input was lost"))?;
        self.entries[index] = Some(ControlledRetirement::retain(entry));
        self.requests[request_index] = None;
        Ok(PreviewInsert::Inserted(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }))
    }

    fn move_demand() -> RetirementDemand {
        RetirementDemand { copy_bytes: 2 * size_of::<Option<EntryOwner>>(), depth: 1, ..Default::default() }
    }

    fn move_to_retirement(&mut self, index: usize, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<RetainedCloneProgress>, ValueError> {
        if self.retiring.is_some() || self.entries.get(index).is_none_or(Option::is_none) { return Ok(None); }
        let demand = Self::move_demand();
        if !effect.funds(demand, 1)? { return Ok(None); }
        if !effect.performed(1)? { return Err(ValueError::literal(ValueRefusalKind::WorkLimit, "preview retirement handoff refused")); }
        self.retiring = self.entries[index].take();
        Ok(Some(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }))
    }

    /// ⏳️ Reports whether a previous eviction still owns a retirement frontier.
    pub fn eviction_pending(&self) -> bool { self.retiring.is_some() }

    /// 📐️ Quotes the worst-case protected eviction before the owner can be borrowed.
    pub fn evict_unprotected_max_demand() -> (RetirementDemand, u64) {
        (Self::move_demand(), (1 + SLOTS + SLOTS * (SLOTS * SOURCE_BYTES_MAX + SLOTS * 8)) as u64)
    }

    /// 📐️ Quotes ticket selection and at most eight-by-eight bounded source comparisons.
    pub fn evict_unprotected_demand(&self, ticket: u64) -> Option<(RetirementDemand, u64)> {
        let request = self.requests.iter().flatten().find(|request| request.phase == RequestPhase::Pending && request.ticket == ticket)?;
        let bytes = request.visible[..request.visible_len].iter().map(|source| source.len).sum::<usize>();
        Some((Self::move_demand(), (1 + SLOTS + SLOTS * (bytes + request.visible_len * 8)) as u64))
    }

    /// ♻️ Starts one eviction outside the exact visible source set captured with this ticket.
    pub fn begin_evict_unprotected(&mut self, ticket: u64, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<RetainedCloneProgress>, ValueError> {
        if self.closing || self.retiring.is_some() { return Ok(None); }
        let Some((demand, work)) = self.evict_unprotected_demand(ticket) else { return Ok(None) };
        if !effect.funds(demand, work)? { return Ok(None); }
        if !effect.performed(work - 1)? { return Err(ValueError::literal(ValueRefusalKind::WorkLimit, "preview protected selection refused")); }
        let Some(request) = self.requests.iter().flatten().find(|request| request.phase == RequestPhase::Pending && request.ticket == ticket) else { return Ok(None) };
        let Some(index) = self.entries.iter().position(|slot| slot.as_ref().and_then(EntryOwner::original).is_some_and(|entry| entry.document_generation != request.document.generation || !request.visible[..request.visible_len].iter().any(|source| source.matches(&entry.source)))) else { return Ok(None) };
        self.move_to_retirement(index, effect)
    }

    /// 🛑️ Prevents new reads and inserts while the owner drains its original slots.
    pub fn begin_close(&mut self) { self.closing = true; }

    /// ✅️ Reports that every original entry and eviction frontier has closed.
    pub fn is_closed(&self) -> bool { self.closing && self.retiring.is_none() && self.entries.iter().all(Option::is_none) && self.requests.iter().all(Option::is_none) && self.exhausted.iter().all(Option::is_none) && self.model_selections.iter().all(Option::is_none) }

    /// 📐️ Quotes the next eviction or instance-close operation.
    pub fn retire_demand(&self, body: usize) -> Result<RetirementDemand, ValueError> {
        if let Some(owner) = &self.retiring {
            return if owner.terminal_is_empty() { Ok(Self::move_demand()) } else { owner.next_demand(body) };
        }
        if self.closing && self.entries.iter().any(Option::is_some) { return Ok(Self::move_demand()); }
        if self.closing && self.requests.iter().any(Option::is_some) { return Ok(RetirementDemand { copy_bytes: size_of::<Option<Request>>(), depth: 1, ..Default::default() }); }
        if self.closing && self.exhausted.iter().any(Option::is_some) { return Ok(RetirementDemand { copy_bytes: size_of::<Option<ExhaustedPlan>>(), depth: 1, ..Default::default() }); }
        if self.closing && self.model_selections.iter().any(Option::is_some) { return Ok(RetirementDemand { copy_bytes: size_of::<Option<ModelSelection>>(), depth: 1, ..Default::default() }); }
        Ok(Default::default())
    }

    /// 🪜️ Advances one original entry close without dropping live payloads.
    pub fn retire_step(&mut self, body: usize, effect: &mut RetainedAllocationEffect<'_>) -> OriginalRetirementPoll {
        if let Some(owner) = self.retiring.as_mut() {
            if !owner.terminal_is_empty() { return owner.step(body, effect); }
            let result = (|| -> Result<RetainedCloneStep, RetirementPollExit> {
                let demand = Self::move_demand();
                if !effect.funds(demand, 1)? { return Ok(RetainedCloneStep::Progress(Default::default())); }
                if !effect.performed(1)? { return Err(ValueError::literal(ValueRefusalKind::WorkLimit, "preview close handoff refused").into()); }
                self.retiring = None;
                Ok(RetainedCloneStep::Progress(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }))
            })();
            return RetirementPollExit::settle(effect, result);
        }
        if self.closing {
            if let Some(index) = self.entries.iter().position(Option::is_some) {
                let result = self.move_to_retirement(index, effect).map(|receipt| RetainedCloneStep::Progress(receipt.unwrap_or_default())).map_err(Into::into);
                return RetirementPollExit::settle(effect, result);
            }
        }
        if self.closing {
            if let Some(index) = self.requests.iter().position(Option::is_some) {
                let result = (|| -> Result<RetainedCloneStep, RetirementPollExit> {
                    let demand = RetirementDemand { copy_bytes: size_of::<Option<Request>>(), depth: 1, ..Default::default() };
                    if !effect.funds(demand, 1)? { return Ok(RetainedCloneStep::Progress(Default::default())); }
                    if !effect.performed(1)? { return Err(ValueError::literal(ValueRefusalKind::WorkLimit, "preview request close refused").into()); }
                    self.requests[index] = None;
                    Ok(RetainedCloneStep::Progress(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }))
                })();
                return RetirementPollExit::settle(effect, result);
            }
        }
        if self.closing {
            if let Some(index) = self.exhausted.iter().position(Option::is_some) {
                let result = (|| -> Result<RetainedCloneStep, RetirementPollExit> {
                    let demand = RetirementDemand { copy_bytes: size_of::<Option<ExhaustedPlan>>(), depth: 1, ..Default::default() };
                    if !effect.funds(demand, 1)? { return Ok(RetainedCloneStep::Progress(Default::default())); }
                    if !effect.performed(1)? { return Err(ValueError::literal(ValueRefusalKind::WorkLimit, "preview plan close refused").into()); }
                    self.exhausted[index] = None;
                    Ok(RetainedCloneStep::Progress(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }))
                })();
                return RetirementPollExit::settle(effect, result);
            }
        }
        if self.closing {
            if let Some(index) = self.model_selections.iter().position(Option::is_some) {
                let result = (|| -> Result<RetainedCloneStep, RetirementPollExit> {
                    let demand = RetirementDemand { copy_bytes: size_of::<Option<ModelSelection>>(), depth: 1, ..Default::default() };
                    if !effect.funds(demand, 1)? { return Ok(RetainedCloneStep::Progress(Default::default())); }
                    if !effect.performed(1)? { return Err(ValueError::literal(ValueRefusalKind::WorkLimit, "preview selection close refused").into()); }
                    self.model_selections[index] = None;
                    Ok(RetainedCloneStep::Progress(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }))
                })();
                return RetirementPollExit::settle(effect, result);
            }
        }
        RetirementPollExit::settle(effect, Ok(RetainedCloneStep::Complete(Default::default())))
    }
}

impl Default for ModelPreviewCache { fn default() -> Self { Self::new() } }

impl semio_plugin::ArtifactInstanceOperationOwner for ModelPreviewCache {
    fn as_any_mut(&mut self) -> &mut dyn std::any::Any { self }
    fn retirement_demands(&self, body: usize) -> Result<RetirementDemand, ValueError> { self.retire_demand(body) }

    fn maintenance_step(&mut self, cx: &mut semio_plugin::StepContext<'_>, loan: RetainedCloneGrant) -> Result<semio_plugin::PluginLifecycleStep, semio_plugin::PluginLifecycleFailure> {
        if self.retiring.is_none() && (!self.closing || self.entries.iter().all(Option::is_none) && self.requests.iter().all(Option::is_none) && self.exhausted.iter().all(Option::is_none) && self.model_selections.iter().all(Option::is_none)) { return Ok(semio_plugin::PluginLifecycleStep::Complete(Default::default())); }
        let body = loan.maximum_copy_bytes;
        let demand = self.retire_demand(body)?;
        let step = cx.with_retained_loan(loan, |cx| cx.with_original_retirement(|cx| semio_plugin::__job::close_original_effect_step(cx, demand, |effect| self.retire_step(body, effect))) ).map_err(semio_plugin::PluginLifecycleFailure::from)?;
        Ok(if self.is_closed() { semio_plugin::PluginLifecycleStep::Complete(step.progress()) } else { semio_plugin::PluginLifecycleStep::Progress(step.progress()) })
    }

    fn close_step(&mut self, cx: &mut semio_plugin::StepContext<'_>, loan: RetainedCloneGrant) -> Result<semio_plugin::PluginLifecycleStep, semio_plugin::PluginLifecycleFailure> {
        self.begin_close();
        self.maintenance_step(cx, loan)
    }

    fn terminal_is_empty(&self) -> bool { self.is_closed() }
}

