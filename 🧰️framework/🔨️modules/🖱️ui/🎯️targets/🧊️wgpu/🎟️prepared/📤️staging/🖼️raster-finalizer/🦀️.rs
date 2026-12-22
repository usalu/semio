//! 🖼️ Funded, resumable preparation of a raster producer.
use super::*;
use semio_framework_value::RetirementDemand;

#[derive(Debug)]
pub struct PreparedRasterFinalizer {
    reservation: Option<PreparedRasterReservation>,
    rejected: Option<PreparedRasterRejected>,
    source: Vec<u8>,
    retained_source: Vec<u8>,
    slots: Vec<PreparedRasterPage>,
    published_key: String,
    phase: u8,
}

impl PreparedRasterReservation {
    /// 🎬️ Retains the exact claim and source while each finalization stage is funded.
    #[cfg_attr(target_pointer_width = "64", expect(clippy::result_large_err, reason = "Refusal retains the original source and reservation."))]
    pub fn begin_finalization(self, source: Vec<u8>, retained_source: Vec<u8>, width: u32, height: u32) -> Result<PreparedRasterFinalizer, PreparedRasterRejected> {
        let Some(claim) = self.claim else { return Err(self.reject_with_retained("raster producer was not claimed before materialization", source, retained_source)); };
        if claim.width != width || claim.height != height || source.len() != claim.byte_len || source.capacity() > claim.byte_len || retained_source.capacity() > self.source_bytes {
            return Err(self.reject_with_retained("raster materialization did not match its exact claim", source, retained_source));
        }
        if RasterContentIdentity::pixels(width, height, claim.byte_len).is_none() {
            return Err(self.reject_with_retained("raster content identity byte credits overflowed", source, retained_source));
        }
        if self.credit.is_none() { return Err(self.reject_with_retained("raster reservation lost its exact credit", source, retained_source)); }
        Ok(PreparedRasterFinalizer { reservation: Some(self), rejected: None, source, retained_source, slots: Vec::new(), published_key: String::new(), phase: 0 })
    }
}

impl PreparedRasterFinalizer {
    /// 🔑️ Borrows the reservation’s stable key until the upload producer takes it.
    pub fn key(&self) -> Option<&str> { self.reservation.as_ref().map(PreparedRasterReservation::key) }

    /// ✅️ Whether the original producer and its publication key can be transferred.
    pub fn is_ready(&self) -> bool { self.phase == 3 && self.reservation.is_some() }

    /// 📏️ Quotes the next allocation or key-scalar copy before its caller opens the original effect.
    pub fn next_advance_demand(&self) -> Result<RetirementDemand, ValueError> {
        let Some(reservation) = self.reservation.as_ref() else { return Err(ValueError::invariant("raster finalizer has no reservation")); };
        let claim = reservation.claim.ok_or_else(|| ValueError::invariant("raster finalizer lost its claim"))?;
        let (copy, capacity) = match self.phase {
            0 => (0, claim.page_capacity.checked_mul(size_of::<PreparedRasterPage>()).ok_or_else(|| ValueError::invariant("raster page slots overflowed"))?),
            1 => (0, reservation.key.len()),
            2 => match reservation.key[self.published_key.len()..].chars().next() { Some(ch) => (ch.len_utf8(), 0), None => return Err(ValueError::invariant("raster key cursor exceeded its source")) },
            _ => return Ok(RetirementDemand::default()),
        };
        Ok(RetirementDemand { copy_bytes: copy, capacity_bytes: capacity, depth: 1, ..Default::default() })
    }

