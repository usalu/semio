//! 📝️ First-party UTF8 text owns separately admitted metadata and physical payload pages.
use crate::{NativeDecodeControl,ValueError,ValueRefusalKind,ErasedSnapshotRetirement,list::{PagedList,PagedListError},retained_clone::{RetainedCloneGrant,RetainedCloneProgress,RetainedCloneStep}};
use std::task::Poll;
#[path="🔣️indexed/🦀️.rs"]
mod indexed;
pub use indexed::{IndexedText,IndexedTextIdentity};

/// 🪪️ Identifies the complete original text source and its representation.
pub type TextReadIdentity=(u8,usize,usize,usize,usize,u8);

pub use semio_framework_value_clone_source::RetainedCloneRef;
fn done(turn:crate::RetainedWorkOutcome<RetainedCloneStep,semio_framework_value_clone_source::OriginalRetirementFailure>)->semio_framework_value_clone_source::OriginalRetirementPoll{semio_framework_value_clone_source::RetainedWorkPoll::Complete(turn)}
#[path="🛫️encode/🦀️.rs"]
mod original_encoder;
pub use original_encoder::{PagedTextEncodeOperation,PagedTextEncodeProducer,PagedTextProducerLoan,PagedTextEncodeFrame,PagedTextLoanReturn,PagedTextReplyPayout};

/// 🪟️ Immutable UTF8 input exposes original octets without requiring contiguous storage.
/// 📬️ The selected original producer writes its actual byte verdict and attempt work before returning.
pub struct TextSourceByteReply<'reply,'effect>{index:usize,slot:&'reply mut Option<TextRecordedByte>,effect:&'reply mut crate::RetainedAllocationEffect<'effect>}
/// ✅️ A producer-completed byte reply retains its result and actual work in the resident frame.
pub struct TextSourceByteComplete{_private:()}
struct TextRecordedByte{result:Result<Option<u8>,ValueError>,work:u64}
/// 📭️ The original producer records its final verdict before publication.
pub struct TextSourceFinishReply<'reply,'effect>{slot:&'reply mut Option<TextRecordedFinish>,effect:&'reply mut crate::RetainedAllocationEffect<'effect>}
/// ✅️ Only the original producer can complete its borrowed final reply.
pub struct TextSourceFinishComplete{_private:()}
struct TextRecordedFinish{result:Result<(),ValueError>,work:u64}
impl TextSourceFinishReply<'_,'_>{pub fn performed(&mut self,delta:u64)->Result<bool,ValueError>{self.effect.performed(delta)}pub fn complete(self,result:Result<(),ValueError>,work:u64)->TextSourceFinishComplete{assert!(self.slot.is_none(),"original final reply already recorded");*self.slot=Some(TextRecordedFinish{result,work});TextSourceFinishComplete{_private:()}}}
impl TextSourceByteReply<'_,'_>{
 pub fn performed(&mut self,delta:u64)->Result<bool,ValueError>{self.effect.performed(delta)}
 pub fn index(&self)->usize{self.index}
 /// 🧾️ Records the actual original producer outcome before a possible unwind.
 pub fn complete(self,result:Result<Option<u8>,ValueError>,work:u64)->TextSourceByteComplete{assert!(self.slot.is_none(),"original byte reply already recorded");*self.slot=Some(TextRecordedByte{result,work});TextSourceByteComplete{_private:()}}
}
#[derive(Default)]
struct TextSourceReadFrame{index:Option<usize>,started:bool,reply:Option<TextRecordedByte>,finish_started:bool,finish:Option<TextRecordedFinish>,utf8:[u8;4],have:usize,expected:usize}
impl TextSourceReadFrame{
 fn receive<S:TextReadSource+?Sized>(&mut self,source:&S,index:usize,effect:Option<&mut crate::RetainedAllocationEffect<'_>>)->Result<(Result<Option<u8>,ValueError>,u64),ValueError>{
  if self.index.is_some_and(|old|old!=index){return Err(ValueError::invariant("original byte request index changed"))}
  if !self.started{let effect=effect.ok_or_else(||ValueError::invariant("original byte producer requires its actual Work sink"))?;self.index=Some(index);self.started=true;source.read_recorded(TextSourceByteReply{index,slot:&mut self.reply,effect});}
  let reply=self.reply.take().ok_or_else(||ValueError::invariant("original byte reply remains unresolved"))?;self.started=false;self.index=None;Ok((reply.result,reply.work))
 }
 fn finish<S:TextReadSource+?Sized>(&mut self,source:&S,effect:Option<&mut crate::RetainedAllocationEffect<'_>>)->Result<(Result<(),ValueError>,u64),ValueError>{if !self.finish_started{let effect=effect.ok_or_else(||ValueError::invariant("original finish producer requires its actual Work sink"))?;self.finish_started=true;source.finish_recorded(TextSourceFinishReply{slot:&mut self.finish,effect});}let reply=self.finish.take().ok_or_else(||ValueError::invariant("original final reply remains unresolved"))?;self.finish_started=false;Ok((reply.result,reply.work))}
 fn reply_ready(&self)->bool{self.reply.is_some()||self.finish.is_some()}
 fn accept_utf8(&mut self,byte:u8)->Result<(),ValueError>{if self.have==0{self.expected=match byte{0..=127=>1,194..=223=>2,224..=239=>3,240..=244=>4,_=>return Err(ValueError::literal(ValueRefusalKind::InvalidValue,"invalid paged UTF8"))}}if self.have>=self.expected{return Err(ValueError::invariant("original UTF8 validation exceeded its scalar"))}self.utf8[self.have]=byte;self.have+=1;if self.have==self.expected{std::str::from_utf8(&self.utf8[..self.have]).map_err(|_|ValueError::literal(ValueRefusalKind::InvalidValue,"invalid paged UTF8"))?;self.have=0;self.expected=0}Ok(())}
}
pub trait TextReadSource{fn byte_len(&self)->usize;fn byte_at(&self,index:usize)->Option<u8>;/// 📬️ Reports performed work to the original receipt before a callback can unwind and records the selected byte.
fn read_recorded(&self,mut reply:TextSourceByteReply<'_,'_>)->TextSourceByteComplete{if let Err(error)=reply.performed(1){return reply.complete(Err(error),1)}let value=self.byte_at(reply.index());reply.complete(Ok(value),1)}/// 🧾️ Reports performed work to the original receipt and records the original verdict before publication.
fn finish_recorded(&self,mut reply:TextSourceFinishReply<'_,'_>)->TextSourceFinishComplete{if let Err(error)=reply.performed(1){return reply.complete(Err(error),1)}reply.complete(Ok(()),1)}fn recover_recorded(&self,_reply:TextSourceByteReply<'_,'_>)->Option<TextSourceByteComplete>{None}fn recover_finish_recorded(&self,_reply:TextSourceFinishReply<'_,'_>)->Option<TextSourceFinishComplete>{None}}
impl TextReadSource for [u8]{fn byte_len(&self)->usize{self.len()}fn byte_at(&self,index:usize)->Option<u8>{self.get(index).copied()}}
impl TextReadSource for Vec<u8>{fn byte_len(&self)->usize{self.len()}fn byte_at(&self,index:usize)->Option<u8>{self.get(index).copied()}}
impl TextReadSource for str{fn byte_len(&self)->usize{self.len()}fn byte_at(&self,index:usize)->Option<u8>{self.as_bytes().get(index).copied()}}
impl<T:TextReadSource+?Sized> TextReadSource for &T{fn byte_len(&self)->usize{(**self).byte_len()}fn byte_at(&self,index:usize)->Option<u8>{(**self).byte_at(index)}fn read_recorded(&self,reply:TextSourceByteReply<'_,'_>)->TextSourceByteComplete{(**self).read_recorded(reply)}fn finish_recorded(&self,reply:TextSourceFinishReply<'_,'_>)->TextSourceFinishComplete{(**self).finish_recorded(reply)}fn recover_recorded(&self,reply:TextSourceByteReply<'_,'_>)->Option<TextSourceByteComplete>{(**self).recover_recorded(reply)}fn recover_finish_recorded(&self,reply:TextSourceFinishReply<'_,'_>)->Option<TextSourceFinishComplete>{(**self).recover_finish_recorded(reply)}}
impl TextReadSource for String{fn byte_len(&self)->usize{self.len()}fn byte_at(&self,index:usize)->Option<u8>{self.as_bytes().get(index).copied()}}
fn error(error:PagedListError)->ValueError{ValueError::new(match error.kind{crate::list::PagedListRefusalKind::OwnershipLimit=>ValueRefusalKind::OwnershipLimit,crate::list::PagedListRefusalKind::AllocationFailed=>ValueRefusalKind::AllocationFailed,crate::list::PagedListRefusalKind::InvariantViolated=>ValueRefusalKind::InvariantViolated},error.reason)}
fn character(source:&(impl TextReadSource+?Sized),position:&mut usize)->Result<char,ValueError>{
    let first=source.byte_at(*position).ok_or_else(||ValueError::new(ValueRefusalKind::InvalidValue,"truncated paged UTF8"))?;
    let count=match first{0..=127=>1,194..=223=>2,224..=239=>3,240..=244=>4,_=>return Err(ValueError::new(ValueRefusalKind::InvalidValue,"invalid paged UTF8"))};
    let mut bytes=[0;4];for(index,byte)in bytes[..count].iter_mut().enumerate(){*byte=source.byte_at(*position+index).ok_or_else(||ValueError::new(ValueRefusalKind::InvalidValue,"truncated paged UTF8"))?;}
    let value=std::str::from_utf8(&bytes[..count]).map_err(|_|ValueError::new(ValueRefusalKind::InvalidValue,"invalid paged UTF8"))?.chars().next().unwrap();*position+=count;Ok(value)
}
fn reserve_decoded_effect<const N:usize>(bytes:&mut PagedList<u8,N>,limit:Option<usize>,required:usize,effect:&mut crate::RetainedAllocationEffect<'_>)->crate::RetainedWorkOutcome<RetainedCloneStep,ValueError>{
 use crate::list::{PagedListReservationOutcome,PagedListReservationFailure};
 let turn=match limit{Some(limit)=>bytes.reserve_exact_capacity_one(limit,effect),None=>bytes.reserve_one(effect)};
 let result=match turn.result{
  Ok(PagedListReservationOutcome::Denied)=>Ok(RetainedCloneStep::Progress(Default::default())),
  Ok(PagedListReservationOutcome::Ready(step))=>{let progress=RetainedCloneProgress{copied_items:usize::from(step.progressed),copied_bytes:step.placed_bytes,retained_capacity_bytes:step.allocated_bytes,released_bytes:step.released_allocation_bytes};if !step.progressed{Ok(RetainedCloneStep::Progress(progress))}else if step.allocated_bytes==required{Ok(RetainedCloneStep::Complete(progress))}else{Err(ValueError::invariant("paged text allocation differs from its exact admission").with_retained_progress(progress))}},
  Err(PagedListReservationFailure::Work(error))=>Err(error),
  Err(PagedListReservationFailure::Allocation{error:failure,copied_bytes})=>{let progress=RetainedCloneProgress{copied_items:usize::from(copied_bytes!=0||failure.allocated_bytes!=0),copied_bytes,retained_capacity_bytes:failure.allocated_bytes,..Default::default()};Err(error(failure.refusal()).with_retained_progress(progress))}
 };crate::RetainedWorkOutcome{result,work:turn.work}
}
/// 📚️ Semantic UTF8 backing retains all admitted allocations on canceled or refused construction.
pub struct PagedText<const N:usize>{bytes:PagedList<u8,N>,complete:bool,closing:bool}
/// 🧾️ Resident page allocation retains the original receipt and callback state across turns.
struct PagedTextDecodeReservation{limit:Option<usize>,bytes:usize,demand:crate::RetirementDemand,work:u64,grant:Option<RetainedCloneGrant>,effect:crate::native_decoding::NativeReceivingEffect<ValueError>}
fn record_text_work(effect:&mut Option<&mut crate::RetainedAllocationEffect<'_>>,work:u64)->Result<(),ValueError>{effect.as_deref_mut().ok_or_else(||ValueError::invariant("original text action requires its actual Work sink"))?.performed(work).map(|_|())}
fn decode_original_byte<S:TextReadSource+?Sized,const N:usize>(selected:PagedTextReadOperation,input:&S,read:&mut TextSourceReadFrame,mut effect:Option<&mut crate::RetainedAllocationEffect<'_>>,phase:&mut u8,position:&mut usize,length:&mut Option<usize>,bytes:&mut PagedList<u8,N>,inline:&mut Option<(&mut InlineTextBuffer,&mut bool)>)->crate::RetainedWorkOutcome<RetainedCloneStep,ValueError>{
 let size=if read.reply_ready(){match *length{Some(size)=>size,None=>return crate::RetainedWorkOutcome{result:Err(ValueError::invariant("original recorded byte has no retained extent")),work:0}}}else{input.byte_len()};if length.is_some_and(|old|old!=size){return crate::RetainedWorkOutcome{result:Err(ValueError::invariant("original text extent changed")),work:0}}if size>N{return crate::RetainedWorkOutcome{result:Err(ValueError::literal(ValueRefusalKind::OwnershipLimit,"paged text exceeds declared logical capacity")),work:0}}*length=Some(size);if let Some((_,active))=inline.as_mut(){**active=size>128}
 if selected==PagedTextReadOperation::Validate&&*position==size{if let Err(error)=record_text_work(&mut effect,1){return crate::RetainedWorkOutcome{result:Err(error),work:1}}let result=if read.have!=0{Err(ValueError::literal(ValueRefusalKind::InvalidValue,"truncated paged UTF8"))}else{*phase=2;*position=0;Ok(RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:1,..Default::default()}))};return crate::RetainedWorkOutcome{result,work:1}}
 let(result,work)=match read.receive(input,*position,effect){Ok(turn)=>turn,Err(error)=>return crate::RetainedWorkOutcome{result:Err(error),work:0}};let result=(||{let byte=result?.ok_or_else(||ValueError::literal(ValueRefusalKind::InvalidValue,"original text source lost its selected byte"))?;if selected==PagedTextReadOperation::Validate{read.accept_utf8(byte)?;*position+=1;Ok(RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:1,..Default::default()}))}else{read.accept_utf8(byte)?;if size<=128&&inline.is_some(){let(cell,_)=inline.as_mut().expect("original inline output present");cell.bytes[cell.length]=byte;cell.length+=1}else{bytes.push_reserved(byte).map_err(|_|ValueError::invariant("paged text rejected its funded byte"))?}*position+=1;Ok(RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:1,copied_bytes:1,..Default::default()}))}})();crate::RetainedWorkOutcome{result,work:u128::from(work)}
}
fn decode_original_finish<S:TextReadSource+?Sized>(input:&S,read:&mut TextSourceReadFrame,mut effect:Option<&mut crate::RetainedAllocationEffect<'_>>,phase:&mut u8,length:&Option<usize>,complete:&mut bool,inline:&mut Option<(&mut InlineTextBuffer,&mut bool)>)->crate::RetainedWorkOutcome<RetainedCloneStep,ValueError>{
 if read.have!=0{if let Err(error)=record_text_work(&mut effect,1){return crate::RetainedWorkOutcome{result:Err(error),work:1}}return crate::RetainedWorkOutcome{result:Err(ValueError::literal(ValueRefusalKind::InvalidValue,"original copied UTF8 ended mid-scalar")),work:1}}
 if !read.finish_started&&Some(input.byte_len())!=*length{if let Err(error)=record_text_work(&mut effect,1){return crate::RetainedWorkOutcome{result:Err(error),work:1}}return crate::RetainedWorkOutcome{result:Err(ValueError::invariant("original text extent changed before completion")),work:1}}
 let(result,work)=match read.finish(input,effect){Ok(turn)=>turn,Err(error)=>return crate::RetainedWorkOutcome{result:Err(error),work:0}};let result=result.map(|()|{if length.is_some_and(|size|size<=128)&&inline.is_some(){let(cell,_)=inline.as_mut().expect("original inline output present");cell.complete=true}else{*complete=true}*phase=3;RetainedCloneStep::Complete(RetainedCloneProgress{copied_items:1,..Default::default()})});crate::RetainedWorkOutcome{result,work:u128::from(work)}
}
/// 🚦️ One original decode page turn is pending, denied, or physically reserved.
pub enum PagedTextDecodeReservationStep{Pending,Denied,Reserved(RetainedCloneProgress)}
/// 📥️ Original text validation and copy progress remain bound to one authenticated source.

