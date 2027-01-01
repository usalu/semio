//! 📦️ A borrowed native response reservation that leaves its paid owner resident.

use crate::{NativeRangeHostSourceWitness, NativeRangeLease, NativeRangeMembershipReceipt};
use semio_framework_value::{RetainedAllocationEffect, RetainedCloneProgress, RetirementDemand, ValueError};
use semio_renderer_wgpu_native_archive::range_handback::NativeRangeHandback;
use semio_renderer_wgpu_native_archive::range_recipient::{NativeRangeBodyIdentity, NativeRangeRecipient};

fn can_reserve(membership: bool, host: bool, body: bool, interval: bool, challenged: bool) -> bool {
    membership && host && body && interval && challenged
}

fn can_reserve_page(current: bool, funded: bool, cancelled: bool) -> bool { current && funded && !cancelled }

fn can_advance_transaction(same_source: bool, closing: bool, failed: bool) -> bool { same_source && !closing && !failed }

fn can_adopt_reservation(same_source: bool, open: bool, sealed: bool) -> bool { same_source && open && sealed }

fn can_publish_host_page(same_source: bool, current: bool, sealed: bool, reserved: bool, open: bool) -> bool { same_source && current && sealed && reserved && open }

fn can_checkpoint_single(live: bool, same_body: bool, first_page: bool, exact_length: bool, sole_page: bool) -> bool { live && same_body && first_page && exact_length && sole_page }

fn page_extent_end(offset: usize, length: usize, total: usize) -> Option<usize> {
    if length == 0 { return None; }
    offset.checked_add(length).filter(|end| *end <= total)
}

fn copied_end(offset: usize, copied: usize, total: usize) -> Option<usize> {
    offset.checked_add(copied).filter(|end| *end <= total)
}

/// 🧮️ Resident cursor for one original host payload builder and one completed body.
struct NativeRangePageCopy {
    body: NativeRangeBodyIdentity,
    builder: semio_framework_job::OriginalPayloadBuilderIdentity,
    ledger: semio_framework_job::OriginalPayloadSourceIdentity,
    offset: usize,
    length: usize,
    failed: bool,
}

impl NativeRangePageCopy {
    /// 📍️ Bytes already copied into the same original host builder.
    fn copied_len(&self) -> usize { self.offset }
}

impl semio_framework_value::retirement::RetireOwned for NativeRangePageCopy {
    type RetirementCursor = semio_framework_value::retirement::Leaf<Self>;
    fn retirement_seed(self) -> Self::RetirementCursor { semio_framework_value::retirement::leaf(self) }
    fn retirement_birth_bytes(&self) -> Option<usize> { Some(semio_framework_value::retirement::leaf_birth_bytes::<Self>()) }
    fn retirement_cold_bytes(&self) -> Option<usize> { None }
    fn controlled_retirement_supported() -> bool { true }
    fn retirement_element_copy_bytes() -> usize { std::mem::size_of::<Self>() }
}

struct NativeRangePageGeometry {
    source: semio_framework_value::retained_clone::OriginalSourceTurnIdentity,
    lease: semio_renderer_wgpu_kernel_pool::NativeRangeLeaseIdentity,
    body: NativeRangeBodyIdentity,
    builder: semio_framework_job::OriginalPayloadBuilderIdentity,
    pages: usize,
    total: usize,
    next: usize,
    offset: usize,
}

/// 📐️ One opaque extent observed from the original sealed host payload.
pub struct NativeRangePageExtent {
    source: semio_framework_value::retained_clone::OriginalSourceTurnIdentity,
    lease: semio_renderer_wgpu_kernel_pool::NativeRangeLeaseIdentity,
    body: NativeRangeBodyIdentity,
    builder: semio_framework_job::OriginalPayloadBuilderIdentity,
    index: usize,
    offset: usize,
    length: usize,
}

impl NativeRangePageExtent {
    /// 🔢️ The original page index in forward byte order.
    pub fn index(&self) -> usize { self.index }
    /// 📍️ The byte offset within the verified range.
    pub fn offset(&self) -> usize { self.offset }
    /// 📏️ The exact page extent.
    pub fn len(&self) -> usize { self.length }
    /// 🔒️ Rechecks this observation against the still-live original owner and Source.
    pub fn is_current<const N: usize>(&self, owner: &NativeRangeHostTransaction<N>, envelope: &NativeRangeResidentEnvelope<'_>, effect: &RetainedAllocationEffect<'_>) -> bool {
        let (Some(geometry), Some(payload)) = (owner.geometry.as_ref(), owner.builder.published()) else { return false };
        !owner.closing && !owner.failed && !owner.publishing && effect.work_source_turn() == Some(self.source)
            && owner.source == self.source && envelope.is_current(effect) && envelope.lease.identity() == self.lease
            && envelope.body == self.body && geometry.source == self.source && geometry.lease == self.lease
            && geometry.body == self.body && geometry.builder == self.builder && self.builder == owner.builder.native_header_identity()
            && self.index < geometry.next && payload.page_count() == geometry.pages
            && payload.page(self.index).is_some_and(|page| page.len() == self.length)
            && page_extent_end(self.offset, self.length, geometry.total).is_some()
    }
}

