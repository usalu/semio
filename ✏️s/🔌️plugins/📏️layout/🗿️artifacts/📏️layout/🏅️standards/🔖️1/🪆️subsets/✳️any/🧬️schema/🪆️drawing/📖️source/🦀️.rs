//! 📖️ Layout resolves only original member references into prepared genuine child read authority.
use crate::{LayoutDrawingMember,DrawingSourceAddress};
use crate::snapshot::LayoutSnapshot;
use semio_framework_io_ports::{ChildAdmissionAddress,ChildAdmissionProviderV1,ChildAdmissionRead};
use semio_framework_value::{RetirementDemand,ValueError,ValueRefusalKind,retained_clone::{RetainedCloneGrant,RetainedCloneProgress,retained_clone_grant_admits}};
fn invalid(message:&'static str)->ValueError{ValueError::literal(ValueRefusalKind::InvariantViolated,message)}
fn paid(error:ValueError,own:RetainedCloneProgress)->ValueError{let mut p=error.retained_progress();p.copied_items=p.copied_items.max(own.copied_items);p.copied_bytes=p.copied_bytes.saturating_add(own.copied_bytes);error.with_retained_progress(p)}
/// 🧭️ A source address selects exactly one parent-owned handle without reading authored text or current child content.
pub fn drawing_member_at(snapshot:&LayoutSnapshot,source:DrawingSourceAddress)->Result<Option<&LayoutDrawingMember>,ValueError>{match source{DrawingSourceAddress::Document=>Ok(snapshot.background_drawing.as_ref()),DrawingSourceAddress::Page(index)=>snapshot.pages.get(index).map(|page|page.background_drawing.as_ref()).ok_or_else(||invalid("Layout Drawing page source does not exist"))}}
pub struct DrawingReadAdvance<'a>{pub progress:RetainedCloneProgress,pub done:bool,pub read:Option<ChildAdmissionRead<'a>>}
/// 🎟️ Fixed metadata dispatch is independent of authored child size and never constructs its own grant.
pub fn drawing_read_demand()->RetirementDemand{RetirementDemand{copy_bytes:std::mem::size_of::<DrawingReadAdvance<'static>>()*2+std::mem::size_of::<ChildAdmissionAddress>()*2,depth:1,..Default::default()}}
/// 🛂️ The exact original handle address was qualified against full edge fields before its provider ordinal became usable.
pub fn drawing_read_at<'a>(snapshot:&LayoutSnapshot,source:DrawingSourceAddress,provider:&'a dyn ChildAdmissionProviderV1,address:ChildAdmissionAddress,g:RetainedCloneGrant)->Result<DrawingReadAdvance<'a>,ValueError>{let d=drawing_read_demand();if !retained_clone_grant_admits(g,d){return Ok(DrawingReadAdvance{progress:Default::default(),done:false,read:None})}let progress=RetainedCloneProgress{copied_items:1,copied_bytes:d.copy_bytes,..Default::default()};let member=drawing_member_at(snapshot,source).map_err(|error|paid(error,progress))?;let Some(member)=member else{return Ok(DrawingReadAdvance{progress,done:true,read:None})};if address.expected_reference_identity()!=&member.handle as*const _ as usize{return Err(invalid("Layout Drawing original expected member reference changed").with_retained_progress(progress))}let read=provider.read(address).map_err(|error|paid(error,progress))?;Ok(DrawingReadAdvance{progress,done:true,read:Some(read)})}



/// 🪆️ One borrowed candidate edge; the caller retains and authenticates its source.
pub struct PageDrawingEdgeAdvance<'a>{pub progress:RetainedCloneProgress,pub done:bool,pub edge:Option<semio_framework_schema_composition::PostApplyEdgeRef<'a>>}
/// 📏️ Quotes the fixed-size borrowed result without allocating or scanning pages.
pub fn page_drawing_edge_demand()->RetirementDemand{RetirementDemand{copy_bytes:2*std::mem::size_of::<PageDrawingEdgeAdvance<'static>>(),depth:1,..Default::default()}}
/// 🔎️ Borrows only the exact indexed page and its original Drawing member.
pub fn page_drawing_edge_at<'a>(snapshot:&'a LayoutSnapshot,entry_index:u32,expected_entry_id:&str,g:RetainedCloneGrant,maximum_work:u64)->semio_framework_value::RetainedWorkOutcome<PageDrawingEdgeAdvance<'a>>{
 let d=page_drawing_edge_demand();let required=1u64.saturating_add(expected_entry_id.len().min(256) as u64);
 if g.maximum_items==0||!retained_clone_grant_admits(g,d)||maximum_work<required{return semio_framework_value::RetainedWorkOutcome{result:Ok(PageDrawingEdgeAdvance{progress:Default::default(),done:false,edge:None}),work:0}}
 let progress=RetainedCloneProgress{copied_items:1,copied_bytes:d.copy_bytes,..Default::default()};
 let edge=(||{if expected_entry_id.is_empty()||expected_entry_id.len()>256{return None}let index=usize::try_from(entry_index).ok()?;let page=snapshot.pages.get(index)?;if page.id != expected_entry_id{return None}let member=drawing_member_at(snapshot, DrawingSourceAddress::Page(index)).ok()??;let handle=&member.handle;Some(semio_framework_schema_composition::PostApplyEdgeRef{owner:"",slot:"pages",entry_id:&page.id,entry_index,child:semio_framework_schema_composition::ChildRefFields{child_id:&handle.child_id,artifact_id:&handle.target.artifact_id,artifact_kind:&handle.target.dialect.artifact_kind,standard:&handle.target.dialect.standard,subset:&handle.target.dialect.subset}})})();
 semio_framework_value::RetainedWorkOutcome{result:Ok(PageDrawingEdgeAdvance{progress,done:true,edge}),work:u128::from(required)}
}

#[path="🧷️reference/🦀️.rs"]pub mod reference;
pub use reference::LAYOUT_DRAWING_REFERENCE_LENDER;
