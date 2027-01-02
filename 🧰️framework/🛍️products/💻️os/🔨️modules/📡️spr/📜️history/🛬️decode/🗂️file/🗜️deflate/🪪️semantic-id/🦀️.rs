//! 🪪️ Paid identity header planning over authenticated original and inflated source domains.
use super::semantic_sources::HistorySemanticSources;
use protocol::dictionary::RetainedSourceDictionary;
use protocol::codec::{OriginalWireSourceIdentity,RetainedWireByteSource,RetainedWireFieldDecode};
use semio_framework_value::{RetainedAllocationEffect,RetainedCloneProgress,RetainedCloneGrant,ValueError,ValueRefusalKind};

/// 🏷️ An identity header refers to bytes in one explicit original domain.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub(super) enum SemanticIdPlan { Inline((usize,usize)), Dictionary(usize), DictionaryUuid(usize,(usize,usize)), Prior(usize) }

/// ⏱️ Decodes at most one original inflated header byte per funded turn.
pub(super) struct SemanticIdCursor { original:OriginalWireSourceIdentity, payload:OriginalWireSourceIdentity, position:usize, end:usize, tag:Option<u8>, value:u64, shift:u32, done:bool, plan:Option<SemanticIdPlan> }
impl SemanticIdCursor {
 pub(super) fn new<S:RetainedWireByteSource+?Sized>(sources:&HistorySemanticSources<'_,S>,range:(usize,usize))->Option<Self>{
  let(original,payload)=sources.sources()?;let identity=payload.original_source_identity();
  if range.0>range.1||range.1>identity.extent{return None}
  Some(Self{original:original.original_source_identity(),payload:identity,position:range.0,end:range.1,tag:None,value:0,shift:0,done:false,plan:None})
 }
 pub(super) fn validate_sources<S:RetainedWireByteSource+?Sized>(&self,sources:&HistorySemanticSources<'_,S>)->Result<(),ValueError>{let(original,payload)=sources.sources().ok_or_else(||ValueError::invariant("History identity source provenance changed"))?;if original.original_source_identity()!=self.original||payload.original_source_identity()!=self.payload{return Err(ValueError::invariant("History identity source changed"))}Ok(())}
 pub(super) fn consumed_end(&self)->Option<usize>{self.done.then_some(self.position)}
 pub(super) fn sources<'a,S:RetainedWireByteSource+?Sized>(&self,sources:&HistorySemanticSources<'a,S>)->Result<(&'a S,&'a super::RetainedHistoryDeflatePayload),ValueError>{
  let(original,payload)=sources.sources().ok_or_else(||ValueError::literal(ValueRefusalKind::InvalidValue,"History identity source provenance changed"))?;
  if original.original_source_identity()!=self.original||payload.original_source_identity()!=self.payload{return Err(ValueError::literal(ValueRefusalKind::InvalidValue,"History identity source changed"))}
  Ok((original,payload))
 }
 /// 🎟️ Returns no progress on a denied grant and never copies either byte source.
 pub(super) fn step<S:RetainedWireByteSource+?Sized>(&mut self,sources:&HistorySemanticSources<'_,S>,effect:&mut RetainedAllocationEffect<'_>)->Result<Option<(Option<SemanticIdPlan>,RetainedCloneProgress)>,ValueError>{
  let(_,payload)=self.sources(sources)?;
  if self.done{return Ok(None)}
  let g=effect.grant();if g.maximum_items==0||g.maximum_copy_bytes<1||g.maximum_depth<1{return Ok(None)}
  if !effect.performed(1)?{return Ok(None)}
  let byte=payload.byte_at(self.position).filter(|_|self.position<self.end).ok_or_else(||ValueError::literal(ValueRefusalKind::InvalidValue,"History identity header truncated"))?;
  let next=self.position+1;
  if self.tag.is_none(){if byte>3{return Err(ValueError::literal(ValueRefusalKind::InvalidValue,"History identity tag unsupported"))}self.tag=Some(byte);self.position=next;return Ok(Some((None,RetainedCloneProgress{copied_items:1,copied_bytes:1,..Default::default()})))}
  if self.shift==63&&byte>1{return Err(ValueError::literal(ValueRefusalKind::InvalidValue,"History identity scalar overflow"))}
  let value=self.value|((u64::from(byte&127))<<self.shift);
  if byte&128!=0{if self.shift>=63{return Err(ValueError::literal(ValueRefusalKind::InvalidValue,"History identity scalar overflow"))}self.value=value;self.shift+=7;self.position=next;return Ok(Some((None,RetainedCloneProgress{copied_items:1,copied_bytes:1,..Default::default()})))}
  let number=usize::try_from(value).map_err(|_|ValueError::literal(ValueRefusalKind::InvalidValue,"History identity scalar exceeds platform"))?;
  let plan=match self.tag.unwrap(){
   0=>{let end=next.checked_add(number).filter(|end|*end<=self.end).ok_or_else(||ValueError::literal(ValueRefusalKind::InvalidValue,"History inline identity truncated"))?;SemanticIdPlan::Inline((next,end))},
   1=>SemanticIdPlan::Dictionary(number),
   2=>{let end=next.checked_add(16).filter(|end|*end<=self.end).ok_or_else(||ValueError::literal(ValueRefusalKind::InvalidValue,"History identity UUID truncated"))?;SemanticIdPlan::DictionaryUuid(number,(next,end))},
   3=>SemanticIdPlan::Prior(number),
   _=>unreachable!(),
  };
  self.position=match plan{SemanticIdPlan::Inline((_,end))|SemanticIdPlan::DictionaryUuid(_,(_,end))=>end,_=>next};self.done=true;self.plan=Some(plan);Ok(Some((Some(plan),RetainedCloneProgress{copied_items:1,copied_bytes:1,..Default::default()})))
 }
 /// 🧵️ Transfers a completed inline plan into the existing paid UTF-8 field owner.
 pub(super) fn take_inline_field<S:RetainedWireByteSource+?Sized>(&mut self,sources:&HistorySemanticSources<'_,S>,grant:RetainedCloneGrant)->Result<Option<(RetainedWireFieldDecode,RetainedCloneProgress)>,ValueError>{
  let(original,payload)=sources.sources().ok_or_else(||ValueError::invariant("History identity source provenance changed"))?;
  if original.original_source_identity()!=self.original||payload.original_source_identity()!=self.payload{return Err(ValueError::invariant("History identity source changed"))}
  if grant.maximum_items==0||grant.maximum_depth<2{return Ok(None)}
  let range=match self.plan{None=>return Ok(None),Some(SemanticIdPlan::Inline(range))=>range,Some(_)=>return Err(ValueError::literal(ValueRefusalKind::InvalidValue,"History identity is not inline"))};
  let field=RetainedWireFieldDecode::new_range(payload,range,true)?;self.plan=None;Ok(Some((field,RetainedCloneProgress{copied_items:1,..Default::default()})))
 }

