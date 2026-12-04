//! 🔁 Same-action replay of paid original SetCell projections.
use super::{NumericReplacementDraftSources, ReplacementDraftSources, ReplacementSelectionSources, StoreReplacementSelection, SetCellReplacementSource, SetCellReplacementSources, project_set_cell_replacement_sources, replacement_source_quote, set_cell_replacement_source_quote};
use super::replacement_source::{combine, funded, fault};
use super::replacement_selection::Sources;
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::snapshot::XlsxSnapshot;
use semio_s_artifact_stdio_xml::schema::snapshot::XmlNode;
use std::mem::size_of;
use semio_framework_value::{RetainedAllocationEffect, RetainedCloneProgress, RetainedWorkOutcome, RetirementDemand, ValueError, retained_clone::{OriginalEffectCallbackMode, OriginalEffectInvocationIdentity, OriginalSourceTurnIdentity, RetainedCloneRef}};

/// 🧾 Records paid projections for one original action.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct SetCellProjectionReceipt {
    invocation: OriginalEffectInvocationIdentity,
    turn: OriginalSourceTurnIdentity,
    mutation: (u64,usize,usize,usize), fields: [(u64,usize,usize,usize);4],
    authored: Option<(u64,usize,usize,usize)>,
}
/// 📏 Quotes original projections and same-action receipt custody.
pub fn set_cell_projection_action_quote<M>(authored:bool)->Result<(RetirementDemand,u64),ValueError>{
    let source=if authored {replacement_source_quote::<M>()?} else {set_cell_replacement_source_quote::<M>()?};
    combine([source,(RetirementDemand{copy_bytes:std::mem::size_of::<Option<SetCellProjectionReceipt>>(),depth:1,..Default::default()},1)])
}
/// 📥 Pays for projections and stamps the exact Receive invocation.
pub fn project_set_cell_action<'a,M:SetCellReplacementSource>(
    mutation:RetainedCloneRef<'a,M>, authored:bool, effect:&mut RetainedAllocationEffect<'_>,
)->RetainedWorkOutcome<Option<(SetCellReplacementSources<'a>,Option<ReplacementDraftSources<'a>>,SetCellProjectionReceipt,RetainedCloneProgress)>>{
    let before=effect.performed_work();
    let result=(||{
        let (action, turn) = action_source(effect, OriginalEffectCallbackMode::Receive)?;
        let quote=set_cell_projection_action_quote::<M>(authored)?;
        if !funded(effect,quote.0,quote.1)? {return Ok(None);}
        let (fields,mut mark)=project_set_cell_replacement_sources(mutation,effect).result?.ok_or_else(fault)?;
        if authored==fields.requires_reconstruction(){return Err(fault().with_retained_progress(mark));}
        let node=if authored {
            let (node,paid)=fields.authored(effect).result.map_err(|e|{ let retained = mark.saturating_add(e.retained_progress()); e.with_retained_progress(retained) })?.ok_or_else(fault)?;
            mark=mark.checked_add(paid)?;Some(node)
        }else{None};
        if !effect.performed(1)? {return Err(fault().with_retained_progress(mark));}
        mark.copied_bytes=mark.copied_bytes.checked_add(std::mem::size_of::<Option<SetCellProjectionReceipt>>()).ok_or_else(fault)?;
        let receipt=SetCellProjectionReceipt{invocation:action,turn,mutation:mutation.reference_identity(),fields:fields.identities(),authored:node.map(|s|s.node.reference_identity())};
        Ok(Some((fields,node,receipt,mark)))
    })();
    RetainedWorkOutcome{result,work:effect.performed_work()-before}
}
/// 🔁 Reborrows the exact paid fields on the same Recover action without new Work.
pub fn recover_set_cell_action<'a,M:SetCellReplacementSource>(
    receipt:&SetCellProjectionReceipt,mutation:RetainedCloneRef<'a,M>,effect:&RetainedAllocationEffect<'_>,
)->Result<(SetCellReplacementSources<'a>,Option<ReplacementDraftSources<'a>>),ValueError>{
    if action_source(effect, OriginalEffectCallbackMode::Recover)? != (receipt.invocation, receipt.turn)
        || mutation.reference_identity() != receipt.mutation { return Err(fault()); }
    let fields = reborrow_set_cell(mutation)?;
    if fields.identities()!=receipt.fields{return Err(fault());}
    let authored=if let Some(expected)=receipt.authored {
        let authored = reborrow_authored(fields)?;
        if authored.node.reference_identity() != expected { return Err(fault()); }
        Some(authored)
    }else{
        if !fields.requires_reconstruction(){return Err(fault());}None
    };
    Ok((fields,authored))
}

