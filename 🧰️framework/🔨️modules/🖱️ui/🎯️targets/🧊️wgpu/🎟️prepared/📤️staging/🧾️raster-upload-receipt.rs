//! 🧾️ A single raster upload attempt shared by its source and presentation owners.

use std::sync::{Arc, atomic::{AtomicU8, Ordering}};
use semio_framework_value::{RetainedAllocationEffect, RetainedCloneProgress, RetirementDemand, ValueError, ValueRefusalKind};
use semio_framework_value::retirement::allocation_return::{admit_shared_allocation, shared_allocation_value_demand, shared_allocation_work_demand};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(u8)]
pub enum RasterUploadDisposition {
    Pending = 0,
    Presented = 1,
    Retry = 2,
}

struct Receipt {
    disposition: AtomicU8,
    wake: fn(),
}

/// 📥️ Observes exactly one upload attempt. A retry creates a new receipt.
pub struct RasterUploadReceipt(Option<Arc<Receipt>>);

/// 🎟️ Follows the exact upload until it is presented or withdrawn.
pub struct RasterUploadAttempt(Option<Arc<Receipt>>);

impl std::fmt::Debug for RasterUploadAttempt {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.debug_struct("RasterUploadAttempt").finish_non_exhaustive()
    }
}

impl PartialEq for RasterUploadAttempt {
    fn eq(&self, other: &Self) -> bool {
        match (&self.0, &other.0) {
            (Some(left), Some(right)) => Arc::ptr_eq(left, right),
            (None, None) => true,
            _ => false,
        }
    }
}

impl Eq for RasterUploadAttempt {}

impl RasterUploadReceipt {
    /// 🔗️ Creates an observer and its unique upload attempt.
    #[cfg(test)]
    pub fn new(wake: fn()) -> (Self, RasterUploadAttempt) {
        let state = Arc::new(Receipt { disposition: AtomicU8::new(RasterUploadDisposition::Pending as u8), wake });
        (Self(Some(state.clone())), RasterUploadAttempt(Some(state)))
    }

    /// 📏️ Quotes the shared backing and both original handle transfers.
    pub fn admission_demand() -> Result<(RetirementDemand, u64), ValueError> {
        let mut demand = shared_allocation_value_demand::<Receipt>()?;
        demand.copy_bytes = demand.copy_bytes.checked_add(std::mem::size_of::<Self>() + std::mem::size_of::<RasterUploadAttempt>() + 2 * std::mem::size_of::<usize>()).ok_or_else(|| ValueError::literal(ValueRefusalKind::OwnershipLimit, "raster receipt admission extent overflow"))?;
        Ok((demand, shared_allocation_work_demand() + 1))
    }

    /// 🎟️ Creates the observer and attempt only after their shared backing is funded.
    pub fn new_funded(wake: fn(), effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<(Self, RasterUploadAttempt, RetainedCloneProgress)>, ValueError> {
        let (demand, work) = Self::admission_demand()?;
        if !effect.funds(demand, work)? { return Ok(None); }
        if effect.actual().is_some() { return Err(ValueError::invariant("raster receipt allocation marker is occupied")); }
        if !effect.performed(work)? { return Err(ValueError::literal(ValueRefusalKind::WorkLimit, "raster receipt admission exceeded its original work")); }
        let turn = admit_shared_allocation(Receipt { disposition: AtomicU8::new(RasterUploadDisposition::Pending as u8), wake }, effect.grant(), effect.actual());
        let (state, mut progress) = turn.result.map_err(|(error, _)| error)?;
        let observer = Self(Some(Arc::clone(&state)));
        progress.copied_bytes = demand.copy_bytes;
        Ok(Some((observer, RasterUploadAttempt(Some(state)), progress)))
    }

    /// 📏️ Quotes releasing an observer even if it is the last shared owner.
    pub fn close_demand(&self) -> RetirementDemand {
        if self.0.is_none() { return RetirementDemand::default(); }
        RetirementDemand { copy_bytes: std::mem::size_of::<Self>() + 2 * std::mem::size_of::<usize>(), release_bytes: semio_framework_value::retirement::allocation_return::shared_allocation_bytes::<Receipt>(), depth: 1, ..Default::default() }
    }

    /// ♻️ Releases the observer under its original effect and reports the actual final release.
    pub fn close_step(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<RetainedCloneProgress>, ValueError> {
        if self.0.is_none() { return Ok(Some(Default::default())); }
        let demand = self.close_demand();
        if !effect.funds(demand, 1)? { return Ok(None); }
        if !effect.performed(1)? { return Err(ValueError::literal(ValueRefusalKind::WorkLimit, "raster receipt close exceeded its original work")); }
        let released = if self.0.take().and_then(Arc::into_inner).is_some() { demand.release_bytes } else { 0 };
        Ok(Some(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, released_bytes: released, ..Default::default() }))
    }

    pub fn disposition(&self) -> RasterUploadDisposition {
        match self.0.as_ref().map(|state| state.disposition.load(Ordering::Acquire)) {
            Some(1) => RasterUploadDisposition::Presented,
            Some(2) | None => RasterUploadDisposition::Retry,
            _ => RasterUploadDisposition::Pending,
        }
    }
}

impl RasterUploadAttempt {
    /// 🖥️ Resolves the exact attempt after its candidate acquires presented raster custody.
    pub fn commit(&self) {
        self.resolve(RasterUploadDisposition::Presented);
    }

