//! 🛟 Protects Source lifetime stock until its genuine cancelled Source enters retirement.
use super::*;
use original_return_source::OriginalReturnSourceInput as Origin;
use semio_framework_job_return_budget::{
    OriginalReturnEscrowAmounts as Amounts, OriginalReturnStockClaim, OriginalReturnStockWitness,
    original_return_stock_claim_copy_bytes, original_return_stock_settlement_copy_bytes,
};
use std::mem::size_of;

type Claim = OriginalReturnStockClaim<Origin>;
type Witness = OriginalReturnStockWitness<Origin>;

/// 🛟 Owns a prepaid hold in the same fixed slot until cancelled Source retirement.
pub struct OriginalCancelledSourceReserve {
    claim: Claim,
    original: OriginalSourceTurnIdentity,
    operation: OperationId,
    generation: Generation,
    floor: RetainedCloneGrant,
    floor_work: u64,
    control: RetainedCloneProgress,
    receipt: Option<Witness>,
    observed: bool,
}

impl OriginalCancelledSourceReserve {
    fn validate(&self, cx: &StepContext<'_>) -> Result<(), ValueError> {
        cx.original_source_parent()?.validate_borrowed_context(cx)?;
        let turn = cx.original_source_turn_identity().ok_or_else(bad_source)?;
        if turn.issuer() != self.original.issuer() || cx.operation() != self.operation
            || cx.generation() != self.generation
        {
            return Err(bad_source());
        }
        Ok(())
    }
}

fn bad_source() -> ValueError {
    ValueError::invariant("cancelled Source retirement reserve changed issuer or slot")
}

fn amounts(physical: RetainedCloneProgress, work: u64) -> Result<Amounts, ValueError> {
    let count = |n: usize| u64::try_from(n).map_err(|_| bad_source());
    Ok(Amounts {
        items: count(physical.copied_items)?,
        copy_bytes: count(physical.copied_bytes)?,
        capacity_bytes: count(physical.retained_capacity_bytes)?,
        release_bytes: count(physical.released_bytes)?,
        work,
    })
}

fn floor_progress(floor: RetainedCloneGrant) -> RetainedCloneProgress {
    RetainedCloneProgress {
        copied_items: floor.maximum_items,
        copied_bytes: floor.maximum_copy_bytes,
        retained_capacity_bytes: floor.maximum_capacity_bytes,
        released_bytes: floor.maximum_release_bytes,
    }
}

fn slot_identity(slot: &Option<OriginalCancelledSourceReserve>) -> (usize, usize) {
    (std::ptr::from_ref(slot) as usize, size_of::<Option<OriginalCancelledSourceReserve>>())
}