impl semio_framework_value::retirement::RetireOwned for NativeRangePageExtent {
    type RetirementCursor = semio_framework_value::retirement::Leaf<Self>;
    fn retirement_seed(self) -> Self::RetirementCursor { semio_framework_value::retirement::leaf(self) }
    fn retirement_birth_bytes(&self) -> Option<usize> { Some(semio_framework_value::retirement::leaf_birth_bytes::<Self>()) }
    fn retirement_cold_bytes(&self) -> Option<usize> { None }
    fn controlled_retirement_supported() -> bool { true }
    fn retirement_element_copy_bytes() -> usize { std::mem::size_of::<Self>() }
}

/// 🔒️ Synchronous observation of one actual host page and its exact live range owner.
#[must_use]
pub struct NativeRangeHostPageCheckpoint<'view, 'body, const N: usize> {
    owner: &'view NativeRangeHostTransaction<N>,
    envelope: &'view NativeRangeResidentEnvelope<'body>,
    _not_send: std::marker::PhantomData<std::rc::Rc<()>>,
}

impl<const N: usize> NativeRangeHostPageCheckpoint<'_, '_, N> {
    /// 🎫️ Returns the request named by the still-borrowed range lease.
    pub fn request_id(&self) -> u64 { self.envelope.lease.packet().request_id() }
    /// 🪟️ Returns the mounted instance named by the still-borrowed range lease.
    pub fn instance(&self) -> u32 { self.envelope.lease.packet().instance() }
    /// 📏️ Returns the complete one-page extent.
    pub fn len(&self) -> usize { self.owner.page.as_ref().map_or(0, |page| page.bytes().len()) }
    /// 🔁️ Rechecks the same live target, page and host Source without creating delivery authority.
    pub fn is_current(&self, effect: &RetainedAllocationEffect<'_>) -> bool { self.owner.single_page_is_exact(self.envelope, effect) }
}

/// 📦️ Sole owner of an original host builder and its range copy cursor.
pub struct NativeRangeHostTransaction<const N: usize> {
    source: semio_framework_value::retained_clone::OriginalSourceTurnIdentity,
    builder: semio_framework_job::RetainedPayloadBuilder,
    cursor: Option<NativeRangePageCopy>,
    geometry: Option<NativeRangePageGeometry>,
    reservation: Option<semio_framework_job::OriginalJobPageReservation<N>>,
    page: Option<semio_framework_job::OriginalSuppliedJobPage>,
    publishing: bool,
    closing: bool,
    failed: bool,
}

impl<const N: usize> NativeRangeHostTransaction<N> {
    /// 📏️ Quotes the fixed transaction owner and its bounded authority check.
    pub fn admission_quote() -> (RetirementDemand, u64) {
        let bytes = std::mem::size_of::<Option<Self>>();
        let demand = RetirementDemand { copy_bytes: bytes, depth: 1, ..Default::default() };
        (demand, (bytes as u64).saturating_add(256))
    }

    /// 📍️ Bytes copied into the exclusively held builder.
    pub fn copied_len(&self) -> usize { self.cursor.as_ref().map_or(0, NativeRangePageCopy::copied_len) }

    /// 🌱️ Admits the private builder only under the verified body and actual host Source.
    pub fn admit(envelope: &NativeRangeResidentEnvelope<'_>, output: &mut Option<Self>, cx: &mut semio_framework_job::StepContext<'_>) -> Result<bool, semio_framework_job::OriginalTurnFailure> {
        use semio_framework_job::receive_original_retained_work;
        use semio_framework_value::{RetainedCloneStep, RetainedWorkOutcome};
        use semio_framework_value::retained_clone::retained_clone_grant_admits;
        if output.is_some() { return Err(ValueError::invariant("native range transaction slot is occupied").into()); }
        let (demand, work) = Self::admission_quote();
        let grant = cx.retained_grant();
        if cx.should_yield() || cx.is_cancelled() || cx.fuel_remaining() < work || !retained_clone_grant_admits(grant, demand) { return Ok(false); }
        let Some((result, performed)) = cx.with_original_source_effect(grant, |_, effect| {
            if !effect.funds(demand, work)? || !effect.performed(work)? { return Ok(false); }
            if !envelope.is_current(effect) { return Err(ValueError::invariant("native range transaction lost its authority")); }
            let source = effect.work_source_turn().ok_or_else(|| ValueError::invariant("native range transaction Source is absent"))?;
            *output = Some(Self { source, builder: semio_framework_job::RetainedPayloadBuilder::new(semio_framework_job::JobPayloadStream::CommitOutput), cursor: None, geometry: None, reservation: None, page: None, publishing: false, closing: false, failed: false });
            Ok(true)
        })? else { return Ok(false) };
        let mut admitted = false;
        let posted = result.map(|done| { admitted = done; RetainedCloneStep::Progress(if done { RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() } } else { Default::default() }) });
        if let Err(error) = receive_original_retained_work(cx, RetainedWorkOutcome { result: posted, work: performed }) {
            if let Some(owner) = output.as_mut() { owner.failed = true; }
            return Err(error);
        }
        Ok(admitted)
    }