macro_rules! text_binding_close_ports{
 ()=>{
 pub fn close_into<'r>(&mut self,body:usize,effect:&mut crate::RetainedAllocationEffect<'_>,reply:crate::OriginalEffectReply<'r,RetainedCloneStep,crate::OriginalRetirementFailure>)->Result<crate::OriginalEffectReplyComplete<'r,RetainedCloneStep,crate::OriginalRetirementFailure>,ValueError>{self.close_demand(body)?;if self.binding.is_some(){return semio_framework_value_clone_source::RetainedCloneBinding::close_into(&mut self.binding,body,effect,reply.progress())}close_text_read_tail(&mut self.read,effect,reply)}
 pub fn recover_close_into<'r>(&mut self,body:usize,effect:&mut crate::RetainedAllocationEffect<'_>,reply:crate::OriginalEffectReply<'r,RetainedCloneStep,crate::OriginalRetirementFailure>)->Result<crate::OriginalEffectReplyComplete<'r,RetainedCloneStep,crate::OriginalRetirementFailure>,ValueError>{if self.binding.is_some(){semio_framework_value_clone_source::RetainedCloneBinding::recover_close_into(&mut self.binding,body,effect,reply.progress())}else{Ok(reply.pending())}}
 pub fn close_original_into<'r>(&mut self,original:&mut semio_framework_value_retirement::OriginalRetirementCloseLoan<'_>,body:usize,effect:&mut crate::RetainedAllocationEffect<'_>,reply:crate::OriginalEffectReply<'r,RetainedCloneStep,crate::OriginalRetirementFailure>)->Result<crate::OriginalEffectReplyComplete<'r,RetainedCloneStep,crate::OriginalRetirementFailure>,ValueError>{self.close_demand(body)?;if self.binding.is_some(){return semio_framework_value_clone_source::RetainedCloneBinding::close_original_into(&mut self.binding,original,body,effect,reply.progress())}close_text_read_tail(&mut self.read,effect,reply)}
 pub fn recover_close_original_into<'r>(&mut self,original:&mut semio_framework_value_retirement::OriginalRetirementCloseLoan<'_>,body:usize,effect:&mut crate::RetainedAllocationEffect<'_>,reply:crate::OriginalEffectReply<'r,RetainedCloneStep,crate::OriginalRetirementFailure>)->Result<crate::OriginalEffectReplyComplete<'r,RetainedCloneStep,crate::OriginalRetirementFailure>,ValueError>{if self.binding.is_some(){semio_framework_value_clone_source::RetainedCloneBinding::recover_close_original_into(&mut self.binding,original,body,effect,reply.progress())}else{Ok(reply.pending())}}
 pub fn requires_original_birth(&self)->bool{semio_framework_value_clone_source::RetainedCloneBinding::requires_original_birth(&self.binding)}
 pub fn requires_original_control(&self)->bool{semio_framework_value_clone_source::RetainedCloneBinding::requires_original_control(&self.binding)}
 pub fn close_original_birth_step(&mut self,original:&mut semio_framework_value_retirement::OriginalRetirementCloseLoan<'_>,grant:RetainedCloneGrant)->semio_framework_value_retirement::OriginalRetirementPoll{semio_framework_value_clone_source::RetainedCloneBinding::close_original_birth_step(&mut self.binding,original,grant)}
 };
}
fn text_read_tail_copy(read:&TextSourceReadFrame)->usize{size_of::<usize>()+1+if read.have==1{size_of::<usize>()}else{0}}
fn close_text_read_tail<'r>(read:&mut TextSourceReadFrame,effect:&mut crate::RetainedAllocationEffect<'_>,reply:crate::OriginalEffectReply<'r,RetainedCloneStep,crate::OriginalRetirementFailure>)->Result<crate::OriginalEffectReplyComplete<'r,RetainedCloneStep,crate::OriginalRetirementFailure>,ValueError>{
 if effect.invocation().is_none(){return Err(ValueError::invariant("text close requires its actual producer invocation"))}if read.have==0{return Ok(reply.complete(Ok(RetainedCloneStep::Complete(Default::default()))))}let demand=crate::RetirementDemand{copy_bytes:text_read_tail_copy(read),depth:1,..Default::default()};if !crate::retained_clone_grant_admits(effect.grant(),demand)||effect.remaining_work_units()?==0{return Ok(reply.complete(Ok(RetainedCloneStep::Progress(Default::default()))))}if !effect.performed(1)?{return Err(ValueError::literal(ValueRefusalKind::WorkLimit,"text close exceeds its original work"))}read.have-=1;read.utf8[read.have]=0;if read.have==0{read.expected=0}Ok(reply.complete(Ok(RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))))
}