impl StepContext<'_> {
    /// 🔒 Reserves Source-wide physical and work stock, including its own settlement.
    pub fn reserve_cancelled_source_retirement(
        &mut self,
        slot: &mut Option<OriginalCancelledSourceReserve>,
        floor: RetainedCloneGrant,
        floor_work: u64,
    ) -> Result<bool, OriginalTurnFailure> {
        self.original_source_parent()?.validate_borrowed_context(self)?;
        let original = self.original_source_turn_identity().ok_or_else(bad_source)?;
        let (destination, extent) = slot_identity(slot);
        if let Some(reserve) = slot.as_ref() {
            reserve.validate(self)?;
            self.return_budget_ref().ok_or_else(bad_source)?.get()
                .qualify_stock_destination(&reserve.claim, destination, extent)?;
            if reserve.floor != floor || reserve.floor_work != floor_work {
                return Err(ValueError::invariant("cancelled Source retirement reserve quote changed").into());
            }
            return Ok(true);
        }
        let requested = floor_progress(floor);
        if requested == RetainedCloneProgress::default() && floor_work == 0 {
            return Err(ValueError::invariant("cancelled Source retirement reserve has no stock").into());
        }
        if self.is_cancelled() || self.should_yield() || !self.retained_recipient_is_admitted() {
            return Ok(false);
        }
        if self.return_budget_ref().is_none_or(|reference| reference.get().table().is_none()) {
            self.admit_original_return_origin()?;
            return Ok(false);
        }
        let budget = self.return_budget_ref().ok_or_else(bad_source)?.get();
        let birth = RetainedCloneProgress {
            copied_items: 1,
            copied_bytes: original_return_stock_claim_copy_bytes::<Origin>() + extent,
            ..Default::default()
        };
        let control = RetainedCloneProgress {
            copied_items: 1,
            copied_bytes: original_return_stock_settlement_copy_bytes::<Origin>(true, true) + extent,
            ..Default::default()
        };
        let held = requested.checked_add(control)?;
        let needed = held.checked_add(birth)?;
        let held_work = floor_work.checked_add(1).ok_or_else(bad_source)?;
        let needed_work = held_work.checked_add(1).ok_or_else(bad_source)?;
        let (raw, raw_work) = budget.raw_remaining()?;
        if !needed.fits(raw) || floor.maximum_depth.max(1) > raw.maximum_depth || needed_work > raw_work {
            return Err(ValueError::literal(ValueRefusalKind::OwnershipLimit, "Source cannot fund its cancellation reserve").into());
        }
        let (fresh, fresh_work) = budget.remaining()?;
        if !birth.fits(self.retained_grant()) || self.retained_grant().maximum_depth == 0
            || self.fuel_remaining() == 0 || !needed.fits(fresh) || needed_work > fresh_work
        {
            return Ok(false);
        }
        self.retained_progress().checked_add(birth)?;
        if !original_return_source::reserve_original_return_rows(self, 1)? {
            return Ok(false);
        }
        let budget = self.return_budget_ref().ok_or_else(bad_source)?.get();
        let (fresh, fresh_work) = budget.remaining()?;
        if !birth.fits(self.retained_grant()) || self.fuel_remaining() == 0
            || !needed.fits(fresh) || needed_work > fresh_work
        {
            return Ok(false);
        }
        let epoch = self.original_source_epoch().unwrap_or(0);
        let budget = self.return_budget_mut().ok_or_else(bad_source)?.get_mut();
        let Some(claim) = budget.claim_stock(destination, extent, epoch, amounts(held, held_work)?)? else {
            return Ok(false);
        };
        *slot = Some(OriginalCancelledSourceReserve {
            claim, original, operation: self.operation(), generation: self.generation(),
            floor, floor_work, control, receipt: None, observed: false,
        });
        let paid = self.consume_retained(birth);
        self.consume_fuel(1);
        paid?;
        Ok(true)
    }

    /// ♻️ Returns the hold to a terminal cancelled Source after paying its own settlement.
    pub fn release_cancelled_source_retirement(
        &mut self, slot: &mut Option<OriginalCancelledSourceReserve>,
    ) -> Result<bool, OriginalTurnFailure> {
        let (destination, extent) = slot_identity(slot);
        let Some(reserve) = slot.as_mut() else { return Ok(true); };
        reserve.validate(self)?;
        if !self.original_retirement_active()
            || !self.original_source_parent()?.cancellation()?.is_cancelled_now()
        {
            return Ok(false);
        }
        self.return_budget_ref().ok_or_else(bad_source)?.get()
            .qualify_stock_destination(&reserve.claim, destination, extent)?;
        if !reserve.observed {
            self.preflight_original_reserved_return(reserve.control, 1)?;
            if reserve.receipt.is_none() {
                let actual = amounts(reserve.control, 1)?;
                let unused = amounts(floor_progress(reserve.floor), reserve.floor_work)?;
                reserve.receipt = self.return_budget_mut().ok_or_else(bad_source)?.get_mut()
                    .settle_stock(&mut reserve.claim, actual, unused)?;
            }
            let receipt = reserve.receipt.as_ref().ok_or_else(bad_source)?;
            self.receive_original_reserved_return(receipt.progress(), receipt.work())?;
            reserve.observed = true;
        }
        let receipt = reserve.receipt.as_mut().ok_or_else(bad_source)?;
        self.return_budget_mut().ok_or_else(bad_source)?.get_mut()
            .acknowledge_stock(&mut reserve.claim, receipt)?;
        *slot = None;
        Ok(true)
    }
}
