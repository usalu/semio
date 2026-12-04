//! ♻️ Paid handback for the staged inverse and the original published rows.

use super::drive::{ScalarInverseDrive, fixed, progress};
use semio_framework_value::{OriginalRetirementCloseLoan, OriginalRetirementPoll, RetainedAllocationEffect, RetainedCloneGrant, RetainedCloneStep, RetainedWorkOutcome, RetainedWorkPoll, RetirementDemand, ValueError, ArtifactOwnedValueRetirementFactory, retained_clone::retained_clone_grant_admits};
use semio_framework_value_factory::vector::FactoryVectorRetirement;
use std::{mem::{ManuallyDrop, size_of}, sync::Arc};

/// 🧺 Owns staged fields, published rows and their exact issuer until paid transfer or retirement.
pub struct ScalarInverseCustody<T: Send + 'static> {
    pub drive: ScalarInverseDrive<T>,
    pub rows: ManuallyDrop<Option<Vec<T>>>,
    close: Option<FactoryVectorRetirement<T>>,
}

impl<T: Send + 'static> Default for ScalarInverseCustody<T> {
    fn default() -> Self {
        Self { drive: Default::default(), rows: ManuallyDrop::new(None), close: None }
    }
}

impl<T: Send + 'static> ScalarInverseCustody<T> {
    /// 📏 Quotes the current staged field, row admission or active factory retirement.
    pub fn close_quote(&self, factory: &Arc<dyn ArtifactOwnedValueRetirementFactory<T>>, body: usize) -> Result<(RetirementDemand, u64), ValueError> {
        if !self.drive.terminal_is_empty() { return Ok((self.drive.close_demand()?, 1)); }
        if let Some(owner) = self.close.as_ref() {
            if owner.terminal_is_empty() { return Ok((fixed(size_of::<Option<FactoryVectorRetirement<T>>>()), 1)); }
            return Ok((owner.demands(factory, body)?, owner.close_work_demand(factory, body)?));
        }
        if self.rows.is_some() { return Ok((FactoryVectorRetirement::<T>::constructor_demand(), 1)); }
        Ok((Default::default(), 0))
    }

    /// 🛂 Reports the active row's original Birth requirement.
    pub fn requires_original_birth(&self) -> bool { self.close.as_ref().is_some_and(FactoryVectorRetirement::requires_original_birth) }

    /// 🛡 Reports the active row's original Work control requirement.
    pub fn requires_original_control(&self) -> bool { self.close.as_ref().is_some_and(FactoryVectorRetirement::requires_original_control) }

    /// 📥 Forwards original Birth to the resident row owner.
    pub fn close_original_birth_step(&mut self, original: &mut OriginalRetirementCloseLoan<'_>, grant: RetainedCloneGrant) -> OriginalRetirementPoll {
        match self.close.as_mut() {
            Some(owner) => owner.close_original_birth_step(original, grant),
            None => RetainedWorkPoll::Complete(RetainedWorkOutcome { result: Err(fault().into()), work: 0 }),
        }
    }

    /// ♻ Retires one staged field or advances the original row factory under the Store loan.
    pub fn close_step(&mut self, factory: &Arc<dyn ArtifactOwnedValueRetirementFactory<T>>, original: Option<&mut OriginalRetirementCloseLoan<'_>>, body: usize, effect: &mut RetainedAllocationEffect<'_>, recover: bool) -> OriginalRetirementPoll {
        if let Some(owner) = self.close.as_mut().filter(|owner| !owner.terminal_is_empty()) {
            if !recover && original.is_some() != owner.requires_original_control() {
                return RetainedWorkPoll::Complete(RetainedWorkOutcome { result: Err(fault().into()), work: 0 });
            }
            return match original {
                Some(loan) => owner.close_original_step(loan, body, effect),
                None => owner.close_step(factory, body, effect),
            };
        }
        let before = effect.performed_work();
        let result = (|| {
            if recover || original.is_some() { return Err(fault()); }
            if self.terminal_is_empty() { return Ok(RetainedCloneStep::Complete(Default::default())); }
            let (demand, work) = self.close_quote(factory, body)?;
            if !retained_clone_grant_admits(effect.grant(), demand) || effect.remaining_work_units()? < work {
                return Ok(RetainedCloneStep::Progress(Default::default()));
            }
            if !self.drive.terminal_is_empty() { return self.drive.close(effect); }
            if self.close.is_some() {
                if !effect.performed(1)? { return Err(fault()); }
                self.close = None;
                return Ok(RetainedCloneStep::Complete(progress(demand, 0)));
            }
            match FactoryVectorRetirement::admit(&mut self.rows, &mut self.close, effect) {
                RetainedWorkPoll::Complete(turn) => turn.result,
                RetainedWorkPoll::Pending { .. } => Err(fault()),
            }
        })();
        RetainedWorkPoll::Complete(RetainedWorkOutcome { result: result.map_err(Into::into), work: effect.performed_work() - before })
    }

    /// ✅ Reports complete retirement of the staged inverse and its published rows.
    pub fn terminal_is_empty(&self) -> bool { self.drive.terminal_is_empty() && self.rows.is_none() && self.close.is_none() }
}

fn fault() -> ValueError { ValueError::invariant("numeric inverse retirement phase or original custody changed") }