    /// 👣️ Advances one original builder or copy step without retaining the body borrow.
    pub fn advance(&mut self, envelope: &NativeRangeResidentEnvelope<'_>, cx: &mut semio_framework_job::StepContext<'_>) -> Result<bool, semio_framework_job::OriginalTurnFailure> {
        use semio_framework_job::receive_original_retained_work;
        if !can_advance_transaction(cx.original_source_turn_identity() == Some(self.source), self.closing || self.publishing, self.failed) {
            return Err(ValueError::invariant("native range transaction changed Source or entered close").into());
        }
        if !self.builder.is_initialized() {
            let turn = self.builder.advance_initialization(cx);
            if let Err(error) = receive_original_retained_work(cx, turn) { self.failed = true; return Err(error); }
            return Ok(false);
        }
        if self.cursor.is_none() {
            if let Err(error) = envelope.begin_host_copy(&self.builder, &mut self.cursor, cx) { self.failed = true; return Err(error); }
            return Ok(false);
        }
        let result = envelope.copy_host_page_step(&mut self.builder, self.cursor.as_mut().expect("resident cursor exists"), cx);
        if result.is_err() { self.failed = true; }
        result
    }

    /// 📏️ Quotes the fixed source-bound geometry cursor.
    pub fn page_geometry_quote() -> (RetirementDemand, u64) {
        let bytes = std::mem::size_of::<Option<NativeRangePageGeometry>>();
        (RetirementDemand { copy_bytes: bytes, depth: 1, ..Default::default() }, (bytes as u64).saturating_add(256))
    }

