//! 🗂️ Advances one admitted raster decode, finalizer, queue entry and ready-key transfer.

use super::{decode::PendingRasterDecode, note_raster_upload_pressure, offer::{close_rejection, rejection_demand}, raster_key_matches_parts, CachedRaster, PendingRasterDecodeStatus as Status, PendingRasterQueue, RasterDecodeMime, RASTER_PRESSURE_SCAN_WORK};
use semio_framework_value::{retirement::controlled::ControlledRetirement, OriginalRetirementFailure, RetainedAllocationEffect, RetainedCloneProgress, RetainedCloneStep, RetirementDemand, RetirementPollExit, SharedUtf8, ValueError, ValueRefusalKind};
use semio_ui_prepared::{PreparedRasterFinalizer, PreparedRasterProducer, PreparedRasterRejected, PreparedRasterReservation, RasterUploadAttempt, RasterUploadReceipt};
use std::{mem::size_of, ops::Range};

pub struct PendingRasterDecodeSlot {
    decoder: ControlledRetirement<PendingRasterDecode>,
    reservation: Option<PreparedRasterReservation>,
    rejection: Option<PreparedRasterRejected>,
    finalizer: Option<PreparedRasterFinalizer>,
    producer: Option<PreparedRasterProducer>,
    key: ControlledRetirement<String>,
    receipt: Option<RasterUploadReceipt>,
    attempt: Option<RasterUploadAttempt>,
    dimensions: Option<(u32, u32)>,
    generation: u64,
    wake: fn(),
    issuer: Option<semio_framework_value_source_turn::OriginalSourceTurnIssuerIdentity>,
    enqueued: bool,
    transferred: bool,
    requested_decode: bool,
    closing: bool,
    decode_failure: Option<ControlledRetirement<ValueError>>,
}

impl PendingRasterDecodeSlot {
    pub fn new(decoder: PendingRasterDecode, reservation: PreparedRasterReservation, generation: u64, wake: Option<fn()>, issuer: Option<semio_framework_value_source_turn::OriginalSourceTurnIssuerIdentity>) -> Self {
        Self {
            decoder: ControlledRetirement::retain(decoder), reservation: Some(reservation), rejection: None,
            finalizer: None, producer: None, key: ControlledRetirement::empty(), receipt: None, attempt: None,
            dimensions: None, generation, wake: wake.unwrap_or(|| {}), issuer, enqueued: false, transferred: false, requested_decode: false, closing: false, decode_failure: None,
        }
    }

    pub fn is_enqueued(&self) -> bool { self.enqueued && !self.transferred }
    pub fn has_transferred(&self) -> bool { self.transferred }
    pub fn needs_close(&self) -> bool { self.transferred || self.closing }

    pub fn needs_worker_turn(&self) -> bool {
        self.requested_decode && self.decoder.original().is_some_and(|decoder| {
            if self.decode_failure.is_some() { decoder.has_codec_backing() } else { !decoder.is_decoded() }
        })
    }