struct PagedTextReadState{reservation:Option<PagedTextDecodeReservation>,binding:Option<semio_framework_value_clone_source::RetainedCloneBinding>,effect:crate::native_decoding::NativeReceivingEffect<ValueError>,read:TextSourceReadFrame,recovered:Option<crate::RetainedWorkOutcome<RetainedCloneStep,ValueError>>,phase:u8,position:usize,length:Option<usize>,selected:Option<PagedTextReadOperation>,inline_mode:Option<bool>,failed:bool,closing:bool}
#[derive(Clone,Copy,PartialEq,Eq)]enum PagedTextReadOperation{Bind,Validate,Copy,Complete}
impl Default for PagedTextReadState{fn default()->Self{Self{reservation:None,binding:None,effect:Default::default(),read:Default::default(),recovered:None,phase:0,position:0,length:None,selected:None,inline_mode:None,failed:false,closing:false}}}
impl PagedTextReadState{
 /// 🧷️ Starts closure without replacing a pending original receiving action.
 pub fn begin_close(&mut self){self.closing=true}
 /// 🎟️ Quotes the same resident original source binding.
 pub fn close_demand(&self,body:usize)->Result<crate::RetirementDemand,ValueError>{if !self.closing||self.reservation.is_some()||self.read.started||self.read.reply.is_some()||self.read.finish_started||self.read.finish.is_some()||self.effect.phase()!=crate::native_decoding::NativeReceivingEffectPhase::Empty{return Err(ValueError::literal(ValueRefusalKind::UnsupportedOwner,"original text read action requires settlement"))}if self.binding.is_none()&&self.read.have!=0{return Ok(crate::RetirementDemand{copy_bytes:text_read_tail_copy(&self.read),depth:1,..Default::default()})}semio_framework_value_clone_source::RetainedCloneBinding::close_demand(&self.binding,body)}
 /// ⛽️ Quotes actual source-binding closure work.
 pub fn close_work_demand(&self,body:usize)->Result<u64,ValueError>{self.close_demand(body)?;if self.binding.is_none()&&self.read.have!=0{return Ok(1)}semio_framework_value_clone_source::RetainedCloneBinding::close_work_demand(&self.binding,body)}
 /// 🧹️ Retires the original binding under the same caller effect.
 text_binding_close_ports!();
 pub fn terminal_is_empty(&self)->bool{self.reservation.is_none()&&self.binding.is_none()&&self.effect.phase()==crate::native_decoding::NativeReceivingEffectPhase::Empty&&self.recovered.is_none()&&!self.read.started&&self.read.reply.is_none()&&!self.read.finish_started&&self.read.finish.is_none()&&self.read.have==0}
}
impl Drop for PagedTextReadState{fn drop(&mut self){assert!(std::thread::panicking()||self.terminal_is_empty(),"original text read frame retains its source or pending action")}}
struct FormatterRead<'a,S:?Sized>{prefix:&'static str,body:&'a S,suffix:&'static str,body_len:usize,total:usize}
impl<S:TextReadSource+?Sized> TextReadSource for FormatterRead<'_,S>{
 fn byte_len(&self)->usize{self.total}
 fn byte_at(&self,index:usize)->Option<u8>{if self.body.byte_len()!=self.body_len{return None}if index<self.prefix.len(){return self.prefix.as_bytes().get(index).copied()}let index=index-self.prefix.len();if index<self.body_len{return self.body.byte_at(index)}self.suffix.as_bytes().get(index-self.body_len).copied()}
 fn read_recorded(&self,mut reply:TextSourceByteReply<'_,'_>)->TextSourceByteComplete{let index=reply.index();if self.body.byte_len()!=self.body_len{if let Err(error)=reply.performed(1){return reply.complete(Err(error),1)}return reply.complete(Err(ValueError::invariant("original formatter body extent changed")),1)}if index<self.prefix.len(){if let Err(error)=reply.performed(1){return reply.complete(Err(error),1)}return reply.complete(Ok(self.prefix.as_bytes().get(index).copied()),1)}let offset=index-self.prefix.len();if offset<self.body_len{return self.body.read_recorded(TextSourceByteReply{index:offset,slot:reply.slot,effect:reply.effect})}if let Err(error)=reply.performed(1){return reply.complete(Err(error),1)}reply.complete(Ok(self.suffix.as_bytes().get(offset-self.body_len).copied()),1)}
}
/// 🧭️ The resident text operation exposes its real bounded phase.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]pub enum PagedTextStage{Binding,Validating,Copying,Settling,Publishing,Complete,Closing}
/// 🚦️ One funded original text turn preserves whether progress or publication occurred.
pub enum PagedTextReadStep{Pending,Denied,Progress(RetainedCloneProgress),Complete(RetainedCloneProgress)}
/// 📥️ The resident decoder owns its partial destination and one borrowed publication slot.

fn text_frame_tail_demand<const N:usize>(owner:&Option<PagedText<N>>,inline:&Option<InlineTextBuffer>,body:usize)->Result<crate::RetirementDemand,ValueError>{if let Some(owner)=owner{if !owner.terminal_is_empty(){return owner.next_demand(body)}return Ok(crate::RetirementDemand{copy_bytes:size_of::<Option<PagedText<N>>>(),depth:1,..Default::default()})}if let Some(cell)=inline{return Ok(crate::RetirementDemand{copy_bytes:if cell.length==0{size_of::<Option<InlineTextBuffer>>()}else{size_of::<usize>()+size_of::<bool>()},depth:1,..Default::default()})}Ok(Default::default())}
fn close_text_frame_tail<'r,const N:usize>(owner:&mut Option<PagedText<N>>,inline:&mut Option<InlineTextBuffer>,effect:&mut crate::RetainedAllocationEffect<'_>,reply:crate::OriginalEffectReply<'r,RetainedCloneStep,crate::OriginalRetirementFailure>)->Result<crate::OriginalEffectReplyComplete<'r,RetainedCloneStep,crate::OriginalRetirementFailure>,ValueError>{
 if effect.invocation().is_none(){return Err(ValueError::invariant("text frame close requires its actual producer invocation"))}if owner.is_none()&&inline.is_none(){return Ok(reply.complete(Ok(RetainedCloneStep::Complete(Default::default()))))}if owner.as_ref().is_some_and(|owner|!owner.terminal_is_empty()){return Err(ValueError::invariant("text frame native clear still owns backing"))}let demand=text_frame_tail_demand(owner,inline,effect.grant().maximum_copy_bytes)?;if !crate::retained_clone_grant_admits(effect.grant(),demand)||effect.remaining_work_units()?==0{return Ok(reply.complete(Ok(RetainedCloneStep::Progress(Default::default()))))}if !effect.performed(1)?{return Err(ValueError::literal(ValueRefusalKind::WorkLimit,"text frame clear exceeds its original work"))}if owner.is_some(){*owner=None}else if let Some(cell)=inline.as_mut(){if cell.length==0{*inline=None}else{cell.length-=1;cell.complete=false}}Ok(reply.complete(Ok(RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))))
}
macro_rules! text_frame_close_ports{
 ()=>{
 pub fn close_into<'r>(&mut self,body:usize,effect:&mut crate::RetainedAllocationEffect<'_>,reply:crate::OriginalEffectReply<'r,RetainedCloneStep,crate::OriginalRetirementFailure>)->Result<crate::OriginalEffectReplyComplete<'r,RetainedCloneStep,crate::OriginalRetirementFailure>,ValueError>{self.close_demand(body)?;if !self.state.terminal_is_empty(){return self.state.close_into(body,effect,reply.progress())}if let Some(owner)=self.owner.as_mut(){if !owner.terminal_is_empty(){return ErasedSnapshotRetirement::close_into(owner,body,effect,reply.progress())}}close_text_frame_tail(&mut self.owner,&mut self.inline,effect,reply)}
 pub fn recover_close_into<'r>(&mut self,body:usize,effect:&mut crate::RetainedAllocationEffect<'_>,reply:crate::OriginalEffectReply<'r,RetainedCloneStep,crate::OriginalRetirementFailure>)->Result<crate::OriginalEffectReplyComplete<'r,RetainedCloneStep,crate::OriginalRetirementFailure>,ValueError>{if !self.state.terminal_is_empty(){return self.state.recover_close_into(body,effect,reply.progress())}if let Some(owner)=self.owner.as_mut(){if !owner.terminal_is_empty(){return ErasedSnapshotRetirement::recover_close_into(owner,body,effect,reply.progress())}}Ok(reply.pending())}
 pub fn close_original_into<'r>(&mut self,original:&mut semio_framework_value_retirement::OriginalRetirementCloseLoan<'_>,body:usize,effect:&mut crate::RetainedAllocationEffect<'_>,reply:crate::OriginalEffectReply<'r,RetainedCloneStep,crate::OriginalRetirementFailure>)->Result<crate::OriginalEffectReplyComplete<'r,RetainedCloneStep,crate::OriginalRetirementFailure>,ValueError>{self.close_demand(body)?;if !self.state.terminal_is_empty(){return self.state.close_original_into(original,body,effect,reply.progress())}if let Some(owner)=self.owner.as_mut(){if !owner.terminal_is_empty(){return ErasedSnapshotRetirement::close_original_into(owner,original,body,effect,reply.progress())}}close_text_frame_tail(&mut self.owner,&mut self.inline,effect,reply)}
 pub fn recover_close_original_into<'r>(&mut self,original:&mut semio_framework_value_retirement::OriginalRetirementCloseLoan<'_>,body:usize,effect:&mut crate::RetainedAllocationEffect<'_>,reply:crate::OriginalEffectReply<'r,RetainedCloneStep,crate::OriginalRetirementFailure>)->Result<crate::OriginalEffectReplyComplete<'r,RetainedCloneStep,crate::OriginalRetirementFailure>,ValueError>{if !self.state.terminal_is_empty(){return self.state.recover_close_original_into(original,body,effect,reply.progress())}if let Some(owner)=self.owner.as_mut(){if !owner.terminal_is_empty(){return ErasedSnapshotRetirement::recover_close_original_into(owner,original,body,effect,reply.progress())}}Ok(reply.pending())}
 pub fn requires_original_birth(&self)->bool{!self.state.terminal_is_empty()&&self.state.requires_original_birth()}
 pub fn requires_original_control(&self)->bool{!self.state.terminal_is_empty()&&self.state.requires_original_control()}
 pub fn close_original_birth_step(&mut self,original:&mut semio_framework_value_retirement::OriginalRetirementCloseLoan<'_>,grant:RetainedCloneGrant)->semio_framework_value_retirement::OriginalRetirementPoll{self.state.close_original_birth_step(original,grant).map(|step|RetainedCloneStep::Progress(step.progress()))}
 };
}

