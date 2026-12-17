//! 🔎 One-item exact-ticket find slice for a private master arena.
use super::{PaidMasterPages,storage_cursor::{StorageRequest,StorageTicket}};
use semio_framework_value::{RetainedAllocationEffect,RetainedCloneProgress,RetainedCloneStep,RetainedWorkOutcome,RetirementDemand,ValueError,retained_clone::retained_clone_grant_admits};
use std::{mem::size_of,num::NonZeroU32};

/// 🔎 Holds one paid child read and its exact original directory ticket.
pub(super) struct OneItemMasterFind{ticket:StorageTicket,result:Option<Option<NonZeroU32>>,acknowledged:bool}
impl OneItemMasterFind{
    /// 📥 Pins the original ticket in a separately funded fixed slot.
    pub(super) fn receive(ticket:StorageTicket,out:&mut Option<Self>,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<RetainedCloneStep>{
        let before=effect.performed_work();
        let result=(||{
            if out.is_some()||!matches!(ticket.request,StorageRequest::FindOrInsert{edge:0..=15,..}|StorageRequest::ReadChild{edge:0..=15,..}){return Err(fault())}
            let d=fixed(size_of::<Option<Self>>());
            if !funded(effect,d)?{return Ok(pending())}if !effect.performed(1)?{return Err(fault())}
            *out=Some(Self{ticket,result:None,acknowledged:false});Ok(RetainedCloneStep::Complete(progress(d)))
        })();RetainedWorkOutcome{result,work:effect.performed_work()-before}
    }

    /// 📬 Pays only the native page read and deposits its result directly in the pinned slot.
    pub(super) fn advance<const N:usize>(&mut self,ticket:StorageTicket,pages:&PaidMasterPages<N>,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<RetainedCloneStep>{
        if self.ticket!=ticket||self.acknowledged{return RetainedWorkOutcome{result:Err(fault()),work:0}}
        if self.result.is_some(){return RetainedWorkOutcome{result:Ok(RetainedCloneStep::Complete(Default::default())),work:0}}
        let (parent,edge)=match ticket.request{StorageRequest::FindOrInsert{parent,edge}|StorageRequest::ReadChild{parent,edge}=>(parent,edge),_=>return RetainedWorkOutcome{result:Err(fault()),work:0}};
        pages.child_into(parent,edge,&mut self.result,effect)
    }

    /// 👁 Borrows only the exact ticket's unacknowledged child receipt.
    pub(super) fn result(&self,ticket:StorageTicket)->Option<&Option<NonZeroU32>>{
        if self.ticket==ticket&&!self.acknowledged{self.result.as_ref()}else{None}
    }

    /// ✅ Pays the original receipt closure exactly once.
    pub(super) fn acknowledge(&mut self,ticket:StorageTicket,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<RetainedCloneStep>{
        let before=effect.performed_work();
        let result=(||{
            if self.ticket!=ticket{return Err(fault())}
            if self.acknowledged{return Ok(RetainedCloneStep::Complete(Default::default()))}
            if self.result.is_none(){return Err(fault())}
            let d=fixed(size_of::<Option<Option<NonZeroU32>>>()+size_of::<bool>());
            if !funded(effect,d)?{return Ok(pending())}if !effect.performed(1)?{return Err(fault())}
            self.result=None;self.acknowledged=true;Ok(RetainedCloneStep::Complete(progress(d)))
        })();RetainedWorkOutcome{result,work:effect.performed_work()-before}
    }
    /// ♻️ Returns the fixed owner only after its receipt is acknowledged.
    pub(super) fn close(out:&mut Option<Self>,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<RetainedCloneStep>{
        let before=effect.performed_work();
        let result=(||{
            let Some(owner)=out.as_ref()else{return Ok(RetainedCloneStep::Complete(Default::default()))};
            if !owner.acknowledged||owner.result.is_some(){return Err(fault())}
            let d=fixed(size_of::<Option<Self>>());
            if !funded(effect,d)?{return Ok(pending())}if !effect.performed(1)?{return Err(fault())}
            *out=None;Ok(RetainedCloneStep::Complete(progress(d)))
        })();RetainedWorkOutcome{result,work:effect.performed_work()-before}
    }
}
fn fixed(copy_bytes:usize)->RetirementDemand{RetirementDemand{copy_bytes,depth:1,..Default::default()}}
fn funded(effect:&RetainedAllocationEffect<'_>,d:RetirementDemand)->Result<bool,ValueError>{Ok(retained_clone_grant_admits(effect.grant(),d)&&effect.remaining_work_units()?>=1)}
fn progress(d:RetirementDemand)->RetainedCloneProgress{RetainedCloneProgress{copied_items:1,copied_bytes:d.copy_bytes,..Default::default()}}
fn pending()->RetainedCloneStep{RetainedCloneStep::Progress(Default::default())}
fn fault()->ValueError{ValueError::invariant("one-item master find changed its ticket or receipt")}
