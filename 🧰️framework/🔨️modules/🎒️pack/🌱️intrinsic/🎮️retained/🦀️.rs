//! 🎞️ Incremental intrinsic Body reconstruction with explicit source and partial-value custody.
use semio_framework_replication_codec::PackLimits; use semio_framework_pack_error::PackRefusal; use semio_framework_pack_record_retained::{RetainedRecordBodyCursor, RetainedRecordBodyToken, RetainedValueCursor, RetainedValueToken as Token, RetainedValueContainer as Container, RetainedValueRole as Role};
use semio_framework_value::{DslValue,Number,ValueError,ValueRefusalKind,retirement::controlled::ControlledRetirement,retained_clone::{RetainedCloneGrant,RetainedCloneProgress,RetainedCloneStep}};
use std::mem::{ManuallyDrop,size_of};
use semio_framework_replication_wire_core::RetainedWireByteSource;

/// 📥️ Immutable wire custody transfers without copying its complete backing.
#[derive(Debug)]
pub enum RetainedIntrinsicInput<'a>{Borrowed(&'a[u8]),OwnedBytes(Vec<u8>)}
impl RetainedIntrinsicInput<'_>{fn bytes(&self)->&[u8]{match self{Self::Borrowed(bytes)=>bytes,Self::OwnedBytes(bytes)=>bytes}}fn capacity(&self)->usize{match self{Self::Borrowed(_)=>0,Self::OwnedBytes(bytes)=>bytes.capacity()}}}

#[derive(Clone,Copy,Debug,Default,PartialEq,Eq)]
pub struct RetainedIntrinsicStep{pub units:usize,pub input_bytes:usize,pub admitted_bytes:usize,pub complete:bool}

/// 🧾️ One original call preserves its raw parser result beside the independent physical receipt.
pub struct RetainedIntrinsicOriginalCall<T=RetainedIntrinsicStep>{pub result:Result<T,PackRefusal>,pub progress:RetainedCloneProgress}

struct Frame{value:DslValue,remaining:usize,key:Option<String>}
semio_framework_value::artifact_retire_struct!(Frame{value,remaining,key});
struct Owned{frames:Vec<Frame>,scalar:DslValue,output:Option<DslValue>,input:Vec<u8>}
semio_framework_value::artifact_retire_struct!(Owned{frames,scalar,output,input});
impl Default for Owned{fn default()->Self{Self{frames:Vec::new(),scalar:DslValue::Null,output:None,input:Vec::new()}}}
#[derive(Clone,Copy)]
enum Copy{None,Inline(usize),Bytes(usize),Symbol{symbol:u64,index:usize,count:usize},Ready}

/// ⚖️ Narrows `limits` so every physical backing a parse born under them reserves (value stack, frame stack, text, octets, containers) is retired whole by one step of a grant releasing `release_bytes`: the capacity an effect may birth must never exceed the release it may later fund, or the close of an admitted body stays unfundable under that grant forever. Refuses a release ceiling below one stack frame.
pub fn limits_releasable_within(mut limits:PackLimits,release_bytes:usize)->Result<PackLimits,PackRefusal>{
 let depth=RetainedValueCursor::depth_for_release(release_bytes).min(limits.max_depth);
 if depth==0{return Err(capacity())}
 limits.max_depth=depth;limits.max_segment_len=limits.max_segment_len.min(release_bytes as u64);Ok(limits)
}

/// 🪜️ Micro-steps one paid original step may batch: items count paid batches, never wire bytes.
pub const ORIGINAL_BATCH_STEPS:usize=1024;
/// 🛟️ Work units a batch keeps unspent before it continues, so no micro-step can overrun the original work.
const ORIGINAL_BATCH_WORK_MARGIN:u64=4;

