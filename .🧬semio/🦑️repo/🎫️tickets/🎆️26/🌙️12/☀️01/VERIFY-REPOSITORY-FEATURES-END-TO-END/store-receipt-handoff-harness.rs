#![allow(dead_code, private_interfaces)]
use std::mem::size_of;
#[derive(Clone, Debug, PartialEq, Eq)] struct DurableOwnedGroupJournalReceiptV1 { anchor_sha256:String, decision_sha256:String, transaction_id:u64, segment_index:u64 }
struct DurableOwnedGroupJournalReceiptHandoffV1 { receipt:DurableOwnedGroupJournalReceiptV1, identity:u64 }
#[derive(Clone, Copy, PartialEq, Eq, Debug)] enum DurableOwnedThreeStoreCommitPhaseV1 { AwaitingAck, ClosingJournal }
struct Decision { anchor_sha256:String,decision_sha256:String }
#[derive(Debug)] struct ValueError(&'static str);
impl ValueError { fn invariant(message:&'static str)->Self { Self(message) } }
mod semio_framework_value {
    use super::ValueError;
    #[derive(Clone, Copy, Default)] pub struct RetirementDemand { pub copy_bytes:usize,pub depth:usize }
    #[derive(Clone, Copy, Default)] pub struct RetainedCloneGrant { pub maximum_items:usize,pub maximum_copy_bytes:usize,pub maximum_depth:usize }
    #[derive(Default, Debug)] pub struct RetainedCloneProgress { pub copied_items:usize,pub copied_bytes:usize }
    pub mod retained_clone { use super::{RetainedCloneGrant,RetirementDemand}; pub fn retained_clone_grant_admits(grant:RetainedCloneGrant,demand:RetirementDemand)->bool { grant.maximum_items>=1 && grant.maximum_copy_bytes>=demand.copy_bytes && grant.maximum_depth>=demand.depth } }
    pub struct RetainedAllocationEffect<'a> { pub grant:RetainedCloneGrant,pub remaining:u64,pub performed:u64,pub marker:std::marker::PhantomData<&'a ()> }
    impl RetainedAllocationEffect<'_> { pub fn grant(&self)->RetainedCloneGrant { self.grant } pub fn remaining_work_units(&self)->Result<u64,ValueError> { Ok(self.remaining) } pub fn performed(&mut self, work:u64)->Result<bool,ValueError> { if self.remaining<work {return Ok(false)} self.remaining-=work;self.performed+=work;Ok(true) } }
}
static NEXT_RECEIPT_HANDOFF:std::sync::atomic::AtomicU64=std::sync::atomic::AtomicU64::new(1);
struct Coordinator { phase:DurableOwnedThreeStoreCommitPhaseV1, receipt:Option<DurableOwnedGroupJournalReceiptV1>,receipt_handoff:Option<u64>,decision:Option<Decision> }
impl Coordinator { /* METHODS */ }
#[cfg(test)] mod tests {
    use super::*; use semio_framework_value::{RetainedAllocationEffect,RetainedCloneGrant};
    fn effect(copy:usize, work:u64)->RetainedAllocationEffect<'static> { RetainedAllocationEffect { grant:RetainedCloneGrant { maximum_items:1,maximum_copy_bytes:copy,maximum_depth:1 },remaining:work,performed:0,marker:std::marker::PhantomData } }
    fn coordinator() -> Coordinator { Coordinator { phase:DurableOwnedThreeStoreCommitPhaseV1::AwaitingAck,receipt:Some(DurableOwnedGroupJournalReceiptV1 {anchor_sha256:"anchor".into(),decision_sha256:"decision".into(),transaction_id:1,segment_index:2}),receipt_handoff:None,decision:Some(Decision {anchor_sha256:"anchor".into(),decision_sha256:"decision".into()}) } }
    #[test] fn paid_handoff_authenticates_source_and_preserves_receipt() {
        let mut source=coordinator(); let mut foreign=coordinator(); let receipt=source.receipt.as_ref().unwrap(); let pointers=(receipt.anchor_sha256.as_ptr(),receipt.decision_sha256.as_ptr());
        let demand=Coordinator::acknowledgement_receipt_handoff_demand(); let mut handoff=None;
        let mut short=effect(demand.copy_bytes,1); assert!(source.take_acknowledgement_receipt_into(&mut handoff,&mut short).unwrap().is_none()); assert!(handoff.is_none()&&source.receipt.is_some());
        let mut short=effect(demand.copy_bytes-1,2); assert!(source.take_acknowledgement_receipt_into(&mut handoff,&mut short).unwrap().is_none());
        let mut full=effect(demand.copy_bytes,2); assert!(source.take_acknowledgement_receipt_into(&mut handoff,&mut full).unwrap().is_some()); assert_eq!(full.performed,2); assert!(source.receipt.is_none());
        assert!(!source.acknowledge(&handoff.as_ref().unwrap().receipt));
        let ack=Coordinator::acknowledgement_handoff_demand(); let mut output=None; let mut attempt=effect(ack.copy_bytes,1);
        assert!(foreign.acknowledge_handoff_into(&mut handoff,&mut output,&mut attempt).is_err()); assert_eq!(attempt.performed,0); assert!(handoff.is_some()&&output.is_none());
        let mut short=effect(ack.copy_bytes-1,1); assert!(source.acknowledge_handoff_into(&mut handoff,&mut output,&mut short).unwrap().is_none()); assert!(handoff.is_some()&&output.is_none());
        let mut zero=effect(ack.copy_bytes,0); assert!(source.acknowledge_handoff_into(&mut handoff,&mut output,&mut zero).unwrap().is_none()); assert!(handoff.is_some()&&output.is_none());
        let mut paid=effect(ack.copy_bytes,1); assert!(source.acknowledge_handoff_into(&mut handoff,&mut output,&mut paid).unwrap().is_some()); assert!(handoff.is_none()); let receipt=output.unwrap(); assert_eq!((receipt.anchor_sha256.as_ptr(),receipt.decision_sha256.as_ptr()),pointers); assert_eq!(source.phase,DurableOwnedThreeStoreCommitPhaseV1::ClosingJournal); assert!(source.receipt_handoff.is_some());
    }
}
