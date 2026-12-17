//! 🧾 Keeps the exact physical receipt in its original Source until both ledgers post it.
use super::*;
use std::mem::size_of;

/// 🧾 Owns one funded receipt from a single caller and issuing Source.
pub struct OriginalRetainedReceipt {
    origin: OriginalSourceTurnIdentity,
    operation: OperationId,
    generation: Generation,
    quote: RetainedCloneGrant,
    actual: Option<RetainedCloneProgress>,
    settled: bool,
}

impl OriginalRetainedReceipt {
    /// 📥 Captures the physical receipt before returning from an original loan.
    pub fn record(&mut self, actual: RetainedCloneProgress) -> Result<(), ValueError> {
        if self.actual.is_some() {
            return Err(ValueError::invariant("original retained receipt is already recorded"));
        }
        self.actual = Some(actual);
        Ok(())
    }

    /// 📏 Returns the retained ceiling admitted for this action.
    pub fn quote(&self) -> RetainedCloneGrant { self.quote }

    /// 📋 Reports whether the physical action returned its exact receipt.
    pub fn has_actual(&self) -> bool { self.actual.is_some() }

    /// 🧾 Reports whether both retained ledgers posted this action.
    pub fn is_settled(&self) -> bool { self.settled }

    fn validate(&self, cx: &StepContext<'_>) -> Result<(), ValueError> {
        cx.original_source_parent()?.validate_borrowed_context(cx)?;
        let turn = cx.original_source_turn_identity()
            .ok_or_else(|| ValueError::invariant("original retained receipt has no Source turn"))?;
        if turn.issuer() != self.origin.issuer() || cx.operation() != self.operation
            || cx.generation() != self.generation
        {
            return Err(ValueError::invariant("original retained receipt belongs to a different Source"));
        }
        Ok(())
    }
}

impl StepContext<'_> {
    /// 📦 Funds one caller-owned action before its actual physical receipt is produced.
    pub fn reserve_original_retained_receipt(
        &mut self,
        owner: &mut Option<OriginalRetainedReceipt>,
        quote: RetainedCloneGrant,
    ) -> Result<bool, ValueError> {
        if let Some(owner) = owner {
            owner.validate(self)?;
            if owner.quote != quote {
                return Err(ValueError::invariant("original retained receipt quote changed"));
            }
            return Ok(true);
        }
        self.original_source_parent()?.validate_borrowed_context(self)?;
        let origin = self.original_source_turn_identity()
            .ok_or_else(|| ValueError::invariant("original retained receipt has no Source turn"))?;
        if !self.charge_retained_item(size_of::<Option<OriginalRetainedReceipt>>(), 0, 0)? {
            return Ok(false);
        }
        *owner = Some(OriginalRetainedReceipt {
            origin, operation: self.operation(), generation: self.generation(),
            quote, actual: None, settled: false,
        });
        Ok(true)
    }

    /// 🧮 Posts the exact receipt once, using the original Source and the current admitted turn.
    pub fn settle_original_retained_receipt(
        &mut self, owner: &mut OriginalRetainedReceipt,
    ) -> Result<bool, ValueError> {
        owner.validate(self)?;
        if owner.settled {
            return Ok(true);
        }
        let Some(actual) = owner.actual else {
            return Ok(false);
        };
        if !actual.fits(owner.quote) {
            return Err(ValueError::invariant("original retained receipt exceeds its action quote"));
        }
        if !self.retained_recipient_is_admitted() {
            return Err(ValueError::invariant("original retained receipt recipient is outside its grant"));
        }
        if !actual.fits(self.retained_grant()) {
            return Ok(false);
        }
        let next = self.retained_progress.checked_add(actual)?;
        let budget = self.return_budget.as_mut().map(|reference| reference.get_mut())
            .ok_or_else(|| ValueError::invariant("original retained receipt has no Source ledger"))?;
        budget.post_conserved_retained_receipt(actual)?;
        *self.retained_progress = next;
        owner.settled = true;
        Ok(true)
    }

    /// ♻️ Returns a funded action slot after unused admission or completed settlement.
    pub fn close_original_retained_receipt(
        &mut self, owner: &mut Option<OriginalRetainedReceipt>,
    ) -> Result<bool, ValueError> {
        let Some(receipt) = owner.as_ref() else { return Ok(true); };
        receipt.validate(self)?;
        if receipt.has_actual() && !receipt.is_settled() {
            return Ok(false);
        }
        let bytes = size_of::<Option<OriginalRetainedReceipt>>();
        if !self.charge_retirement_retained_item(bytes, 0, 0)? {
            return Ok(false);
        }
        *owner = None;
        Ok(true)
    }
}
