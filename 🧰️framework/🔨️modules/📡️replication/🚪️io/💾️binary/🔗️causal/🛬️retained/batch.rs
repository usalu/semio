//! 📬️ One source-bound causal batch retains its partial field and row between paid turns.
use super::{RetainedCausalCursor,RetainedCausalEnvelopeRecipient,RetainedCausalField,RetainedCausalFieldDecoder,RetainedCausalScalar,RetainedCausalToken,invalid};
use semio_framework_replication_wire_core::RetainedWireByteSource;
use semio_framework_value::{RetainedCloneGrant,RetainedCloneProgress,ValueError};

/// 🧺️ A batch receiver owns every partial recipient until a row is handed off or it is retired.
pub struct RetainedCausalBatchReceiver {
 cursor:RetainedCausalCursor,
 recipient:RetainedCausalEnvelopeRecipient,
 field:Option<RetainedCausalField>,
 decoder:Option<RetainedCausalFieldDecoder>,
 text:Option<String>,
 payload:Option<crate::CausalPayload>,
 scalar:Option<(RetainedCausalScalar,u64)>,
 end:bool,
 cancelled:bool,
 last_work:u64,
}
impl RetainedCausalBatchReceiver {
 pub fn new<S:RetainedWireByteSource+?Sized>(source:&S)->Result<Self,ValueError>{Self::with_limits(source,Default::default())}
 /// 📏️ Captures the configured local batch policy for the lifetime of this receiver.
 pub fn with_limits<S:RetainedWireByteSource+?Sized>(source:&S,limits:super::super::DocumentBackboneBatchLimitsV1)->Result<Self,ValueError>{Ok(Self{cursor:RetainedCausalCursor::with_limits(source,limits)?,recipient:Default::default(),field:None,decoder:None,text:None,payload:None,scalar:None,end:false,cancelled:false,last_work:0})}
 pub fn last_turn_work(&self)->u64{self.last_work}
 /// ⏱️ Quotes the bounded work required before attempting the current retained field action.
 pub fn next_turn_work(&self)->u64{if self.text.is_some(){self.field.map_or(1,RetainedCausalEnvelopeRecipient::text_work)}else{1}}
 /// 📐️ Quotes the next physical receiver action without moving the original source or row.
 pub fn next_turn_demand<S:RetainedWireByteSource+?Sized>(&self,source:&S,body:usize)->Result<semio_framework_value::RetirementDemand,ValueError>{
  use semio_framework_value::RetirementDemand;use std::mem::size_of;
  self.validate(source)?;if self.cancelled||self.cursor.is_complete(){return Ok(Default::default())}if self.end{return Ok(RetainedCausalEnvelopeRecipient::take_demands())}
  if let Some((kind,_))=self.scalar{return Ok(RetirementDemand{copy_bytes:if matches!(kind,RetainedCausalScalar::DependencyCount|RetainedCausalScalar::TargetCount){size_of::<Option<usize>>()}else{size_of::<Option<u64>>()},depth:1,..Default::default()})}
  if let Some(kind)=self.field{if self.text.is_some(){return self.recipient.text_demands(kind)}if self.payload.is_some(){return Ok(RetirementDemand{copy_bytes:size_of::<Option<crate::CausalPayload>>(),depth:1,..Default::default()})}return match self.decoder.as_ref(){None=>Ok(self.cursor.field_demands()),Some(RetainedCausalFieldDecoder::Text(d))=>if d.is_ready(){Ok(RetirementDemand{depth:1,..Default::default()})}else{d.demands(source,body)},Some(RetainedCausalFieldDecoder::Bytes(d))=>if d.is_ready(){Ok(RetirementDemand{depth:1,..Default::default()})}else{d.demands(source,body)}}}
  Ok(self.cursor.demands())
 }
 pub fn row_ready(&self)->bool{self.end&&!self.cancelled}
 pub fn is_complete(&self)->bool{!self.cancelled&&self.cursor.is_complete()&&!self.end}
 pub fn is_cancelled(&self)->bool{self.cancelled}
 pub fn cancel(&mut self){self.cancelled=true;self.cursor.cancel()}
 fn validate<S:RetainedWireByteSource+?Sized>(&self,source:&S)->Result<(),ValueError>{if source.original_source_identity()!=self.cursor.identity{return Err(invalid("causal batch source changed"))}Ok(())}
 /// ⏭️ Advances one original field operation and returns its collected physical receipt.
 pub fn step<S:RetainedWireByteSource+?Sized>(&mut self,source:&S,grant:RetainedCloneGrant,work:u64)->Result<Option<RetainedCloneProgress>,ValueError>{
  self.last_work=0;self.validate(source)?;if work==0||self.cancelled||self.end||self.cursor.is_complete(){return Ok(None)}
  if let Some((kind,value))=self.scalar{let result=self.recipient.scalar(kind,value,grant);self.last_work=self.recipient.last_turn_work();let progress=result?;if progress.is_some(){self.scalar=None}return Ok(progress)}
  if let Some(kind)=self.field{
   if self.text.is_some(){if work<RetainedCausalEnvelopeRecipient::text_work(kind){return Ok(None)}let result=self.recipient.text(kind,&mut self.text,grant);self.last_work=self.recipient.last_turn_work();let progress=result?;if self.text.is_none(){self.field=None}return Ok(progress)}
   if self.payload.is_some(){let result=self.recipient.payload(kind,&mut self.payload,grant);self.last_work=self.recipient.last_turn_work();let progress=result?;if self.payload.is_none(){self.field=None}return Ok(progress)}
   if self.decoder.is_none(){let taken=self.cursor.take_field(source,&mut self.decoder,grant)?;let receipt=self.cursor.take_receipt().map(|(_,p)|p);self.last_work=u64::from(taken);return Ok(receipt)}
   let decoder=self.decoder.as_mut().unwrap();
   let (result,receipt,work,terminal)=match decoder{
    RetainedCausalFieldDecoder::Text(d)=>{let result=if d.is_ready(){d.take_text_into(&mut self.text,grant)}else{d.advance(source,grant)};let receipt=d.take_receipt().map(|(_,p)|p);(result,receipt,d.last_turn_work(),d.terminal_is_empty())},
    RetainedCausalFieldDecoder::Bytes(d)=>{let result=if d.is_ready(){d.take_into(&mut self.payload,grant)}else{d.advance(source,grant)};let receipt=d.take_receipt().map(|(_,p)|p);(result,receipt,d.last_turn_work(),d.terminal_is_empty())},
   };
   self.last_work=work;if terminal{self.decoder=None}result.map_err(|error|error.with_retained_progress(receipt.unwrap_or_default()))?;return Ok(receipt)
  }
  let result=self.cursor.advance(source,grant);let receipt=self.cursor.take_receipt().map(|(_,p)|p);self.last_work=u64::from(receipt.is_some());let token=result.map_err(|error|error.with_retained_progress(receipt.unwrap_or_default()))?;
  match token{Some(RetainedCausalToken::Field(kind,_))=>self.field=Some(kind),Some(RetainedCausalToken::Scalar(RetainedCausalScalar::BatchCount,_))=>{},Some(RetainedCausalToken::Scalar(kind,value))=>self.scalar=Some((kind,value)),Some(RetainedCausalToken::EndEnvelope)=>self.end=true,None=>{}}Ok(receipt)
 }
 /// 🫴️ Transfers exactly one completed row only after its end token has been received.
 pub fn take_row<S:RetainedWireByteSource+?Sized>(&mut self,source:&S,output:&mut Option<crate::MutationEnvelope>,grant:RetainedCloneGrant,work:u64)->Result<Option<RetainedCloneProgress>,ValueError>{
  self.last_work=0;self.validate(source)?;if work==0||!self.row_ready(){return Ok(None)}let result=self.recipient.take(output,grant);self.last_work=self.recipient.last_turn_work();let progress=result?;if progress.is_some(){self.recipient=Default::default();self.end=false}Ok(progress)
 }
}