    /// ↪️ Requests a new attempt when the packet did not acquire exact displayed custody.
    pub fn retry(&self) {
        self.resolve(RasterUploadDisposition::Retry);
    }

    /// 📏️ Quotes the shared backing even if the source drops its observer concurrently.
    pub fn release_byte_ceiling(&self) -> usize {
        semio_framework_value::retirement::allocation_return::shared_allocation_bytes::<Receipt>()
    }

    /// ♻️ Releases this attempt and reports whether it freed the shared backing.
    pub fn retire(mut self) -> usize {
        self.release()
    }

    fn release(&mut self) -> usize {
        self.retry();
        let ceiling = self.release_byte_ceiling();
        if self.0.take().and_then(Arc::into_inner).is_some() { ceiling } else { 0 }
    }

    fn resolve(&self, disposition: RasterUploadDisposition) {
        let Some(state) = &self.0 else { return };
        if state.disposition.compare_exchange(
            RasterUploadDisposition::Pending as u8,
            disposition as u8,
            Ordering::AcqRel,
            Ordering::Acquire,
        ).is_ok() {
            (state.wake)();
        }
    }
}

impl Drop for RasterUploadAttempt {
    fn drop(&mut self) {
        let _ = self.release();
    }
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
    use super::*;
    use std::sync::atomic::AtomicUsize;

    #[test]
    fn funded_observer_preserves_shared_custody_until_its_last_release() {
        use semio_framework_job::InteractiveJobCloseStep;
        use semio_framework_value::RetainedCloneGrant;
        let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 4096, maximum_capacity_bytes: 4096, maximum_release_bytes: 4096, maximum_depth: 8 };
        let denied = RetainedCloneGrant { maximum_capacity_bytes: 0, ..grant };
        let mut pair = None;
        crate::retirement::prepared_close_authored(denied, |effect| {
            assert!(RasterUploadReceipt::new_funded(|| {}, effect)?.is_none());
            Ok(InteractiveJobCloseStep::Pending { progress: Default::default() })
        }).unwrap();
        crate::retirement::prepared_close_authored(grant, |effect| {
            let (receipt, attempt, progress) = RasterUploadReceipt::new_funded(|| {}, effect)?.unwrap();
            assert_eq!(progress.retained_capacity_bytes, RasterUploadReceipt::admission_demand()?.0.capacity_bytes);
            pair = Some((receipt, attempt));
            Ok(InteractiveJobCloseStep::Pending { progress })
        }).unwrap();
        let (mut receipt, attempt) = pair.unwrap();
        attempt.commit();
        assert_eq!(receipt.disposition(), RasterUploadDisposition::Presented);
        crate::retirement::prepared_close_authored(grant, |effect| {
            let demand = RetirementDemand { release_bytes: attempt.release_byte_ceiling(), depth: 1, ..Default::default() };
            assert!(effect.funds(demand, 1)?);
            assert!(effect.performed(1)?);
            let released_bytes = attempt.retire();
            assert_eq!(released_bytes, 0);
            Ok(InteractiveJobCloseStep::Pending { progress: RetainedCloneProgress { copied_items: 1, released_bytes, ..Default::default() } })
        }).unwrap();
        crate::retirement::prepared_close_authored(RetainedCloneGrant { maximum_release_bytes: 0, ..grant }, |effect| {
            assert!(receipt.close_step(effect)?.is_none());
            assert_eq!(receipt.disposition(), RasterUploadDisposition::Presented);
            Ok(InteractiveJobCloseStep::Pending { progress: Default::default() })
        }).unwrap();
        crate::retirement::prepared_close_authored(grant, |effect| {
            let progress = receipt.close_step(effect)?.unwrap();
            assert_eq!(progress.released_bytes, RasterUploadReceipt::admission_demand()?.0.capacity_bytes);
            Ok(InteractiveJobCloseStep::Complete { progress })
        }).unwrap();
    }

    #[test]
    fn raster_upload_receipt_has_one_cross_thread_terminal_outcome() {
        static WAKEUPS: AtomicUsize = AtomicUsize::new(0);
        let fixture: Vec<serde_json::Value> = serde_json::from_str(include_str!("🧪️tests/🔣️raster-upload-receipt.json")).unwrap();
        for row in fixture {
            WAKEUPS.store(0, Ordering::Relaxed);
            let (receipt, attempt) = RasterUploadReceipt::new(|| { WAKEUPS.fetch_add(1, Ordering::Relaxed); });
            assert_eq!(receipt.disposition(), RasterUploadDisposition::Pending);
            std::thread::scope(|scope| {
                let receipt = &receipt;
                scope.spawn(move || {
                    let mut attempt = Some(attempt);
                    for (action, outcome) in row["actions"].as_array().unwrap().iter().zip(row["outcomes"].as_array().unwrap()) {
                        match action.as_str().unwrap() {
                            "commit" => attempt.as_ref().unwrap().commit(),
                            "drop" => drop(attempt.take().unwrap()),
                            action => panic!("unknown receipt action {action}"),
                        }
                        let expected = match outcome.as_str().unwrap() {
                            "presented" => RasterUploadDisposition::Presented,
                            "retry" => RasterUploadDisposition::Retry,
                            outcome => panic!("unknown receipt outcome {outcome}"),
                        };
                        assert_eq!(receipt.disposition(), expected);
                    }
                    assert_eq!(WAKEUPS.load(Ordering::Relaxed), row["wakeups"].as_u64().unwrap() as usize);
                });
            });
        }
    }
}
