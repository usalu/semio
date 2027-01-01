//! 🛫️ Incremental, allocation-free graph scalar wire encoding.
use super::wire::{ScalarWireError,PROPERTY_WIRE_PREFIX};

/// 🌱️ An original scalar held unchanged while its wire output is assembled.
pub enum ScalarSource<'a>{String(&'a str),Integer(&'a str),Ref(&'a str),Bytes(&'a[u8])}

/// 🧵️ Retains progress while the caller owns the admitted output buffer.
pub struct ScalarWireEncoder<'a>{source:ScalarSource<'a>,header:Option<&'static str>,length:usize,offset:usize,output:Option<usize>,digits:usize}

impl<'a> ScalarWireEncoder<'a>{
 /// 📏️ Computes the exact wire output size without reading an unbounded payload.
 pub fn new(source:ScalarSource<'a>)->Result<Self,ScalarWireError>{
  let (header,payload)=match &source{
   ScalarSource::String(value)=>(value.starts_with(PROPERTY_WIRE_PREFIX).then_some("~semio.property/v1~s:"),value.len()),
   ScalarSource::Integer(value)=>(Some("~semio.property/v1~i:"),value.len()),
   ScalarSource::Ref(value)=>(Some("~semio.property/v1~r:"),value.len()),
   ScalarSource::Bytes(value)=>{let padded=value.len().checked_add(2).and_then(|n|n.checked_div(3)).and_then(|n|n.checked_mul(4)).ok_or(ScalarWireError::Invalid)?;(Some("~semio.property/v1~b:"),padded)},
  };
  let length=header.map_or(0,str::len).checked_add(payload).ok_or(ScalarWireError::Invalid)?;
  Ok(Self{source,header,length,offset:0,output:None,digits:0})
 }
 /// 📏️ Names the pre-admitted output length.
 pub fn output_len(&self)->usize{self.length}
 /// ⏱️ Writes at most the granted output bytes and reports work, bytes copied and completion.
 pub fn advance(&mut self,output:&mut[u8],maximum_work:usize)->Result<(usize,usize,bool),ScalarWireError>{
  if output.len()<self.length{return Err(ScalarWireError::OutputTooSmall)}
  if self.output.is_some_and(|pointer|pointer!=output.as_mut_ptr() as usize){return Err(ScalarWireError::OutputChanged)}self.output=Some(output.as_mut_ptr() as usize);
  let mut work=0;let header=self.header.unwrap_or("").as_bytes();
  while self.offset<self.length&&work<maximum_work{
   let byte=if self.offset<header.len(){header[self.offset]}else{
    let index=self.offset-header.len();match &self.source{
     ScalarSource::String(value)|ScalarSource::Ref(value)=>value.as_bytes()[index],
     ScalarSource::Integer(value)=>{let byte=value.as_bytes()[index];if index==0&&(byte==b'-'||byte==b'+'){}else if byte.is_ascii_digit(){self.digits+=1}else{return Err(ScalarWireError::Invalid)}byte},
     ScalarSource::Bytes(value)=>{const ALPHABET:&[u8;64]=b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";let group=index/4;let part=index%4;let at=group*3;let a=value[at];let b=value.get(at+1).copied();let c=value.get(at+2).copied();match part{0=>ALPHABET[(a>>2)as usize],1=>ALPHABET[(((a&3)<<4)|(b.unwrap_or(0)>>4))as usize],2=>b.map_or(b'=',|b|ALPHABET[(((b&15)<<2)|(c.unwrap_or(0)>>6))as usize]),_=>c.map_or(b'=',|c|ALPHABET[(c&63)as usize])}}
    }
   };
   output[self.offset]=byte;self.offset+=1;work+=1;
  }
  let done=self.offset==self.length;if done&&matches!(&self.source,ScalarSource::Integer(_))&&self.digits==0{return Err(ScalarWireError::Invalid)}
  Ok((work,work,done))
 }
}

#[cfg(test)]
mod tests{
 use super::{ScalarSource,ScalarWireEncoder};
 fn encode(value:ScalarSource<'_>)->Result<String,super::ScalarWireError>{let mut cursor=ScalarWireEncoder::new(value)?;let mut output=vec![0;cursor.output_len()];loop{let(work,_,done)=cursor.advance(&mut output,1)?;assert!(work<=1);if done{return Ok(String::from_utf8(output).unwrap())}}}
 #[test]
 fn chunks_encode_distinct_scalars(){
  assert_eq!(encode(ScalarSource::Integer("9007199254740993")).unwrap(),"~semio.property/v1~i:9007199254740993");
  assert_eq!(encode(ScalarSource::Bytes(&[0,1,254,255])).unwrap(),"~semio.property/v1~b:AAH+/w==");
  assert_eq!(encode(ScalarSource::String("~semio.property/v1~i:2")).unwrap(),"~semio.property/v1~s:~semio.property/v1~i:2");
  assert_eq!(encode(ScalarSource::Ref("asset:/雪\0end")).unwrap(),"~semio.property/v1~r:asset:/雪\0end");
  assert!(encode(ScalarSource::Integer("-")).is_err());
 }
}
