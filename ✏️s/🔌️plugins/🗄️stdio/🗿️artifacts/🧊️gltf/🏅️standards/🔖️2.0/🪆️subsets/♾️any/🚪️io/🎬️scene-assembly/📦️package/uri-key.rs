//! 🗝️ Funded archive-relative URI normalization over one immutable selected root and typed URI.
use super::intake::PackagePathCursor;
use semio_framework_value::{RetainedAllocationEffect,RetainedCloneProgress,RetirementDemand,ValueError,ValueRefusalKind};
use std::mem::{ManuallyDrop,size_of};

fn invalid(message:&'static str)->ValueError{ValueError::invariant(message)}
fn paid(effect:&mut RetainedAllocationEffect<'_>,work:u64)->Result<(),ValueError>{if effect.performed(work)?{Ok(())}else{Err(invalid("URI key exceeded original Work"))}}
fn hex(c:u8)->Option<u8>{match c{b'0'..=b'9'=>Some(c-b'0'),b'a'..=b'f'=>Some(c-b'a'+10),b'A'..=b'F'=>Some(c-b'A'+10),_=>None}}
#[derive(Clone,Copy,PartialEq,Eq)]
enum Phase{Scan,AllocateInput,Base,Decode,Raw,AllocateKey,Initialize,Path,Key,Unresolved,Unsafe,Closing,Closed}
/// 🧭️ A completed lookup key, unresolved external URI, or unsafe relative URI.
pub(crate) enum UriKeyResult<'a>{Key(&'a [u8]),Unresolved,Unsafe}
/// 🧳️ Retains its two paid allocations until explicit cancellation or close.
pub(crate) struct PackageUriKey{
 base_ptr:usize,base_len:usize,uri_ptr:usize,uri_len:usize,phase:Phase,at:usize,end:usize,cap:usize,
 prefix:usize,need:u8,min:u8,max:u8,remote:bool,input:ManuallyDrop<Option<Vec<u8>>>,key:ManuallyDrop<Option<Vec<u8>>>,path:Option<PackagePathCursor>,
}
impl PackageUriKey{
 /// 📏️ Quotes the fixed owner and its enclosing optional slot.
 pub(crate) fn birth_demand()->(RetirementDemand,u64){(RetirementDemand{copy_bytes:size_of::<Self>()+size_of::<Option<Self>>(),depth:1,..Default::default()},1)}
 /// 🌱️ Binds the immutable selected directory and typed URI for this owner's entire lifetime.
 pub(crate) fn new(base:&[u8],uri:&str,effect:&mut RetainedAllocationEffect<'_>)->Result<Option<(Self,RetainedCloneProgress)>,ValueError>{
  let cap=base.len().checked_add(uri.len()).and_then(|n|n.checked_add(1)).filter(|n|*n<=isize::MAX as usize).ok_or_else(||invalid("URI key extent overflow"))?;
  let(d,w)=Self::birth_demand();if effect.grant().maximum_items==0||!effect.funds(d,w)?{return Ok(None)}paid(effect,w)?;
  Ok(Some((Self{base_ptr:base.as_ptr() as usize,base_len:base.len(),uri_ptr:uri.as_ptr() as usize,uri_len:uri.len(),phase:Phase::Scan,at:0,end:0,cap,prefix:0,need:0,min:0x80,max:0xbf,remote:false,input:ManuallyDrop::new(None),key:ManuallyDrop::new(None),path:None},RetainedCloneProgress{copied_items:1,copied_bytes:d.copy_bytes,..Default::default()})))
 }
 fn bound(&self,base:&[u8],uri:&str)->Result<(),ValueError>{if self.base_ptr!=base.as_ptr() as usize||self.base_len!=base.len()||self.uri_ptr!=uri.as_ptr() as usize||self.uri_len!=uri.len(){Err(invalid("URI key original input changed"))}else{Ok(())}}
 /// 📍️ Borrows a stable completed key; keep this owner and the original source alive during probing.
 pub(crate) fn result(&self)->Option<UriKeyResult<'_>>{match self.phase{Phase::Key=>Some(UriKeyResult::Key(self.key.as_ref()?.as_slice())),Phase::Unresolved=>Some(UriKeyResult::Unresolved),Phase::Unsafe=>Some(UriKeyResult::Unsafe),_=>None}}
 pub(crate) fn terminal_is_empty(&self)->bool{self.phase==Phase::Closed&&self.input.is_none()&&self.key.is_none()}
 pub(crate) fn is_closing(&self)->bool{matches!(self.phase,Phase::Closing|Phase::Closed)}
 /// ⛽️ Quotes one source byte, allocation, initialized byte, or original path-cursor action.
 pub(crate) fn next_demand(&self,base:&[u8],uri:&str)->Result<Option<(RetirementDemand,u64)>,ValueError>{
  self.bound(base,uri)?;if matches!(self.phase,Phase::Key|Phase::Unresolved|Phase::Unsafe){return Ok(None)}
  if self.is_closing(){return Err(invalid("URI key is closing"))}
  let capacity_bytes=if matches!(self.phase,Phase::AllocateInput|Phase::AllocateKey){self.cap}else{0};
  Ok(Some((RetirementDemand{copy_bytes:size_of::<Self>()+3,capacity_bytes,depth:1,..Default::default()},if self.phase==Phase::Path{2}else{1})))
 }
 fn fallback(&mut self){let input=self.input.as_mut().expect("allocated URI input");input.truncate(self.prefix);self.at=0;self.need=0;self.phase=Phase::Raw;}
 fn valid_utf8(&mut self,b:u8)->bool{
  if self.need!=0{if b<self.min||b>self.max{return false}self.need-=1;self.min=0x80;self.max=0xbf;return true}
  match b{0..=0x7f=>true,0xc2..=0xdf=>{self.need=1;true},0xe0=>{self.need=2;self.min=0xa0;true},0xe1..=0xec|0xee..=0xef=>{self.need=2;true},0xed=>{self.need=2;self.max=0x9f;true},0xf0=>{self.need=3;self.min=0x90;true},0xf1..=0xf3=>{self.need=3;true},0xf4=>{self.need=3;self.max=0x8f;true},_=>false}
 }
 fn decoded_done(&mut self){let input=self.input.as_ref().expect("allocated URI input");if input.get(self.prefix).is_some_and(|b|*b==b'/'||*b==b'\\'){self.phase=Phase::Unsafe}else{self.phase=Phase::AllocateKey}}
 /// ⏭️ Advances one bounded action; denied turns preserve all state and allocations.
 pub(crate) fn advance(&mut self,base:&[u8],uri:&str,effect:&mut RetainedAllocationEffect<'_>)->Result<Option<RetainedCloneProgress>,ValueError>{
  let Some((d,w))=self.next_demand(base,uri)?else{return Ok(None)};if effect.grant().maximum_items==0||!effect.funds(d,w)?{return Ok(None)}paid(effect,w)?;
  let mut progress=RetainedCloneProgress{copied_items:1,copied_bytes:d.copy_bytes,..Default::default()};let bytes=uri.as_bytes();
  match self.phase{
   Phase::Scan=>{if self.at==bytes.len()||matches!(bytes[self.at],b'?'|b'#'){
    self.end=self.at;self.cap=self.base_len+self.end+1;let data=self.end>=5&&bytes[..5].eq_ignore_ascii_case(b"data:");
    if self.end==0||data||self.remote{self.phase=Phase::Unresolved}else{self.phase=Phase::AllocateInput}self.at=0;
   }else{if bytes[self.at]==b':'&&bytes.get(self.at+1)==Some(&b'/')&&bytes.get(self.at+2)==Some(&b'/'){self.remote=true}self.at+=1}}
   Phase::AllocateInput|Phase::AllocateKey=>{
    let input=self.phase==Phase::AllocateInput;let mut v=Vec::new();let result=v.try_reserve_exact(self.cap);let capacity=v.capacity();*effect.actual()=Some(capacity);
    if input{*self.input=Some(v)}else{*self.key=Some(v)}progress.retained_capacity_bytes=capacity;
    if result.is_err()||capacity>effect.grant().maximum_capacity_bytes{self.phase=Phase::Closing;return Err(ValueError::literal(if result.is_err(){ValueRefusalKind::AllocationFailed}else{ValueRefusalKind::OwnershipLimit},"URI key allocation refused").with_retained_progress(progress))}
    self.phase=if input{Phase::Base}else{Phase::Initialize};self.at=0;
   }
   Phase::Base=>{let input=self.input.as_mut().expect("allocated URI input");if self.at<base.len(){input.push(base[self.at]);self.at+=1}else{if !base.is_empty(){input.push(b'/')}self.prefix=input.len();self.at=0;self.phase=Phase::Decode}}
   Phase::Decode=>{if self.at==self.end{if self.need!=0{self.fallback()}else{self.decoded_done()}}else{
    let b=bytes[self.at];let (value,width)=if b==b'%' {match (bytes.get(self.at+1).filter(|_|self.at+1<self.end).and_then(|x|hex(*x)),bytes.get(self.at+2).filter(|_|self.at+2<self.end).and_then(|x|hex(*x))){(Some(a),Some(b))=>(a*16+b,3),_=>{self.fallback();return Ok(Some(progress))}}}else{(b,1)};
    if !self.valid_utf8(value){self.fallback()}else{self.input.as_mut().expect("allocated URI input").push(value);self.at+=width}
   }}
   Phase::Raw=>{if self.at==self.end{self.decoded_done()}else{self.input.as_mut().expect("allocated URI input").push(bytes[self.at]);self.at+=1}}
   Phase::Initialize=>{let len=self.input.as_ref().expect("allocated URI input").len();let key=self.key.as_mut().expect("allocated URI key");if key.len()<len{key.push(0)}else{self.path=Some(PackagePathCursor::new(0..len,len).map_err(|_|invalid("URI path cursor extent"))?);self.phase=Phase::Path}}
   Phase::Path=>{let input=self.input.as_ref().expect("allocated URI input");let key=self.key.as_mut().expect("allocated URI key");let path=self.path.as_mut().expect("URI path cursor");let budget=path.next_step_budget(1).ok_or_else(||invalid("URI path cursor quote"))?;
    let(step,result)=path.advance(input,key,budget,&mut||true);if result.is_err(){self.phase=Phase::Unsafe}else if step.done{key.truncate(path.path_len());self.phase=Phase::Key}}
   _=>return Err(invalid("URI key invalid advance")),
  }Ok(Some(progress))
 }
 /// 🛑️ Admits cancellation, including after a completed or refused result.
 pub(crate) fn next_close_demand(&self)->Result<RetirementDemand,ValueError>{
  if !self.is_closing(){return Ok(Self::begin_close_demand())}
  Ok(self.close_demand()?.map_or_else(Default::default,|(d,_)|d))
 }
 fn begin_close_demand()->RetirementDemand{RetirementDemand{copy_bytes:size_of::<Phase>(),depth:1,..Default::default()}}
 pub(crate) fn begin_close(&mut self,effect:&mut RetainedAllocationEffect<'_>)->Result<Option<RetainedCloneProgress>,ValueError>{
  if self.is_closing(){return Err(invalid("URI key already closing"))}let d=Self::begin_close_demand();if effect.grant().maximum_items==0||!effect.funds(d,1)?{return Ok(None)}paid(effect,1)?;self.phase=Phase::Closing;Ok(Some(RetainedCloneProgress{copied_items:1,copied_bytes:d.copy_bytes,..Default::default()}))
 }
 /// 📏️ Quotes exactly one retained vector release or final fixed-frame close.
 pub(crate) fn close_demand(&self)->Result<Option<(RetirementDemand,u64)>,ValueError>{if self.phase==Phase::Closed{return Ok(None)}if self.phase!=Phase::Closing{return Err(invalid("URI key cancellation was not admitted"))}let release_bytes=self.key.as_ref().or(self.input.as_ref()).map_or(0,Vec::capacity);Ok(Some((RetirementDemand{copy_bytes:size_of::<Option<Vec<u8>>>()+size_of::<Phase>(),release_bytes,depth:1,..Default::default()},1)))}
 /// ♻️ Releases each retained allocation under its own original grant.
 pub(crate) fn close(&mut self,effect:&mut RetainedAllocationEffect<'_>)->Result<Option<RetainedCloneProgress>,ValueError>{let Some((d,w))=self.close_demand()?else{return Ok(None)};if effect.grant().maximum_items==0||!effect.funds(d,w)?{return Ok(None)}paid(effect,w)?;if self.key.is_some(){drop(self.key.take())}else if self.input.is_some(){drop(self.input.take())}else{self.path=None;self.phase=Phase::Closed}Ok(Some(RetainedCloneProgress{copied_items:1,copied_bytes:d.copy_bytes,released_bytes:d.release_bytes,..Default::default()}))}
}
impl Drop for PackageUriKey{fn drop(&mut self){assert!(std::thread::panicking()||self.terminal_is_empty(),"URI key requires paid close");if self.terminal_is_empty(){unsafe{ManuallyDrop::drop(&mut self.input);ManuallyDrop::drop(&mut self.key)}}}}
#[cfg(test)]
#[path="uri-key-tests.rs"]
mod tests;
