//! 🧵 Maps the original/Post gate into the central preflight reply protocol.
use super::*;
use semio_framework_value::{RetainedWorkPoll,RetirementPollExit};
use super::post_gate::WorkbookPostGateStage;

/// 🚦 Reports the native controller needed for one Post preflight turn.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct WorkbookPostControl { pub original_birth:bool,pub original_control:bool }

impl WorkbookPhysicalCommit {
    /// 📏 Quotes the selected original/Post equality gate action.
    pub fn post_preflight_quote<S:WorkbookPartStorage>(&self,original:RetainedCloneRef<'_,S>,post:RetainedCloneRef<'_,S>,body:usize,maximum:u64)->Result<(RetirementDemand,u64),ValueError>{
        if self.closing||!self.candidate_is_ready()||!self.post_flight.idle(){return Err(changed())}
        let workbook=self.workbook.as_ref().ok_or_else(changed)?;
        match self.post_gate.stage(){
            WorkbookPostGateStage::PathBirth|WorkbookPostGateStage::Path|WorkbookPostGateStage::Result|WorkbookPostGateStage::Finish=>self.post_gate.local_quote(original,post,workbook,1),
            WorkbookPostGateStage::EqualityBirth=>post_gate::WorkbookPostGate::equality_birth_quote::<S>(),
            WorkbookPostGateStage::Equality=>self.post_gate.comparison_quote(original,post,workbook,body,maximum),
            WorkbookPostGateStage::Seal|WorkbookPostGateStage::Close=>self.post_gate.equality_close_quote(body),
            WorkbookPostGateStage::Ready=>StoreWorkbookSource::projection_quote::<S>(),
            _=>Err(changed()),
        }
    }

    /// 📦 Quotes the selected original/Post equality receipt items.
    pub fn post_preflight_item_demand<S:WorkbookPartStorage>(&self,original:RetainedCloneRef<'_,S>,post:RetainedCloneRef<'_,S>,body:usize,maximum:u64)->Result<usize,ValueError>{
        if self.post_preflight_quote(original,post,body,maximum)?.1==0{return Ok(0)}
        if self.post_gate.stage()==WorkbookPostGateStage::Equality{self.post_gate.comparison_item_demand(original,post,self.workbook.as_ref().ok_or_else(changed)?,body,maximum)}else{Ok(1)}
    }

    /// 🎛 Reports original-control requirements for the selected equality close.
    pub fn post_preflight_control(&self)->WorkbookPostControl{
        let (original_birth,original_control)=if self.post_gate.stage()==WorkbookPostGateStage::Close {self.post_gate.equality_close_control()}else{(false,false)};
        WorkbookPostControl{original_birth,original_control}
    }

    /// 📏 Quotes standalone equality original birth without reading Post.
    pub fn post_preflight_birth_quote(&self,body:usize)->Result<Option<(RetirementDemand,u64)>,ValueError>{
        if self.post_preflight_control().original_birth{self.post_gate.equality_close_quote(body).map(Some)}else{Ok(None)}
    }

    /// 👶 Advances the exact native equality close birth.
    pub fn post_preflight_birth(&mut self,original:&mut OriginalRetirementCloseLoan<'_>,grant:RetainedCloneGrant)->OriginalRetirementPoll{
        self.post_gate.equality_close_birth(original,grant).unwrap_or_else(||RetainedWorkPoll::Complete(RetainedWorkOutcome{result:Err(changed().into()),work:0}))
    }

    /// ⏭ Maps one original/Post proof turn to the central preflight response.
    pub fn post_preflight_into<'r,S:WorkbookPartStorage>(&mut self,original:RetainedCloneRef<'_,S>,post:RetainedCloneRef<'_,S>,body:usize,maximum:u64,effect:&mut RetainedAllocationEffect<'_>,mut loan:Option<&mut OriginalRetirementCloseLoan<'_>>,reply:Reply<'r,RetainedDiffPreflightAdvance>,recover:bool)->Result<Done<'r,RetainedDiffPreflightAdvance>,ValueError>{
        let base=effect.performed_work();let mut work=0u128;
        let result:Result<RetainedDiffPreflightAdvance,RetirementPollExit>=(||{
            let route=if recover{self.post_flight.route().ok_or_else(changed)?}else{
                let(demand,needed)=self.post_preflight_quote(original,post,body,maximum)?;
                if needed==0||needed>maximum||body<demand.copy_bytes||effect.remaining_work_units()?<needed||!retained_clone_grant_admits(effect.grant(),demand){return Ok(RetainedDiffPreflightAdvance::Progress(Default::default()))}
                let control=self.post_preflight_control();
                if control.original_birth||control.original_control&&loan.is_none(){return Err(changed().into())}
                match self.post_gate.stage(){WorkbookPostGateStage::Equality=>1,WorkbookPostGateStage::Seal=>2,WorkbookPostGateStage::Close=>3,_=>0}
            };
            let workbook=self.workbook.as_ref().ok_or_else(changed)?;
            if route==0 {
                if recover{return Err(changed().into())}
                let turn=match self.post_gate.stage(){
                    WorkbookPostGateStage::PathBirth|WorkbookPostGateStage::Path|WorkbookPostGateStage::Result|WorkbookPostGateStage::Finish=>self.post_gate.local_advance(original,post,workbook,1,effect),
                    WorkbookPostGateStage::EqualityBirth=>self.post_gate.begin_equality(original,post,workbook,effect),
                    WorkbookPostGateStage::Ready=>{
                        let ready=self.post_gate.ready(original,post,workbook,effect);work+=ready.work;
                        let(equal,progress)=ready.result?.ok_or_else(changed)?;
                        return Ok(RetainedDiffPreflightAdvance::Ready(progress,equal))
                    },
                    _=>return Err(changed().into()),
                };
                work+=turn.work;return Ok(RetainedDiffPreflightAdvance::Progress(turn.result?.unwrap_or_default()))
            }
            if recover{if self.post_flight.resume(effect,body,maximum,loan.as_deref_mut())?!=route{return Err(changed().into())}}
            else{self.post_flight.start(effect,route,body,maximum,loan.as_deref_mut())?}
            let before=effect.performed_work();let mut stash=None;
            {
                let child=semio_framework_replication_retained::retained::slot(&mut stash)?;
                let done=match route{
                    1=>self.post_gate.comparison_into(original,post,workbook,body,maximum,effect,child,recover),
                    2 if !recover=>self.post_gate.equality_close_into(None,body,effect,child,false),
                    3=>self.post_gate.equality_close_into(loan.as_deref_mut(),body,effect,child,recover),
                    _=>return Err(changed().into()),
                }?;drop(done);
            }
            work+=effect.performed_work().saturating_sub(before);
            let Some(answer)=self.post_flight.settle(&mut stash) else{return Err(RetirementPollExit::Pending(0))};
            Ok(RetainedDiffPreflightAdvance::Progress(answer?.progress()))
        })();
        semio_framework_replication_retained::retained::conclude(effect,base,result,work,RetainedDiffPreflightAdvance::progress,reply)
    }

    /// 📩 Returns the exact selected reply body while Post preflight remains pending.
    pub fn pending_post_preflight_body(&self)->Option<usize>{self.post_flight.body()}

    /// ⏳ Reports whether the outer Post reply must be recovered before close.
    pub fn post_preflight_pending(&self)->bool{!self.post_flight.idle()}
}
