//! 📥️ Funded owned contiguous bytes for one original package-member range.
use super::PackageMemberRangeCursor;
use super::super::intake::PackageSnapshotInput;
use semio_framework_value::{RetainedAllocationEffect,RetainedCloneProgress,RetirementDemand,ValueError,ValueRefusalKind};
use std::mem::{ManuallyDrop,size_of};
use std::ops::Range;

fn invalid(message:&'static str)->ValueError{ValueError::invariant(message)}
fn plus(a:usize,b:usize)->Result<usize,ValueError>{a.checked_add(b).ok_or_else(||invalid("member copy extent overflow"))}
fn work(a:u64,b:u64)->Result<u64,ValueError>{a.checked_add(b).ok_or_else(||invalid("member copy work overflow"))}
fn paid(effect:&mut RetainedAllocationEffect<'_>,units:u64)->Result<(),ValueError>{if effect.performed(units)?{Ok(())}else{Err(invalid("member copy exceeded original Work"))}}
fn wrap(mut demand:RetirementDemand,copy:usize)->Result<RetirementDemand,ValueError>{demand.copy_bytes=plus(demand.copy_bytes,copy)?;demand.depth=plus(demand.depth,1)?;Ok(demand)}
fn joined(mut progress:RetainedCloneProgress,copy:usize)->Result<RetainedCloneProgress,ValueError>{progress.copied_items=plus(progress.copied_items,1)?;progress.copied_bytes=plus(progress.copied_bytes,copy)?;Ok(progress)}

/// 🧳️ Owns one stable byte vector; the consuming receiver borrows it and pays its physical release.
pub(crate) struct PackageMemberWire{bytes:ManuallyDrop<Option<Vec<u8>>>}
impl PackageMemberWire{
 fn new()->Self{Self{bytes:ManuallyDrop::new(Some(Vec::new()))}}
 /// 📖️ Borrows the stable completed wire without transferring its allocation.
 pub(crate) fn bytes(&self)->Option<&[u8]>{self.bytes.as_deref()}
 /// 📏️ Quotes the exact original vector allocation release and inline owner update.
 pub(crate) fn close_demand(&self)->Option<(RetirementDemand,u64)>{self.bytes.as_ref().map(|bytes|(RetirementDemand{copy_bytes:size_of::<Option<Vec<u8>>>(),release_bytes:bytes.capacity(),depth:1,..Default::default()},1))}
 /// 🧹️ Retires bytes with no element destructors under their physical release grant.
 pub(crate) fn close(&mut self,effect:&mut RetainedAllocationEffect<'_>)->Result<Option<RetainedCloneProgress>,ValueError>{
  let Some((demand,work))=self.close_demand()else{return Ok(Some(Default::default()))};
  if !effect.funds(demand,work)?{return Ok(None)}paid(effect,work)?;
  drop(self.bytes.take());Ok(Some(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,released_bytes:demand.release_bytes,..Default::default()}))
 }
 pub(crate) fn terminal_is_empty(&self)->bool{self.bytes.is_none()}
}
impl Drop for PackageMemberWire{fn drop(&mut self){assert!(std::thread::panicking()||self.terminal_is_empty(),"member wire requires paid release");if self.terminal_is_empty(){unsafe{ManuallyDrop::drop(&mut self.bytes)}}}}

/// 🧭️ Owns copied bytes and one resumable original page cursor; the enclosing package retains the source.
pub(crate) struct PackageMemberRangeCopy{
 cursor:PackageMemberRangeCursor,wire:Option<PackageMemberWire>,ordinal:usize,end:usize,maximum:usize,length:usize,
 allocated:bool,recover_offer:bool,poisoned:bool,closing:bool,closed:bool,
}
impl PackageMemberRangeCopy{
 fn frame()->usize{size_of::<Option<PackageMemberWire>>()+2*size_of::<usize>()+size_of::<bool>()}
 /// 📏️ Quotes placement of a new fixed cursor and owned output slot.
 pub(crate) fn birth_demand()->(RetirementDemand,u64){(RetirementDemand{copy_bytes:size_of::<Self>()+size_of::<Option<Self>>(),depth:1,..Default::default()},1)}
 /// 🌱️ Admits a cursor without retaining a self-reference to its package owner.
 pub(crate) fn new(ordinal:usize,range:Range<usize>,maximum:usize,effect:&mut RetainedAllocationEffect<'_>)->Result<Option<(Self,RetainedCloneProgress)>,ValueError>{
  let cursor=PackageMemberRangeCursor::new(ordinal,range.clone(),maximum)?;
  if range.end-range.start>isize::MAX as usize{return Err(invalid("member wire exceeds addressable vector capacity"))}
  let(d,w)=Self::birth_demand();if effect.grant().maximum_items==0||!effect.funds(d,w)?{return Ok(None)}paid(effect,w)?;
  Ok(Some((Self{cursor,wire:None,ordinal,end:range.end,maximum,length:range.end-range.start,allocated:false,recover_offer:false,poisoned:false,closing:false,closed:false},RetainedCloneProgress{copied_items:1,copied_bytes:d.copy_bytes,..Default::default()})))
 }
 pub(crate) fn is_closing(&self)->bool{self.closing}
 pub(crate) fn ready(&self)->bool{!self.closing&&!self.poisoned&&self.allocated&&self.cursor.is_closed()&&self.wire.as_ref().and_then(PackageMemberWire::bytes).is_some_and(|bytes|bytes.len()==self.length)}
 pub(crate) fn terminal_is_empty(&self)->bool{self.closed&&self.wire.is_none()&&self.cursor.is_closed()}
 /// 📏️ Quotes one source prepare, original allocation, page copy, acknowledgement or cursor close.
 pub(crate) fn next_demand(&self,source:&PackageSnapshotInput,maximum_copy:usize)->Result<Option<(RetirementDemand,u64)>,ValueError>{
  if self.closing||self.poisoned{return Err(invalid("member copy is closing or refused"))}
  if self.ready()||self.terminal_is_empty(){return Ok(None)}
  let frame=Self::frame();
  if self.recover_offer{let d=wrap(PackageMemberRangeCursor::close_demand(0),plus(frame,size_of::<PackageMemberRangeCursor>())?)?;return Ok(Some((d,2)))}
  if self.cursor.is_fresh(){let(d,w)=self.cursor.next_demand(source)?.ok_or_else(||invalid("missing prepare quote"))?;return Ok(Some((wrap(d,frame)?,work(w,1)?)))}
  if !self.allocated{return Ok(Some((RetirementDemand{copy_bytes:frame,capacity_bytes:self.cursor.remaining(),depth:1,..Default::default()},1)))}
  if self.cursor.offered()!=0{let(d,w)=self.cursor.consume_demand(source,self.cursor.offered())?;return Ok(Some((wrap(d,frame)?,work(w,1)?)))}
  if self.cursor.is_done(){return Ok(Some((wrap(PackageMemberRangeCursor::close_demand(0),frame)?,2)))}
  let(d,w)=self.cursor.next_demand(source)?.ok_or_else(||invalid("missing member page quote"))?;
  let base=plus(d.copy_bytes,frame)?;let width=maximum_copy.saturating_sub(base).max(1).min(self.cursor.remaining()).min(self.maximum.min(4096));
  let mut d=wrap(d,frame)?;d.copy_bytes=plus(d.copy_bytes,width)?;
  Ok(Some((d,work(work(w,1)?,u64::try_from(width).map_err(|_|invalid("member copy work overflow"))?)?)))
 }
 /// ⏭️ Advances at most one original lookup, allocation, copy, acknowledgement or close.
 pub(crate) fn advance(&mut self,source:&PackageSnapshotInput,effect:&mut RetainedAllocationEffect<'_>)->Result<Option<RetainedCloneProgress>,ValueError>{
  let Some((demand,units))=self.next_demand(source,effect.grant().maximum_copy_bytes)?else{return Ok(None)};
  if effect.grant().maximum_items<3||!effect.funds(demand,units)?{return Ok(None)}
  let frame=Self::frame();
  if self.recover_offer{
   let position=self.cursor.position();
   let Some(progress)=self.cursor.close(0,effect)?else{return Ok(None)};
   paid(effect,1).map_err(|e|e.with_retained_progress(progress))?;
   self.cursor=PackageMemberRangeCursor::new(self.ordinal,position..self.end,self.maximum)?;self.recover_offer=false;
   return joined(progress,plus(frame,size_of::<PackageMemberRangeCursor>())?).map(Some)
  }
  if self.cursor.is_fresh(){
   let Some(progress)=self.cursor.prepare(source,effect)?else{return Ok(None)};
   paid(effect,1).map_err(|e|e.with_retained_progress(progress))?;return joined(progress,frame).map(Some)
  }
  if !self.allocated{
   paid(effect,1)?;self.wire=Some(PackageMemberWire::new());
   let bytes=self.wire.as_mut().and_then(|wire|wire.bytes.as_mut()).ok_or_else(||invalid("member wire is absent"))?;
   let result=bytes.try_reserve_exact(self.cursor.remaining());let capacity=bytes.capacity();*effect.actual()=Some(capacity);
   self.allocated=true;
   let progress=RetainedCloneProgress{copied_items:1,copied_bytes:frame,retained_capacity_bytes:capacity,..Default::default()};
   if result.is_err()||capacity>effect.grant().maximum_capacity_bytes{self.poisoned=true;return Err(ValueError::literal(if result.is_err(){ValueRefusalKind::AllocationFailed}else{ValueRefusalKind::OwnershipLimit},"member wire allocation refused").with_retained_progress(progress))}
   return Ok(Some(progress))
  }
  if self.cursor.offered()!=0{
   let Some(progress)=self.cursor.consume(source,self.cursor.offered(),effect)?else{return Ok(None)};
   paid(effect,1).map_err(|e|e.with_retained_progress(progress))?;return joined(progress,frame).map(Some)
  }
  if self.cursor.is_done(){
   let Some(progress)=self.cursor.close(0,effect)?else{return Ok(None)};
   paid(effect,1).map_err(|e|e.with_retained_progress(progress))?;return joined(progress,frame).map(Some)
  }
  let (child,_)=self.cursor.next_demand(source)?.ok_or_else(||invalid("missing member page quote"))?;
  let width=demand.copy_bytes-child.copy_bytes-frame;
  let Some((progress,span))=self.cursor.next_span_up_to(source,width,effect)?else{return Ok(None)};
  let prior=joined(progress,frame)?;
  if let Err(error)=paid(effect,u64::try_from(span.len()).map_err(|_|invalid("member span work overflow"))?).and_then(|_|paid(effect,1)){
   self.recover_offer=true;return Err(error.with_retained_progress(prior))
  }
  let output=self.wire.as_mut().and_then(|wire|wire.bytes.as_mut()).ok_or_else(||invalid("member wire is absent").with_retained_progress(prior))?;
  if output.capacity().saturating_sub(output.len())<span.len(){self.recover_offer=true;return Err(invalid("member wire reservation changed").with_retained_progress(prior))}
  output.extend_from_slice(span);
  let mut progress=prior;progress.copied_bytes=plus(progress.copied_bytes,span.len())?;Ok(Some(progress))
 }
 /// 📏️ Quotes transfer of the completed private wire owner to its receiving slot.
 pub(crate) fn handoff_demand(&self)->Result<(RetirementDemand,u64),ValueError>{
  if !self.ready(){return Err(invalid("member wire is not complete"))}
  Ok((RetirementDemand{copy_bytes:2*size_of::<Option<PackageMemberWire>>()+size_of::<bool>(),depth:1,..Default::default()},1))
 }
 /// 📤️ Transfers custody only into the dedicated wire owner, not an arbitrary vector.
 pub(crate) fn handoff(&mut self,output:&mut Option<PackageMemberWire>,effect:&mut RetainedAllocationEffect<'_>)->Result<Option<RetainedCloneProgress>,ValueError>{
  if output.is_some(){return Err(invalid("member wire output slot is occupied"))}let(d,w)=self.handoff_demand()?;
  if !effect.funds(d,w)?{return Ok(None)}paid(effect,w)?;*output=self.wire.take();self.closed=true;
  Ok(Some(RetainedCloneProgress{copied_items:1,copied_bytes:d.copy_bytes,..Default::default()}))
 }
 /// 🫴️ Moves a completed buffer allocation directly to an empty controlled-owner slot.
 pub(crate) fn handoff_buffer(&mut self,output:&mut Option<Vec<u8>>,effect:&mut RetainedAllocationEffect<'_>)->Result<Option<RetainedCloneProgress>,ValueError>{
  if output.is_some()||!self.ready(){return Err(invalid("member buffer cannot transfer"))}
  let copy_bytes=size_of::<Option<PackageMemberWire>>()+2*size_of::<Option<Vec<u8>>>()+size_of::<bool>();
  let demand=RetirementDemand{copy_bytes,depth:1,..Default::default()};
  if effect.grant().maximum_items==0||!effect.funds(demand,1)?{return Ok(None)}
  paid(effect,1)?;
  let bytes=self.wire.as_mut().and_then(|wire|wire.bytes.take()).ok_or_else(||invalid("member buffer is absent"))?;
  *output=Some(bytes);self.wire=None;self.closed=true;
  Ok(Some(RetainedCloneProgress{copied_items:1,copied_bytes:copy_bytes,..Default::default()}))
 }
 /// 🛑️ Quotes the fixed cancellation flag before retiring cursor and output.
 pub(crate) fn next_close_demand(&self)->Result<RetirementDemand,ValueError>{
  if !self.is_closing(){return Ok(Self::begin_close_demand())}
  Ok(self.close_demand()?.map_or_else(Default::default,|(d,_)|d))
 }
 fn begin_close_demand()->RetirementDemand{RetirementDemand{copy_bytes:size_of::<bool>(),depth:1,..Default::default()}}
 pub(crate) fn begin_close(&mut self,effect:&mut RetainedAllocationEffect<'_>)->Result<Option<RetainedCloneProgress>,ValueError>{
  if self.closing||self.closed{return Err(invalid("member copy is already closing"))}
  let d=Self::begin_close_demand();
  if !effect.funds(d,1)?{return Ok(None)}paid(effect,1)?;self.closing=true;Ok(Some(RetainedCloneProgress{copied_items:1,copied_bytes:d.copy_bytes,..Default::default()}))
 }
 /// 📏️ Quotes the actual cursor closure or retained byte release.
 pub(crate) fn close_demand(&self)->Result<Option<(RetirementDemand,u64)>,ValueError>{
  if !self.closing{return Err(invalid("member copy cancellation was not admitted"))}if self.terminal_is_empty(){return Ok(None)}
  if !self.cursor.is_closed(){return Ok(Some((wrap(PackageMemberRangeCursor::close_demand(0),Self::frame())?,2)))}
  if let Some(wire)=self.wire.as_ref(){if let Some((d,w))=wire.close_demand(){return Ok(Some((wrap(d,Self::frame())?,work(w,1)?)))}}
  Ok(Some((RetirementDemand{copy_bytes:Self::frame(),depth:1,..Default::default()},1)))
 }
 /// ♻️ Closes the original cursor then releases its partial or complete vector.
 pub(crate) fn close(&mut self,effect:&mut RetainedAllocationEffect<'_>)->Result<Option<RetainedCloneProgress>,ValueError>{
  let Some((d,w))=self.close_demand()?else{return Ok(None)};if effect.grant().maximum_items<2||!effect.funds(d,w)?{return Ok(None)}
  if !self.cursor.is_closed(){let Some(progress)=self.cursor.close(0,effect)?else{return Ok(None)};paid(effect,1).map_err(|e|e.with_retained_progress(progress))?;return joined(progress,Self::frame()).map(Some)}
  if let Some(wire)=self.wire.as_mut(){if !wire.terminal_is_empty(){let Some(progress)=wire.close(effect)?else{return Ok(None)};paid(effect,1).map_err(|e|e.with_retained_progress(progress))?;return joined(progress,Self::frame()).map(Some)}}
  paid(effect,1)?;self.wire=None;self.closed=true;Ok(Some(RetainedCloneProgress{copied_items:1,copied_bytes:d.copy_bytes,..Default::default()}))
 }
}
impl Drop for PackageMemberRangeCopy{fn drop(&mut self){assert!(std::thread::panicking()||self.terminal_is_empty(),"member range copy requires paid handoff or cancellation")}}

#[cfg(test)]
#[path="range-copy-tests.rs"]
mod tests;
