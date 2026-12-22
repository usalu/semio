//! 📨️ Funded raster request admission before decode or GPU publication.

use super::{admit_raster_request_stamp, decode::PendingRasterDecode, CheckedRasterSource, PagedRasterUri, PendingRasterDecodeStatus as Status, RasterDecodeMime, RasterRequestStamp, RASTER_UPLOAD_KEY_BYTE_CAPACITY};
use semio_framework_value::{retirement::controlled::ControlledRetirement, RetainedAllocationEffect, RetainedCloneProgress, RetainedCloneStep, RetirementDemand, RetirementPollExit, SharedUtf8, ValueError, ValueRefusalKind};
use semio_ui_prepared::{PreparedRasterRejected, PreparedRasterReservation};
use std::{fmt::Write as _, mem::size_of, ops::Range};

pub struct PendingRasterOffer {
    names: [u8; RASTER_UPLOAD_KEY_BYTE_CAPACITY],
    host_bytes: usize,
    names_bytes: usize,
    generation: u64,
    decoder: ControlledRetirement<PendingRasterDecode>,
    stamp: Option<RasterRequestStamp>,
    key: ControlledRetirement<String>,
    reservation: Option<PreparedRasterReservation>,
    rejection: Option<PreparedRasterRejected>,
    closing: bool,
}

impl PendingRasterOffer {
    pub fn admission_demand(host: &str, layer: &str) -> (RetirementDemand, u64) {
        let length = host.len().saturating_add(layer.len());
        (transfer(size_of::<Self>() + size_of::<CheckedRasterSource>() + length), length as u64 + 3)
    }

