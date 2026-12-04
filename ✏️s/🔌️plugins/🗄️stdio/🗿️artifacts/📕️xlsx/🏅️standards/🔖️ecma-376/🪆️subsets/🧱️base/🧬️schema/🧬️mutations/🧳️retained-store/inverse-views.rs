//! 🪢 Original worksheet and admitted replacement views for retained inversion.
use crate::RootSelection;
use semio_framework_value::{RetainedAllocationEffect,RetainedCloneProgress,RetainedWorkOutcome,RetirementDemand,ValueError,retained_clone::{OriginalEffectCallbackMode,OriginalEffectInvocationIdentity,OriginalSourceTurnIdentity,RetainedCloneRef,retained_clone_grant_admits}};
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::{diff::XlsxDiff,snapshot::XlsxSnapshot};
use semio_s_artifact_stdio_xlsx_base_retained_inverse::{SetCellReplacementSource,SetCellProjectionReceipt,SelectedCellProjectionReceipt,ReplacementSelectionSources,ReplacementDiffBinding,ReplacementInverseSources,StoreCellSource,set_cell_projection_action_quote,project_set_cell_action,recover_set_cell_action,selected_cell_projection_action_quote,project_selected_cell_action,recover_selected_cell_action,reborrow_set_cell_sources};
use std::mem::size_of;
type Id=(u64,usize,usize,usize);
/// 🧾 Keeps the exact paid original and admitted views for one native invocation.
#[derive(Clone,Copy,PartialEq,Eq)]
pub struct ReplacementInverseViewsReceipt {
    invocation:OriginalEffectInvocationIdentity,turn:OriginalSourceTurnIdentity,diff:Id,
    mutation:SetCellProjectionReceipt,cell:SelectedCellProjectionReceipt,worksheet:Id,after:Id,path:[usize;3],
}
/// 📏 Quotes all original view projections and the fixed replay receipt.
pub fn replacement_inverse_views_quote<M>(authored:bool)->Result<(RetirementDemand,u64),ValueError>{
    add(add(add(set_cell_projection_action_quote::<M>(authored)?,selected_cell_projection_action_quote(!authored)?)?,
        (StoreCellSource::root_demand(),StoreCellSource::root_work()?))?,
        add((ReplacementDiffBinding::projection_demand(),ReplacementDiffBinding::projection_work()?),(fixed(size_of::<Option<ReplacementInverseViewsReceipt>>()),1))?)
}
/// 📏 Borrows the verified original views solely for a read-only child quote.
pub fn quote_replacement_inverse_views<'a,M:SetCellReplacementSource,R>(
    selection:&RootSelection,snapshot:RetainedCloneRef<'a,XlsxSnapshot>,mutation:RetainedCloneRef<'a,M>,
    binding:&ReplacementDiffBinding,diff:RetainedCloneRef<'a,XlsxDiff>,quote:impl for<'view> FnOnce(ReplacementInverseSources<'view>)->Result<R,ValueError>,
)->Result<R,ValueError>{
    let(fields,authored)=reborrow_set_cell_sources(mutation)?;
    let sources=match authored{Some(node)=>ReplacementSelectionSources::Authored(node),None=>ReplacementSelectionSources::Reconstructed(fields)};
    let target=selection.selected().ok_or_else(fault)?.accepted(snapshot,sources)?;
    let address=fields.address();let path=target.position_in(snapshot,address).ok_or_else(fault)?.path;
    quote(ReplacementInverseSources{snapshot,selection:sources,address,worksheet:target.reborrow_root(snapshot,address)?,before:target.reborrow_node(snapshot,address)?,after:binding.reborrow(address,diff)?,path})
}
/// 📥 Pays for the three exact original/admitted views and stamps their invocation.
pub fn project_replacement_inverse_views<'a,M:SetCellReplacementSource>(
    selection:&RootSelection,snapshot:RetainedCloneRef<'a,XlsxSnapshot>,mutation:RetainedCloneRef<'a,M>,
    binding:&ReplacementDiffBinding,diff:RetainedCloneRef<'a,XlsxDiff>,effect:&mut RetainedAllocationEffect<'_>,
)->RetainedWorkOutcome<Option<(ReplacementInverseSources<'a>,ReplacementInverseViewsReceipt,RetainedCloneProgress)>>{
    let before=effect.performed_work();
    let result=(||{
        selection.check_sources(mutation,snapshot,effect)?;
        let invocation=effect.invocation().ok_or_else(fault)?;
        if invocation.mode()!=OriginalEffectCallbackMode::Receive{return Err(fault());}
        let action=invocation.identity();let turn=effect.work_source_turn().ok_or_else(fault)?;
        let authored=selection.is_authored().ok_or_else(fault)?;
        let quote=replacement_inverse_views_quote::<M>(authored)?;
        if !retained_clone_grant_admits(effect.grant(),quote.0)||effect.remaining_work_units()?<quote.1{return Ok(None);}
        let(fields,node,mutation_receipt,mut mark)=project_set_cell_action(mutation,authored,effect).result?.ok_or_else(fault)?;
        let sources=match node{Some(node)=>ReplacementSelectionSources::Authored(node),None=>ReplacementSelectionSources::Reconstructed(fields)};
        let target=selection.selected().ok_or_else(fault)?.accepted(snapshot,sources).map_err(|e|carry(e,mark))?;
        let address=fields.address();let path=target.position_in(snapshot,address).ok_or_else(||fault().with_retained_progress(mark))?.path;
        let(cell,cell_receipt,p)=project_selected_cell_action(selection.selected().ok_or_else(fault)?,snapshot,sources,effect).result.map_err(|e|carry(e,mark))?.ok_or_else(||fault().with_retained_progress(mark))?;
        mark=mark.checked_add(p)?;let original=cell.original();
        let root_work=StoreCellSource::root_work()?;
        if !effect.performed(root_work).map_err(|e|carry(e,mark))?{return Err(fault().with_retained_progress(mark));}
        let root=target.project_root(snapshot,address,effect.grant(),root_work);
        if root.work!=u128::from(root_work){return Err(carry(root.result.err().unwrap_or_else(fault),mark));}
        let(worksheet,p)=root.result.map_err(|e|carry(e,mark))?.ok_or_else(||fault().with_retained_progress(mark))?;mark=mark.checked_add(p)?;
        let(after,p)=binding.project(address,diff,effect).result.map_err(|e|carry(e,mark))?.ok_or_else(||fault().with_retained_progress(mark))?;mark=mark.checked_add(p)?;
        if !effect.performed(1).map_err(|e|carry(e,mark))?{return Err(fault().with_retained_progress(mark));}
        mark.copied_bytes=mark.copied_bytes.checked_add(size_of::<Option<ReplacementInverseViewsReceipt>>()).ok_or_else(fault)?;
        let receipt=ReplacementInverseViewsReceipt{invocation:action,turn,diff:diff.reference_identity(),mutation:mutation_receipt,cell:cell_receipt,worksheet:worksheet.reference_identity(),after:after.reference_identity(),path};
        Ok(Some((ReplacementInverseSources{snapshot,selection:sources,address,worksheet,before:original,after,path},receipt,mark)))
    })();RetainedWorkOutcome{result,work:effect.performed_work()-before}
}
/// 🔁 Reborrows only the exact views paid on the same pending original action.
pub fn recover_replacement_inverse_views<'a,M:SetCellReplacementSource>(
    receipt:&ReplacementInverseViewsReceipt,selection:&RootSelection,snapshot:RetainedCloneRef<'a,XlsxSnapshot>,mutation:RetainedCloneRef<'a,M>,
    binding:&ReplacementDiffBinding,diff:RetainedCloneRef<'a,XlsxDiff>,effect:&RetainedAllocationEffect<'_>,
)->Result<ReplacementInverseSources<'a>,ValueError>{
    selection.check_sources(mutation,snapshot,effect)?;
    let invocation=effect.invocation().ok_or_else(fault)?;
    if invocation.mode()!=OriginalEffectCallbackMode::Recover||invocation.identity()!=receipt.invocation||effect.work_source_turn()!=Some(receipt.turn)||diff.reference_identity()!=receipt.diff{return Err(fault());}
    let(fields,node)=recover_set_cell_action(&receipt.mutation,mutation,effect)?;
    let sources=match node{Some(node)=>ReplacementSelectionSources::Authored(node),None=>ReplacementSelectionSources::Reconstructed(fields)};
    let selected=selection.selected().ok_or_else(fault)?;
    let original=recover_selected_cell_action(&receipt.cell,selected,snapshot,sources,effect)?.original();
    let target=selected.accepted(snapshot,sources)?;let address=fields.address();
    let path=target.position_in(snapshot,address).ok_or_else(fault)?.path;
    let worksheet=target.reborrow_root(snapshot,address)?;let after=binding.reborrow(address,diff)?;
    if path!=receipt.path||worksheet.reference_identity()!=receipt.worksheet||after.reference_identity()!=receipt.after{return Err(fault());}
    Ok(ReplacementInverseSources{snapshot,selection:sources,address,worksheet,before:original,after,path})
}
fn add(a:(RetirementDemand,u64),b:(RetirementDemand,u64))->Result<(RetirementDemand,u64),ValueError>{
    Ok((RetirementDemand{copy_bytes:a.0.copy_bytes.checked_add(b.0.copy_bytes).ok_or_else(fault)?,capacity_bytes:a.0.capacity_bytes.checked_add(b.0.capacity_bytes).ok_or_else(fault)?,release_bytes:a.0.release_bytes.checked_add(b.0.release_bytes).ok_or_else(fault)?,depth:a.0.depth.max(b.0.depth),..Default::default()},a.1.checked_add(b.1).ok_or_else(fault)?))
}
fn fixed(copy_bytes:usize)->RetirementDemand{RetirementDemand{copy_bytes,depth:1,..Default::default()}}
fn carry(e:ValueError,p:RetainedCloneProgress)->ValueError{{ let retained = p.saturating_add(e.retained_progress()); e.with_retained_progress(retained) }}
fn fault()->ValueError{ValueError::invariant("Store replacement inverse source or action changed")}
