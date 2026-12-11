//! 🔎️ Source-funded immutable query wire, without actor authority.
use super::{OwnedOriginalQueryInput,ValueError,ValueRefusalKind};
use semio_framework_job::{OriginalSourceBinding,OriginalTurnFailure,StepContext};
use semio_framework_value::{RetainedCloneProgress,retirement::controlled::ControlledRetirement};
use semio_framework_pack_json::{JsonWriteNode as Node,JsonWriteSource};
use semio_framework_pack_json_source::SourceJsonEncoder;
fn invalid()->ValueError{ValueError::literal(ValueRefusalKind::InvalidValue,"original query source changed or is closing")}
struct View<'a>(&'a OwnedOriginalQueryInput<'a>);
impl JsonWriteSource for View<'_>{
 fn node_at_path(&self,path:&[usize])->Result<Node<'_>,ValueError>{
  let input=self.0;Ok(match path{
   []=>Node::Object(5),[0]=>Node::String(input.artifact_schema),[1]=>Node::Array(input.pack.len()),
   [2]=>Node::Array(input.spr.len()),[3]=>Node::String(input.document_id),[4]=>Node::String(input.link_id),
   [1,i]=>Node::Number(semio_framework_value::Number::UInt(u64::from(*input.pack.get(*i).ok_or_else(invalid)?))),
   [2,i]=>Node::Number(semio_framework_value::Number::UInt(u64::from(*input.spr.get(*i).ok_or_else(invalid)?))),
   _=>return Err(invalid()),
  })
 }
 fn object_key_at_path(&self,path:&[usize],index:usize)->Result<&str,ValueError>{
  if !path.is_empty(){return Err(invalid())}
  ["artifact_schema","pack","spr","document_id","link_id"].get(index).copied().ok_or_else(invalid)
 }
}
/// 📥️ Holds the exact borrowed query inputs and their single immutable Source-funded wire until paid close.
pub struct OriginalQueryInputOwner<'a>{
 binding:OriginalSourceBinding,epoch:u64,input:OwnedOriginalQueryInput<'a>,encoder:SourceJsonEncoder,
 output:Option<Vec<u8>>,retirement:Option<ControlledRetirement<Vec<u8>>>,closing:bool,
}
impl<'a> OriginalQueryInputOwner<'a>{
 pub fn admit(input:&mut Option<OwnedOriginalQueryInput<'a>>,output:&mut Option<Self>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
  cx.original_source_parent()?;
  if input.is_none()||output.is_some(){return Err(invalid().into())}
  let epoch=cx.original_source_epoch().ok_or_else(invalid)?;
  if !cx.retained_recipient_is_admitted()||!super::super::original_call::metadata(cx,std::mem::size_of::<Self>())?{return Ok(false)}
  *output=Some(Self{binding:OriginalSourceBinding::borrow(cx),epoch,input:input.take().unwrap(),encoder:SourceJsonEncoder::new(),output:None,retirement:None,closing:false});Ok(true)
 }
 fn validate(&self,cx:&StepContext<'_>)->Result<(),OriginalTurnFailure>{
  cx.original_source_parent()?;if !self.binding.matches(cx)||cx.original_source_epoch().is_none_or(|epoch|epoch<self.epoch){return Err(invalid().into())}Ok(())
 }
 pub fn advance(&mut self,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
  self.validate(cx)?;if self.closing{return Err(invalid().into())}self.encoder.advance(&View(&self.input),&mut self.output,cx)
 }
 pub fn bytes<'b>(&'b self,cx:&StepContext<'_>)->Result<Option<&'b[u8]>,OriginalTurnFailure>{
  self.validate(cx)?;if self.closing{return Err(invalid().into())}Ok(self.encoder.output_is_ready(&self.output).then(||self.output.as_deref()).flatten())
 }
 pub fn close_step(&mut self,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
  self.validate(cx)?;
  if !self.closing{if !super::super::original_call::retirement_metadata(cx,std::mem::size_of::<bool>())?{return Ok(false)}self.closing=true;return Ok(false)}
  if self.output.is_some(){
   if !super::super::original_call::retirement_metadata(cx,std::mem::size_of::<Option<Vec<u8>>>()+std::mem::size_of::<Option<ControlledRetirement<Vec<u8>>>>())?{return Ok(false)}
   self.retirement=Some(ControlledRetirement::retain(self.output.take().unwrap()));return Ok(false)
  }
  if let Some(owner)=self.retirement.as_mut(){
   if !owner.terminal_is_empty(){
    let grant=cx.retained_grant();let Some((poll,_))=cx.with_original_effect(grant,|_,effect|owner.step(effect))? else{return Ok(false)};
    let turn=semio_framework_value::RetirementPollExit::settled(poll).map_err(|_|invalid())?;
    semio_framework_job::receive_original_retained_work(cx,turn)?;return Ok(false)
   }
   if !super::super::original_call::retirement_metadata(cx,std::mem::size_of::<Option<ControlledRetirement<Vec<u8>>>>())?{return Ok(false)}
   self.retirement.take();return Ok(false)
  }
  if !self.encoder.terminal_is_empty(){self.encoder.close_step(cx)?;return Ok(false)}Ok(true)
 }
 pub fn terminal_is_empty(&self)->bool{self.output.is_none()&&self.retirement.is_none()&&self.encoder.terminal_is_empty()}
}
impl Drop for OriginalQueryInputOwner<'_>{fn drop(&mut self){assert!(std::thread::panicking()||self.terminal_is_empty(),"original query wire requires paid close")}}

