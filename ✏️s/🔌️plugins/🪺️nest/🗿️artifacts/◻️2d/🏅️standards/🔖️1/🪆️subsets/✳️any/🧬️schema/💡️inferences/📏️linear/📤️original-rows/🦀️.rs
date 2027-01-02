//! 📤️ Paid admission of completed Curve result rows into original vector cursors.
use crate::schema::snapshot::{Nest2dInstanceKey, Nest2dLinearPlacement, Nest2dLinearResult};
use semio_framework_value::{RetainedAllocationEffect, RetainedCloneProgress, RetirementDemand, ValueError, ValueRefusalKind};
use semio_framework_value::original_vector_concat::{OriginalEffectReply, OriginalSourceTurnIssuerIdentity, OriginalVectorCursor};
use std::mem::{ManuallyDrop, size_of};

/// 🧳️ Holds both original result vectors while each cursor is separately admitted or returned.
pub struct LinearOriginalRows {
    placed: ManuallyDrop<Option<Vec<Nest2dLinearPlacement>>>,
    missing: ManuallyDrop<Option<Vec<Nest2dInstanceKey>>>,
    placed_cursor: ManuallyDrop<Option<OriginalVectorCursor<Nest2dLinearPlacement>>>,
    missing_cursor: ManuallyDrop<Option<OriginalVectorCursor<Nest2dInstanceKey>>>,
    source: OriginalSourceTurnIssuerIdentity,
    returning: bool,
}

