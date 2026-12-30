//! 🖼️ Encodes one original paged archive image into a funded data URI.
use super::PackageMemberRangeCursor;
use super::super::intake::PackageSnapshotInput;
use semio_framework_value::{RetainedAllocationEffect,RetainedCloneProgress,RetirementDemand,ValueError,ValueRefusalKind};
use std::mem::{ManuallyDrop,size_of};

fn invalid(m:&'static str)->ValueError{ValueError::invariant(m)}
fn paid(e:&mut RetainedAllocationEffect<'_>,w:u64)->Result<(),ValueError>{if e.performed(w)?{Ok(())}else{Err(invalid("image URI exceeded original Work"))}}
fn add(a:usize,b:usize)->Result<usize,ValueError>{a.checked_add(b).ok_or_else(||invalid("image URI demand overflow"))}
fn add_work(a:u64,b:u64)->Result<u64,ValueError>{a.checked_add(b).ok_or_else(||invalid("image URI work overflow"))}
fn wrapped(mut d:RetirementDemand,extra:usize)->Result<RetirementDemand,ValueError>{d.copy_bytes=add(d.copy_bytes,extra)?;d.depth=add(d.depth,1)?;Ok(d)}
fn joined(mut p:RetainedCloneProgress,copy:usize)->Result<RetainedCloneProgress,ValueError>{p.copied_items=add(p.copied_items,1)?;p.copied_bytes=add(p.copied_bytes,copy)?;Ok(p)}
#[derive(Clone,Copy,PartialEq,Eq)]
enum Phase{Prepare,Sniff,Allocate,Header,Prefix,Body,Pad,CloseCursor,Ready,Closing,Closed}
/// 🧳️ Owns one provisional or completed image URI and one original page cursor.
pub(crate) struct PackageImageUri{
 cursor:PackageMemberRangeCursor,source:usize,length:usize,limit:usize,mime_ptr:usize,mime_len:usize,mime_some:bool,
 phase:Phase,prefix:[u8;13],prefix_len:usize,prefix_at:usize,chosen:Option<&'static str>,encoded_len:usize,header_at:usize,
 carry:[u8;3],carry_len:usize,pending:usize,output:ManuallyDrop<Option<String>>,poisoned:bool,
}
impl PackageImageUri{
 fn frame()->usize{size_of::<Self>()}
 /// 📏️ Quotes the fixed owner and its enclosing optional slot.
 pub(crate) fn birth_demand()->(RetirementDemand,u64){(RetirementDemand{copy_bytes:size_of::<Self>()+size_of::<Option<Self>>(),depth:1,..Default::default()},1)}
 /// 🌱️ Binds one exact original member and immutable optional declared MIME.
 pub(crate) fn new(source:&PackageSnapshotInput,ordinal:usize,length:usize,mime:Option<&str>,limit:usize,effect:&mut RetainedAllocationEffect<'_>)->Result<Option<(Self,RetainedCloneProgress)>,ValueError>{
  let cursor=PackageMemberRangeCursor::new(ordinal,0..length,4096)?;let(d,w)=Self::birth_demand();
  if effect.grant().maximum_items==0||!effect.funds(d,w)?{return Ok(None)}paid(effect,w)?;
  Ok(Some((Self{cursor,source:source as *const PackageSnapshotInput as usize,length,limit,mime_ptr:mime.map_or(0,|m|m.as_ptr() as usize),mime_len:mime.map_or(0,str::len),mime_some:mime.is_some(),phase:Phase::Prepare,prefix:[0;13],prefix_len:0,prefix_at:0,chosen:None,encoded_len:0,header_at:0,carry:[0;3],carry_len:0,pending:0,output:ManuallyDrop::new(None),poisoned:false},RetainedCloneProgress{copied_items:1,copied_bytes:d.copy_bytes,..Default::default()})))
 }
 fn bound(&self,mime:Option<&str>)->Result<(),ValueError>{if self.mime_some!=mime.is_some()||self.mime_len!=mime.map_or(0,str::len)||self.mime_ptr!=mime.map_or(0,|m|m.as_ptr() as usize){Err(invalid("image MIME source changed"))}else{Ok(())}}
 fn mime<'a>(&self,declared:Option<&'a str>)->&'a str{self.chosen.or(declared).unwrap_or("application/octet-stream")}
 pub(crate) fn ready(&self)->bool{self.phase==Phase::Ready&&!self.poisoned}
 pub(crate) fn is_closing(&self)->bool{matches!(self.phase,Phase::Closing|Phase::Closed)}
 pub(crate) fn terminal_is_empty(&self)->bool{self.phase==Phase::Closed&&self.output.is_none()&&self.cursor.is_closed()}
 /// ⛽️ Quotes the next bounded source span, cursor acknowledgement, allocation or emission.
 pub(crate) fn next_demand(&self,source:&PackageSnapshotInput,mime:Option<&str>,maximum_copy:usize,maximum_work:u64)->Result<Option<(RetirementDemand,u64)>,ValueError>{
  self.bound(mime)?;if self.source!=source as *const PackageSnapshotInput as usize{return Err(invalid("image package source changed"))}if self.is_closing()||self.poisoned{return Err(invalid("image URI is closing or refused"))}if self.ready(){return Ok(None)}let frame=Self::frame();
  if self.pending!=0{let(d,w)=self.cursor.consume_demand(source,self.pending)?;return Ok(Some((wrapped(d,frame)?,add_work(w,1)?)))}
  if self.phase==Phase::Prepare{let(d,w)=self.cursor.next_demand(source)?.ok_or_else(||invalid("image source preparation quote absent"))?;return Ok(Some((wrapped(d,frame)?,add_work(w,1)?)))}
  if self.phase==Phase::CloseCursor{return Ok(Some((wrapped(PackageMemberRangeCursor::close_demand(0),frame)?,2)))}
  if matches!(self.phase,Phase::Sniff|Phase::Body)&&!self.cursor.is_done(){
   let(d,w)=self.cursor.next_demand(source)?.ok_or_else(||invalid("image span quote absent"))?;
   let available=maximum_copy.saturating_sub(add(d.copy_bytes,add(frame,8)?)?)/3;
   let fuel=usize::try_from(maximum_work.saturating_sub(w).saturating_sub(1)).unwrap_or(usize::MAX);
   let maximum=if self.phase==Phase::Sniff{13-self.prefix_len}else{1024};
   let width=available.min(fuel).min(maximum).min(self.cursor.remaining()).max(1);
   return Ok(Some((wrapped(d,add(frame,add(width*3,8)?)?)?,add_work(w,add_work(width as u64,1)?)?)))
  }
  let capacity_bytes=if self.phase==Phase::Allocate{self.encoded_len}else{0};
  Ok(Some((RetirementDemand{copy_bytes:add(frame,8)?,capacity_bytes,depth:1,..Default::default()},1)))
 }
 fn emit(&mut self,byte:u8)->Result<usize,ValueError>{self.carry[self.carry_len]=byte;self.carry_len+=1;if self.carry_len<3{return Ok(0)}let word=semio_framework_value::bytes::base64_word(&self.carry);let text=std::str::from_utf8(&word).map_err(|_|invalid("base64 was not ASCII"))?;self.output.as_mut().ok_or_else(||invalid("image output absent"))?.push_str(text);self.carry_len=0;Ok(4)}
 /// ⏭️ Performs at most one page offer, acknowledgement, allocation or bounded output action.
 pub(crate) fn advance(&mut self,source:&PackageSnapshotInput,mime:Option<&str>,effect:&mut RetainedAllocationEffect<'_>)->Result<Option<RetainedCloneProgress>,ValueError>{
  let Some((d,w))=self.next_demand(source,mime,effect.grant().maximum_copy_bytes,effect.remaining_work_units()?)? else{return Ok(None)};
  if effect.grant().maximum_items<3||!effect.funds(d,w)?{return Ok(None)}let frame=Self::frame();
  if self.pending!=0{let Some(p)=self.cursor.consume(source,self.pending,effect)?else{return Ok(None)};paid(effect,1).map_err(|e|e.with_retained_progress(p))?;self.pending=0;return joined(p,frame).map(Some)}
  if self.phase==Phase::Prepare{let Some(p)=self.cursor.prepare(source,effect)?else{return Ok(None)};paid(effect,1).map_err(|e|e.with_retained_progress(p))?;self.phase=Phase::Sniff;return joined(p,frame).map(Some)}
  if self.phase==Phase::CloseCursor{let Some(p)=self.cursor.close(0,effect)?else{return Ok(None)};paid(effect,1).map_err(|e|e.with_retained_progress(p))?;self.phase=Phase::Ready;return joined(p,frame).map(Some)}
  if matches!(self.phase,Phase::Sniff|Phase::Body)&&!self.cursor.is_done(){
   let(child,child_work)=self.cursor.next_demand(source)?.ok_or_else(||invalid("image span quote absent"))?;let width=(d.copy_bytes-child.copy_bytes-frame-8)/3;
   paid(effect,add_work(width as u64,1)?)?;
   let Some((p,span))=self.cursor.next_span_up_to(source,width,effect)?else{return Err(invalid("funded image page did not settle"))};
   let count=span.len();let mut written=0;
   if self.phase==Phase::Sniff{self.prefix[self.prefix_len..self.prefix_len+count].copy_from_slice(span);self.prefix_len+=count}else{for &byte in span{written+=self.emit(byte)?}}
   self.pending=count;let mut p=joined(p,add(frame,add(count,written)?)?)?;let _=child_work;
   if self.phase==Phase::Sniff&&self.prefix_len==self.length.min(13){self.choose(mime).map_err(|error|error.with_retained_progress(p))?}
   p.copied_items=p.copied_items.max(1);return Ok(Some(p))
  }
  paid(effect,1)?;let mut p=RetainedCloneProgress{copied_items:1,copied_bytes:d.copy_bytes,..Default::default()};
  match self.phase{
   Phase::Sniff=>self.choose(mime).map_err(|error|error.with_retained_progress(p))?,
   Phase::Allocate=>{let mut out=String::new();let result=out.try_reserve_exact(self.encoded_len);let capacity=out.capacity();*effect.actual()=Some(capacity);*self.output=Some(out);p.retained_capacity_bytes=capacity;
    if result.is_err()||capacity>self.encoded_len||capacity>effect.grant().maximum_capacity_bytes||capacity>self.limit{self.poisoned=true;self.phase=Phase::Closing;return Err(ValueError::literal(if result.is_err(){ValueRefusalKind::AllocationFailed}else{ValueRefusalKind::OwnershipLimit},"image URI allocation refused").with_retained_progress(p))}self.phase=Phase::Header;}
   Phase::Header=>{let m=self.mime(mime);let first="data:";let last=";base64,";let total=first.len()+m.len()+last.len();
    if self.header_at==total{self.phase=Phase::Prefix}else{let (piece,offset)=if self.header_at<first.len(){(first,self.header_at)}else if self.header_at<first.len()+m.len(){(m,self.header_at-first.len())}else{(last,self.header_at-first.len()-m.len())};let c=piece[offset..].chars().next().ok_or_else(||invalid("image URI header position"))?;self.output.as_mut().ok_or_else(||invalid("image output absent"))?.push(c);self.header_at+=c.len_utf8()}}
   Phase::Prefix=>{if self.prefix_at==self.prefix_len{self.phase=Phase::Body}else{let byte=self.prefix[self.prefix_at];self.emit(byte)?;self.prefix_at+=1}}
   Phase::Body=>self.phase=Phase::Pad,
   Phase::Pad=>{if self.carry_len!=0{let word=semio_framework_value::bytes::base64_word(&self.carry[..self.carry_len]);let text=std::str::from_utf8(&word).map_err(|_|invalid("base64 was not ASCII"))?;self.output.as_mut().ok_or_else(||invalid("image output absent"))?.push_str(text);self.carry_len=0}if self.output.as_ref().map(String::len)!=Some(self.encoded_len){return Err(invalid("image URI length changed"))}self.phase=Phase::CloseCursor}
   _=>return Err(invalid("image URI invalid turn")),
  }Ok(Some(p))
 }
 fn choose(&mut self,mime:Option<&str>)->Result<(),ValueError>{self.chosen=super::super::super::body::sniffed_mime(&self.prefix[..self.prefix_len]);let length=crate::standards::v2_0::subsets::any::io::data_uri_encoded_len(self.mime(mime),self.length).ok_or_else(||ValueError::literal(ValueRefusalKind::OwnershipLimit,"image URI length overflow"))?;if length>self.limit{return Err(ValueError::literal(ValueRefusalKind::OwnershipLimit,"image URI exceeds resource limit"))}self.encoded_len=length;self.phase=Phase::Allocate;Ok(())}
 /// 📏️ Quotes movement of the exact completed string into a vacant controlled slot.
 pub(crate) fn handoff_demand(&self)->Result<(RetirementDemand,u64),ValueError>{if !self.ready(){return Err(invalid("image URI is not complete"))}Ok((RetirementDemand{copy_bytes:2*size_of::<Option<String>>()+size_of::<Phase>(),depth:1,..Default::default()},1))}
 /// 🫴️ Moves the completed string without cloning its backing allocation.
 pub(crate) fn handoff(&mut self,output:&mut Option<String>,effect:&mut RetainedAllocationEffect<'_>)->Result<Option<RetainedCloneProgress>,ValueError>{if output.is_some(){return Err(invalid("image URI output occupied"))}let(d,w)=self.handoff_demand()?;if effect.grant().maximum_items==0||!effect.funds(d,w)?{return Ok(None)}paid(effect,w)?;*output=self.output.take();self.phase=Phase::Closed;Ok(Some(RetainedCloneProgress{copied_items:1,copied_bytes:d.copy_bytes,..Default::default()}))}
 pub(crate) fn next_close_demand(&self)->Result<RetirementDemand,ValueError>{
  if !self.is_closing(){return Ok(Self::begin_close_demand())}
  Ok(self.close_demand()?.map_or_else(Default::default,|(d,_)|d))
 }
 fn begin_close_demand()->RetirementDemand{RetirementDemand{copy_bytes:size_of::<Phase>(),depth:1,..Default::default()}}
 pub(crate) fn begin_close(&mut self,effect:&mut RetainedAllocationEffect<'_>)->Result<Option<RetainedCloneProgress>,ValueError>{if self.is_closing(){return Err(invalid("image URI already closing"))}let d=Self::begin_close_demand();if effect.grant().maximum_items==0||!effect.funds(d,1)?{return Ok(None)}paid(effect,1)?;self.phase=Phase::Closing;Ok(Some(RetainedCloneProgress{copied_items:1,copied_bytes:d.copy_bytes,..Default::default()}))}
 pub(crate) fn close_demand(&self)->Result<Option<(RetirementDemand,u64)>,ValueError>{if self.terminal_is_empty(){return Ok(None)}if self.phase!=Phase::Closing{return Err(invalid("image URI close was not admitted"))}if !self.cursor.is_closed(){return Ok(Some((wrapped(PackageMemberRangeCursor::close_demand(0),Self::frame())?,2)))}Ok(Some((RetirementDemand{copy_bytes:size_of::<Option<String>>()+size_of::<Phase>(),release_bytes:self.output.as_ref().map_or(0,String::capacity),depth:1,..Default::default()},1)))}
 pub(crate) fn close(&mut self,effect:&mut RetainedAllocationEffect<'_>)->Result<Option<RetainedCloneProgress>,ValueError>{let Some((d,w))=self.close_demand()?else{return Ok(None)};if effect.grant().maximum_items<2||!effect.funds(d,w)?{return Ok(None)}if !self.cursor.is_closed(){let Some(p)=self.cursor.close(0,effect)?else{return Ok(None)};paid(effect,1).map_err(|e|e.with_retained_progress(p))?;return joined(p,Self::frame()).map(Some)}paid(effect,1)?;drop(self.output.take());self.phase=Phase::Closed;Ok(Some(RetainedCloneProgress{copied_items:1,copied_bytes:d.copy_bytes,released_bytes:d.release_bytes,..Default::default()}))}
}
impl Drop for PackageImageUri{fn drop(&mut self){assert!(std::thread::panicking()||self.terminal_is_empty(),"image URI requires paid handoff or close");if self.terminal_is_empty(){unsafe{ManuallyDrop::drop(&mut self.output)}}}}
#[cfg(test)]
#[path="image-uri-tests.rs"]
mod tests;