pub struct PagedTextDecodeFrame<'output,const N:usize>{owner:Option<PagedText<N>>,state:PagedTextReadState,output:&'output mut Option<PagedText<N>>,inline:Option<InlineTextBuffer>,inline_output:Option<&'output mut Option<InlineTextBuffer>>,paged_active:bool,publication:crate::native_decoding::NativeReceivingEffect<ValueError>,publication_grant:Option<RetainedCloneGrant>,published:bool,closing:bool}
impl<'output,const N:usize> PagedTextDecodeFrame<'output,N>{
 /// 🪹️ Binds one actual empty output slot before any source work starts.
 pub fn new(output:&'output mut Option<PagedText<N>>)->Result<Self,ValueError>{if output.is_some(){return Err(ValueError::invariant("original text publication slot is occupied"))}Ok(Self{owner:Some(PagedText::empty()),state:Default::default(),output,inline:None,inline_output:None,paged_active:false,publication:Default::default(),publication_grant:None,published:false,closing:false})}
 /// 🧩️ Retains the original empty inline and paged output slots.
 pub fn new_inline(output:&'output mut Option<PagedText<N>>,inline_output:&'output mut Option<InlineTextBuffer>)->Result<Self,ValueError>{if inline_output.is_some(){return Err(ValueError::invariant("original inline publication slot is occupied"))}let mut frame=Self::new(output)?;frame.inline=Some(InlineTextBuffer::empty());frame.inline_output=Some(inline_output);Ok(frame)}
 /// 🧭️ Observes the actual resident action phase for progress and cancellation.
 pub fn stage(&self)->PagedTextStage{if self.closing{return PagedTextStage::Closing}if self.published{return PagedTextStage::Complete}if self.state.phase==3&&self.state.effect.phase()!=crate::native_decoding::NativeReceivingEffectPhase::Empty{return PagedTextStage::Settling}match self.state.phase{0=>PagedTextStage::Binding,1=>PagedTextStage::Validating,2=>PagedTextStage::Copying,_=>PagedTextStage::Publishing}}
 /// 🔢️ Observes the original current phase position and exact extent once known.
 pub fn phase_progress(&self)->(usize,Option<usize>){(self.state.position,self.state.length)}
 /// 📊️ Observes the actual partial text still retained by this frame.
 pub fn retained_len(&self)->usize{self.owner.as_ref().or(self.output.as_ref()).map_or(0,PagedText::byte_len)+self.inline.as_ref().or_else(||self.inline_output.as_ref().and_then(|slot|slot.as_ref())).map_or(0,|cell|cell.length)}
 /// 💾️ Observes the real page backing still retained before publication.
 pub fn retained_capacity(&self)->usize{self.owner.as_ref().or(self.output.as_ref()).map_or(0,PagedText::allocated_bytes)}
 /// 📏️ Quotes the next original source action or separately funded output move.
 pub fn demand<S:TextReadSource+Sync+?Sized>(&self,input:RetainedCloneRef<'_,S>)->Result<crate::RetirementDemand,ValueError>{if self.published{return Ok(Default::default())}if self.state.phase==3&&self.state.effect.phase()==crate::native_decoding::NativeReceivingEffectPhase::Empty{return Ok(crate::RetirementDemand{copy_bytes:if self.inline.is_some()&&!self.paged_active{size_of::<InlineTextBuffer>()}else{size_of::<PagedText<N>>()},depth:1,..Default::default()})}self.owner.as_ref().ok_or_else(||ValueError::invariant("original text owner is absent"))?.read_original_demand(&self.state,input)}
 /// 🎟️ Quotes the original page reservation retained by this decoder frame.
 pub fn next_page_demand(&self,limit:Option<usize>)->Result<crate::RetirementDemand,ValueError>{self.owner.as_ref().ok_or_else(||ValueError::invariant("original text owner is absent"))?.next_decoded_page_demand(&self.state.reservation,limit)}
 /// 📥️ Reserves one page under the same retained original decoder frame.
 pub fn reserve_page(&mut self,control:&mut NativeDecodeControl<'_>,grant:RetainedCloneGrant,limit:Option<usize>)->crate::RetainedWorkOutcome<PagedTextDecodeReservationStep,crate::native_decoding::NativeReceivingEffectFailure<ValueError>>{match self.owner.as_mut(){Some(owner)=>owner.reserve_decoded_page(&mut self.state.reservation,control,grant,limit),None=>crate::RetainedWorkOutcome{result:Err(ValueError::invariant("original text owner is absent").into()),work:0}}}
 /// ↩️ Cancels only an untouched frame-resident page reservation.
 pub fn cancel_idle_page(&mut self)->bool{PagedText::<N>::cancel_idle_decode_reservation(&mut self.state.reservation)}
 /// 🧵️ Advances the bound source and publishes the original owner under a separately paid effect.
 pub fn advance<S:TextReadSource+Sync+?Sized>(&mut self,input:RetainedCloneRef<'_,S>,control:&mut NativeDecodeControl<'_>,grant:RetainedCloneGrant)->crate::RetainedWorkOutcome<PagedTextReadStep,crate::native_decoding::NativeReceivingEffectFailure<ValueError>>{
  use crate::native_decoding::NativeReceivingEffectPhase as Phase;
  if self.published{return crate::RetainedWorkOutcome{result:Ok(PagedTextReadStep::Complete(Default::default())),work:0}}if self.closing&&self.state.effect.phase()==Phase::Empty&&self.publication.phase()==Phase::Empty&&self.state.reservation.is_none(){return crate::RetainedWorkOutcome{result:Err(ValueError::invariant("original decoder is closing").into()),work:0}}
  if self.state.phase!=3||self.state.effect.phase()!=Phase::Empty{let Some(owner)=self.owner.as_mut()else{return crate::RetainedWorkOutcome{result:Err(ValueError::invariant("original text owner is absent").into()),work:0}};let turn=if let Some(inline)=self.inline.as_mut(){owner.read_original_inline_step(&mut self.state,input,control,grant,inline,&mut self.paged_active)}else{owner.read_original_step(&mut self.state,input,control,grant)};return crate::RetainedWorkOutcome{result:turn.result.map(|step|match step{PagedTextReadStep::Complete(progress)=>PagedTextReadStep::Progress(progress),other=>other}),work:turn.work}}
  if let Err(error)=input.check_binding(&self.state.binding){return crate::RetainedWorkOutcome{result:Err(error.into()),work:0}}
  let inline_result=self.inline.is_some()&&!self.paged_active;let copy=if inline_result{size_of::<InlineTextBuffer>()}else{size_of::<PagedText<N>>()};if grant.maximum_items==0||grant.maximum_copy_bytes<copy||grant.maximum_depth==0{return crate::RetainedWorkOutcome{result:Ok(PagedTextReadStep::Denied),work:0}}if let Some(original)=self.publication_grant{if original!=grant{return crate::RetainedWorkOutcome{result:Err(ValueError::invariant("original publication grant changed").into()),work:0}}}else{self.publication_grant=Some(grant)}
  let result=(||->Result<Option<crate::RetainedWorkOutcome<RetainedCloneStep,crate::native_decoding::NativeReceivingEffectFailure<ValueError>>>,crate::native_decoding::NativeReceivingEffectFailure<ValueError>>{
   if self.publication.phase()==Phase::Empty{self.publication.quote(control,crate::RetirementDemand{copy_bytes:copy,depth:1,..Default::default()})?}
   if self.publication.phase()==Phase::GrantStarted&&!self.publication.recover_grant(control)?{return Ok(None)}
   if self.publication.phase()==Phase::Granted{match self.publication.prepare_work(control,1){Ok(None)=>return Ok(None),Ok(Some(false))=>self.publication.cancel_unstarted(control)?,Ok(Some(true))=>{let owner=&mut self.owner;let output=&mut self.output;let inline=&mut self.inline;let inline_output=&mut self.inline_output;self.publication.effect_unallocated_controlled(control,|_,effect|{
 let before=effect.performed_work();let result=(||{
  if inline_result{let slot=inline_output.as_ref().ok_or_else(||ValueError::invariant("original inline output slot is absent"))?;if slot.is_some(){return Err(ValueError::invariant("original inline output slot became occupied"))}if inline.is_none()||owner.is_none(){return Err(ValueError::invariant("original intrinsic or paged owner is absent"))}if !owner.as_ref().expect("checked original paged owner").terminal_is_empty(){return Err(ValueError::invariant("inline publication retains paged backing"))}}
  else{if output.is_some(){return Err(ValueError::invariant("original text publication slot became occupied"))}if inline.as_ref().is_some_and(|cell|!cell.terminal_is_empty()){return Err(ValueError::invariant("paged publication retains an intrinsic prefix"))}if owner.is_none(){return Err(ValueError::invariant("original text publication lost its owner"))}}
  if !effect.performed(1)?{return Err(ValueError::literal(ValueRefusalKind::WorkLimit,"original text publication exceeded its actual Work"))}
  if inline_result{let slot=inline_output.as_mut().expect("preflight original inline output");let value=inline.take().expect("preflight original inline owner");let empty=owner.take().expect("preflight empty paged owner");drop(empty);**slot=Some(value)}
  else{let value=owner.take().expect("preflight original paged owner");**output=Some(value);*inline=None}
  Ok(RetainedCloneStep::Complete(RetainedCloneProgress{copied_items:1,copied_bytes:copy,..Default::default()}))
 })();crate::RetainedWorkOutcome{result,work:effect.performed_work()-before}
})?},Err(refusal)=>{if let Err((error,refusal))=self.publication.record_work_refusal(control,refusal){return Err(crate::native_decoding::NativeReceivingEffectFailure{child:None,producer_refusal:None,work_refusal:Some(refusal),receiving:error.into()})}self.publication.cancel_unstarted(control)?}}}
   if self.publication.phase()==Phase::EffectStarted{return Ok(None)}if self.publication.phase()==Phase::EffectFinished{if let Some(work)=self.publication.child_work(){if !self.publication.work_is_settled(){if self.publication.work_commit_is_pending(){self.publication.retry_original_work(control)?;}else{self.publication.settle_original_work(control)?;}}}self.publication.receipt(control)?}
   if self.publication.phase()==Phase::ReceiptStarted&&!self.publication.recover_receipt(control)?{return Ok(None)}if self.publication.phase()!=Phase::Settled{return Ok(None)}Ok(Some(self.publication.take(control)?))
  })();match result{Ok(None)=>crate::RetainedWorkOutcome{result:Ok(PagedTextReadStep::Pending),work:if self.publication.work_is_settled(){self.publication.claim_child_work()}else{0}},Err(error)=>crate::RetainedWorkOutcome{result:Err(error),work:if self.publication.work_is_settled(){self.publication.claim_child_work()}else{0}},Ok(Some(turn))=>{self.publication_grant=None;let work=turn.work;self.published=self.owner.is_none();let result=turn.result.map(|step|if self.published{PagedTextReadStep::Complete(step.progress())}else{PagedTextReadStep::Denied});crate::RetainedWorkOutcome{result,work}}}
 }
 /// 🧷️ Stops new actions while retaining an already selected original effect.
 pub fn begin_close(&mut self){self.closing=true;self.state.begin_close()}
 /// 🎟️ Quotes the selected original binding or partially built destination.
 pub fn close_demand(&self,body:usize)->Result<crate::RetirementDemand,ValueError>{if !self.closing||self.publication.phase()!=crate::native_decoding::NativeReceivingEffectPhase::Empty{return Err(ValueError::literal(ValueRefusalKind::UnsupportedOwner,"original text publication requires settlement"))}if !self.state.terminal_is_empty(){return self.state.close_demand(body)}text_frame_tail_demand(&self.owner,&self.inline,body)}
 /// ⛽️ Quotes the selected real cleanup work.
 pub fn close_work_demand(&self,body:usize)->Result<u64,ValueError>{self.close_demand(body)?;if !self.state.terminal_is_empty(){return self.state.close_work_demand(body)}if let Some(owner)=self.owner.as_ref(){if !owner.terminal_is_empty(){return owner.next_computational_work(body)}}Ok(u64::from(self.owner.is_some()||self.inline.is_some()))}
 /// 🧹️ Retires the original binding and actual partial destination under the same effect.
 text_frame_close_ports!();
 pub fn terminal_is_empty(&self)->bool{self.owner.is_none()&&self.inline.is_none()&&self.state.terminal_is_empty()&&self.publication.phase()==crate::native_decoding::NativeReceivingEffectPhase::Empty}
}
impl<const N:usize> Drop for PagedTextDecodeFrame<'_,N>{fn drop(&mut self){assert!(std::thread::panicking()||self.terminal_is_empty(),"original text decoder retains its partial owner or authority")}}
/// 🧳️ A refused page reservation retains its exact receipt and every original cause.
pub struct PagedTextReservationFailure{pub progress:RetainedCloneProgress,pub cause:crate::native_encoding::NativeEncodeEffectFailure}
impl crate::retirement::RetireOwned for PagedTextReservationFailure{type RetirementCursor=<crate::native_encoding::NativeEncodeEffectFailure as crate::retirement::RetireOwned>::RetirementCursor;fn retirement_ready(&self)->bool{crate::retirement::RetireOwned::retirement_ready(&self.cause)}fn retirement_seed(self)->Self::RetirementCursor{crate::retirement::RetireOwned::retirement_seed(self.cause)}fn controlled_retirement_supported()->bool{true}}
impl<const N:usize> PagedText<N>{
    /// 🈳️ Creates a stack-resident text owner with no physical allocation.
    pub const fn empty()->Self{Self{bytes:PagedList::empty(),complete:false,closing:false}}
    pub fn byte_len(&self)->usize{self.bytes.len()}
    pub fn allocated_bytes(&self)->usize{self.bytes.allocated_bytes()}
    /// 🏠️ Transfers genuine empty backing to its admitted parent without physical disposal credit.
    pub fn return_one<const P:usize>(&mut self,parent:&mut crate::retirement::allocation_return::ParentAllocationReturn<P>,maximum_items:usize)->Result<crate::list::PagedListReturnProgress,ValueError>{
        if maximum_items==0||self.bytes.terminal_is_empty(){return Ok(crate::list::PagedListReturnProgress::default())}
        self.closing=true;
        if self.bytes.pop().is_some(){return Ok(crate::list::PagedListReturnProgress{progressed:true,returned_allocation_bytes:0})}
        self.bytes.return_empty_page(parent,1)
    }

    /// 🎟️ Quotes one original decode page without moving its retained owner.
    fn next_decoded_page_demand(&self,reservation:&Option<PagedTextDecodeReservation>,limit:Option<usize>)->Result<crate::RetirementDemand,ValueError>{if self.complete||self.closing{return Err(ValueError::invariant("completed or encoding text cannot reserve a decoded page"))}if let Some(frame)=reservation.as_ref(){if frame.limit!=limit{return Err(ValueError::invariant("original decoded page extent changed"))}return Ok(frame.demand)}if self.bytes.has_reserved_slot(){return Err(ValueError::invariant("text already has a reserved payload slot"))}let bytes=match limit{Some(limit)=>self.bytes.next_exact_capacity_allocation_bytes(limit).map_err(error)?.ok_or_else(||ValueError::invariant("known text extent has no next payload slot"))?,None=>self.bytes.next_allocation_bytes().map_err(error)?};let capacity=limit.unwrap_or(N);Ok(crate::RetirementDemand{copy_bytes:self.bytes.next_capacity_copy_byte_demand(capacity).map_err(error)?,capacity_bytes:bytes,depth:self.bytes.next_capacity_depth_demand(capacity).map_err(error)?,..Default::default()})}
    /// ↩️ Returns an untouched decode reservation only before any original action was issued.
    fn cancel_idle_decode_reservation(reservation:&mut Option<PagedTextDecodeReservation>)->bool{if reservation.as_ref().is_some_and(|frame|frame.effect.phase()==crate::native_decoding::NativeReceivingEffectPhase::Empty){*reservation=None;true}else{false}}
    /// 🛬️ Reserves one page through the retained original decoder action and recorded replies.
    fn reserve_decoded_page(&mut self,reservation:&mut Option<PagedTextDecodeReservation>,control:&mut NativeDecodeControl<'_>,grant:RetainedCloneGrant,limit:Option<usize>)->crate::RetainedWorkOutcome<PagedTextDecodeReservationStep,crate::native_decoding::NativeReceivingEffectFailure<ValueError>>{
        use crate::native_decoding::{NativeReceivingEffectPhase as Phase,NativeDecodeAllocationPhase as Allocation};
        if self.complete||self.closing{return crate::RetainedWorkOutcome{result:Err(ValueError::invariant("completed or encoding text cannot reserve a decoded page").into()),work:0}}
        if reservation.is_none(){if self.bytes.has_reserved_slot(){return crate::RetainedWorkOutcome{result:Err(ValueError::invariant("text already has a reserved payload slot").into()),work:0}}let bytes=match limit{Some(limit)=>self.bytes.next_exact_capacity_allocation_bytes(limit).map_err(error).and_then(|n|n.ok_or_else(||ValueError::invariant("known text extent has no next payload slot"))),None=>self.bytes.next_allocation_bytes().map_err(error)};let bytes=match bytes{Ok(bytes)=>bytes,Err(error)=>return crate::RetainedWorkOutcome{result:Err(error.into()),work:0}};let capacity=limit.unwrap_or(N);let demand=match (self.bytes.next_capacity_copy_byte_demand(capacity),self.bytes.next_capacity_depth_demand(capacity)){(Ok(copy_bytes),Ok(depth))=>crate::RetirementDemand{copy_bytes,capacity_bytes:bytes,depth,..Default::default()},(Err(failure),_)|(_,Err(failure))=>return crate::RetainedWorkOutcome{result:Err(error(failure).into()),work:0}};let work=match self.bytes.reserve_capacity_one_work_demand(capacity){Ok(work)=>work,Err(failure)=>return crate::RetainedWorkOutcome{result:Err(error(failure).into()),work:0}};*reservation=Some(PagedTextDecodeReservation{limit,bytes,demand,work,grant:None,effect:Default::default()});}
        let frame=reservation.as_mut().expect("resident original decode page");if frame.limit!=limit{return crate::RetainedWorkOutcome{result:Err(ValueError::invariant("original decoded page extent changed").into()),work:0}}if let Some(original)=frame.grant{if grant!=original{return crate::RetainedWorkOutcome{result:Ok(PagedTextDecodeReservationStep::Pending),work:0}}}else{if !crate::retained_clone_grant_admits(grant,frame.demand){return crate::RetainedWorkOutcome{result:Ok(PagedTextDecodeReservationStep::Denied),work:0}}frame.grant=Some(grant)}
        let required=frame.bytes;let demand=frame.demand;let result=(||->Result<Option<crate::RetainedWorkOutcome<RetainedCloneStep,crate::native_decoding::NativeReceivingEffectFailure<ValueError>>>,crate::native_decoding::NativeReceivingEffectFailure<ValueError>>{
            if frame.effect.phase()==Phase::Empty{frame.effect.quote(control,demand)?}else if !frame.effect.matches_demand(demand){return Err(ValueError::invariant("original decoded page demand changed").into())}
            if frame.effect.phase()==Phase::GrantStarted&&!frame.effect.recover_grant(control)?{return Ok(None)}
            if frame.effect.phase()==Phase::Granted{match frame.effect.prepare_work(control,frame.work){Ok(None)=>return Ok(None),Ok(Some(false))=>frame.effect.cancel_unstarted(control)?,Ok(Some(true))=>{let bytes=&mut self.bytes;frame.effect.effect_controlled(control,|_,effect|reserve_decoded_effect(bytes,limit,required,effect))?},Err(refusal)=>{if let Err((error,refusal))=frame.effect.record_work_refusal(control,refusal){return Err(crate::native_decoding::NativeReceivingEffectFailure{child:None,producer_refusal:None,work_refusal:Some(refusal),receiving:error.into()})}frame.effect.cancel_unstarted(control)?}}}
            if frame.effect.phase()==Phase::EffectStarted{if frame.effect.allocation_progress().is_some_and(|state|matches!(state.phase(),Allocation::QuoteStarted|Allocation::SettlementStarted))&&!frame.effect.recover_allocation_callback(control)?{return Ok(None)}if frame.effect.allocation_progress().is_some_and(|state|!state.operation_started()&&matches!(state.phase(),Allocation::Absent|Allocation::QuoteAccepted)){let bytes=&mut self.bytes;frame.effect.resume_effect_controlled(control,|_,effect|reserve_decoded_effect(bytes,limit,required,effect))?}if frame.effect.child_work().is_none()&&frame.effect.allocation_progress().is_some_and(|state|state.phase()==Allocation::QuoteRefused){frame.effect.cancel_unperformed_work(control)?;frame.effect.finish_allocation(control)?}if let Some(work)=frame.effect.child_work(){if !frame.effect.work_is_settled(){if frame.effect.work_commit_is_pending(){frame.effect.retry_original_work(control)?;}else{frame.effect.settle_original_work(control)?;}}}if frame.effect.work_is_settled()&&frame.effect.allocation_progress().is_some(){frame.effect.finish_allocation(control)?}if frame.effect.phase()==Phase::EffectStarted{return Ok(None)}}
            if frame.effect.phase()==Phase::EffectFinished{frame.effect.receipt(control)?}if frame.effect.phase()==Phase::ReceiptStarted&&!frame.effect.recover_receipt(control)?{return Ok(None)}if frame.effect.phase()!=Phase::Settled{return Ok(None)}Ok(Some(frame.effect.take(control)?))
        })();match result{Ok(None)=>crate::RetainedWorkOutcome{result:Ok(PagedTextDecodeReservationStep::Pending),work:if frame.effect.work_is_settled(){frame.effect.claim_child_work()}else{0}},Err(error)=>crate::RetainedWorkOutcome{result:Err(error),work:if frame.effect.work_is_settled(){frame.effect.claim_child_work()}else{0}},Ok(Some(turn))=>{let work=turn.work;let result=turn.result.map(|step|match step{RetainedCloneStep::Complete(progress)=>PagedTextDecodeReservationStep::Reserved(progress),RetainedCloneStep::Progress(_)=>PagedTextDecodeReservationStep::Denied});*reservation=None;crate::RetainedWorkOutcome{result,work}}}
    }
    /// 📏️ Quotes the next original text action against the same authenticated source.
    fn read_original_demand<S:TextReadSource+Sync+?Sized>(&self,frame:&PagedTextReadState,input:semio_framework_value_clone_source::RetainedCloneRef<'_,S>)->Result<crate::RetirementDemand,ValueError>{
        use crate::native_decoding::NativeReceivingEffectPhase as Phase;
        input.check_binding(&frame.binding)?;if self.closing||(frame.closing&&frame.effect.phase()==Phase::Empty&&frame.reservation.is_none()){return Err(ValueError::invariant("original text read is closing"))}if let Some(demand)=frame.effect.pending_demand(){return Ok(demand)}if frame.phase==3&&frame.effect.phase()==Phase::Empty{return Ok(Default::default())}if frame.phase==2&&frame.effect.phase()==Phase::Empty&&(frame.reservation.is_some()||(frame.position<frame.length.expect("validated text extent")&&!(frame.inline_mode==Some(true)&&frame.length.is_some_and(|length|length<=128))&&!self.bytes.has_reserved_slot())){return self.next_decoded_page_demand(&frame.reservation,frame.length)}let selected=if frame.effect.phase()!=Phase::Empty{frame.selected.ok_or_else(||ValueError::invariant("original text action is absent"))?}else if frame.binding.is_none(){PagedTextReadOperation::Bind}else if frame.phase==1{PagedTextReadOperation::Validate}else if frame.phase==2&&frame.position<frame.length.expect("validated text extent"){PagedTextReadOperation::Copy}else{PagedTextReadOperation::Complete};match selected{PagedTextReadOperation::Bind=>input.binding_demand(&frame.binding)?.ok_or_else(||ValueError::invariant("original text binding quote is already occupied")),_=>Ok(crate::RetirementDemand{copy_bytes:usize::from(selected==PagedTextReadOperation::Copy),depth:1,..Default::default()})}
    }
    /// 📥️ Advances the authenticated original text by one funded validation, page, or byte turn.
    fn read_original_step<S:TextReadSource+Sync+?Sized>(&mut self,frame:&mut PagedTextReadState,input:semio_framework_value_clone_source::RetainedCloneRef<'_,S>,control:&mut NativeDecodeControl<'_>,grant:RetainedCloneGrant)->crate::RetainedWorkOutcome<PagedTextReadStep,crate::native_decoding::NativeReceivingEffectFailure<ValueError>>{self.read_original_into(frame,input,control,grant,None)}
    fn read_original_inline_step<S:TextReadSource+Sync+?Sized>(&mut self,frame:&mut PagedTextReadState,input:semio_framework_value_clone_source::RetainedCloneRef<'_,S>,control:&mut NativeDecodeControl<'_>,grant:RetainedCloneGrant,inline:&mut InlineTextBuffer,paged_active:&mut bool)->crate::RetainedWorkOutcome<PagedTextReadStep,crate::native_decoding::NativeReceivingEffectFailure<ValueError>>{self.read_original_into(frame,input,control,grant,Some((inline,paged_active)))}
    fn read_original_into<S:TextReadSource+Sync+?Sized>(&mut self,frame:&mut PagedTextReadState,input:semio_framework_value_clone_source::RetainedCloneRef<'_,S>,control:&mut NativeDecodeControl<'_>,grant:RetainedCloneGrant,mut inline:Option<(&mut InlineTextBuffer,&mut bool)>)->crate::RetainedWorkOutcome<PagedTextReadStep,crate::native_decoding::NativeReceivingEffectFailure<ValueError>>{
        use crate::native_decoding::NativeReceivingEffectPhase as Phase;
        let inline_mode=inline.is_some();if frame.inline_mode.is_some_and(|mode|mode!=inline_mode){return crate::RetainedWorkOutcome{result:Err(ValueError::invariant("original decoder output mode changed").into()),work:0}}if frame.inline_mode.is_none(){if inline.as_ref().is_some_and(|(cell,active)|!cell.terminal_is_empty()||cell.complete||**active){return crate::RetainedWorkOutcome{result:Err(ValueError::invariant("original intrinsic output is occupied").into()),work:0}}frame.inline_mode=Some(inline_mode)}
        if ((frame.closing||frame.failed)&&frame.effect.phase()==Phase::Empty&&frame.reservation.is_none())||self.closing||(frame.binding.is_none()&&frame.phase==0&&frame.effect.phase()==Phase::Empty&&(self.bytes.allocated_bytes()!=0||self.complete)){return crate::RetainedWorkOutcome{result:Err(ValueError::invariant("original text read is closing or encoding").into()),work:0}}if let Err(error)=input.check_binding(&frame.binding){return crate::RetainedWorkOutcome{result:Err(error.into()),work:0}}if frame.phase==3&&frame.effect.phase()==Phase::Empty{return crate::RetainedWorkOutcome{result:Ok(PagedTextReadStep::Complete(Default::default())),work:0}}
        if frame.phase==2&&frame.effect.phase()==Phase::Empty&&(frame.reservation.is_some()||(frame.position<frame.length.expect("validated text extent")&&!(frame.inline_mode==Some(true)&&frame.length.is_some_and(|length|length<=128))&&!self.bytes.has_reserved_slot())){let turn=self.reserve_decoded_page(&mut frame.reservation,control,grant,frame.length);return crate::RetainedWorkOutcome{result:turn.result.map(|step|match step{PagedTextDecodeReservationStep::Pending=>PagedTextReadStep::Pending,PagedTextDecodeReservationStep::Denied=>PagedTextReadStep::Denied,PagedTextDecodeReservationStep::Reserved(progress)=>PagedTextReadStep::Progress(progress)}),work:turn.work}}
        if frame.effect.phase()==Phase::Empty{let selected=if frame.binding.is_none(){PagedTextReadOperation::Bind}else if frame.phase==1{PagedTextReadOperation::Validate}else if frame.phase==2&&frame.position<frame.length.expect("validated text extent"){PagedTextReadOperation::Copy}else{PagedTextReadOperation::Complete};frame.selected=Some(selected);let demand=match self.read_original_demand(frame,input){Ok(demand)=>demand,Err(error)=>return crate::RetainedWorkOutcome{result:Err(error.into()),work:0}};if grant.maximum_items==0||!crate::retained_clone_grant_admits(grant,demand){return crate::RetainedWorkOutcome{result:Ok(PagedTextReadStep::Denied),work:0}}if let Err(error)=frame.effect.quote(control,demand){return crate::RetainedWorkOutcome{result:Err(error.into()),work:0}}}
        let result=(||->Result<Option<crate::RetainedWorkOutcome<RetainedCloneStep,crate::native_decoding::NativeReceivingEffectFailure<ValueError>>>,crate::native_decoding::NativeReceivingEffectFailure<ValueError>>{
            if frame.effect.phase()==Phase::GrantStarted&&!frame.effect.recover_grant(control)?{return Ok(None)}
            if frame.effect.phase()==Phase::Granted{let maximum_work=if frame.selected==Some(PagedTextReadOperation::Bind){input.binding_work_demand(&frame.binding)?}else{1};match frame.effect.prepare_work(control,maximum_work){Ok(None)=>return Ok(None),Ok(Some(false))=>frame.effect.cancel_unstarted(control)?,Ok(Some(true))=>{let selected=frame.selected.expect("original text operation retained");let binding=&mut frame.binding;let read=&mut frame.read;let phase=&mut frame.phase;let position=&mut frame.position;let length=&mut frame.length;let bytes=&mut self.bytes;let complete=&mut self.complete;frame.effect.effect_unallocated_controlled(control,|_,effect|{let actual_grant=effect.grant();match selected{PagedTextReadOperation::Bind=>{let turn=input.bind(binding,effect);if matches!(&turn.result,Ok(Some(_))){*phase=1;}crate::RetainedWorkOutcome{result:turn.result.map(|progress|RetainedCloneStep::Progress(progress.unwrap_or_default())),work:turn.work}},PagedTextReadOperation::Validate|PagedTextReadOperation::Copy=>decode_original_byte(selected,input.get(),read,Some(effect),phase,position,length,bytes,&mut inline),PagedTextReadOperation::Complete=>decode_original_finish(input.get(),read,Some(effect),phase,length,complete,&mut inline)}})?},Err(refusal)=>{if let Err((error,refusal))=frame.effect.record_work_refusal(control,refusal){return Err(crate::native_decoding::NativeReceivingEffectFailure{child:None,producer_refusal:None,work_refusal:Some(refusal),receiving:error.into()})}frame.effect.cancel_unstarted(control)?}}}
            if frame.effect.phase()==Phase::EffectStarted&&(frame.read.reply_ready()||frame.recovered.is_some()){if frame.recovered.is_none(){let selected=frame.selected.expect("original text operation retained");frame.recovered=Some(match selected{PagedTextReadOperation::Validate|PagedTextReadOperation::Copy=>decode_original_byte(selected,input.get(),&mut frame.read,None,&mut frame.phase,&mut frame.position,&mut frame.length,&mut self.bytes,&mut inline),PagedTextReadOperation::Complete=>decode_original_finish(input.get(),&mut frame.read,None,&mut frame.phase,&frame.length,&mut self.complete,&mut inline),PagedTextReadOperation::Bind=>return Ok(None)})}let turn=frame.recovered.take().expect("original recorded child present");if let Err((error,turn))=frame.effect.resolve_unallocated_child(control,turn){frame.recovered=Some(turn);return Err(error.into())}}
            if frame.effect.phase()==Phase::EffectStarted{return Ok(None)}if frame.effect.phase()==Phase::EffectFinished{if let Some(work)=frame.effect.child_work(){if !frame.effect.work_is_settled(){if frame.effect.work_commit_is_pending(){frame.effect.retry_original_work(control)?;}else{frame.effect.settle_original_work(control)?;}}}frame.effect.receipt(control)?}if frame.effect.phase()==Phase::ReceiptStarted&&!frame.effect.recover_receipt(control)?{return Ok(None)}if frame.effect.phase()!=Phase::Settled{return Ok(None)}Ok(Some(frame.effect.take(control)?))
        })();match result{Ok(None)=>crate::RetainedWorkOutcome{result:Ok(PagedTextReadStep::Pending),work:if frame.effect.work_is_settled(){frame.effect.claim_child_work()}else{0}},Err(error)=>crate::RetainedWorkOutcome{result:Err(error),work:if frame.effect.work_is_settled(){frame.effect.claim_child_work()}else{0}},Ok(Some(turn))=>{frame.selected=None;let work=turn.work;if turn.result.is_err(){frame.failed=true}let result=turn.result.map(|step|match step{RetainedCloneStep::Complete(progress)=>PagedTextReadStep::Complete(progress),RetainedCloneStep::Progress(progress)if progress==Default::default()=>PagedTextReadStep::Denied,RetainedCloneStep::Progress(progress)=>PagedTextReadStep::Progress(progress)});crate::RetainedWorkOutcome{result,work}}}
    }
    /// 👓️ Exposes text only after complete UTF8 validation and before retirement starts.
    pub fn borrow(&self)->Result<TextReadSpan<'_,N>,ValueError>{if !self.complete||self.closing{return Err(ValueError::new(ValueRefusalKind::InvariantViolated,"paged text lacks a complete live UTF8 capability"));}Ok(TextReadSpan{owner:self})}

}
impl<const N:usize> PagedText<N>{
    fn close_retained(&mut self,effect:&mut crate::RetainedAllocationEffect<'_>)->crate::RetainedWorkOutcome<RetainedCloneStep,ValueError>{
        use crate::list::{PagedListReleaseOutcome,PagedListReleaseFailure};
        
        if self.terminal_is_empty(){return crate::RetainedWorkOutcome{result:Ok(RetainedCloneStep::Complete(Default::default())),work:0}}
        if !self.closing{let demand=crate::RetirementDemand{copy_bytes:std::mem::size_of::<bool>(),depth:1,..Default::default()};let remaining=match effect.remaining_work_units(){Ok(work)=>work,Err(error)=>return crate::RetainedWorkOutcome{result:Err(error),work:0}};if !crate::retained_clone_grant_admits(effect.grant(),demand)||remaining<1{return crate::RetainedWorkOutcome{result:Ok(RetainedCloneStep::Progress(Default::default())),work:0}}let before=effect.performed_work();let performed=effect.performed(1);let work=effect.performed_work()-before;return match performed{Ok(true)=>{self.closing=true;crate::RetainedWorkOutcome{result:Ok(RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()})),work}},Ok(false)=>crate::RetainedWorkOutcome{result:Err(ValueError::literal(ValueRefusalKind::WorkLimit,"paged text close exceeded its original work")),work},Err(error)=>crate::RetainedWorkOutcome{result:Err(error),work}}}
        if !self.bytes.is_empty(){let mut grant=effect.grant();grant.maximum_items=grant.maximum_items.min(1);let remaining=match effect.remaining_work_units(){Ok(work)=>work,Err(error)=>return crate::RetainedWorkOutcome{result:Err(error),work:0}};let mut child=match effect.reborrow(grant,remaining){Ok(child)=>child,Err(error)=>return crate::RetainedWorkOutcome{result:Err(error),work:0}};let turn=self.bytes.discard_plain_tail(&mut child);return crate::RetainedWorkOutcome{result:turn.result.map(RetainedCloneStep::Progress),work:turn.work}}
        let turn=self.bytes.release_empty_page(effect);let result=match turn.result{Ok(PagedListReleaseOutcome::Denied)=>Ok(RetainedCloneStep::Progress(Default::default())),Ok(PagedListReleaseOutcome::Ready(step))=>Ok(RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:usize::from(step.progressed),copied_bytes:step.placed_bytes,released_bytes:step.released_allocation_bytes,..Default::default()})),Err(PagedListReleaseFailure::Work(error))=>Err(error),Err(PagedListReleaseFailure::Release(failure))=>Err(error(failure))};crate::RetainedWorkOutcome{result,work:turn.work}
    }

}
impl<const N:usize> ErasedSnapshotRetirement for PagedText<N>{
 fn close_into<'reply>(&mut self,body:usize,effect:&mut crate::RetainedAllocationEffect<'_>,reply:crate::OriginalEffectReply<'reply,RetainedCloneStep,crate::OriginalRetirementFailure>)->Result<crate::OriginalEffectReplyComplete<'reply,RetainedCloneStep,crate::OriginalRetirementFailure>,ValueError>{let turn=self.close_retained(effect);Ok(reply.complete(turn.result.map_err(Into::into)))}
 fn recover_close_into<'reply>(&mut self,body:usize,_effect:&mut crate::RetainedAllocationEffect<'_>,reply:crate::OriginalEffectReply<'reply,RetainedCloneStep,crate::OriginalRetirementFailure>)->Result<crate::OriginalEffectReplyComplete<'reply,RetainedCloneStep,crate::OriginalRetirementFailure>,ValueError>{Ok(reply.pending())}

