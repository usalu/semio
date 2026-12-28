//! 🧵️ Bounded host-side validation for a future operation-owned segmented download reader.

const PREFIX:&str="semio-segmented-handle-v1:";
pub(super) const CHUNK_BYTES:usize=4096;
pub(super) const MAXIMUM_CHUNKS:usize=196_608;
pub(super) const MAXIMUM_BYTES:usize=805_306_368;

#[derive(Clone,Copy,Debug,Eq,PartialEq)]
pub(super) enum Encoding{Identity,Base64}
#[derive(Clone,Copy,Debug,Eq,PartialEq)]
pub(super) struct Marker{pub operation:u64,pub encoding:Encoding}

/// 🪪️ Distinguishes an inline effect from a canonical operation-owned marker.
pub(super) fn marker(data:&str,encoding:Option<&str>)->Result<Option<Marker>,&'static str>{
 let Some(text)=encoding.filter(|text|text.starts_with(PREFIX))else{return Ok(None)};
 let encoding=match text{"semio-segmented-handle-v1:identity"=>Encoding::Identity,"semio-segmented-handle-v1:base64"=>Encoding::Base64,_=>return Err("segmented-download-marker-invalid")};
 if data.is_empty()||data.starts_with('0')||!data.bytes().all(|byte|byte.is_ascii_digit()){return Err("segmented-download-operation-invalid")}
 let operation=data.parse::<u64>().map_err(|_|"segmented-download-operation-invalid")?;
 if operation==0{return Err("segmented-download-operation-invalid")}Ok(Some(Marker{operation,encoding}))
}
fn sextet(value:u8)->Option<u8>{match value{b'A'..=b'Z'=>Some(value-b'A'),b'a'..=b'z'=>Some(value-b'a'+26),b'0'..=b'9'=>Some(value-b'0'+52),b'+'=>Some(62),b'/'=>Some(63),_=>None}}
fn quad(input:[u8;4],last:bool,output:&mut Vec<u8>)->Result<(),&'static str>{
 let a=sextet(input[0]).ok_or("segmented-download-base64-invalid")?;let b=sextet(input[1]).ok_or("segmented-download-base64-invalid")?;
 let c=if input[2]==b'=' {if !last||input[3]!=b'=' {return Err("segmented-download-base64-invalid")}None}else{Some(sextet(input[2]).ok_or("segmented-download-base64-invalid")?)};
 let d=if input[3]==b'=' {if !last{return Err("segmented-download-base64-invalid")}None}else{Some(sextet(input[3]).ok_or("segmented-download-base64-invalid")?)};
 if c.is_none()&&d.is_some(){return Err("segmented-download-base64-invalid")}output.push((a<<2)|(b>>4));if let Some(c)=c{output.push((b<<4)|(c>>2));if let Some(d)=d{output.push((c<<6)|d)}}Ok(())
}

