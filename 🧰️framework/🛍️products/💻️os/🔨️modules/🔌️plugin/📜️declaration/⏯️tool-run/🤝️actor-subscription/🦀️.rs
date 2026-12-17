//! 🤝️ Paid actor-side custody of one shared-work subscriber port.

use super::*;
use semio_framework_tool_run::shared_work::{SharedWorkIdentity, SharedWorkUpdate};

/// 🧳️ Holds one exact run's port alias until it is detached and transferred to retirement.
#[derive(Default)]
pub struct SharedWorkActorSlot {
    identity: Option<(ToolRunIdentity, SharedWorkIdentity)>,
    port: Option<ToolRunJobPort>,
    detached: bool,
}

impl SharedWorkActorSlot {
    /// 🎟️ Binds and retains one port alias only after the combined inline copy is funded.
    pub fn admit(&mut self, run: ToolRunIdentity, worker: SharedWorkIdentity, port: &ToolRunJobPort, grant: RetainedCloneGrant) -> Result<Option<RetainedCloneProgress>, ValueError> {
        if let Some(identity) = self.identity {
            return if identity == (run, worker) && !self.detached && self.port.as_ref().is_some_and(|held| Arc::ptr_eq(&held.inner, &port.inner)) { Ok(Some(Default::default())) } else { Err(ValueError::literal(ValueRefusalKind::InvariantViolated, "shared worker actor slot is occupied")) };
        }
        let alias_bytes = size_of::<ToolRunJobPort>() + size_of::<Option<(ToolRunIdentity, SharedWorkIdentity)>>();
        let mailbox_bytes = size_of::<semio_framework_tool_run::shared_work::SharedWorkMailbox>();
        let bytes = alias_bytes.checked_add(mailbox_bytes).ok_or_else(|| ValueError::literal(ValueRefusalKind::OwnershipLimit, "shared worker admission extent overflow"))?;
        if grant.maximum_items == 0 || grant.maximum_copy_bytes < bytes || grant.maximum_depth == 0 { return Ok(None); }
        let Some(mut progress) = port.bind_shared_work(run, worker, grant)? else { return Ok(None) };
        self.identity = Some((run, worker));
        self.port = Some(port.clone());
        progress.copied_bytes += alias_bytes;
        Ok(Some(progress))
    }

    /// 📈️ Publishes only through the exact still-attached actor-owned port.
    pub fn publish(&self, update: SharedWorkUpdate, grant: RetainedCloneGrant) -> Result<Option<RetainedCloneProgress>, ValueError> {
        if self.detached { return Err(ValueError::literal(ValueRefusalKind::InvalidValue, "shared worker subscriber is detached")); }
        let (run, worker) = self.identity.ok_or_else(|| ValueError::literal(ValueRefusalKind::InvalidValue, "shared worker subscriber is absent"))?;
        self.port.as_ref().ok_or_else(|| ValueError::literal(ValueRefusalKind::InvariantViolated, "shared worker subscriber port is absent"))?.publish_shared_work(run, worker, update, grant)
    }

    /// ✂️ Wakes and detaches the subscriber while leaving worker cancellation to its actual owner.
    pub fn detach(&mut self, grant: RetainedCloneGrant) -> Result<Option<RetainedCloneProgress>, ValueError> {
        if self.detached { return Ok(Some(Default::default())); }
        let Some(port) = self.port.as_ref() else { return Ok(Some(Default::default())) };
        if grant.maximum_items == 0 || grant.maximum_depth == 0 { return Ok(None); }
        let Some(mut progress) = port.detach_shared_work(grant)? else { return Ok(None) };
        if grant.maximum_items.saturating_sub(progress.copied_items) == 0 || grant.maximum_copy_bytes.saturating_sub(progress.copied_bytes) < size_of::<bool>() { return Ok(Some(progress)); }
        self.detached = true;
        progress.copied_items += 1;
        progress.copied_bytes += size_of::<bool>();
        Ok(Some(progress))
    }

    /// 🔒️ Whether both the mailbox and actor-side authority have detached.
    pub fn is_detached(&self) -> bool { self.detached }