    /// 🌱️ Starts forward metadata traversal of the exact sealed private builder.
    pub fn begin_page_geometry(&mut self, envelope: &NativeRangeResidentEnvelope<'_>, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneProgress, ValueError> {
        if self.geometry.is_some() || self.closing || self.failed || self.publishing { return Err(ValueError::invariant("native range geometry owner is unavailable")); }
        let (Some(cursor), Some(payload)) = (self.cursor.as_ref(), self.builder.published()) else { return Err(ValueError::invariant("native range geometry requires its sealed payload")) };
        if cursor.failed || cursor.body != envelope.body || cursor.builder != self.builder.native_header_identity()
            || cursor.offset != cursor.length || payload.len() != cursor.length
            || payload.payload_authority_identity() != Some(cursor.ledger) || payload.page_count() == 0
            || payload.page_count() > semio_framework_job::JOB_PAYLOAD_OPERATION_PAGES {
            return Err(ValueError::invariant("native range geometry changed its sealed body"));
        }
        let (demand, work) = Self::page_geometry_quote();
        if effect.grant().maximum_items == 0 || !effect.funds(demand, work)? || !effect.performed(work)? { return Ok(Default::default()); }
        if effect.work_source_turn() != Some(self.source) || !envelope.is_current(effect) { return Err(ValueError::invariant("native range geometry changed its live Source")); }
        self.geometry = Some(NativeRangePageGeometry { source: self.source, lease: envelope.lease.identity(), body: cursor.body,
            builder: cursor.builder, pages: payload.page_count(), total: cursor.length, next: 0, offset: 0 });
        Ok(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })
    }

    /// 📐️ Produces at most one exact page extent and advances only after its fixed controls are funded.
    pub fn next_page_extent(&mut self, envelope: &NativeRangeResidentEnvelope<'_>, output: &mut Option<NativeRangePageExtent>, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneProgress, ValueError> {
        if output.is_some() || self.closing || self.failed || self.publishing { return Err(ValueError::invariant("native range extent destination or owner is unavailable")); }
        let (Some(geometry), Some(payload)) = (self.geometry.as_mut(), self.builder.published()) else { return Err(ValueError::invariant("native range geometry is absent")) };
        let bytes = std::mem::size_of::<Option<NativeRangePageExtent>>() + 2 * std::mem::size_of::<usize>();
        let demand = RetirementDemand { copy_bytes: bytes, depth: 1, ..Default::default() };
        let work = (bytes as u64).saturating_add(256);
        if effect.grant().maximum_items == 0 || !effect.funds(demand, work)? || !effect.performed(work)? { return Ok(Default::default()); }
        if effect.work_source_turn() != Some(self.source) || geometry.source != self.source || geometry.lease != envelope.lease.identity()
            || geometry.body != envelope.body || geometry.builder != self.builder.native_header_identity()
            || !envelope.is_current(effect) || payload.page_count() != geometry.pages || payload.len() != geometry.total {
            return Err(ValueError::invariant("native range extent lost its exact source or builder"));
        }
        if geometry.next == geometry.pages { return Ok(Default::default()); }
        let page = payload.page(geometry.next).ok_or_else(|| ValueError::invariant("native range page is absent"))?;
        let length = page.len();
        let end = page_extent_end(geometry.offset, length, geometry.total).ok_or_else(|| ValueError::invariant("native range page extent is invalid"))?;
        if geometry.next + 1 == geometry.pages && end != geometry.total { return Err(ValueError::invariant("native range pages do not cover the body")); }
        *output = Some(NativeRangePageExtent { source: geometry.source, lease: geometry.lease, body: geometry.body,
            builder: geometry.builder, index: geometry.next, offset: geometry.offset, length });
        geometry.next += 1;
        geometry.offset = end;
        Ok(RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, ..Default::default() })
    }

    /// 🏁️ Confirms that all original page metadata has been visited under the same live authority.
    pub fn page_geometry_complete(&self, envelope: &NativeRangeResidentEnvelope<'_>, effect: &RetainedAllocationEffect<'_>) -> bool {
        self.geometry.as_ref().is_some_and(|geometry| !self.closing && !self.failed && !self.publishing
            && effect.work_source_turn() == Some(self.source) && geometry.source == self.source && envelope.is_current(effect)
            && geometry.lease == envelope.lease.identity() && geometry.body == envelope.body
            && geometry.builder == self.builder.native_header_identity() && geometry.next == geometry.pages && geometry.offset == geometry.total
            && self.builder.published().is_some_and(|payload| payload.page_count() == geometry.pages && payload.len() == geometry.total))
    }

    /// 🎟️ Adopts a real host page reservation only after this private payload seals.
    pub fn reserve_host_page(&mut self, envelope: &NativeRangeResidentEnvelope<'_>, registry: &'static semio_framework_job::OriginalJobPageReturnRegistry<N>, cx: &mut semio_framework_job::StepContext<'_>) -> Result<bool, semio_framework_job::OriginalTurnFailure> {
        let sealed = self.builder.published().is_some_and(|payload| self.cursor.as_ref().is_some_and(|cursor|
            !cursor.failed && cursor.body == envelope.body && cursor.builder == self.builder.native_header_identity()
                && cursor.ledger == cx.payload_authority_identity() && cursor.offset == cursor.length
                && payload.len() == cursor.length && payload.payload_authority_identity() == Some(cursor.ledger)));
        if !can_adopt_reservation(cx.original_source_turn_identity() == Some(self.source), !self.closing && !self.failed && !self.publishing, sealed) {
            return Err(ValueError::invariant("native range reservation requires the sealed same-Source transaction").into());
        }
        envelope.reserve_host_page_return(registry, &mut self.reservation, cx)
    }

    /// 📤️ Publishes one sealed page into the exact original host reservation, retaining its owner.
    pub fn publish_host_page(&mut self, envelope: &NativeRangeResidentEnvelope<'_>, registry: &'static semio_framework_job::OriginalJobPageReturnRegistry<N>, cx: &mut semio_framework_job::StepContext<'_>) -> Result<bool, semio_framework_job::OriginalTurnFailure> {
        use semio_framework_job::receive_original_retained_work;
        use semio_framework_value::{RetainedCloneStep, RetainedWorkOutcome};
        use semio_framework_value::retained_clone::retained_clone_grant_admits;
        let sealed = self.builder.published().is_some_and(|payload| self.cursor.as_ref().is_some_and(|cursor|
            !cursor.failed && cursor.body == envelope.body && cursor.builder == self.builder.native_header_identity()
                && cursor.ledger == cx.payload_authority_identity() && cursor.offset == cursor.length
                && (self.publishing || (payload.len() == cursor.length && payload.payload_authority_identity() == Some(cursor.ledger)))));
        let reserved = self.reservation.as_ref().is_some_and(|owner| owner.belongs_to(registry) && (owner.ready() || self.page.is_some()));
        if !can_publish_host_page(cx.original_source_turn_identity() == Some(self.source), true, sealed, reserved, !self.closing && !self.failed) {
            return Err(ValueError::invariant("native range host publication changed its sealed owner, reservation, or Source").into());
        }
        if !envelope.validate_host_turn(cx)? { return Ok(false); }
        if self.page.is_some() { return Ok(true); }
        if !self.publishing {
            let bytes = std::mem::size_of::<bool>();
            let demand = RetirementDemand { copy_bytes: bytes, depth: 1, ..Default::default() };
            let work = (bytes as u64).saturating_add(256);
            let grant = cx.retained_grant();
            if cx.should_yield() || cx.is_cancelled() || cx.fuel_remaining() < work || !retained_clone_grant_admits(grant, demand) { return Ok(false); }
            let Some((result, performed)) = cx.with_original_source_effect(grant, |_, effect| {
                if !effect.funds(demand, work)? || !effect.performed(work)? { return Ok(false); }
                if !envelope.is_current(effect) { return Err(ValueError::invariant("native range host publication lost its authority")); }
                self.publishing = true;
                Ok(true)
            })? else { return Ok(false) };
            let posted = result.map(|done| RetainedCloneStep::Progress(if done { RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, ..Default::default() } } else { Default::default() }));
            if let Err(error) = receive_original_retained_work(cx, RetainedWorkOutcome { result: posted, work: performed }) { self.failed = true; return Err(error); }
            return Ok(false);
        }
        let Some(reservation) = self.reservation.as_mut() else { return Err(ValueError::invariant("native range host reservation disappeared").into()) };
        let Some(payload) = self.builder.sealed_original_mut() else { return Err(ValueError::invariant("native range sealed payload is unavailable").into()) };
        let result = reservation.publish_last(payload, &mut self.page, cx);
        if result.is_err() { self.failed = true; }
        result
    }

    fn single_page_is_exact(&self, envelope: &NativeRangeResidentEnvelope<'_>, effect: &RetainedAllocationEffect<'_>) -> bool {
        let (Some(cursor), Some(page), Some(payload)) = (self.cursor.as_ref(), self.page.as_ref(), self.builder.published()) else { return false };
        let live = !self.closing && !self.failed && self.publishing && self.reservation.is_some()
            && effect.work_source_turn() == Some(self.source) && envelope.is_current(effect);
        let same_body = !cursor.failed && cursor.body == envelope.body && cursor.builder == self.builder.native_header_identity()
            && cursor.offset == cursor.length;
        can_checkpoint_single(live, same_body, page.original_page_index() == 0,
            page.bytes().len() == cursor.length, payload.len() == 0 && payload.page_count() == 0)
    }

    /// 🧷️ Pays a synchronous one-page checkpoint; it carries no actor delivery permission.
    pub fn single_page_checkpoint<'view, 'body>(
        &'view self, envelope: &'view NativeRangeResidentEnvelope<'body>, effect: &mut RetainedAllocationEffect<'_>,
    ) -> Result<(Option<NativeRangeHostPageCheckpoint<'view, 'body, N>>, RetainedCloneProgress), ValueError> {
        let bytes = std::mem::size_of::<Option<NativeRangeHostPageCheckpoint<'view, 'body, N>>>();
        let demand = RetirementDemand { copy_bytes: bytes, depth: 1, ..Default::default() };
        let work = (bytes as u64).saturating_add(256);
        if effect.grant().maximum_items == 0 || !effect.funds(demand, work)? || !effect.performed(work)? { return Ok((None, Default::default())); }
        if !self.single_page_is_exact(envelope, effect) { return Err(ValueError::invariant("native range host page is not the exact live single-page response")); }
        let checkpoint = NativeRangeHostPageCheckpoint { owner: self, envelope, _not_send: std::marker::PhantomData };
        Ok((Some(checkpoint), RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, ..Default::default() }))
    }

    /// ♻️ Returns page and reservation owners, then retires cursor and builder under the original Source.
    pub fn close_step(&mut self, returned_page: &mut Option<semio_framework_job::OriginalSuppliedJobPage>, returned: &mut Option<semio_framework_job::OriginalJobPageReservation<N>>, cx: &mut semio_framework_job::StepContext<'_>) -> Result<bool, semio_framework_job::OriginalTurnFailure> {
        use semio_framework_job::close_original_source_effect_step;
        use semio_framework_value::{RetainedCloneStep, RetainedWorkOutcome, RetainedWorkPoll};
        if cx.original_source_turn_identity() != Some(self.source) { return Err(ValueError::invariant("native range transaction close changed Source").into()); }
        if !self.closing {
            let bytes = std::mem::size_of::<bool>();
            let demand = RetirementDemand { copy_bytes: bytes, depth: 1, ..Default::default() };
            close_original_source_effect_step(cx, demand, |effect| {
                let mut changed = false;
                let result = (|| { if !effect.funds(demand, bytes as u64)? || !effect.performed(bytes as u64)? { return Ok(RetainedCloneStep::Progress(Default::default())); }
                    self.closing = true; changed = true; Ok(RetainedCloneStep::Progress(RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, ..Default::default() })) })();
                RetainedWorkPoll::Complete(RetainedWorkOutcome::<_, ValueError> { result, work: if changed { bytes as u128 } else { 0 } })
            })?;
            return Ok(false);
        }
        if self.page.is_some() {
            if returned_page.is_some() { return Err(ValueError::invariant("native range page return slot is occupied").into()); }
            let bytes = 2 * std::mem::size_of::<Option<semio_framework_job::OriginalSuppliedJobPage>>();
            let demand = RetirementDemand { copy_bytes: bytes, depth: 1, ..Default::default() };
            close_original_source_effect_step(cx, demand, |effect| {
                let mut moved = false;
                let result = (|| { if !effect.funds(demand, bytes as u64)? || !effect.performed(bytes as u64)? { return Ok(RetainedCloneStep::Progress(Default::default())); }
                    *returned_page = self.page.take(); moved = true; Ok(RetainedCloneStep::Progress(RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, ..Default::default() })) })();
                RetainedWorkPoll::Complete(RetainedWorkOutcome::<_, ValueError> { result, work: if moved { bytes as u128 } else { 0 } })
            })?;
            return Ok(false);
        }
        if self.reservation.is_some() {
            if returned.is_some() { return Err(ValueError::invariant("native range reservation return slot is occupied").into()); }
            let bytes = 2 * std::mem::size_of::<Option<semio_framework_job::OriginalJobPageReservation<N>>>();
            let demand = RetirementDemand { copy_bytes: bytes, depth: 1, ..Default::default() };
            close_original_source_effect_step(cx, demand, |effect| {
                let mut moved = false;
                let result = (|| { if !effect.funds(demand, bytes as u64)? || !effect.performed(bytes as u64)? { return Ok(RetainedCloneStep::Progress(Default::default())); }
                    *returned = self.reservation.take(); moved = true; Ok(RetainedCloneStep::Progress(RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, ..Default::default() })) })();
                RetainedWorkPoll::Complete(RetainedWorkOutcome::<_, ValueError> { result, work: if moved { bytes as u128 } else { 0 } })
            })?;
            return Ok(false);
        }
        if self.geometry.is_some() {
            let bytes = std::mem::size_of::<Option<NativeRangePageGeometry>>();
            let demand = RetirementDemand { copy_bytes: bytes, depth: 1, ..Default::default() };
            close_original_source_effect_step(cx, demand, |effect| {
                let mut removed = false;
                let result = (|| { if !effect.funds(demand, bytes as u64)? || !effect.performed(bytes as u64)? { return Ok(RetainedCloneStep::Progress(Default::default())); }
                    self.geometry.take(); removed = true; Ok(RetainedCloneStep::Progress(RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, ..Default::default() })) })();
                RetainedWorkPoll::Complete(RetainedWorkOutcome::<_, ValueError> { result, work: if removed { bytes as u128 } else { 0 } })
            })?;
            return Ok(false);
        }
        if self.cursor.is_some() {
            let bytes = std::mem::size_of::<Option<NativeRangePageCopy>>();
            let demand = RetirementDemand { copy_bytes: bytes, depth: 1, ..Default::default() };
            close_original_source_effect_step(cx, demand, |effect| {
                let mut removed = false;
                let result = (|| { if !effect.funds(demand, bytes as u64)? || !effect.performed(bytes as u64)? { return Ok(RetainedCloneStep::Progress(Default::default())); }
                    self.cursor.take(); removed = true; Ok(RetainedCloneStep::Progress(RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, ..Default::default() })) })();
                RetainedWorkPoll::Complete(RetainedWorkOutcome::<_, ValueError> { result, work: if removed { bytes as u128 } else { 0 } })
            })?;
            return Ok(false);
        }
        if !self.builder.terminal_is_empty() {
            let demand = self.builder.retirement_demands()?;
            close_original_source_effect_step(cx, demand, |effect| RetainedWorkPoll::Complete(self.builder.close_step(effect)))?;
            return Ok(false);
        }
        Ok(true)
    }

    /// ♻️ Confirms the private payload and cursor have completed controlled close.
    pub fn terminal_is_empty(&self) -> bool { self.closing && self.page.is_none() && self.reservation.is_none() && self.geometry.is_none() && self.cursor.is_none() && self.builder.terminal_is_empty() }
}