    /// ⏭️ Performs at most one funded allocation or one Unicode scalar copy.
    pub fn advance(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneProgress, ValueError> {
        let demand = self.next_advance_demand()?;
        if self.phase >= 3 { return Ok(Default::default()); }
        let copy = demand.copy_bytes;
        let capacity = demand.capacity_bytes;
        let reservation = self.reservation.as_ref().unwrap();
        let claim = reservation.claim.unwrap();
        if !effect.funds(demand, 1)? || !effect.performed(1)? { return Ok(Default::default()); }
        match self.phase {
            0 => { self.slots = Vec::with_capacity(claim.page_capacity); self.phase = 1; }
            1 => { self.published_key = String::with_capacity(reservation.key.len()); self.phase = if reservation.key.is_empty() { 3 } else { 2 }; }
            2 => { let ch = reservation.key[self.published_key.len()..].chars().next().ok_or_else(|| ValueError::invariant("raster key cursor lost its source"))?; self.published_key.push(ch); if self.published_key.len() == reservation.key.len() { self.phase = 3; } }
            _ => unreachable!(),
        }
        Ok(RetainedCloneProgress { copied_items: 1, copied_bytes: copy, retained_capacity_bytes: capacity, ..Default::default() })
    }

    /// 📦️ Transfers the complete original owners only after the handoff is funded.
    pub fn take(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<(PreparedRasterProducer, String, RetainedCloneProgress)>, ValueError> {
        if !self.is_ready() { return Ok(None); }
        let copy = size_of::<PreparedRasterProducer>() + size_of::<String>();
        let demand = RetirementDemand { copy_bytes: copy, depth: 1, ..Default::default() };
        if !effect.funds(demand, 1)? || !effect.performed(1)? { return Ok(None); }
        let mut reservation = self.reservation.take().ok_or_else(|| ValueError::invariant("raster finalizer lost reservation"))?;
        let claim = reservation.claim.ok_or_else(|| ValueError::invariant("raster finalizer lost claim"))?;
        let credit = reservation.credit.take().ok_or_else(|| ValueError::invariant("raster finalizer lost credit"))?;
        let content_identity = RasterContentIdentity::pixels(claim.width, claim.height, claim.byte_len).ok_or_else(|| ValueError::invariant("raster identity overflowed"))?;
        let source_generation = PreparedRasterGeneration { slot: credit.slot, epoch: credit.epoch };
        let pages = PreparedRasterPages { slots: std::mem::take(&mut self.slots), backing: Vec::new(), page_capacity: claim.page_capacity, rows_per_page: claim.rows_per_page as u32, width: claim.width, height: claim.height, byte_len: claim.byte_len, content_identity, source_generation, frame_generation: 0, credit: Some(credit), upload_attempt: None, backing_released: false, key_released: false, close_phase: 0 };
        let retained_source = std::mem::take(&mut self.retained_source);
        let retained_source_released = retained_source.capacity() == 0;
        let producer = PreparedRasterProducer { key: std::mem::take(&mut reservation.key), source: std::mem::take(&mut self.source), retained_source, pages: Some(pages), frame_generation: None, source_released: false, retained_source_released, closing: false };
        let key = std::mem::take(&mut self.published_key);
        self.phase = 4;
        Ok(Some((producer, key, RetainedCloneProgress { copied_items: 1, copied_bytes: copy, ..Default::default() })))
    }

    /// 📏️ Quotes the next bounded retirement step.
    pub fn next_close_demands(&self, copy: usize) -> Result<RetainedCloneGrant, ValueError> {
        if let Some(rejected) = self.rejected.as_ref() { return rejected.next_close_demands(copy); }
        let release = if !self.published_key.is_empty() { 0 } else if self.published_key.capacity() != 0 { self.published_key.capacity() } else { prepared_vec_bytes(&self.slots)? };
        prepared_owner_demands(self.terminal_is_empty(), Ok(release))
    }

    /// ♻️ Retires each partial owner before releasing its reservation credit.
    pub fn close_step(&mut self, grant: RetainedCloneGrant) -> Result<CloseStep, ValueError> {
        if let Some(rejected) = self.rejected.as_mut() { return rejected.close_step(grant); }
        let demand = self.next_close_demands(grant.maximum_copy_bytes)?;
        if let Some(step) = prepared_close_gate(grant, self.terminal_is_empty(), Ok(demand.maximum_release_bytes)) { return step; }
        if !self.published_key.is_empty() { self.published_key.pop(); }
        else if self.published_key.capacity() != 0 { self.published_key = String::new(); }
        else if self.slots.capacity() != 0 { self.slots = Vec::new(); }
        else if let Some(reservation) = self.reservation.take() {
            self.rejected = Some(reservation.reject_with_retained("raster finalization cancelled", std::mem::take(&mut self.source), std::mem::take(&mut self.retained_source)));
        }
        prepared_close_progress(demand.maximum_release_bytes)
    }

    /// 🏁️ Witnesses that no original allocation or credit remains here.
    pub fn terminal_is_empty(&self) -> bool {
        self.reservation.is_none() && self.rejected.as_ref().map_or(true, PreparedRasterRejected::terminal_is_empty) && self.source.capacity() == 0 && self.retained_source.capacity() == 0 && self.slots.capacity() == 0 && self.published_key.capacity() == 0
    }
}
