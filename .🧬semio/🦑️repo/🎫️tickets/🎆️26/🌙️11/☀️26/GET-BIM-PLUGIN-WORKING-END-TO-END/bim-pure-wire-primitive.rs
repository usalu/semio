//! 🧷️ Immutable original PureCommand bytes stay shared until the last funded lease retires.
use semio_framework_value::{RetainedAllocationEffect, RetainedCloneGrant, RetainedCloneProgress, RetainedWorkOutcome, RetirementDemand, ValueError, ValueRefusalKind};
use semio_framework_value::retirement::{RetireOwned, arc_custody::{ArcLeaseRetirement, admit_shared_allocation, shared_allocation_value_demand, shared_allocation_work_demand}};
use std::{mem::ManuallyDrop, sync::Arc};

/// 🪪️ A read-only native lease of one originally donated wire buffer.
pub struct OriginalPureWireLease(ManuallyDrop<Option<Arc<Vec<u8>>>>);

impl OriginalPureWireLease {
    /// 📏️ Quotes the shared header adoption; the original buffer is moved without a byte copy.
    pub fn admission_demand() -> Result<RetirementDemand, ValueError> { shared_allocation_value_demand::<Vec<u8>>() }
    pub fn admission_work_demand() -> u64 { shared_allocation_work_demand() }

    /// 📥️ The command owner donates its actual Vec; refusal returns that same Vec.
    pub fn admit(original: Vec<u8>, cancelled: bool, grant: RetainedCloneGrant, actual: &mut Option<usize>) -> RetainedWorkOutcome<(Self, RetainedCloneProgress), (ValueError, Vec<u8>)> {
        if cancelled { return RetainedWorkOutcome { result: Err((ValueError::literal(ValueRefusalKind::Canceled, "pure wire adoption cancelled"), original)), work: 0 }; }
        let turn = admit_shared_allocation(original, grant, actual);
        RetainedWorkOutcome { result: turn.result.map(|(wire, progress)| (Self(ManuallyDrop::new(Some(wire))), progress)), work: turn.work }
    }

    /// 🪞️ A paid alias shares the immutable allocation without copying its payload.
    pub fn admit_clone(&self, cancelled: bool, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<(Self, RetainedCloneProgress), ValueError> {
        if cancelled { return RetainedWorkOutcome { result: Err(ValueError::literal(ValueRefusalKind::Canceled, "pure wire lease cancelled")), work: 0 }; }
        let Some(source) = self.0.as_ref() else { return RetainedWorkOutcome { result: Err(ValueError::invariant("pure wire source is empty")), work: 0 }; };
        let grant = effect.grant();
        if grant.maximum_items == 0 { return RetainedWorkOutcome { result: Err(ValueError::literal(ValueRefusalKind::WorkLimit, "pure wire lease requires an item")), work: 0 }; }
        if grant.maximum_depth == 0 { return RetainedWorkOutcome { result: Err(ValueError::literal(ValueRefusalKind::DepthLimit, "pure wire lease requires depth")), work: 0 }; }
        let before = effect.performed_work();
        let performed = effect.performed(1);
        let work = effect.performed_work().saturating_sub(before);
        match performed {
            Ok(true) => {},
            Ok(false) => return RetainedWorkOutcome { result: Err(ValueError::literal(ValueRefusalKind::WorkLimit, "pure wire lease exceeded original work")), work },
            Err(error) => return RetainedWorkOutcome { result: Err(error), work },
        }
        RetainedWorkOutcome { result: Ok((Self(ManuallyDrop::new(Some(Arc::clone(source)))), RetainedCloneProgress { copied_items: 1, ..Default::default() })), work }
    }

    pub fn bytes(&self) -> &[u8] { self.0.as_ref().map_or(&[], |wire| wire.as_slice()) }
    pub fn same_source(&self, other: &Self) -> bool { self.0.as_ref().zip(other.0.as_ref()).is_some_and(|(left, right)| Arc::ptr_eq(left, right)) }
}

impl RetireOwned for OriginalPureWireLease {
    type RetirementCursor = ArcLeaseRetirement<Vec<u8>>;
    fn retirement_seed(mut self) -> Self::RetirementCursor { ArcLeaseRetirement::from_source(self.0.take()) }
    fn controlled_retirement_supported() -> bool { <Vec<u8> as RetireOwned>::controlled_retirement_supported() }
}

impl Drop for OriginalPureWireLease {
    fn drop(&mut self) { assert!(std::thread::panicking() || self.0.is_none(), "pure wire lease requires paid retirement"); }
}
