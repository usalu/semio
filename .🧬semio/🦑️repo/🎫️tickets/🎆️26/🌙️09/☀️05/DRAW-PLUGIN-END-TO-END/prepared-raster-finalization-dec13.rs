/// 🧺 Retains a raster reservation and its materialized buffers through paid finalization.
pub struct PreparedRasterFinalize {
    reservation: Option<PreparedRasterReservation>,
    source: Option<Vec<u8>>,
    retained_source: Option<Vec<u8>>,
    slots: Vec<PreparedRasterPage>,
    producer: Option<PreparedRasterProducer>,
    rejected: Option<PreparedRasterRejected>,
    identity: Option<PreparedRasterGeneration>,
    width: u32,
    height: u32,
    fault: Option<&'static str>,
    closing: bool,
}

/// 🚥 Reports the exact work of one finalization turn.
pub enum PreparedRasterFinalizeStep {
    Pending(RetainedCloneProgress),
    Ready(RetainedCloneProgress),
    Fault(&'static str, RetainedCloneProgress),
}

impl PreparedRasterFinalize {
    pub fn new(reservation: PreparedRasterReservation, source: Vec<u8>, retained_source: Vec<u8>, width: u32, height: u32) -> Self {
        let identity = reservation.credit.as_ref().map(|credit| PreparedRasterGeneration { slot: credit.slot, epoch: credit.epoch });
        let valid = reservation.claim.is_some_and(|claim| claim.width == width && claim.height == height && source.len() == claim.byte_len && source.capacity() <= claim.byte_len && retained_source.capacity() <= reservation.source_bytes) && identity.is_some();
        Self { reservation: Some(reservation), source: Some(source), retained_source: Some(retained_source), slots: Vec::new(), producer: None, rejected: None, identity, width, height, fault: (!valid).then_some("raster materialization did not match its exact claim"), closing: false }
    }

    pub fn identity(&self) -> Option<PreparedRasterGeneration> { self.identity }

    pub fn next_demand(&self) -> Result<semio_framework_value::RetirementDemand, ValueError> {
        if self.closing || self.fault.is_some() || self.producer.is_some() { return Ok(Default::default()) }
        let reservation = self.reservation.as_ref().ok_or_else(|| ValueError::invariant("raster reservation owner missing"))?;
        let claim = reservation.claim.ok_or_else(|| ValueError::invariant("raster claim owner missing"))?;
        if self.slots.capacity() < claim.page_capacity {
            let capacity_bytes = claim.page_capacity.checked_mul(size_of::<PreparedRasterPage>()).ok_or_else(|| ValueError::invariant("raster page capacity overflow"))?;
            return Ok(semio_framework_value::RetirementDemand { capacity_bytes, depth: 1, ..Default::default() });
        }
        Ok(semio_framework_value::RetirementDemand { copy_bytes: size_of::<PreparedRasterProducer>() + size_of::<PreparedRasterPages>(), depth: 1, ..Default::default() })
    }

    pub fn step(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> PreparedRasterFinalizeStep {
        if self.closing { return PreparedRasterFinalizeStep::Fault("raster finalizer is closing", Default::default()) }
        if let Some(fault) = self.fault { return PreparedRasterFinalizeStep::Fault(fault, Default::default()) }
        if self.producer.is_some() { return PreparedRasterFinalizeStep::Ready(Default::default()) }
        let demand = match self.next_demand() { Ok(value) => value, Err(_) => { self.fault = Some("raster finalization demand failed"); return PreparedRasterFinalizeStep::Fault("raster finalization demand failed", Default::default()) } };
        let grant = effect.grant();
        if grant.maximum_items == 0 || !semio_framework_value::retained_clone::retained_clone_grant_admits(grant, demand) || effect.remaining_work_units().unwrap_or(0) == 0 { return PreparedRasterFinalizeStep::Pending(Default::default()) }
        let Some(reservation) = self.reservation.as_ref() else { self.fault = Some("raster reservation owner missing"); return PreparedRasterFinalizeStep::Fault("raster reservation owner missing", Default::default()) };
        let Some(claim) = reservation.claim else { self.fault = Some("raster claim owner missing"); return PreparedRasterFinalizeStep::Fault("raster claim owner missing", Default::default()) };
        if self.slots.capacity() < claim.page_capacity {
            if effect.actual().is_some() { self.fault = Some("raster allocation marker occupied"); return PreparedRasterFinalizeStep::Fault("raster allocation marker occupied", Default::default()) }
            if !matches!(effect.performed(1), Ok(true)) { self.fault = Some("raster allocation work refused"); return PreparedRasterFinalizeStep::Fault("raster allocation work refused", Default::default()) }
            *effect.actual() = Some(0);
            let allocation = self.slots.try_reserve_exact(claim.page_capacity);
            let actual = self.slots.capacity().saturating_mul(size_of::<PreparedRasterPage>());
            *effect.actual() = Some(actual);
            let progress = RetainedCloneProgress { copied_items: 1, retained_capacity_bytes: actual, ..Default::default() };
            if allocation.is_err() { self.fault = Some("raster page slot allocation refused"); return PreparedRasterFinalizeStep::Fault("raster page slot allocation refused", progress) }
            if actual != demand.capacity_bytes || actual > grant.maximum_capacity_bytes { self.fault = Some("raster page allocation exceeded original grant"); return PreparedRasterFinalizeStep::Fault("raster page allocation exceeded original grant", progress) }
            return PreparedRasterFinalizeStep::Pending(progress);
        }
        let Some(identity) = self.identity else { self.fault = Some("raster credit identity missing"); return PreparedRasterFinalizeStep::Fault("raster credit identity missing", Default::default()) };
        let Some(content_identity) = RasterContentIdentity::pixels(self.width, self.height, claim.byte_len) else { self.fault = Some("raster content identity overflowed"); return PreparedRasterFinalizeStep::Fault("raster content identity overflowed", Default::default()) };
        if reservation.credit.as_ref().is_none_or(|credit| credit.slot != identity.slot || credit.epoch != identity.epoch) || self.source.is_none() || self.retained_source.is_none() { self.fault = Some("raster finalization identity changed"); return PreparedRasterFinalizeStep::Fault("raster finalization identity changed", Default::default()) }
        if !matches!(effect.performed(1), Ok(true)) { self.fault = Some("raster finalization work refused"); return PreparedRasterFinalizeStep::Fault("raster finalization work refused", Default::default()) }
        let mut reservation = self.reservation.take().expect("validated reservation");
        let credit = reservation.credit.take().expect("validated credit");
        let retained_source = self.retained_source.take().expect("validated retained source");
        let retained_source_released = retained_source.capacity() == 0;
        let pages = PreparedRasterPages { slots: std::mem::take(&mut self.slots), backing: Vec::new(), page_capacity: claim.page_capacity, rows_per_page: claim.rows_per_page as u32, width: self.width, height: self.height, byte_len: claim.byte_len, content_identity, source_generation: identity, frame_generation: 0, credit: Some(credit), backing_released: false, key_released: false, close_phase: 0 };
        self.producer = Some(PreparedRasterProducer { key: reservation.key, source: self.source.take().expect("validated source"), retained_source, pages: Some(pages), frame_generation: None, source_released: false, retained_source_released, closing: false });
        PreparedRasterFinalizeStep::Ready(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })
    }