impl LinearOriginalRows {
    fn invalid() -> ValueError { ValueError::invariant("Curve result original row custody changed") }
    fn source(effect: &RetainedAllocationEffect<'_>) -> Result<OriginalSourceTurnIssuerIdentity, ValueError> {
        effect.work_source_turn().map(|turn| turn.issuer()).ok_or_else(Self::invalid)
    }
    fn check(&self, effect: &RetainedAllocationEffect<'_>) -> Result<(), ValueError> {
        if Self::source(effect)? != self.source { return Err(Self::invalid()) }
        Ok(())
    }
    fn pay(effect: &mut RetainedAllocationEffect<'_>, demand: RetirementDemand) -> Result<bool, ValueError> {
        if !effect.funds(demand, 1)? { return Ok(false) }
        if !effect.performed(1)? { return Err(ValueError::literal(ValueRefusalKind::WorkLimit, "Curve original row admission exceeded its Work")) }
        Ok(true)
    }
    fn progress(demand: RetirementDemand) -> RetainedCloneProgress {
        RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }
    }
    /// 📏️ Quotes the result slot, split vector headers and retained owner slot.
    pub fn birth_demand() -> RetirementDemand {
        RetirementDemand { copy_bytes: size_of::<Option<Self>>() + size_of::<Option<Nest2dLinearResult>>() + size_of::<Nest2dLinearResult>() + size_of::<Option<Vec<Nest2dLinearPlacement>>>() + size_of::<Option<Vec<Nest2dInstanceKey>>>(), depth: 1, ..Default::default() }
    }
    /// 🌱️ Moves both original vectors together only after the Source and full fixed quote are admitted.
    pub fn birth(original: &mut Option<Nest2dLinearResult>, output: &mut Option<Self>, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<RetainedCloneProgress>, ValueError> {
        let source = Self::source(effect)?;
        if original.is_none() || output.is_some() { return Err(Self::invalid()) }
        let demand = Self::birth_demand();
        if !Self::pay(effect, demand)? { return Ok(None) }
        let Nest2dLinearResult { placements, unplaced } = original.take().expect("funded original Curve result");
        *output = Some(Self { placed: ManuallyDrop::new(Some(placements)), missing: ManuallyDrop::new(Some(unplaced)), placed_cursor: ManuallyDrop::new(None), missing_cursor: ManuallyDrop::new(None), source, returning: false });
        Ok(Some(Self::progress(demand)))
    }
    /// 📐️ Quotes only the next original vector cursor admission.
    pub fn next_demand(&self) -> Result<Option<RetirementDemand>, ValueError> {
        if self.returning { return Err(Self::invalid()) }
        if self.placed.is_some() { return Ok(Some(OriginalVectorCursor::<Nest2dLinearPlacement>::constructor_demand())) }
        if self.missing.is_some() { return Ok(Some(OriginalVectorCursor::<Nest2dInstanceKey>::constructor_demand())) }
        Ok(None)
    }
    /// ⏭️ Admits one original vector without copying its rows or allocating a new backing.
    pub fn advance(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneProgress, ValueError> {
        self.check(effect)?;
        let Some(demand) = self.next_demand()? else { return Ok(Default::default()) };
        if !effect.funds(demand, 1)? { return Ok(Default::default()) }
        let mut reply = None;
        if self.placed.is_some() {
            OriginalVectorCursor::admit_into(&mut self.placed, &mut self.placed_cursor, effect, OriginalEffectReply::borrow(&mut reply)?)?;
        } else {
            OriginalVectorCursor::admit_into(&mut self.missing, &mut self.missing_cursor, effect, OriginalEffectReply::borrow(&mut reply)?)?;
        }
        reply.ok_or_else(Self::invalid)?.map(|step| step.progress())
    }
    /// ✅️ Reports that both original cursor admissions completed.
    pub fn ready(&self) -> bool { !self.returning && self.placed.is_none() && self.missing.is_none() && self.placed_cursor.is_some() && self.missing_cursor.is_some() }
    /// 🛑️ Elects paid handback of whichever original vectors or cursors remain.
    pub fn begin_return(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<RetainedCloneProgress>, ValueError> {
        self.check(effect)?; if self.returning { return Ok(Some(Default::default())) }
        let demand = RetirementDemand { copy_bytes: size_of::<bool>(), depth: 1, ..Default::default() };
        if !Self::pay(effect, demand)? { return Ok(None) }
        self.returning = true; Ok(Some(Self::progress(demand)))
    }
    fn handback<T>(slot: &mut Option<T>, output: &mut Option<T>, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<RetainedCloneProgress>, ValueError> {
        if output.is_some() { return Err(Self::invalid()) }
        if slot.is_none() { return Ok(Some(Default::default())) }
        let demand = RetirementDemand { copy_bytes: 2 * size_of::<Option<T>>(), depth: 1, ..Default::default() };
        if !Self::pay(effect, demand)? { return Ok(None) }
        *output = slot.take(); Ok(Some(Self::progress(demand)))
    }
    /// 🫴️ Returns the untouched original placement vector after cancellation.
    pub fn return_placed_vector(&mut self, output: &mut Option<Vec<Nest2dLinearPlacement>>, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<RetainedCloneProgress>, ValueError> { self.check(effect)?; if !self.returning { return Err(Self::invalid()) } Self::handback(&mut self.placed, output, effect) }
    /// 🫴️ Returns the untouched original missing-key vector after cancellation.
    pub fn return_missing_vector(&mut self, output: &mut Option<Vec<Nest2dInstanceKey>>, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<RetainedCloneProgress>, ValueError> { self.check(effect)?; if !self.returning { return Err(Self::invalid()) } Self::handback(&mut self.missing, output, effect) }
    /// 🫴️ Returns the admitted original placement cursor with its original backing.
    pub fn return_placed_cursor(&mut self, output: &mut Option<OriginalVectorCursor<Nest2dLinearPlacement>>, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<RetainedCloneProgress>, ValueError> { self.check(effect)?; if !self.returning { return Err(Self::invalid()) } Self::handback(&mut self.placed_cursor, output, effect) }
    /// 🫴️ Returns the admitted original missing-key cursor with its original backing.
    pub fn return_missing_cursor(&mut self, output: &mut Option<OriginalVectorCursor<Nest2dInstanceKey>>, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<RetainedCloneProgress>, ValueError> { self.check(effect)?; if !self.returning { return Err(Self::invalid()) } Self::handback(&mut self.missing_cursor, output, effect) }
    /// 🏁️ Confirms that all original vector and cursor slots were returned.
    pub fn terminal_is_empty(&self) -> bool { self.returning && self.placed.is_none() && self.missing.is_none() && self.placed_cursor.is_none() && self.missing_cursor.is_none() }
}

impl Drop for LinearOriginalRows {
    fn drop(&mut self) { assert!(std::thread::panicking() || self.terminal_is_empty(), "Curve original row admission dropped before paid handback") }
}