    /// 🧵️ Advances the queued original raster under its asset worker's independent allocation grant.
    pub fn advance_worker(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneProgress, OriginalRetirementFailure> {
        if !self.needs_worker_turn() { return Ok(Default::default()); }
        let decoder = self.decoder.original_mut().unwrap();
        let body = effect.grant().maximum_copy_bytes;
        if self.decode_failure.is_some() || decoder.ready_for_codec_close() {
            return match RetirementPollExit::resume(decoder.close_codec_body(body, effect)) {
                Ok(step) => Ok(step.progress()),
                Err(RetirementPollExit::Pending(_)) => Ok(Default::default()),
                Err(RetirementPollExit::Failed(error)) => Err(error),
            };
        }
        if effect.grant().maximum_items < 2 { return Ok(Default::default()); }
        let (mut demand, work) = decoder.next_demand(body)?;
        let failure_bytes = size_of::<Option<ControlledRetirement<ValueError>>>();
        demand.copy_bytes += failure_bytes;
        if !effect.funds(demand, work.saturating_add(1))? { return Ok(Default::default()); }
        perform(effect, 1)?;
        let mut grant = effect.grant();
        grant.maximum_items = (grant.maximum_items - 1).min(512);
        grant.maximum_copy_bytes -= failure_bytes;
        match decoder.advance(&mut effect.nested(grant)) {
            Ok(progress) => Ok(progress),
            Err(error) => {
                let mut progress = error.retained_progress();
                progress.copied_items = progress.copied_items + 1;
                progress.copied_bytes += failure_bytes;
                self.decode_failure = Some(ControlledRetirement::retain(error));
                Ok(progress)
            }
        }
    }

    pub fn identity_work() -> u64 { super::RASTER_UPLOAD_KEY_BYTE_CAPACITY as u64 + 1 }

    pub fn ready_transfer_demand() -> RetirementDemand {
        transfer(size_of::<CachedRaster>() + size_of::<Option<RasterUploadReceipt>>() + size_of::<String>())
    }

    fn key(&self) -> Option<&str> {
        self.reservation.as_ref().map(PreparedRasterReservation::key)
            .or_else(|| self.finalizer.as_ref().and_then(PreparedRasterFinalizer::key))
            .or_else(|| self.key.original().map(String::as_str))
    }

    fn exact(&self, host: &str, layer: &str, source: &SharedUtf8, range: &Range<usize>, mime: RasterDecodeMime, generation: u64) -> bool {
        self.generation == generation
            && self.decoder.original().is_some_and(|decoder| decoder.matches(source, range, mime, generation))
            && self.key().is_none_or(|key| raster_key_matches_parts(key, host, layer))
    }

    fn advance_demand(&self, queue: &PendingRasterQueue) -> Result<(RetirementDemand, u64), ValueError> {
        if self.closing || self.enqueued { return Ok((RetirementDemand::default(), 0)); }
        if self.decode_failure.is_some() {
            return Ok(if self.needs_worker_turn() { (RetirementDemand::default(), 0) } else { (transfer(size_of::<bool>()), 1) });
        }
        if self.producer.is_some() {
            if self.receipt.is_none() { return RasterUploadReceipt::admission_demand(); }
            if self.attempt.is_some() { return Ok((PreparedRasterProducer::upload_attempt_attach_demand(), 1)); }
            return if queue.is_full() {
                let bytes = size_of::<Option<semio_framework_value_source_turn::OriginalSourceTurnIssuerIdentity>>();
                Ok((transfer(bytes), RASTER_PRESSURE_SCAN_WORK * 2 + 1))
            } else { Ok((transfer(size_of::<Option<PreparedRasterProducer>>() + size_of::<bool>()), 1)) };
        }
        if let Some(finalizer) = &self.finalizer {
            if finalizer.is_ready() { return Ok((transfer(size_of::<PreparedRasterProducer>() + size_of::<String>()), 1)); }
            return Ok((finalizer.next_advance_demand()?, 1));
        }
        let decoder = self.decoder.original().ok_or_else(|| ValueError::invariant("raster decode slot lost its original"))?;
        if decoder.dimensions().is_none() {
            return Ok(if self.requested_decode { (RetirementDemand::default(), 0) } else { (transfer(size_of::<bool>()), 1) });
        }
        if self.dimensions.is_none() {
            return Ok((transfer(size_of::<PreparedRasterReservation>() + size_of::<PreparedRasterRejected>() + size_of::<Option<(u32, u32)>>() + size_of::<bool>()), 1));
        }
        Ok((transfer(size_of::<PreparedRasterFinalizer>() + size_of::<PreparedRasterRejected>() + size_of::<Vec<u8>>() + size_of::<bool>()), 1))
    }

    pub fn next_demand(&self, queue: &PendingRasterQueue, host: &str, layer: &str, source: &SharedUtf8, range: &Range<usize>, mime: RasterDecodeMime, generation: u64, _body: usize) -> Result<(RetirementDemand, u64), ValueError> {
        if !self.exact(host, layer, source, range, mime, generation) {
            return Err(ValueError::literal(ValueRefusalKind::InvalidValue, "raster decoder no longer matches its original identity"));
        }
        let (demand, work) = self.advance_demand(queue)?;
        Ok((demand, work.saturating_add(Self::identity_work())))
    }

    pub fn advance(&mut self, queue: &mut PendingRasterQueue, host: &str, layer: &str, source: &SharedUtf8, range: &Range<usize>, mime: RasterDecodeMime, generation: u64, effect: &mut RetainedAllocationEffect<'_>) -> Result<(Status, RetainedCloneProgress), RetirementPollExit> {
        let (demand, work) = self.next_demand(queue, host, layer, source, range, mime, generation, effect.grant().maximum_copy_bytes)?;
        if !effect.funds(demand, work)? { return Ok((Status::Pending, Default::default())); }
        perform(effect, Self::identity_work())?;
        if self.closing { return Ok((Status::Refused, Default::default())); }
        if self.decode_failure.is_some() {
            if self.needs_worker_turn() { return Ok((Status::Pending, Default::default())); }
            perform(effect, 1)?;
            self.closing = true;
            return Ok((Status::Refused, progress(size_of::<bool>())));
        }
        if self.enqueued { return Ok((Status::Ready, Default::default())); }
        if self.producer.is_some() { return self.advance_queue(queue, effect); }
        if let Some(finalizer) = self.finalizer.as_mut() {
            if !finalizer.is_ready() { return Ok((Status::Pending, finalizer.advance(effect)?)); }
            if let Some((producer, key, progress)) = finalizer.take(effect)? {
                self.producer = Some(producer);
                self.key = ControlledRetirement::retain(key);
                return Ok((Status::Pending, progress));
            }
            return Ok((Status::Pending, Default::default()));
        }
        let decoder = self.decoder.original_mut().ok_or_else(|| ValueError::invariant("raster decode slot lost its original"))?;
        let Some((width, height)) = decoder.dimensions() else {
            if self.requested_decode { return Ok((Status::Pending, Default::default())); }
            perform(effect, 1)?;
            self.requested_decode = true;
            return Ok((Status::Pending, progress(size_of::<bool>())));
        };
        perform(effect, 1)?;
        let reservation = self.reservation.take().ok_or_else(|| ValueError::invariant("raster decoder lost reservation"))?;
        if self.dimensions.is_none() {
            match reservation.claim(width, height) {
                Ok(reservation) => {
                    self.dimensions = Some((width, height));
                    self.reservation = Some(reservation);
                }
                Err(rejection) => { self.rejection = Some(rejection); self.closing = true; }
            }
        } else {
            let image = decoder.take_image().expect("raster dimensions confirmed the original image");
            match reservation.begin_finalization(image.pixels, Vec::new(), width, height) {
                Ok(finalizer) => self.finalizer = Some(finalizer),
                Err(rejection) => { self.rejection = Some(rejection); self.closing = true; }
            }
        }
        Ok((if self.rejection.is_some() { Status::Refused } else { Status::Pending }, progress(demand.copy_bytes)))
    }

    fn advance_queue(&mut self, queue: &mut PendingRasterQueue, effect: &mut RetainedAllocationEffect<'_>) -> Result<(Status, RetainedCloneProgress), RetirementPollExit> {
        if self.receipt.is_none() {
            if let Some((receipt, attempt, progress)) = RasterUploadReceipt::new_funded(self.wake, effect)? {
                self.receipt = Some(receipt);
                self.attempt = Some(attempt);
                return Ok((Status::Pending, progress));
            }
            return Ok((Status::Pending, Default::default()));
        }
        if self.attempt.is_some() {
            let progress = self.producer.as_mut().unwrap().attach_upload_attempt(&mut self.attempt, effect)?.unwrap_or_default();
            return Ok((Status::Pending, progress));
        }
        if queue.is_full() { return Ok((Status::Pending, note_raster_upload_pressure(effect)?.unwrap_or_default())); }
        perform(effect, 1)?;
        match queue.push_back(self.producer.take().unwrap()) {
            Ok(()) => self.enqueued = true,
            Err(producer) => { self.producer = Some(producer); return Ok((Status::Pending, Default::default())); }
        }
        Ok((Status::Ready, progress(size_of::<Option<PreparedRasterProducer>>() + size_of::<bool>())))
    }

    pub fn take_ready(&mut self, host: &str, layer: &str, source: &SharedUtf8, range: &Range<usize>, mime: RasterDecodeMime, generation: u64, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<(CachedRaster, RetainedCloneProgress)>, ValueError> {
        if !self.is_enqueued() { return Ok(None); }
        if !self.exact(host, layer, source, range, mime, generation) {
            return Err(ValueError::literal(ValueRefusalKind::InvalidValue, "queued raster no longer matches its original identity"));
        }
        let demand = Self::ready_transfer_demand();
        if !effect.funds(demand, 1)? { return Ok(None); }
        perform(effect, 1)?;
        if !self.key.original_is_untouched() || self.receipt.is_none() || self.dimensions.is_none() {
            return Err(ValueError::invariant("queued raster lacks its complete cache owners"));
        }
        let source = self.decoder.original_mut().and_then(PendingRasterDecode::take_decode_source)
            .ok_or_else(|| ValueError::invariant("queued raster lost its original allocation lease"))?;
        let key = self.key.take_original().unwrap();
        let receipt = self.receipt.take().unwrap();
        let dimensions = self.dimensions.unwrap();
        self.transferred = true;
        Ok(Some((CachedRaster { key, source, generation, dimensions, range: range.clone(), mime, issuer: self.issuer, receipt }, progress(demand.copy_bytes))))
    }

    pub fn terminal_is_empty(&self) -> bool {
        self.decoder.terminal_is_empty() && self.reservation.is_none() && self.rejection.is_none()
            && self.finalizer.is_none() && self.producer.is_none() && self.key.terminal_is_empty()
            && self.receipt.is_none() && self.attempt.is_none() && self.decode_failure.is_none()
    }

    pub fn next_close_demand(&self, body: usize) -> Result<(RetirementDemand, u64), ValueError> {
        if let Some(failure) = &self.decode_failure {
            if failure.terminal_is_empty() { return Ok((transfer(size_of::<Option<ControlledRetirement<ValueError>>>()), 1)); }
            return Ok((failure.next_demand(body)?, failure.next_computational_work(body)?));
        }
        if let Some(rejection) = &self.rejection { return rejection_demand(rejection, body); }
        if self.reservation.is_some() {
            return Ok((transfer(size_of::<PreparedRasterReservation>() + size_of::<PreparedRasterRejected>()), 1));
        }
        if let Some(finalizer) = &self.finalizer {
            if finalizer.terminal_is_empty() { return Ok((transfer(size_of::<Option<PreparedRasterFinalizer>>()), 1)); }
            return Ok((from_grant(finalizer.next_close_demands(body)?), 1));
        }
        if let Some(producer) = &self.producer {
            if producer.terminal_is_empty() { return Ok((transfer(size_of::<Option<PreparedRasterProducer>>()), 1)); }
            return Ok((from_grant(producer.next_close_demands(body)?), 1));
        }
        if let Some(attempt) = &self.attempt {
            return Ok((RetirementDemand { release_bytes: attempt.release_byte_ceiling(), ..transfer(size_of::<Option<RasterUploadAttempt>>()) }, 1));
        }
        if let Some(receipt) = &self.receipt {
            let mut demand = receipt.close_demand();
            demand.copy_bytes += size_of::<Option<RasterUploadReceipt>>();
            return Ok((demand, 2));
        }
        if !self.key.terminal_is_empty() {
            return Ok((self.key.next_demand(body)?, self.key.next_computational_work(body)?));
        }
        Ok((self.decoder.next_demand(body)?, self.decoder.next_computational_work(body)?))
    }

    pub fn close_step(&mut self, body: usize, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, RetirementPollExit> {
        if self.rejection.is_some() { return close_rejection(&mut self.rejection, body, effect); }
        let (demand, work) = self.next_close_demand(body)?;
        if !effect.funds(demand, work)? { return Ok(RetainedCloneStep::Progress(Default::default())); }
        let receipt = if let Some(failure) = self.decode_failure.as_mut() {
            if failure.terminal_is_empty() {
                perform(effect, 1)?;
                self.decode_failure = None;
                progress(demand.copy_bytes)
            } else {
                RetirementPollExit::resume(failure.step(body, effect))?.progress()
            }
        } else if self.reservation.is_some() {
            perform(effect, 1)?;
            self.rejection = self.reservation.take().map(|reservation| reservation.reject("pending raster decode retired", Vec::new()));
            progress(demand.copy_bytes)
        } else if let Some(finalizer) = self.finalizer.as_mut() {
            perform(effect, 1)?;
            if finalizer.terminal_is_empty() { self.finalizer = None; progress(demand.copy_bytes) }
            else {
                let grant = effect.grant();
                finalizer.close_step(grant)?.admit(grant, finalizer.terminal_is_empty())?.progress()
            }
        } else if let Some(producer) = self.producer.as_mut() {
            perform(effect, 1)?;
            if producer.terminal_is_empty() { self.producer = None; progress(demand.copy_bytes) }
            else {
                producer.begin_close();
                let grant = effect.grant();
                producer.close_step(grant)?.admit(grant, producer.terminal_is_empty())?.progress()
            }
        } else if self.attempt.is_some() {
            perform(effect, 1)?;
            RetainedCloneProgress { released_bytes: self.attempt.take().unwrap().retire(), ..progress(demand.copy_bytes) }
        } else if let Some(receipt) = self.receipt.as_mut() {
            perform(effect, 1)?;
            let bytes = size_of::<Option<RasterUploadReceipt>>();
            let mut grant = effect.grant();
            grant.maximum_copy_bytes -= bytes;
            let Some(mut progress) = receipt.close_step(&mut effect.nested(grant))?
                else { return Ok(RetainedCloneStep::Progress(Default::default())); };
            self.receipt = None;
            progress.copied_bytes += bytes;
            progress
        } else if !self.key.terminal_is_empty() {
            RetirementPollExit::resume(self.key.step(body, effect))?.progress()
        } else {
            RetirementPollExit::resume(self.decoder.step(body, effect))?.progress()
        };
        Ok(if self.terminal_is_empty() { RetainedCloneStep::Complete(receipt) } else { RetainedCloneStep::Progress(receipt) })
    }
}

fn from_grant(grant: semio_framework_value::RetainedCloneGrant) -> RetirementDemand {
    RetirementDemand { copy_bytes: grant.maximum_copy_bytes, capacity_bytes: grant.maximum_capacity_bytes,
        release_bytes: grant.maximum_release_bytes, depth: grant.maximum_depth, ..Default::default() }
}

fn transfer(copy_bytes: usize) -> RetirementDemand { RetirementDemand { copy_bytes, depth: 1, ..Default::default() } }
fn progress(copied_bytes: usize) -> RetainedCloneProgress { RetainedCloneProgress { copied_items: 1, copied_bytes, ..Default::default() } }

fn perform(effect: &mut RetainedAllocationEffect<'_>, units: u64) -> Result<(), ValueError> {
    if effect.performed(units)? { Ok(()) }
    else { Err(ValueError::literal(ValueRefusalKind::WorkLimit, "raster decoder movement exceeded original work")) }
}
