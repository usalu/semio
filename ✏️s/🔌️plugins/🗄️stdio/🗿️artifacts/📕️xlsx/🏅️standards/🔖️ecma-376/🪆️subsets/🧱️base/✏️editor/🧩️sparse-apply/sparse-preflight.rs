//! 🪢 Original worksheet source admission for sparse retained preflight.
use semio_s_artifact_stdio_xlsx_base_worksheet_edit::sparse_swap::{project_worksheet_parent,worksheet_parent_demand,worksheet_parent_work_demand,WorksheetChildrenTarget};
use semio_framework_value::{OriginalRetirementFailure,RetainedAllocationEffect,RetainedCloneProgress,RetainedCloneStep,RetainedWorkOutcome,RetirementDemand,ValueError,retained_clone::{OriginalEffectAuthority,OriginalEffectReply,OriginalEffectReplyComplete,RetainedCloneRef,RetainedCloneSelection,RetainedOwnedProjectionAdmission,retained_clone_grant_admits}};
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::{diff::retained_parts::{RetainedXmlCaptureProducer,RetainedXmlChildrenClone,RetainedXmlChildrenSource},snapshot::XlsxSnapshot,vocabulary::revision::XmlNode};

/// 📏 Quotes the borrowed worksheet parent and actual XML child-source witness.
pub fn children_source_demand()->Result<RetirementDemand,ValueError>{
    let mut demand=RetainedXmlChildrenSource::birth_demand();
    demand.copy_bytes=demand.copy_bytes.checked_add(worksheet_parent_demand().copy_bytes).ok_or_else(||ValueError::invariant("worksheet children source extent overflow"))?;
    demand.depth=demand.depth.max(worksheet_parent_demand().depth);Ok(demand)
}
/// ⛽ Quotes parent projection and native child-source placement.
pub fn children_source_work_demand()->u64{worksheet_parent_work_demand()+2}
/// 🎟️ Binds the native XML child-source witness to the issued worksheet snapshot.
pub fn receive_children_source(original:RetainedCloneRef<'_,XlsxSnapshot>,target:WorksheetChildrenTarget,output:&mut Option<RetainedXmlChildrenSource>,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<RetainedCloneProgress>>{
    let before=effect.performed_work();let result=(||{
        if output.is_some(){return Err(ValueError::invariant("worksheet children source output occupied"));}
        let demand=children_source_demand()?;if !retained_clone_grant_admits(effect.grant(),demand)||effect.remaining_work_units()?<children_source_work_demand(){return Ok(None);}
        let Some(parent)=project_worksheet_parent(original,target,effect).result? else{return Ok(None);};
        let Some(mut progress)=RetainedXmlChildrenSource::receive(parent,output,effect).result? else{return Ok(None);};
        progress.copied_bytes=progress.copied_bytes.checked_add(worksheet_parent_demand().copy_bytes).ok_or_else(||ValueError::invariant("worksheet children source receipt overflow"))?;Ok(Some(progress))
    })();RetainedWorkOutcome{result,work:effect.performed_work()-before}
}

/// 📏 Quotes the projected parent and native clone-owner birth.
pub fn children_clone_demand()->Result<RetirementDemand,ValueError>{
    let mut demand=RetainedXmlChildrenClone::birth_demand();
    demand.copy_bytes=demand.copy_bytes.checked_add(worksheet_parent_demand().copy_bytes).ok_or_else(||ValueError::invariant("worksheet children clone extent overflow"))?;
    demand.depth=demand.depth.max(worksheet_parent_demand().depth);Ok(demand)
}
/// ⛽ Quotes original parent projection and native clone-owner birth work.
pub fn children_clone_work_demand()->Result<u64,ValueError>{worksheet_parent_work_demand().checked_add(RetainedXmlChildrenClone::birth_work()?).ok_or_else(||ValueError::invariant("worksheet children clone work overflow"))}
/// 🌱 Starts the native clone only from the admitted original worksheet child alias.
pub fn receive_children_clone(original:RetainedCloneRef<'_,XlsxSnapshot>,target:WorksheetChildrenTarget,source:&mut Option<RetainedOwnedProjectionAdmission<Vec<XmlNode>>>,output:&mut Option<RetainedXmlChildrenClone>,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<RetainedCloneProgress>>{
    let before=effect.performed_work();let result=(||{
        if output.is_some()||source.is_none(){return Err(ValueError::invariant("worksheet children clone inputs unavailable"));}
        let demand=children_clone_demand()?;if !retained_clone_grant_admits(effect.grant(),demand)||effect.remaining_work_units()?<children_clone_work_demand()?{return Ok(None);}
        let Some(parent)=project_worksheet_parent(original,target,effect).result? else{return Ok(None);};
        let Some(mut progress)=RetainedXmlChildrenClone::receive(parent,source,output,effect).result? else{return Ok(None);};
        progress.copied_bytes=progress.copied_bytes.checked_add(worksheet_parent_demand().copy_bytes).ok_or_else(||ValueError::invariant("worksheet children clone receipt overflow"))?;Ok(Some(progress))
    })();RetainedWorkOutcome{result,work:effect.performed_work()-before}
}

