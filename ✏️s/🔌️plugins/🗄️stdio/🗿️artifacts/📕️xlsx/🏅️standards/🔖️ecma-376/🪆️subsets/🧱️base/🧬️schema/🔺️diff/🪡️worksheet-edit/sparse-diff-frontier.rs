//! 🪢 Original sparse diff witness and document admission for retained preflight.
use super::sparse_diff_source::{SparseDiffModification,SparseDiffSource};
use semio_s_artifact_stdio_xml::schema::diff::XmlDiff as RetainedXmlDiff;
use semio_framework_value::{RetainedAllocationEffect,RetirementDemand,RetirementPollExit,ValueError,retained_clone::{RetainedCloneRef,RetainedOwnedProjectionAdmission,retained_clone_grant_admits}};
use semio_framework_replication_retained::RetainedDiffPreflightAdvance;
use semio_framework_replication_retained::retained::{Done as RetainedDone,Flight as RetainedFlight,Reply as RetainedReply,conclude};

/// 🧳 Owns the exact original diff witness and its admitted document alias.
#[derive(Default)]
pub struct SparseDiffSourceFrontier{
    #[doc(hidden)] pub witness:Option<SparseDiffModification>,
    #[doc(hidden)] pub document:RetainedOwnedProjectionAdmission<RetainedXmlDiff>,
    #[doc(hidden)] pub flight:RetainedFlight,
}
impl SparseDiffSourceFrontier{
    /// 📏 Quotes the next real source witness or document alias, without promising whole-diff readiness.
    pub fn demand<D:SparseDiffSource<Document=RetainedXmlDiff>>(&self,diff:RetainedCloneRef<'_,D>)->Result<RetirementDemand,ValueError>{
        if self.witness.is_none(){return Ok(SparseDiffModification::birth_demand());}
        if self.document.terminal_is_empty(){return self.witness.as_ref().expect("checked sparse diff witness").document_demand(diff,&self.document);}
        Ok(RetirementDemand::default())
    }
    /// ⛽ Quotes actual original-source and native alias work.
    pub fn work_demand<D:SparseDiffSource<Document=RetainedXmlDiff>>(&self,diff:RetainedCloneRef<'_,D>)->Result<u64,ValueError>{
        if self.witness.is_none(){return Ok(2);}
        if self.document.terminal_is_empty(){return self.witness.as_ref().expect("checked sparse diff witness").document_work_demand(diff,&self.document);}
        Ok(0)
    }
    /// ⏭️ Routes one original source action into the central preflight reply without publishing Ready.
    pub fn preflight_into<'r,D:SparseDiffSource<Document=RetainedXmlDiff>>(&mut self,diff:RetainedCloneRef<'_,D>,body:usize,maximum:u64,effect:&mut RetainedAllocationEffect<'_>,reply:RetainedReply<'r,RetainedDiffPreflightAdvance>,recover:bool)->Result<RetainedDone<'r,RetainedDiffPreflightAdvance>,ValueError>{
        let base=effect.performed_work();let mut work=0u128;
        let result:Result<RetainedDiffPreflightAdvance,RetirementPollExit>=(||{
            if self.witness.is_none(){
                if recover||!self.flight.idle(){return Err(ValueError::invariant("sparse diff witness cannot recover").into());}
                let demand=self.demand(diff)?;if maximum<2||effect.remaining_work_units()?<2||!retained_clone_grant_admits(effect.grant(),demand){return Ok(RetainedDiffPreflightAdvance::Progress(Default::default()));}
                let turn=SparseDiffModification::receive(diff,0,&mut self.witness,effect);work+=turn.work;return Ok(RetainedDiffPreflightAdvance::Progress(turn.result?.unwrap_or_default()));
            }
            if !self.document.terminal_is_empty(){return Err(ValueError::invariant("sparse document frontier already admitted").into());}
            if !recover{let demand=self.demand(diff)?;let needed=self.work_demand(diff)?;if maximum<needed||effect.remaining_work_units()?<needed||!retained_clone_grant_admits(effect.grant(),demand){return Ok(RetainedDiffPreflightAdvance::Progress(Default::default()));}}
            let witness=self.witness.as_ref().expect("checked sparse diff witness");
            let step=semio_framework_replication_retained::retained_routed!(self.flight,effect,recover,1,body,maximum,None,work,|r| witness.admit_document_into(diff,&mut self.document,effect,r),witness.recover_document_into(&mut self.document,r))?;
            Ok(RetainedDiffPreflightAdvance::Progress(step.progress()))
        })();
        conclude(effect,base,result,work,RetainedDiffPreflightAdvance::progress,reply)
    }
    /// ✅ Reports whether the original alias and witness have been returned.
    pub fn terminal_is_empty(&self)->bool{self.flight.idle()&&self.witness.is_none()&&self.document.terminal_is_empty()}
}