    pub fn admit(host: &str, layer: &str, source: &SharedUtf8, range: Range<usize>, mime: RasterDecodeMime, generation: u64, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<(Self, RetainedCloneProgress)>, ValueError> {
        let (demand, work) = Self::admission_demand(host, layer);
        let host_bytes = host.len();
        let names_bytes = host_bytes.checked_add(layer.len()).filter(|length| *length <= RASTER_UPLOAD_KEY_BYTE_CAPACITY)
            .ok_or_else(|| ValueError::literal(ValueRefusalKind::InvalidValue, "raster request name exceeds its fixed input extent"))?;
        if host.is_empty() || layer.is_empty() { return Err(ValueError::literal(ValueRefusalKind::InvalidValue, "raster host or asset is empty")); }
        if !effect.funds(demand, work)? { return Ok(None); }
        if !effect.performed(names_bytes as u64 + 1)? { return Err(work_limit()); }
        let Some((source, mut progress)) = CheckedRasterSource::admit(source, range, mime, generation, effect)? else { return Ok(None); };
        let mut names = [0; RASTER_UPLOAD_KEY_BYTE_CAPACITY];
        names[..host_bytes].copy_from_slice(host.as_bytes());
        names[host_bytes..names_bytes].copy_from_slice(layer.as_bytes());
        progress.copied_bytes = demand.copy_bytes;
        Ok(Some((Self {
            names, host_bytes, names_bytes, generation,
            decoder: ControlledRetirement::retain(PendingRasterDecode::new(source)),
            stamp: None, key: ControlledRetirement::empty(), reservation: None, rejection: None, closing: false
        }, progress)))
    }

    fn exact(&self, host: &str, layer: &str, source: &SharedUtf8, range: &Range<usize>, mime: RasterDecodeMime, generation: u64) -> bool {
        &self.names[..self.host_bytes] == host.as_bytes() && &self.names[self.host_bytes..self.names_bytes] == layer.as_bytes()
            && self.decoder.original().is_some_and(|decoder| decoder.matches(source, range, mime, generation))
    }

    pub fn attach_decoded(&mut self, original: &SharedUtf8, range: &Range<usize>, generation: u64, decoded: &mut Option<Box<PagedRasterUri>>, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<RetainedCloneProgress>, ValueError> {
        let source = self.decoder.original_mut().and_then(PendingRasterDecode::source_mut)
            .ok_or_else(|| ValueError::invariant("raster decoder admission is already closed"))?;
        source.attach_decoded(original, range, generation, decoded, effect)
    }

    pub fn needs_close(&self) -> bool { self.closing }

    pub fn ready(&self) -> bool { self.reservation.is_some() && self.decoder.original_is_untouched() }

    pub fn into_parts(mut self) -> Result<(PendingRasterDecode, PreparedRasterReservation, u64), Self> {
        if !self.ready() { return Err(self); }
        Ok((self.decoder.take_original().unwrap(), self.reservation.take().unwrap(), self.generation))
    }

    fn key_extent(&self, stamp: &RasterRequestStamp) -> Result<usize, ValueError> {
        let bytes = "canvas-image:".len() + self.host_bytes.ilog10() as usize + 1 + self.names_bytes + 2
            + stamp.value().ilog10() as usize + 1;
        if bytes > RASTER_UPLOAD_KEY_BYTE_CAPACITY {
            return Err(ValueError::literal(ValueRefusalKind::InvalidValue, "raster texture key exceeds its fixed extent"));
        }
        Ok(bytes)
    }

    fn offer_demand(&self, handoff: usize) -> Result<(RetirementDemand, u64), ValueError> {
        if self.ready() { return Ok((transfer(handoff), 1)); }
        if self.rejection.is_some() { return Ok((RetirementDemand::default(), 0)); }
        if self.key.original().is_some_and(|key| !key.is_empty()) {
            return Ok((transfer(size_of::<PreparedRasterReservation>() + size_of::<PreparedRasterRejected>() + size_of::<String>() + size_of::<bool>()), 1));
        }
        if let Some(stamp) = &self.stamp {
            let bytes = self.key_extent(stamp)?;
            return Ok((RetirementDemand { capacity_bytes: bytes, ..transfer(bytes + size_of::<String>()) }, bytes as u64 + 1));
        }
        Ok((transfer(size_of::<RasterRequestStamp>()), 1))
    }

    pub fn next_demand(&self, host: &str, layer: &str, source: &SharedUtf8, range: &Range<usize>, mime: RasterDecodeMime, generation: u64, handoff: usize) -> Result<(RetirementDemand, u64), ValueError> {
        let (demand, work) = self.offer_demand(handoff)?;
        if !self.exact(host, layer, source, range, mime, generation) {
            return Err(ValueError::literal(ValueRefusalKind::InvalidValue, "raster offer no longer matches its original identity"));
        }
        Ok((demand, work + self.names_bytes as u64 + 1))
    }

    pub fn advance(&mut self, host: &str, layer: &str, source: &SharedUtf8, range: &Range<usize>, mime: RasterDecodeMime, generation: u64, effect: &mut RetainedAllocationEffect<'_>) -> Result<(Status, RetainedCloneProgress), RetirementPollExit> {
        let (demand, work) = self.next_demand(host, layer, source, range, mime, generation, 0)?;
        if !effect.funds(demand, work)? { return Ok((Status::Pending, Default::default())); }
        if !effect.performed(self.names_bytes as u64 + 1)? { return Err(work_limit().into()); }
        if self.ready() { return Ok((Status::Pending, Default::default())); }
        if self.rejection.is_some() { return Ok((Status::Refused, Default::default())); }
        if self.key.original().is_some_and(|key| !key.is_empty()) {
            if !effect.performed(1)? { return Err(work_limit().into()); }
            let key = self.key.take_original().ok_or_else(|| ValueError::invariant("raster texture key is no longer available"))?;
            let bytes = self.decoder.original().expect("raster offer identity confirmed").encoded_len();
            match PreparedRasterReservation::try_reserve_source(key, bytes) {
                Ok(reservation) => self.reservation = Some(reservation),
                Err(rejection) => { self.rejection = Some(rejection); self.closing = true; }
            }
            return Ok((if self.rejection.is_some() { Status::Refused } else { Status::Pending }, progress(demand.copy_bytes)));
        }
        if let Some(stamp) = &self.stamp {
            let bytes = self.key_extent(stamp)?;
            if effect.actual().is_some() { return Err(ValueError::invariant("raster key allocation marker is occupied").into()); }
            if !effect.performed(bytes as u64 + 1)? { return Err(work_limit().into()); }
            let mut key = String::new();
            *effect.actual() = Some(0);
            let reservation = key.try_reserve_exact(bytes);
            let actual = key.capacity();
            *effect.actual() = Some(actual);
            if reservation.is_err() || actual > effect.grant().maximum_capacity_bytes {
                self.key = ControlledRetirement::retain(key);
                return Err(ValueError::literal(ValueRefusalKind::AllocationFailed, "raster texture key allocation refused")
                    .with_retained_progress(RetainedCloneProgress { retained_capacity_bytes: actual, ..progress(size_of::<String>()) }).into());
            }
            write!(&mut key, "canvas-image:{}:{host}{layer}:{}", self.host_bytes, stamp.value())
                .expect("formatting into an allocated raster texture key");
            self.key = ControlledRetirement::retain(key);
            return Ok((Status::Pending, RetainedCloneProgress { retained_capacity_bytes: actual, ..progress(demand.copy_bytes) }));
        }
        if let Some((stamp, progress)) = admit_raster_request_stamp(effect)? {
            self.stamp = Some(stamp);
            return Ok((Status::Pending, progress));
        }
        Ok((Status::Pending, Default::default()))
    }

    pub fn terminal_is_empty(&self) -> bool {
        self.decoder.terminal_is_empty() && self.key.terminal_is_empty() && self.reservation.is_none() && self.rejection.is_none()
    }

    pub fn next_close_demand(&self, body: usize) -> Result<(RetirementDemand, u64), ValueError> {
        if let Some(rejection) = &self.rejection { return rejection_demand(rejection, body); }
        if self.reservation.is_some() { return Ok((transfer(size_of::<PreparedRasterReservation>() + size_of::<PreparedRasterRejected>()), 1)); }
        if !self.key.terminal_is_empty() { return Ok((self.key.next_demand(body)?, self.key.next_computational_work(body)?)); }
        Ok((self.decoder.next_demand(body)?, self.decoder.next_computational_work(body)?))
    }

    pub fn close_step(&mut self, body: usize, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, RetirementPollExit> {
        if self.rejection.is_some() { return close_rejection(&mut self.rejection, body, effect); }
        if self.reservation.is_some() {
            let (demand, work) = self.next_close_demand(body)?;
            if !effect.funds(demand, work)? { return Ok(RetainedCloneStep::Progress(Default::default())); }
            if !effect.performed(work)? { return Err(work_limit().into()); }
            self.rejection = self.reservation.take().map(|reservation| reservation.reject("pending raster offer retired", Vec::new()));
            return Ok(RetainedCloneStep::Progress(progress(demand.copy_bytes)));
        }
        if !self.key.terminal_is_empty() {
            return Ok(RetainedCloneStep::Progress(RetirementPollExit::resume(self.key.step(body, effect))?.progress()));
        }
        RetirementPollExit::resume(self.decoder.step(body, effect))
    }
}

pub(crate) fn rejection_demand(rejection: &PreparedRasterRejected, body: usize) -> Result<(RetirementDemand, u64), ValueError> {
    if rejection.terminal_is_empty() { return Ok((transfer(size_of::<Option<PreparedRasterRejected>>()), 1)); }
    let grant = rejection.next_close_demands(body)?;
    Ok((RetirementDemand { copy_bytes: grant.maximum_copy_bytes, capacity_bytes: grant.maximum_capacity_bytes,
        release_bytes: grant.maximum_release_bytes, depth: grant.maximum_depth, ..Default::default() }, 1))
}

pub(crate) fn close_rejection(slot: &mut Option<PreparedRasterRejected>, body: usize, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, RetirementPollExit> {
    let Some(rejection) = slot.as_mut() else { return Ok(RetainedCloneStep::Complete(Default::default())); };
    let (demand, work) = rejection_demand(rejection, body)?;
    if !effect.funds(demand, work)? { return Ok(RetainedCloneStep::Progress(Default::default())); }
    if !effect.performed(work)? { return Err(work_limit().into()); }
    if rejection.terminal_is_empty() {
        *slot = None;
        return Ok(RetainedCloneStep::Progress(progress(demand.copy_bytes)));
    }
    let grant = effect.grant();
    let step = rejection.close_step(grant)?.admit(grant, rejection.terminal_is_empty())?;
    Ok(RetainedCloneStep::Progress(step.progress()))
}

fn transfer(copy_bytes: usize) -> RetirementDemand { RetirementDemand { copy_bytes, depth: 1, ..Default::default() } }
fn progress(copied_bytes: usize) -> RetainedCloneProgress { RetainedCloneProgress { copied_items: 1, copied_bytes, ..Default::default() } }
fn work_limit() -> ValueError { ValueError::literal(ValueRefusalKind::WorkLimit, "raster request admission exceeded original work") }