    /// 🧹️ Retires the detached mailbox before its port can be rebound to another generation.
    pub fn retire_binding(&self, grant: RetainedCloneGrant) -> Result<Option<RetainedCloneProgress>, ValueError> {
        if !self.detached { return Err(ValueError::literal(ValueRefusalKind::InvariantViolated, "shared worker subscriber is still attached")); }
        self.port.as_ref().ok_or_else(|| ValueError::literal(ValueRefusalKind::InvariantViolated, "shared worker subscriber port is absent"))?.retire_shared_work(grant)
    }

    /// 📦️ Transfers a detached alias into the caller's controlled retirement owner.
    pub fn take_owned_port(&mut self, grant: RetainedCloneGrant) -> Result<Option<(ToolRunJobPort, RetainedCloneProgress)>, ValueError> {
        if !self.detached { return Err(ValueError::literal(ValueRefusalKind::InvariantViolated, "shared worker subscriber is still attached")); }
        let bytes = size_of::<Option<(ToolRunIdentity, SharedWorkIdentity)>>() + size_of::<Option<ToolRunJobPort>>() + size_of::<bool>();
        if grant.maximum_items == 0 || grant.maximum_copy_bytes < bytes || grant.maximum_depth == 0 { return Ok(None); }
        let Some(port) = self.port.take() else { return Err(ValueError::literal(ValueRefusalKind::InvariantViolated, "shared worker subscriber port is absent")); };
        self.identity = None;
        self.detached = false;
        Ok(Some((port, RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, ..Default::default() })))
    }

    /// ♻️ Moves the detached alias into the existing paid original-port retirement cursor.
    pub fn take_retirement(&mut self, grant: RetainedCloneGrant) -> Result<Option<(OriginalToolRunJobPortRetirement, RetainedCloneProgress)>, ValueError> {
        if !self.detached { return Err(ValueError::literal(ValueRefusalKind::InvariantViolated, "shared worker subscriber is still attached")); }
        let bytes = size_of::<Option<(ToolRunIdentity, SharedWorkIdentity)>>() + size_of::<bool>();
        if grant.maximum_items < 2 || grant.maximum_copy_bytes < bytes || grant.maximum_depth == 0 { return Ok(None); }
        let Some((retirement, mut progress)) = ToolRunJobPort::admit_original_close(&mut self.port, grant)? else { return Ok(None) };
        self.identity = None;
        self.detached = false;
        progress.copied_items += 1;
        progress.copied_bytes += bytes;
        Ok(Some((retirement, progress)))
    }

    /// 🏁️ No retained alias remains in this actor slot.
    pub fn terminal_is_empty(&self) -> bool { self.identity.is_none() && self.port.is_none() && !self.detached }
}

impl Drop for SharedWorkActorSlot {
    fn drop(&mut self) { assert!(std::thread::panicking() || self.terminal_is_empty(), "shared worker subscriber abandoned its original port"); }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn retry_rejects_another_port_with_the_same_numeric_identity() {
        let run = ToolRunIdentity::new(semio_framework_tool_run::ToolRunId { app_instance_id: 7, run: 2 }, [19; 32]);
        let worker = SharedWorkIdentity { app_instance_id: 7, base_revision: [19; 32], generation: 3, worker_id: 9 };
        let port = ToolRunJobPort::default();
        let other = ToolRunJobPort::default();
        let grant = RetainedCloneGrant { maximum_items: 16, maximum_copy_bytes: 4096, maximum_capacity_bytes: 4096, maximum_release_bytes: 4096, maximum_depth: 16 };
        let one = RetainedCloneGrant { maximum_items: 1, ..grant };
        let mut slot = SharedWorkActorSlot::default();
        assert!(slot.admit(run, worker, &port, one).unwrap().unwrap().fits(one));
        assert!(slot.admit(run, worker, &port, RetainedCloneGrant::default()).unwrap().is_some());
        assert!(slot.admit(run, worker, &other, RetainedCloneGrant::default()).is_err());
        assert!(slot.detach(one).unwrap().is_some());
        assert!(!slot.is_detached());
        assert!(slot.detach(one).unwrap().is_some());
        assert!(slot.is_detached());
        assert!(slot.retire_binding(grant).unwrap().is_some());
        assert!(slot.take_owned_port(RetainedCloneGrant::default()).unwrap().is_none());
        let (owned, progress) = slot.take_owned_port(grant).unwrap().unwrap();
        assert!(progress.fits(grant));
        assert!(Arc::ptr_eq(&owned.inner, &port.inner));
        assert!(slot.terminal_is_empty());
        drop(owned);
    }
}
