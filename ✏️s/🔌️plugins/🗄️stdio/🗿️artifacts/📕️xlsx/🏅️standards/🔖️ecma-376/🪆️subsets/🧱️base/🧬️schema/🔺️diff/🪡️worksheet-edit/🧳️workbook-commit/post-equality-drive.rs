//! 🧵 Bounded equality drive with original Post projection receipt custody.
use super::{post_equality::WorkbookPostEquality,post_path_proof::WorkbookPostPathProof};
use semio_framework_replication_retained::retained::{Done,Flight,Reply};
use semio_framework_value::{OriginalRetirementCloseLoan,OriginalRetirementPoll,RetainedAllocationEffect,RetainedCloneGrant,RetainedCloneProgress,RetainedCloneStep,RetainedWorkOutcome,RetirementDemand,RetirementPollExit,ValueError,retained_clone::{OriginalSourceTurnIssuerIdentity,RetainedCloneRef,retained_clone_grant_admits}};
use semio_s_artifact_stdio_xlsx_base_workbook_selection::workbook_source::{StoreWorkbookSource,WorkbookPartStorage,WorkbookProjectionReceipt};
use std::mem::size_of;

#[derive(Clone,Copy)]
struct PendingProjection {
    workbook:WorkbookProjectionReceipt,
    progress:RetainedCloneProgress,
    issuer:OriginalSourceTurnIssuerIdentity,
}

/// 🧳 Keeps the equality owner and both paid root projections until the original reply settles.
pub struct WorkbookPostCompare {
    equality:WorkbookPostEquality,
    flight:Flight,
    projection:Option<PendingProjection>,
}
#[path = "../vacant-seed.rs"]
mod vacant_seed;

vacant_seed::vacant_seed! {
    WorkbookPostCompare;
    nested equality: WorkbookPostEquality = WorkbookPostEquality::default(); WorkbookPostEquality::seed_template();
    0: flight = Flight::default(),
    1: projection = None,
}

impl WorkbookPostCompare {
    /// 📏 Quotes creation of the actual retained XML equality owner.
    pub fn birth_quote()->Result<(RetirementDemand,u64),ValueError>{WorkbookPostEquality::birth_quote()}
    /// 👁 Lends the equality owner for its authenticated birth and result observation.
    pub fn equality(&self)->&WorkbookPostEquality{&self.equality}
    /// 🧵 Lends the equality owner only when no native comparison reply is pending.
    pub fn equality_mut(&mut self)->Option<&mut WorkbookPostEquality>{self.flight.idle().then_some(&mut self.equality)}

    /// 📏 Quotes paid Post root projections plus one native equality turn.
    pub fn quote<S:WorkbookPartStorage>(&self,path:&WorkbookPostPathProof,original:RetainedCloneRef<'_,S>,post:RetainedCloneRef<'_,S>,workbook:&StoreWorkbookSource,body:usize,maximum:u64)->Result<(RetirementDemand,u64),ValueError>{
        if !self.flight.idle()||self.projection.is_some(){return Err(changed())}
        let (projection,projection_work)=projection_quote::<S>()?;
        let header=2*size_of::<Option<PendingProjection>>();
        let child_body=body.saturating_sub(projection.copy_bytes.saturating_add(header));
        let child_maximum=maximum.saturating_sub(projection_work.saturating_add(2));
        let (child,child_work)=workbook.with_quote_part(original,|part|
            path.with_quote_roots(original,post,&part,|left,right|self.equality.advance_quote(left,right,child_body,child_maximum))
        )?;
        if child_work==0{return Ok((RetirementDemand::default(),0))}
        let mut demand=child;demand.copy_bytes=demand.copy_bytes.checked_add(projection.copy_bytes).and_then(|n|n.checked_add(header)).ok_or_else(changed)?;
        demand.capacity_bytes=demand.capacity_bytes.checked_add(projection.capacity_bytes).ok_or_else(changed)?;
        demand.release_bytes=demand.release_bytes.checked_add(projection.release_bytes).ok_or_else(changed)?;
        demand.depth=demand.depth.max(projection.depth);
        Ok((demand,child_work.checked_add(projection_work).and_then(|n|n.checked_add(2)).ok_or_else(changed)?))
    }

