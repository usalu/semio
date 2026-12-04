//! 🧵 Keeps pending worksheet capture preparation on its original typed reply.
use super::*;
use semio_framework_replication_retained::{RetainedDiffPreflightAdvance, retained::{conclude, Done as PreflightDone, Reply as PreflightReply}};
use semio_framework_value::{OriginalRetirementCloseLoan,RetirementPollExit};

const ALIAS_ROUTE:u8=1;
const CLONE_ROUTE:u8=2;

impl WorksheetCandidateFrontier {
    /// ⏳ Reports whether the original alias or clone callback still owns its invocation.
    pub fn capture_prefix_pending(&self)->bool{!self.capture_flight.idle()}

    /// ⏳ Identifies the pending capture-only close reply.
    pub fn capture_drain_pending(&self)->bool{matches!(self.capture_flight.route(),Some(DRAIN_BEGIN|DRAIN_CURSOR|DRAIN_ALIAS))}

    /// 📬 Forwards the original capture-only close reply into preflight.
    pub fn capture_drain_preflight_into<'r>(
        &mut self,sources:&WorksheetCommitSources,mut original:Option<&mut OriginalRetirementCloseLoan<'_>>,
        body:usize,maximum:u64,effect:&mut RetainedAllocationEffect<'_>,reply:PreflightReply<'r,RetainedDiffPreflightAdvance>,recover:bool,
    )->Result<PreflightDone<'r,RetainedDiffPreflightAdvance>,ValueError>{
        let base=effect.performed_work();
        let mut work=0;
        let result:Result<RetainedDiffPreflightAdvance,RetirementPollExit>=(||{
            let route=self.capture_drain_route()?;
            let step=semio_framework_replication_retained::retained_routed!(
                self.capture_flight,effect,recover,route,body,maximum,original.as_deref_mut(),work,
                |r|self.capture_drain_into(sources,original.as_deref_mut(),body,maximum,effect,r,false),
                self.capture_drain_into(sources,original.as_deref_mut(),body,maximum,effect,r,true)
            )?;
            Ok(RetainedDiffPreflightAdvance::Progress(step.progress()))
        })();
        conclude(effect,base,result,work,RetainedDiffPreflightAdvance::progress,reply)
    }

    /// 📏 Quotes the fresh bounded capture prefix up to the native receiving actor.
    pub fn capture_preparation_quote(&self,sources:&WorksheetCommitSources,body:usize,maximum:u64)->Result<(RetirementDemand,u64),ValueError>{
        if self.capture_prefix_pending()||self.capture_accepted||matches!(self.capture_prefix_stage(),WorksheetCapturePrefixStage::ReceiverActive){
            return Err(fault());
        }
        self.capture_prefix_demand(sources,body,maximum)
    }

    /// 🪢 Forwards or recovers one exact native capture prefix reply.
    pub fn capture_preparation_into<'r>(
        &mut self,sources:&WorksheetCommitSources,body:usize,maximum:u64,effect:&mut RetainedAllocationEffect<'_>,
        reply:PreflightReply<'r,RetainedDiffPreflightAdvance>,recover:bool,
    )->Result<PreflightDone<'r,RetainedDiffPreflightAdvance>,ValueError>{
        use WorksheetCapturePrefixStage::*;
        let base=effect.performed_work();
        let mut work=0;
        let result:Result<RetainedDiffPreflightAdvance,RetirementPollExit>=(||{
            sources.borrow(effect)?;
            let stage=if recover{
                match self.capture_flight.route(){
                    Some(ALIAS_ROUTE)=>AliasAdmission,
                    Some(CLONE_ROUTE)=>CloneAdvance,
                    _=>return Err(fault().into()),
                }
            }else{
                let(demand,needed)=self.capture_preparation_quote(sources,body,maximum)?;
                if needed==0||needed>maximum||body<demand.copy_bytes||effect.remaining_work_units()?<needed||!retained_clone_grant_admits(effect.grant(),demand){
                    return Ok(RetainedDiffPreflightAdvance::Progress(Default::default()));
                }
                self.capture_prefix_stage()
            };
            let progress=match stage{
                AliasAdmission=>{
                    let step=semio_framework_replication_retained::retained_routed!(
                        self.capture_flight,effect,recover,ALIAS_ROUTE,body,maximum,None,work,
                        |r|self.capture_alias_into(sources,effect,r,false),self.capture_alias_into(sources,effect,r,true)
                    )?;
                    step.progress()
                }
                CloneAdvance=>{
                    let step=semio_framework_replication_retained::retained_routed!(
                        self.capture_flight,effect,recover,CLONE_ROUTE,body,maximum,None,work,
                        |r|self.capture_clone_into(body,maximum,effect,r,false),self.capture_clone_into(body,maximum,effect,r,true)
                    )?;
                    step.progress()
                }
                Source|AliasBirth|CloneBirth|ReceiverBirth=>{
                    let turn=self.advance_capture_prefix_local(sources,effect);
                    work+=turn.work;
                    turn.result?.unwrap_or_default()
                }
                ReceiverActive=>return Err(fault().into()),
            };
            Ok(RetainedDiffPreflightAdvance::Progress(progress))
        })();
        conclude(effect,base,result,work,RetainedDiffPreflightAdvance::progress,reply)
    }
}
