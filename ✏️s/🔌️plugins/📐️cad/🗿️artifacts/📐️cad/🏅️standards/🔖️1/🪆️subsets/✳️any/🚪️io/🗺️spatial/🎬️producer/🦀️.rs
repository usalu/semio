//! 🎬️ Original-source spatial archive producer.
use super::{archive_assembly::SpatialArchiveAssembly, input::{archive_member_count_allowed,SpatialOwnedInput}, member_entry::{retire,SpatialMemberEntryPreparation}, parent_output::SpatialParentOutputPreparation, owner::SpatialOwnerRefPreparation, reference::SpatialArtifactRefPreparation, text_copy::SpatialTextCopy};
use semio_framework::{Media,MediaClass,MediaForm,MediaPayload};
use semio_framework_artifact_reference::{ArtifactRef,Dialect,StandardId,SubsetId};
use semio_framework_job::{OriginalSourceBinding,OriginalTurnFailure,StepContext};
use semio_framework_job_native_decode::OriginalNativeDecodePolicy;
use semio_framework_pack_json::JsonReadLimits;
use semio_framework_value::{DslValue,RetainedCloneProgress,RetirementDemand,ValueError,ValueRefusalKind,retirement::{controlled::ControlledRetirement,RetireOwned}};
use semio_os_kernel::{OwnerRef,os_spr::DocumentArchivePack};
use semio_plugin::{OriginalMediaArchiveProducer,OriginalMediaArchiveTarget};
use std::mem::size_of;