impl<const N: usize> semio_framework_value::retirement::RetireOwned for NativeRangeHostTransaction<N> {
    type RetirementCursor = semio_framework_value::retirement::Leaf<Self>;
    fn retirement_ready(&self) -> bool { self.terminal_is_empty() }
    fn retirement_seed(self) -> Self::RetirementCursor { semio_framework_value::retirement::leaf(self) }
    fn retirement_birth_bytes(&self) -> Option<usize> { self.terminal_is_empty().then_some(semio_framework_value::retirement::leaf_birth_bytes::<Self>()) }
    fn retirement_cold_bytes(&self) -> Option<usize> { None }
    fn controlled_retirement_supported() -> bool { true }
    fn retirement_element_copy_bytes() -> usize { std::mem::size_of::<Self>() }
}

/// 🧷️ Exclusively borrows a complete paid body and its actual authority without moving either.
#[must_use]
pub struct NativeRangeResidentEnvelope<'a> {
    lease: &'a NativeRangeLease,
    receipt: &'a NativeRangeMembershipReceipt,
    witness: &'a NativeRangeHostSourceWitness,
    recipient: &'a mut NativeRangeRecipient,
    handback: &'a NativeRangeHandback,
    body: NativeRangeBodyIdentity,
}

impl<'a> NativeRangeResidentEnvelope<'a> {
    /// 📏️ Quotes the fixed borrowed reservation and its validation work.
    pub fn reservation_quote() -> (RetirementDemand, u64) {
        let bytes = std::mem::size_of::<Self>();
        (RetirementDemand { copy_bytes: bytes, depth: 1, ..Default::default() }, bytes as u64)
    }

