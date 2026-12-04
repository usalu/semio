//! 🪢 Issued sparse XLSX diff row selection for native preflight.
use semio_framework_value::{RetainedAllocationEffect,RetainedCloneProgress,RetainedCloneStep,RetainedWorkOutcome,RetirementDemand,ValueError,retained_clone::{OriginalEffectReply,OriginalEffectReplyComplete,OriginalSourceTurnIssuerIdentity,RetainedCloneBinding,RetainedCloneRef,RetainedOwnedProjectionAdmission,retained_clone_grant_admits}};
/// 🧬 Selects typed authored rows and documents from the owning diff without copying them.
pub trait SparseDiffSource: Sync {
    type Modification: Sync;
    type Document: Sync;
    fn modification(&self,index:usize)->Option<&Self::Modification>;
    fn document(row:&Self::Modification)->Option<&Self::Document>;
}
use std::{mem::size_of,ptr::NonNull};

fn modification<D:SparseDiffSource>(diff:&D,index:usize)->Option<&D::Modification>{diff.modification(index)}
fn admit_projected<'r,T:Sync>(source:RetainedCloneRef<'_,T>,copied_bytes:usize,output:&mut RetainedOwnedProjectionAdmission<T>,effect:&mut RetainedAllocationEffect<'_>,reply:OriginalEffectReply<'r,RetainedCloneStep,ValueError>)->Result<OriginalEffectReplyComplete<'r,RetainedCloneStep,ValueError>,ValueError>{
    let mut recorded=None;let completed=output.admit(source,effect,OriginalEffectReply::borrow(&mut recorded)?)?;drop(completed);
    let result=recorded.ok_or_else(||ValueError::invariant("sparse diff native admission left its synchronous reply pending"))?;
    let result=match result{
        Ok(step)=>{let mut progress=step.progress();progress.copied_bytes=progress.copied_bytes.checked_add(copied_bytes).ok_or_else(||ValueError::invariant("sparse diff projection receipt overflow"))?;Ok(match step{RetainedCloneStep::Progress(_)=>RetainedCloneStep::Progress(progress),RetainedCloneStep::Complete(_)=>RetainedCloneStep::Complete(progress)})},
        Err(error)=>{let mut progress=error.retained_progress();progress.copied_bytes=progress.copied_bytes.checked_add(copied_bytes).ok_or_else(||ValueError::invariant("sparse diff projection refusal extent overflow"))?;Err(error.with_retained_progress(progress))},
    };Ok(reply.complete(result))
}
/// 🪪 Retains the exact issued diff, modification index and original Work issuer.
pub struct SparseDiffModification{source:(u64,usize,usize,usize),issuer:OriginalSourceTurnIssuerIdentity,index:usize}
impl SparseDiffModification{
    /// 📏 Quotes the fixed source witness.
    pub fn birth_demand()->RetirementDemand{RetirementDemand{copy_bytes:size_of::<Option<Self>>(),depth:1,..Default::default()}}
    /// 🎟️ Selects one actual XML-part modification without cloning its contents.
    pub fn receive<D:SparseDiffSource>(source:RetainedCloneRef<'_,D>,index:usize,output:&mut Option<Self>,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<RetainedCloneProgress>>{
        let before=effect.performed_work();let result=(||{
            if output.is_some(){return Err(ValueError::invariant("sparse diff witness output occupied"));}
            let issuer=effect.work_source_turn().ok_or_else(||ValueError::invariant("sparse diff witness requires original Source"))?.issuer();let demand=Self::birth_demand();
            if !retained_clone_grant_admits(effect.grant(),demand)||effect.remaining_work_units()?<2{return Ok(None);}
            if !effect.performed(1)?{return Ok(None);}if modification(source.get(),index).is_none(){return Err(ValueError::invariant("sparse diff modification absent"));}
            if !effect.performed(1)?{return Err(ValueError::invariant("sparse diff witness exceeded Work"));}*output=Some(Self{source:source.reference_identity(),issuer,index});
            Ok(Some(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))
        })();RetainedWorkOutcome{result,work:effect.performed_work()-before}
    }
    /// 🪪 Checks the same original Work issuer without issuing another alias.
    pub fn matches_issuer(&self,effect:&RetainedAllocationEffect<'_>)->Result<bool,ValueError>{Ok(effect.work_source_turn().ok_or_else(||ValueError::invariant("sparse diff requires original Source"))?.issuer()==self.issuer)}
    /// 📏 Quotes the real retained alias and modification pointer.
    pub fn demand<D:SparseDiffSource>(&self,source:RetainedCloneRef<'_,D>,output:&RetainedOwnedProjectionAdmission<D::Modification>)->Result<RetirementDemand,ValueError>{
        if !output.terminal_is_empty(){return Err(ValueError::invariant("sparse diff alias occupied"));}
        let mut demand=source.binding_demand(&None::<RetainedCloneBinding>)?.ok_or_else(||ValueError::invariant("sparse diff source binding occupied"))?;
        demand.copy_bytes=demand.copy_bytes.checked_add(size_of::<Option<NonNull<D::Modification>>>()).and_then(|n|n.checked_add(size_of::<RetainedCloneRef<'_,D::Modification>>())).ok_or_else(||ValueError::invariant("sparse diff projection extent overflow"))?;Ok(demand)
    }
    /// ⛽ Quotes original-source verification, indexed access and native alias admission.
    pub fn work_demand<D:SparseDiffSource>(&self,source:RetainedCloneRef<'_,D>,output:&RetainedOwnedProjectionAdmission<D::Modification>)->Result<u64,ValueError>{
        self.demand(source,output)?;source.binding_work_demand(&None::<RetainedCloneBinding>)?.checked_add(7).ok_or_else(||ValueError::invariant("sparse diff projection work overflow"))
    }
    /// 📥 Admits the selected actual diff row into the framework's retained alias owner.
    pub fn admit_into<'r,D:SparseDiffSource>(&self,source:RetainedCloneRef<'_,D>,output:&mut RetainedOwnedProjectionAdmission<D::Modification>,effect:&mut RetainedAllocationEffect<'_>,reply:OriginalEffectReply<'r,RetainedCloneStep,ValueError>)->Result<OriginalEffectReplyComplete<'r,RetainedCloneStep,ValueError>,ValueError>{
        let demand=self.demand(source,output)?;let work=self.work_demand(source,output)?;let issuer=effect.work_source_turn().ok_or_else(||ValueError::invariant("sparse diff projection requires original Source"))?.issuer();
        if effect.remaining_work_units()?<work||!retained_clone_grant_admits(effect.grant(),demand){return Ok(reply.complete(Ok(RetainedCloneStep::Progress(Default::default()))));}
        if !effect.performed(1)?{return Err(ValueError::invariant("sparse diff source check exceeded Work"));}if issuer!=self.issuer||source.reference_identity()!=self.source{return Ok(reply.complete(Err(ValueError::invariant("sparse diff original source changed"))));}
        if !effect.performed(1)?{return Err(ValueError::invariant("sparse diff row selection exceeded Work"));}if modification(source.get(),self.index).is_none(){return Ok(reply.complete(Err(ValueError::invariant("sparse diff modification changed"))));}
        if !effect.performed(5)?{return Err(ValueError::invariant("sparse diff projection exceeded Work"));}
        let selected=source.project(self.index,|diff|modification(diff,self.index).expect("checked immutable sparse diff row"));admit_projected(selected,size_of::<RetainedCloneRef<'_,D::Modification>>(),output,effect,reply)
    }
    /// 📏 Quotes the native alias of this selected row's authored XML document patch.
    pub fn document_demand<D:SparseDiffSource>(&self,source:RetainedCloneRef<'_,D>,output:&RetainedOwnedProjectionAdmission<D::Document>)->Result<RetirementDemand,ValueError>{
        if !output.terminal_is_empty(){return Err(ValueError::invariant("sparse XML diff alias occupied"));}
        let mut demand=source.binding_demand(&None::<RetainedCloneBinding>)?.ok_or_else(||ValueError::invariant("sparse XML diff source binding occupied"))?;
        demand.copy_bytes=demand.copy_bytes.checked_add(size_of::<Option<NonNull<D::Document>>>()).and_then(|n|n.checked_add(size_of::<RetainedCloneRef<'_,D::Modification>>())).and_then(|n|n.checked_add(size_of::<RetainedCloneRef<'_,D::Document>>())).ok_or_else(||ValueError::invariant("sparse XML diff projection extent overflow"))?;Ok(demand)
    }
    /// ⛽ Quotes original-source verification, row/document access and native alias admission.
    pub fn document_work_demand<D:SparseDiffSource>(&self,source:RetainedCloneRef<'_,D>,output:&RetainedOwnedProjectionAdmission<D::Document>)->Result<u64,ValueError>{
        self.document_demand(source,output)?;source.binding_work_demand(&None::<RetainedCloneBinding>)?.checked_add(13).ok_or_else(||ValueError::invariant("sparse XML diff projection work overflow"))
    }
    /// 📥 Admits the actual authored document patch without staging or committing it.
    pub fn admit_document_into<'r,D:SparseDiffSource>(&self,source:RetainedCloneRef<'_,D>,output:&mut RetainedOwnedProjectionAdmission<D::Document>,effect:&mut RetainedAllocationEffect<'_>,reply:OriginalEffectReply<'r,RetainedCloneStep,ValueError>)->Result<OriginalEffectReplyComplete<'r,RetainedCloneStep,ValueError>,ValueError>{
        let demand=self.document_demand(source,output)?;let work=self.document_work_demand(source,output)?;let issuer=effect.work_source_turn().ok_or_else(||ValueError::invariant("sparse XML diff projection requires original Source"))?.issuer();
        if effect.remaining_work_units()?<work||!retained_clone_grant_admits(effect.grant(),demand){return Ok(reply.complete(Ok(RetainedCloneStep::Progress(Default::default()))));}
        if !effect.performed(1)?{return Err(ValueError::invariant("sparse XML diff source check exceeded Work"));}if issuer!=self.issuer||source.reference_identity()!=self.source{return Ok(reply.complete(Err(ValueError::invariant("sparse XML diff original source changed"))));}
        if !effect.performed(2)?{return Err(ValueError::invariant("sparse XML diff selection exceeded Work"));}if modification(source.get(),self.index).and_then(|row|D::document(row)).is_none(){return Ok(reply.complete(Err(ValueError::invariant("sparse XML document patch absent"))));}
        if !effect.performed(10)?{return Err(ValueError::invariant("sparse XML diff projection exceeded Work"));}
        let selected=source.project(self.index,|diff|modification(diff,self.index).expect("checked immutable sparse diff row")).project(0,|row|D::document(row).expect("checked immutable sparse XML document"));admit_projected(selected,size_of::<RetainedCloneRef<'_,D::Modification>>()+size_of::<RetainedCloneRef<'_,D::Document>>(),output,effect,reply)
    }
    /// 🔁 Recovers the original pending XML document alias admission.
    pub fn recover_document_into<'r,T:Sync>(&self,output:&mut RetainedOwnedProjectionAdmission<T>,reply:OriginalEffectReply<'r,RetainedCloneStep,ValueError>)->Result<OriginalEffectReplyComplete<'r,RetainedCloneStep,ValueError>,ValueError>{output.recover_admit(reply)}
    /// 🔁 Recovers the already invoked native alias admission.
    pub fn recover_into<'r,T:Sync>(&self,output:&mut RetainedOwnedProjectionAdmission<T>,reply:OriginalEffectReply<'r,RetainedCloneStep,ValueError>)->Result<OriginalEffectReplyComplete<'r,RetainedCloneStep,ValueError>,ValueError>{output.recover_admit(reply)}
    /// ♻️ Returns the metadata witness while its separately owned alias follows native close.
    pub fn retire(output:&mut Option<Self>,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<RetainedCloneProgress>>{
        let before=effect.performed_work();let result=(||{let Some(current)=output.as_ref() else{return Ok(None);};let issuer=effect.work_source_turn().ok_or_else(||ValueError::invariant("sparse diff retirement requires original Source"))?.issuer();let demand=Self::birth_demand();
            if !retained_clone_grant_admits(effect.grant(),demand)||effect.remaining_work_units()?<2{return Ok(None);}if !effect.performed(1)?{return Ok(None);}if issuer!=current.issuer{return Err(ValueError::invariant("sparse diff retirement source changed"));}
            if !effect.performed(1)?{return Err(ValueError::invariant("sparse diff retirement exceeded Work"));}*output=None;Ok(Some(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))
        })();RetainedWorkOutcome{result,work:effect.performed_work()-before}
    }
}