/// 🔢️ Checks each wire chunk before a caller writes it to an abortable host sink.
pub(super) struct Decoder{encoding:Encoding,maximum:usize,source_bytes:usize,chunks:usize,tail:[u8;8],tail_len:usize,finished:bool,failed:bool}
impl Decoder{
 pub fn new(encoding:Encoding,maximum:usize)->Result<Self,&'static str>{if maximum>MAXIMUM_BYTES{return Err("segmented-download-cap-invalid")}Ok(Self{encoding,maximum,source_bytes:0,chunks:0,tail:[0;8],tail_len:0,finished:false,failed:false})}
 /// 📥️ Returns at most one decoded input chunk, retaining only an incomplete final quartet.
 pub fn push(&mut self,chunk:&[u8])->Result<Vec<u8>,&'static str>{let result=self.push_inner(chunk);if result.is_err(){self.failed=true}result}
 fn push_inner(&mut self,chunk:&[u8])->Result<Vec<u8>,&'static str>{
  if self.finished||self.failed{return Err("segmented-download-retired")}if chunk.is_empty(){return Err("segmented-download-chunk-empty")}if chunk.len()>CHUNK_BYTES{return Err("segmented-download-chunk-over-cap")}
  let chunks=self.chunks.checked_add(1).filter(|n|*n<=MAXIMUM_CHUNKS).ok_or("segmented-download-outstanding-over-cap")?;let total=self.source_bytes.checked_add(chunk.len()).filter(|n|*n<=self.maximum).ok_or("segmented-download-total-over-cap")?;
  let mut output=Vec::new();output.try_reserve_exact(chunk.len()+4).map_err(|_|"segmented-download-allocation-failed")?;
  if self.encoding==Encoding::Identity{output.extend_from_slice(chunk)}else{for &byte in chunk{if !byte.is_ascii(){return Err("segmented-download-base64-invalid")}self.tail[self.tail_len]=byte;self.tail_len+=1;if self.tail_len==8{quad([self.tail[0],self.tail[1],self.tail[2],self.tail[3]],false,&mut output)?;self.tail.copy_within(4..8,0);self.tail_len=4;}}}
  self.chunks=chunks;self.source_bytes=total;Ok(output)
 }
 /// 🏁️ Validates the terminal Base64 quartet before the host may commit its sink.
 pub fn finish(&mut self)->Result<Vec<u8>,&'static str>{let result=self.finish_inner();if result.is_err(){self.failed=true}result}
 fn finish_inner(&mut self)->Result<Vec<u8>,&'static str>{
  if self.finished||self.failed{return Err("segmented-download-retired")}let mut output=Vec::new();if self.encoding==Encoding::Base64&&self.tail_len!=0{if self.tail_len!=4{return Err("segmented-download-base64-invalid")}output.try_reserve_exact(3).map_err(|_|"segmented-download-allocation-failed")?;quad([self.tail[0],self.tail[1],self.tail[2],self.tail[3]],true,&mut output)?;}self.finished=true;Ok(output)
 }
}

#[cfg(test)]
mod tests{
 use super::*;
 #[test]
 fn neutral_cases_preserve_bytes_and_refuse_invalid_segments(){
  let fixture:serde_json::Value=serde_json::from_str(include_str!("cases.json")).unwrap();for case in fixture["cases"].as_array().unwrap(){
   let result=(||->Result<Vec<u8>,&'static str>{let marker=marker(case["operation"].as_str().unwrap(),case["encoding"].as_str())?.ok_or("missing marker")?;let mut decoder=Decoder::new(marker.encoding,MAXIMUM_BYTES)?;let mut result=Vec::new();for row in case["chunks"].as_array().unwrap(){let bytes:Vec<u8>=row.as_array().unwrap().iter().map(|value|value.as_u64().unwrap() as u8).collect();result.extend(decoder.push(&bytes)?)}result.extend(decoder.finish()?);Ok(result)})();
   assert_eq!(result.is_ok(),case["valid"].as_bool().unwrap(),"{}",case["name"]);if let Ok(bytes)=result{let expected:Vec<u8>=case["bytes"].as_array().unwrap().iter().map(|value|value.as_u64().unwrap() as u8).collect();assert_eq!(bytes,expected,"{}",case["name"])}
  }
  assert_eq!(marker("not-an-operation",Some("base64")).unwrap(),None);
 }
 #[test]
 fn limits_match_the_shared_language_neutral_contract(){
  let law:serde_json::Value=serde_json::from_str(include_str!("../../../../../../../../../../../../../🔨️modules/🎭️actor/📮️shard-client/📤️segmented-download/🧪️tests/🧫️fixtures/🔣️.json")).unwrap();let contract=&law["contract"];assert_eq!(CHUNK_BYTES,contract["chunkBytes"].as_u64().unwrap() as usize);assert_eq!(MAXIMUM_CHUNKS,contract["maximumOutstandingChunks"].as_u64().unwrap() as usize);assert_eq!(MAXIMUM_BYTES,contract["maximumTotalBytes"].as_u64().unwrap() as usize);assert_eq!(u64::MAX.to_string(),contract["maximumOperationId"].as_str().unwrap());
  assert!(Decoder::new(Encoding::Identity,MAXIMUM_BYTES+1).is_err());let mut decoder=Decoder::new(Encoding::Identity,1).unwrap();assert!(decoder.push(&[0,1]).is_err());let mut decoder=Decoder::new(Encoding::Identity,MAXIMUM_BYTES).unwrap();assert!(decoder.push(&vec![0;CHUNK_BYTES+1]).is_err());
 }
}