    /// 🔒️ Borrows only an exact live response; refusal and cancellation leave every owner in place.
    pub fn reserve(
        lease: &'a NativeRangeLease, receipt: &'a NativeRangeMembershipReceipt, witness: &'a NativeRangeHostSourceWitness,
        recipient: &'a mut NativeRangeRecipient, handback: &'a NativeRangeHandback, effect: &mut RetainedAllocationEffect<'_>,
    ) -> Result<(Option<Self>, RetainedCloneProgress), ValueError> {
        let packet = lease.packet();
        let body = recipient.completed_body(handback).ok_or_else(|| ValueError::invariant("native range response is incomplete"))?;
        let to = packet.offset().checked_add(u64::from(packet.length()));
        let interval = to.is_some_and(|to| body.matches_url(packet.url(), packet.offset(), to))
            && usize::try_from(packet.length()).ok() == Some(body.len())
            && receipt.identity().revision == packet.revision();
        if !can_reserve(receipt.matches(lease), witness.matches(lease, effect), body.matches_source(effect), interval, receipt.matches_body(&body)) {
            return Err(ValueError::invariant("native range response authority differs"));
        }
        let identity = body.identity();
        let (demand, work) = Self::reservation_quote();
        if effect.grant().maximum_items == 0 || !effect.funds(demand, work)? || !effect.performed(work)? { return Ok((None, Default::default())); }
        let progress = RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() };
        Ok((Some(Self { lease, receipt, witness, recipient, handback, body: identity }), progress))
    }

    /// 🌱️ Pays and binds a resident cursor to an empty initialized original payload builder.
    fn begin_host_copy(
        &self, builder: &semio_framework_job::RetainedPayloadBuilder, output: &mut Option<NativeRangePageCopy>,
        cx: &mut semio_framework_job::StepContext<'_>,
    ) -> Result<bool, semio_framework_job::OriginalTurnFailure> {
        use semio_framework_job::receive_original_retained_work;
        use semio_framework_value::{RetainedCloneStep, RetainedWorkOutcome};
        use semio_framework_value::retained_clone::retained_clone_grant_admits;
        if output.is_some() || !builder.is_pristine_original() {
            return Err(ValueError::invariant("native range copy requires a vacant cursor and empty original builder").into());
        }
        let bytes = std::mem::size_of::<Option<NativeRangePageCopy>>();
        let demand = RetirementDemand { copy_bytes: bytes, depth: 1, ..Default::default() };
        let work = (bytes as u64).saturating_add(256);
        let grant = cx.retained_grant();
        if cx.should_yield() || cx.is_cancelled() || cx.fuel_remaining() < work || !retained_clone_grant_admits(grant, demand) { return Ok(false); }
        let builder_id = builder.native_header_identity();
        let ledger = cx.payload_authority_identity();
        let Some((result, performed)) = cx.with_original_source_effect(grant, |_, effect| {
            if !effect.funds(demand, work)? || !effect.performed(work)? { return Ok(false); }
            if !self.is_current(effect) { return Err(ValueError::invariant("native range copy lost its exact authority")); }
            let body = self.recipient.completed_body(self.handback).ok_or_else(|| ValueError::invariant("native range copy body is incomplete"))?;
            *output = Some(NativeRangePageCopy { body: body.identity(), builder: builder_id, ledger, offset: 0, length: body.len(), failed: false });
            Ok(true)
        })? else { return Ok(false) };
        let mut admitted = false;
        let posted = result.map(|done| { admitted = done; RetainedCloneStep::Progress(if done { RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, ..Default::default() } } else { Default::default() }) });
        if let Err(error) = receive_original_retained_work(cx, RetainedWorkOutcome { result: posted, work: performed }) {
            if let Some(cursor) = output.as_mut() { cursor.failed = true; }
            return Err(error);
        }
        Ok(admitted)
    }

    /// 👣️ Copies at most one authenticated fragment into the same original host builder.
    fn copy_host_page_step(
        &self, builder: &mut semio_framework_job::RetainedPayloadBuilder, cursor: &mut NativeRangePageCopy,
        cx: &mut semio_framework_job::StepContext<'_>,
    ) -> Result<bool, semio_framework_job::OriginalTurnFailure> {
        use semio_framework_job::receive_original_retained_work;
        use semio_framework_value::{RetainedCloneStep, RetainedWorkOutcome};
        use semio_framework_value::retained_clone::retained_clone_grant_admits;
        let Some(payload) = builder.original() else { return Err(ValueError::invariant("native range copy builder is absent").into()) };
        if cursor.failed || cursor.body != self.body || cursor.builder != builder.native_header_identity()
            || cursor.ledger != cx.payload_authority_identity() || payload.len() != cursor.offset
            || payload.payload_authority_identity().is_some_and(|identity| identity != cursor.ledger) {
            return Err(ValueError::invariant("native range copy changed its resident owner or Source").into());
        }
        let demand = RetirementDemand { depth: 1, ..Default::default() };
        let work = 512;
        let grant = cx.retained_grant();
        if cx.should_yield() || cx.is_cancelled() || cx.fuel_remaining() < work || !retained_clone_grant_admits(grant, demand) { return Ok(false); }
        let Some((result, performed)) = cx.with_original_source_effect(grant, |_, effect| {
            if !effect.funds(demand, work)? || !effect.performed(256)? { return Ok(None); }
            if !self.is_current(effect) { return Err(ValueError::invariant("native range copy lost its live authority")); }
            let body = self.recipient.completed_body(self.handback).ok_or_else(|| ValueError::invariant("native range copy body is incomplete"))?;
            if body.identity() != cursor.body || body.len() != cursor.length { return Err(ValueError::invariant("native range copy body changed")); }
            if cursor.offset == cursor.length { return Ok(None); }
            body.fragment(effect, cursor.offset, 256)
        })? else { return Ok(false) };
        let mut fragment = None;
        let posted = result.map(|part| { fragment = part; RetainedCloneStep::Progress(if performed == 0 { Default::default() } else { RetainedCloneProgress { copied_items: 1, ..Default::default() } }) });
        receive_original_retained_work(cx, RetainedWorkOutcome { result: posted, work: performed })?;
        if performed == 0 { return Ok(false); }
        if cursor.offset == cursor.length {
            if builder.published().is_none() {
                let turn = builder.seal(cx);
                if let Err(error) = receive_original_retained_work(cx, turn) { cursor.failed = true; return Err(error); }
            }
            return Ok(builder.published().is_some());
        }
        let Some(fragment) = fragment else { return Ok(false) };
        let mut copied = 0;
        let turn = builder.append_original(cx, fragment.bytes(), &mut copied);
        let Some(next) = copied_end(cursor.offset, copied, cursor.length) else { cursor.failed = true; return Err(ValueError::invariant("native range copy exceeded its body").into()) };
        cursor.offset = next;
        if let Err(error) = receive_original_retained_work(cx, turn) { cursor.failed = true; return Err(error); }
        Ok(false)
    }

    fn validate_host_turn(&self, cx: &mut semio_framework_job::StepContext<'_>) -> Result<bool, semio_framework_job::OriginalTurnFailure> {
        use semio_framework_job::receive_original_retained_work;
        use semio_framework_value::{RetainedCloneStep, RetainedWorkOutcome};
        use semio_framework_value::retained_clone::retained_clone_grant_admits;
        let demand = RetirementDemand { depth: 1, ..Default::default() };
        let work = 256;
        let grant = cx.retained_grant();
        let funded = cx.fuel_remaining() >= work && retained_clone_grant_admits(grant, demand);
        if !can_reserve_page(true, funded, cx.should_yield() || cx.is_cancelled()) { return Ok(false); }
        let Some((result, performed)) = cx.with_original_source_effect(grant, |_, effect| {
            if !effect.funds(demand, work)? || !effect.performed(work)? { return Ok(RetainedCloneProgress::default()); }
            if !can_reserve_page(self.is_current(effect), true, false) { return Err(ValueError::invariant("native range page reservation lost its exact authority")); }
            Ok(RetainedCloneProgress { copied_items: 1, ..Default::default() })
        })? else { return Ok(false) };
        receive_original_retained_work(cx, RetainedWorkOutcome { result: result.map(RetainedCloneStep::Progress), work: performed })?;
        Ok(performed != 0)
    }

    /// 🎟️ Reserves an original host page return slot; it does not admit a guest response.
    pub fn reserve_host_page_return<const N: usize>(
        &self, registry: &'static semio_framework_job::OriginalJobPageReturnRegistry<N>,
        output: &mut Option<semio_framework_job::OriginalJobPageReservation<N>>, cx: &mut semio_framework_job::StepContext<'_>,
    ) -> Result<bool, semio_framework_job::OriginalTurnFailure> {
        if !self.validate_host_turn(cx)? { return Ok(false); }
        registry.reserve(output, cx)
    }

    /// 🔍️ Rechecks the same paid owner and live authority without publishing any bytes.
    pub fn is_current(&self, effect: &RetainedAllocationEffect<'_>) -> bool {
        let Some(body) = self.recipient.completed_body(self.handback) else { return false };
        let packet = self.lease.packet();
        let interval = packet.offset().checked_add(u64::from(packet.length()))
            .is_some_and(|to| body.matches_url(packet.url(), packet.offset(), to))
            && usize::try_from(packet.length()).ok() == Some(body.len())
            && self.receipt.identity().revision == packet.revision();
        can_reserve(self.receipt.matches(self.lease), self.witness.matches(self.lease, effect), body.matches_source(effect), interval && body.identity() == self.body, self.receipt.matches_body(&body))
    }
}

#[cfg(test)]
#[path = "native-range-response-tests.rs"]
mod tests;