    pub fn begin_close(&mut self) {
        self.closing = true;
        if let Some(producer) = self.producer.as_mut() { producer.begin_close(); }
    }

    pub fn terminal_is_empty(&self) -> bool {
        self.reservation.is_none() && self.source.is_none() && self.retained_source.is_none() && self.slots.capacity() == 0 && self.producer.is_none() && self.rejected.is_none()
    }

    pub fn next_close_demands(&self, copy: usize) -> Result<RetainedCloneGrant, ValueError> {
        if let Some(producer) = self.producer.as_ref() {
            if !producer.terminal_is_empty() { return producer.next_close_demands(copy) }
        }
        if let Some(rejected) = self.rejected.as_ref() {
            if !rejected.terminal_is_empty() { return rejected.next_close_demands(copy) }
        }
        if self.terminal_is_empty() { return Ok(Default::default()) }
        if self.slots.capacity() != 0 {
            let release = self.slots.capacity().checked_mul(size_of::<PreparedRasterPage>()).ok_or_else(|| ValueError::invariant("raster page release overflow"))?;
            return Ok(RetainedCloneGrant { maximum_items: 1, maximum_release_bytes: release, maximum_depth: 1, ..Default::default() });
        }
        let copy = if self.reservation.is_some() { size_of::<PreparedRasterReservation>() + size_of::<PreparedRasterRejected>() + 2 * size_of::<Option<Vec<u8>>>() } else if self.producer.is_some() { size_of::<Option<PreparedRasterProducer>>() } else { size_of::<Option<PreparedRasterRejected>>() };
        Ok(RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: copy, maximum_depth: 1, ..Default::default() })
    }

    pub fn close_step(&mut self, grant: RetainedCloneGrant) -> Result<CloseStep, ValueError> {
        self.begin_close();
        if let Some(producer) = self.producer.as_mut() {
            if !producer.terminal_is_empty() { return producer.close_step(grant) }
        }
        if let Some(rejected) = self.rejected.as_mut() {
            if !rejected.terminal_is_empty() { return rejected.close_step(grant) }
        }
        if self.terminal_is_empty() { return Ok(CloseStep::Complete { progress: Default::default() }) }
        let quote = self.next_close_demands(grant.maximum_copy_bytes)?;
        if grant.maximum_items == 0 || grant.maximum_depth < quote.maximum_depth || grant.maximum_copy_bytes < quote.maximum_copy_bytes || grant.maximum_release_bytes < quote.maximum_release_bytes { return Ok(CloseStep::Blocked) }
        if self.slots.capacity() != 0 {
            self.slots = Vec::new();
            return Ok(CloseStep::Pending { progress: RetainedCloneProgress { copied_items: 1, released_bytes: quote.maximum_release_bytes, ..Default::default() } });
        }
        if let Some(reservation) = self.reservation.take() {
            self.rejected = Some(reservation.reject_with_retained("private raster finalization cancelled", self.source.take().unwrap_or_default(), self.retained_source.take().unwrap_or_default()));
        } else if self.producer.is_some() {
            self.producer = None;
        } else if self.rejected.is_some() {
            self.rejected = None;
        }
        Ok(CloseStep::Pending { progress: RetainedCloneProgress { copied_items: 1, copied_bytes: quote.maximum_copy_bytes, ..Default::default() } })
    }

    pub fn take_result(&mut self, identity: PreparedRasterGeneration, grant: RetainedCloneGrant) -> Option<(PreparedRasterProducer, RetainedCloneProgress)> {
        let copy = size_of::<Option<PreparedRasterProducer>>();
        if self.closing || self.fault.is_some() || self.identity != Some(identity) || grant.maximum_items == 0 || grant.maximum_depth == 0 || grant.maximum_copy_bytes < copy { return None }
        let producer = self.producer.take()?;
        Some((producer, RetainedCloneProgress { copied_items: 1, copied_bytes: copy, ..Default::default() }))
    }
}
