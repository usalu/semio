//! 🎟️ Instance-scoped original requests issued by retained command workers.

use std::{mem::size_of, task::Waker};
use semio_framework::Fault;
use semio_framework_value::{RetainedAllocationEffect, RetainedCloneProgress, RetirementDemand, ValueError};
use semio_framework_value::retained_clone::{OriginalEffectReply, OriginalEffectReplyComplete, retained_clone_grant_admits};
use semio_framework_value::OriginalRetirementFailure;
use semio_framework_value::retirement::{RetireOwned, RetirementCursor, RetirementStep};

use super::requests::{OriginalOpenIdentity, OriginalRequest, RequestCancellationIdentity, RetainedRegistryScope, SharedRequestReceiver};
use super::{Host, HostBackend};

impl Host {
    /// 🪪️ Checks that this actor registry owns the receiver before marking cancellation.
    pub fn owns_retained_receiver(&self, receiver: &SharedRequestReceiver) -> Option<bool> {
        match &self.backend {
            HostBackend::Poll(registry) => registry.owns_retained_receiver(receiver),
        }
    }

    /// 📏️ Quotes the next cancellation step for a request owned by this host.
    pub fn cancel_retained_demand(&self, identity: &RequestCancellationIdentity, drained: bool, body: usize) -> Result<RetirementDemand, ValueError> {
        match &self.backend {
            HostBackend::Poll(registry) => registry.cancel_retained_exact_demand(identity, drained, body),
        }
    }

    /// ♻️ Advances cancellation for a request owned by this host.
    pub fn cancel_retained_step(&self, identity: &RequestCancellationIdentity, drained: &mut bool, effect: &mut RetainedAllocationEffect<'_>) -> Result<semio_framework_value::RetainedCloneStep, ValueError> {
        match &self.backend {
            HostBackend::Poll(registry) => registry.cancel_retained_exact(identity, drained, effect),
        }
    }
}

/// 📏️ One bounded request against the current document byte authority.
pub struct CurrentByteRangeRequest { pub operation: u64, pub generation: u64, pub revision: [u8; 32], pub url: String, pub offset: u64, pub length: u32 }

impl CurrentByteRangeRequest {
    /// 📏️ The maximum length of one bounded range receipt.
    pub const MAXIMUM_BYTES: u32 = 65_536;
}

/// 🛂️ A retained worker can issue original requests while the actor still owns the same instance epoch.
pub struct RetainedOriginalHost(RetainedRegistryScope);

impl RetainedOriginalHost {
    pub(crate) fn new(registry: RetainedRegistryScope) -> Self { Self(registry) }

    pub fn instance_id(&self) -> u32 { self.0.instance_id() }

    /// 📖️ Admits a range without consuming its input when the bounded issuer is unavailable.
    pub fn current_byte_range_retained(&self, request: &mut Option<CurrentByteRangeRequest>, wake: Waker) -> Option<SharedRequestReceiver> {
        self.0.issue_range(request, wake)
    }

    /// 📏️ Bounds cancellation of a range receipt.
    pub fn cancel_current_byte_range_demand() -> RetirementDemand {
        RetainedRegistryScope::cancel_receiver_bounded_demand(0)
    }

    /// 🔗️ Shares the same revocable instance epoch without allocating a new request.
    pub fn alias(&self) -> Self { Self(self.0.clone()) }

    pub fn original_open_retained(&self, document_id: String, link: String, expected_hash: [u8; 32], wake: Waker) -> Result<SharedRequestReceiver, Fault> {
        self.0.issue(OriginalRequest::Open { document_id, link, expected_hash }, wake)
    }

    pub fn original_poll_retained(&self, owner: u64, wake: Waker) -> Result<SharedRequestReceiver, Fault> {
        self.0.issue(OriginalRequest::Poll(owner), wake)
    }

    pub fn original_read_retained(&self, owner: u64, offset: u64, length: u32, wake: Waker) -> Result<SharedRequestReceiver, Fault> {
        self.0.issue(OriginalRequest::Read { owner, offset, length }, wake)
    }

    pub fn original_close_retained(&self, owner: u64, wake: Waker) -> Result<SharedRequestReceiver, Fault> {
        self.0.issue(OriginalRequest::Close(owner), wake)
    }

    /// 🛑️ Reconciles the issued open request through the same instance and registry epoch.
    pub fn original_abandon_retained(&self, open: &OriginalOpenIdentity, wake: Waker) -> Result<SharedRequestReceiver, Fault> {
        self.0.issue(OriginalRequest::Abandon(*open), wake)
    }

    /// 📤️ Opens an instance-scoped staged original upload.
    pub fn original_upload_open_retained(&self, document_id: String, length: u64, media_type: String, wake: Waker) -> Result<SharedRequestReceiver, Fault> {
        self.0.issue(OriginalRequest::UploadOpen { document_id, length, media_type }, wake)
    }

    /// 📊️ Polls the same staged original upload.
    pub fn original_upload_poll_retained(&self, owner: u64, wake: Waker) -> Result<SharedRequestReceiver, Fault> {
        self.0.issue(OriginalRequest::UploadPoll(owner), wake)
    }

    /// 📄️ Donates one page to the staged original upload.
    pub fn original_upload_page_retained(&self, owner: u64, offset: u64, bytes: Vec<u8>, wake: Waker) -> Result<SharedRequestReceiver, Fault> {
        self.0.issue(OriginalRequest::UploadPage { owner, offset, bytes }, wake)
    }

    /// ✅️ Commits a complete staged original upload.
    pub fn original_upload_commit_retained(&self, owner: u64, wake: Waker) -> Result<SharedRequestReceiver, Fault> {
        self.0.issue(OriginalRequest::UploadCommit(owner), wake)
    }

    /// 🛑️ Cancels a staged original upload.
    pub fn original_upload_cancel_retained(&self, owner: u64, wake: Waker) -> Result<SharedRequestReceiver, Fault> {
        self.0.issue(OriginalRequest::UploadCancel(owner), wake)
    }

    /// 📏️ Quotes the fixed metadata move for disconnecting an exact pending receiver.
    pub fn cancel_original_receiver_demand() -> RetirementDemand {
        RetainedRegistryScope::cancel_receiver_demand()
    }

    /// 🎯️ Disconnects only the pending receiver associated with the issuer and exact wake.
    pub fn cancel_original_receiver(&self, receiver: &mut SharedRequestReceiver, wake: &Waker, effect: &mut RetainedAllocationEffect<'_>) -> Result<semio_framework_value::RetainedCloneStep, ValueError> {
        self.0.cancel_receiver(receiver, wake, effect)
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
