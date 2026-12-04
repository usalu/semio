//! ⚙️ Drives one replacement draft on its exact paid native action.
use crate::RootSelection;
use semio_framework_replication_retained::retained::{Done,Reply};
use semio_framework_value::{RetainedAllocationEffect,RetainedCloneProgress,RetainedCloneStep,RetirementDemand,ValueError,retained_clone::{OriginalEffectCallbackMode,OriginalEffectInvocationIdentity,RetainedCloneRef,retained_clone_grant_admits}};
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::snapshot::XlsxSnapshot;
use semio_s_artifact_stdio_xlsx_base_retained_inverse::{SetCellReplacementSource,SetCellProjectionReceipt,SelectedCellProjectionReceipt,SelectedCellProjection,ReplacementSelectionSources,ReplacementDraftInput,StoreReplacementDraft,set_cell_projection_action_quote,project_set_cell_action,recover_set_cell_action,selected_cell_projection_action_quote,project_selected_cell_action,recover_selected_cell_action,quote_replacement_draft_from_roots};
use std::mem::size_of;

#[derive(Clone,Copy,PartialEq,Eq)]
struct Receipt { invocation:OriginalEffectInvocationIdentity, projection:SetCellProjectionReceipt, cell:Option<SelectedCellProjectionReceipt>, paid:RetainedCloneProgress, child_maximum:u64 }
/// 🪢 Retains the exact paid projections and native reply across interruption.
#[derive(Default)]
pub struct ReplacementDraftDrive { receipt:Option<Receipt> }
impl ReplacementDraftDrive {
    /// ⏳ Reports whether an original child action still needs its recovery callback.
    pub fn pending(&self)->bool{self.receipt.is_some()}
    /// 📏 Quotes original projections, resident receipt and one exact draft operation.
    pub fn quote<'a,M:SetCellReplacementSource>(&self,selection:&RootSelection,snapshot:RetainedCloneRef<'a,XlsxSnapshot>,mutation:RetainedCloneRef<'a,M>,draft:&StoreReplacementDraft,body:usize,maximum:u64)->Result<(RetirementDemand,u64),ValueError>{
        if self.pending(){return Err(fault());}
        let authored=selection.is_authored().ok_or_else(fault)?;
        let mut projection=set_cell_projection_action_quote::<M>(authored)?;
        if !authored {projection=add(projection,selected_cell_projection_action_quote(true)?)?;}
        projection=add(projection,(fixed(size_of::<Option<Receipt>>()),1))?;
        let child_body=body.saturating_sub(projection.0.copy_bytes);
        let child_maximum=maximum.saturating_sub(projection.1);
        let child=quote_replacement_draft_from_roots(selection.selected().ok_or_else(fault)?,snapshot,mutation,draft,child_body,child_maximum)?;
        add(projection,child)
    }
    /// ⏭ Pays original projections once and forwards or recovers the same child invocation.
    pub fn advance_into<'reply,'a,M:SetCellReplacementSource>(
        &mut self,selection:&RootSelection,snapshot:RetainedCloneRef<'a,XlsxSnapshot>,mutation:RetainedCloneRef<'a,M>,
        draft:&mut StoreReplacementDraft,body:usize,maximum:u64,effect:&mut RetainedAllocationEffect<'_>,reply:Reply<'reply>,recover:bool,
    )->Result<Done<'reply>,ValueError>{
        selection.check_sources(mutation,snapshot,effect)?;
        let selected=selection.selected().ok_or_else(fault)?;
        let authored=selection.is_authored().ok_or_else(fault)?;
        let invocation=effect.invocation().ok_or_else(fault)?;
        if invocation.mode()!=if recover{OriginalEffectCallbackMode::Recover}else{OriginalEffectCallbackMode::Receive}{return Err(fault());}
        let identity=invocation.identity();
        if !recover {
            let (demand,work)=self.quote(selection,snapshot,mutation,draft,body,maximum)?;
            if work>maximum || effect.remaining_work_units()?<work || body<demand.copy_bytes || !retained_clone_grant_admits(effect.grant(),demand){
                return Ok(reply.complete(Ok(RetainedCloneStep::Progress(Default::default()))));
            }
        }
        let before=effect.performed_work();
        let (fields,authored_node,selected_cell,key)=if recover {
            let key=self.receipt.ok_or_else(fault)?;
            if key.invocation!=identity{return Err(fault());}
            let (fields,node)=recover_set_cell_action(&key.projection,mutation,effect)?;
            let cell=if let Some(receipt)=key.cell {
                Some(recover_selected_cell_action(&receipt,selected,snapshot,ReplacementSelectionSources::Reconstructed(fields),effect)?)
            }else{None};
            (fields,node,cell,key)
        }else{
            if self.pending(){return Err(fault());}
            let (fields,node,projection,mut paid)=project_set_cell_action(mutation,authored,effect).result?.ok_or_else(fault)?;
            let (cell,cell_receipt)=if authored {(None,None)}else{
                let (cell,receipt,mark)=project_selected_cell_action(selected,snapshot,ReplacementSelectionSources::Reconstructed(fields),effect).result
                    .map_err(|e|{ let retained = paid.saturating_add(e.retained_progress()); e.with_retained_progress(retained) })?.ok_or_else(fault)?;
                paid=paid.checked_add(mark)?;(Some(cell),Some(receipt))
            };
            if !effect.performed(1).map_err(|e|e.with_retained_progress(paid))?{return Err(fault().with_retained_progress(paid));}
            paid.copied_bytes=paid.copied_bytes.checked_add(size_of::<Option<Receipt>>()).ok_or_else(fault)?;
            let child_maximum=maximum.saturating_sub(u64::try_from(effect.performed_work().saturating_sub(before)).unwrap_or(u64::MAX)).min(effect.remaining_work_units()?);
            (fields,node,cell,Receipt{invocation:identity,projection,cell:cell_receipt,paid,child_maximum})
        };
        let sources=if authored {ReplacementSelectionSources::Authored(authored_node.ok_or_else(fault)?)}else{ReplacementSelectionSources::Reconstructed(fields)};
        let target=selected.accepted(snapshot,sources)?;
        let input=if authored {ReplacementDraftInput::Authored(authored_node.ok_or_else(fault)?)}else{
            match selected_cell.ok_or_else(fault)? {SelectedCellProjection::Reconstructed(input)=>ReplacementDraftInput::Numeric(input),_=>return Err(fault())}
        };
        let projection_bytes=key.paid.copied_bytes;
        let child_body=body.saturating_sub(projection_bytes);
        let paid=key.paid;
        let mut scope=reply.scope_mapped(&mut self.receipt,key,move |answer|{
            match answer {
                Ok(step)=>{let p=paid.saturating_add(step.progress());Ok(match step{RetainedCloneStep::Progress(_)=>RetainedCloneStep::Progress(p),RetainedCloneStep::Complete(_)=>RetainedCloneStep::Complete(p)})},
                Err(error)=>{let p=paid.saturating_add(error.retained_progress());Err(error.with_retained_progress(p))}
            }
        })?;
        let mut drive=|turn:&mut RetainedAllocationEffect<'_>|->Result<(),ValueError>{
            let done=draft.advance_into(target,input,child_body,key.child_maximum,turn,scope.borrow()?,recover)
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
fn fault()->ValueError{ValueError::invariant("Store replacement draft action or source changed")}
