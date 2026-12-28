//! 🔤️ Retained base64 encoding consumes one input byte per work unit and withholds its output until complete.
use super::{base64_standard_word,Base64ControlError};

/// 🎟️ One turn's input work, output copying and private output capacity allowance.
#[derive(Clone,Copy,Debug,Default,PartialEq,Eq)]
pub struct Base64EncodeGrant {pub work_units:usize,pub copy_bytes:usize,pub capacity_bytes:usize}
/// 🧮️ Actual work and retained output backing for the most recent turn.
#[derive(Clone,Copy,Debug,Default,PartialEq,Eq)]
pub struct Base64EncodeReceipt {pub work_units:usize,pub read_bytes:usize,pub copied_bytes:usize,pub allocated_capacity_bytes:usize}
/// ♻️ Returns the original input and any untransferred output to the caller for retirement.
pub struct Base64EncodeParts {pub input:Vec<u8>,pub output:Option<Vec<u8>>}
/// 🧵️ Owns its immutable input and private fixed-capacity output across caller-granted turns.
pub struct Base64EncodeCursor {input:Vec<u8>,output:Option<Vec<u8>>,output_length:usize,prefix:&'static str,at:usize,carry:[u8;3],carry_len:usize,complete:bool,cancelled:bool,transferred:bool,last:Base64EncodeReceipt}
impl Base64EncodeCursor {
 /// 🌱️ Takes the original byte owner without copying and refuses an excessive encoded extent.
 pub fn new(input:Vec<u8>,maximum_output_bytes:usize)->Result<Self,(Base64ControlError,Vec<u8>)>{
  Self::new_prefixed(input,"",maximum_output_bytes)
 }
 /// 🔗️ Encodes into the same allocation as a fixed UTF-8 prefix, included in all output limits.
 pub fn new_prefixed(input:Vec<u8>,prefix:&'static str,maximum_output_bytes:usize)->Result<Self,(Base64ControlError,Vec<u8>)>{
  let Some(length)=input.len().div_ceil(3).checked_mul(4).and_then(|length| length.checked_add(prefix.len())) else{return Err((Base64ControlError::OutputLimit,input));};
  if length>maximum_output_bytes{return Err((Base64ControlError::OutputLimit,input));}
  Ok(Self{input,output:None,output_length:length,prefix,at:0,carry:[0;3],carry_len:0,complete:false,cancelled:false,transferred:false,last:Default::default()})
 }
 /// 📐️ Nominal backing bytes quoted before the first active turn.
 pub fn next_capacity_byte_demand(&self)->usize{if self.output.is_none()&&!self.cancelled&&!self.transferred{self.output_length}else{0}}
 /// 📊️ Reports whether output may be transferred.
 pub fn complete(&self)->bool{self.complete&&!self.cancelled}
 /// 📍️ Bytes read from the retained original input.
 pub fn consumed(&self)->usize{self.at}
 /// 🧾️ Reports the actual preceding turn, including retained capacity on refusal.
 pub fn last_receipt(&self)->Base64EncodeReceipt{self.last}
 /// ⏭️ Consumes at most the granted source bytes and charges four copied bytes per emitted word.
 pub fn advance(&mut self,grant:Base64EncodeGrant)->Result<Base64EncodeReceipt,Base64ControlError>{
  self.last=Default::default();if self.cancelled||self.transferred{return Err(Base64ControlError::Cancelled);}if self.complete||grant.work_units==0{return Ok(self.last);}
  if self.output.is_none(){
   if grant.capacity_bytes<self.output_length || grant.copy_bytes<self.prefix.len() || grant.work_units<self.prefix.len(){return Ok(self.last);}
   let mut output=Vec::new();output.try_reserve_exact(self.output_length).map_err(|_|Base64ControlError::OutputLimit)?;
   self.last.allocated_capacity_bytes=output.capacity();self.output=Some(output);
   if self.last.allocated_capacity_bytes>grant.capacity_bytes{self.cancelled=true;return Err(Base64ControlError::OutputLimit);}
   self.output.as_mut().unwrap().extend_from_slice(self.prefix.as_bytes());
   self.last.copied_bytes=self.prefix.len();
   self.last.work_units=self.prefix.len();
  }
  if self.input.is_empty(){self.complete=true;self.last.work_units=self.last.work_units.max(1);return Ok(self.last);}
  while self.last.work_units<grant.work_units&&self.at<self.input.len(){
   let emits=self.carry_len==2||self.at+1==self.input.len();if emits&&grant.copy_bytes.saturating_sub(self.last.copied_bytes)<4{break;}
   self.carry[self.carry_len]=self.input[self.at];self.carry_len+=1;self.at+=1;self.last.work_units+=1;self.last.read_bytes+=1;
   if emits{let word=base64_standard_word(&self.carry[..self.carry_len]);self.output.as_mut().unwrap().extend_from_slice(&word);self.last.copied_bytes+=4;self.carry_len=0;}
  }
  if self.at==self.input.len(){self.complete=true;}Ok(self.last)
 }
 /// 🛑️ Withholds partial output while retaining all backing for caller-controlled retirement.
 pub fn cancel(&mut self){self.cancelled=true;}
 /// 📤️ Transfers only a complete output, at most once.
 pub fn take_output(&mut self)->Option<Vec<u8>>{if !self.complete||self.cancelled||self.transferred{return None;}self.transferred=true;self.output.take()}
 /// 🔤️ Transfers text without another scan: the only writes copy a UTF-8 prefix or ASCII encoding words.
 pub fn take_text(&mut self)->Option<String>{
  self.take_output().map(|bytes| unsafe { String::from_utf8_unchecked(bytes) })
 }
 /// ♻️ Consumes the cursor and returns every remaining owned buffer.
 pub fn withdraw(self)->Base64EncodeParts{Base64EncodeParts {input:self.input,output:self.output}}
}