    /// 📦 Quotes the paid workbook projection and selected equality child items.
    pub fn item_demand<S:WorkbookPartStorage>(&self,path:&WorkbookPostPathProof,original:RetainedCloneRef<'_,S>,post:RetainedCloneRef<'_,S>,workbook:&StoreWorkbookSource,body:usize,maximum:u64)->Result<usize,ValueError>{
        if self.quote(path,original,post,workbook,body,maximum)?.1==0{return Ok(0)}
        let(projection,work)=projection_quote::<S>()?;
        let child_body=body.saturating_sub(projection.copy_bytes.saturating_add(2*size_of::<Option<PendingProjection>>()));
        let child_maximum=maximum.saturating_sub(work.saturating_add(2));
        let child=workbook.with_quote_part(original,|part|path.with_quote_roots(original,post,&part,|left,right|self.equality.advance_item_demand(left,right,child_body,child_maximum)))?;
        1usize.checked_add(child).ok_or_else(changed)
    }

    /// ⏭ Drives or exactly recovers the resident XML comparison without repaying projections.
    pub fn advance_into<'r,S:WorkbookPartStorage>(&mut self,path:&WorkbookPostPathProof,original:RetainedCloneRef<'_,S>,post:RetainedCloneRef<'_,S>,workbook:&StoreWorkbookSource,body:usize,maximum:u64,effect:&mut RetainedAllocationEffect<'_>,reply:Reply<'r,RetainedCloneStep>,recover:bool)->Result<Done<'r,RetainedCloneStep>,ValueError>{
        let base=effect.performed_work();let mut work=0u128;
        let result:Result<RetainedCloneStep,RetirementPollExit>=(||{
            if recover {if self.flight.idle()||self.projection.is_none(){return Err(changed().into())}}
            else {
                let(demand,needed)=self.quote(path,original,post,workbook,body,maximum)?;
                if needed==0||needed>maximum||body<demand.copy_bytes||effect.grant().maximum_items<self.item_demand(path,original,post,workbook,body,maximum)?||effect.remaining_work_units()?<needed||!retained_clone_grant_admits(effect.grant(),demand){return Ok(RetainedCloneStep::Progress(Default::default()))}
            }
            let(projection_demand,projection_work)=projection_quote::<S>()?;
            let header=2*size_of::<Option<PendingProjection>>();
            let child_body=body.saturating_sub(projection_demand.copy_bytes.saturating_add(header));
            let child_maximum=maximum.saturating_sub(projection_work.saturating_add(2));
            let(left,right)=if recover {
                let receipt=self.projection.ok_or_else(changed)?;
                let part=workbook.recover_project_action(original,receipt.workbook,effect)?;
                path.borrow_roots(original,post,&part)?
            } else {
                let issuer=effect.work_source_turn().ok_or_else(changed)?.issuer();
                let projected=workbook.project_action(original,effect);work+=projected.work;
                let(part,workbook,original_progress)=projected.result?.ok_or_else(changed)?;
                let projected=path.project_roots(original,post,&part,effect);work+=projected.work;
                let(left,right,post_progress)=projected.result
                    .and_then(|result|result.ok_or_else(changed)).map_err(|error|add_progress(error,original_progress))?;
                let mut progress=original_progress.checked_add(post_progress)?;
                if !effect.performed(1).map_err(|error|add_progress(error,progress))?{return Err(changed().with_retained_progress(progress).into())}
                work+=1;
                progress.copied_bytes=progress.copied_bytes.checked_add(size_of::<Option<PendingProjection>>()).ok_or_else(changed)?;
                self.projection=Some(PendingProjection{workbook,progress,issuer});
                (left,right)
            };
            let receipt=self.projection.ok_or_else(changed)?.progress;
            let mut child_grant=effect.grant();child_grant.maximum_items=child_grant.maximum_items.checked_sub(receipt.copied_items).ok_or_else(changed)?;
            let child=semio_framework_replication_retained::retained_routed!(self.flight,effect,recover,1,child_body,child_maximum,None,work,
                |r| self.equality.advance_into(left,right,child_body,child_maximum,&mut effect.nested_within(child_grant,child_maximum),r,false),
                self.equality.advance_into(left,right,child_body,child_maximum,&mut effect.nested_within(child_grant,child_maximum),r,true));
            let child_progress=match &child{Ok(step)=>step.progress(),Err(error)=>error.retained_progress()};
            let mut progress=receipt.checked_add(child_progress)?;
            if !effect.performed(1).map_err(|error|add_progress(error,progress))?{return Err(changed().with_retained_progress(progress).into())}
            work+=1;self.projection=None;
            progress.copied_bytes=progress.copied_bytes.checked_add(size_of::<Option<PendingProjection>>()).ok_or_else(changed)?;
            child.map(|_|RetainedCloneStep::Progress(progress)).map_err(|error|RetirementPollExit::Failed(error.with_retained_progress(progress)))
        })();
        semio_framework_replication_retained::retained::conclude(effect,base,result,work,|step|step.progress(),reply)
    }

