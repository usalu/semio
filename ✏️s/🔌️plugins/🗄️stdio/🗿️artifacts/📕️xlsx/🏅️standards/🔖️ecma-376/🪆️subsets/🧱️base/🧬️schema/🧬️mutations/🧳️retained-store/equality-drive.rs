//! ⚖️ Drives authored-cell equality on its exact paid native action.
use crate::RootSelection;
use semio_framework_replication_retained::retained::{Done,Reply};
use semio_framework_value::{RetainedAllocationEffect,RetainedCloneProgress,RetainedCloneStep,RetirementDemand,ValueError,retained_clone::{OriginalEffectCallbackMode,OriginalEffectInvocationIdentity,RetainedCloneRef,retained_clone_grant_admits}};
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::snapshot::XlsxSnapshot;
use semio_s_artifact_stdio_xlsx_base_retained_inverse::{SetCellReplacementSource,SetCellProjectionReceipt,SelectedCellProjectionReceipt,SelectedCellProjection,ReplacementSelectionSources,StoreReplacementEquality,set_cell_projection_action_quote,project_set_cell_action,recover_set_cell_action,selected_cell_projection_action_quote,project_selected_cell_action,recover_selected_cell_action,quote_replacement_equality_from_roots};
use std::mem::size_of;

#[derive(Clone,Copy,PartialEq,Eq)]
struct Receipt { invocation:OriginalEffectInvocationIdentity, mutation:SetCellProjectionReceipt, cell:SelectedCellProjectionReceipt, paid:RetainedCloneProgress, child_maximum:u64 }
/// 🪢 Retains both original XML projections and the pending native comparison.
#[derive(Default)]
pub struct ReplacementEqualityDrive { receipt:Option<Receipt> }
impl ReplacementEqualityDrive {
    /// ⏳ Reports whether the original comparison needs recovery.
    pub fn pending(&self)->bool{self.receipt.is_some()}
    /// 📏 Quotes both original projections and one native equality turn.
    pub fn quote<'a,M:SetCellReplacementSource>(&self,selection:&RootSelection,snapshot:RetainedCloneRef<'a,XlsxSnapshot>,mutation:RetainedCloneRef<'a,M>,owner:&StoreReplacementEquality,body:usize,maximum:u64)->Result<(RetirementDemand,u64),ValueError>{
        if self.pending() || selection.is_authored()!=Some(true){return Err(fault());}
        let projection=add(add(set_cell_projection_action_quote::<M>(true)?,selected_cell_projection_action_quote(false)?)?,(fixed(size_of::<Option<Receipt>>()),1))?;
        let child=quote_replacement_equality_from_roots(selection.selected().ok_or_else(fault)?,snapshot,mutation,owner,body.saturating_sub(projection.0.copy_bytes),maximum.saturating_sub(projection.1))?;
        add(projection,child)
    }
    /// ⏭ Pays original projections once and forwards or recovers the original comparison.
    pub fn advance_into<'reply,'a,M:SetCellReplacementSource>(
        &mut self,selection:&RootSelection,snapshot:RetainedCloneRef<'a,XlsxSnapshot>,mutation:RetainedCloneRef<'a,M>,
        owner:&mut StoreReplacementEquality,body:usize,maximum:u64,effect:&mut RetainedAllocationEffect<'_>,reply:Reply<'reply>,recover:bool,
    )->Result<Done<'reply>,ValueError>{
        selection.check_sources(mutation,snapshot,effect)?;
        if selection.is_authored()!=Some(true){return Err(fault());}
        let selected=selection.selected().ok_or_else(fault)?;
        let invocation=effect.invocation().ok_or_else(fault)?;
        if invocation.mode()!=if recover{OriginalEffectCallbackMode::Recover}else{OriginalEffectCallbackMode::Receive}{return Err(fault());}
        let identity=invocation.identity();
        if !recover {
            let(demand,work)=self.quote(selection,snapshot,mutation,owner,body,maximum)?;
            if work>maximum || effect.remaining_work_units()?<work || body<demand.copy_bytes || !retained_clone_grant_admits(effect.grant(),demand){
                return Ok(reply.complete(Ok(RetainedCloneStep::Progress(Default::default()))));
            }
        }
        let before=effect.performed_work();
        let (original,authored,key)=if recover {
            let key=self.receipt.ok_or_else(fault)?;
            if key.invocation!=identity{return Err(fault());}
            let (_,authored)=recover_set_cell_action(&key.mutation,mutation,effect)?;
            let authored=authored.ok_or_else(fault)?;
            let cell=recover_selected_cell_action(&key.cell,selected,snapshot,ReplacementSelectionSources::Authored(authored),effect)?;
            let SelectedCellProjection::Authored(original)=cell else{return Err(fault());};
            (original,authored.node,key)
        }else{
            if self.pending(){return Err(fault());}
            let (_,authored,source_receipt,mut paid)=project_set_cell_action(mutation,true,effect).result?.ok_or_else(fault)?;
            let authored=authored.ok_or_else(fault)?;
            let(cell,cell_receipt,mark)=project_selected_cell_action(selected,snapshot,ReplacementSelectionSources::Authored(authored),effect).result
                .map_err(|e|{ let retained = paid.saturating_add(e.retained_progress()); e.with_retained_progress(retained) })?.ok_or_else(fault)?;
            paid=paid.checked_add(mark)?;
            let SelectedCellProjection::Authored(original)=cell else{return Err(fault());};
            if !effect.performed(1).map_err(|e|e.with_retained_progress(paid))?{return Err(fault().with_retained_progress(paid));}
            paid.copied_bytes=paid.copied_bytes.checked_add(size_of::<Option<Receipt>>()).ok_or_else(fault)?;
            let child_maximum=maximum.saturating_sub(u64::try_from(effect.performed_work().saturating_sub(before)).unwrap_or(u64::MAX)).min(effect.remaining_work_units()?);
            (original,authored.node,Receipt{invocation:identity,mutation:source_receipt,cell:cell_receipt,paid,child_maximum})
        };
        let projection_bytes=key.paid.copied_bytes;let child_body=body.saturating_sub(projection_bytes);let paid=key.paid;
        let mut scope=reply.scope_mapped(&mut self.receipt,key,move |answer|{
            match answer {
                Ok(step)=>{let p=paid.saturating_add(step.progress());Ok(match step{RetainedCloneStep::Progress(_)=>RetainedCloneStep::Progress(p),RetainedCloneStep::Complete(_)=>RetainedCloneStep::Complete(p)})},
                Err(error)=>{let p=paid.saturating_add(error.retained_progress());Err(error.with_retained_progress(p))}
            }
        })?;
        let mut drive=|turn:&mut RetainedAllocationEffect<'_>|->Result<(),ValueError>{
            let done=owner.advance_into(original,authored,child_body,key.child_maximum,turn,scope.borrow()?,recover)
                .map_err(|e|{ let retained = paid.saturating_add(e.retained_progress()); e.with_retained_progress(retained) })?;
            drop(done);Ok(())
        };
        if recover {drive(effect)?;} else {
            let mut grant=effect.grant();grant.maximum_copy_bytes=grant.maximum_copy_bytes.saturating_sub(projection_bytes);
            drive(&mut effect.nested_within(grant,key.child_maximum))?;
        }
        Ok(scope.forwarded())
    }
}
fn fixed(copy_bytes:usize)->RetirementDemand{RetirementDemand{copy_bytes,depth:1,..Default::default()}}
fn add(a:(RetirementDemand,u64),b:(RetirementDemand,u64))->Result<(RetirementDemand,u64),ValueError>{
    Ok((RetirementDemand{copy_bytes:a.0.copy_bytes.checked_add(b.0.copy_bytes).ok_or_else(fault)?,capacity_bytes:a.0.capacity_bytes.checked_add(b.0.capacity_bytes).ok_or_else(fault)?,release_bytes:a.0.release_bytes.checked_add(b.0.release_bytes).ok_or_else(fault)?,depth:a.0.depth.max(b.0.depth),..Default::default()},a.1.checked_add(b.1).ok_or_else(fault)?))
}
fn fault()->ValueError{ValueError::invariant("Store replacement equality action or source changed")}
