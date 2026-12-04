//! 🧭 Original-source comparison of array inverse worksheet addresses.
use super::{OriginalWorksheetRead,effect::run_work};
use semio_framework_value::{RetainedCloneProgress,RetainedCloneStep,RetainedWorkOutcome,RetainedWorkPoll,RetirementDemand,ValueError};
use semio_plugin::retained_command::__job::{InteractiveJobCloseStep,OriginalSourceBinding,OriginalTurnFailure,StepContext,close_original_source_effect_step};
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::vocabulary::revision::WorksheetChildInsertion;
use semio_s_artifact_stdio_xlsx_base_mutations::standards::v_ecma_376::subsets::base::schema::mutations::{recalculation::ArrayCreationPreview,set_array_anchor::inverse_transfer::ArrayAnchorInverseOwners};
use std::mem::size_of;

/// 🧷 Compares only the same held preview and inverse owners on their original Store source.
pub struct InverseAddressCheck{binding:OriginalSourceBinding,lease:(usize,u16,u64),root:usize,preview:usize,owners:usize,phase:u8,offset:usize,unsettled:bool}
impl InverseAddressCheck{
    /// 📏 Quotes fixed metadata installation and original-owner identities.
    pub fn birth_demand()->RetirementDemand{RetirementDemand{copy_bytes:size_of::<Option<Self>>(),depth:1,..Default::default()}}
    /// 🎟️ Binds the cursor to the original issued worksheet and held inputs.
    pub fn receive(read:&OriginalWorksheetRead,preview:&ArrayCreationPreview,owners:&ArrayAnchorInverseOwners,output:&mut Option<Self>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
        if output.is_some()||owners.inputs().is_none(){return Err(ValueError::invariant("inverse address input unavailable").into());}
        let (source,_,_)=read.scratch_issuer(cx)?;preview.inverse_source(source.get()).map_err(ValueError::invariant)?;
        let lease=source.lease_identity().ok_or_else(||ValueError::invariant("inverse address source lease missing"))?;
        let binding=OriginalSourceBinding::borrow(cx);let root=std::ptr::from_ref(source.get()) as usize;
        let demand=Self::birth_demand();let done=run_work(cx,demand,|effect|{
            let result=(||{if !effect.performed(1)?{return Ok(RetainedCloneStep::Progress(Default::default()));}
                *output=Some(Self{binding,lease,root,preview:std::ptr::from_ref(preview) as usize,owners:std::ptr::from_ref(owners) as usize,phase:0,offset:0,unsettled:true});
                Ok(RetainedCloneStep::Complete(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))})();
            RetainedWorkOutcome{result,work:effect.performed_work()}
        })?;
        if done{output.as_mut().expect("received inverse check").unsettled=false;}Ok(done)
    }
    /// 📏 Quotes one comparison or one phase transition.
    pub fn demand()->RetirementDemand{RetirementDemand{copy_bytes:size_of::<u8>()+size_of::<usize>()+2*size_of::<bool>(),depth:1,..Default::default()}}
    pub(super) fn check(&self,read:&OriginalWorksheetRead,preview:&ArrayCreationPreview,owners:&ArrayAnchorInverseOwners,cx:&StepContext<'_>)->Result<(),ValueError>{
        let (source,_,_)=read.scratch_issuer(cx)?;
        if !self.binding.matches(cx)||source.lease_identity()!=Some(self.lease)||std::ptr::from_ref(source.get()) as usize!=self.root||std::ptr::from_ref(preview) as usize!=self.preview||std::ptr::from_ref(owners) as usize!=self.owners{return Err(ValueError::invariant("inverse address original source changed"));}
        Ok(())
    }
    /// ✅ Reports only matching locations and addresses; it does not authenticate a post hash.
    pub fn complete(&self)->bool{self.phase==11&&!self.unsettled}
    /// ⏭️ Compares at most one byte, one index, or one fixed metadata transition.
    pub fn advance(&mut self,read:&OriginalWorksheetRead,preview:&ArrayCreationPreview,owners:&ArrayAnchorInverseOwners,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
        self.check(read,preview,owners,cx)?;if self.unsettled{return Err(ValueError::invariant("inverse address requires retirement after refused receipt").into());}
        if self.phase==11{return Ok(true);}
        let (original,bounds)=preview.inverse_source(read.snapshot()).map_err(ValueError::invariant)?;
        let (forward,post)=owners.inputs().ok_or_else(||ValueError::invariant("inverse address owners moved"))?;
        let demand=Self::demand();let done=run_work(cx,demand,|effect|{
            let result=(||{
                if !effect.performed(1)?{return Ok(RetainedCloneStep::Progress(Default::default()));}self.unsettled=true;
                let progress=RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()};
                (||->Result<(),ValueError>{
                    if self.phase==0{
                        let (_,_,site)=preview.revision_target(read.snapshot()).map_err(ValueError::invariant)?;
                        let position=match site{WorksheetChildInsertion::Row{row,..}=>(None,row),WorksheetChildInsertion::Cell{row,cell,..}=>(Some(row),cell)};
                        if bounds!=(forward.first_row,forward.first_col,forward.last_row,forward.last_col)||position!=(forward.row_index,forward.child_index){return Err(ValueError::invariant("inverse address physical target changed"));}
                        self.phase=1;
                    }else if self.phase==5||self.phase==9{
                        let other=if self.phase==5{&forward.worksheet.node_path}else{&post.node_path};
                        if original.node_path.len()!=other.len(){return Err(ValueError::invariant("inverse worksheet path changed"));}
                        if self.offset==other.len(){self.phase+=1;self.offset=0;}else{if original.node_path[self.offset]!=other[self.offset]{return Err(ValueError::invariant("inverse worksheet path changed"));}self.offset+=1;}
                    }else{
                        let (left,right)=match self.phase{
                            1=>(original.part_path.as_bytes(),forward.worksheet.part_path.as_bytes()),2=>(original.namespace_uri.as_bytes(),forward.worksheet.namespace_uri.as_bytes()),3=>(original.local_name.as_bytes(),forward.worksheet.local_name.as_bytes()),4=>(original.revision.as_bytes(),forward.worksheet.revision.as_bytes()),
                            6=>(original.part_path.as_bytes(),post.part_path.as_bytes()),7=>(original.namespace_uri.as_bytes(),post.namespace_uri.as_bytes()),8=>(original.local_name.as_bytes(),post.local_name.as_bytes()),10=>(forward.result_revision.as_bytes(),post.revision.as_bytes()),_=>return Err(ValueError::invariant("inverse address phase invalid"))};
                        if left.len()!=right.len(){return Err(ValueError::invariant("inverse worksheet address changed"));}
                        if self.offset==left.len(){self.phase+=1;self.offset=0;}else{if left[self.offset]!=right[self.offset]{return Err(ValueError::invariant("inverse worksheet address changed"));}self.offset+=1;}
                    }
                    Ok(())
                })().map_err(|error|error.with_retained_progress(progress))?;
                Ok(RetainedCloneStep::Complete(progress))
            })();RetainedWorkOutcome{result,work:effect.performed_work()}
        })?;
        if done{self.unsettled=false;}Ok(self.complete())
    }
    /// ♻️ Returns the fixed cursor only under the same original retirement source.
    pub fn close(owner:&mut Option<Self>,read:&OriginalWorksheetRead,cx:&mut StepContext<'_>)->Result<InteractiveJobCloseStep,OriginalTurnFailure>{
        let Some(current)=owner.as_ref() else{return Ok(InteractiveJobCloseStep::Complete{progress:Default::default()});};
        let (source,_,_)=read.scratch_issuer(cx)?;
        if !cx.original_retirement_active()||!current.binding.matches(cx)||source.lease_identity()!=Some(current.lease)||std::ptr::from_ref(source.get()) as usize!=current.root{return Err(ValueError::invariant("inverse address retirement source changed").into());}
        let demand=Self::birth_demand();close_original_source_effect_step(cx,demand,|effect|{
            let before=effect.performed_work();let result:Result<RetainedCloneStep,ValueError>=(||{if !effect.performed(1)?{return Ok(RetainedCloneStep::Progress(Default::default()));}*owner=None;Ok(RetainedCloneStep::Complete(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))})();
            RetainedWorkPoll::Complete(RetainedWorkOutcome{result,work:effect.performed_work()-before})
        })
    }
}
