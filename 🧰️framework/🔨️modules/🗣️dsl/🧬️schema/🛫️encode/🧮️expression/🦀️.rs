//! 🧮️ Canonical expression bytes retain only paged traversal metadata and borrow the original AST each turn.
use super::super::{ExprValue,ExprOp};
use semio_framework_value::{ValueError, ValueRefusalKind, RetainedAllocationEffect, RetainedCloneGrant, RetainedCloneProgress, RetainedWorkOutcome, RetirementDemand};
use semio_framework_value_persistent::list::{PagedListReleaseFailure,PagedListReleaseOutcome,PagedListReservationFailure,PagedListReservationOutcome};
use semio_framework_value_paged_text::paged_text::TextReadView;
use semio_framework_value_persistent::list::PagedList;
/// 🌿️ One original node lends its scalar, name and child count without constructing a formula mirror.
#[derive(Clone,Copy)]
pub enum BorrowedExpressionView<'a>{Number(f64),Name(TextReadView<'a>),Negate,Binary(ExprOp),Call(TextReadView<'a>,usize)}
/// 🧭️ Ordinal paths preserve the original expression ownership between bounded turns.
pub trait BorrowedExpressionSource{fn expression_view(&self,path:&[usize])->Result<BorrowedExpressionView<'_>,ValueError>;fn expression_identity(&self)->usize{self as*const Self as*const()as usize}}
impl BorrowedExpressionSource for ExprValue{fn expression_view(&self,path:&[usize])->Result<BorrowedExpressionView<'_>,ValueError>{let mut node=self;for ordinal in path{node=match(node,*ordinal){(Self::Neg(child),0)=>child,(Self::Binary(_,left,_),0)=>left,(Self::Binary(_,_,right),1)=>right,(Self::Call(_,children),index)=>children.get(index).ok_or_else(invalid)?,_=>return Err(invalid())};}Ok(match node{Self::Num(value)=>BorrowedExpressionView::Number(*value),Self::Var(name)=>BorrowedExpressionView::Name(TextReadView::from_str(name)),Self::Neg(_)=>BorrowedExpressionView::Negate,Self::Binary(op,_,_)=>BorrowedExpressionView::Binary(*op),Self::Call(name,children)=>BorrowedExpressionView::Call(TextReadView::from_str(name),children.len())})}}
fn invalid()->ValueError{ValueError::literal(ValueRefusalKind::InvariantViolated,"original expression traversal changed")}
fn paged(error:semio_framework_value_persistent::list::PagedListError)->ValueError{ValueError::literal(ValueRefusalKind::OwnershipLimit,error.reason)}
/// ⛽️ Records one pure transition on the surrounding effect; false means no work remains and nothing moved.
fn pure(effect:&mut RetainedAllocationEffect<'_>)->Result<bool,ValueError>{if effect.remaining_work_units()?==0{return Ok(false)}if effect.performed(1)?{Ok(true)}else{Err(ValueError::literal(ValueRefusalKind::WorkLimit,"original expression transition exceeded its work"))}}
#[derive(Clone,Copy,Default)]
#[doc(hidden)]pub struct Frame{phase:u8,minimum:u8,bracket:bool,quoted:bool,ordinal:usize,offset:usize,index:usize}
semio_framework_value::artifact_retire_leaf!(Frame);
/// 🎟️ One admitted source, traversal or output event keeps its original physical receipt.
#[derive(Default)]
pub struct RetainedExpressionStep{pub progress:RetainedCloneProgress,pub written_bytes:usize,pub complete:bool}
/// 🪜️ Fixed canonical traversal capacity has no expression-sized text or AST backing.
pub struct RetainedExpressionCursor{frames:PagedList<Frame,64>,phase:u8,reset:usize,depth:usize,identity:Option<usize>,maximum_depth:usize,pending:[u8;8],pending_length:usize,pending_offset:usize}
impl Default for RetainedExpressionCursor{fn default()->Self{Self{frames:PagedList::empty(),phase:0,reset:0,depth:0,identity:None,maximum_depth:63,pending:[0;8],pending_length:0,pending_offset:0}}}
impl RetainedExpressionCursor{
 pub fn set_maximum_depth(&mut self,maximum:usize){self.maximum_depth=maximum.min(63);}
 pub fn restart(&mut self){self.phase=if self.frames.len()==64{1}else{0};self.reset=0;self.depth=0;self.identity=None;self.pending_length=0;self.pending_offset=0;}
 pub fn is_complete(&self)->bool{self.phase==3&&self.pending_offset==self.pending_length}
 pub fn terminal_is_empty(&self)->bool{self.phase==5&&self.frames.terminal_is_empty()}
 /// ⏱️ Quotes the next expression step including a paged reservation when needed.
 pub fn next_work_demand(&self)->Result<u64,ValueError>{if self.phase==0&&!self.frames.has_reserved_slot(){self.frames.reserve_one_work_demand().map_err(paged)}else{Ok(1)}}
 pub fn next_capacity_byte_demand(&self)->Result<usize,ValueError>{if self.phase==0&&!self.frames.has_reserved_slot(){self.frames.next_allocation_bytes().map_err(paged)}else{Ok(0)}}
 pub fn next_copy_byte_demand(&self)->Result<usize,ValueError>{if self.phase==0&&!self.frames.has_reserved_slot(){return self.frames.next_reserve_copy_byte_demand().map_err(paged);}if self.phase<2{return Ok(size_of::<Frame>());}if self.pending_offset<self.pending_length{return Ok(1);}if self.phase==3{return Ok(0);}let payload=match self.frames[self.depth].phase{2=>384,3=>64,_=>8};Ok(self.depth*size_of::<usize>()+size_of::<Frame>()+payload)}
 pub fn next_depth_demand(&self)->Result<usize,ValueError>{if self.phase==0&&!self.frames.has_reserved_slot(){self.frames.next_reserve_depth_demand().map(|depth|depth+1).map_err(paged)}else{Ok((self.depth+2).max(self.frames.next_pop_depth_demand().map_err(paged)?+1))}}
 fn push(&mut self,ordinal:usize,minimum:u8)->Result<(),ValueError>{if self.depth+1>self.maximum_depth{return Err(ValueError::literal(ValueRefusalKind::DepthLimit,"original expression exceeds caller source depth"));}self.depth+=1;self.frames[self.depth]=Frame{ordinal,minimum,..Default::default()};Ok(())}
 fn finish(&mut self){if self.depth==0{self.phase=3;}else{self.depth-=1;}}
 fn queue(&mut self,bytes:&[u8]){self.pending[..bytes.len()].copy_from_slice(bytes);self.pending_length=bytes.len();self.pending_offset=0;}
 pub fn advance(&mut self,source:&dyn BorrowedExpressionSource,output:&mut[u8],effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<RetainedExpressionStep>{let mut work=0;let result=self.advance_inner(source,output,effect,&mut work);RetainedWorkOutcome{result,work}}
 fn advance_inner(&mut self,source:&dyn BorrowedExpressionSource,output:&mut[u8],effect:&mut RetainedAllocationEffect<'_>,work:&mut u128)->Result<RetainedExpressionStep,ValueError>{let grant=effect.grant();
  if self.phase>=4{return Err(invalid());}if self.is_complete(){return Ok(RetainedExpressionStep{complete:true,..Default::default()});}if self.identity.is_some_and(|identity|identity!=source.expression_identity()){return Err(invalid());}
  let capacity=self.next_capacity_byte_demand()?;let copy=self.next_copy_byte_demand()?;if grant.maximum_items==0||grant.maximum_copy_bytes<copy||grant.maximum_capacity_bytes<capacity||grant.maximum_depth<self.next_depth_demand()?||output.is_empty(){return Ok(Default::default());}
  self.identity=Some(source.expression_identity());let mut progress=RetainedCloneProgress{copied_items:1,..Default::default()};let mut byte=None;
  if self.phase==0&&!self.frames.has_reserved_slot(){let mut child=effect.nested(RetainedCloneGrant{maximum_depth:grant.maximum_depth-1,..grant});let turn=self.frames.reserve_one_funded(&mut child);*work=turn.work;return match turn.result{Ok(PagedListReservationOutcome::Ready(progress))=>Ok(RetainedExpressionStep{progress,..Default::default()}),Ok(PagedListReservationOutcome::Denied)=>Ok(Default::default()),Err(PagedListReservationFailure::Work(error))=>Err(error),Err(PagedListReservationFailure::Allocation{error,copied_bytes})=>Err(paged(error.refusal()).with_retained_progress(RetainedCloneProgress{retained_capacity_bytes:error.allocated_bytes,copied_bytes,..Default::default()}))};}
  if !pure(effect)?{return Ok(Default::default())}*work=1;
  if self.pending_offset<self.pending_length{output[0]=self.pending[self.pending_offset];self.pending_offset+=1;return Ok(RetainedExpressionStep{progress:RetainedCloneProgress{copied_items:1,copied_bytes:1,..Default::default()},written_bytes:1,complete:self.is_complete()});}
  if self.phase==0{self.frames.push_reserved(Frame::default()).map_err(|_|invalid())?;if self.frames.len()==64{self.phase=2;}progress.copied_bytes=size_of::<Frame>();return Ok(RetainedExpressionStep{progress,..Default::default()});}
  if self.phase==1{self.frames[self.reset]=Frame::default();self.reset+=1;if self.reset==64{self.phase=2;}progress.copied_bytes=size_of::<Frame>();return Ok(RetainedExpressionStep{progress,..Default::default()});}
  let mut path=[0;64];for index in 0..self.depth{path[index]=self.frames[index+1].ordinal;}let frame=self.frames[self.depth];progress.copied_bytes=self.depth*size_of::<usize>()+size_of::<Frame>();let result=(||->Result<RetainedExpressionStep,ValueError>{let view=source.expression_view(&path[..self.depth])?;let precedence=match view{BorrowedExpressionView::Number(value)if value.is_sign_negative()&&!value.is_nan()=>3,BorrowedExpressionView::Negate=>3,BorrowedExpressionView::Binary(ExprOp::Add|ExprOp::Sub)=>1,BorrowedExpressionView::Binary(_)=>2,_=>255};
  match frame.phase{
   0=>{self.frames[self.depth].bracket=precedence<frame.minimum;self.frames[self.depth].phase=1;if precedence<frame.minimum{byte=Some(b'(');}},
   1=>{self.frames[self.depth].phase=match view{BorrowedExpressionView::Number(_)=>2,BorrowedExpressionView::Name(_)|BorrowedExpressionView::Call(_,_)=>3,BorrowedExpressionView::Negate=>{byte=Some(b'-');8},BorrowedExpressionView::Binary(_)=>10};},
   2=>{let BorrowedExpressionView::Number(value)=view else{return Err(invalid());};let mut scalar=[0;384];let length=semio_framework_dsl::format_f64_into(value,&mut scalar).map_err(|_|invalid())?;progress.copied_bytes+=length;if frame.offset<length{byte=Some(scalar[frame.offset]);self.frames[self.depth].offset+=1;}else{self.frames[self.depth].phase=20;}},
   3=>{let name=match view{BorrowedExpressionView::Name(name)|BorrowedExpressionView::Call(name,_)=>name,_=>return Err(invalid())};if frame.offset<name.len(){let mut scalar=[0;4];let first=name.byte_at(frame.offset).ok_or_else(invalid)?;let length=if first<128{1}else if first<224{2}else if first<240{3}else{4};name.copy_bytes(frame.offset,&mut scalar[..length])?;let character=std::str::from_utf8(&scalar[..length]).map_err(|_|invalid())?.chars().next().ok_or_else(invalid)?;progress.copied_bytes+=length;if !semio_framework_dsl::identifier_character(character,frame.offset==0)||character=='-'&&name.byte_at(frame.offset+1)==Some(b'-'){self.frames[self.depth].quoted=true;}self.frames[self.depth].offset+=length;}else{let mut prefix=[0;64];let length=name.len().min(prefix.len());name.copy_bytes(0,&mut prefix[..length])?;progress.copied_bytes+=length;self.frames[self.depth].quoted|=name.is_empty()||semio_framework_dsl::identifier_reserved_prefix(&prefix[..length],name.len());self.frames[self.depth].offset=0;self.frames[self.depth].phase=4;}},
   4=>{self.frames[self.depth].phase=5;if frame.quoted{byte=Some(b'"');}},
   5=>{let name=match view{BorrowedExpressionView::Name(name)|BorrowedExpressionView::Call(name,_)=>name,_=>return Err(invalid())};if frame.offset==name.len(){self.frames[self.depth].phase=6;}else{let value=name.byte_at(frame.offset).ok_or_else(invalid)?;self.frames[self.depth].offset+=1;progress.copied_bytes+=1;if frame.quoted{match value{b'\\'=>self.queue(b"\\\\"),b'"'=>self.queue(b"\\\""),b'\n'=>self.queue(b"\\n"),b'\r'=>self.queue(b"\\r"),b'\t'=>self.queue(b"\\t"),0..=31=>{let hex=b"0123456789abcdef";let mut escaped=[b'\\',b'u',b'{',0,0,b'}',0,0];let length=if value<16{escaped[3]=hex[value as usize];escaped[4]=b'}';5}else{escaped[3]=hex[(value/16)as usize];escaped[4]=hex[(value%16)as usize];6};self.queue(&escaped[..length]);},_=>byte=Some(value)}}else{byte=Some(value)}}},
   6=>{self.frames[self.depth].phase=7;if frame.quoted{byte=Some(b'"');}},
   7=>{if matches!(view,BorrowedExpressionView::Call(..)){byte=Some(b'(');self.frames[self.depth].phase=11;}else{self.frames[self.depth].phase=20;}},
   8=>{self.frames[self.depth].phase=20;self.push(0,4)?;},
   10=>{self.frames[self.depth].phase=12;self.push(0,precedence)?;},
   12=>{let BorrowedExpressionView::Binary(op)=view else{return Err(invalid());};self.queue(&[b' ',match op{ExprOp::Add=>b'+',ExprOp::Sub=>b'-',ExprOp::Mul=>b'*',ExprOp::Div=>b'/'},b' ']);self.frames[self.depth].phase=13;},
   13=>{self.frames[self.depth].phase=20;self.push(1,precedence+1)?;},
   11=>{let BorrowedExpressionView::Call(_,length)=view else{return Err(invalid());};if frame.index==length{byte=Some(b')');self.frames[self.depth].phase=20;}else if frame.index!=0{self.queue(b", ");self.frames[self.depth].phase=14;}else{self.frames[self.depth].index+=1;self.push(0,0)?;}},
   14=>{self.frames[self.depth].phase=11;self.frames[self.depth].index+=1;self.push(frame.index,0)?;},
   20=>{if frame.bracket{byte=Some(b')');self.frames[self.depth].phase=21;}else{self.finish();}},21=>self.finish(),_=>return Err(invalid())
  }
  if let Some(byte)=byte{output[0]=byte;progress.copied_bytes+=1;}Ok(RetainedExpressionStep{progress,written_bytes:usize::from(byte.is_some()),complete:self.is_complete()})})();result.map_err(|reason|{let receipt=progress.checked_add(reason.retained_progress()).expect("bounded expression refusal receipt");reason.with_retained_progress(receipt)})
 }
 pub fn retirement_demands(&self)->Result<RetirementDemand,ValueError>{if self.frames.terminal_is_empty(){return Ok(RetirementDemand{depth:1,..Default::default()});}Ok(RetirementDemand{copy_bytes:if self.frames.is_empty(){self.frames.next_release_copy_byte_demand().map_err(paged)?}else{size_of::<Frame>()},release_bytes:if self.frames.is_empty(){self.frames.next_release_allocation_bytes().map_err(paged)?}else{0},depth:if self.frames.is_empty(){self.frames.next_release_depth_demand().map_err(paged)?}else{self.frames.next_pop_depth_demand().map_err(paged)?}+1,..Default::default()})}
 pub fn close(&mut self,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<RetainedExpressionStep>{let mut work=0;let result=self.close_inner(effect,&mut work);RetainedWorkOutcome{result,work}}
 fn close_inner(&mut self,effect:&mut RetainedAllocationEffect<'_>,work:&mut u128)->Result<RetainedExpressionStep,ValueError>{
  if self.terminal_is_empty(){return Ok(RetainedExpressionStep{complete:true,..Default::default()});}
  let grant=effect.grant();let demand=self.retirement_demands()?;if grant.maximum_items==0||grant.maximum_copy_bytes<demand.copy_bytes||grant.maximum_release_bytes<demand.release_bytes||grant.maximum_depth<demand.depth{return Ok(Default::default());}
  let mut released=0;
  if self.frames.is_empty()&&!self.frames.terminal_is_empty(){let turn=self.frames.release_empty_page(effect);*work=turn.work;match turn.result{Ok(PagedListReleaseOutcome::Ready(step))=>released=step.released_allocation_bytes,Ok(PagedListReleaseOutcome::Denied)=>return Ok(Default::default()),Err(PagedListReleaseFailure::Work(error))=>return Err(error),Err(PagedListReleaseFailure::Release(error))=>return Err(paged(error))}self.phase=4;}
  else{if !pure(effect)?{return Ok(Default::default())}*work=1;self.phase=4;if self.frames.pop().is_none(){self.phase=5;self.identity=None;}}
  Ok(RetainedExpressionStep{progress:RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,released_bytes:released,..Default::default()},complete:self.terminal_is_empty(),written_bytes:0})
 }
}
impl Drop for RetainedExpressionCursor{fn drop(&mut self){assert!(std::thread::panicking()||(self.frames.terminal_is_empty()),"original expression backing requires funded terminal retirement");}}
/// ♻️ Physical retirement hands the paged traversal frames to their controlled owner.
impl semio_framework_value::retirement::RetireOwned for RetainedExpressionCursor{
 type RetirementCursor=<PagedList<Frame,64> as semio_framework_value::retirement::RetireOwned>::RetirementCursor;
 fn retirement_seed(self)->Self::RetirementCursor{let owner=std::mem::ManuallyDrop::new(self);let frames=unsafe{std::ptr::read(&owner.frames)};semio_framework_value::retirement::RetireOwned::retirement_seed(frames)}
 fn retirement_birth_bytes(&self)->Option<usize>{semio_framework_value::retirement::RetireOwned::retirement_birth_bytes(&self.frames)}
 fn controlled_retirement_supported()->bool{true}
}
