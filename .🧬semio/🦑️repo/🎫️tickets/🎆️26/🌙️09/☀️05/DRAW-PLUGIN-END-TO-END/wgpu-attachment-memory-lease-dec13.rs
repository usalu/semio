//! 🧷 Keeps admitted attachment memory charged through the issuing queue's completion.

use super::{Device, ResourceFault, Session, attachment_memory::{AttachmentBudgetError, AttachmentMemoryCharge}};

/// 🎫 Device-issued accounting held before attachment creation.
pub struct AttachmentMemoryReservation {
    session: Session,
    charge: AttachmentMemoryCharge,
}

/// 🧷 Accounted attachment ownership retained until GPU work has completed.
pub struct AttachmentMemoryLease {
    session: Session,
    charge: Option<AttachmentMemoryCharge>,
}

impl Device {
    /// 🛠️ Installs the transient-attachment capacity for this exact device session.
    pub fn configure_attachment_memory(&self, bytes: u64) -> Result<(), ResourceFault> {
        self.session.0.attachment_memory.configure(bytes).map_err(attachment_memory_fault)
    }

    /// 🎫 Reserves attached memory before allocation. A pending result can be retried after retirement.
    pub fn reserve_attachment_memory(&self, bytes: u64) -> Result<Option<AttachmentMemoryReservation>, ResourceFault> {
        self.session.0.attachment_memory.reserve(bytes).map(|charge| {
            charge.map(|charge| AttachmentMemoryReservation { session: self.session.clone(), charge })
        }).map_err(attachment_memory_fault)
    }

    /// 📊 Reports the total charge for transient attachments admitted by this session.
    pub fn attachment_memory_bytes(&self) -> u64 {
        self.session.0.attachment_memory.active_bytes()
    }
}

impl AttachmentMemoryReservation {
    /// 🧷 Transfers the charge to the attachment owner before creating resources from it.
    pub fn into_lease(self) -> AttachmentMemoryLease {
        AttachmentMemoryLease { session: self.session, charge: Some(self.charge) }
    }
}

impl Drop for AttachmentMemoryLease {
    fn drop(&mut self) {
        if let Some(charge) = self.charge.take() {
            self.session.0.queue.on_submitted_work_done(move || drop(charge));
        }
    }
}

fn attachment_memory_fault(error: AttachmentBudgetError) -> ResourceFault {
    ResourceFault::InvalidDescriptor(match error {
        AttachmentBudgetError::NotConfigured => "attachment memory authority was not installed",
        AttachmentBudgetError::InvalidCapacity => "attachment memory authority must be nonzero",
        AttachmentBudgetError::CapacityConflict => "attachment memory authority conflicts with issuing session",
        AttachmentBudgetError::RequestTooLarge => "attachment memory request exceeds issuing session capacity",
    })
}