/// 🧬 Keeps the native clone resident across original preflight turns.
#[derive(Default)]
pub struct WorksheetChildrenCloneStage{clone:Option<RetainedXmlChildrenClone>}
impl WorksheetChildrenCloneStage{
    /// 🌱 Creates the native child cursor directly in this resident stage.
    pub fn receive(&mut self,original:RetainedCloneRef<'_,XlsxSnapshot>,target:WorksheetChildrenTarget,source:&mut Option<RetainedOwnedProjectionAdmission<Vec<XmlNode>>>,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<RetainedCloneProgress>>{receive_children_clone(original,target,source,&mut self.clone,effect)}
    /// 📏 Quotes the current native cursor selection without advancing it.
    pub fn selection(&self,body:usize,maximum:u64)->Result<RetainedCloneSelection,ValueError>{self.clone.as_ref().ok_or_else(||ValueError::invariant("worksheet children clone absent"))?.selection(body,maximum)}
    /// ⏭️ Lends the caller's original reply to the native cursor or its recovery.
    pub fn advance_into<'r>(&mut self,body:usize,maximum:u64,effect:&mut RetainedAllocationEffect<'_>,reply:OriginalEffectReply<'r,RetainedCloneStep,OriginalRetirementFailure>,recover:bool)->Result<OriginalEffectReplyComplete<'r,RetainedCloneStep,OriginalRetirementFailure>,ValueError>{self.clone.as_mut().ok_or_else(||ValueError::invariant("worksheet children clone absent"))?.advance_into(body,maximum,effect,reply,recover)}
    /// 📏 Quotes the original parent check and movement into the native capture authority.
    pub fn capture_authority_demand()->Result<RetirementDemand,ValueError>{
        let bytes=std::mem::size_of::<Option<RetainedXmlChildrenClone>>().checked_add(std::mem::size_of::<RetainedXmlCaptureProducer>()).and_then(|n|n.checked_add(std::mem::size_of::<Option<OriginalEffectAuthority<RetainedXmlCaptureProducer>>>())).and_then(|n|n.checked_add(worksheet_parent_demand().copy_bytes)).ok_or_else(||ValueError::invariant("worksheet capture authority extent overflow"))?;
        Ok(RetirementDemand{copy_bytes:bytes,depth:1,..Default::default()})
    }
    /// 🎟️ Moves the completed native cursor into its actual original-effect capture authority.
    pub fn capture_authority(&mut self,original:RetainedCloneRef<'_,XlsxSnapshot>,target:WorksheetChildrenTarget,flight:&semio_os_kernel::RetainedFlight,output:&mut Option<OriginalEffectAuthority<RetainedXmlCaptureProducer>>,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<RetainedCloneProgress>>{
        let before=effect.performed_work();let result=(||{
            if output.is_some()||self.clone.is_none()||!flight.idle(){return Err(ValueError::invariant("worksheet capture authority unavailable"));}
            let demand=Self::capture_authority_demand()?;if !retained_clone_grant_admits(effect.grant(),demand)||effect.remaining_work_units()?<worksheet_parent_work_demand()+2{return Ok(None);}
            let Some(parent)=project_worksheet_parent(original,target,effect).result? else{return Ok(None);};
            if !effect.performed(1)?{return Ok(None);}let clone=self.clone.as_ref().expect("checked worksheet clone");if !clone.matches_original(parent,effect)?||!clone.clone_ready(){return Err(ValueError::invariant("worksheet clone not ready for capture"));}
            if !effect.performed(1)?{return Err(ValueError::invariant("worksheet capture authority exceeded Work"));}
            *output=Some(OriginalEffectAuthority::new(RetainedXmlCaptureProducer::new(self.clone.take().expect("checked worksheet clone"))));
            Ok(Some(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))
        })();RetainedWorkOutcome{result,work:effect.performed_work()-before}
    }
    /// 🪢 Lends the same native owner for capture and original-source retirement.
    pub fn native_mut(&mut self)->Option<&mut RetainedXmlChildrenClone>{self.clone.as_mut()}
    /// ♻️ Returns a fully empty native owner under its original effect.
    pub fn release(&mut self,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<RetainedCloneProgress>>{RetainedXmlChildrenClone::release(&mut self.clone,effect)}
}
