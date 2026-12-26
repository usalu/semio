//! 🎬️ Original-source spatial archive producer: the retained model-space bytes become the recursive document archive in one step.
//!
//! The staged decoder this producer ran before did not finish a model space of a few kilobytes in a million turns (the guest's copy
//! counter ran out first and stopped the plugin). The whole-value route it now takes is the one `modelspace_archive` defines; the bytes
//! it may be handed are bounded by the import admission.
use semio_framework::{Media,MediaClass,MediaForm,MediaPayload};
use semio_framework_job::{OriginalSourceBinding,OriginalTurnFailure,StepContext};
use semio_framework_value::{DslValue,RetainedCloneProgress,RetirementDemand,ValueError,ValueRefusalKind};
use semio_os_kernel::os_spr::DocumentArchivePack;
use semio_plugin::{OriginalMediaArchiveProducer,OriginalMediaArchiveTarget};
use std::mem::size_of;

fn invalid(message:&'static str)->OriginalTurnFailure{ValueError::literal(ValueRefusalKind::InvariantViolated,message).into()}
fn refused(message:&'static str)->OriginalTurnFailure{ValueError::literal(ValueRefusalKind::InvalidValue,message).into()}
fn pay(cx:&mut StepContext<'_>,bytes:usize,closing:bool)->Result<bool,OriginalTurnFailure>{let progress=RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()};if (if closing{cx.retirement_should_yield()}else{cx.should_yield()||cx.is_cancelled()})||cx.fuel_remaining()==0||cx.retained_grant().maximum_depth==0||!progress.fits(cx.retained_grant()){return Ok(false)}cx.retained_progress().checked_add(progress)?;cx.consume_retained(progress)?;cx.consume_fuel(1);Ok(true)}
fn bytes(media:&Media)->Result<&[u8],OriginalTurnFailure>{if media.media_type.class!=MediaClass::ThreeD||media.media_type.form!=MediaForm::Value{return Err(invalid("spatial input media type changed"))}match &media.payload{MediaPayload::Intrinsic{schema,value:DslValue::Bytes(bytes)}if schema=="spatial.modelspace"=>Ok(bytes),_=>Err(invalid("spatial input requires its declared original bytes"))}}
fn target_seal(target:OriginalMediaArchiveTarget<'_>)->[(usize,usize);5]{let range=|s:&str|(s.as_ptr() as usize,s.len());[range(target.document_id),range(target.dialect.artifact_kind),range(target.dialect.standard.0),range(target.dialect.subset.0),target.owner.map_or((0,0),|owner|(std::ptr::from_ref(owner) as usize,1))]}

/// 🧳️ Holds the exact source and target the archive is produced from at a stable address.
pub struct SpatialArchiveProducer{
 binding:OriginalSourceBinding,witness:(u64,u64),target:[(usize,usize);5],source:(usize,usize),address:Option<usize>,closing:bool,
}
impl SpatialArchiveProducer{
 /// 🌱️ Binds the original media and target; the caller places this owner at its final funded address.
 pub fn new(target:OriginalMediaArchiveTarget<'_>,media:&Media,cx:&StepContext<'_>)->Result<Self,OriginalTurnFailure>{Self::new_bytes(target,bytes(media)?,cx)}
 /// 📥️ Binds an already-retained original byte allocation without a synthetic media owner.
 pub fn new_bytes(target:OriginalMediaArchiveTarget<'_>,bytes:&[u8],cx:&StepContext<'_>)->Result<Self,OriginalTurnFailure>{Ok(Self{binding:OriginalSourceBinding::borrow(cx),witness:target.witness,target:target_seal(target),source:(bytes.as_ptr() as usize,bytes.len()),address:None,closing:false})}
 fn check(&self,target:OriginalMediaArchiveTarget<'_>,cx:&StepContext<'_>)->Result<(),OriginalTurnFailure>{if self.closing||!self.binding.matches(cx)||target.witness!=self.witness||target_seal(target)!=self.target||self.address.is_some_and(|address|address!=std::ptr::from_ref(self) as usize){return Err(invalid("spatial producer changed its original source, target or address"))}Ok(())}
 /// ⏭️ Advances toward the complete recursive archive.
 pub fn advance_archive(&mut self,target:OriginalMediaArchiveTarget<'_>,media:&Media,output:&mut Option<DocumentArchivePack>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{self.advance_bytes(target,bytes(media)?,output,cx)}
 /// ⏭️ Advances the same retained byte source without changing its owner: the first turn seals the address, the second produces.
 pub fn advance_bytes(&mut self,target:OriginalMediaArchiveTarget<'_>,bytes:&[u8],output:&mut Option<DocumentArchivePack>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
  self.check(target,cx)?;if self.source!=(bytes.as_ptr() as usize,bytes.len()){return Err(invalid("spatial producer changed its original byte allocation"))}if output.is_some(){return Err(invalid("spatial archive destination is occupied"))}
  if self.address.is_none(){if !pay(cx,size_of::<Option<usize>>(),false)?{return Ok(false)}self.address=Some(std::ptr::from_ref(self) as usize);return Ok(false)}
  if !pay(cx,size_of::<Option<DocumentArchivePack>>(),false)?{return Ok(false)}
  let text=std::str::from_utf8(bytes).map_err(|_|refused("the spatial model space is not UTF-8 text"))?;
  let value=semio_framework_pack_json::from_json_str(text,semio_framework_pack_json::JsonMemberPolicy::Reject).map_err(|_|refused("the spatial model space is not JSON"))?;
  let modelspace=super::decode_modelspace(&value).map_err(refused)?;
  let parent=semio_framework_artifact_reference::ArtifactRef{artifact_id:target.document_id.to_string(),dialect:target.dialect.into()};
  *output=Some(super::modelspace_archive(&modelspace,&parent,target.owner).map_err(|_|refused("the spatial model space cannot become a CAD document"))?);
  Ok(true)
 }
 /// 📏️ Quotes the next close action.
 pub fn close_demands(&self,_body:usize)->Result<RetirementDemand,ValueError>{Ok(if self.closing{Default::default()}else{RetirementDemand{copy_bytes:size_of::<bool>(),depth:1,..Default::default()}})}
 /// 🧹️ Returns the original media source.
 pub fn close_original_step(&mut self,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
  if !self.binding.matches(cx){return Err(invalid("spatial producer close changed its original source"))}
  if !self.closing{if !pay(cx,size_of::<bool>(),true)?{return Ok(false)}self.closing=true;return Ok(false)}
  Ok(true)
 }
 /// 🪫️ Reports whether the producer may be released.
 pub fn terminal_is_empty(&self)->bool{self.closing}
 /// 🎟️ Places the producer box only after its original construction stock is available.
 pub fn admit(target:OriginalMediaArchiveTarget<'_>,media:&Media,receiver:&mut Option<Box<dyn OriginalMediaArchiveProducer>>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
  if receiver.is_some(){return Err(invalid("spatial producer receiver is occupied"))}bytes(media)?;
  let capacity=size_of::<Self>();let copy=size_of::<Option<Box<dyn OriginalMediaArchiveProducer>>>()+capacity;let progress=RetainedCloneProgress{copied_items:1,copied_bytes:copy,retained_capacity_bytes:capacity,..Default::default()};let grant=cx.retained_grant();
  if cx.should_yield()||cx.is_cancelled()||cx.fuel_remaining()==0||grant.maximum_depth==0||!progress.fits(grant){return Ok(false)}cx.retained_progress().checked_add(progress)?;
  let Some((result,work))=cx.with_original_effect(grant,|cx,effect|->Result<bool,OriginalTurnFailure>{if !effect.performed(1)?{return Ok(false)}*receiver=Some(Box::new(Self::new(target,media,cx)?));Ok(true)})?else{return Ok(false)};
  cx.consume_fuel(u64::try_from(work).unwrap_or(u64::MAX));let admitted=result?;if !admitted{return Ok(false)}cx.consume_retained(progress)?;Ok(true)
 }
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
