//! 📚️ Bounded canonical framing for a paged cold parent pair.
use semio_framework_job::{OriginalSourceBinding,OriginalTurnFailure,StepContext};
use semio_framework_value::{ByteReadSource,RetainedCloneProgress,ValueError};
use std::mem::size_of;

pub struct ColdPagedFrame {
 pack_len:usize,spr_len:usize,pack_var:[u8;10],spr_var:[u8;10],pack_var_len:usize,spr_var_len:usize,total:usize,
 source:Option<OriginalSourceBinding>,hashed:usize,digest:semio_framework_hash::Sha256,closed:bool,
}
fn encode_length(mut n:usize)->([u8;10],usize){let mut out=[0u8;10];let mut len=0;while n>=128{out[len]=(n as u8&127)|128;n>>=7;len+=1}out[len]=n as u8;(out,len+1)}
impl ColdPagedFrame {
 pub fn new(pack_len:usize,spr_len:usize)->Result<Self,ValueError>{
  if pack_len==0||spr_len==0{return Err(ValueError::invariant("cold parent fields must be nonempty"))}
  let(pack_var,pack_var_len)=encode_length(pack_len);let(spr_var,spr_var_len)=encode_length(spr_len);
  let total=2usize.checked_add(pack_var_len).and_then(|v|v.checked_add(pack_len)).and_then(|v|v.checked_add(spr_var_len)).and_then(|v|v.checked_add(spr_len)).ok_or_else(||ValueError::invariant("cold frame length overflow"))?;
  Ok(Self{pack_len,spr_len,pack_var,spr_var,pack_var_len,spr_var_len,total,source:None,hashed:0,digest:semio_framework_hash::Sha256::new(),closed:false})
 }
 pub fn len(&self)->usize{self.total}
 pub fn read_at(&self,pack:&dyn ByteReadSource,spr:&dyn ByteReadSource,offset:usize,out:&mut [u8])->Result<usize,ValueError>{
  if self.closed||pack.byte_len()!=self.pack_len||spr.byte_len()!=self.spr_len||offset>self.total{return Err(ValueError::invariant("cold frame source changed extent"))}
  let mut at=offset;let mut written=0;let limit=out.len().min(self.total-offset);
  let pack_var_end=1+self.pack_var_len;let pack_end=pack_var_end+self.pack_len;let spr_var_end=pack_end+self.spr_var_len;let spr_end=spr_var_end+self.spr_len;
  while written<limit{
   let count=if at==0{out[written]=1;1}
   else if at<pack_var_end{let start=at-1;let n=(self.pack_var_len-start).min(limit-written);out[written..written+n].copy_from_slice(&self.pack_var[start..start+n]);n}
   else if at<pack_end{pack.read_bytes(at-pack_var_end,&mut out[written..written+(pack_end-at).min(limit-written)])}
   else if at<spr_var_end{let start=at-pack_end;let n=(self.spr_var_len-start).min(limit-written);out[written..written+n].copy_from_slice(&self.spr_var[start..start+n]);n}
   else if at<spr_end{spr.read_bytes(at-spr_var_end,&mut out[written..written+(spr_end-at).min(limit-written)])}
   else{out[written]=0;1};
   if count==0||count>limit-written{return Err(ValueError::invariant("cold frame source lost its byte frontier"))}at+=count;written+=count;
  }Ok(written)
 }
 pub fn hash_step(&mut self,pack:&dyn ByteReadSource,spr:&dyn ByteReadSource,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
  cx.original_source_parent()?;
  if self.closed{return Err(ValueError::invariant("closed cold frame cannot resume").into())}
  if self.source.is_some_and(|source|!source.matches(cx)){return Err(ValueError::invariant("cold frame requires its original Source").into())}
  if self.source.is_none(){let progress=RetainedCloneProgress{copied_items:1,copied_bytes:size_of::<Self>(),..Default::default()};if cx.should_yield()||cx.fuel_remaining()==0||!progress.fits(cx.retained_grant()){return Ok(false)}cx.consume_retained(progress)?;cx.consume_fuel(1);self.source=Some(OriginalSourceBinding::borrow(cx));return Ok(false)}
  if self.hashed==self.total{return Ok(true)}
  let count=(self.total-self.hashed).min(4096);let grant=cx.retained_grant();
  let Some((result,work))=cx.with_original_source_effect(grant,|_,effect|->Result<Option<RetainedCloneProgress>,ValueError>{
   let copy=size_of::<semio_framework_hash::Sha256>()+count;
   if effect.grant().maximum_items==0||effect.grant().maximum_depth==0||effect.grant().maximum_copy_bytes<copy||effect.remaining_work_units()?<count as u64||!effect.performed(count as u64)?{return Ok(None)}
   let mut bytes=[0u8;4096];let actual=self.read_at(pack,spr,self.hashed,&mut bytes[..count])?;if actual!=count{return Err(ValueError::invariant("cold frame hash frontier changed"))}
   self.digest.update(&bytes[..count]);self.hashed+=count;
   Ok(Some(RetainedCloneProgress{copied_items:1,copied_bytes:copy,..Default::default()}))
  })? else{return Ok(false)};
  cx.consume_work(work);if let Some(progress)=result?{cx.consume_retained(progress)?}Ok(self.hashed==self.total)
 }
 pub fn digest(&self,cx:&StepContext<'_>)->Option<[u8;32]>{if !self.closed&&self.source.is_some_and(|source|source.matches(cx))&&self.hashed==self.total{Some(self.digest.clone().finalize())}else{None}}
 pub fn close(&mut self,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
  cx.original_source_parent()?;if self.source.is_some_and(|source|!source.matches(cx)){return Err(ValueError::invariant("cold frame close requires its original Source").into())}
  if self.closed{return Ok(true)}
  let progress=RetainedCloneProgress{copied_items:1,copied_bytes:size_of::<Option<OriginalSourceBinding>>()+size_of::<bool>(),..Default::default()};
  if cx.retirement_should_yield()||cx.fuel_remaining()==0||!progress.fits(cx.retained_grant()){return Ok(false)}
  cx.consume_retained(progress)?;cx.consume_fuel(1);self.source=None;self.closed=true;Ok(true)
 }
}
impl Drop for ColdPagedFrame {fn drop(&mut self){assert!(std::thread::panicking()||self.source.is_none(),"cold frame requires original Source retirement");}}
