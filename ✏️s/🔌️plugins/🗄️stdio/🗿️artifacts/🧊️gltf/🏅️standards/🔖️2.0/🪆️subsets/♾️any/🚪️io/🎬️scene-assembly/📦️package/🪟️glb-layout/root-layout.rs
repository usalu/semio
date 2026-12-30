//! 🗺️ Movable original-member GLB header scan with paid source reborrows.
use super::super::{intake::PackageSnapshotInput,range_read::PackageMemberRangeCursor};
use crate::standards::v2_0::subsets::any::io::import::{GlbChunkError,GlbChunkRanges,GlbLayoutCursor};
use semio_framework_value::{RetainedAllocationEffect,RetainedCloneProgress,RetirementDemand,ValueError};
use std::mem::size_of;

#[derive(Clone,Copy,PartialEq,Eq)]
enum Phase{Member,Plan,Prepare,Read,Consume,CloseRange,Parse,Complete,Faulted,Closed}
/// 🚦️ Keeps the paid work receipt when a malformed header is refused.
#[derive(Debug)]
pub(crate) enum RootLayoutError{Source(ValueError),Layout(GlbChunkError,RetainedCloneProgress)}
impl From<ValueError> for RootLayoutError{fn from(value:ValueError)->Self{Self::Source(value)}}
fn invalid()->ValueError{ValueError::invariant("original package GLB layout state changed")}
fn fixed(copy_bytes:usize)->RetirementDemand{RetirementDemand{copy_bytes,depth:1,..Default::default()}}
fn add(d:RetirementDemand,bytes:usize)->Result<RetirementDemand,ValueError>{Ok(RetirementDemand{copy_bytes:d.copy_bytes.checked_add(bytes).ok_or_else(invalid)?,depth:d.depth.checked_add(1).ok_or_else(invalid)?,..d})}
fn pay(effect:&mut RetainedAllocationEffect<'_>,work:u64,progress:RetainedCloneProgress)->Result<(),ValueError>{if effect.performed(work).map_err(|e|e.with_retained_progress(progress))?{Ok(())}else{Err(invalid().with_retained_progress(progress))}}
fn plus(mut p:RetainedCloneProgress,bytes:usize)->Result<RetainedCloneProgress,ValueError>{p.copied_items=p.copied_items.checked_add(1).ok_or_else(invalid)?;p.copied_bytes=p.copied_bytes.checked_add(bytes).ok_or_else(invalid)?;Ok(p)}
/// 🪪️ Checked ranges associated with the selected original member ordinal.
pub(crate) struct SelectedGlbRanges{pub(crate) ordinal:usize,pub(crate) ranges:GlbChunkRanges}
/// 🧭️ Holds only fixed metadata; its original package is reborrowed each turn.
pub(crate) struct PackageGlbRootLayout{
 ordinal:usize,maximum:usize,length:usize,phase:Phase,range:Option<PackageMemberRangeCursor>,
 scan:Option<GlbLayoutCursor>,result:Option<GlbChunkRanges>,offset:usize,filled:usize,pending:usize,header:[u8;12],
}
impl PackageGlbRootLayout{
 fn frame()->usize{size_of::<Phase>()+2*size_of::<usize>()}
 /// 📏️ Quotes the fixed scanner and enclosing optional owner.
 pub(crate) fn birth_demand()->(RetirementDemand,u64){(fixed(size_of::<Self>()+size_of::<Option<Self>>()),1)}
 /// 🌱️ Selects one member; its package owner must remain the same for every turn.
 pub(crate) fn start(ordinal:usize,maximum:usize,effect:&mut RetainedAllocationEffect<'_>)->Result<Option<(Self,RetainedCloneProgress)>,ValueError>{
  if maximum==0{return Err(invalid())}let(d,w)=Self::birth_demand();if effect.grant().maximum_items==0||!effect.funds(d,w)?{return Ok(None)}pay(effect,w,Default::default())?;
  Ok(Some((Self{ordinal,maximum,length:0,phase:Phase::Member,range:None,scan:None,result:None,offset:0,filled:0,pending:0,header:[0;12]},RetainedCloneProgress{copied_items:1,copied_bytes:d.copy_bytes,..Default::default()})))
 }
 pub(crate) fn ready(&self)->bool{self.phase==Phase::Complete}
 pub(crate) fn is_closed(&self)->bool{self.phase==Phase::Closed}
 /// 📏️ Quotes one original lookup or fixed parser transition before any source bytes are visited.
 pub(crate) fn next_demand(&self,source:&PackageSnapshotInput)->Result<Option<(RetirementDemand,u64)>,ValueError>{
  let frame=Self::frame();
  let selected=match self.phase{
   Phase::Member=>{let(d,w)=source.member_demand(self.ordinal)?;(add(d,frame)?,w.checked_add(1).ok_or_else(invalid)?)},
   Phase::Plan=>(fixed(size_of::<Option<PackageMemberRangeCursor>>()+size_of::<GlbChunkRanges>()+frame),1),
   Phase::Prepare=>{let(d,w)=self.range.as_ref().ok_or_else(invalid)?.next_demand(source)?.ok_or_else(invalid)?;(add(d,frame)?,w.checked_add(1).ok_or_else(invalid)?)},
   Phase::Read=>{let maximum=self.header.len()-self.filled;let(d,w)=self.range.as_ref().ok_or_else(invalid)?.next_demand(source)?.ok_or_else(invalid)?;(add(d,frame+maximum)?,w.checked_add(maximum as u64+1).ok_or_else(invalid)?)},
   Phase::Consume=>{let(d,w)=self.range.as_ref().ok_or_else(invalid)?.consume_demand(source,self.pending)?;(add(d,frame)?,w.checked_add(1).ok_or_else(invalid)?)},
   Phase::CloseRange=>(add(PackageMemberRangeCursor::close_demand(0),frame)?,2),
   Phase::Parse=>(fixed(size_of::<GlbLayoutCursor>()+size_of::<Option<PackageMemberRangeCursor>>()+frame+self.filled),self.filled as u64+1),
   Phase::Complete|Phase::Closed=>return Ok(None),Phase::Faulted=>return Err(invalid()),
  };Ok(Some(selected))
 }
 /// ⏭️ Advances one original range or bounded header action.
 pub(crate) fn advance(&mut self,source:&PackageSnapshotInput,effect:&mut RetainedAllocationEffect<'_>)->Result<Option<RetainedCloneProgress>,RootLayoutError>{
  let Some((demand,work))=self.next_demand(source)?else{return Ok(None)};
  if effect.grant().maximum_items<3||!effect.funds(demand,work)?{return Ok(None)}
  let frame=Self::frame();
  match self.phase{
   Phase::Member=>{
    let Some((prior,member))=source.member(self.ordinal,effect)?else{return Ok(None)};
    pay(effect,1,prior)?;let progress=plus(prior,frame)?;
    if member.len()<12{self.phase=Phase::Faulted;return Err(RootLayoutError::Layout(GlbChunkError::HeaderTruncated,progress))}
    self.length=member.len();self.phase=Phase::Plan;Ok(Some(progress))
   },
   Phase::Plan=>{
    pay(effect,1,Default::default())?;let progress=RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()};
    let selected=match self.scan.as_ref(){Some(scan)=>scan.next_header(),None=>Ok(Some(0..12))};
    let range=match selected{Ok(range)=>range,Err(error)=>{self.phase=Phase::Faulted;return Err(RootLayoutError::Layout(error,progress))}};
    if let Some(range)=range{self.offset=range.start;self.filled=0;self.range=Some(PackageMemberRangeCursor::new(self.ordinal,range,self.maximum).map_err(|error|error.with_retained_progress(progress))?);self.phase=Phase::Prepare;}
    else{let scan=self.scan.take().ok_or_else(invalid)?;match scan.finish(){Ok(result)=>{self.result=Some(result);self.phase=Phase::Complete},Err(error)=>{self.phase=Phase::Faulted;return Err(RootLayoutError::Layout(error,progress))}}}
    Ok(Some(progress))
   },
   Phase::Prepare|Phase::Consume|Phase::CloseRange=>{
    let range=self.range.as_mut().ok_or_else(invalid)?;
    let result=match self.phase{Phase::Prepare=>range.prepare(source,effect)?,Phase::Consume=>range.consume(source,self.pending,effect)?,_=>range.close(0,effect)?};
    let Some(prior)=result else{return Ok(None)};if let Err(error)=pay(effect,1,prior){self.phase=Phase::Faulted;return Err(error.into())}
    self.phase=match self.phase{Phase::Prepare=>Phase::Read,Phase::Consume=>if range.is_done(){Phase::CloseRange}else{Phase::Read},_=>Phase::Parse};
    Ok(Some(plus(prior,frame)?))
   },
   Phase::Read=>{
    let maximum=self.header.len()-self.filled;let range=self.range.as_mut().ok_or_else(invalid)?;
    let Some((prior,span))=range.next_span_up_to(source,maximum,effect)?else{return Ok(None)};
    let progress=plus(prior,frame)?;let charge=span.len() as u64+1;
    if let Err(error)=pay(effect,charge,progress){self.phase=Phase::Faulted;return Err(error.into())}
    let end=self.filled+span.len();self.header[self.filled..end].copy_from_slice(span);self.filled=end;self.pending=span.len();self.phase=Phase::Consume;
    Ok(Some(RetainedCloneProgress{copied_bytes:progress.copied_bytes+span.len(),..progress}))
   },
   Phase::Parse=>{
    pay(effect,work,Default::default())?;let progress=RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()};
    let parsed=if let Some(scan)=self.scan.as_mut(){scan.accept_header(self.offset,self.header[..8].try_into().map_err(|_|invalid())?).map(|_|())}
    else{match GlbLayoutCursor::start(self.header,self.length){Ok(scan)=>{self.scan=Some(scan);Ok(())},Err(error)=>Err(error)}};
    if let Err(error)=parsed{self.phase=Phase::Faulted;return Err(RootLayoutError::Layout(error,progress))}
    self.range=None;self.phase=Phase::Plan;Ok(Some(progress))
   },
   _=>Err(invalid().into()),
  }
 }
 /// 📏️ Quotes the checked result handoff.
 pub(crate) fn take_demand()->(RetirementDemand,u64){(fixed(size_of::<Option<GlbChunkRanges>>()+size_of::<Option<SelectedGlbRanges>>()+size_of::<Phase>()),1)}
 /// 📤️ Moves validated JSON and BIN extents only after every chunk header was checked.
 pub(crate) fn take(&mut self,output:&mut Option<SelectedGlbRanges>,effect:&mut RetainedAllocationEffect<'_>)->Result<Option<RetainedCloneProgress>,ValueError>{
  if !self.ready()||output.is_some(){return Err(invalid())}let(d,w)=Self::take_demand();if effect.grant().maximum_items==0||!effect.funds(d,w)?{return Ok(None)}pay(effect,w,Default::default())?;
  *output=Some(SelectedGlbRanges{ordinal:self.ordinal,ranges:self.result.take().ok_or_else(invalid)?});self.phase=Phase::Closed;
  Ok(Some(RetainedCloneProgress{copied_items:1,copied_bytes:d.copy_bytes,..Default::default()}))
 }
 /// 📏️ Quotes closing the active original member cursor or fixed scanner.
 pub(crate) fn close_demand(&self)->Option<(RetirementDemand,u64)>{
  if self.is_closed(){None}else if self.range.as_ref().is_some_and(|range|!range.is_closed()){Some((PackageMemberRangeCursor::close_demand(0),1))}else{Some((fixed(size_of::<Self>()),1))}
 }
 /// 🛑️ Cancels without retaining any borrowed package page.
 pub(crate) fn close(&mut self,effect:&mut RetainedAllocationEffect<'_>)->Result<Option<RetainedCloneProgress>,ValueError>{
  let Some((d,w))=self.close_demand()else{return Ok(None)};if effect.grant().maximum_items==0||!effect.funds(d,w)?{return Ok(None)}
  if let Some(range)=self.range.as_mut().filter(|range|!range.is_closed()){return range.close(0,effect)}
  pay(effect,w,Default::default())?;self.range=None;self.scan=None;self.result=None;self.phase=Phase::Closed;
  Ok(Some(RetainedCloneProgress{copied_items:1,copied_bytes:d.copy_bytes,..Default::default()}))
 }
}
impl Drop for PackageGlbRootLayout{fn drop(&mut self){assert!(std::thread::panicking()||self.is_closed(),"package GLB layout requires paid handoff or close")}}

#[cfg(test)]
#[path="root-layout-tests.rs"]
mod tests;
