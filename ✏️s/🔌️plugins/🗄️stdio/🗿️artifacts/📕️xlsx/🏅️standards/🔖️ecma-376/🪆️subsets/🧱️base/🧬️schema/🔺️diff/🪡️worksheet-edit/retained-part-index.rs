//! 🧭 Original retained indexed part selection.
use semio_framework_value::{RetainedAllocationEffect,RetainedCloneProgress,RetainedCloneStep,RetainedWorkOutcome,RetirementDemand,ValueError,retained_clone::{OriginalEffectReply,OriginalEffectReplyComplete,OriginalSourceTurnIssuerIdentity,RetainedCloneBinding,RetainedCloneRef,RetainedOwnedProjectionAdmission,retained_clone_grant_admits}};
use std::{mem::size_of,ptr::NonNull};

/// 🧭 Binds one runtime index to the exact issued XML part vector.
pub struct RetainedXmlPartIndex{source:(u64,usize,usize,usize),issuer:OriginalSourceTurnIssuerIdentity,index:usize}
impl RetainedXmlPartIndex{
    /// 📏 Quotes the resident index and its original-source identity.
    pub fn birth_demand()->RetirementDemand{RetirementDemand{copy_bytes:size_of::<Option<Self>>(),depth:1,..Default::default()}}
    /// 🎟️ Captures an existing original index without copying its part.
    pub fn receive<T:Sync>(source:RetainedCloneRef<'_,Vec<T>>,index:usize,output:&mut Option<Self>,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<RetainedCloneProgress>>{
        let before=effect.performed_work();let result=(||{
            if output.is_some(){return Err(ValueError::invariant("XML part index output occupied"));}
            let issuer=effect.work_source_turn().ok_or_else(||ValueError::invariant("XML part index lacks original Source"))?.issuer();
            let demand=Self::birth_demand();if !retained_clone_grant_admits(effect.grant(),demand)||effect.remaining_work_units()?<2{return Ok(None);}
            if !effect.performed(1)?{return Ok(None);}
            if source.get().get(index).is_none(){return Err(ValueError::invariant("XML part index is outside its original vector"));}
            if !effect.performed(1)?{return Ok(None);}
            *output=Some(Self{source:source.reference_identity(),issuer,index});
            Ok(Some(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))
        })();RetainedWorkOutcome{result,work:effect.performed_work()-before}
    }
    /// 📏 Quotes the actual source alias and selected part pointer.
    pub fn demand<T:Sync>(&self,source:RetainedCloneRef<'_,Vec<T>>,output:&RetainedOwnedProjectionAdmission<T>)->Result<RetirementDemand,ValueError>{
        if !output.terminal_is_empty(){return Err(ValueError::invariant("XML part projection output occupied"));}
        let mut demand=source.binding_demand(&None::<RetainedCloneBinding>)?.ok_or_else(||ValueError::invariant("XML part projection binding occupied"))?;
        demand.copy_bytes=demand.copy_bytes.checked_add(size_of::<Option<NonNull<T>>>()).ok_or_else(||ValueError::invariant("XML part projection extent overflow"))?;Ok(demand)
    }
    /// ⛽ Quotes original source verification, indexed access and alias admission.
    pub fn work_demand<T:Sync>(&self,source:RetainedCloneRef<'_,Vec<T>>,output:&RetainedOwnedProjectionAdmission<T>)->Result<u64,ValueError>{
        self.demand(source,output)?;source.binding_work_demand(&None::<RetainedCloneBinding>)?.checked_add(2).ok_or_else(||ValueError::invariant("XML part projection work overflow"))
    }
    /// 📥 Admits the selected part directly into its genuine retained-alias owner.
    pub fn admit_into<'r,T:Sync>(&self,source:RetainedCloneRef<'_,Vec<T>>,output:&mut RetainedOwnedProjectionAdmission<T>,effect:&mut RetainedAllocationEffect<'_>,reply:OriginalEffectReply<'r,RetainedCloneStep,ValueError>)->Result<OriginalEffectReplyComplete<'r,RetainedCloneStep,ValueError>,ValueError>{
        let demand=self.demand(source,output)?;let work=self.work_demand(source,output)?;
        let issuer=effect.work_source_turn().ok_or_else(||ValueError::invariant("XML part projection lacks original Source"))?.issuer();
        if effect.remaining_work_units()?<work||!retained_clone_grant_admits(effect.grant(),demand){return Ok(reply.complete(Ok(RetainedCloneStep::Progress(Default::default()))));}
        if !effect.performed(1)?{return Err(ValueError::invariant("XML part source check exceeded work"));}
        if issuer!=self.issuer||source.reference_identity()!=self.source{return Ok(reply.complete(Err(ValueError::invariant("XML part original source changed"))));}
        if !effect.performed(1)?{return Err(ValueError::invariant("XML part selection exceeded work"));}
        if source.get().get(self.index).is_none(){return Ok(reply.complete(Err(ValueError::invariant("XML part original index changed"))));}
        let part=source.project(self.index,|parts|&parts[self.index]);output.admit(part,effect,reply)
    }
    /// 🔁 Recovers the already invoked native alias admission without repeating its getter.
    pub fn recover_into<'r,T:Sync>(&self,output:&mut RetainedOwnedProjectionAdmission<T>,reply:OriginalEffectReply<'r,RetainedCloneStep,ValueError>)->Result<OriginalEffectReplyComplete<'r,RetainedCloneStep,ValueError>,ValueError>{output.recover_admit(reply)}
    /// ♻️ Returns the metadata frame; admitted aliases close independently on their original source.
    pub fn retire(output:&mut Option<Self>,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<RetainedCloneProgress>>{
        let before=effect.performed_work();let result=(||{
            let Some(frame)=output.as_ref() else{return Ok(None);};let demand=Self::birth_demand();
            let issuer=effect.work_source_turn().ok_or_else(||ValueError::invariant("XML part retirement lacks original Source"))?.issuer();
            if !retained_clone_grant_admits(effect.grant(),demand)||effect.remaining_work_units()?<2{return Ok(None);}
            if !effect.performed(1)?{return Ok(None);}if issuer!=frame.issuer{return Err(ValueError::invariant("XML part retirement source changed"));}
            if !effect.performed(1)?{return Ok(None);}*output=None;
            Ok(Some(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))
        })();RetainedWorkOutcome{result,work:effect.performed_work()-before}
    }
}