    /// ⏳ Reports an exact comparison receipt still awaiting recovery.
    pub fn pending(&self)->bool{!self.flight.idle()}
    /// 📏 Quotes dropping a settled projection receipt whose final Work was refused.
    pub fn projection_close_quote(&self)->Option<(RetirementDemand,u64)>{
        (self.flight.idle()&&self.projection.is_some()).then_some((
            RetirementDemand{copy_bytes:size_of::<Option<PendingProjection>>(),depth:1,..Default::default()},1,
        ))
    }

    /// ♻ Drops settled projection metadata under the same Source without reborrowing any XML.
    pub fn close_projection(&mut self,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<RetainedCloneProgress>>{
        let before=effect.performed_work();
        let result=(||{
            if !self.flight.idle(){return Err(changed())}
            let Some(receipt)=self.projection else{return Ok(None)};
            if effect.work_source_turn().map(|turn|turn.issuer())!=Some(receipt.issuer){return Err(changed())}
            let (demand,work)=self.projection_close_quote().ok_or_else(changed)?;
            if effect.remaining_work_units()?<work||!retained_clone_grant_admits(effect.grant(),demand)||!effect.performed(work)?{return Ok(None)}
            self.projection=None;
            Ok(Some(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))
        })();
        RetainedWorkOutcome{result,work:effect.performed_work()-before}
    }

    /// ✅ Reports source-free terminal ownership after equality closure.
    pub fn terminal_is_empty(&self)->bool{self.flight.idle()&&self.projection.is_none()&&self.equality.terminal_is_empty()}
}
fn projection_quote<S:WorkbookPartStorage>()->Result<(RetirementDemand,u64),ValueError>{
    let(book,book_work)=StoreWorkbookSource::projection_action_quote::<S>()?;
    let(post,post_work)=WorkbookPostPathProof::roots_quote::<S>()?;
    Ok((RetirementDemand{
        copy_bytes:book.copy_bytes.checked_add(post.copy_bytes).ok_or_else(changed)?,
        capacity_bytes:book.capacity_bytes.checked_add(post.capacity_bytes).ok_or_else(changed)?,
        release_bytes:book.release_bytes.checked_add(post.release_bytes).ok_or_else(changed)?,
        depth:book.depth.max(post.depth),
    },book_work.checked_add(post_work).ok_or_else(changed)?))
}
fn add_progress(error:ValueError,progress:RetainedCloneProgress)->ValueError{
    let combined=error.retained_progress().saturating_add(progress);
    error.with_retained_progress(combined)
}
fn changed()->ValueError{ValueError::invariant("workbook Post equality drive changed its original action")}