 fn next_computational_work(&self,body:usize)->Result<u64,ValueError>{self.next_demand(body)?;Ok(u64::from(!self.terminal_is_empty()))}
 fn next_demand(&self,body:usize)->Result<crate::RetirementDemand,ValueError>{if self.terminal_is_empty(){return Ok(Default::default())}if !self.closing{return Ok(crate::RetirementDemand{copy_bytes:std::mem::size_of::<bool>(),depth:1,..Default::default()})}if !self.bytes.is_empty(){return self.bytes.plain_tail_discard_demand(1,body).map(|d|d.physical).map_err(error)}Ok(crate::RetirementDemand{copy_bytes:self.bytes.next_release_copy_byte_demand().map_err(error)?,release_bytes:self.bytes.next_release_allocation_bytes().map_err(error)?,depth:self.bytes.next_release_depth_demand().map_err(error)?,..Default::default()})}
    fn close_step(&mut self,body:usize,effect:&mut crate::RetainedAllocationEffect<'_>)->semio_framework_value_retirement::OriginalRetirementPoll{let turn=self.close_retained(effect);crate::RetainedWorkPoll::Complete(crate::RetainedWorkOutcome{result:turn.result.map_err(Into::into),work:turn.work})}
    fn terminal_is_empty(&self)->bool{self.bytes.terminal_is_empty()}
    fn next_copy_byte_demand(&self)->Result<usize,ValueError>{self.next_demand(0).map(|d|d.copy_bytes)}
    fn next_capacity_byte_demand(&self,_:usize)->Result<usize,ValueError>{Ok(0)}
    fn next_release_byte_demand(&self)->Result<usize,ValueError>{self.next_demand(0).map(|d|d.release_bytes)}
    fn next_depth_demand(&self)->Result<usize,ValueError>{self.next_demand(0).map(|d|d.depth)}
}
#[doc(hidden)]pub struct PagedTextRetirement<const N:usize>{owner:PagedText<N>}
impl<const N:usize> crate::retirement::RetirementCursor for PagedTextRetirement<N>{
 fn close_into<'reply>(&mut self,body:usize,effect:&mut crate::RetainedAllocationEffect<'_>,reply:crate::OriginalEffectReply<'reply,crate::retirement::RetirementStep,crate::OriginalRetirementFailure>)->Result<crate::OriginalEffectReplyComplete<'reply,crate::retirement::RetirementStep,crate::OriginalRetirementFailure>,ValueError>{{let turn=self.owner.close_retained(effect);let work=turn.work;Ok(match turn.result{Err(error)=>reply.complete(Err(error.into())),Ok(RetainedCloneStep::Complete(progress))if progress==RetainedCloneProgress::default()=>reply.complete(Ok(crate::retirement::RetirementStep::Complete(work))),Ok(RetainedCloneStep::Progress(progress)|RetainedCloneStep::Complete(progress))=>reply.complete(Ok(crate::retirement::RetirementStep::Progress(progress,work)))})}}
 fn recover_close_into<'reply>(&mut self,body:usize,_effect:&mut crate::RetainedAllocationEffect<'_>,reply:crate::OriginalEffectReply<'reply,crate::retirement::RetirementStep,crate::OriginalRetirementFailure>)->Result<crate::OriginalEffectReplyComplete<'reply,crate::retirement::RetirementStep,crate::OriginalRetirementFailure>,ValueError>{Ok(reply.pending())}

