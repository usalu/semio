//! 📡️ Bounded retained buffer data-URI decoding over the document's original immutable String.
use semio_framework_job::{admit_original_construction_settled,original_construction_settled_quote,OriginalConstructionAdmission,OriginalConstructionDemand,OriginalSourceBinding,OriginalTurnFailure,StepContext};
use semio_framework_value::{OriginalRetirementPoll,RetainedAllocationEffect,RetainedCloneProgress,RetainedCloneStep,RetainedWorkOutcome,RetirementDemand,RetirementPollExit,ValueError,ValueRefusalKind,retained_clone::RetainedCloneClose};
use semio_framework_value_control_contract::allocation::backing::{allocate_exact_vector,exact_vector_bytes};
use semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::io::data_uri::{DataUriEncoding,DataUriError,DataUriHeader,DataUriLayout,DataUriPayloadDecoder,DataUriPayloadError};
use semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::io::import::BufferSource;
use semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::schema::snapshot::{GltfBuffer,GltfDocument};
use std::mem::size_of;

const SCAN_WORK:usize=1024;
const DECODE_WORK:usize=256;

/// 🚦️ Exact local refusal while original document custody remains with its caller.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum BufferUriFailure{WrongSource,Header(DataUriError),InvalidBase64{index:usize,byte:u8},InvalidPercent{index:usize},OutputLimit,SourceChanged}
impl BufferUriFailure{fn refusal(self)->ValueError{ValueError::literal(if self==Self::OutputLimit{ValueRefusalKind::OwnershipLimit}else{ValueRefusalKind::InvalidValue},match self{Self::OutputLimit=>"glTF data URI exceeds its resource limit",Self::SourceChanged=>"glTF data URI source changed",Self::WrongSource=>"glTF buffer does not contain a data URI",_=>"glTF data URI is invalid"})}}
#[derive(Clone,Copy)]
struct Scan { position:usize, produced:usize, decoder:DataUriPayloadDecoder }
impl Scan {
 fn new(position:usize,encoding:DataUriEncoding)->Self{Self{position,produced:0,decoder:DataUriPayloadDecoder::new(encoding)}}
 fn run(&mut self,source:&[u8],end:usize,limit:usize,mut output:Option<&mut Vec<u8>>,continue_work:&mut dyn FnMut()->bool)->Batch{
  let mut result=Batch::default();
  while self.position<end&&continue_work(){
   let index=self.position;
   let byte=source[index];
   self.position+=1;
   result.read+=1;
   let decoded=match self.decoder.push(byte){
    Ok(decoded)=>decoded,
    Err(DataUriPayloadError::Base64(byte))=>{result.failure=Some(BufferUriFailure::InvalidBase64{index,byte});break}
    Err(DataUriPayloadError::Percent)=>{result.failure=Some(BufferUriFailure::InvalidPercent{index});break}
   };
   if let Some(byte)=decoded{
    if self.produced>=limit{result.failure=Some(BufferUriFailure::OutputLimit);break}
    self.produced+=1;
    if let Some(bytes)=output.as_deref_mut(){
     if bytes.len()==bytes.capacity(){result.failure=Some(BufferUriFailure::SourceChanged);break}
     bytes.push(byte);
     result.written+=1;
    }
   }
  }
  result
 }
 fn complete(&self,source:&[u8])->Result<(),BufferUriFailure>{
  if self.position!=source.len(){return Ok(())}
  self.decoder.finish().map_err(|_|BufferUriFailure::InvalidPercent{index:self.position})
 }
}
impl Default for Scan{fn default()->Self{Self::new(0,DataUriEncoding::Base64)}}
#[derive(Default)]
struct Batch{read:usize,written:usize,failure:Option<BufferUriFailure>}

