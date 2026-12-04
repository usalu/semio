//! ♻️ Original-source retirement for an array-creation preview.
use crate::OriginalWorksheetRead;
use semio_plugin::retained_command::__job::{close_original_source_effect_step,receive_original_retained_work,InteractiveJobCloseStep,OriginalSourceBinding,OriginalTurnFailure,StepContext};
use semio_framework_value::{ErasedSnapshotRetirement,RetainedCloneProgress,RetainedCloneStep,RetainedWorkOutcome,RetainedWorkPoll,RetirementDemand,ValueError};
use semio_os_kernel::os_store::snapshot_read::{artifact_retirement_admit_owned,artifact_retirement_admit_shared_lease,artifact_retirement_box_close_step,artifact_retirement_box_demands,artifact_retirement_owned_birth_demands,artifact_retirement_shared_lease_birth_demands};
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::snapshot::XlsxSnapshot;
use semio_s_artifact_stdio_xlsx_base_mutations::standards::v_ecma_376::subsets::base::schema::mutations::{create_array_formula::CreateArrayFormula,recalculation::ArrayCreationPreview};
use std::{mem::size_of,sync::Arc};

/// 📦 Owns a preview and its actual Store retirement children on the original source.
pub struct ArrayPreviewRetirement{
    binding:OriginalSourceBinding,lease:(usize,u16,u64),snapshot:usize,settled:bool,
    preview:Option<ArrayCreationPreview>,creation:Option<CreateArrayFormula>,owner:Option<Arc<XlsxSnapshot>>,
    child:Option<Box<dyn ErasedSnapshotRetirement>>,
}
impl Drop for ArrayPreviewRetirement{
    fn drop(&mut self){assert!(std::thread::panicking()||self.is_empty(),"array preview requires paid retirement");}
}
impl ArrayPreviewRetirement{
    fn matches(&self,read:&OriginalWorksheetRead,cx:&StepContext<'_>)->bool{
        self.settled&&cx.original_retirement_active()&&self.binding.matches(cx)&&read.matches_turn(cx)&&read.has_read()&&read.lease()==Some(self.lease)&&std::ptr::from_ref(read.snapshot()) as usize==self.snapshot
    }
    /// 📏 Quotes transfer of the exact preview into its resident close owner.
    pub fn receive_demand()->RetirementDemand{RetirementDemand{copy_bytes:size_of::<Option<ArrayCreationPreview>>()+size_of::<Option<Self>>()+size_of::<bool>(),depth:1,..Default::default()}}
    /// 🎟️ Captures a preview against its original Store lease even after issuer staleness.
    pub fn receive(read:&OriginalWorksheetRead,preview:&mut Option<ArrayCreationPreview>,output:&mut Option<Self>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
        cx.original_source_parent()?.validate_borrowed_context(cx)?;
        let preview_ref=preview.as_ref().ok_or_else(||ValueError::invariant("array preview absent"))?;
        if !cx.original_retirement_active()||!read.matches_turn(cx)||!read.has_read()||!preview_ref.matches_snapshot_ref(read.snapshot())||preview_ref.anchor_formula_transferred()||output.is_some(){return Err(ValueError::invariant("array preview close source changed").into());}
        let lease=read.lease().ok_or_else(||ValueError::invariant("array preview lease absent"))?;
        let demand=Self::receive_demand();if cx.retirement_should_yield()||!cx.admit_work_step(demand)?{return Ok(false);}
        let binding=OriginalSourceBinding::borrow(cx);let snapshot=std::ptr::from_ref(read.snapshot()) as usize;let grant=cx.retained_grant();
        let Some((result,work))=cx.with_original_source_effect(grant,|_,effect|->Result<RetainedCloneStep,ValueError>{
            if !effect.performed(1)?{return Ok(RetainedCloneStep::Progress(Default::default()));}
            *output=Some(Self{binding,lease,snapshot,settled:false,preview:preview.take(),creation:None,owner:None,child:None});
            Ok(RetainedCloneStep::Complete(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))
        })? else{return Ok(false);};
        receive_original_retained_work(cx,RetainedWorkOutcome{result,work})?;
        if let Some(owner)=output.as_mut(){owner.settled=true;}Ok(output.is_some())
    }
    /// 📏 Quotes the next seal, scratch release, owner transfer, or Store child step.
    pub fn demand(&self,copy:usize)->Result<RetirementDemand,ValueError>{
        if let Some(preview)=self.preview.as_ref(){
            if !preview.is_retiring(){return Ok(RetirementDemand{copy_bytes:2*size_of::<bool>(),depth:1,..Default::default()});}
            let released=preview.next_release_bytes();
            if released!=0{return Ok(RetirementDemand{copy_bytes:preview.next_release_copy_bytes(),release_bytes:released,depth:1,..Default::default()});}
            if !preview.retirement_ready(){return Ok(RetirementDemand{copy_bytes:size_of::<Option<&'static str>>(),depth:1,..Default::default()});}
            return Ok(RetirementDemand{copy_bytes:size_of::<Option<ArrayCreationPreview>>()+size_of::<Option<CreateArrayFormula>>()+size_of::<Option<Arc<XlsxSnapshot>>>(),depth:1,..Default::default()});
        }
        if let Some(child)=self.child.as_ref(){return artifact_retirement_box_demands(child,copy);}
        if self.creation.is_some(){return artifact_retirement_owned_birth_demands(&self.creation);}
        if self.owner.is_some(){return artifact_retirement_shared_lease_birth_demands(&self.owner);}
        Ok(RetirementDemand::default())
    }
    /// ♻️ Advances at most one real original-source retirement operation.
    pub fn close_step(&mut self,read:&OriginalWorksheetRead,cx:&mut StepContext<'_>)->Result<InteractiveJobCloseStep,OriginalTurnFailure>{
        cx.original_source_parent()?.validate_borrowed_context(cx)?;
        if !self.matches(read,cx){return Err(ValueError::invariant("array preview retirement source changed").into());}
        if self.is_empty(){return Ok(InteractiveJobCloseStep::Complete{progress:Default::default()});}
        let copy=cx.retained_grant().maximum_copy_bytes;let demand=self.demand(copy)?;
        close_original_source_effect_step(cx,demand,|effect|{
            if self.preview.is_some(){
                let result=(||->Result<RetainedCloneStep,ValueError>{
                    if !effect.performed(1)?{return Ok(RetainedCloneStep::Progress(Default::default()));}
                    if !self.preview.as_ref().expect("preview").is_retiring(){self.preview.as_mut().expect("preview").begin_retirement();}
                    else if demand.release_bytes!=0{
                        if self.preview.as_mut().expect("preview").release_storage(demand.release_bytes)!=demand.release_bytes{return Err(ValueError::invariant("array preview release changed"));}
                    }else if !self.preview.as_ref().expect("preview").retirement_ready(){
                        if self.preview.as_mut().expect("preview").take_retirement_diagnostic().is_none(){return Err(ValueError::invariant("array preview diagnostic missing"));}
                    }else{
                        let preview=self.preview.take().expect("checked preview");
                        match preview.into_retirement_parts(){
                            Ok((owner,creation))=>{self.owner=Some(owner);self.creation=creation;}
                            Err(preview)=>{self.preview=Some(preview);return Err(ValueError::invariant("array preview retirement changed"));}
                        }
                    }
                    Ok(RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,released_bytes:demand.release_bytes,..Default::default()}))
                })();
                return RetainedWorkPoll::Complete(RetainedWorkOutcome{result:result.map_err(Into::into),work:effect.performed_work()});
            }
            if self.child.is_some(){return artifact_retirement_box_close_step(&mut self.child,copy,effect);}
            let turn=if self.creation.is_some(){artifact_retirement_admit_owned(&mut self.creation,&mut self.child,effect)}else{artifact_retirement_admit_shared_lease(&mut self.owner,&mut self.child,effect)};
            RetainedWorkPoll::Complete(RetainedWorkOutcome{result:turn.result.map_err(Into::into),work:turn.work})
        })
    }
    /// ✅ Reports that all preview, payload and shared owners have retired.
    pub fn is_empty(&self)->bool{self.preview.is_none()&&self.creation.is_none()&&self.owner.is_none()&&self.child.is_none()}
    /// 📏 Quotes retirement of the empty resident owner.
    pub fn retirement_demand()->RetirementDemand{RetirementDemand{copy_bytes:size_of::<Option<Self>>(),depth:1,..Default::default()}}
    /// 🧹 Removes an empty owner on its original retirement source.
    pub fn retire(output:&mut Option<Self>,read:&OriginalWorksheetRead,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
        cx.original_source_parent()?.validate_borrowed_context(cx)?;
        let Some(owner)=output.as_ref() else{return Ok(true);};
        if !owner.matches(read,cx)||!owner.is_empty(){return Err(ValueError::invariant("array preview owner retirement incomplete").into());}
        let demand=Self::retirement_demand();if cx.retirement_should_yield()||!cx.admit_work_step(demand)?{return Ok(false);}
        let grant=cx.retained_grant();
        let Some((result,work))=cx.with_original_source_effect(grant,|_,effect|->Result<RetainedCloneStep,ValueError>{
            if !effect.performed(1)?{return Ok(RetainedCloneStep::Progress(Default::default()));}
            drop(output.take());Ok(RetainedCloneStep::Complete(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))
        })? else{return Ok(false);};
        receive_original_retained_work(cx,RetainedWorkOutcome{result,work})?;Ok(output.is_none())
    }
}