fn invalid(message:&'static str)->OriginalTurnFailure{ValueError::literal(ValueRefusalKind::InvariantViolated,message).into()}
fn pay(cx:&mut StepContext<'_>,bytes:usize,closing:bool)->Result<bool,OriginalTurnFailure>{let progress=RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()};if (if closing{cx.retirement_should_yield()}else{cx.should_yield()||cx.is_cancelled()})||cx.fuel_remaining()==0||cx.retained_grant().maximum_depth==0||!progress.fits(cx.retained_grant()){return Ok(false)}cx.retained_progress().checked_add(progress)?;cx.consume_retained(progress)?;cx.consume_fuel(1);Ok(true)}
fn bytes(media:&Media)->Result<&[u8],OriginalTurnFailure>{if media.media_type.class!=MediaClass::ThreeD||media.media_type.form!=MediaForm::Value{return Err(invalid("spatial input media type changed"))}match &media.payload{MediaPayload::Intrinsic{schema,value:DslValue::Bytes(bytes)}if schema=="spatial.modelspace"=>Ok(bytes),_=>Err(invalid("spatial input requires its declared original bytes"))}}
fn target_seal(target:OriginalMediaArchiveTarget<'_>)->[(usize,usize);11]{let range=|s:&str|(s.as_ptr() as usize,s.len());let mut result=[(0,0);11];result[0]=range(target.document_id);result[1]=range(target.dialect.artifact_kind);result[2]=range(target.dialect.standard.0);result[3]=range(target.dialect.subset.0);if let Some(owner)=target.owner{result[4]=(std::ptr::from_ref(owner) as usize,1);result[5]=range(&owner.parent.artifact_id);result[6]=range(&owner.parent.dialect.artifact_kind);result[7]=range(&owner.parent.dialect.standard);result[8]=range(&owner.parent.dialect.subset);result[9]=range(&owner.slot);result[10]=range(&owner.child_id)}result}
fn child(wire:&super::SpatialModelspaceWire,index:usize)->Option<(&str,&'static str)>{if let Some(row)=wire.models.get(index){Some((&row.child_id,"model"))}else{wire.breps.get(index.checked_sub(wire.models.len())?).map(|row|(row.child_id.as_str(),"brep"))}}

/// 🧳️ Holds the validated input, parent, exact roster and each partial archive stage at a stable address.
pub struct SpatialArchiveProducer{
 binding:OriginalSourceBinding,witness:(u64,u64),target:[(usize,usize);11],source:(usize,usize),address:Option<usize>,input:SpatialOwnedInput,
 parent_stage:Option<SpatialArtifactRefPreparation>,parent:Option<ArtifactRef>,parent_close:Option<ControlledRetirement<ArtifactRef>>,owner_stage:Option<SpatialOwnerRefPreparation>,owner:Option<OwnerRef>,owner_close:Option<ControlledRetirement<OwnerRef>>,
 text:Option<SpatialTextCopy>,parent_id:Option<String>,parent_id_close:Option<ControlledRetirement<String>>,
 assembly:Option<SpatialArchiveAssembly>,child_stage:Option<SpatialArtifactRefPreparation>,child_ref:Option<ArtifactRef>,child_ref_close:Option<ControlledRetirement<ArtifactRef>>,
 child_text:Option<SpatialTextCopy>,child_id:Option<String>,child_id_close:Option<ControlledRetirement<String>>,
 parent_output:Option<SpatialParentOutputPreparation>,parent_done:bool,member:Option<SpatialMemberEntryPreparation>,closing:bool,
}
impl SpatialArchiveProducer{
 /// 🌱️ Binds the original media and target; the caller places this owner at its final funded address.
 pub fn new(target:OriginalMediaArchiveTarget<'_>,media:&Media,cx:&StepContext<'_>)->Result<Self,OriginalTurnFailure>{Self::new_bytes(target,bytes(media)?,cx)}
 /// 📥️ Binds an already-retained original byte allocation without a synthetic media owner.
 pub fn new_bytes(target:OriginalMediaArchiveTarget<'_>,bytes:&[u8],cx:&StepContext<'_>)->Result<Self,OriginalTurnFailure>{let limit=semio_os_kernel::os_spr::DOCUMENT_ARCHIVE_MAXIMUM_BYTES;let owned=limit.saturating_mul(8);let input=SpatialOwnedInput::new(bytes,target.witness,OriginalNativeDecodePolicy{maximum_owned_bytes:owned},JsonReadLimits{maximum_bytes:limit as u64,maximum_allocation_bytes:owned,maximum_depth:64,maximum_items:1_000_000},cx);Ok(Self{binding:OriginalSourceBinding::borrow(cx),witness:target.witness,target:target_seal(target),source:(bytes.as_ptr() as usize,bytes.len()),address:None,input,parent_stage:None,parent:None,parent_close:None,owner_stage:None,owner:None,owner_close:None,text:None,parent_id:None,parent_id_close:None,assembly:None,child_stage:None,child_ref:None,child_ref_close:None,child_text:None,child_id:None,child_id_close:None,parent_output:None,parent_done:false,member:None,closing:false})}
 fn check(&self,target:OriginalMediaArchiveTarget<'_>,cx:&StepContext<'_>)->Result<(),OriginalTurnFailure>{if self.closing||!self.binding.matches(cx)||target.witness!=self.witness||target_seal(target)!=self.target||self.address.is_some_and(|address|address!=std::ptr::from_ref(self) as usize){return Err(invalid("spatial producer changed its original source, target or address"))}Ok(())}
 /// ⏭️ Advances one original stage toward a complete recursive archive.
 pub fn advance_archive(&mut self,target:OriginalMediaArchiveTarget<'_>,media:&Media,output:&mut Option<DocumentArchivePack>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{self.advance_bytes(target,bytes(media)?,output,cx)}
 /// ⏭️ Advances the same retained byte source without changing its owner.
 pub fn advance_bytes(&mut self,target:OriginalMediaArchiveTarget<'_>,bytes:&[u8],output:&mut Option<DocumentArchivePack>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
  self.check(target,cx)?;if self.source!=(bytes.as_ptr() as usize,bytes.len()){return Err(invalid("spatial producer changed its original byte allocation"))}if output.is_some(){return Err(invalid("spatial archive destination is occupied"))}if self.address.is_none(){if !pay(cx,size_of::<Option<usize>>(),false)?{return Ok(false)}self.address=Some(std::ptr::from_ref(self) as usize);return Ok(false)}
  if !self.input.advance(bytes,target.witness,cx)?{return Ok(false)}let(wire,proof)=self.input.completed(cx).ok_or_else(||invalid("spatial proof lost its captured wire"))?;
  if !archive_member_count_allowed(wire.models.len(),wire.breps.len()){return Err(invalid("spatial archive exceeds its member limit"))}let total=wire.models.len()+wire.breps.len();
  if self.parent.is_none(){if self.parent_stage.is_none(){if !pay(cx,size_of::<Option<SpatialArtifactRefPreparation>>(),false)?{return Ok(false)}self.parent_stage=Some(SpatialArtifactRefPreparation::new(target.document_id,target.dialect,cx)?);return Ok(false)}self.parent_stage.as_mut().expect("parent reference stage").advance(target.document_id,&mut self.parent,cx)?;return Ok(false)}
  if let Some(stage)=self.parent_stage.as_mut(){if !cx.with_original_retirement(|cx|stage.close_step(cx))?{return Ok(false)}if !pay(cx,size_of::<Option<SpatialArtifactRefPreparation>>(),false)?{return Ok(false)}self.parent_stage=None;return Ok(false)}
  if let Some(original)=target.owner{if self.owner.is_none(){if self.owner_stage.is_none(){if !pay(cx,size_of::<Option<SpatialOwnerRefPreparation>>(),false)?{return Ok(false)}self.owner_stage=Some(SpatialOwnerRefPreparation::new(&original.parent,&original.slot,&original.child_id,cx)?);return Ok(false)}self.owner_stage.as_mut().expect("parent owner stage").advance(&original.parent,&original.slot,&original.child_id,&mut self.owner,cx)?;return Ok(false)}}
  if let Some(stage)=self.owner_stage.as_mut(){if !cx.with_original_retirement(|cx|stage.close_step(cx))?{return Ok(false)}if !pay(cx,size_of::<Option<SpatialOwnerRefPreparation>>(),false)?{return Ok(false)}self.owner_stage=None;return Ok(false)}
  if self.assembly.is_none(){
   if self.parent_id.is_none(){if self.text.is_none(){if !pay(cx,size_of::<Option<SpatialTextCopy>>(),false)?{return Ok(false)}self.text=Some(SpatialTextCopy::new(target.document_id,cx)?);return Ok(false)}self.text.as_mut().expect("parent text stage").advance(target.document_id,&mut self.parent_id,cx)?;return Ok(false)}
   if let Some(stage)=self.text.as_mut(){if !cx.with_original_retirement(|cx|stage.close_step(cx))?{return Ok(false)}if !pay(cx,size_of::<Option<SpatialTextCopy>>(),false)?{return Ok(false)}self.text=None;return Ok(false)}
   if !pay(cx,size_of::<Option<SpatialArchiveAssembly>>(),false)?{return Ok(false)}self.assembly=Some(SpatialArchiveAssembly::new(wire,target.document_id,cx)?);return Ok(false)
  }
  let assembly=self.assembly.as_mut().expect("spatial assembly admitted");if assembly.archive().is_none(){assembly.admit(wire,proof,target.document_id,&mut self.parent_id,cx)?;return Ok(false)}
  let ordinal=assembly.snapshot_child_count();
  if ordinal<total{let(id,subset)=child(wire,ordinal).ok_or_else(||invalid("spatial child disappeared"))?;
   if self.child_ref.is_none(){if self.child_stage.is_none(){if !pay(cx,size_of::<Option<SpatialArtifactRefPreparation>>(),false)?{return Ok(false)}let dialect=Dialect{artifact_kind:"s.stdio.semio",standard:StandardId("v1"),subset:SubsetId(subset)};self.child_stage=Some(SpatialArtifactRefPreparation::new(id,dialect,cx)?);return Ok(false)}self.child_stage.as_mut().expect("child reference stage").advance(id,&mut self.child_ref,cx)?;return Ok(false)}
   if let Some(stage)=self.child_stage.as_mut(){if !cx.with_original_retirement(|cx|stage.close_step(cx))?{return Ok(false)}if !pay(cx,size_of::<Option<SpatialArtifactRefPreparation>>(),false)?{return Ok(false)}self.child_stage=None;return Ok(false)}
   if self.child_id.is_none(){if self.child_text.is_none(){if !pay(cx,size_of::<Option<SpatialTextCopy>>(),false)?{return Ok(false)}self.child_text=Some(SpatialTextCopy::new(id,cx)?);return Ok(false)}self.child_text.as_mut().expect("child text stage").advance(id,&mut self.child_id,cx)?;return Ok(false)}
   if let Some(stage)=self.child_text.as_mut(){if !cx.with_original_retirement(|cx|stage.close_step(cx))?{return Ok(false)}if !pay(cx,size_of::<Option<SpatialTextCopy>>(),false)?{return Ok(false)}self.child_text=None;return Ok(false)}
   assembly.append_snapshot_child(wire,&mut self.child_ref,&mut self.child_id,cx)?;return Ok(false)
  }
  let parent=self.parent.as_ref().expect("paid parent reference");
  if !self.parent_done{let(snapshot,archive)=assembly.parent_output_parts().ok_or_else(||invalid("spatial parent output lost its owners"))?;if self.parent_output.is_none(){if !pay(cx,size_of::<Option<SpatialParentOutputPreparation>>(),false)?{return Ok(false)}self.parent_output=Some(SpatialParentOutputPreparation::new(snapshot,parent,self.owner.as_ref(),semio_os_kernel::os_spr::DOCUMENT_ARCHIVE_MAXIMUM_BYTES,cx)?);return Ok(false)}let ready=self.parent_output.as_mut().expect("parent output stage").advance(snapshot,parent,self.owner.as_ref(),archive,cx)?;if ready{if !pay(cx,size_of::<Option<SpatialParentOutputPreparation>>()+size_of::<bool>(),false)?{return Ok(false)}self.parent_output=None;self.parent_done=true}return Ok(false)}
  let archive=assembly.archive_mut().ok_or_else(||invalid("spatial archive disappeared"))?;
  if self.member.is_some(){let ready=self.member.as_mut().expect("member stage").advance(wire,parent,archive,cx)?;if ready{if !pay(cx,size_of::<Option<SpatialMemberEntryPreparation>>(),false)?{return Ok(false)}self.member=None}return Ok(false)}
  if archive.members.len()<total{if !pay(cx,size_of::<Option<SpatialMemberEntryPreparation>>(),false)?{return Ok(false)}self.member=Some(SpatialMemberEntryPreparation::new(wire,archive.members.len(),parent,semio_os_kernel::os_spr::DOCUMENT_ARCHIVE_MAXIMUM_BYTES,cx)?);return Ok(false)}
  assembly.take_archive(wire,proof,output,cx)
 }
}

impl SpatialArchiveProducer{
 /// 🎟️ Places the entire producer box only after its original construction stock is available.
 pub fn admit(target:OriginalMediaArchiveTarget<'_>,media:&Media,receiver:&mut Option<Box<dyn OriginalMediaArchiveProducer>>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
  if receiver.is_some(){return Err(invalid("spatial producer receiver is occupied"))}bytes(media)?;
  let capacity=size_of::<Self>();let copy=size_of::<Option<Box<dyn OriginalMediaArchiveProducer>>>()+capacity;let progress=RetainedCloneProgress{copied_items:1,copied_bytes:copy,retained_capacity_bytes:capacity,..Default::default()};let grant=cx.retained_grant();
  if cx.should_yield()||cx.is_cancelled()||cx.fuel_remaining()==0||grant.maximum_depth==0||!progress.fits(grant){return Ok(false)}cx.retained_progress().checked_add(progress)?;
  let Some((result,work))=cx.with_original_effect(grant,|cx,effect|->Result<bool,OriginalTurnFailure>{if !effect.performed(1)?{return Ok(false)}*receiver=Some(Box::new(Self::new(target,media,cx)?));Ok(true)})?else{return Ok(false)};
  cx.consume_fuel(u64::try_from(work).unwrap_or(u64::MAX));let admitted=result?;if !admitted{return Ok(false)}cx.consume_retained(progress)?;Ok(true)
 }
 /// 📏️ Quotes the next selected nested original retirement action.
 pub fn close_demands(&self,body:usize)->Result<RetirementDemand,ValueError>{
  let fixed=|bytes|RetirementDemand{copy_bytes:bytes,depth:1,..Default::default()};
  if !self.closing{return Ok(fixed(size_of::<bool>()))}
  macro_rules! stage {($field:ident,$ty:ty)=>{if let Some(stage)=self.$field.as_ref(){return if stage.terminal_is_empty(){Ok(fixed(size_of::<Option<$ty>>()))}else{stage.close_demands(body)}}}}
  stage!(member,SpatialMemberEntryPreparation);stage!(parent_output,SpatialParentOutputPreparation);stage!(assembly,SpatialArchiveAssembly);stage!(child_stage,SpatialArtifactRefPreparation);stage!(child_text,SpatialTextCopy);stage!(owner_stage,SpatialOwnerRefPreparation);stage!(parent_stage,SpatialArtifactRefPreparation);stage!(text,SpatialTextCopy);
  fn owned<T:RetireOwned>(value:&Option<T>,owner:&Option<ControlledRetirement<T>>,body:usize)->Result<Option<RetirementDemand>,ValueError>{
   let fixed=|bytes|RetirementDemand{copy_bytes:bytes,depth:1,..Default::default()};
   if let Some(owner)=owner.as_ref(){return if owner.terminal_is_empty(){Ok(Some(fixed(size_of::<Option<ControlledRetirement<T>>>() )))}else{owner.next_demand(body).map(Some)}}
   if value.is_some(){return Ok(Some(fixed(size_of::<Option<T>>()+size_of::<Option<ControlledRetirement<T>>>())))}Ok(None)
  }
  macro_rules! item {($value:ident,$owner:ident)=>{if let Some(demand)=owned(&self.$value,&self.$owner,body)?{return Ok(demand)}}}
  item!(child_ref,child_ref_close);item!(child_id,child_id_close);item!(parent_id,parent_id_close);item!(owner,owner_close);item!(parent,parent_close);
  if !self.input.terminal_is_empty(){return self.input.close_demands(body)}Ok(Default::default())
 }
 /// 🧹️ Retires every nested producer before returning the original media source.
 pub fn close_original_step(&mut self,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
  if !self.binding.matches(cx){return Err(invalid("spatial producer close changed its original source"))}if !self.closing{if !pay(cx,size_of::<bool>(),true)?{return Ok(false)}self.closing=true;return Ok(false)}
  if let Some(stage)=self.member.as_mut(){if !stage.terminal_is_empty(){stage.close_step(cx)?;return Ok(false)}if !pay(cx,size_of::<Option<SpatialMemberEntryPreparation>>(),true)?{return Ok(false)}self.member=None;return Ok(false)}
  if let Some(stage)=self.parent_output.as_mut(){if !stage.terminal_is_empty(){stage.close_step(cx)?;return Ok(false)}if !pay(cx,size_of::<Option<SpatialParentOutputPreparation>>(),true)?{return Ok(false)}self.parent_output=None;return Ok(false)}
  if let Some(stage)=self.assembly.as_mut(){if !stage.terminal_is_empty(){stage.close_step(cx)?;return Ok(false)}if !pay(cx,size_of::<Option<SpatialArchiveAssembly>>(),true)?{return Ok(false)}self.assembly=None;return Ok(false)}
  if let Some(stage)=self.child_stage.as_mut(){if !stage.terminal_is_empty(){stage.close_step(cx)?;return Ok(false)}if !pay(cx,size_of::<Option<SpatialArtifactRefPreparation>>(),true)?{return Ok(false)}self.child_stage=None;return Ok(false)}
  if let Some(stage)=self.child_text.as_mut(){if !stage.terminal_is_empty(){stage.close_step(cx)?;return Ok(false)}if !pay(cx,size_of::<Option<SpatialTextCopy>>(),true)?{return Ok(false)}self.child_text=None;return Ok(false)}
  if let Some(stage)=self.owner_stage.as_mut(){if !stage.terminal_is_empty(){stage.close_step(cx)?;return Ok(false)}if !pay(cx,size_of::<Option<SpatialOwnerRefPreparation>>(),true)?{return Ok(false)}self.owner_stage=None;return Ok(false)}
  if let Some(stage)=self.parent_stage.as_mut(){if !stage.terminal_is_empty(){stage.close_step(cx)?;return Ok(false)}if !pay(cx,size_of::<Option<SpatialArtifactRefPreparation>>(),true)?{return Ok(false)}self.parent_stage=None;return Ok(false)}
  if let Some(stage)=self.text.as_mut(){if !stage.terminal_is_empty(){stage.close_step(cx)?;return Ok(false)}if !pay(cx,size_of::<Option<SpatialTextCopy>>(),true)?{return Ok(false)}self.text=None;return Ok(false)}
  if !retire(&mut self.child_ref,&mut self.child_ref_close,cx)?{return Ok(false)}if !retire(&mut self.child_id,&mut self.child_id_close,cx)?{return Ok(false)}if !retire(&mut self.parent_id,&mut self.parent_id_close,cx)?{return Ok(false)}if !retire(&mut self.owner,&mut self.owner_close,cx)?{return Ok(false)}if !retire(&mut self.parent,&mut self.parent_close,cx)?{return Ok(false)}
  if !self.input.terminal_is_empty(){self.input.close_step(cx)?;return Ok(false)}Ok(true)
 }
 /// 🪫️ Reports whether every nested owner has returned.
 pub fn terminal_is_empty(&self)->bool{self.input.terminal_is_empty()&&self.parent_stage.is_none()&&self.parent.is_none()&&self.parent_close.is_none()&&self.owner_stage.is_none()&&self.owner.is_none()&&self.owner_close.is_none()&&self.text.is_none()&&self.parent_id.is_none()&&self.parent_id_close.is_none()&&self.assembly.is_none()&&self.child_stage.is_none()&&self.child_ref.is_none()&&self.child_ref_close.is_none()&&self.child_text.is_none()&&self.child_id.is_none()&&self.child_id_close.is_none()&&self.parent_output.is_none()&&self.member.is_none()}
}
impl OriginalMediaArchiveProducer for SpatialArchiveProducer{
 fn advance(&mut self,target:OriginalMediaArchiveTarget<'_>,media:&Media,output:&mut Option<DocumentArchivePack>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{self.advance_archive(target,media,output,cx)}
 fn close_step(&mut self,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{self.close_original_step(cx)}
 fn close_demands(&self,body:usize)->Result<RetirementDemand,ValueError>{SpatialArchiveProducer::close_demands(self,body)}
 fn release_demand(&self)->RetirementDemand{RetirementDemand{release_bytes:size_of::<Self>(),depth:1,..Default::default()}}
}
impl Drop for SpatialArchiveProducer{fn drop(&mut self){assert!(std::thread::panicking()||self.terminal_is_empty(),"spatial archive producer requires funded close")}}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
