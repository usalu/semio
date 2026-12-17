
    /// 📦 Returns whether the empty buffer still has its exact paid allocation.
    pub fn is_funded(&self) -> bool {
        self.buffer.is_empty() && self.funded_bytes==self.buffer.capacity() && self.funded_bytes>=self.request.bytes && self.funded_bytes!=0
    }

    /// 🔁 Reissues the same private source request under a later turn of its issuing Source.
    pub fn reissue_original_request(
        &mut self,
        request: BinarySourceStorageRequest,
        effect: &mut semio_framework_value::RetainedAllocationEffect<'_>,
    ) -> Result<Option<RetainedCloneProgress>,BinarySourceError> {
        if effect.work_source_turn()!=Some(request.dispatch.0) { return Ok(None); }
        let prior=self.request;
        if prior.dispatch.0.issuer()!=request.dispatch.0.issuer()
            || prior.frame_generation!=request.frame_generation || prior.source_identity!=request.source_identity
            || prior.source_length!=request.source_length || prior.bytes!=request.bytes
        { return Err(invalid("Binary source request reissued by a different owner")); }
        if prior.dispatch==request.dispatch { return Ok(Some(Default::default())); }
        let bytes=std::mem::size_of::<BinarySourceDispatchIdentity>();
        let grant=effect.grant();
        if grant.maximum_items==0 || grant.maximum_depth==0 || grant.maximum_copy_bytes<bytes
            || effect.remaining_work_units().unwrap_or(0)==0
        { return Ok(None); }
        if !matches!(effect.performed(1),Ok(true)) { return Err(invalid("Binary source reissue work refused")); }
        self.request.dispatch=request.dispatch;
        Ok(Some(RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()}))
    }
