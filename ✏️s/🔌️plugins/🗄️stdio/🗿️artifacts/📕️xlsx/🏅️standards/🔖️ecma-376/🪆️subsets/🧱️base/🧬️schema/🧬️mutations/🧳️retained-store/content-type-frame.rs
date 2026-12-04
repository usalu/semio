//! 🧩 Paid framing of one source-authenticated OPC content-type edit.
use super::{ContentTypeMutationSource,ContentTypeSelection,StoreContentTypeSelection,ContentTypeStagedText};
use semio_framework_value::{RetainedAllocationEffect,RetainedCloneProgress,RetainedCloneStep,RetirementDemand,ValueError,retained_clone::{RetainedCloneRef,retained_clone_grant_admits}};
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::{diff::XlsxDiff,snapshot::XlsxSnapshot};
use semio_s_artifact_stdio_zip::opc::diff::{OpcContentTypeEntriesDelta,OpcContentTypeInsertion,OpcContentTypeModification,OpcContentTypeRemoval,OpcContentTypePatch,OpcContentTypeRow,OpcContentTypesDiff,OpcDiff};
use std::mem::size_of;

/// ↩️ Constructs the concrete inverse mutation without allocating.
pub trait ContentTypeInverseMutation:Sized{
    fn inverse_remove(is_override:bool,name:String)->Self;
    fn inverse_set(is_override:bool,name:String,value:String,index:usize)->Self;
}
/// 🪢 Original selected text aliases used to verify separately funded copies.
pub struct ContentTypeFrameSources<'a>{pub name:RetainedCloneRef<'a,String>,pub value:Option<RetainedCloneRef<'a,String>>,pub previous:Option<RetainedCloneRef<'a,String>>}
/// 📦 Owns verified text and pre-funded row storage until publication or cancellation.
pub struct ContentTypeFrameInputs<M>{pub forward_name:Option<ContentTypeStagedText>,pub forward_value:Option<ContentTypeStagedText>,pub inverse_name:Option<ContentTypeStagedText>,pub inverse_value:Option<ContentTypeStagedText>,pub inserted:Vec<OpcContentTypeInsertion>,pub modified:Vec<OpcContentTypeModification>,pub removed:Vec<OpcContentTypeRemoval>,pub inverse:Vec<M>}
/// 📏 Quotes fixed owner transfer and framing work for one sparse content-type edit.
pub fn content_type_frame_quote<M>()->(RetirementDemand,u64){let copy=4*ContentTypeStagedText::custody_demand().copy_bytes+size_of::<XlsxDiff>()+size_of::<OpcDiff>()+size_of::<OpcContentTypesDiff>()+size_of::<OpcContentTypeEntriesDelta>()+size_of::<OpcContentTypeInsertion>()+size_of::<OpcContentTypeModification>()+size_of::<OpcContentTypeRemoval>()+size_of::<M>()+2*size_of::<Option<XlsxDiff>>()+2*size_of::<Option<Vec<M>>>();(RetirementDemand{copy_bytes:copy,depth:1,..Default::default()},5)}
/// 🧩 Publishes one exact typed diff and inverse from funded, source-checked owners.
pub fn frame_content_type<M:ContentTypeMutationSource+ContentTypeInverseMutation>(selection:&StoreContentTypeSelection,mutation:RetainedCloneRef<'_,M>,snapshot:RetainedCloneRef<'_,XlsxSnapshot>,sources:ContentTypeFrameSources<'_>,inputs:&mut ContentTypeFrameInputs<M>,diff:&mut Option<XlsxDiff>,inverse:&mut Option<Vec<M>>,effect:&mut RetainedAllocationEffect<'_>)->Result<RetainedCloneStep,ValueError>{
    let chosen=selection.selected(mutation,snapshot).ok_or_else(fault)?;let fields=mutation.get().content_type_fields().ok_or_else(fault)?;let index=match chosen{ContentTypeSelection::Insert(i)|ContentTypeSelection::Update(i)|ContentTypeSelection::Remove(i)|ContentTypeSelection::Same(i)=>i,_=>return Err(fault())};
    if diff.is_some()||inverse.is_some()||!inputs.inserted.is_empty()||!inputs.modified.is_empty()||!inputs.removed.is_empty()||!inputs.inverse.is_empty()||inputs.inverse.capacity()<1||!std::ptr::eq(fields.name,sources.name.get()){return Err(fault())}
    let previous=if fields.is_override{&snapshot.get().opc.content_types.overrides}else{&snapshot.get().opc.content_types.defaults};
    let present=|owner:&Option<ContentTypeStagedText>,source:RetainedCloneRef<'_,String>|->Result<bool,ValueError>{owner.as_ref().ok_or_else(fault)?.validates(source,effect)};
    if !present(&inputs.inverse_name,sources.name)?{return Err(fault())}if matches!(chosen,ContentTypeSelection::Same(_)){if inputs.forward_name.is_some(){return Err(fault())}}else if !present(&inputs.forward_name,sources.name)?{return Err(fault())}
    match chosen{
        ContentTypeSelection::Insert(_)|ContentTypeSelection::Update(_)=>{let value=sources.value.ok_or_else(fault)?;if fields.value.is_none_or(|v|!std::ptr::eq(v,value.get()))||!present(&inputs.forward_value,value)?{return Err(fault())}},
        ContentTypeSelection::Remove(_)=>if fields.value.is_some()||inputs.forward_value.is_some(){return Err(fault())},ContentTypeSelection::Same(_)=>if fields.value.is_none()||inputs.forward_value.is_some(){return Err(fault())},_=>return Err(fault()),
    }
    match chosen{
        ContentTypeSelection::Insert(_)=>if inputs.inserted.capacity()<1||inputs.inverse_value.is_some(){return Err(fault())},
        ContentTypeSelection::Update(_)|ContentTypeSelection::Remove(_)|ContentTypeSelection::Same(_)=>{let old=sources.previous.ok_or_else(fault)?;if previous.get(index).is_none_or(|row|!std::ptr::eq(&row.1,old.get()))||!present(&inputs.inverse_value,old)?{return Err(fault())}if matches!(chosen,ContentTypeSelection::Update(_))&&inputs.modified.capacity()<1||matches!(chosen,ContentTypeSelection::Remove(_))&&inputs.removed.capacity()<1{return Err(fault())}},_=>return Err(fault()),
    }
    let (demand,work)=content_type_frame_quote::<M>();if !retained_clone_grant_admits(effect.grant(),demand)||effect.remaining_work_units()?<work{return Ok(RetainedCloneStep::Progress(Default::default()))}
    if !effect.performed(work)?{return Ok(RetainedCloneStep::Progress(Default::default()))}
    let name=if matches!(chosen,ContentTypeSelection::Same(_)){None}else{Some(ContentTypeStagedText::take_prepaid(&mut inputs.forward_name))};let inverse_name=ContentTypeStagedText::take_prepaid(&mut inputs.inverse_name);
    let value=if matches!(chosen,ContentTypeSelection::Insert(_)|ContentTypeSelection::Update(_)){Some(ContentTypeStagedText::take_prepaid(&mut inputs.forward_value))}else{None};
    let old=if matches!(chosen,ContentTypeSelection::Insert(_)){None}else{Some(ContentTypeStagedText::take_prepaid(&mut inputs.inverse_value))};
    let transfers=1+usize::from(name.is_some())+usize::from(value.is_some())+usize::from(old.is_some());
    if matches!(chosen,ContentTypeSelection::Same(_)){inputs.inverse.push(M::inverse_set(fields.is_override,inverse_name,old.expect("verified previous content type"),index));*diff=Some(XlsxDiff::default());*inverse=Some(std::mem::take(&mut inputs.inverse));let frame_copy=demand.copy_bytes-(4-transfers)*ContentTypeStagedText::custody_demand().copy_bytes;return Ok(RetainedCloneStep::Complete(RetainedCloneProgress{copied_items:transfers+1,copied_bytes:frame_copy,..Default::default()}))}
    let name=name.expect("verified content type name");
    let mut rows=OpcContentTypeEntriesDelta::default();match chosen{
        ContentTypeSelection::Insert(_)=>{inputs.inserted.push(OpcContentTypeInsertion{index,row:OpcContentTypeRow{name,content_type:value.ok_or_else(fault)?}});rows.inserted=std::mem::take(&mut inputs.inserted);inputs.inverse.push(M::inverse_remove(fields.is_override,inverse_name));},
        ContentTypeSelection::Update(_)=>{inputs.modified.push(OpcContentTypeModification{id:name,patch:OpcContentTypePatch{content_type:Some(value.ok_or_else(fault)?)}});rows.modified=std::mem::take(&mut inputs.modified);inputs.inverse.push(M::inverse_set(fields.is_override,inverse_name,old.ok_or_else(fault)?,index));},
        ContentTypeSelection::Remove(_)=>{inputs.removed.push(OpcContentTypeRemoval{id:name,index});rows.removed=std::mem::take(&mut inputs.removed);inputs.inverse.push(M::inverse_set(fields.is_override,inverse_name,old.ok_or_else(fault)?,index));},_=>unreachable!(),
    }
    let types=if fields.is_override{OpcContentTypesDiff{overrides:Some(rows),defaults:None}}else{OpcContentTypesDiff{defaults:Some(rows),overrides:None}};
    *diff=Some(XlsxDiff{opc:Some(OpcDiff{content_types:Some(types),..Default::default()}),..Default::default()});*inverse=Some(std::mem::take(&mut inputs.inverse));let frame_copy=demand.copy_bytes-(4-transfers)*ContentTypeStagedText::custody_demand().copy_bytes;Ok(RetainedCloneStep::Complete(RetainedCloneProgress{copied_items:transfers+1,copied_bytes:frame_copy,..Default::default()}))
}
fn fault()->ValueError{ValueError::invariant("content type frame requires its selected original inputs")}