 fn next_computational_work(&self,body:usize)->Result<u64,ValueError>{ErasedSnapshotRetirement::next_computational_work(&self.owner,body)}
 fn next_demand(&self,body:usize)->Result<crate::RetirementDemand,ValueError>{ErasedSnapshotRetirement::next_demand(&self.owner,body)}

    fn terminal_is_empty(&self)->bool{self.owner.terminal_is_empty()}
    fn next_work_byte_demand(&self)->Result<usize,ValueError>{self.owner.next_copy_byte_demand()}
    fn next_depth_demand(&self)->Result<usize,ValueError>{self.owner.next_depth_demand()}
    fn next_birth_bytes(&self,_:usize)->Option<usize>{Some(0)}
    fn next_close_byte_demand(&self)->Option<usize>{self.owner.next_release_byte_demand().ok()}
    fn terminal_release_bytes(&self)->Option<usize>{self.terminal_is_empty().then_some(size_of::<Self>())}
}
impl<const N:usize> crate::retirement::RetireOwned for PagedText<N>{
    type RetirementCursor=PagedTextRetirement<N>;
    fn retirement_ready(&self)->bool{true}
    fn retirement_seed(self)->Self::RetirementCursor{PagedTextRetirement{owner:self}}
    fn retirement_birth_bytes(&self)->Option<usize>{Some(size_of::<PagedTextRetirement<N>>())}
    fn controlled_retirement_supported()->bool{true}
}
impl<const N:usize> Drop for PagedText<N>{fn drop(&mut self){assert!(std::thread::panicking()||self.terminal_is_empty(),"paged semantic text retains actual physical allocations");}}

/// 👁️ Borrows validated original UTF8 storage without flattening its physical ownership.
#[derive(Clone,Copy)]
pub struct TextReadView<'a>{source:TextReadRepresentation<'a>}
#[derive(Clone,Copy)]
enum TextReadRepresentation<'a>{Contiguous(&'a str),Paged(&'a dyn TextReadSource),Chunked(&'a dyn TextChunks,usize),Native(&'a (dyn semio_framework_value_control_contract::Utf8Text+Sync)),Indexed(IndexedText<'a>)}
trait TextChunks {
    fn chunk(&self, ordinal:usize)->Option<&str>;
}
impl<const N:usize> TextChunks for PagedList<String,N> {
    fn chunk(&self, ordinal:usize)->Option<&str>{self.get(ordinal).map(String::as_str)}
}

