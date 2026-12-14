//! 📮️ Paid inline custody for an exact witness-abandon response.
use semio_framework_value::{RetainedCloneGrant, RetainedCloneProgress, RetainedCloneStep, RetirementDemand};
use std::mem::size_of;

/// 🪪️ Authenticated receiver and immutable operation birth.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ControlKey { pub receiver: u32, pub operation: u64, pub admission_generation: u64, pub request_id: u64, pub action: ControlAction }
/// 🎛️ The action echoed to the authenticated requester.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ControlAction { Request, Poll, Ack, Page(crate::commit_witness_delivery::WitnessPageToken) }
/// 🧾️ A response retained until paid transfer or retirement.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ControlStatus { Rejected, Retry, Pending, Ready, Acknowledged }
/// 📬️ An exact response bound to its original owner.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ControlResponse { pub key: ControlKey, pub status: ControlStatus }
/// 📦️ A bounded slot reserved before consuming the control request.
#[derive(Default)]
pub struct ControlResponseSlot { reserved: Option<ControlKey>, response: Option<ControlResponse>, offered: bool, replay_pending: bool, accepted: bool, settled_offered: bool, settled_replay_pending: bool, release_requested: bool }
impl Drop for ControlResponseSlot { fn drop(&mut self) { assert!(std::thread::panicking() || self.terminal_is_empty(), "control response reached Drop before paid retirement"); } }
fn fits(grant: RetainedCloneGrant, bytes: usize) -> bool { grant.maximum_items > 0 && grant.maximum_depth > 0 && grant.maximum_copy_bytes >= bytes }
fn paid(bytes: usize) -> RetainedCloneProgress { RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, ..Default::default() } }
impl ControlResponseSlot {
    /// 🌱️ Creates an empty inline response owner.
    pub const fn new() -> Self { Self { reserved: None, response: None, offered: false, replay_pending: false, accepted: false, settled_offered: false, settled_replay_pending: false, release_requested: false } }
    /// 📏️ Quotes the reservation without changing custody.
    pub fn reservation_demands(&self) -> RetirementDemand { RetirementDemand { copy_bytes: size_of::<Option<ControlKey>>() + size_of::<Option<ControlResponse>>() + 6*size_of::<bool>(), depth: 1, ..Default::default() } }
    /// 🎟️ Reserves one response before consuming its authenticated request.
    pub fn reserve(&mut self, key: ControlKey, grant: RetainedCloneGrant) -> RetainedCloneStep {
        let copy = self.reservation_demands().copy_bytes;
        if self.reserved.is_some() || !fits(grant, copy) { return RetainedCloneStep::Progress(Default::default()); }
        self.reserved = Some(key);
        RetainedCloneStep::Complete(paid(copy))
    }
    /// 🧷️ Fills only the reserved owner; reservation prepaid this scalar.
    pub fn complete(&mut self, response: ControlResponse) -> bool {
        if self.reserved != Some(response.key) || self.response.is_some() { return false; }
        self.response = Some(response); true
    }
    /// 🔭️ Borrows the response until publication is funded.
    pub fn pending(&self) -> Option<ControlResponse> { self.response }
    /// 📤️ Quotes one funded publication or exact replay transition.
    pub fn offer_demands(&self) -> RetirementDemand { RetirementDemand { copy_bytes: 4*size_of::<bool>(), depth: 1, ..Default::default() } }
    /// 📤️ Marks the exact frozen outcome as offered after its effect transfer succeeds.
    pub fn mark_offered(&mut self, response: ControlResponse, grant: RetainedCloneGrant) -> RetainedCloneStep {
        let copy=self.offer_demands().copy_bytes;
        if self.release_requested||self.response!=Some(response)||!fits(grant,copy){return RetainedCloneStep::Progress(Default::default())}
        if self.accepted{if self.settled_offered&&!self.settled_replay_pending{return RetainedCloneStep::Progress(Default::default())}self.settled_offered=true;self.settled_replay_pending=false}else{if self.offered&&!self.replay_pending{return RetainedCloneStep::Progress(Default::default())}self.offered=true;self.replay_pending=false}RetainedCloneStep::Complete(paid(copy))
    }
    /// 🔁️ Allows only an exact retransmission request to prepare the frozen outcome again.
    pub fn replay(&mut self, key: ControlKey, grant: RetainedCloneGrant) -> RetainedCloneStep {
        let copy=self.offer_demands().copy_bytes;
        if self.accepted||self.reserved!=Some(key)||self.response.is_none()||!self.offered||self.replay_pending||!fits(grant,copy){return RetainedCloneStep::Progress(Default::default())}
        self.replay_pending=true;RetainedCloneStep::Complete(paid(copy))
    }
    /// 🔭️ Indicates whether the exact outcome is awaiting acceptance.
    pub fn offered(&self) -> bool { self.offered }
    /// 🔁️ Indicates that the exact frozen response needs one retransmission.
    pub fn replay_pending(&self) -> bool { self.replay_pending }
    /// ✅️ The exact confirmation was admitted but its owner still needs paid close.
    pub fn accepted(&self) -> bool { self.accepted }
    /// 🔦️ Reports a runnable original response or settled confirmation.
    pub fn needs_offer(&self)->bool{self.response.is_some()&&!self.release_requested&&if self.accepted{!self.settled_offered||self.settled_replay_pending}else{!self.offered||self.replay_pending}}
    /// 🏁️ Reports that the exact settled confirmation has been offered.
    pub fn settled_offered(&self)->bool{self.settled_offered}
    /// 🔁️ Reports an already admitted settled retransmission.
    pub fn settled_replay_pending(&self)->bool{self.settled_replay_pending}
    /// ♻️ Reports a paid request to retire the final scalar exchange.
    pub fn release_requested(&self)->bool{self.release_requested}
    /// 🔁️ Allows the exact accepted confirmation to replay the same settled outcome.
    pub fn replay_settled(&mut self,response:ControlResponse,grant:RetainedCloneGrant)->RetainedCloneStep{let copy=self.offer_demands().copy_bytes;if self.response!=Some(response)||!self.accepted||!self.settled_offered||self.settled_replay_pending||self.release_requested||!fits(grant,copy){return RetainedCloneStep::Progress(Default::default())}self.settled_replay_pending=true;RetainedCloneStep::Complete(paid(copy))}
    /// ♻️ Marks exact settled scalar custody for paid release without discarding it.
    pub fn request_release(&mut self,response:ControlResponse,grant:RetainedCloneGrant)->RetainedCloneStep{if self.response!=Some(response)||!self.accepted||!self.settled_offered{return RetainedCloneStep::Progress(Default::default())}if self.release_requested{return RetainedCloneStep::Complete(Default::default())}let copy=size_of::<bool>();if !fits(grant,copy){return RetainedCloneStep::Progress(Default::default())}self.release_requested=true;RetainedCloneStep::Complete(paid(copy))}
    /// 🪪️ Lends the exact owner during actor shutdown.
    pub fn owner(&self) -> Option<ControlKey> { self.reserved }
    /// 📏️ Quotes transfer or abandonment of the inline slot.
    pub fn retirement_demands(&self) -> RetirementDemand { if self.reserved.is_none() { RetirementDemand::default() } else { self.reservation_demands() } }
    /// ✅️ Marks an exact host-accepted action and outcome without retiring its retry owner.
    pub fn accept(&mut self, response: ControlResponse, grant: RetainedCloneGrant) -> RetainedCloneStep {
        if !self.offered || self.response != Some(response) { return RetainedCloneStep::Progress(Default::default()); }
        if self.accepted { return RetainedCloneStep::Complete(Default::default()); }
        let copy=size_of::<bool>();if !fits(grant,copy){return RetainedCloneStep::Progress(Default::default())}self.accepted=true;RetainedCloneStep::Complete(paid(copy))
    }
    /// ♻️ Releases matching custody after funded transfer or cancellation.
    pub fn retire(&mut self, key: ControlKey, grant: RetainedCloneGrant) -> RetainedCloneStep {
        if self.reserved.is_none() { return RetainedCloneStep::Complete(Default::default()); }
        let copy = self.retirement_demands().copy_bytes;
        if self.reserved != Some(key) || !fits(grant, copy) { return RetainedCloneStep::Progress(Default::default()); }
        self.reserved = None; self.response = None; self.offered = false; self.replay_pending = false; self.accepted = false; self.settled_offered=false; self.settled_replay_pending=false; self.release_requested=false;
        RetainedCloneStep::Complete(paid(copy))
    }
    /// 🏁️ Confirms that no control exchange remains in custody.
    pub fn terminal_is_empty(&self) -> bool { self.reserved.is_none() && self.response.is_none() && !self.offered && !self.replay_pending && !self.accepted && !self.settled_offered && !self.settled_replay_pending && !self.release_requested }
}

