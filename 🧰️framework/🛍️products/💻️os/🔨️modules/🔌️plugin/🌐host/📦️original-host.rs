//! 🎟️ Instance-scoped original requests issued by retained command workers.

use std::{mem::size_of, task::Waker};
use semio_framework::{Fault, FaultCode, FaultOrigin};
use semio_framework_value::{RetainedAllocationEffect, RetainedCloneProgress, RetirementDemand, ValueError};
use semio_framework_value::retained_clone::{OriginalEffectReply, OriginalEffectReplyComplete, retained_clone_grant_admits};
use semio_framework_value::retirement::{OriginalRetirementFailure, RetireOwned, RetirementCursor, RetirementStep};

use super::{Host, requests::{RetainedRegistryScope, SharedRequestReceiver}};

/// 🛂️ A retained worker can issue original requests while the actor still owns the same instance epoch.
pub struct RetainedOriginalHost(RetainedRegistryScope);

impl RetainedOriginalHost {
    pub(crate) fn new(registry: RetainedRegistryScope) -> Self { Self(registry) }

    pub fn instance_id(&self) -> u32 { self.0.instance_id() }

    fn host(&self) -> Result<Host, Fault> {
        self.0.upgrade().map(Host::new).ok_or_else(|| Fault::new(FaultOrigin::Plugin, FaultCode::new("plugin.original.closed"), "original host instance closed or saturated"))
    }

    pub fn original_open_retained(&self, document_id: String, link: String, expected_hash: [u8; 32], wake: Waker) -> Result<SharedRequestReceiver, Fault> {
        self.host()?.original_open_retained(document_id, link, expected_hash, wake)
    }

    pub fn original_poll_retained(&self, owner: u64, wake: Waker) -> Result<SharedRequestReceiver, Fault> {
        self.host()?.original_poll_retained(owner, wake)
    }

    pub fn original_read_retained(&self, owner: u64, offset: u64, length: u32, wake: Waker) -> Result<SharedRequestReceiver, Fault> {
        self.host()?.original_read_retained(owner, offset, length, wake)
    }

    pub fn original_close_retained(&self, owner: u64, wake: Waker) -> Result<SharedRequestReceiver, Fault> {
        self.host()?.original_close_retained(owner, wake)
    }
}

#[doc(hidden)]
pub struct RetainedOriginalHostRetirement(Option<RetainedOriginalHost>);

impl RetireOwned for RetainedOriginalHost {
    type RetirementCursor = RetainedOriginalHostRetirement;
    fn retirement_seed(self) -> Self::RetirementCursor { RetainedOriginalHostRetirement(Some(self)) }
    fn controlled_retirement_supported() -> bool { true }
}

impl RetirementCursor for RetainedOriginalHostRetirement {
    fn next_demand(&self, _: usize) -> Result<RetirementDemand, ValueError> {
        if self.terminal_is_empty() { return Ok(RetirementDemand::default()); }
        Ok(RetirementDemand { copy_bytes: size_of::<Option<RetainedOriginalHost>>(), release_bytes: RetainedRegistryScope::release_bound(), depth: 1, ..Default::default() })
    }

    fn close_into<'r>(&mut self, body: usize, effect: &mut RetainedAllocationEffect<'_>, reply: OriginalEffectReply<'r, RetirementStep, OriginalRetirementFailure>) -> Result<OriginalEffectReplyComplete<'r, RetirementStep, OriginalRetirementFailure>, ValueError> {
        if self.terminal_is_empty() { return Ok(reply.complete(Ok(RetirementStep::Complete(0)))); }
        let demand = self.next_demand(body)?;
        if !retained_clone_grant_admits(effect.grant(), demand) || !effect.performed(1)? {
            return Ok(reply.complete(Ok(RetirementStep::BudgetExhausted)));
        }
        let (_, observed) = semio_framework_trace::observe_heap_allocations_on_this_thread(|| drop(self.0.take()));
        let progress = RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, released_bytes: observed.released_bytes, ..Default::default() };
        Ok(reply.complete(Ok(RetirementStep::Progress(progress, 1))))
    }

    fn terminal_is_empty(&self) -> bool { self.0.is_none() }
    fn terminal_release_bytes(&self) -> Option<usize> { self.terminal_is_empty().then_some(size_of::<Self>()) }
}
