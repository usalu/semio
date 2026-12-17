/// 🧾 Keeps actual child retirement progress until both Source ledgers have observed it.
struct ReservedRetirementAction {
    result: Result<RetainedCloneStep, ValueError>,
    progress: RetainedCloneProgress,
    work: u64,
    authorized: bool,
    witness: Option<Witness>,
    observed: bool,
}

fn plus(a: Amounts, b: Amounts) -> Result<Amounts, ValueError> {
    Ok(Amounts {
        items: a.items.checked_add(b.items).ok_or_else(bad_source)?,
        copy_bytes: a.copy_bytes.checked_add(b.copy_bytes).ok_or_else(bad_source)?,
        capacity_bytes: a.capacity_bytes.checked_add(b.capacity_bytes).ok_or_else(bad_source)?,
        release_bytes: a.release_bytes.checked_add(b.release_bytes).ok_or_else(bad_source)?,
        work: a.work.checked_add(b.work).ok_or_else(bad_source)?,
    })
}

fn minus(a: Amounts, b: Amounts) -> Result<Amounts, ValueError> {
    Ok(Amounts {
        items: a.items.checked_sub(b.items).ok_or_else(bad_source)?,
        copy_bytes: a.copy_bytes.checked_sub(b.copy_bytes).ok_or_else(bad_source)?,
        capacity_bytes: a.capacity_bytes.checked_sub(b.capacity_bytes).ok_or_else(bad_source)?,
        release_bytes: a.release_bytes.checked_sub(b.release_bytes).ok_or_else(bad_source)?,
        work: a.work.checked_sub(b.work).ok_or_else(bad_source)?,
    })
}

fn strictly_within(amount: Amounts, available: Amounts) -> bool {
    amount.items <= available.items && amount.copy_bytes <= available.copy_bytes
        && amount.capacity_bytes <= available.capacity_bytes && amount.release_bytes <= available.release_bytes
        && amount.work <= available.work
}

impl StepContext<'_> {
    /// ♻️ Pays one bounded child retirement effect from its withheld Source stock.
    pub fn retire_from_original_source_reserve(
        &mut self,
        slot: &mut Option<OriginalSourceRetirementReserve>,
        quote: RetainedCloneGrant,
        work: u64,
        close: impl FnOnce(
            &mut semio_framework_value_control_contract::RetainedAllocationEffect<'_>,
        ) -> Result<RetainedCloneStep, ValueError>,
    ) -> Result<InteractiveJobCloseStep, OriginalTurnFailure> {
        let pending = InteractiveJobCloseStep::Pending { progress: Default::default() };
        let (destination, extent) = slot_identity(slot);
        let reserve = slot.as_mut().ok_or_else(bad_source)?;
        reserve.validate(self)?;
        if !self.original_retirement_active() { return Ok(pending); }
        self.return_budget_ref().ok_or_else(bad_source)?.get()
            .qualify_stock_destination(&reserve.claim, destination, extent)?;
        if reserve.complete {
            self.return_retirement_reserve(slot)?;
            return Ok(InteractiveJobCloseStep::Complete { progress: Default::default() });
        }
        if reserve.receipt.is_some() {
            return Err(ValueError::invariant("original retirement reserve is already closing").into());
        }
        if reserve.action.is_none() {
            let header = RetainedCloneProgress {
                copied_items: 1,
                copied_bytes: 2 * size_of::<Option<ReservedRetirementAction>>()
                    + original_return_stock_settlement_copy_bytes::<Origin>(false, false),
                ..Default::default()
            };
            let total_quote = floor_progress(quote).checked_add(header)?;
            let total_work = work.checked_add(1).ok_or_else(bad_source)?;
            let body = amounts(total_quote, total_work)?;
            let settlement = amounts(reserve.control, 1)?;
            let available = self.return_budget_ref().ok_or_else(bad_source)?.get()
                .stock_remaining(&reserve.claim)?;
            if !strictly_within(plus(body, settlement)?, available) || quote.maximum_depth > reserve.floor.maximum_depth {
                return Err(ValueError::literal(ValueRefusalKind::OwnershipLimit, "Source reserve cannot fund its next retirement action").into());
            }
            let fresh = retained_delta(self.retained_progress(), self.reserved_return_progress);
            let fresh = retained_delta(fresh, self.issued_start);
            let issued_spend = fresh.checked_add(self.reserved_return_progress)?;
            let ceiling = retained_remaining(self.issued_ceiling.0, issued_spend);
            let remaining_work = self.fuel_remaining.saturating_sub(self.reserved_return_work);
            if !total_quote.fits(ceiling) || ceiling.maximum_depth < quote.maximum_depth
                || remaining_work < total_work
            {
                return Ok(pending);
            }
            let performed = self.with_original_source_effect(quote, |_, effect| -> Result<(), ValueError> {
                if !effect.performed(1)? { return Ok(()); }
                let result = close(&mut effect.reborrow(quote, work)?);
                let actual = result.as_ref().map_or_else(ValueError::retained_progress, |step| step.progress());
                let progress = actual.saturating_add(header);
                let work = u64::try_from(effect.performed_work()).map_err(|_| bad_source())?;
                let authorized = actual.fits(quote) && work <= total_work;
                reserve.action = Some(ReservedRetirementAction {
                    result, progress, work, authorized, witness: None, observed: false,
                });
                if !authorized {
                    return Err(ValueError::invariant("original retirement exceeded its reserved action quote").with_retained_progress(progress));
                }
                Ok(())
            })?;
            let Some((result, recorded_work)) = performed else { return Ok(pending); };
            result?;
            if let Some(action) = reserve.action.as_mut() {
                if u128::from(action.work) != recorded_work {
                    action.authorized = false;
                    return Err(ValueError::invariant("retirement Work receipt changed after its effect").into());
                }
            }
        }
        let Some(action) = reserve.action.as_mut() else { return Ok(pending); };
        self.settle_reserved_retirement_action(&mut reserve.claim, action)?;
        let action = reserve.action.take().ok_or_else(bad_source)?;
        match action.result {
            Ok(step) => {
                reserve.complete = matches!(step, RetainedCloneStep::Complete(_));
                Ok(InteractiveJobCloseStep::Pending { progress: action.progress })
            }
            Err(error) => Err(error.with_retained_progress(action.progress).into()),
        }
    }

    fn settle_reserved_retirement_action(
        &mut self, claim: &mut Claim, action: &mut ReservedRetirementAction,
    ) -> Result<(), OriginalTurnFailure> {
        if !action.authorized {
            return Err(ValueError::invariant("original retirement action remains outside its reserved quote").into());
        }
        if !action.observed {
            self.preflight_original_reserved_return(action.progress, action.work)?;
            if action.witness.is_none() {
                let budget = self.return_budget_mut().ok_or_else(bad_source)?.get_mut();
                let (_, redeemed, unused) = budget.stock_receipts(claim)?;
                let actual = plus(redeemed, amounts(action.progress, action.work)?)?;
                action.witness = budget.settle_stock(claim, actual, unused)?;
            }
            let witness = action.witness.as_ref().ok_or_else(bad_source)?;
            self.receive_original_reserved_return(witness.progress(), witness.work())?;
            action.observed = true;
        }
        let witness = action.witness.as_mut().ok_or_else(bad_source)?;
        self.return_budget_mut().ok_or_else(bad_source)?.get_mut().acknowledge_stock(claim, witness)?;
        Ok(())
    }
}
