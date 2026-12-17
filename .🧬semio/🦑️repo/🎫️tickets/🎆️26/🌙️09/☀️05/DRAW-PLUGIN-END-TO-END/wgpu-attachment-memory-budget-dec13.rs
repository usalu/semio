//! 🎟️ Device-wide accounting for owned transient render attachments.

use std::sync::{
    Arc, OnceLock,
    atomic::{AtomicU64, Ordering},
};

#[derive(Debug, Default)]
pub(super) struct AttachmentMemoryBudget {
    capacity: OnceLock<u64>,
    active: AtomicU64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum AttachmentBudgetError {
    NotConfigured,
    InvalidCapacity,
    CapacityConflict,
    RequestTooLarge,
}

impl AttachmentMemoryBudget {
    /// 🛠️ Installs the authority supplied by the device owner.
    pub(super) fn configure(&self, bytes: u64) -> Result<(), AttachmentBudgetError> {
        if bytes == 0 {
            return Err(AttachmentBudgetError::InvalidCapacity);
        }
        if *self.capacity.get_or_init(|| bytes) != bytes {
            return Err(AttachmentBudgetError::CapacityConflict);
        }
        Ok(())
    }

    /// 🎫 Charges before allocation, including concurrent, pooled and retiring owners.
    pub(super) fn reserve(self: &Arc<Self>, bytes: u64) -> Result<Option<AttachmentMemoryCharge>, AttachmentBudgetError> {
        let capacity = *self.capacity.get().ok_or(AttachmentBudgetError::NotConfigured)?;
        if bytes == 0 || bytes > capacity {
            return Err(AttachmentBudgetError::RequestTooLarge);
        }
        let admitted = self.active.try_update(Ordering::AcqRel, Ordering::Acquire, |active| {
            active.checked_add(bytes).filter(|next| *next <= capacity)
        });
        Ok(admitted.ok().map(|_| AttachmentMemoryCharge { budget: self.clone(), bytes }))
    }

    /// 📊 Reports the current device charge including allocations waiting for retirement.
    pub(super) fn active_bytes(&self) -> u64 {
        self.active.load(Ordering::Acquire)
    }
}

#[derive(Debug)]
pub(super) struct AttachmentMemoryCharge {
    budget: Arc<AttachmentMemoryBudget>,
    bytes: u64,
}

impl Drop for AttachmentMemoryCharge {
    fn drop(&mut self) {
        let previous = self.budget.active.fetch_sub(self.bytes, Ordering::AcqRel);
        debug_assert!(previous >= self.bytes);
    }
}
