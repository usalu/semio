//! 🖼️ Incremental PNG data URI decoding without contiguous payload ownership.
use semio_framework_io_base64::{decode_standard_quad,Base64Error};

const HEADER:&[u8]=b"data:image/png;base64,";
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum Demand{Read(usize),Write(u8),Complete}
#[derive(Clone,Debug,PartialEq,Eq)]
pub enum Refusal{Header,Length,Limit,Base64(Base64Error),Protocol}
pub struct PagedPngDataUriReader{length:usize,position:usize,limit:usize,emitted:usize,quad:[u8;4],filled:usize,decoded:[u8;3],ready:usize,written:usize,failed:Option<Refusal>}
impl PagedPngDataUriReader{
 pub fn new(length:usize,limit:usize)->Result<Self,Refusal>{
  if length<HEADER.len()||!(length-HEADER.len()).is_multiple_of(4){return Err(Refusal::Length)}
  Ok(Self{length,position:0,limit,emitted:0,quad:[0;4],filled:0,decoded:[0;3],ready:0,written:0,failed:None})
 }
 pub fn demand(&self)->Result<Demand,Refusal>{
  if let Some(error)=&self.failed{return Err(error.clone())}
  if self.written<self.ready{return Ok(Demand::Write(self.decoded[self.written]))}
  if self.position<self.length{return Ok(Demand::Read(self.position))}
  Ok(Demand::Complete)
 }
 pub fn accept_byte(&mut self,byte:u8)->Result<(),Refusal>{
  if !matches!(self.demand()?,Demand::Read(_)){return Err(Refusal::Protocol)}
  if self.position<HEADER.len(){if byte!=HEADER[self.position]{self.failed=Some(Refusal::Header);return Err(Refusal::Header)}self.position+=1;return Ok(())}
  self.quad[self.filled]=byte;self.filled+=1;self.position+=1;
  if self.filled==4{
   let index=self.position-HEADER.len()-4;
   let (decoded,count)=match decode_standard_quad(self.quad,index,self.position==self.length){Ok(value)=>value,Err(error)=>{let error=Refusal::Base64(error);self.failed=Some(error.clone());return Err(error)}};
   if self.emitted.checked_add(count).is_none_or(|n|n>self.limit){self.failed=Some(Refusal::Limit);return Err(Refusal::Limit)}
   self.decoded=decoded;self.ready=count;self.written=0;self.filled=0;
  }
  Ok(())
 }
 pub fn accept_write(&mut self)->Result<(),Refusal>{
  if !matches!(self.demand()?,Demand::Write(_)){return Err(Refusal::Protocol)}
  self.written+=1;self.emitted+=1;Ok(())
 }
 pub fn emitted(&self)->usize{self.emitted}
}
