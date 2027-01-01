//! 📜️ Incremental, allocation-free graph scalar wire decoding.

pub const PROPERTY_WIRE_PREFIX:&str="~semio.property/v1~";
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum ScalarKind { String, Integer, Ref, Bytes }
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum ScalarWireError { Invalid, SourceChanged, OutputChanged, OutputTooSmall }

/// 🧵️ Retains cursor state; the caller owns the unchanged source and pre-admitted output.
#[derive(Clone,Copy)]
pub struct ScalarWireCursor {
 kind:ScalarKind, source:usize, source_len:usize, output:Option<usize>, offset:usize, written:usize,
 quartet:[u8;4], quartet_len:usize, output_len:usize, digits:usize, complete:bool,
}
fn digit(byte:u8)->Option<u8>{match byte{b'A'..=b'Z'=>Some(byte-b'A'),b'a'..=b'z'=>Some(byte-b'a'+26),b'0'..=b'9'=>Some(byte-b'0'+52),b'+'=>Some(62),b'/'=>Some(63),_=>None}}
impl ScalarWireCursor {
 /// 🛂️ Admits a scalar wire header without scanning or allocating its payload.
 pub fn new(source:&str)->Result<Self,ScalarWireError>{
  let (kind,offset)=if let Some(rest)=source.strip_prefix(PROPERTY_WIRE_PREFIX){
   let header=rest.as_bytes();if header.len()<2||header[1]!=b':'{return Err(ScalarWireError::Invalid)}
   let offset=PROPERTY_WIRE_PREFIX.len()+2;
   match header[0]{b'i'=>(ScalarKind::Integer,offset),b'r'=>(ScalarKind::Ref,offset),b'b'=>(ScalarKind::Bytes,offset),b's' if rest[2..].starts_with(PROPERTY_WIRE_PREFIX)=>(ScalarKind::String,offset),_=>return Err(ScalarWireError::Invalid)}
  }else{(ScalarKind::String,0)};
  let length=source.len()-offset;
  let output_len=if kind==ScalarKind::Bytes{
   if length%4!=0{return Err(ScalarWireError::Invalid)}
   let padding=usize::from(source.ends_with('='))+usize::from(source.ends_with("=="));
   length.checked_div(4).and_then(|n|n.checked_mul(3)).and_then(|n|n.checked_sub(padding)).ok_or(ScalarWireError::Invalid)?
  }else{length};
  Ok(Self{kind,source:source.as_ptr() as usize,source_len:source.len(),output:None,offset,written:0,quartet:[0;4],quartet_len:0,output_len,digits:0,complete:false})
 }
 /// 📏️ Names the exact output capacity the caller must admit before advancing.
 pub fn output_len(&self)->usize{self.output_len}
 /// 🔖️ Names the scalar variant selected by the wire header.
 pub fn kind(&self)->ScalarKind{self.kind}
 /// ⏱️ Processes at most the granted input bytes and reports work, copied bytes and completion.
 pub fn advance(&mut self,source:&str,output:&mut[u8],maximum_work:usize)->Result<(usize,usize,bool),ScalarWireError>{
  if source.as_ptr() as usize!=self.source || source.len()!=self.source_len{return Err(ScalarWireError::SourceChanged)}
  if output.len()<self.output_len{return Err(ScalarWireError::OutputTooSmall)}
  if self.output.is_some_and(|pointer|pointer!=output.as_mut_ptr() as usize){return Err(ScalarWireError::OutputChanged)}
  self.output=Some(output.as_mut_ptr() as usize);if self.complete{return Ok((0,0,true))}
  let mut work=0;let before=self.written;let bytes=source.as_bytes();
  while self.offset<bytes.len() && work<maximum_work{
   let byte=bytes[self.offset];self.offset+=1;work+=1;
   match self.kind{
    ScalarKind::Integer=>{
     if self.digits==0 && self.written==0 && (byte==b'-'||byte==b'+'){}
     else if byte.is_ascii_digit(){self.digits+=1}else{return Err(ScalarWireError::Invalid)}
     output[self.written]=byte;self.written+=1;
    },
    ScalarKind::String|ScalarKind::Ref=>{output[self.written]=byte;self.written+=1;},
    ScalarKind::Bytes=>{
     self.quartet[self.quartet_len]=byte;self.quartet_len+=1;
     if self.quartet_len==4{
      let q=self.quartet;let a=digit(q[0]).ok_or(ScalarWireError::Invalid)?;let b=digit(q[1]).ok_or(ScalarWireError::Invalid)?;
      let last=self.offset==bytes.len();let c=if q[2]==b'='{None}else{Some(digit(q[2]).ok_or(ScalarWireError::Invalid)?)};let d=if q[3]==b'='{None}else{Some(digit(q[3]).ok_or(ScalarWireError::Invalid)?)};
      if (!last&&(c.is_none()||d.is_none())) || (c.is_none()&&d.is_some()) || (c.is_none()&&(b&15)!=0) || (d.is_none()&&c.is_some_and(|v|(v&3)!=0)){return Err(ScalarWireError::Invalid)}
      output[self.written]=(a<<2)|(b>>4);self.written+=1;
      if let Some(c)=c{output[self.written]=(b<<4)|(c>>2);self.written+=1;if let Some(d)=d{output[self.written]=(c<<6)|d;self.written+=1;}}
      self.quartet_len=0;
     }
    }
   }
  }
  if self.offset==bytes.len(){if self.kind==ScalarKind::Integer && self.digits==0{return Err(ScalarWireError::Invalid)}if self.quartet_len!=0||self.written!=self.output_len{return Err(ScalarWireError::Invalid)}self.complete=true;}
  Ok((work,self.written-before,self.complete))
 }
}