impl semio_framework_value::retirement::RetireOwned for RetainedCausalBatchReceiver {
 type RetirementCursor=semio_framework_value::retirement_fields_type!(RetainedCausalCursor,RetainedCausalEnvelopeRecipient,Option<RetainedCausalField>,Option<RetainedCausalFieldDecoder>,Option<String>,Option<crate::CausalPayload>,Option<(RetainedCausalScalar,u64)>,bool,bool,u64);
 fn retirement_ready(&self)->bool{
  use semio_framework_value::retirement::RetireOwned;
  self.cursor.retirement_ready()&&self.recipient.retirement_ready()&&self.field.retirement_ready()&&self.decoder.retirement_ready()&&self.text.retirement_ready()&&self.payload.retirement_ready()&&self.scalar.retirement_ready()&&self.end.retirement_ready()&&self.cancelled.retirement_ready()&&self.last_work.retirement_ready()
 }
 fn retirement_seed(self)->Self::RetirementCursor{
  let Self{cursor,recipient,field,decoder,text,payload,scalar,end,cancelled,last_work}=self;
  semio_framework_value::retirement_fields_seed!(cursor,recipient,field,decoder,text,payload,scalar,end,cancelled,last_work)
 }
 fn controlled_retirement_supported()->bool{semio_framework_value::retirement::support::controlled_retirement_supported::<Self>()}
 fn controlled_retirement_supported_in(path:&semio_framework_value::retirement::RetirementSupport<'_>)->bool{
  path.supports::<RetainedCausalCursor>()&&path.supports::<RetainedCausalEnvelopeRecipient>()&&path.supports::<Option<RetainedCausalField>>()&&path.supports::<Option<RetainedCausalFieldDecoder>>()&&path.supports::<Option<String>>()&&path.supports::<Option<crate::CausalPayload>>()&&path.supports::<Option<(RetainedCausalScalar,u64)>>()&&path.supports::<bool>()&&path.supports::<u64>()
 }
}
