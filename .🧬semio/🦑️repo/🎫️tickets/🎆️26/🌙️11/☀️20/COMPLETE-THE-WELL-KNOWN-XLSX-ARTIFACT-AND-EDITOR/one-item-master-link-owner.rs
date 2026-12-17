//! 🔗 Linear one-item link portion after an exact absent find receipt.
use super::{PaidMasterPages,one_item_master_find::OneItemMasterFind,storage_cursor::{StorageRequest,StorageTicket}};
use semio_framework_value::{RetainedAllocationEffect,RetainedCloneProgress,RetainedCloneStep,RetainedWorkOutcome,RetirementDemand,ValueError,retained_clone::retained_clone_grant_admits};
use std::{mem::size_of,num::NonZeroU32};

/// 📍 A fresh paid parent-edge observation, consumed with the link owner.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub(super) enum LinkObservation{Vacant,Linked,Conflict(NonZeroU32)}
/// 🔗 Holds the exact find ticket and private appended child until readback settles.
pub(super) struct OneItemMasterLink{ticket:StorageTicket,child:NonZeroU32,result:Option<Option<NonZeroU32>>}
impl OneItemMasterLink{
    /// 📥 Binds the exact still-held absent find receipt and its private appended child.
    pub(super) fn receive(ticket:StorageTicket,child:NonZeroU32,find:&OneItemMasterFind,out:&mut Option<Self>,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<RetainedCloneStep>{
        let before=effect.performed_work();
        let result=(||{
            if out.is_some()||!matches!(ticket.request,StorageRequest::FindOrInsert{edge:0..=15,..})||find.result(ticket)!=Some(&None){return Err(fault())}
            let d=fixed(size_of::<Option<Self>>());
            if !funded(effect,d)?{return Ok(pending())}if !effect.performed(1)?{return Err(fault())}
            *out=Some(Self{ticket,child,result:None});
            Ok(RetainedCloneStep::Complete(progress(d)))
        })();RetainedWorkOutcome{result,work:effect.performed_work()-before}
    }

    /// 🔗 Calls the native first-only link without changing the owner or its receipt.
    pub(super) fn attempt<const N:usize>(&mut self,ticket:StorageTicket,pages:&mut PaidMasterPages<N>,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<RetainedCloneStep>{
        if self.ticket!=ticket||self.result.is_some(){return RetainedWorkOutcome{result:Err(fault()),work:0}}
        let StorageRequest::FindOrInsert{parent,edge}=ticket.request else{return RetainedWorkOutcome{result:Err(fault()),work:0}};
        pages.link_once(parent,edge,self.child,effect)
    }

    /// 📬 Pays a fresh physical parent read into the exact owner's empty result slot.
    pub(super) fn read<const N:usize>(&mut self,ticket:StorageTicket,pages:&PaidMasterPages<N>,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<RetainedCloneStep>{
        if self.ticket!=ticket{return RetainedWorkOutcome{result:Err(fault()),work:0}}
        let StorageRequest::FindOrInsert{parent,edge}=ticket.request else{return RetainedWorkOutcome{result:Err(fault()),work:0}};
        pages.child_into(parent,edge,&mut self.result,effect)
    }
    /// 👁 Borrows only the most recent unacknowledged result.
    pub(super) fn result(&self,ticket:StorageTicket)->Option<&Option<NonZeroU32>>{if self.ticket==ticket{self.result.as_ref()}else{None}}

    /// ✅ Clears one paid read before any subsequent link attempt.
    pub(super) fn acknowledge_read(&mut self,ticket:StorageTicket,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<RetainedCloneStep>{
        let before=effect.performed_work();
        let result=(||{
            if self.ticket!=ticket||self.result.is_none(){return Err(fault())}
            let d=fixed(size_of::<Option<Option<NonZeroU32>>>());
            if !funded(effect,d)?{return Ok(pending())}if !effect.performed(1)?{return Err(fault())}
            self.result=None;Ok(RetainedCloneStep::Complete(progress(d)))
        })();RetainedWorkOutcome{result,work:effect.performed_work()-before}
    }

    /// 🏁 Consumes a fresh parent receipt and closes the owner before rollback or acknowledgement.
    pub(super) fn finish(out:&mut Option<Self>,ticket:StorageTicket,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<(LinkObservation,RetainedCloneProgress)>>{
        let before=effect.performed_work();
        let result=(||{
            let owner=out.as_ref().ok_or_else(fault)?;
            if owner.ticket!=ticket{return Err(fault())}
            let Some(found)=owner.result else{return Err(fault())};
            let observation=match found{None=>LinkObservation::Vacant,Some(id) if id==owner.child=>LinkObservation::Linked,Some(id)=>LinkObservation::Conflict(id)};
            let d=fixed(size_of::<Option<Self>>()+size_of::<LinkObservation>());
            if !funded(effect,d)?{return Ok(None)}if !effect.performed(1)?{return Err(fault())}
            *out=None;Ok(Some((observation,progress(d))))
        })();RetainedWorkOutcome{result,work:effect.performed_work()-before}
    }
}
fn fixed(copy_bytes:usize)->RetirementDemand{RetirementDemand{copy_bytes,depth:1,..Default::default()}}
fn funded(effect:&RetainedAllocationEffect<'_>,d:RetirementDemand)->Result<bool,ValueError>{Ok(retained_clone_grant_admits(effect.grant(),d)&&effect.remaining_work_units()?>=1)}
fn progress(d:RetirementDemand)->RetainedCloneProgress{RetainedCloneProgress{copied_items:1,copied_bytes:d.copy_bytes,..Default::default()}}
fn pending()->RetainedCloneStep{RetainedCloneStep::Progress(Default::default())}
fn fault()->ValueError{ValueError::invariant("one-item master link changed its ticket or receipt")}
