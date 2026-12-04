//! 🧮 Fixed-capacity assembly of an authenticated calculation edit and inverse.
use semio_framework_value::{RetainedAllocationEffect,RetainedCloneProgress,RetainedWorkOutcome,RetirementDemand,ValueError,retained_clone::{OriginalSourceTurnIssuerIdentity,RetainedCloneRef,retained_clone_grant_admits}};
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::diff::{XlsxDiff,XlsxXmlPartDiff,XlsxXmlPartModification,XlsxXmlPartsDelta};
use semio_s_artifact_stdio_xml::schema::{diff::{XmlChildAdded,XmlChildModified,XmlChildrenDiff,XmlDiff,XmlElementDiff,XmlNodeDiff},snapshot::XmlNode};
use std::mem::size_of;

/// 🔄 Constructs the canonical inverse by moving the already-paid fields.
pub trait CalculationInverse:Sized{fn inverse_calculation(path:String,node:Option<XmlNode>,index:Option<usize>)->Self;}
/// 🎯 Identifies a completed equality-aware calculation decision.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]pub enum CalculationDecision{NoChange,Insert(usize),Remove(usize),Replace(usize)}
type Identity=(u64,usize,usize,usize);
/// 📦 Holds producer-owned copies and preallocated destination vectors until publication or cleanup.
pub(crate) struct CalculationFrameInputs<M>{pub(crate) decision:CalculationDecision,pub(crate) mutation:Identity,pub(crate) root:Identity,pub(crate) issuer:OriginalSourceTurnIssuerIdentity,pub(crate) diff_path:Option<String>,pub(crate) inverse_path:Option<String>,pub(crate) authored:Option<XmlNode>,pub(crate) previous:Option<XmlNode>,pub(crate) added:Option<Vec<XmlChildAdded>>,pub(crate) modified:Option<Vec<XmlChildModified>>,pub(crate) removed:Option<Vec<usize>>,pub(crate) parts:Option<Vec<XlsxXmlPartModification>>,pub(crate) inverse:Option<Vec<M>>}
/// 📏 Quotes fixed metadata movement after the producer has already paid for all allocations.
pub(crate) fn calculation_frame_quote<M>()->(RetirementDemand,u64){let copy=size_of::<CalculationFrameInputs<M>>()+size_of::<XlsxDiff>()+size_of::<XlsxXmlPartsDelta>()+size_of::<XlsxXmlPartModification>()+size_of::<XlsxXmlPartDiff>()+size_of::<XmlDiff>()+size_of::<XmlNodeDiff>()+size_of::<XmlElementDiff>()+size_of::<XmlChildrenDiff>()+size_of::<XmlChildAdded>()+size_of::<XmlChildModified>()+size_of::<usize>()+size_of::<M>()+2*size_of::<Option<XlsxDiff>>()+2*size_of::<Option<Vec<M>>>();(RetirementDemand{copy_bytes:copy,depth:1,..Default::default()},10)}
fn vacant<T>(value:&Option<Vec<T>>)->bool{value.as_ref().is_some_and(|v|v.is_empty()&&v.capacity()>0)}
/// 📤 Publishes the exact typed child delta and inverse without allocating or cloning.
pub(crate) fn frame_calculation<M:CalculationInverse>(decision:CalculationDecision,mutation:RetainedCloneRef<'_,M>,root:RetainedCloneRef<'_,XmlNode>,inputs:&mut CalculationFrameInputs<M>,diff:&mut Option<XlsxDiff>,inverse:&mut Option<Vec<M>>,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<RetainedCloneProgress>>{
 let before=effect.performed_work();let result=(||{if diff.is_some()||inverse.is_some()||inputs.decision!=decision||inputs.mutation!=mutation.reference_identity()||inputs.root!=root.reference_identity()||effect.work_source_turn().map(|t|t.issuer())!=Some(inputs.issuer){return Err(fault())}
 let changed=!matches!(decision,CalculationDecision::NoChange);if !inputs.inverse.as_ref().is_some_and(|rows|rows.is_empty()&&(!changed||rows.capacity()>0)){return Err(fault())}
 if changed&&(inputs.diff_path.is_none()||inputs.inverse_path.is_none()||!vacant(&inputs.parts)){return Err(fault())}
 match decision{CalculationDecision::NoChange=>{},CalculationDecision::Insert(_)=>if inputs.authored.is_none()||inputs.previous.is_some()||!vacant(&inputs.added){return Err(fault())},CalculationDecision::Remove(_)=>if inputs.previous.is_none()||inputs.authored.is_some()||!vacant(&inputs.removed){return Err(fault())},CalculationDecision::Replace(_)=>if inputs.authored.is_none()||inputs.previous.is_none()||!vacant(&inputs.modified){return Err(fault())}}
 let(q,w)=calculation_frame_quote::<M>();if !retained_clone_grant_admits(effect.grant(),q)||effect.remaining_work_units()?<w||!effect.performed(w)?{return Ok(None)}
 let mut rows=inputs.inverse.take().ok_or_else(fault)?;let mut result=XlsxDiff::default();if changed{
  let mut children=XmlChildrenDiff::default();let previous_index=match decision{
   CalculationDecision::Insert(index)=>{let mut items=inputs.added.take().ok_or_else(fault)?;items.push(XmlChildAdded{index,item:inputs.authored.take().ok_or_else(fault)?});children.added=items;None},
   CalculationDecision::Remove(index)=>{let mut items=inputs.removed.take().ok_or_else(fault)?;items.push(index);children.removed=items;Some(index)},
   CalculationDecision::Replace(index)=>{let mut items=inputs.modified.take().ok_or_else(fault)?;items.push(XmlChildModified{index,diff:XmlNodeDiff::Replace{node:inputs.authored.take()}});children.modified=items;Some(index)},
   CalculationDecision::NoChange=>return Err(fault())};
  let root=XmlNodeDiff::Element(XmlElementDiff{children:Some(children),..Default::default()});let document=XmlDiff{root:Some(root),..Default::default()};let mut parts=inputs.parts.take().ok_or_else(fault)?;parts.push(XlsxXmlPartModification{id:inputs.diff_path.take().ok_or_else(fault)?,patch:XlsxXmlPartDiff{content_type:None,document:Some(document)}});result.xml_parts=Some(XlsxXmlPartsDelta{modified:parts,..Default::default()});
  rows.push(M::inverse_calculation(inputs.inverse_path.take().ok_or_else(fault)?,inputs.previous.take(),previous_index));
 }
 *diff=Some(result);*inverse=Some(rows);Ok(Some(RetainedCloneProgress{copied_items:1,copied_bytes:q.copy_bytes,..Default::default()}))})();RetainedWorkOutcome{result,work:effect.performed_work()-before}
}
fn fault()->ValueError{ValueError::invariant("calculation frame changed its original source or paid ownership")}
