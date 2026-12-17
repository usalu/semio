//! 🧾️ Exact owned query output, retained until matching guest acknowledgement.
use semio_framework_actor::{OriginalJobOutcome,OriginalJobOutputState};

pub const MAXIMUM_RESPONSE_BYTES:usize=160;
/// 🪪️ Original job, operation and generation that alone own this receipt.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct QueryIdentity {pub job:u64,pub operation:u64,pub generation:u64}
/// 📦️ A terminal original query result.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum OriginalQueryResult {Absent,Missing,Available([u8;32])}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
enum Phase {Step,Read{length:usize,received:usize},Acknowledge{length:usize},Ready{length:usize},Taken}
/// 🔐️ Collects one bounded paged result and requires exact-source retirement before decoding.
pub struct OriginalQueryOutput {identity:QueryIdentity,phase:Phase,bytes:[u8;MAXIMUM_RESPONSE_BYTES]}
impl OriginalQueryOutput {
    /// 🌱️ Binds this owner to one original job operation and generation.
    pub fn new(identity:QueryIdentity)->Self{Self{identity,phase:Phase::Step,bytes:[0;MAXIMUM_RESPONSE_BYTES]}}
    /// 📥️ Accepts only an offer belonging to this exact operation.
    pub fn offer(&mut self,outcome:OriginalJobOutcome)->Result<(), &'static str>{
        if self.phase!=Phase::Step||self.identity!=(QueryIdentity{job:outcome.job,operation:outcome.operation,generation:outcome.generation}){return Err("query output identity or phase mismatch")}
        let length=match(outcome.state,outcome.byte_length){(OriginalJobOutputState::Running,0)=>0,(OriginalJobOutputState::Done,1..=160)=>outcome.byte_length as usize,_=>return Err("invalid query output offer")};
        self.phase=Phase::Read{length,received:0};Ok(())
    }
    /// 📃️ Receives the next contiguous output page, then an exact source-close marker.
    pub fn page(&mut self,identity:QueryIdentity,offset:u64,bytes:Option<&[u8]>,closed:bool)->Result<(), &'static str>{
        if identity!=self.identity{return Err("query output identity mismatch")}
        let Phase::Read{length,received}=self.phase else{return Err("query output is not readable")};
        if offset!=received as u64{return Err("query output offset mismatch")}
        match bytes{Some(bytes) if !closed&&!bytes.is_empty()&&bytes.len()<=length-received=>{let end=received+bytes.len();self.bytes[received..end].copy_from_slice(bytes);self.phase=Phase::Read{length,received:end};},None if closed&&received==length=>self.phase=Phase::Acknowledge{length},None if !closed=>{},_=>return Err("query output page mismatch")};Ok(())
    }
    /// ✅️ Records retirement only for the same owner; running output returns to the step phase.
    pub fn acknowledge(&mut self,identity:QueryIdentity,accepted:bool)->Result<bool,&'static str>{
        if identity!=self.identity{return Err("query output identity mismatch")}
        let Phase::Acknowledge{length}=self.phase else{return Err("query output not closed")};
        if !accepted{return Ok(false)}self.phase=if length==0{Phase::Step}else{Phase::Ready{length}};Ok(length!=0)
    }
    /// 🧾️ Takes and decodes the canonical result exactly once after retirement.
    pub fn take(&mut self)->Option<Result<OriginalQueryResult,&'static str>>{let Phase::Ready{length}=self.phase else{return None};self.phase=Phase::Taken;let result=decode(&self.bytes[..length]);self.bytes.fill(0);Some(result)}
    /// 🧹️ Hides the local receipt after cancellation; guest output still requires its own retirement.
    pub fn discard(&mut self){self.bytes.fill(0);self.phase=Phase::Taken}
}
/// 🔎️ Decodes the canonical bounded compact query result.
pub fn decode(bytes:&[u8])->Result<OriginalQueryResult,&'static str>{
    if bytes==b"{\"state\":\"absent\"}"{return Ok(OriginalQueryResult::Absent)}
    if bytes==b"{\"state\":\"missing\"}"{return Ok(OriginalQueryResult::Missing)}
    let body=bytes.strip_prefix(b"{\"state\":\"available\",\"blake3\":[").and_then(|b|b.strip_suffix(b"]}")).ok_or("invalid query result")?;
    if bytes.len()>MAXIMUM_RESPONSE_BYTES{return Err("query result too large")}
    let mut hash=[0;32];let mut parts=body.split(|b|*b==b',');
    for value in &mut hash {let part=parts.next().ok_or("short hash")?;if part.is_empty()||part.len()>3||part.len()>1&&part[0]==b'0'||!part.iter().all(u8::is_ascii_digit){return Err("invalid hash byte")}let mut n=0u16;for b in part{n=n*10+u16::from(*b-b'0')}*value=u8::try_from(n).map_err(|_|"hash byte overflow")?;}
    if parts.next().is_some(){return Err("long hash")}Ok(OriginalQueryResult::Available(hash))
}

#[cfg(test)]
mod tests {
 use super::*;
 #[test] fn running_receipts_and_invalid_outputs() {
  let id=QueryIdentity{job:5,operation:6,generation:7};let mut output=OriginalQueryOutput::new(id);
  let mut offer=OriginalJobOutcome{job:5,operation:6,generation:7,state:OriginalJobOutputState::Running,byte_length:1};
  assert!(output.offer(offer).is_err());offer.byte_length=0;output.offer(offer).unwrap();output.page(id,0,None,true).unwrap();assert!(!output.acknowledge(id,true).unwrap());
  offer.state=OriginalJobOutputState::Done;offer.byte_length=161;assert!(output.offer(offer).is_err());
  assert!(decode(b"{\"state\": \"absent\"}").is_err());
 }
 #[test] fn fixture_and_exact_output_owner(){
  let fixture:serde_json::Value=serde_json::from_str(include_str!("original-query-result.json")).unwrap();
  for result in fixture["results"].as_array().unwrap(){let state=result["state"].as_str().unwrap();let text=if state=="available"{format!("{{\"state\":\"available\",\"blake3\":{}}}",result["blake3"])}else{format!("{{\"state\":\"{state}\"}}")} ;assert!(decode(text.as_bytes()).is_ok());}
  for result in fixture["invalid"].as_array().unwrap(){assert!(decode(result.to_string().as_bytes()).is_err());}
  let id=QueryIdentity{job:1,operation:2,generation:3};let other=QueryIdentity{generation:4,..id};let mut output=OriginalQueryOutput::new(id);
  let offer=OriginalJobOutcome{job:1,operation:2,generation:3,state:OriginalJobOutputState::Done,byte_length:18};
  assert!(output.offer(OriginalJobOutcome{generation:4,..offer}).is_err());output.offer(offer).unwrap();
  let bytes=b"{\"state\":\"absent\"}";assert_eq!(bytes.len(),18);assert!(output.page(other,0,Some(bytes),false).is_err());
  output.page(id,0,Some(&bytes[..5]),false).unwrap();assert!(output.page(id,4,Some(&bytes[5..]),false).is_err());output.page(id,5,Some(&bytes[5..]),false).unwrap();
  assert!(output.take().is_none());output.page(id,18,None,true).unwrap();assert!(output.acknowledge(other,true).is_err());assert!(!output.acknowledge(id,false).unwrap());assert!(output.acknowledge(id,true).unwrap());assert_eq!(output.take(),Some(Ok(OriginalQueryResult::Absent)));assert!(output.take().is_none());
 }
}
