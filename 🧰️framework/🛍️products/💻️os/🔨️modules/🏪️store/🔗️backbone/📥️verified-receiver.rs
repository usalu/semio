//! 📥️ Retains one bound atomic group through verified custody and paid retirement.

use super::{parse_mutation_hot, AtomicBackboneInbox, AtomicGroupOrder, AtomicGroupRefusal, AtomicInboxStep};
use semio_framework_value::{RetainedAllocationEffect, RetainedCloneProgress};
use semio_os_spr::{atomic_group::AtomicBackbonePart, VerifiedAtomicEdit};
use semio_os_vcs::VcsError;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AtomicFrameRefusal { Scope, Busy, Invalid, Closed }

/// 💾️ Names the archive custody acquired before taking the verified owner.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AtomicEditAcceptance { RetryableArchive, Persisted }

/// 🪢️ Owns the exact authenticated port group until persistence accepts it.
pub struct AtomicVerifiedReceiver<S> {
    scope: S, binding: [u8; 32], document: String, order: AtomicGroupOrder<()>,
    inbox: AtomicBackboneInbox, closing: bool, accepted: bool,
}

impl<S: Eq> AtomicVerifiedReceiver<S> {
    pub fn new(scope: S, binding: [u8; 32], document: String) -> Self {
        Self { scope, binding, document, order: AtomicGroupOrder::default(), inbox: AtomicBackboneInbox::default(), closing: false, accepted: false }
    }

    /// 📩️ Borrows the caller original until the paid inbox has taken it, preserving it on every refusal.
    pub fn offer(&mut self, scope: &S, original: &mut Option<Vec<u8>>, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<RetainedCloneProgress>, AtomicFrameRefusal> {
        if self.closing || self.accepted { return Err(AtomicFrameRefusal::Closed); }
        if scope != &self.scope { return Err(AtomicFrameRefusal::Scope); }
        if self.inbox.runnable() || self.inbox.cleanup_due() { return Err(AtomicFrameRefusal::Busy); }
        let wire = original.as_ref().ok_or(AtomicFrameRefusal::Invalid)?;
        let start = parse_mutation_hot(wire).map_err(|_| AtomicFrameRefusal::Invalid)?;
        let (part, _) = AtomicBackbonePart::parse(&wire[start..]).map_err(|_| AtomicFrameRefusal::Invalid)?;
        self.order.check(&(), part).map_err(|reason| match reason { AtomicGroupRefusal::Busy => AtomicFrameRefusal::Busy, AtomicGroupRefusal::Invalid => AtomicFrameRefusal::Invalid })?;
        let grant = effect.grant();
        let order_bytes = std::mem::size_of::<AtomicGroupOrder<()>>();
        if grant.maximum_depth < 2 || grant.maximum_copy_bytes < order_bytes { return Ok(None); }
        let child = semio_framework_value::RetainedCloneGrant { maximum_copy_bytes: grant.maximum_copy_bytes - order_bytes, maximum_depth: grant.maximum_depth - 1, ..grant };
        let mut receipt = self.inbox.take_hot(original, &mut effect.nested(child)).map_err(|_| AtomicFrameRefusal::Invalid)?;
        if original.is_some() { return Ok(None); }
        self.order.commit((), part).expect("atomic order changed without an intervening operation");
        receipt.copied_bytes += order_bytes;
        Ok(Some(receipt))
    }

    /// 🏃️ Advances one paid receive step against the host-supplied binding and document.
    pub fn advance(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<(AtomicInboxStep, RetainedCloneProgress), VcsError> {
        if self.closing { return Err(VcsError::Backbone("atomic receiver is closing".into())); }
        self.inbox.advance(&mut None, self.binding, &self.document, effect)
    }

    pub fn runnable(&self) -> bool { self.inbox.runnable() }
    pub fn ready(&self) -> Option<&VerifiedAtomicEdit> { self.inbox.ready() }

    /// 💾️ Transfers the verified owner only after the caller has accepted archive custody.
    pub fn take_ready(&mut self, _acceptance: AtomicEditAcceptance) -> Option<VerifiedAtomicEdit> {
        let ready = self.inbox.accept_ready()?;
        self.accepted = true;
        Some(ready)
    }

    pub fn begin_close(&mut self) { self.closing = true; }

    /// 🧹️ Retires one paid original-frame frontier without discarding a verified edit.
    pub fn close_step(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneProgress, VcsError> {
        if !self.closing { return Err(VcsError::Backbone("atomic receiver is not closing".into())); }
        self.inbox.close_original_frames(effect)
    }

    pub fn original_frames_terminal(&self) -> bool { self.inbox.original_frames_terminal() }
    pub fn terminal_is_empty(&self) -> bool { self.original_frames_terminal() && self.ready().is_none() }
}

impl<S> Drop for AtomicVerifiedReceiver<S> {
    fn drop(&mut self) {
        assert!((self.inbox.original_frames_terminal() && self.inbox.ready().is_none()) || std::thread::panicking(), "atomic receiver still owns frames or a verified edit");
    }
}
