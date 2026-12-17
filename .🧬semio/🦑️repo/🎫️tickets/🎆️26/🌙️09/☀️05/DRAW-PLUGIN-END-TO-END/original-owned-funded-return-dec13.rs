    /// 📏 Quotes the typed source and destination representations of one original return.
    pub fn funded_original_demand() -> Result<semio_framework_job_context::RetirementDemand, ValueError> {
        let copy_bytes = std::mem::size_of::<Option<Result<R, OriginalTurnFailure>>>()
            .checked_add(std::mem::size_of::<Option<ValueError>>())
            .and_then(|bytes| bytes.checked_add(std::mem::size_of::<OriginalOwnedCallerOutcome<R>>()))
            .ok_or_else(|| ValueError::invariant("owned async typed return layout overflow"))?;
        Ok(semio_framework_job_context::RetirementDemand {
            copy_bytes,
            depth: 1,
            ..Default::default()
        })
    }

    /// 📤 Transfers the genuine return only after its full typed move is funded.
    pub fn take_original_funded_on_caller(&mut self, cx: &mut StepContext<'_>) -> Result<Option<OriginalOwnedCallerOutcome<R>>, OriginalTurnFailure> {
        if self.original.is_none() { return Err(ValueError::invariant("owned async reply was already transferred").into()) }
        self.turn.validate_polling_context(cx)?;
        let demand = Self::funded_original_demand()?;
        let grant = cx.retained_grant();
        if cx.should_yield() || cx.fuel_remaining() == 0 || grant.maximum_items == 0 || grant.maximum_depth < demand.depth || grant.maximum_copy_bytes < demand.copy_bytes { return Ok(None) }
        cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })?;
        cx.consume_fuel(1);
        let now = cx.latest_us();
        let clock = self.turn.wallet.as_ref().map(|wallet| wallet.state.clock()).filter(|clock| now.is_none_or(|now| clock.latest_us().is_some_and(|returned| returned > now)));
        cx.park_return(self.turn.sequence, clock);
        Ok(Some(OriginalOwnedCallerOutcome { original: self.original.take().unwrap(), receiving_refusal: self.receiving_refusal.take() }))
    }