#[cfg(test)]
mod tests{
 use super::*;
 use semio_framework_job::{OriginalJobFixtureCaller,OperationId,Generation};
 use semio_framework_value::RetainedCloneGrant;
 fn clock()->Option<u64>{Some(1000)}
 fn grant()->RetainedCloneGrant{RetainedCloneGrant{maximum_items:20000,maximum_copy_bytes:2000000,maximum_capacity_bytes:2000000,maximum_release_bytes:2000000,maximum_depth:64}}
 #[test]
 fn query_wire_matches_neutral_fixture_and_retires_on_its_real_source(){
  let law:serde_json::Value=serde_json::from_str(include_str!("🔣️query-source.json")).unwrap();
  let row=&law["input"];
  let pack:Vec<u8>=row["pack"].as_array().unwrap().iter().map(|x|x.as_u64().unwrap() as u8).collect();
  let spr:Vec<u8>=row["spr"].as_array().unwrap().iter().map(|x|x.as_u64().unwrap() as u8).collect();
  let value=OwnedOriginalQueryInput{artifact_schema:row["artifact_schema"].as_str().unwrap(),pack:&pack,spr:&spr,document_id:row["document_id"].as_str().unwrap(),link_id:row["link_id"].as_str().unwrap()};
  assert_eq!(serde_json::to_string(&value).unwrap(),law["expected"].as_str().unwrap());
  let stock=grant();let mut caller=OriginalJobFixtureCaller::admit(OperationId(1011),Generation(1),stock,clock,100000,1000000);
  let mut foreign=OriginalJobFixtureCaller::admit(OperationId(1012),Generation(1),stock,clock,100000,1000000);
  let mut input=Some(value);let mut owner=None;let mut epoch=1;
  assert!(caller.turn(stock,|cx|{cx.bind_original_source_epoch(epoch)?;OriginalQueryInputOwner::admit(&mut input,&mut owner,cx)}).unwrap());
  assert!(input.is_none());
  assert!(foreign.turn(stock,|cx|{cx.bind_original_source_epoch(epoch)?;owner.as_mut().unwrap().advance(cx)}).is_err());
  for _ in 0..4096{epoch+=1;if caller.turn(stock,|cx|{cx.bind_original_source_epoch(epoch)?;owner.as_mut().unwrap().advance(cx)}).unwrap(){break}}
  epoch+=1;caller.turn(stock,|cx|{cx.bind_original_source_epoch(epoch)?;assert_eq!(owner.as_ref().unwrap().bytes(cx)?.unwrap(),law["expected"].as_str().unwrap().as_bytes());Ok(())}).unwrap();
  caller.cancel().cancel_now();
  for _ in 0..4096{epoch+=1;if caller.turn(stock,|cx|{cx.bind_original_source_epoch(epoch)?;owner.as_mut().unwrap().close_step(cx)}).unwrap(){break}}
  assert!(owner.as_ref().unwrap().terminal_is_empty());drop(owner.take());caller.retire(stock);foreign.retire(stock);
 }
}
