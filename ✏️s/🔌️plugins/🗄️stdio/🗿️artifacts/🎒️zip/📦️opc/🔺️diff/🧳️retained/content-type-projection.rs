//! 🪪 Paid projections of an authorized authored OPC content-type row.
use semio_framework_value::{RetainedAllocationEffect,RetainedCloneProgress,RetainedWorkOutcome,RetirementDemand,ValueError,retained_clone::{RetainedCloneRef,retained_clone_grant_admits}};
use super::{OpcContentTypeEdit,OpcContentTypeList,retained_content_type::{OpcContentTypeIndexEdit,OpcContentTypePreflight,OpcContentTypePreflightSource}};
use std::mem::size_of;

/// 🪢 Exact authored name and value aliases for one authenticated insert or modification.
pub struct AuthoredContentTypeText<'a>{pub list:OpcContentTypeList,pub edit:OpcContentTypeIndexEdit,pub name:RetainedCloneRef<'a,String>,pub value:RetainedCloneRef<'a,String>}
/// 📏 Quotes two original projections and the authenticated typed result header.
pub fn authored_content_type_quote<D:OpcContentTypePreflightSource>()->Result<(RetirementDemand,u64),ValueError>{
    let projection=RetainedCloneRef::<D>::projection_demand::<String>();let work=RetainedCloneRef::<D>::projection_work_demand(2)?;
    Ok((RetirementDemand{copy_bytes:projection.copy_bytes.checked_mul(2).and_then(|n|n.checked_add(size_of::<AuthoredContentTypeText<'_>>())).ok_or_else(fault)?,capacity_bytes:projection.capacity_bytes.checked_mul(2).ok_or_else(fault)?,release_bytes:projection.release_bytes.checked_mul(2).ok_or_else(fault)?,depth:projection.depth.max(1),..Default::default()},work.checked_mul(2).and_then(|n|n.checked_add(1)).ok_or_else(fault)?))
}
/// 📤 Projects only the name and value of the exact lower-proof-authorized original edit.
pub fn project_authored_content_type<'a,D:OpcContentTypePreflightSource>(proof:&OpcContentTypePreflight,diff:RetainedCloneRef<'a,D>,base:RetainedCloneRef<'_,D::Base>,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<(AuthoredContentTypeText<'a>,RetainedCloneProgress)>>{
    let before=effect.performed_work();let mut receipt=RetainedCloneProgress::default();let result=(||{
        let(demand,work)=authored_content_type_quote::<D>()?;if !retained_clone_grant_admits(effect.grant(),demand)||effect.remaining_work_units()?<work{return Ok(None)}
        let edit=proof.authorized(diff,base,effect)?.ok_or_else(fault)?;if !matches!(edit,OpcContentTypeIndexEdit::Insert(_)|OpcContentTypeIndexEdit::Modify(_)){return Err(fault())}
        let(list,_)=diff.get().content_type_diff().and_then(|opc|opc.single_content_type_edit()).ok_or_else(fault)?;
        if !effect.performed(1)?{return Ok(None)}receipt=RetainedCloneProgress{copied_items:1,copied_bytes:size_of::<AuthoredContentTypeText<'_>>(),..Default::default()};
        let(name,p)=project(diff,0,effect).map_err(|e|combine(e,receipt))?;receipt=joined(receipt,p);
        let(value,p)=project(diff,1,effect).map_err(|e|combine(e,receipt))?;receipt=joined(receipt,p);
        Ok(Some((AuthoredContentTypeText{list,edit,name,value},receipt)))
    })();RetainedWorkOutcome{result,work:effect.performed_work()-before}
}
fn project<'a,D:OpcContentTypePreflightSource>(source:RetainedCloneRef<'a,D>,field:usize,effect:&mut RetainedAllocationEffect<'_>)->Result<(RetainedCloneRef<'a,String>,RetainedCloneProgress),ValueError>{
    let work=RetainedCloneRef::<D>::projection_work_demand(2)?;if !effect.performed(work)?{return Err(fault())}
    let turn=source.project_paid(field,2,work,effect.grant(),|value|{let row=value.content_type_diff().and_then(|opc|opc.single_content_type_edit()).ok_or_else(fault).and_then(|(_,edit)|match(edit,field){(OpcContentTypeEdit::Insert(row),0)=>Ok(&row.row.name),(OpcContentTypeEdit::Insert(row),1)=>Ok(&row.row.content_type),(OpcContentTypeEdit::Modify(row),0)=>Ok(&row.id),(OpcContentTypeEdit::Modify(row),1)=>row.patch.content_type.as_ref().ok_or_else(fault),_=>Err(fault())});RetainedWorkOutcome{result:row,work:2}});
    if turn.work!=u128::from(work){return Err(turn.result.err().unwrap_or_else(fault))}turn.result?.ok_or_else(fault)
}
fn combine(error:ValueError,receipt:RetainedCloneProgress)->ValueError{let progress=joined(receipt,error.retained_progress());error.with_retained_progress(progress)}
fn fault()->ValueError{ValueError::invariant("authored content type projection requires the original authorized row")}

fn joined(a:RetainedCloneProgress,b:RetainedCloneProgress)->RetainedCloneProgress{RetainedCloneProgress{copied_items:a.copied_items.max(b.copied_items).min(1),..a.saturating_add(b)}}