/// 🧺️ One URI, two bounded passes, one exact output allocation and controlled close.
#[derive(Default)]
pub struct BufferUri{binding:Option<OriginalSourceBinding>,document:usize,ordinal:usize,source:usize,length:usize,limit:usize,phase:u8,header:Option<DataUriHeader>,layout:Option<DataUriLayout>,scan:Scan,output_length:usize,admission:OriginalConstructionAdmission,bytes:Option<Vec<u8>>,allocation_ready:bool,decode_quote:Option<(OriginalConstructionDemand,u64,usize)>,marker:Option<()>,pending_failure:Option<BufferUriFailure>,failure:Option<BufferUriFailure>,ready:bool,closing:bool,retirement:RetainedCloneClose}
impl BufferUri{
 pub fn ready(&self)->bool{self.ready&&!self.closing}
 pub(super) fn active_ordinal(&self)->Option<usize>{(self.phase!=0).then_some(self.ordinal)}
 pub(super) fn needs_close(&self)->bool{!self.empty()||(!self.closing&&self.phase!=0)}
 pub fn failure(&self)->Option<BufferUriFailure>{self.failure}
 pub fn output(&self)->Option<&[u8]>{if self.ready(){self.bytes.as_deref()}else{None}}
 /// 🤝️ Lends the settled byte vector to the next admitted buffer owner.
 pub fn output_mut(&mut self,cx:&StepContext<'_>)->Option<&mut Vec<u8>>{if self.ready()&&!cx.is_cancelled()&&self.binding.is_some_and(|binding|binding.matches(cx)){self.bytes.as_mut()}else{None}}
 fn fail(&mut self,error:BufferUriFailure)->OriginalTurnFailure{self.failure=Some(error);error.refusal().into()}
 /// 📥️ Advances while borrowing the same immutable document and its original URI.
 pub fn step(&mut self,document:&GltfDocument,ordinal:usize,limit:usize,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
  cx.original_source_parent()?;if self.closing{return Err(ValueError::invariant("glTF buffer URI is closing").into())}let buffer=document.buffers.get(ordinal).ok_or_else(||BufferUriFailure::WrongSource.refusal())?;let uri=match BufferSource::for_buffer(buffer,ordinal){BufferSource::DataUri(uri)=>uri,_=>return Err(self.fail(BufferUriFailure::WrongSource))};
  if self.binding.is_some_and(|binding|!binding.matches(cx))||self.phase!=0&&(self.document!=document as *const GltfDocument as usize||self.ordinal!=ordinal||self.source!=uri.as_ptr() as usize||self.length!=uri.len()||self.limit!=limit){return Err(self.fail(BufferUriFailure::SourceChanged))}if let Some(error)=self.failure{return Err(error.refusal().into())}if self.ready{return Ok(true)}if cx.is_cancelled()||cx.should_yield(){return Ok(false)}
  let grant=cx.retained_grant();let copy=size_of::<Self>();if grant.maximum_items==0||grant.maximum_copy_bytes<copy||grant.maximum_depth==0{return Ok(false)}
  match self.phase{
   0=>{if cx.fuel_remaining()<8{return Ok(false)}let header=match DataUriHeader::start(uri){Ok(header)=>header,Err(error)=>return Err(self.fail(BufferUriFailure::Header(error)))};cx.consume_work(8);cx.consume_retained(RetainedCloneProgress{copied_items:1,copied_bytes:copy,..Default::default()})?;self.binding=Some(OriginalSourceBinding::borrow(cx));self.document=document as *const GltfDocument as usize;self.ordinal=ordinal;self.source=uri.as_ptr() as usize;self.length=uri.len();self.limit=limit;self.header=Some(header);self.phase=1;Ok(false)},
   1=>{let available=usize::try_from(cx.fuel_remaining()).unwrap_or(usize::MAX);if available<2{return Ok(false)}let turn=self.header.as_mut().expect("data URI header").advance(uri,(available-1).min(SCAN_WORK));cx.consume_work((turn.scanned+1) as u128);cx.consume_retained(RetainedCloneProgress{copied_items:1,copied_bytes:copy,..Default::default()})?;match turn.result{Err(error)=>Err(self.fail(BufferUriFailure::Header(error))),Ok(Some(layout))=>{self.scan=Scan::new(layout.payload_start,layout.encoding);self.layout=Some(layout);self.phase=2;Ok(false)},Ok(None)=>Ok(false)}},
   2=>{let encoding=self.layout.expect("data URI layout").encoding;if self.scan.position==uri.len(){if cx.fuel_remaining()==0{return Ok(false)}cx.consume_fuel(1);cx.consume_retained(RetainedCloneProgress{copied_items:1,copied_bytes:copy,..Default::default()})?;if let Err(error)=self.scan.complete(uri.as_bytes()){return Err(self.fail(error))}self.output_length=self.scan.produced;self.scan=Scan::new(self.layout.unwrap().payload_start,encoding);self.phase=3;return Ok(false)}let count=usize::try_from(cx.fuel_remaining()).unwrap_or(usize::MAX).min(SCAN_WORK).min(uri.len()-self.scan.position);if count==0{return Ok(false)}let end=self.scan.position+count;let cancel=cx.borrowed_original_cancel_token()?;let turn=self.scan.run(uri.as_bytes(),end,self.limit,None,&mut ||!cancel.is_cancelled_now());if turn.read!=0{cx.consume_work(turn.read as u128);cx.consume_retained(RetainedCloneProgress{copied_items:1,copied_bytes:copy,..Default::default()})?}if let Some(error)=turn.failure{return Err(self.fail(error))}Ok(false)},
   3=>{let count=self.output_length;let capacity=exact_vector_bytes::<u8>(count)?;let copy=size_of::<Vec<u8>>();let ready=admit_original_construction_settled(cx,&mut self.admission,&mut self.bytes,OriginalConstructionDemand{items:1,copy_bytes:copy,capacity_bytes:capacity,release_bytes:0,depth:1},1,|_,actual|{if capacity!=0{*actual=Some(0)}let result=allocate_exact_vector(count).map(|bytes|{if capacity!=0{*actual=Some(capacity)}(bytes,RetainedCloneProgress{copied_items:1,copied_bytes:copy,retained_capacity_bytes:capacity,..Default::default()})});RetainedWorkOutcome{result,work:1}})?;self.allocation_ready=ready;if ready{self.phase=4}Ok(false)},
   4=>self.decode(uri,cx),
   _=>Err(ValueError::invariant("glTF buffer URI phase is invalid").into())
  }
 }
 fn decode(&mut self,uri:&str,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
  if !self.allocation_ready{return Err(ValueError::invariant("glTF URI output is not settled").into())}
  if let Some((demand,work,count))=self.decode_quote{let cancel=cx.borrowed_original_cancel_token()?;let ready=admit_original_construction_settled(cx,&mut self.admission,&mut self.marker,demand,work,|_,_|{let start=self.scan.position;let end=start+count;let bytes=self.bytes.as_mut().expect("admitted URI output");let turn=self.scan.run(uri.as_bytes(),end,self.limit,Some(bytes),&mut ||!cancel.is_cancelled_now());if let Some(error)=turn.failure{self.pending_failure=Some(error)}RetainedWorkOutcome{result:Ok(((),RetainedCloneProgress{copied_items:1,copied_bytes:size_of::<Scan>()+turn.written,..Default::default()})),work:turn.read as u128}})?;if !ready{return Ok(false)}self.decode_quote=None;self.marker=None;if let Some(error)=self.pending_failure.take(){return Err(self.fail(error))}return Ok(false)}
  if self.scan.position==uri.len(){let grant=cx.retained_grant();let copy=size_of::<bool>();if cx.is_cancelled()||cx.should_yield()||cx.fuel_remaining()==0||grant.maximum_items==0||grant.maximum_copy_bytes<copy||grant.maximum_depth==0{return Ok(false)}cx.consume_fuel(1);cx.consume_retained(RetainedCloneProgress{copied_items:1,copied_bytes:copy,..Default::default()})?;if let Err(error)=self.scan.complete(uri.as_bytes()){return Err(self.fail(error))}if self.scan.produced!=self.output_length{return Err(self.fail(BufferUriFailure::SourceChanged))}self.ready=true;return Ok(true)}
  let base=OriginalConstructionDemand{items:1,copy_bytes:size_of::<Scan>(),capacity_bytes:0,release_bytes:0,depth:1};let(quote,fuel)=original_construction_settled_quote::<()>(base,1)?;let grant=cx.retained_grant();if !quote.fits(grant){return Ok(false)}let count=usize::try_from(cx.fuel_remaining().saturating_sub(fuel.saturating_sub(1))).unwrap_or(usize::MAX).min(grant.maximum_copy_bytes.saturating_sub(quote.copy_bytes)).min(DECODE_WORK).min(uri.len()-self.scan.position);if count==0{return Ok(false)}let demand=OriginalConstructionDemand{copy_bytes:size_of::<Scan>()+count,..base};let(quoted,needed)=original_construction_settled_quote::<()>(demand,count as u64)?;if !quoted.fits(grant)||cx.fuel_remaining()<needed{return Ok(false)}self.decode_quote=Some((demand,count as u64,count));self.decode(uri,cx)
 }
 /// 📏️ Quotes the next admission or original output close.
 pub fn close_demands(&self,body:usize)->Result<RetirementDemand,ValueError>{if !self.admission.terminal_is_empty(){return Ok(self.admission.close_demand())}if !self.retirement.is_empty(){return self.retirement.demands(body)}if self.bytes.is_some(){return self.retirement.next_owner_demands::<Vec<u8>>(true,&None,body)}Ok(Default::default())}
 /// ♻️ Returns the decoder frame and its provisional or settled original output.
 pub fn close(&mut self,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
  if self.binding.is_some_and(|binding|!binding.matches(cx)){return Err(ValueError::invariant("glTF URI retirement caller changed").into())}self.closing=true;if !self.admission.terminal_is_empty(){self.admission.close_step(cx)?;return Ok(false)}if self.bytes.is_none()&&self.retirement.is_empty(){return Ok(true)}let demand=self.close_demands(cx.retained_grant().maximum_copy_bytes)?;semio_framework_job::close_original_effect_step(cx,demand,|effect|self.close_step(effect.grant().maximum_copy_bytes,effect))?;Ok(self.bytes.is_none()&&self.retirement.is_empty())
 }
 fn close_step(&mut self,body:usize,effect:&mut RetainedAllocationEffect<'_>)->OriginalRetirementPoll{if !self.retirement.is_empty(){return self.retirement.step_granted(body,effect)}let result=(||->Result<RetainedCloneStep,RetirementPollExit>{if self.bytes.is_some(){return Ok(self.retirement.begin_granted(&mut self.bytes,effect).result?.unwrap_or(RetainedCloneStep::Progress(Default::default())))}Ok(RetainedCloneStep::Complete(Default::default()))})();RetirementPollExit::settle(effect,result)}
 /// 🔄️ Resets an empty closed frame for another URI under the same original owner.
 pub fn reset(&mut self,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{if !self.closing||!self.empty(){return Err(ValueError::invariant("glTF buffer URI must be closed before reset").into())}if self.binding.is_some_and(|binding|!binding.matches(cx)){return Err(ValueError::invariant("glTF URI reset caller changed").into())}let grant=cx.retained_grant();let copy=size_of::<Self>();if cx.is_cancelled()||cx.should_yield()||cx.fuel_remaining()==0||grant.maximum_items==0||grant.maximum_copy_bytes<copy||grant.maximum_depth==0{return Ok(false)}cx.consume_fuel(1);cx.consume_retained(RetainedCloneProgress{copied_items:1,copied_bytes:copy,..Default::default()})?;let binding=OriginalSourceBinding::borrow(cx);*self=Self::default();self.binding=Some(binding);Ok(true)}
 pub fn empty(&self)->bool{self.admission.terminal_is_empty()&&self.bytes.is_none()&&self.retirement.is_empty()}
}

#[cfg(test)]
#[path="🧪️tests/🦀️.rs"]
mod tests;
