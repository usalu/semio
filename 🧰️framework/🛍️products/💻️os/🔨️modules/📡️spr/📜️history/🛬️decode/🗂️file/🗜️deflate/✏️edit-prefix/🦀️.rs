//! ✏️ Retained original compressed edit header and first semantic identity.
use super::compressed_identity::{CompressedIdentity,IdentityStep};
use super::compressed_timestamp::CompressedTimestamp;
use super::semantic_sources::HistorySemanticSources;
use protocol::{codec::{OriginalWireSourceIdentity,RetainedWireByteSource},dictionary::RetainedSourceDictionary};
use semio_framework_value::{RetainedAllocationEffect,RetainedCloneGrant,RetainedCloneProgress,RetirementDemand,ValueError,ValueRefusalKind};
use std::mem::ManuallyDrop;

/// ✏️ A source-bound edit prefix keeps its real identity child until paid closure.
pub(super) struct CompressedEditPrefix{original:OriginalWireSourceIdentity,payload:OriginalWireSourceIdentity,position:usize,end:usize,text_limit:usize,flags:u8,phase:u8,child:ManuallyDrop<Option<CompressedIdentity>>,timestamp:ManuallyDrop<Option<CompressedTimestamp>>,receipt:Option<(RetainedCloneGrant,RetainedCloneProgress)>,closing:bool,closed:bool}
impl CompressedEditPrefix{
 pub(super) fn new<S:RetainedWireByteSource+?Sized>(sources:&HistorySemanticSources<'_,S>,range:(usize,usize),text_limit:usize)->Option<Self>{let(original,payload)=sources.sources()?;if range.0>range.1||range.1>payload.original_source_identity().extent{return None}Some(Self{original:original.original_source_identity(),payload:payload.original_source_identity(),position:range.0,end:range.1,text_limit,flags:0,phase:0,child:ManuallyDrop::new(None),timestamp:ManuallyDrop::new(None),receipt:None,closing:false,closed:false})}
 fn fault()->ValueError{ValueError::literal(ValueRefusalKind::InvalidValue,"compressed History edit prefix is invalid")}
 fn sources<'a,S:RetainedWireByteSource+?Sized>(&self,sources:&HistorySemanticSources<'a,S>)->Result<(&'a S,&'a super::RetainedHistoryDeflatePayload),ValueError>{let(original,payload)=sources.sources().ok_or_else(Self::fault)?;if original.original_source_identity()!=self.original||payload.original_source_identity()!=self.payload{return Err(Self::fault())}Ok((original,payload))}
 fn covers(g:RetainedCloneGrant,d:RetirementDemand)->bool{g.maximum_items>0&&g.maximum_depth>=d.depth&&g.maximum_copy_bytes>=d.copy_bytes&&g.maximum_capacity_bytes>=d.capacity_bytes&&g.maximum_release_bytes>=d.release_bytes}
 fn record(&mut self,g:RetainedCloneGrant,p:RetainedCloneProgress)->Result<(),ValueError>{self.receipt=Some((g,p));if !p.fits(g){return Err(ValueError::invariant("compressed edit prefix exceeded its grant").with_retained_progress(p))}Ok(())}
 pub(super) fn take_receipt(&mut self)->Option<(RetainedCloneGrant,RetainedCloneProgress)>{self.receipt.take()}
 pub(super) fn flags(&self)->u8{self.flags}
 pub(super) fn consumed_end(&self)->usize{self.position}
 pub(super) fn is_ready(&self)->bool{self.phase==3&&!self.closing&&!self.closed&&self.receipt.is_none()&&self.child.as_ref().is_some_and(CompressedIdentity::is_ready)}
 pub(super) fn demands<S:RetainedWireByteSource+?Sized>(&self,sources:&HistorySemanticSources<'_,S>,copy:usize)->Result<RetirementDemand,ValueError>{self.sources(sources)?;if self.closed||self.receipt.is_some(){return Ok(Default::default())}if let Some(timestamp)=self.timestamp.as_ref(){let mut d=timestamp.demands(sources,copy)?;d.depth=d.depth.checked_add(1).ok_or_else(Self::fault)?;return Ok(d)}if self.phase==4&&!self.closing{return Ok(RetirementDemand{depth:2,..Default::default()})}if let Some(child)=self.child.as_ref(){let mut d=child.demands(sources,copy)?;d.depth=d.depth.checked_add(1).ok_or_else(Self::fault)?;return Ok(d)}if self.closing{return Ok(RetirementDemand{depth:1,..Default::default()})}Ok(RetirementDemand{copy_bytes:usize::from(self.phase<2),depth:if self.phase==2{2}else{1},..Default::default()})}
 /// ⏱️ Reads at most one header byte or advances one actual nested identity turn.
 pub(super) fn step<S:RetainedWireByteSource+?Sized>(&mut self,sources:&HistorySemanticSources<'_,S>,dictionary:Option<&RetainedSourceDictionary>,effect:&mut RetainedAllocationEffect<'_>)->Result<IdentityStep,ValueError>{let g=effect.grant();if self.closed||self.closing||self.receipt.is_some()||!Self::covers(g,self.demands(sources,g.maximum_copy_bytes)?)||effect.remaining_work_units()?==0{return Ok(IdentityStep::Blocked)}if self.is_ready(){return Ok(IdentityStep::Ready)}let(_,payload)=self.sources(sources)?;
  if self.phase<2{let byte=payload.byte_at(self.position).filter(|_|self.position<self.end).ok_or_else(Self::fault)?;if self.phase==0&&byte!=2||self.phase==1&&(byte&8!=0||byte&4!=0&&byte&16==0){return Err(Self::fault())}if !effect.performed(1)?{return Ok(IdentityStep::Blocked)}if self.phase==1{self.flags=byte}self.position+=1;self.phase+=1;self.record(g,RetainedCloneProgress{copied_items:1,copied_bytes:1,..Default::default()})?;return Ok(IdentityStep::Progress)}
  if self.phase==2{if !effect.performed(1)?{return Ok(IdentityStep::Blocked)}let child=CompressedIdentity::new(sources,(self.position,self.end),self.text_limit).ok_or_else(Self::fault)?;*self.child=Some(child);self.phase=3;self.record(g,RetainedCloneProgress{copied_items:1,..Default::default()})?;return Ok(IdentityStep::Progress)}
  if self.phase==4 {
   let nested=RetainedCloneGrant{maximum_depth:g.maximum_depth-1,..g};
   let Some(timestamp)=self.timestamp.as_mut() else {
    if !effect.performed(1)?{return Ok(IdentityStep::Blocked)}
    *self.timestamp=Some(CompressedTimestamp::new(sources,(self.position,self.end),self.text_limit,None).ok_or_else(Self::fault)?);
    self.record(g,super::metadata())?;
    return Ok(IdentityStep::Progress)
   };
   let result=timestamp.step(sources,&mut effect.nested(nested));
   if let Some((_,p))=timestamp.take_receipt(){self.record(g,p)?}
   return result
  }
  let child=self.child.as_mut().ok_or_else(Self::fault)?;let result=child.step(sources,dictionary,&mut effect.nested(RetainedCloneGrant{maximum_depth:g.maximum_depth-1,..g}));let p=child.take_receipt().map(|(_,p)|p);if let Some(p)=p{self.record(g,p)?}result?;Ok(if self.receipt.is_some(){IdentityStep::Progress}else{IdentityStep::Blocked})
 }
 /// 📤️ Transfers the first edit identifier and preserves its consumed payload frontier.
 pub(super) fn take_id_into<S:RetainedWireByteSource+?Sized>(&mut self,sources:&HistorySemanticSources<'_,S>,recipient:&mut Option<String>,g:RetainedCloneGrant)->Result<IdentityStep,ValueError>{if !self.is_ready()||recipient.is_some()||!Self::covers(g,self.demands(sources,g.maximum_copy_bytes)?){return Ok(IdentityStep::Blocked)}let child=self.child.as_mut().unwrap();let end=child.consumed_end().ok_or_else(Self::fault)?;let result=child.take_ready_into(sources,recipient,RetainedCloneGrant{maximum_depth:g.maximum_depth-1,..g});let p=child.take_receipt().map(|(_,p)|p);if let Some(p)=p{self.position=end;self.phase=4;self.record(g,p)?}result?;Ok(if self.receipt.is_some(){IdentityStep::Progress}else{IdentityStep::Blocked})}
 pub(super) fn timestamp_is_ready(&self)->bool{!self.closing&&self.receipt.is_none()&&self.timestamp.as_ref().is_some_and(CompressedTimestamp::is_ready)}
 pub(super) fn take_timestamp_into<S:RetainedWireByteSource+?Sized>(&mut self,sources:&HistorySemanticSources<'_,S>,recipient:&mut Option<String>,g:RetainedCloneGrant)->Result<IdentityStep,ValueError>{
  if !self.timestamp_is_ready()||!Self::covers(g,self.demands(sources,g.maximum_copy_bytes)?){return Ok(IdentityStep::Blocked)}
  let timestamp=self.timestamp.as_mut().unwrap();
  let end=timestamp.consumed_end().ok_or_else(Self::fault)?;
  let result=timestamp.take_ready_into(sources,recipient,RetainedCloneGrant{maximum_depth:g.maximum_depth-1,..g});
  if let Some((_,p))=timestamp.take_receipt(){self.position=end;self.closing=true;self.record(g,p)?}
  result
 }
 pub(super) fn cancel(&mut self){self.closing=true;if let Some(timestamp)=self.timestamp.as_mut(){timestamp.cancel()}if let Some(child)=self.child.as_mut(){child.cancel()}}
 /// ♻️ Closes the nested real field before releasing the prefix metadata.
 pub(super) fn close_step<S:RetainedWireByteSource+?Sized>(&mut self,sources:&HistorySemanticSources<'_,S>,effect:&mut RetainedAllocationEffect<'_>)->Result<IdentityStep,ValueError>{let g=effect.grant();if self.closed{return Ok(IdentityStep::Closed)}if !self.closing||self.receipt.is_some()||!Self::covers(g,self.demands(sources,g.maximum_copy_bytes)?)||effect.remaining_work_units()?==0{return Ok(IdentityStep::Blocked)}if let Some(timestamp)=self.timestamp.as_mut(){
  if timestamp.terminal_is_empty(){if !effect.performed(1)?{return Ok(IdentityStep::Blocked)}drop(self.timestamp.take());self.record(g,super::metadata())?;return Ok(IdentityStep::Progress)}
  let result=timestamp.close_step(sources,&mut effect.nested(RetainedCloneGrant{maximum_depth:g.maximum_depth-1,..g}));
  if let Some((_,p))=timestamp.take_receipt(){self.record(g,p)?}
  result?;
  return Ok(if self.receipt.is_some(){IdentityStep::Progress}else{IdentityStep::Blocked})
 }if self.child.as_ref().is_some_and(CompressedIdentity::terminal_is_empty){if !effect.performed(1)?{return Ok(IdentityStep::Blocked)}drop(self.child.take());self.record(g,RetainedCloneProgress{copied_items:1,..Default::default()})?;return Ok(IdentityStep::Progress)}if let Some(child)=self.child.as_mut(){let result=child.close_step(sources,&mut effect.nested(RetainedCloneGrant{maximum_depth:g.maximum_depth-1,..g}));let p=child.take_receipt().map(|(_,p)|p);if let Some(p)=p{self.record(g,p)?}result?;return Ok(if self.receipt.is_some(){IdentityStep::Progress}else{IdentityStep::Blocked})}if !effect.performed(1)?{return Ok(IdentityStep::Blocked)}self.closed=true;self.record(g,RetainedCloneProgress{copied_items:1,..Default::default()})?;Ok(IdentityStep::Closed)}
 pub(super) fn terminal_is_empty(&self)->bool{self.closed&&self.child.is_none()&&self.timestamp.is_none()&&self.receipt.is_none()}
}
impl Drop for CompressedEditPrefix{fn drop(&mut self){assert!(std::thread::panicking()||self.terminal_is_empty(),"compressed edit prefix abandoned identity custody");if self.terminal_is_empty(){unsafe{ManuallyDrop::drop(&mut self.child);ManuallyDrop::drop(&mut self.timestamp)}}}}
