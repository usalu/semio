//! 📨 Original retained diff reply for a resident worksheet clone frontier.
use super::sparse_preflight::WorksheetChildrenCloneStage;
use semio_framework_value::{RetainedAllocationEffect,RetainedCloneStep,RetirementDemand,RetirementPollExit,ValueError,retained_clone::{OriginalConstructionCompletion,OriginalConstructionLoan,OriginalEffectAction,OriginalEffectAuthority,OriginalWorkActionProof,OriginalWorkBorrow,retained_clone_grant_admits}};
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::diff::retained_parts::{RetainedXmlCaptureContext,RetainedXmlCaptureProducer};
use semio_os_kernel::{RetainedDiffPreflightAdvance,RetainedDone,RetainedFlight,RetainedReply};

/// ⏭️ Routes one native clone advance into the central preflight reply and retains pending recovery in the caller's flight.
pub fn advance_into<'r>(stage:&mut WorksheetChildrenCloneStage,flight:&mut RetainedFlight,body:usize,maximum:u64,effect:&mut RetainedAllocationEffect<'_>,reply:RetainedReply<'r,RetainedDiffPreflightAdvance>,recover:bool)->Result<RetainedDone<'r,RetainedDiffPreflightAdvance>,ValueError>{
    let base=effect.performed_work();let mut work=0u128;
    let result:Result<RetainedDiffPreflightAdvance,RetirementPollExit>=(||{
        let step=semio_os_kernel::retained_routed!(flight,effect,recover,1,body,maximum,None,work,|r| stage.advance_into(body,maximum,effect,r,false),stage.advance_into(body,maximum,effect,r,true))?;
        Ok(RetainedDiffPreflightAdvance::Progress(step.progress()))
    })();
    semio_os_kernel::retained_conclude(effect,base,result,work,RetainedDiffPreflightAdvance::progress,reply)
}

/// 📏 Quotes clearance of the captured clone's accepted native action.
pub fn capture_finish_demand()->Result<RetirementDemand,ValueError>{RetainedXmlCaptureProducer::finish_accepted_demand()}
/// 🧾 Clears only the exact accepted capture Post and finished original Work in the central reply.
pub fn finish_capture_into<'r>(authority:&mut OriginalEffectAuthority<RetainedXmlCaptureProducer>,context:&RetainedXmlCaptureContext<'_>,action:&mut Option<OriginalEffectAction<RetainedCloneStep,ValueError>>,copied:&Option<RetainedCloneStep>,loan:&OriginalConstructionLoan<'_>,completion:&OriginalConstructionCompletion,work_loan:&OriginalWorkBorrow<'_>,proof:&OriginalWorkActionProof,effect:&mut RetainedAllocationEffect<'_>,reply:RetainedReply<'r,RetainedDiffPreflightAdvance>)->Result<RetainedDone<'r,RetainedDiffPreflightAdvance>,ValueError>{
    let base=effect.performed_work();let mut work=0u128;
    let result:Result<RetainedDiffPreflightAdvance,RetirementPollExit>=(||{
        let demand=capture_finish_demand()?;if !retained_clone_grant_admits(effect.grant(),demand)||effect.remaining_work_units()?<2{return Ok(RetainedDiffPreflightAdvance::Progress(Default::default()));}
        let step=semio_os_kernel::retained_native_child(effect,&mut work,|effect,reply|RetainedXmlCaptureProducer::finish_accepted_into(authority,context,action,copied,loan,completion,work_loan,proof,effect,reply))??;
        Ok(RetainedDiffPreflightAdvance::Progress(step.progress()))
    })();
    semio_os_kernel::retained_conclude(effect,base,result,work,RetainedDiffPreflightAdvance::progress,reply)
}