/// 🧭️ Keeps the caller's position in variable-width UTF-8 chunks without borrowing or owning their backing.
#[derive(Default)]
pub struct TextReadCursor{source:Option<usize>,ordinal:usize,start:usize}
impl TextReadCursor{
    /// 📥️ Copies from at most one chunk. A pending step advances the frontier without copying bytes.
    pub fn copy_step(&mut self,text:TextReadView<'_>,offset:usize,output:&mut[u8])->Result<Poll<usize>,ValueError>{
        let remaining=text.len().checked_sub(offset).ok_or_else(||ValueError::invariant("text source offset exceeds its original extent"))?;
        let count=remaining.min(output.len());
        if count==0{return Ok(Poll::Ready(0))}
        match text.source{
            TextReadRepresentation::Contiguous(source)=>output[..count].copy_from_slice(&source.as_bytes()[offset..offset+count]),
            TextReadRepresentation::Indexed(source)=>{output[0]=source.byte_at(offset)?.ok_or_else(||ValueError::invariant("indexed text lost an original octet"))?;return Ok(Poll::Ready(1));},
            TextReadRepresentation::Paged(source)=>for(index,byte)in output[..count].iter_mut().enumerate(){*byte=source.byte_at(offset+index).ok_or_else(||ValueError::invariant("text source lost an original octet"))?;},
            TextReadRepresentation::Chunked(source,_)=>{
                let identity=source as *const dyn TextChunks as *const () as usize;
                if self.source!=Some(identity)||offset<self.start{*self=Self{source:Some(identity),ordinal:0,start:0};}
                let chunk=source.chunk(self.ordinal).ok_or_else(||ValueError::invariant("text source lost an original chunk"))?;
                let local=offset-self.start;
                if local>=chunk.len(){
                    self.ordinal+=1;
                    self.start+=chunk.len();
                    return Ok(Poll::Pending);
                }
                let count=count.min(chunk.len()-local);
                output[..count].copy_from_slice(&chunk.as_bytes()[local..local+count]);
                return Ok(Poll::Ready(count));
            }
            TextReadRepresentation::Native(source)=>{
                let identity=source as *const _ as *const () as usize;
                if self.source!=Some(identity)||offset<self.start{*self=Self{source:Some(identity),ordinal:0,start:0};}
                let chunk=source.text_chunk(self.ordinal).ok_or_else(||ValueError::invariant("text source lost an original chunk"))?;
                let local=offset-self.start;
                if local>=chunk.len(){
                    self.ordinal+=1;
                    self.start+=chunk.len();
                    return Ok(Poll::Pending);
                }
                let count=count.min(chunk.len()-local);
                output[..count].copy_from_slice(&chunk.as_bytes()[local..local+count]);
                return Ok(Poll::Ready(count));
            }
        }
        Ok(Poll::Ready(count))
    }