#[cfg(test)]
mod tests {
    use super::*;
    /// 🧪️ Page-token identity participates in the same funded replay and release owner.
    #[test]
    fn witness_ack_control_rejects_foreign_page_and_replays_exact_outcome() {
        let token=crate::commit_witness_delivery::WitnessPageToken{receiver:7,operation:42,generation:12,sequence:3,attempt:1};
        let key=ControlKey{receiver:7,operation:42,admission_generation:9,request_id:11,action:ControlAction::Page(token)};
        let foreign=ControlKey{action:ControlAction::Page(crate::commit_witness_delivery::WitnessPageToken{sequence:4,..token}),..key};
        let full=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:usize::MAX,maximum_depth:1,..Default::default()};
        let mut slot=ControlResponseSlot::new();assert!(matches!(slot.reserve(key,full),RetainedCloneStep::Complete(_)));
        assert!(!slot.complete(ControlResponse{key:foreign,status:ControlStatus::Ready}));
        let result=ControlResponse{key,status:ControlStatus::Ready};assert!(slot.complete(result));
        assert!(matches!(slot.mark_offered(result,full),RetainedCloneStep::Complete(_)));
        assert!(matches!(slot.replay(foreign,full),RetainedCloneStep::Progress(_)));
        assert!(matches!(slot.accept(result,full),RetainedCloneStep::Complete(_)));
        assert!(matches!(slot.mark_offered(result,full),RetainedCloneStep::Complete(_)));
        assert!(matches!(slot.request_release(result,full),RetainedCloneStep::Complete(_)));
        assert!(matches!(slot.retire(key,full),RetainedCloneStep::Complete(_)));
        assert!(slot.terminal_is_empty());
    }
    #[test]
    fn reservation_refusal_preserves_request_and_exact_owner_until_paid_close() {
        let key = ControlKey { receiver: 7, operation: 42, admission_generation: 9, request_id: 11, action: ControlAction::Poll };
        let foreign = ControlKey { admission_generation: 10, ..key };
        let mut slot = ControlResponseSlot::default();
        let empty = RetainedCloneGrant::default();
        let full = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: usize::MAX, maximum_depth: 1, ..Default::default() };
        assert!(matches!(slot.reserve(key, empty), RetainedCloneStep::Progress(_)));
        assert!(slot.terminal_is_empty());
        assert!(matches!(slot.reserve(key, full), RetainedCloneStep::Complete(_)));
        assert!(matches!(slot.reserve(foreign, full), RetainedCloneStep::Progress(_)));
        assert!(!slot.complete(ControlResponse { key: foreign, status: ControlStatus::Ready }));
        assert!(slot.complete(ControlResponse { key, status: ControlStatus::Ready }));
        assert!(matches!(slot.accept(ControlResponse { key, status: ControlStatus::Ready }, full), RetainedCloneStep::Progress(_)));
        assert!(matches!(slot.mark_offered(ControlResponse { key, status: ControlStatus::Ready }, full), RetainedCloneStep::Complete(_)));
        assert!(matches!(slot.replay(foreign, full), RetainedCloneStep::Progress(_)));
        assert!(matches!(slot.replay(key, full), RetainedCloneStep::Complete(_)));
        assert!(matches!(slot.retire(foreign, full), RetainedCloneStep::Progress(_)));
        assert!(matches!(slot.accept(ControlResponse { key, status: ControlStatus::Pending }, full), RetainedCloneStep::Progress(_)));
        assert!(matches!(slot.retire(key, empty), RetainedCloneStep::Progress(_)));
        assert_eq!(slot.pending(), Some(ControlResponse { key, status: ControlStatus::Ready }));
        assert!(matches!(slot.accept(ControlResponse { key, status: ControlStatus::Ready }, full), RetainedCloneStep::Complete(_)));
        assert!(slot.accepted());assert!(!slot.terminal_is_empty());
        assert!(slot.needs_offer());assert!(matches!(slot.mark_offered(ControlResponse { key, status: ControlStatus::Ready }, full), RetainedCloneStep::Complete(_)));assert!(slot.settled_offered());assert!(!slot.needs_offer());
        assert!(matches!(slot.replay_settled(ControlResponse { key: foreign, status: ControlStatus::Ready }, full), RetainedCloneStep::Progress(_)));assert!(matches!(slot.replay_settled(ControlResponse { key, status: ControlStatus::Ready }, full), RetainedCloneStep::Complete(_)));assert!(slot.needs_offer());
        assert!(matches!(slot.mark_offered(ControlResponse { key, status: ControlStatus::Ready }, full), RetainedCloneStep::Complete(_)));assert!(matches!(slot.request_release(ControlResponse { key, status: ControlStatus::Ready }, empty), RetainedCloneStep::Progress(_)));assert!(matches!(slot.request_release(ControlResponse { key, status: ControlStatus::Ready }, full), RetainedCloneStep::Complete(_)));
        assert!(matches!(slot.retire(key, full), RetainedCloneStep::Complete(_)));
        assert!(slot.terminal_is_empty());
    }
}
