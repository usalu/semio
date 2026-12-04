//! 📤 Removes a verified OPC row while keeping custody reversible.

use super::{OpcContentTypeIndexEdit, OpcContentTypeMove, OpcContentTypePreflight, OpcContentTypePreflightSource, OpcContentTypes, entries, entries_mut, fixed, invalid_edit, row_identity, source_changed};
use crate::content_type_post::OpcContentTypePostCheck;
use semio_framework_value::{RetainedAllocationEffect, RetainedCloneProgress, RetainedCloneStep, RetainedWorkOutcome, RetirementDemand, ValueError, retained_clone::{RetainedCloneRef, retained_clone_grant_admits}};
use std::mem::{ManuallyDrop, size_of};

type Row = (String, String);

/// 🧺 Moves the selected row to the end of the private vector and transfers its exact allocation.
pub struct OpcContentTypeRemove {
    movement: OpcContentTypeMove,
    displaced: ManuallyDrop<Option<Row>>,
    released: bool,
}

impl OpcContentTypeRemove {
    /// 📏 Quotes custody of the fixed removal owner.
    pub fn birth_demand() -> RetirementDemand { fixed(size_of::<Option<Self>>()) }

    /// 📥 Binds removal to the exact original selection and verified candidate storage.
    pub fn begin<D: OpcContentTypePreflightSource>(
        scan: &OpcContentTypePreflight, verification: &OpcContentTypePostCheck,
        diff: RetainedCloneRef<'_, D>, before: RetainedCloneRef<'_, D::Base>,
        post: &OpcContentTypes, effect: &mut RetainedAllocationEffect<'_>,
    ) -> RetainedWorkOutcome<Option<Self>> {
        let start = effect.performed_work();
        let result = (|| {
            if !retained_clone_grant_admits(effect.grant(), Self::birth_demand())
                || effect.remaining_work_units()? < 1 || !effect.performed(1)?
            { return Ok(None); }
            let (list, edit) = verification.check_candidate(scan, diff, before, post, effect)?;
            let OpcContentTypeIndexEdit::Remove(from) = edit else { return Err(invalid_edit()); };
            let rows = entries(post, list);
            let row = rows.get(from).ok_or_else(source_changed)?;
            Ok(Some(Self {
                movement: OpcContentTypeMove {
                    list, issuer: scan.issuer, backing: rows.as_ptr() as usize, len: rows.len(),
                    row: row_identity(row), from, to: rows.len() - 1, current: from, reversing: false,
                },
                displaced: ManuallyDrop::new(None),
                released: false,
            }))
        })();
        RetainedWorkOutcome { result, work: effect.performed_work() - start }
    }

    /// 🧾 Selects the final physical effect that needs tracked Store Post custody.
    pub fn final_removal(&self) -> bool { !self.released && self.displaced.is_none() && self.movement.complete() }

    /// 📏 Quotes one adjacent swap or exact row-owner transfer.
    pub fn quote(&self, reverse: bool) -> (RetirementDemand, u64) {
        if self.released { return (RetirementDemand::default(), 0); }
        if if reverse { self.displaced.is_some() } else { self.final_removal() } {
            return (fixed(2 * size_of::<Option<Row>>() + size_of::<bool>() + size_of::<usize>()), 2);
        }
        if self.displaced.is_some() { return (RetirementDemand::default(), 0); }
        self.movement.quote(reverse)
    }

    /// 🛡 Verifies the returned row and the candidate after physical removal.
    pub fn check_removed(&self, post: &OpcContentTypes, effect: &RetainedAllocationEffect<'_>) -> Result<(), ValueError> {
        let rows = entries(post, self.movement.list);
        if effect.work_source_turn().map(|turn| turn.issuer()) != Some(self.movement.issuer)
            || rows.as_ptr() as usize != self.movement.backing || rows.len() != self.movement.len - 1
            || self.displaced.as_ref().map(row_identity) != Some(self.movement.row)
        { return Err(source_changed()); }
        Ok(())
    }

    /// ⏭ Performs one paid forward or compensating operation without reallocating candidate storage.
    pub fn advance(&mut self, post: &mut OpcContentTypes, reverse: bool, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<RetainedCloneStep> {
        let start = effect.performed_work();
        let result = (|| {
            if self.released || !reverse && self.movement.reversing { return Err(source_changed()); }
            if self.displaced.is_some() {
                self.check_removed(post, effect)?;
                if !reverse { return Ok(RetainedCloneStep::Complete(Default::default())); }
            }
            if self.displaced.is_none() && (reverse || !self.final_removal()) {
                let step = self.movement.advance(post, reverse, effect).result?;
                return Ok(if reverse { step } else { RetainedCloneStep::Progress(step.progress()) });
            }

            let (demand, work) = self.quote(reverse);
            if !retained_clone_grant_admits(effect.grant(), demand)
                || effect.remaining_work_units()? < work || !effect.performed(work)?
            { return Ok(RetainedCloneStep::Progress(Default::default())); }
            let receipt = RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() };
            if reverse {
                let rows = entries_mut(post, self.movement.list);
                let row = self.displaced.take().expect("checked displaced content-type row");
                rows.push(row);
                self.movement.reversing = true;
                return Ok(if self.movement.from == self.movement.current {
                    RetainedCloneStep::Complete(receipt)
                } else {
                    RetainedCloneStep::Progress(receipt)
                });
            }

            self.movement.check(post, effect).map_err(|error| error.with_retained_progress(receipt))?;
            *self.displaced = entries_mut(post, self.movement.list).pop();
            Ok(RetainedCloneStep::Complete(receipt))
        })();
        RetainedWorkOutcome { result, work: effect.performed_work() - start }
    }

    /// 🧾 Borrows the exact row held out of the private candidate.
    pub fn displaced(&self) -> Option<&(String, String)> { self.displaced.as_ref() }

    /// 📏 Quotes release of the original detached row after Post settlement.
    pub fn release_demand(&self) -> Result<Option<RetirementDemand>, ValueError> {
        let Some(row) = self.displaced() else { return Ok(None); };
        let release_bytes = row.0.capacity().checked_add(row.1.capacity()).ok_or_else(source_changed)?;
        Ok(Some(RetirementDemand { release_bytes, ..fixed(2 * size_of::<Option<Row>>()) }))
    }

    /// ♻ Retires the exact held row on the original Store issuer.
    pub fn release(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, ValueError> {
        let demand = self.release_demand()?.ok_or_else(source_changed)?;
        if effect.work_source_turn().map(|turn| turn.issuer()) != Some(self.movement.issuer) { return Err(source_changed()); }
        if !retained_clone_grant_admits(effect.grant(), demand)
            || effect.remaining_work_units()? < 1 || !effect.performed(1)?
        { return Ok(RetainedCloneStep::Progress(Default::default())); }
        drop(self.displaced.take());
        self.released = true;
        Ok(RetainedCloneStep::Progress(RetainedCloneProgress {
            copied_items: 1, copied_bytes: demand.copy_bytes, released_bytes: demand.release_bytes, ..Default::default()
        }))
    }
}

impl Drop for OpcContentTypeRemove {
    fn drop(&mut self) {
        assert!(std::thread::panicking() || self.displaced.is_none(), "displaced OPC content-type row requires paid release");
        if self.displaced.is_none() { unsafe { ManuallyDrop::drop(&mut self.displaced) } }
    }
}