/// 🌿 The selected original node for authored equality or an exact numeric draft.
#[derive(Clone, Copy)]
pub enum SelectedCellProjection<'a> {
    Authored(RetainedCloneRef<'a, XmlNode>),
    Reconstructed(NumericReplacementDraftSources<'a>),
}

impl<'a> SelectedCellProjection<'a> {
    /// 🪢 Borrows the exact selected worksheet cell in either input mode.
    pub fn original(self) -> RetainedCloneRef<'a, XmlNode> {
        match self { Self::Authored(original) => original, Self::Reconstructed(input) => input.original }
    }
}

/// 🧾 Records one paid selected-cell projection for an interrupted native action.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct SelectedCellProjectionReceipt {
    invocation: OriginalEffectInvocationIdentity,
    turn: OriginalSourceTurnIdentity,
    snapshot: (u64, usize, usize, usize),
    original: (u64, usize, usize, usize),
    sources: Sources,
}

/// 📏 Quotes the original cell projection and one same-action replay receipt.
pub fn selected_cell_projection_action_quote(reconstructed: bool) -> Result<(RetirementDemand, u64), ValueError> {
    let source = if reconstructed { StoreReplacementSelection::numeric_draft_sources_quote()? }
        else { StoreReplacementSelection::original_node_quote()? };
    combine([source, (RetirementDemand { copy_bytes: selection_receipt_bytes(), depth: 1, ..Default::default() }, 1)])
}

/// 📥 Pays for the selected original cell and stamps its exact Receive invocation.
pub fn project_selected_cell_action<'a>(
    selection: &StoreReplacementSelection, snapshot: RetainedCloneRef<'a, XlsxSnapshot>,
    sources: ReplacementSelectionSources<'a>, effect: &mut RetainedAllocationEffect<'_>,
) -> RetainedWorkOutcome<Option<(SelectedCellProjection<'a>, SelectedCellProjectionReceipt, RetainedCloneProgress)>> {
    let before = effect.performed_work();
    let result = (|| {
        let (action, turn) = action_source(effect, OriginalEffectCallbackMode::Receive)?;
        let quote = selected_cell_projection_action_quote(matches!(sources, ReplacementSelectionSources::Reconstructed(_)))?;
        if !funded(effect, quote.0, quote.1)? { return Ok(None); }
        let binding = sources.binding()?;
        let (input, mut mark) = match sources {
            ReplacementSelectionSources::Authored(_) => {
                let (original, mark) = selection.original_node(snapshot, sources, effect).result?.ok_or_else(fault)?;
                (SelectedCellProjection::Authored(original), mark)
            }
            ReplacementSelectionSources::Reconstructed(mutation) => {
                let (numeric, mark) = selection.numeric_draft_sources(snapshot, mutation, effect).result?.ok_or_else(fault)?;
                (SelectedCellProjection::Reconstructed(numeric), mark)
            }
        };
        if !effect.performed(1)? { return Err(fault().with_retained_progress(mark)); }
        mark.copied_bytes = mark.copied_bytes.checked_add(selection_receipt_bytes()).ok_or_else(fault)?;
        let receipt = SelectedCellProjectionReceipt {
            invocation: action, turn, snapshot: snapshot.reference_identity(),
            original: input.original().reference_identity(), sources: binding,
        };
        Ok(Some((input, receipt, mark)))
    })();
    RetainedWorkOutcome { result, work: effect.performed_work() - before }
}

/// 🔁 Reborrows the exact selected cell only for the same suspended native action.
pub fn recover_selected_cell_action<'a>(
    receipt: &SelectedCellProjectionReceipt, selection: &StoreReplacementSelection,
    snapshot: RetainedCloneRef<'a, XlsxSnapshot>, sources: ReplacementSelectionSources<'a>,
    effect: &RetainedAllocationEffect<'_>,
) -> Result<SelectedCellProjection<'a>, ValueError> {
    if action_source(effect, OriginalEffectCallbackMode::Recover)? != (receipt.invocation, receipt.turn)
        || snapshot.reference_identity() != receipt.snapshot || sources.binding()? != receipt.sources { return Err(fault()); }
    let target = selection.accepted(snapshot, sources)?;
    let original = target.reborrow_node(snapshot, sources.address())?;
    if original.reference_identity() != receipt.original { return Err(fault()); }
    Ok(match sources {
        ReplacementSelectionSources::Authored(_) => SelectedCellProjection::Authored(original),
        ReplacementSelectionSources::Reconstructed(mutation) => SelectedCellProjection::Reconstructed(NumericReplacementDraftSources { original, mutation }),
    })
}

fn selection_receipt_bytes() -> usize {
    size_of::<Option<SelectedCellProjectionReceipt>>() + size_of::<SelectedCellProjection<'_>>()
}