/// 🎮️ Each advance returns actual bounded work; every terminal path requires explicit close.
struct Materializer<'a,D:RetainedValueDriver>{
 input:Option<RetainedIntrinsicInput<'a>>,cursor:D,owned:ManuallyDrop<Owned>,retiring:Option<ControlledRetirement<Owned>>,
 offset:usize,maximum:usize,segment:usize,admitted:usize,maximum_frames:usize,header:u8,copy:Copy,pending_token:Option<Token>,sealed:bool,complete:bool,closing:bool,closed:bool,original_failed:bool,fault:Option<PackRefusal>,
}
fn invalid(detail:&'static str)->PackRefusal{PackRefusal::RetainedMalformed{kind:ValueRefusalKind::InvalidValue,what:"retained intrinsic Body",offset:0,detail}}
fn capacity()->PackRefusal{PackRefusal::LimitExceeded{kind:ValueRefusalKind::OwnershipLimit,limit:"retained intrinsic cumulative ownership"}}
fn allocation()->PackRefusal{PackRefusal::ValueRefusal(ValueError::literal(ValueRefusalKind::AllocationFailed,"retained intrinsic allocation failed"))}
impl<'a,D:RetainedValueDriver> Materializer<'a,D>{
 /// 🎟️ Admits transferred source backing before constructing an allocation-free parser.
 fn new(input:RetainedIntrinsicInput<'a>,mut limits:PackLimits,maximum:usize,effect:&mut semio_framework_value::RetainedAllocationEffect<'_>)->Result<Self,(PackRefusal,RetainedIntrinsicInput<'a>)>{
  if input.bytes().len()as u64>limits.max_file_len||input.capacity()>maximum{return Err((capacity(),input))}
  let maximum=maximum.min(usize::try_from(limits.max_total_alloc).unwrap_or(usize::MAX));let admitted=input.capacity();
  if maximum==0||admitted>maximum{return Err((capacity(),input))}
  limits.max_total_alloc=maximum as u64;let maximum_frames=usize::from(limits.max_depth)+1;let segment=usize::try_from(limits.max_segment_len).unwrap_or(usize::MAX);
  let cursor=match D::new(limits,input.bytes().len(),maximum,effect){Ok(cursor)=>cursor,Err(error)=>return Err((error,input))};
  Ok(Self{input:Some(input),cursor,owned:ManuallyDrop::new(Owned::default()),retiring:None,offset:0,maximum,segment,admitted,maximum_frames,header:0,copy:Copy::None,pending_token:None,sealed:false,complete:false,closing:false,closed:false,original_failed:false,fault:None})
 }
 pub fn admitted_bytes(&self)->usize{self.admitted}
 /// 👁️ Borrows the retained immutable wire until close transfers it into retirement.
 pub fn input(&self)->Option<&[u8]>{self.input.as_ref().map(RetainedIntrinsicInput::bytes)}
 fn remaining(&self)->usize{self.maximum.saturating_sub(self.admitted)}
 fn admit(&mut self,bytes:usize)->Result<(),PackRefusal>{self.admitted=self.admitted.checked_add(bytes).ok_or_else(capacity)?;if self.admitted>self.maximum{Err(capacity())}else{Ok(())}}
 fn text(&mut self,length:usize)->Result<(),PackRefusal>{
  if length>self.remaining()||length>self.segment||length>isize::MAX as usize{return Err(capacity())}
  self.owned.scalar=DslValue::String(String::new());let DslValue::String(text)=&mut self.owned.scalar else{unreachable!()};
  text.try_reserve_exact(length).map_err(|_|allocation())?;
  let bytes=text.capacity();self.admit(bytes)
 }
 fn attach(&mut self,value:DslValue)->Result<(),PackRefusal>{
  if let Some(frame)=self.owned.frames.last_mut(){
   if frame.remaining==0{self.owned.scalar=value;return Err(invalid("too many container values"))}
   match &mut frame.value{
    DslValue::Array(values)=>{values.push(value);frame.remaining-=1;},
    DslValue::Object(values)=>{if let Some(key)=frame.key.take(){values.push((key,value));frame.remaining-=1}else if let DslValue::String(key)=value{frame.key=Some(key)}else{self.owned.scalar=value;return Err(invalid("object key is not text"))}},
    _=>{self.owned.scalar=value;return Err(invalid("invalid reconstruction frame"))}
   }
  }else if self.owned.output.is_none(){self.owned.output=Some(value)}else{self.owned.scalar=value;return Err(invalid("multiple intrinsic values"))}
  Ok(())
 }
 fn finish_scalar(&mut self)->Result<(),PackRefusal>{self.copy=Copy::None;let value=std::mem::replace(&mut self.owned.scalar,DslValue::Null);self.attach(value)}
 fn begin(&mut self,kind:Container,count:u64)->Result<(),PackRefusal>{
  let count=usize::try_from(count).map_err(|_|capacity())?;let size=match kind{Container::List=>size_of::<DslValue>(),Container::Map=>size_of::<(String,DslValue)>(),_=>return Err(invalid("non-intrinsic container"))};
  if self.owned.frames.len()==self.maximum_frames{return Err(PackRefusal::LimitExceeded{kind:ValueRefusalKind::DepthLimit,limit:"retained intrinsic frame depth"})}
  let bytes=count.checked_mul(size).filter(|bytes|*bytes<=self.remaining()&&*bytes<=self.segment&&*bytes<=isize::MAX as usize).ok_or_else(capacity)?;let _=bytes;
  self.owned.frames.push(Frame{value:if kind==Container::List{DslValue::Array(Vec::new())}else{DslValue::Object(Vec::new())},remaining:count,key:None});
  let frame=self.owned.frames.last_mut().unwrap();let actual=match &mut frame.value{DslValue::Array(values)=>{values.try_reserve_exact(count).map_err(|_|allocation())?;values.capacity()*size},DslValue::Object(values)=>{values.try_reserve_exact(count).map_err(|_|allocation())?;values.capacity()*size},_=>unreachable!()};self.admit(actual)
 }
 fn token(&mut self,token:Token)->Result<(),PackRefusal>{
  match(self.header,token){
   (0,Token::Begin{kind:Container::Record,count:1})=>{self.header=1;return Ok(())},
   (1,Token::Unsigned{role:Role::FieldId,value:1})=>{self.header=2;return Ok(())},
   (2,Token::Tag{value:0x11,..})=>{self.header=3;return Ok(())},
   (0..=2,_)=>return Err(invalid("expected exactly one declared Value field")),
   _=>{}
  }
  match token{
   Token::Tag{value,..}=>match value{0x01=>self.attach(DslValue::Bool(false)),0x02=>self.attach(DslValue::Bool(true)),0x12=>self.attach(DslValue::Null),0x03..=0x08|0x0c|0x10=>Ok(()),_=>Err(invalid("non-intrinsic value tag"))},
   Token::Signed(value)=>self.attach(DslValue::Number(Number::Int(value))),Token::F64(value)=>self.attach(DslValue::Number(Number::Float(f64::from_bits(value)))),
   Token::Unsigned{role:Role::Unsigned,value}=>self.attach(DslValue::Number(Number::UInt(value))),
   Token::Unsigned{role:Role::StringLength,value}=>{let length=usize::try_from(value).map_err(|_|capacity())?;self.text(length)?;self.copy=if length==0{Copy::Ready}else{Copy::Inline(length)};Ok(())},
   Token::Unsigned{role:Role::BytesLength,value}=>{let length=usize::try_from(value).map_err(|_|capacity())?;if length>self.remaining()||length>self.segment{return Err(capacity())}self.owned.scalar=DslValue::Bytes(Vec::new());let DslValue::Bytes(bytes)=&mut self.owned.scalar else{unreachable!()};bytes.try_reserve_exact(length).map_err(|_|allocation())?;let actual=bytes.capacity();self.admit(actual)?;self.copy=if length==0{Copy::Ready}else{Copy::Bytes(length)};Ok(())},
   Token::Unsigned{role:Role::Symbol,value}=>{let bytes=self.cursor.symbol_utf8_bytes(value)?;let count=self.cursor.symbol_chars(value)?;self.text(bytes)?;self.copy=if count==0{Copy::Ready}else{Copy::Symbol{symbol:value,index:0,count}};Ok(())},
   Token::StringChar(character)=>{let Copy::Inline(remaining)=self.copy else{return Err(invalid("unexpected text scalar"))};let DslValue::String(text)=&mut self.owned.scalar else{return Err(invalid("missing text owner"))};let width=character.len_utf8();if width>remaining||text.len()+width>text.capacity(){return Err(invalid("text exceeds admitted owner"))}text.push(character);self.copy=if remaining==width{Copy::Ready}else{Copy::Inline(remaining-width)};Ok(())},
   Token::Byte(byte)=>{let Copy::Bytes(remaining)=self.copy else{return Err(invalid("unexpected octet"))};let DslValue::Bytes(bytes)=&mut self.owned.scalar else{return Err(invalid("missing octet owner"))};if remaining==0||bytes.len()==bytes.capacity(){return Err(invalid("octet exceeds admitted owner"))}bytes.push(byte);self.copy=if remaining==1{Copy::Ready}else{Copy::Bytes(remaining-1)};Ok(())},
   Token::Begin{kind,count}=>self.begin(kind,count),
   Token::End(Container::Record)=>{if !self.owned.frames.is_empty()||self.owned.output.is_none()||self.cursor.consumed_bytes()!=self.cursor.body_bytes(self.input.as_ref().unwrap().bytes()){return Err(invalid("incomplete or trailing intrinsic value"))}self.header=4;Ok(())},
   Token::End(kind)=>{let Some(frame)=self.owned.frames.last()else{return Err(invalid("unmatched container end"))};if frame.remaining!=0||frame.key.is_some()||!matches!((&frame.value,kind),(DslValue::Array(_),Container::List)|(DslValue::Object(_),Container::Map)){return Err(invalid("incomplete container"))}let frame=self.owned.frames.pop().unwrap();self.attach(frame.value)},
   Token::Complete{..}=>{if self.header!=4{return Err(invalid("incomplete intrinsic record"))}self.complete=true;Ok(())},
   _=>Err(invalid("unexpected intrinsic token"))
  }
 }
 fn one(&mut self,effect:&mut semio_framework_value::RetainedAllocationEffect<'_>)->Result<(),PackRefusal>{
  if self.owned.frames.capacity()==0{
   let bytes=self.maximum_frames.checked_mul(size_of::<Frame>()).filter(|bytes|*bytes<=self.remaining()&&*bytes<=self.segment).ok_or_else(capacity)?;let _=bytes;
   self.owned.frames.try_reserve_exact(self.maximum_frames).map_err(|_|allocation())?;let actual=self.owned.frames.capacity()*size_of::<Frame>();return self.admit(actual)
  }
  match self.copy{
   Copy::Ready=>return self.finish_scalar(),
   Copy::Symbol{symbol,index,count}=>{let character=self.cursor.symbol_char(symbol,index)?.ok_or_else(||invalid("missing symbol scalar"))?;let DslValue::String(text)=&mut self.owned.scalar else{return Err(invalid("missing symbol owner"))};if text.len()+character.len_utf8()>text.capacity(){return Err(invalid("symbol exceeds admitted owner"))}text.push(character);self.copy=if index+1==count{Copy::Ready}else{Copy::Symbol{symbol,index:index+1,count}};return Ok(())},
   _=>{}
  }
  let before=self.cursor.allocated_bytes();let result=self.cursor.one(self.input.as_ref().unwrap().bytes(),(0,self.input.as_ref().unwrap().bytes().len()),self.remaining(),effect);let born=self.cursor.allocated_bytes().checked_sub(before).ok_or_else(||invalid("parser allocation custody regressed"))?;self.admit(born)?;self.offset=self.cursor.input_bytes();if let Some(token)=result?{self.token(token)?}
  Ok(())
 }
 /// 📏️ Quotes one exact source, parser or materialization frontier before its physical effect.
 pub fn original_step_demands(&self)->Result<semio_framework_value::RetirementDemand,PackRefusal>{
  use semio_framework_value::RetirementDemand;let mut demand=RetirementDemand{depth:self.owned.frames.len()+1,..Default::default()};
  if self.owned.frames.capacity()==0{demand.capacity_bytes=self.maximum_frames.checked_mul(size_of::<Frame>()).ok_or_else(capacity)?;return Ok(demand)}
  if let Some(token)=self.pending_token.as_ref(){
   demand.copy_bytes=size_of::<Token>();
   match token{
    Token::Unsigned{role:Role::StringLength|Role::BytesLength,value}=>demand.capacity_bytes=usize::try_from(*value).map_err(|_|capacity())?,
    Token::Unsigned{role:Role::Symbol,value}=>demand.capacity_bytes=self.cursor.symbol_utf8_bytes(*value)?,
    Token::Begin{kind:Container::List,count}=>demand.capacity_bytes=usize::try_from(*count).map_err(|_|capacity())?.checked_mul(size_of::<DslValue>()).ok_or_else(capacity)?,
    Token::Begin{kind:Container::Map,count}=>demand.capacity_bytes=usize::try_from(*count).map_err(|_|capacity())?.checked_mul(size_of::<(String,DslValue)>()).ok_or_else(capacity)?,
    Token::StringChar(character)=>demand.copy_bytes+=character.len_utf8(),Token::Byte(_)=>demand.copy_bytes+=1,
    Token::End(Container::List|Container::Map)=>demand.copy_bytes+=size_of::<Frame>()+size_of::<DslValue>(),_=>{}
   }return Ok(demand)
  }
  match self.copy{Copy::Ready=>demand.copy_bytes=size_of::<DslValue>(),Copy::Symbol{symbol,index,..}=>demand.copy_bytes=self.cursor.symbol_char(symbol,index)?.ok_or_else(||invalid("missing original symbol scalar"))?.len_utf8(),_=>{let next=self.cursor.normal_demands()?;demand.capacity_bytes=next.capacity_bytes;demand.copy_bytes=next.copy_bytes+size_of::<Token>()+1;demand.depth=demand.depth.max(next.depth);}}
  Ok(demand)
 }
 /// 🪜️ Advances one funded frontier and returns its actual physical receipt without replacing source custody.
 pub fn advance_original_step(&mut self,effect:&mut semio_framework_value::RetainedAllocationEffect<'_>,cancelled:bool)->RetainedIntrinsicOriginalCall{
  let grant=effect.grant();  let empty=RetainedCloneProgress::default();let step=||RetainedIntrinsicStep{units:0,input_bytes:self.offset,admitted_bytes:self.admitted,complete:self.complete};
  if self.closing{return RetainedIntrinsicOriginalCall{result:Err(invalid("original advance after close")),progress:empty}}if self.original_failed{return RetainedIntrinsicOriginalCall{result:Ok(step()),progress:empty}}if self.fault.is_some(){if grant.maximum_items==0||grant.maximum_depth==0{return RetainedIntrinsicOriginalCall{result:Ok(step()),progress:empty}}self.original_failed=true;return RetainedIntrinsicOriginalCall{result:Err(self.fault.take().unwrap()),progress:RetainedCloneProgress{copied_items:1,..Default::default()}}}
  if cancelled{self.original_failed=true;return RetainedIntrinsicOriginalCall{result:Err(PackRefusal::ValueRefusal(ValueError::literal(ValueRefusalKind::Canceled,"original intrinsic decoding canceled"))),progress:empty}}if self.complete{return RetainedIntrinsicOriginalCall{result:Ok(step()),progress:empty}}
  let demand=match self.original_step_demands(){Ok(demand)=>demand,Err(error)=>{self.original_failed=true;return RetainedIntrinsicOriginalCall{result:Err(error),progress:empty}}};
  if grant.maximum_items==0||grant.maximum_copy_bytes<demand.copy_bytes||grant.maximum_capacity_bytes<demand.capacity_bytes||grant.maximum_depth<demand.depth{return RetainedIntrinsicOriginalCall{result:Ok(step()),progress:empty}}
  let before=self.admitted;let(mut copied,mut capacity,mut steps)=(demand.copy_bytes,demand.capacity_bytes,1);
  let result=loop{
   let result=self.original_micro_step(effect);
   if result.is_err()||self.complete||steps>=ORIGINAL_BATCH_STEPS||effect.actual().is_some(){break result}
   let Ok(next)=self.original_step_demands()else{break result};
   let weight=next.copy_bytes.saturating_sub(size_of::<Token>());
   if next.release_bytes>0||next.depth>grant.maximum_depth||capacity.saturating_add(next.capacity_bytes)>grant.maximum_capacity_bytes||copied.saturating_add(weight)>grant.maximum_copy_bytes||!matches!(effect.remaining_work_units(),Ok(units)if units>=ORIGINAL_BATCH_WORK_MARGIN){break result}
   copied+=weight;capacity+=next.capacity_bytes;steps+=1;
  };
  let progress=RetainedCloneProgress{copied_items:1,copied_bytes:copied,retained_capacity_bytes:self.admitted-before,..Default::default()};
  if result.is_err(){self.original_failed=true;}let result=result.map(|_|RetainedIntrinsicStep{units:steps,input_bytes:self.offset,admitted_bytes:self.admitted,complete:self.complete});RetainedIntrinsicOriginalCall{result,progress}
 }
 /// 🪜️ One micro-step of the batch: it settles at least one work unit so a stalled batch cannot spin.
 fn original_micro_step(&mut self,effect:&mut semio_framework_value::RetainedAllocationEffect<'_>)->Result<(),PackRefusal>{
  let recorded=effect.performed_work();
  let result=(||{
   if self.owned.frames.capacity()==0{return self.one(effect)}if let Some(token)=self.pending_token.take(){return self.token(token)}if matches!(self.copy,Copy::Ready|Copy::Symbol{..}){return self.one(effect)}
   let before=self.cursor.allocated_bytes();let result=self.cursor.one(self.input.as_ref().unwrap().bytes(),(0,self.input.as_ref().unwrap().bytes().len()),self.remaining(),effect);let born=self.cursor.allocated_bytes().checked_sub(before).ok_or_else(||invalid("original parser allocation custody regressed"))?;self.admit(born)?;self.offset=self.cursor.input_bytes();self.pending_token=result?;Ok(())
  })();
  result.and_then(|()|if effect.performed_work()!=recorded{Ok(())}else{match effect.performed(1){Ok(true)=>Ok(()),Ok(false)=>Err(PackRefusal::ValueRefusal(ValueError::literal(ValueRefusalKind::WorkLimit,"original intrinsic action exceeded its original work"))),Err(error)=>Err(PackRefusal::from(error))}})
 }

 /// ⏱️ The parser and materializer retain their positions when the finite work grant ends.
 pub fn advance(&mut self,maximum_units:usize,cancelled:bool,effect:&mut semio_framework_value::RetainedAllocationEffect<'_>)->Result<RetainedIntrinsicStep,PackRefusal>{
  if self.closing{return Err(invalid("advance after close"))}if let Some(error)=&self.fault{return Err(error.clone())}
  if cancelled{let error=PackRefusal::ValueRefusal(ValueError::literal(ValueRefusalKind::Canceled,"retained intrinsic decoding canceled"));self.fault=Some(error.clone());return Err(error)}
  let mut units=0;while units<maximum_units&&!self.complete&&effect.actual().is_none(){units+=1;if let Err(error)=self.one(effect){self.fault=Some(error.clone());return Err(error)}}
  Ok(RetainedIntrinsicStep{units,input_bytes:self.offset,admitted_bytes:self.admitted,complete:self.complete})
 }
 pub fn take_output(&mut self)->Option<DslValue>{if self.complete&&!self.closing&&!self.original_failed&&self.fault.is_none(){self.owned.output.take()}else{None}}
 pub fn original_close_demands(&self,body:usize)->Result<semio_framework_value::RetirementDemand,PackRefusal>{
  use semio_framework_value::RetirementDemand;if self.closed{return Ok(Default::default())}if self.pending_token.is_some()||!self.closing{return Ok(RetirementDemand{depth:1,..Default::default()})}
  if let Some(owner)=&self.retiring{if !owner.terminal_is_empty(){return owner.next_demand(body).map_err(PackRefusal::from)}}self.cursor.close_demands(body)
 }
 pub fn close_original_step(&mut self,effect:&mut semio_framework_value::RetainedAllocationEffect<'_>)->RetainedIntrinsicOriginalCall<RetainedCloneStep>{
  let grant=effect.grant();let empty=RetainedCloneProgress::default();let demand=match self.original_close_demands(grant.maximum_copy_bytes){Ok(demand)=>demand,Err(error)=>return RetainedIntrinsicOriginalCall{result:Err(error),progress:empty}};
  if grant.maximum_items==0||grant.maximum_copy_bytes<demand.copy_bytes||grant.maximum_capacity_bytes<demand.capacity_bytes||grant.maximum_release_bytes<demand.release_bytes||grant.maximum_depth<demand.depth{return RetainedIntrinsicOriginalCall{result:Ok(RetainedCloneStep::Progress(empty)),progress:empty}}
  if self.pending_token.is_some(){self.pending_token=None;if !matches!(effect.performed(1),Ok(true)){return RetainedIntrinsicOriginalCall{result:Err(PackRefusal::ValueRefusal(ValueError::literal(ValueRefusalKind::WorkLimit,"original intrinsic close exceeded its original work"))),progress:empty}}let progress=RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..empty};return RetainedIntrinsicOriginalCall{result:Ok(RetainedCloneStep::Progress(progress)),progress}}
  let moving=!self.closing;let result=self.close_step(effect);let mut progress=match &result{Ok(step)=>step.progress(),Err(PackRefusal::ValueRefusal(error))=>error.retained_progress(),_=>empty};if moving&&result.is_ok(){progress.copied_bytes=demand.copy_bytes}RetainedIntrinsicOriginalCall{result:result.map(|step|match step{RetainedCloneStep::Complete(_)=>RetainedCloneStep::Complete(progress),RetainedCloneStep::Progress(_)=>RetainedCloneStep::Progress(progress)}),progress}
 }
 pub fn next_close_copy_byte_demand(&self)->Result<usize,ValueError>{if let Some(owner)=&self.retiring{if !owner.terminal_is_empty(){return owner.next_copy_byte_demand()}}Ok(self.cursor.next_copy_demand())}
 pub fn next_close_capacity_byte_demand(&self,body:usize)->Result<usize,ValueError>{if let Some(owner)=&self.retiring{if !owner.terminal_is_empty(){return owner.next_capacity_byte_demand(body)}}self.cursor.next_capacity_demand(body)}
 pub fn next_close_release_byte_demand(&self)->Result<usize,PackRefusal>{if let Some(owner)=&self.retiring{if !owner.terminal_is_empty(){return owner.next_release_byte_demand().map_err(PackRefusal::from)}}self.cursor.next_release_demand()}
 pub fn next_close_depth_demand(&self)->Result<usize,ValueError>{if let Some(owner)=&self.retiring{if !owner.terminal_is_empty(){return owner.next_depth_demand()}}self.cursor.next_depth_demand()}
 /// ♻️ Independent work, capacity, release and depth grants close every partially born owner.
 pub fn close_step(&mut self,effect:&mut semio_framework_value::RetainedAllocationEffect<'_>)->Result<RetainedCloneStep,PackRefusal>{
  let grant=effect.grant();if self.closed{return Ok(RetainedCloneStep::Complete(RetainedCloneProgress::default()))}if grant.maximum_items==0{return Ok(RetainedCloneStep::Progress(RetainedCloneProgress::default()))}
  if !self.closing{if grant.maximum_depth==0{return Err(PackRefusal::ValueRefusal(ValueError::literal(ValueRefusalKind::DepthLimit,"retained intrinsic close depth")))}if let Some(RetainedIntrinsicInput::OwnedBytes(bytes))=self.input.take(){self.owned.input=bytes}let owned=std::mem::take(&mut*self.owned);match ControlledRetirement::new(owned){Ok(owner)=>self.retiring=Some(owner),Err((error,owned))=>{*self.owned=owned;return Err(PackRefusal::from(error))}}self.closing=true;if !effect.performed(1)?{return Err(PackRefusal::ValueRefusal(ValueError::literal(ValueRefusalKind::WorkLimit,"retained intrinsic close exceeded its original work")))}return Ok(RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:1,..Default::default()}))}
  if let Some(owner)=&mut self.retiring{if !owner.terminal_is_empty(){return match owner.step(grant.maximum_copy_bytes,effect){semio_framework_value::RetainedWorkPoll::Complete(turn)=>turn.result.map_err(|failure|PackRefusal::from(failure.primary().cloned().unwrap_or_else(||ValueError::new(ValueRefusalKind::InvariantViolated,failure.to_string())))),semio_framework_value::RetainedWorkPoll::Pending{..}=>Err(PackRefusal::ValueRefusal(ValueError::literal(ValueRefusalKind::InvariantViolated,"retained intrinsic close stayed pending")))}}}
  let step=self.cursor.close_step(effect)?;if matches!(step,RetainedCloneStep::Complete(_)){self.retiring.take();self.closed=true}Ok(step)
 }
 pub fn terminal_is_empty(&self)->bool{self.closed&&self.cursor.terminal_is_empty()&&self.retiring.is_none()&&self.input.is_none()}
}
impl<D:RetainedValueDriver> Drop for Materializer<'_,D>{fn drop(&mut self){assert!(std::thread::panicking()||self.terminal_is_empty(),"retained intrinsic operation abandoned before terminal close");if self.terminal_is_empty(){unsafe{ManuallyDrop::drop(&mut self.owned)}}}}



