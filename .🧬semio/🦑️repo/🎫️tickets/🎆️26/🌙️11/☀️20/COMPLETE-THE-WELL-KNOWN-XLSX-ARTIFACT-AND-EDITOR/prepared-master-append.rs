//! 🌱 Separates actor preparation, actual paged append and paid observation.
use semio_framework_value::{RetainedAllocationEffect,RetainedCloneProgress,RetainedCloneStep,RetainedWorkOutcome,RetirementDemand,ValueError,retained_clone::retained_clone_grant_admits};
use std::mem::size_of;

/// 🌱 Owns one exact donor and the pre-append length under exclusive arena custody.
pub(super) struct PreparedMasterAppend{expected:usize,donor:Option<MasterNode>,observed:bool}
impl PreparedMasterAppend{
    /// 📥 Pays the prepared fixed owner before any native page mutation.
    pub(super) fn receive<const N:usize>(pages:&PaidMasterPages<N>,out:&mut Option<Self>,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<RetainedCloneStep>{
        let before=effect.performed_work();
        let result=(||{
            if out.is_some(){return Err(fault())}
            let d=RetirementDemand{copy_bytes:size_of::<Option<Self>>(),depth:1,..Default::default()};
            if !retained_clone_grant_admits(effect.grant(),d)||effect.remaining_work_units()?<1{return Ok(pending())}
            if !effect.performed(1)?{return Err(fault())}
            let expected=pages.len();
            if expected>=N||u32::try_from(expected).is_err(){return Err(fault().with_retained_progress(progress(d)))}
            *out=Some(Self{expected,donor:Some(MasterNode::default()),observed:false});
            Ok(RetainedCloneStep::Complete(progress(d)))
        })();RetainedWorkOutcome{result,work:effect.performed_work()-before}
    }
    /// 📦 Calls only the native paid append; the donated slot itself records completion.
    pub(super) fn append<const N:usize>(&mut self,pages:&mut PaidMasterPages<N>,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<RetainedCloneStep>{
        pages.append(&mut self.donor,effect)
    }
    /// ✅ Pays the subsequent observation and returns the original appended index.
    pub(super) fn observe<const N:usize>(&mut self,pages:&PaidMasterPages<N>,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<(u32,RetainedCloneProgress)>>{
        let before=effect.performed_work();
        let result=(||{
            if self.observed{return Err(fault())}
            let d=RetirementDemand{copy_bytes:size_of::<bool>()+size_of::<u32>(),depth:1,..Default::default()};
            if !retained_clone_grant_admits(effect.grant(),d)||effect.remaining_work_units()?<1{return Ok(None)}
            if !effect.performed(1)?{return Err(fault())}
            if self.donor.is_some()||pages.len()!=self.expected.checked_add(1).ok_or_else(fault)?{return Err(fault().with_retained_progress(progress(d)))}
            let id=u32::try_from(self.expected).map_err(|_|fault().with_retained_progress(progress(d)))?;
            self.observed=true;Ok(Some((id,progress(d))))
        })();RetainedWorkOutcome{result,work:effect.performed_work()-before}
    }
    /// ♻️ Returns the fixed preparation after the caller settled or canceled its append.
    pub(super) fn close(out:&mut Option<Self>,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<RetainedCloneStep>{
        let before=effect.performed_work();
        let result=(||{
            let Some(owner)=out.as_ref()else{return Ok(RetainedCloneStep::Complete(Default::default()))};
            if owner.donor.is_none()&&!owner.observed{return Err(fault())}
            let d=RetirementDemand{copy_bytes:size_of::<Option<Self>>(),depth:1,..Default::default()};
            if !retained_clone_grant_admits(effect.grant(),d)||effect.remaining_work_units()?<1{return Ok(pending())}
            if !effect.performed(1)?{return Err(fault())}
            *out=None;Ok(RetainedCloneStep::Complete(progress(d)))
        })();RetainedWorkOutcome{result,work:effect.performed_work()-before}
    }
}
fn progress(d:RetirementDemand)->RetainedCloneProgress{RetainedCloneProgress{copied_items:1,copied_bytes:d.copy_bytes,..Default::default()}}
fn pending()->RetainedCloneStep{RetainedCloneStep::Progress(Default::default())}
fn fault()->ValueError{ValueError::invariant("prepared master append changed its exclusive arena")}