 /// 📚️ Resolves a completed dictionary plan only against its original authenticated archive.
 pub(super) fn take_dictionary_field<S:RetainedWireByteSource+?Sized>(&mut self,sources:&HistorySemanticSources<'_,S>,dictionary:&RetainedSourceDictionary,grant:RetainedCloneGrant)->Result<Option<(RetainedWireFieldDecode,RetainedCloneProgress)>,ValueError>{
  let(original,payload)=sources.sources().ok_or_else(||ValueError::invariant("History identity source provenance changed"))?;
  if original.original_source_identity()!=self.original||payload.original_source_identity()!=self.payload{return Err(ValueError::invariant("History identity source changed"))}
  if grant.maximum_items==0||grant.maximum_depth<2{return Ok(None)}
  let index=match self.plan{None=>return Ok(None),Some(SemanticIdPlan::Dictionary(index))=>index,Some(_)=>return Err(ValueError::literal(ValueRefusalKind::InvalidValue,"History identity is not a dictionary value"))};
  if !dictionary.is_ready(){return Ok(None)}
  let range=dictionary.resolve_range(original,index)?;let field=RetainedWireFieldDecode::new_range(original,range,true)?;self.plan=None;Ok(Some((field,RetainedCloneProgress{copied_items:1,..Default::default()})))
 }

}