struct BodyDriver{cursor:RetainedRecordBodyCursor,offset:usize,sealed:bool}
impl RetainedValueDriver for BodyDriver{
 fn new(limits:PackLimits,length:usize,maximum:usize,_effect:&mut semio_framework_value::RetainedAllocationEffect<'_>)->Result<Self,PackRefusal>{let symbols=length.min(limits.max_symbols as usize);Ok(Self{cursor:RetainedRecordBodyCursor::try_new_intrinsic(limits,symbols,length,length,maximum)?,offset:0,sealed:false})}
 fn one<S:RetainedWireByteSource+?Sized>(&mut self,input:&S,range:(usize,usize),maximum:usize,effect:&mut semio_framework_value::RetainedAllocationEffect<'_>)->Result<Option<Token>,PackRefusal>{
  if let Some(bytes)=self.cursor.next_allocation_bytes()?{if bytes>maximum{return Err(capacity())}self.cursor.reserve_allocation(bytes,effect).map_err(|error|error.fault)?;return Ok(None)}
  if let Some(token)=self.cursor.grant()?{return Ok(match token{RetainedRecordBodyToken::Value(token)=>Some(token),_=>None})}
  if self.cursor.ingress_ready(){if self.offset<(range.1-range.0){self.cursor.admit_byte(self.offset as u64,input.byte_at(range.0+self.offset).ok_or_else(||invalid("original intrinsic input byte is absent"))?).map_err(|_|invalid("input handback"))?;self.offset+=1}else if !self.sealed{self.cursor.seal(self.offset as u64)?;self.sealed=true}else{return Err(invalid("terminal progress unavailable"))}}Ok(None)
 }
 fn normal_demands(&self)->Result<semio_framework_value::RetirementDemand,PackRefusal>{self.cursor.source_step_demands()}
 fn allocated_bytes(&self)->usize{self.cursor.allocated_bytes()}
 fn input_bytes(&self)->usize{self.offset}
 fn consumed_bytes(&self)->u64{self.cursor.consumed_bytes()}
 fn body_bytes(&self,input:&[u8])->u64{input.len()as u64}
 fn symbol_utf8_bytes(&self,symbol:u64)->Result<usize,PackRefusal>{self.cursor.symbol_utf8_bytes(symbol)}
 fn symbol_chars(&self,symbol:u64)->Result<usize,PackRefusal>{self.cursor.symbol_chars(symbol)}
 fn symbol_char(&self,symbol:u64,index:usize)->Result<Option<char>,PackRefusal>{self.cursor.symbol_char(symbol,index)}
 fn next_release_demand(&self)->Result<usize,PackRefusal>{Ok(self.cursor.next_release_allocation_bytes()?.unwrap_or(0))}
 fn close_demands(&self,_:usize)->Result<semio_framework_value::RetirementDemand,PackRefusal>{self.cursor.source_close_demands()}
 fn close_step(&mut self,effect:&mut semio_framework_value::RetainedAllocationEffect<'_>)->Result<RetainedCloneStep,PackRefusal>{let grant=effect.grant();let demand=self.close_demands(grant.maximum_copy_bytes)?;if !self.terminal_is_empty()&&!semio_framework_value::retained_clone::retained_clone_grant_admits(grant,demand){return Ok(RetainedCloneStep::Progress(Default::default()))}Ok(retained_pack_close_progress(self.cursor.close_step(grant.maximum_items,grant.maximum_release_bytes,effect)?))}
 fn terminal_is_empty(&self)->bool{self.cursor.terminal_is_empty()}
}
macro_rules! operation{($name:ident,$driver:ty)=>{
 /// 💼️ Retains explicit intrinsic framing, finite work and partial ownership through terminal close.
 pub struct $name<'a>(Materializer<'a,$driver>);
 impl<'a> $name<'a>{
  pub fn new(input:RetainedIntrinsicInput<'a>,limits:PackLimits,maximum:usize,effect:&mut semio_framework_value::RetainedAllocationEffect<'_>)->Result<Self,(PackRefusal,RetainedIntrinsicInput<'a>)>{Materializer::new(input,limits,maximum,effect).map(Self)}
  pub fn original_step_demands(&self)->Result<semio_framework_value::RetirementDemand,PackRefusal>{self.0.original_step_demands()}
  pub fn advance_original_step(&mut self,effect:&mut semio_framework_value::RetainedAllocationEffect<'_>,cancelled:bool)->RetainedIntrinsicOriginalCall{self.0.advance_original_step(effect,cancelled)}
  pub fn advance(&mut self,units:usize,cancelled:bool,effect:&mut semio_framework_value::RetainedAllocationEffect<'_>)->Result<RetainedIntrinsicStep,PackRefusal>{self.0.advance(units,cancelled,effect)}
  pub fn input(&self)->Option<&[u8]>{self.0.input()}
  pub fn admitted_bytes(&self)->usize{self.0.admitted_bytes()}
  pub fn take_output(&mut self)->Option<DslValue>{self.0.take_output()}
  pub fn original_close_demands(&self,body:usize)->Result<semio_framework_value::RetirementDemand,PackRefusal>{self.0.original_close_demands(body)}
  pub fn close_original_step(&mut self,effect:&mut semio_framework_value::RetainedAllocationEffect<'_>)->RetainedIntrinsicOriginalCall<RetainedCloneStep>{self.0.close_original_step(effect)}
  pub fn next_close_copy_byte_demand(&self)->Result<usize,ValueError>{self.0.next_close_copy_byte_demand()}
  pub fn next_close_capacity_byte_demand(&self,body:usize)->Result<usize,ValueError>{self.0.next_close_capacity_byte_demand(body)}
  pub fn next_close_release_byte_demand(&self)->Result<usize,PackRefusal>{self.0.next_close_release_byte_demand()}
  pub fn next_close_depth_demand(&self)->Result<usize,ValueError>{self.0.next_close_depth_demand()}
  pub fn close_step(&mut self,effect:&mut semio_framework_value::RetainedAllocationEffect<'_>)->Result<RetainedCloneStep,PackRefusal>{self.0.close_step(effect)}
  pub fn terminal_is_empty(&self)->bool{self.0.terminal_is_empty()}
 }
}}
operation!(RetainedIntrinsicBody,BodyDriver);

use semio_framework_pack_record_retained::{RetainedValueDriver,RetainedDocumentDriver,retained_pack_close_progress};
operation!(RetainedIntrinsicDocument,RetainedDocumentDriver);
#[cfg(test)]
pub(super) fn schema_graph()->&'static[u8]{semio_framework_pack_record_retained::INTRINSIC_SCHEMA_GRAPH}
