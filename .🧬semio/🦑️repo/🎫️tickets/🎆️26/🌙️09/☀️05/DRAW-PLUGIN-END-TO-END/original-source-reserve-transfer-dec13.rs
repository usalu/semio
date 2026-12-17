impl StepContext<'_> {
    /// 📦 Moves an unentered retirement hold onto its same-Source recipient before handoff.
    pub fn transfer_original_source_retirement(
        &mut self,
        source: &mut Option<OriginalSourceRetirementReserve>,
        destination: &mut Option<OriginalSourceRetirementReserve>,
    ) -> Result<bool, OriginalTurnFailure> {
        let (source_identity, extent) = slot_identity(source);
        let (destination_identity, _) = slot_identity(destination);
        let Some(reserve) = source.as_ref() else { return Ok(false); };
        reserve.validate(self)?;
        if destination.is_some() || reserve.action.is_some() || reserve.receipt.is_some()
            || reserve.complete
        {
            return Err(ValueError::invariant("original retirement reserve cannot transfer into this destination").into());
        }
        let budget = self.return_budget_ref().ok_or_else(bad_source)?.get();
        budget.qualify_stock_destination(&reserve.claim, source_identity, extent)?;
        let (_, redeemed, released) = budget.stock_receipts(&reserve.claim)?;
        if redeemed != Amounts::default() || released != Amounts::default() {
            return Err(ValueError::invariant("retirement funding already paid a prior recipient").into());
        }
        if self.is_cancelled() || self.should_yield() {
            return Ok(false);
        }
        let copy = 2 * extent + 2 * size_of::<u64>();
        if !self.charge_retained_item(copy, 0, 0)? { return Ok(false); }
        self.return_budget_mut().ok_or_else(bad_source)?.get_mut()
            .rebind_stock_destination(&reserve.claim, source_identity, destination_identity, extent)?;
        *destination = source.take();
        Ok(true)
    }
}