    /// 🔎️ Observes one byte or advances past a single earlier chunk.
    pub fn byte_step(&mut self,text:TextReadView<'_>,index:usize)->Result<Poll<Option<u8>>,ValueError>{
        if index>=text.len(){return Ok(Poll::Ready(None))}
        let mut output=[0];
        Ok(self.copy_step(text,index,&mut output)?.map(|_|Some(output[0])))
    }

    /// 🎟️ Copies one caller window and accounts for each source-chunk traversal separately.
    pub fn copy_controlled(&mut self,text:TextReadView<'_>,offset:usize,output:&mut[u8],control:&mut crate::NativeEncodeControl<'_>)->Result<usize,ValueError>{
        let mut copied=0;
        while copied<output.len(){
            control.checkpoint()?;
            if matches!(text.source,TextReadRepresentation::Chunked(_, _)|TextReadRepresentation::Native(_)|TextReadRepresentation::Indexed(_)){
                control.scoped_stage(|control|{control.begin_stage(1)?;control.step()})?;
            }
            match self.copy_step(text,offset+copied,&mut output[copied..])?{
                Poll::Ready(0)=>break,
                Poll::Ready(count)=>copied+=count,
                Poll::Pending=>{},
            }
        }
        Ok(copied)
    }
}
impl<'a> TextReadView<'a>{
    pub const fn from_str(source:&'a str)->Self{Self{source:TextReadRepresentation::Contiguous(source)}}
    /// 🔒️ Preserves the concrete constant-work indexed source proof.
    pub fn from_indexed(source:IndexedText<'a>)->Self{Self{source:TextReadRepresentation::Indexed(source)}}
    /// 🔎️ Returns the sealed source only when this view carries its proof.
    pub fn as_indexed(&self)->Option<IndexedText<'a>>{match self.source{TextReadRepresentation::Indexed(source)=>Some(source),_=>None}}
    /// 🧩️ Borrows the already validated chunks and byte length from their immutable owner.
    pub fn from_chunks<const N:usize>(source:&'a PagedList<String,N>,length:usize)->Self{Self{source:TextReadRepresentation::Chunked(source,length)}}
    /// 📄️ Borrows any native UTF-8 chunk owner without materializing its contents.
    pub fn from_native(source:&'a (dyn semio_framework_value_control_contract::Utf8Text+Sync))->Self{Self{source:TextReadRepresentation::Native(source)}}
    pub fn len(&self)->usize{match self.source{TextReadRepresentation::Contiguous(source)=>source.len(),TextReadRepresentation::Paged(source)=>source.byte_len(),TextReadRepresentation::Chunked(_,length)=>length,TextReadRepresentation::Native(source)=>source.text_bytes(),TextReadRepresentation::Indexed(source)=>source.len()}}
    /// 🪪️ Names the borrowed source without retaining or dereferencing it across turns.
    pub fn identity(&self)->TextReadIdentity{match self.source{TextReadRepresentation::Contiguous(source)=>(0,source.as_ptr() as usize,source.len(),0,0,0),TextReadRepresentation::Paged(source)=>(1,source as *const dyn TextReadSource as *const () as usize,source.byte_len(),0,0,0),TextReadRepresentation::Chunked(source,length)=>(2,source as *const dyn TextChunks as *const () as usize,length,0,0,0),TextReadRepresentation::Native(source)=>(3,source as *const _ as *const () as usize,source.text_bytes(),0,0,0),TextReadRepresentation::Indexed(source)=>source.view_identity()}}
    pub fn is_empty(&self)->bool{self.len()==0}
    pub fn byte_at(&self,index:usize)->Option<u8>{let mut cursor=TextReadCursor::default();loop{if let Poll::Ready(byte)=cursor.byte_step(*self,index).ok()?{return byte}}}
    /// 🪪️ Exposes a contiguous original only when its representation already provides it.
    pub fn contiguous(&self)->Option<&'a str>{match self.source{TextReadRepresentation::Contiguous(source)=>Some(source),_=>None}}
    /// 📥️ Copies a cold read window. Bounded callers retain a `TextReadCursor` to budget chunk traversal.
    pub fn copy_bytes(&self,offset:usize,output:&mut[u8])->Result<usize,ValueError>{
        let mut cursor=TextReadCursor::default();let mut copied=0;
        loop{
            match cursor.copy_step(*self,offset+copied,&mut output[copied..])?{
                Poll::Ready(0)=>return Ok(copied),
                Poll::Ready(count)=>copied+=count,
                Poll::Pending=>{},
            }
        }
    }
    /// 🔤️ Advances one validated Unicode scalar, including a scalar crossing an original page boundary.
    pub fn character_at(&self,position:&mut usize)->Result<char,ValueError>{character(self,position)}
}
impl std::fmt::Display for TextReadView<'_>{fn fmt(&self,formatter:&mut std::fmt::Formatter<'_>)->std::fmt::Result{
    if let TextReadRepresentation::Chunked(source,_)=self.source{
        for ordinal in 0..{let Some(chunk)=source.chunk(ordinal)else{break};formatter.write_str(chunk)?;}
        return Ok(())
    }
    if let TextReadRepresentation::Native(source)=self.source{
        for ordinal in 0..source.text_chunk_count(){formatter.write_str(source.text_chunk(ordinal).ok_or(std::fmt::Error)?)?;}
        return Ok(())
    }
    let mut position=0;while position<self.len(){let character=self.character_at(&mut position).map_err(|_|std::fmt::Error)?;let mut bytes=[0;4];formatter.write_str(character.encode_utf8(&mut bytes))?;}Ok(())
}}
impl TextReadSource for TextReadView<'_>{
    fn byte_len(&self)->usize{self.len()}
    fn byte_at(&self,index:usize)->Option<u8>{self.byte_at(index)}
    fn read_recorded(&self,mut reply:TextSourceByteReply<'_,'_>)->TextSourceByteComplete{
        match self.source{
            TextReadRepresentation::Contiguous(source)=>{let value=source.as_bytes().get(reply.index()).copied();reply.complete(Ok(value),1)},
            TextReadRepresentation::Paged(source)=>source.read_recorded(reply),
            TextReadRepresentation::Indexed(source)=>{match reply.performed(1){Ok(true)=>{},Ok(false)=>return reply.complete(Err(ValueError::literal(ValueRefusalKind::WorkLimit,"indexed text byte exceeded original Work")),0),Err(error)=>return reply.complete(Err(error),0)}let value=source.byte_at(reply.index());reply.complete(value,1)},
            TextReadRepresentation::Chunked(_,_)|TextReadRepresentation::Native(_)=>{
                let mut cursor=TextReadCursor::default();let mut work=0;
                loop{
                    work+=1;
                    match reply.performed(1){
                        Ok(true)=>{},
                        Ok(false)=>return reply.complete(Err(ValueError::literal(ValueRefusalKind::WorkLimit,"text chunk traversal exceeded original Work")),work),
                        Err(error)=>return reply.complete(Err(error),work),
                    }
                    match cursor.byte_step(*self,reply.index()){
                        Ok(Poll::Pending)=>{},
                        Ok(Poll::Ready(byte))=>return reply.complete(Ok(byte),work),
                        Err(error)=>return reply.complete(Err(error),work),
                    }
                }
            }
        }
    }
    fn finish_recorded(&self,mut reply:TextSourceFinishReply<'_,'_>)->TextSourceFinishComplete{match self.source{TextReadRepresentation::Paged(source)=>source.finish_recorded(reply),TextReadRepresentation::Indexed(_)=>match reply.performed(1){Ok(true)=>reply.complete(Ok(()),1),Ok(false)=>reply.complete(Err(ValueError::literal(ValueRefusalKind::WorkLimit,"indexed text finish exceeded original Work")),0),Err(error)=>reply.complete(Err(error),0)},_=>reply.complete(Ok(()),1)}}
}
impl<const N:usize> TextReadSource for PagedText<N>{fn byte_len(&self)->usize{self.byte_len()}fn byte_at(&self,index:usize)->Option<u8>{self.bytes.get(index).copied()}}
impl<const N:usize> PagedText<N>{
    /// 🌱️ Captures the actual validated paged owner directly; partial and retiring owners refuse access.
    pub fn read_view(&self)->Result<TextReadView<'_>,ValueError>{let _=self.borrow()?;Ok(TextReadView{source:TextReadRepresentation::Paged(self)})}
}

/// 🌊️ A complete text borrow streams validated bytes and Unicode scalars without flattening.
pub struct TextReadSpan<'a,const N:usize>{owner:&'a PagedText<N>}
impl<const N:usize> TextReadSpan<'_,N>{
    pub fn byte_len(&self)->usize{self.owner.byte_len()}
    pub fn byte_at(&self,index:usize)->Option<u8>{self.owner.bytes.get(index).copied()}
    pub fn bytes(&self)->impl Iterator<Item=u8>+'_ {self.owner.bytes.iter().copied()}
    pub fn chars(&self)->TextChars<'_,N>{TextChars{source:self,position:0}}
}
impl<const N:usize> TextReadSource for TextReadSpan<'_,N>{fn byte_len(&self)->usize{self.byte_len()}fn byte_at(&self,index:usize)->Option<u8>{self.byte_at(index)}}
pub struct TextChars<'a,const N:usize>{source:&'a TextReadSpan<'a,N>,position:usize}
impl<const N:usize> Iterator for TextChars<'_,N>{type Item=char;fn next(&mut self)->Option<char>{if self.position==self.source.byte_len(){None}else{Some(character(&self.source,&mut self.position).expect("validated original paged UTF8"))}}}

/// 🧩️ A finite intrinsic semantic cell retains short and partially transitioned text without heap backing.
pub struct InlineTextBuffer{bytes:[u8;128],length:usize,complete:bool}
impl InlineTextBuffer{
    pub const fn empty()->Self{Self{bytes:[0;128],length:0,complete:false}}
    pub fn as_bytes(&self)->&[u8]{&self.bytes[..self.length]}
    pub fn borrow(&self)->Result<&str,ValueError>{if !self.complete{return Err(ValueError::new(ValueRefusalKind::InvariantViolated,"intrinsic text lacks a complete live UTF8 capability"))}std::str::from_utf8(self.as_bytes()).map_err(|_|ValueError::new(ValueRefusalKind::InvariantViolated,"complete intrinsic UTF8 changed"))}
    pub fn close_one(&mut self,maximum_items:usize)->bool{if maximum_items==0||self.length==0{return false}self.length=0;self.complete=false;true}
    pub fn terminal_is_empty(&self)->bool{self.length==0}

}
#[cfg(test)]
#[path="🧪️tests/close-work.rs"]
mod close_work_tests;