/// 📏 Quotes the current draft using temporary, read-only original source views.
pub fn quote_replacement_draft_from_roots<'a,M:SetCellReplacementSource>(
    selection:&super::StoreReplacementSelection,
    snapshot:RetainedCloneRef<'a,semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::snapshot::XlsxSnapshot>,
    mutation:RetainedCloneRef<'a,M>,draft:&super::StoreReplacementDraft,body:usize,maximum:u64,
)->Result<(RetirementDemand,u64),ValueError>{
    let fields = reborrow_set_cell(mutation)?;
    if fields.requires_reconstruction(){
        let target=selection.accepted(snapshot,super::ReplacementSelectionSources::Reconstructed(fields))?;
        let original=target.reborrow_node(snapshot,fields.address)?;
        draft.demand(super::NumericReplacementDraftSources{original,mutation:fields},body,maximum)
    }else{
        let sources = reborrow_authored(fields)?;
        selection.accepted(snapshot,sources)?;
        draft.demand(sources,body,maximum)
    }
}

fn action_source(effect: &RetainedAllocationEffect<'_>, mode: OriginalEffectCallbackMode) -> Result<(OriginalEffectInvocationIdentity, OriginalSourceTurnIdentity), ValueError> {
    let invocation = effect.invocation().ok_or_else(fault)?;
    if invocation.mode() != mode { return Err(fault()); }
    Ok((invocation.identity(), effect.work_source_turn().ok_or_else(fault)?))
}

fn reborrow_set_cell<M: SetCellReplacementSource>(mutation: RetainedCloneRef<'_, M>) -> Result<SetCellReplacementSources<'_>, ValueError> {
    let address = mutation.try_project(0, |source| source.replacement_fields().map(|f| f.address).ok_or_else(fault))?;
    let part_path = address.project(0, |address| &address.part_path);
    let value = mutation.try_project(1, |source| source.replacement_fields().map(|f| f.value).ok_or_else(fault))?;
    let node = mutation.try_project(2, |source| source.replacement_fields().map(|f| f.node).ok_or_else(fault))?;
    Ok(SetCellReplacementSources { address, part_path, value, node })
}

fn reborrow_authored(fields: SetCellReplacementSources<'_>) -> Result<ReplacementDraftSources<'_>, ValueError> {
    let node = fields.node.try_project(0, |slot| slot.as_ref().ok_or_else(fault))?;
    Ok(ReplacementDraftSources { address: fields.address, part_path: fields.part_path, node })
}

/// 📏 Borrows original SetCell fields for a read-only quote or original-action replay.
pub fn reborrow_set_cell_sources<'a,M:SetCellReplacementSource>(mutation:RetainedCloneRef<'a,M>)->Result<(SetCellReplacementSources<'a>,Option<ReplacementDraftSources<'a>>),ValueError>{
    let address=mutation.try_project(0,|s|s.replacement_fields().map(|f|f.address).ok_or_else(fault))?;
    let part_path=address.project(0,|a|&a.part_path);
    let value=mutation.try_project(1,|s|s.replacement_fields().map(|f|f.value).ok_or_else(fault))?;
    let node=mutation.try_project(2,|s|s.replacement_fields().map(|f|f.node).ok_or_else(fault))?;
    let fields=SetCellReplacementSources{address,part_path,value,node};
    let authored=if fields.requires_reconstruction(){None}else{Some(ReplacementDraftSources{address,part_path,node:node.try_project(0,|slot|slot.as_ref().ok_or_else(fault))?})};
    Ok((fields,authored))
}

/// 📏 Quotes authored XML equality through non-escaping original source views.
pub fn quote_replacement_equality_from_roots<'a,M:SetCellReplacementSource>(
    selection:&StoreReplacementSelection,snapshot:RetainedCloneRef<'a,XlsxSnapshot>,
    mutation:RetainedCloneRef<'a,M>,owner:&super::StoreReplacementEquality,body:usize,maximum:u64,
)->Result<(RetirementDemand,u64),ValueError>{
    let address=mutation.try_project(0,|s|s.replacement_fields().map(|f|f.address).ok_or_else(fault))?;
    let part_path=address.project(0,|a|&a.part_path);
    let node=mutation.try_project(2,|s|s.replacement_fields().map(|f|f.node).ok_or_else(fault))?
        .try_project(0,|slot|slot.as_ref().ok_or_else(fault))?;
    let sources=ReplacementDraftSources{address,part_path,node};
    let original=selection.accepted(snapshot,sources)?.reborrow_node(snapshot,address)?;
    owner.advance_quote(original,node,body,maximum)
}
