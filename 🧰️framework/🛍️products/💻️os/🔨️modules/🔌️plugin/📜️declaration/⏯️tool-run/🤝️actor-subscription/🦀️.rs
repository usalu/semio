//! 🤝️ Paid actor-side custody of one shared-work subscriber port.

use super::*;
use semio_framework_tool_run::shared_work::{SharedWorkIdentity, SharedWorkMailbox, SharedWorkUpdate};
use std::sync::TryLockError;

/// 📥️ What one bounded observer poll of a port's shared-work mailbox found.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SharedWorkPortPoll {
    Update(SharedWorkUpdate, RetainedCloneProgress),
    Waiting(RetainedCloneProgress),
    Busy,
    Closed,
    Unbound,
    Unavailable,
}

/// 🧾️ The fixed charge of one inline mailbox transition.
fn mailbox_progress(copied_bytes: usize) -> RetainedCloneProgress {
    RetainedCloneProgress { copied_items: 1, copied_bytes, ..Default::default() }
}

impl ToolRunJobPort {
    /// 🔏️ Uses the mailbox lock as a non-blocking mutex; contention is retried on a later turn.
    fn with_mailbox<R>(&self, apply: impl FnOnce(&mut Option<SharedWorkMailbox>) -> Result<R, ValueError>) -> Result<Option<R>, ValueError> {
        match self.inner.shared.try_write() {
            Ok(mut mailbox) => apply(&mut mailbox).map(Some),
            Err(TryLockError::WouldBlock) => Ok(None),
            Err(TryLockError::Poisoned(_)) => Err(ValueError::literal(ValueRefusalKind::InvariantViolated, "shared worker mailbox is poisoned")),
        }
    }

    /// 🎟️ Starts the port's inline mailbox for exactly one run and worker.
    pub fn bind_shared_work(&self, run: ToolRunIdentity, worker: SharedWorkIdentity, grant: RetainedCloneGrant) -> Result<Option<RetainedCloneProgress>, ValueError> {
        let bytes = size_of::<SharedWorkMailbox>();
        if grant.maximum_items == 0 || grant.maximum_copy_bytes < bytes || grant.maximum_depth == 0 { return Ok(None); }
        self.with_mailbox(|mailbox| {
            if mailbox.is_some() { return Err(ValueError::literal(ValueRefusalKind::InvariantViolated, "shared worker mailbox is occupied")); }
            *mailbox = Some(SharedWorkMailbox::bind(run, worker).ok_or_else(|| ValueError::literal(ValueRefusalKind::InvalidValue, "shared worker does not serve this run's source"))?);
            Ok(mailbox_progress(bytes))
        })
    }

    /// 📣️ Coalesces one observation into the bound mailbox and wakes the observer.
    pub fn publish_shared_work(&self, run: ToolRunIdentity, worker: SharedWorkIdentity, update: SharedWorkUpdate, grant: RetainedCloneGrant) -> Result<Option<RetainedCloneProgress>, ValueError> {
        let bytes = size_of::<SharedWorkUpdate>();
        if grant.maximum_items == 0 || grant.maximum_copy_bytes < bytes || grant.maximum_depth == 0 { return Ok(None); }
        let published = self.with_mailbox(|mailbox| {
            let mailbox = mailbox.as_mut().ok_or_else(|| ValueError::literal(ValueRefusalKind::InvalidValue, "shared worker mailbox is absent"))?;
            if !mailbox.publish(run, worker, update) { return Err(ValueError::literal(ValueRefusalKind::InvalidValue, "shared worker observation is stale")); }
            Ok(mailbox_progress(bytes))
        })?;
        if published.is_some() { self.wake(); }
        Ok(published)
    }

    /// 📥️ Takes the latest observation, or parks the observer until the next publication.
    pub fn poll_shared_work(&self, grant: RetainedCloneGrant) -> SharedWorkPortPoll {
        let bytes = size_of::<SharedWorkUpdate>();
        if grant.maximum_items == 0 || grant.maximum_copy_bytes < bytes || grant.maximum_depth == 0 { return SharedWorkPortPoll::Busy; }
        let poll = self.with_mailbox(|mailbox| {
            let Some(mailbox) = mailbox.as_mut() else { return Ok(SharedWorkPortPoll::Unbound) };
            if let Some(update) = mailbox.take() { return Ok(SharedWorkPortPoll::Update(update, mailbox_progress(bytes))); }
            if mailbox.is_closed() { return Ok(SharedWorkPortPoll::Closed); }
            self.wait();
            Ok(SharedWorkPortPoll::Waiting(mailbox_progress(0)))
        });
        match poll {
            Ok(Some(poll)) => poll,
            Ok(None) => SharedWorkPortPoll::Busy,
            Err(_) => SharedWorkPortPoll::Unavailable,
        }
    }

    /// ✂️ Closes this observer's mailbox and wakes it so it can see the closure.
    pub fn detach_shared_work(&self, grant: RetainedCloneGrant) -> Result<Option<RetainedCloneProgress>, ValueError> {
        let bytes = size_of::<SharedWorkMailbox>();
        if grant.maximum_items == 0 || grant.maximum_copy_bytes < bytes || grant.maximum_depth == 0 { return Ok(None); }
        let detached = self.with_mailbox(|mailbox| Ok(if mailbox.as_mut().is_some_and(SharedWorkMailbox::detach) { mailbox_progress(bytes) } else { Default::default() }))?;
        if detached.is_some() { self.wake(); }
        Ok(detached)
    }

    /// 🧹️ Empties a detached mailbox so the port can serve a later binding.
    pub fn retire_shared_work(&self, grant: RetainedCloneGrant) -> Result<Option<RetainedCloneProgress>, ValueError> {
        let bytes = size_of::<SharedWorkMailbox>();
        if grant.maximum_items == 0 || grant.maximum_copy_bytes < bytes || grant.maximum_depth == 0 { return Ok(None); }
        self.with_mailbox(|mailbox| Ok(if mailbox.take().is_some() { mailbox_progress(bytes) } else { Default::default() }))
    }
}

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
#[path = "🧪️tests/🤝️actor-subscription/🦀️.rs"]
mod tests;
