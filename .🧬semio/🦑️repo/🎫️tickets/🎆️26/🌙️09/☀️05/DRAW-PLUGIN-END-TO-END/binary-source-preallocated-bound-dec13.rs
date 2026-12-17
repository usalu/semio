    pub fn needs_preallocated_source(&self) -> bool {
        self.check().is_ok() && self.phase == "validate" && self.at == self.source_length && self.quad_at == 0 && self.total_bytes != 0 && self.binary.capacity() == 0
    }

    /// 🧺 Quotes a move of the original empty binary backing without allocating.
    pub fn preallocated_source_demand(&self, frame_generation: u64, effect: &semio_framework_value::RetainedAllocationEffect<'_>) -> Option<(BinarySourceStorageRequest, semio_framework_value::RetirementDemand)> {
        if frame_generation == 0 || self.check().is_err() || self.phase != "validate" || self.at != self.source_length || self.quad_at != 0 || self.total_bytes == 0 || self.binary.capacity() != 0 { return None }
        let dispatch = BinarySourceDispatchIdentity(effect.work_source_turn()?);
        Some((BinarySourceStorageRequest { dispatch, frame_generation, source_identity: self.source_identity, source_length: self.source_length, bytes: self.total_bytes }, semio_framework_value::RetirementDemand { copy_bytes: std::mem::size_of::<BinarySourceStorage>(), depth: 1, ..Default::default() }))
    }

    /// 📥 Moves an already paid, empty allocation only when the exact decoder source accepts it.
    pub fn install_preallocated_source(&mut self, frame_generation: u64, buffer: &mut Option<BinarySourceStorage>, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> Result<Option<RetainedCloneProgress>, BinarySourceError> {
        let Some((request, demand)) = self.preallocated_source_demand(frame_generation, effect) else { return Ok(None) };
        let Some(original) = buffer.as_ref() else { return Ok(None) };
        if !original.buffer.is_empty() || original.funded_bytes != original.buffer.capacity() || original.funded_bytes < request.bytes || original.request != request { return Ok(None) }
        if effect.grant().maximum_items == 0 || !semio_framework_value::retained_clone::retained_clone_grant_admits(effect.grant(), demand) || effect.remaining_work_units().unwrap_or(0) == 0 { return Ok(None) }
        if !matches!(effect.performed(1), Ok(true)) { return Err(invalid("Binary source handoff work refused")) }
        self.binary = buffer.take().expect("funded original binary backing").buffer;
        Ok(Some(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }))
    }
