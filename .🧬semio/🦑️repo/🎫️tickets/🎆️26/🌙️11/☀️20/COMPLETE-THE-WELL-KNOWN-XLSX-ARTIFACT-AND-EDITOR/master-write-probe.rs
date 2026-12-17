//! 🔎 Paid readback of an interrupted first-master or child-link write.
use semio_framework_value::{RetainedAllocationEffect,RetainedCloneProgress,RetainedCloneStep,RetainedWorkOutcome,RetirementDemand,ValueError,retained_clone::retained_clone_grant_admits};
use std::mem::size_of;
use std::num::NonZeroU32;

/// 🧾 One caller-bound original write intent under an exclusive arena.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub(super) enum MasterWriteIntent{Link{parent:u32,edge:usize,child:NonZeroU32},Record{node:u32,master:Master}}
/// 📍 Physical state observed by one completed paid read.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub(super) enum MasterWriteObservation{Vacant,Linked,Conflict(NonZeroU32),Recorded(Master)}

/// 🔎 Holds one direct native read result until the original caller settles it.
pub(super) struct MasterWriteProbe{
    intent:MasterWriteIntent,
    child:Option<Option<NonZeroU32>>,
    master:Option<Option<Master>>,
}
impl MasterWriteProbe{
    /// 📥 Pays the fixed original intent and empty result slots.
    pub(super) fn receive(intent:MasterWriteIntent,out:&mut Option<Self>,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<RetainedCloneStep>{
        let before=effect.performed_work();
        let result=(||{
            if out.is_some(){return Err(fault())}
            if matches!(intent,MasterWriteIntent::Link{edge,..} if edge>=16){return Err(fault())}
            let d=fixed(size_of::<Option<Self>>());
            if !funded(effect,d)?{return Ok(pending())}
            if !effect.performed(1)?{return Err(fault())}
            *out=Some(Self{intent,child:None,master:None});
            Ok(RetainedCloneStep::Complete(progress(d)))
        })();RetainedWorkOutcome{result,work:effect.performed_work()-before}
    }

    /// 📬 Pays the original indexed page read and deposits one result into the owned slot.
    pub(super) fn read<const N:usize>(&mut self,pages:&PaidMasterPages<N>,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<RetainedCloneStep>{
        match self.intent{
            MasterWriteIntent::Link{parent,edge,..}=>pages.child_into(parent,edge,&mut self.child,effect),
            MasterWriteIntent::Record{node,..}=>pages.master_into(node,&mut self.master,effect),
        }
    }

    /// ✅ Pays the result-slot transfer; the observation is valid only until the next arena write.
    pub(super) fn settle(&mut self,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<(MasterWriteObservation,RetainedCloneProgress)>>{
        let before=effect.performed_work();
        let result=(||{
            let d=fixed(size_of::<Option<Option<Master>>>()+size_of::<Option<Option<NonZeroU32>>>()+size_of::<MasterWriteObservation>());
            if !funded(effect,d)?{return Ok(None)}
            let observation=match self.intent{
                MasterWriteIntent::Link{child,..}=>match self.child{
                    None=>return Ok(None),Some(None)=>MasterWriteObservation::Vacant,
                    Some(Some(found)) if found==child=>MasterWriteObservation::Linked,
                    Some(Some(found))=>MasterWriteObservation::Conflict(found),
                },
                MasterWriteIntent::Record{..}=>match self.master{
                    None=>return Ok(None),Some(None)=>MasterWriteObservation::Vacant,
                    Some(Some(found))=>MasterWriteObservation::Recorded(found),
                },
            };
            if !effect.performed(1)?{return Err(fault())}
            self.child=None;self.master=None;
            Ok(Some((observation,progress(d))))
        })();RetainedWorkOutcome{result,work:effect.performed_work()-before}
    }

    /// ♻️ Returns the probe only when no paid result remains unsettled.
    pub(super) fn close(out:&mut Option<Self>,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<RetainedCloneStep>{
        let before=effect.performed_work();
        let result=(||{
            let Some(owner)=out.as_ref()else{return Ok(RetainedCloneStep::Complete(Default::default()))};
            if owner.child.is_some()||owner.master.is_some(){return Err(fault())}
            let d=fixed(size_of::<Option<Self>>());
            if !funded(effect,d)?{return Ok(pending())}
            if !effect.performed(1)?{return Err(fault())}
            *out=None;Ok(RetainedCloneStep::Complete(progress(d)))
        })();RetainedWorkOutcome{result,work:effect.performed_work()-before}
    }
}
fn fixed(copy_bytes:usize)->RetirementDemand{RetirementDemand{copy_bytes,depth:1,..Default::default()}}
fn funded(effect:&RetainedAllocationEffect<'_>,d:RetirementDemand)->Result<bool,ValueError>{Ok(retained_clone_grant_admits(effect.grant(),d)&&effect.remaining_work_units()?>=1)}
fn progress(d:RetirementDemand)->RetainedCloneProgress{RetainedCloneProgress{copied_items:1,copied_bytes:d.copy_bytes,..Default::default()}}
fn pending()->RetainedCloneStep{RetainedCloneStep::Progress(Default::default())}
fn fault()->ValueError{ValueError::invariant("master write probe changed its exclusive intent")}
