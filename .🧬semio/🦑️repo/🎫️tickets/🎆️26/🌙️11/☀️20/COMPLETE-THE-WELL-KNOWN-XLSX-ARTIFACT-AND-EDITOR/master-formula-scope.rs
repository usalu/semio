//! 🪢 Retains a projected master formula under its original worksheet lease.
use super::{StoreCellSource,master_formula_projection::project_master_formula,shared_master_directory::Master};
use semio_framework_value::{OriginalRetirementFailure,RetainedAllocationEffect,RetainedCloneProgress,RetainedCloneStep,RetainedWorkOutcome,RetirementDemand,ValueError,retained_clone::{OriginalSourceTurnIdentity,RetainedCloneRef,RetainedOwnedProjectionAdmission,retained_clone_grant_admits}};
use semio_s_artifact_stdio_xlsx_base_inferences::standards::v_ecma_376::subsets::base::schema::inferences::cell_address::XlsxCellAddress;
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::snapshot::XlsxSnapshot;
use semio_s_artifact_stdio_xml::schema::snapshot::XmlNode;
use std::mem::size_of;
type Identity=(u64,usize,usize,usize);

/// 🪢 Holds one formula projection under its caller-proven directory selection.
pub(super) struct MasterFormulaScope {
    snapshot:Identity,address:Identity,root:Identity,master:Master,turn:OriginalSourceTurnIdentity,
    alias:RetainedOwnedProjectionAdmission<XmlNode>,closing:bool,
}
impl MasterFormulaScope {
    /// 📏 Quotes fixed owner admission and retirement.
    pub(super) fn demand()->RetirementDemand{RetirementDemand{copy_bytes:size_of::<Option<Self>>(),depth:1,..Default::default()}}
    /// 📥 Binds exact Store sources and an independently source-authenticated master witness.
    pub(super) fn receive(target:&StoreCellSource,snapshot:RetainedCloneRef<'_,XlsxSnapshot>,address:RetainedCloneRef<'_,XlsxCellAddress>,root:RetainedCloneRef<'_,XmlNode>,master:Master,out:&mut Option<Self>,effect:&mut RetainedAllocationEffect<'_>)->Result<RetainedCloneStep,ValueError>{
        if out.is_some()||effect.invocation().is_none(){return Err(fault())}
        target.position_in(snapshot,address).ok_or_else(fault)?;
        if target.reborrow_root(snapshot,address)?.reference_identity()!=root.reference_identity(){return Err(fault())}
        let turn=effect.work_source_turn().ok_or_else(fault)?;
        let d=Self::demand();
        if !retained_clone_grant_admits(effect.grant(),d)||effect.remaining_work_units()?<4||!effect.performed(4)?{return Ok(pending())}
        *out=Some(Self{snapshot:snapshot.reference_identity(),address:address.reference_identity(),root:root.reference_identity(),master,turn,alias:Default::default(),closing:false});
        Ok(RetainedCloneStep::Complete(progress(d)))
    }
    fn check(&self,target:&StoreCellSource,snapshot:RetainedCloneRef<'_,XlsxSnapshot>,address:RetainedCloneRef<'_,XlsxCellAddress>,root:RetainedCloneRef<'_,XmlNode>,effect:&RetainedAllocationEffect<'_>)->Result<(),ValueError>{
        if self.snapshot!=snapshot.reference_identity()||self.address!=address.reference_identity()||self.root!=root.reference_identity()||effect.work_source_turn()!=Some(self.turn)||target.position_in(snapshot,address).is_none(){return Err(fault())}
        Ok(())
    }
    /// 🪢 Projects and admits the exact formula inside the current original invocation.
    pub(super) fn admit(&mut self,target:&StoreCellSource,snapshot:RetainedCloneRef<'_,XlsxSnapshot>,address:RetainedCloneRef<'_,XlsxCellAddress>,root:RetainedCloneRef<'_,XmlNode>,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<RetainedCloneStep>{
        let before=effect.performed_work();
        let result=(||{
            self.check(target,snapshot,address,root,effect)?;
            if self.closing||effect.invocation().is_none(){return Err(fault())}
            let projected=project_master_formula(target,snapshot,address,root,self.master,effect);
            let Some((formula,_))=projected.result? else{return Ok(pending())};
            self.alias.admit_step(formula,effect).result
        })();
        RetainedWorkOutcome{result,work:effect.performed_work()-before}
    }
    /// 👁 Borrows the held original formula during its same source turn.
    pub(super) fn borrow<'a>(&'a self,target:&StoreCellSource,snapshot:RetainedCloneRef<'_,XlsxSnapshot>,address:RetainedCloneRef<'_,XlsxCellAddress>,root:RetainedCloneRef<'_,XmlNode>,effect:&RetainedAllocationEffect<'_>)->Result<RetainedCloneRef<'a,XmlNode>,ValueError>{
        self.check(target,snapshot,address,root,effect)?;
        if self.closing{return Err(fault())}
        self.alias.borrow()
    }
    /// 🛑 Begins funded close without releasing the original formula.
    pub(super) fn begin_close(&mut self,effect:&mut RetainedAllocationEffect<'_>)->Result<RetainedCloneStep,ValueError>{
        if effect.invocation().is_none()||effect.work_source_turn()!=Some(self.turn){return Err(fault())}
        if self.closing{return Ok(RetainedCloneStep::Complete(Default::default()))}
        let d=RetirementDemand{copy_bytes:size_of::<bool>(),depth:1,..Default::default()};
        if !retained_clone_grant_admits(effect.grant(),d)||effect.remaining_work_units()?<1||!effect.performed(1)?{return Ok(pending())}
        self.closing=true;Ok(RetainedCloneStep::Complete(progress(d)))
    }
    /// ♻️ Returns the owned projection using the still-live original root.
    pub(super) fn close(&mut self,target:&StoreCellSource,snapshot:RetainedCloneRef<'_,XlsxSnapshot>,address:RetainedCloneRef<'_,XlsxCellAddress>,root:RetainedCloneRef<'_,XmlNode>,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<RetainedCloneStep,OriginalRetirementFailure>{
        let before=effect.performed_work();
        let result=(||{self.check(target,snapshot,address,root,effect)?;if !self.closing||effect.invocation().is_none(){return Err(fault().into())}self.alias.close_retained_root(root,effect)})();
        RetainedWorkOutcome{result,work:effect.performed_work()-before}
    }
    /// 🏁 Retires the outer fixed slot only after alias return.
    pub(super) fn retire(out:&mut Option<Self>,effect:&mut RetainedAllocationEffect<'_>)->Result<RetainedCloneStep,ValueError>{
        let Some(owner)=out.as_ref()else{return Ok(RetainedCloneStep::Complete(Default::default()))};
        if !owner.closing||!owner.alias.terminal_is_empty()||effect.invocation().is_none()||effect.work_source_turn()!=Some(owner.turn){return Err(fault())}
        let d=Self::demand();
        if !retained_clone_grant_admits(effect.grant(),d)||effect.remaining_work_units()?<1||!effect.performed(1)?{return Ok(pending())}
        *out=None;Ok(RetainedCloneStep::Complete(progress(d)))
    }
}
fn progress(d:RetirementDemand)->RetainedCloneProgress{RetainedCloneProgress{copied_items:1,copied_bytes:d.copy_bytes,..Default::default()}}
fn pending()->RetainedCloneStep{RetainedCloneStep::Progress(Default::default())}
fn fault()->ValueError{ValueError::invariant("master formula scope changed its source or invocation")}