#[cfg(test)]
mod tests {
 use super::{ScalarKind,ScalarWireCursor,ScalarWireError};
 fn decode(source:&str)->Result<(ScalarKind,Vec<u8>),ScalarWireError>{let mut cursor=ScalarWireCursor::new(source)?;let mut output=vec![0;cursor.output_len()];loop{let(work,_,done)=cursor.advance(source,&mut output,1)?;assert!(work<=1);if done{return Ok((cursor.kind(),output))}}}
 #[test]
 fn chunks_preserve_exact_wire_values(){
  assert_eq!(decode("~semio.property/v1~i:9007199254740993"),Ok((ScalarKind::Integer,b"9007199254740993".to_vec())));
  assert_eq!(decode("~semio.property/v1~b:AAH+/w=="),Ok((ScalarKind::Bytes,vec![0,1,254,255])));
  assert_eq!(decode("~semio.property/v1~s:~semio.property/v1~i:2"),Ok((ScalarKind::String,b"~semio.property/v1~i:2".to_vec())));
  assert_eq!(decode("~semio.property/v1~r:asset:/雪\0end"),Ok((ScalarKind::Ref,"asset:/雪\0end".as_bytes().to_vec())));
 }
 #[test]
 fn invalid_and_noncanonical_wires_refuse(){
  for input in ["~semio.property/v1~i:","~semio.property/v1~i:-","~semio.property/v1~i:1.0","~semio.property/v1~b:AB==","~semio.property/v1~b:AA=A","~semio.property/v1~s:plain","~semio.property/v1~x:0"]{assert!(decode(input).is_err(),"{input}");}
 }
 #[test]
 fn source_and_output_must_remain_original(){
  let original=String::from("~semio.property/v1~i:12");let other=original.clone();let mut cursor=ScalarWireCursor::new(&original).unwrap();let(mut output,mut replacement)=(vec![0;2],vec![0;2]);
  assert_eq!(cursor.advance(&other,&mut output,1),Err(ScalarWireError::SourceChanged));assert_eq!(cursor.advance(&original,&mut output,1),Ok((1,1,false)));assert_eq!(cursor.advance(&original,&mut replacement,1),Err(ScalarWireError::OutputChanged));
 }
}
