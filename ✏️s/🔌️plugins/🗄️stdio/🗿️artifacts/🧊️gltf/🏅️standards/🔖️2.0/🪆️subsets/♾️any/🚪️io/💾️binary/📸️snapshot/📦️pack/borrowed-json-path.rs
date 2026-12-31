//! 🪜️ Original-source JSON child aliases retained one funded path step at a time.
use super::json_index::child_projection;
use crate::standards::v2_0::subsets::any::schema::snapshot::GltfJson;
use semio_framework_value::{PagedList,PagedListReservationFailure,PagedListReservationOutcome,PagedListReleaseFailure,PagedListReleaseOutcome,RetainedAllocationEffect,RetainedCloneProgress,RetainedCloneRef,RetainedWorkPoll,RetirementDemand,ValueError,retained_clone::{OriginalEffectReply,RetainedOwnedProjectionAdmission,retained_clone_grant_admits}};
use std::mem::size_of;

type Identity=(u64,usize,usize,usize);
const SOURCE_WORK:u64=5;
struct Entry{index:usize,child:RetainedOwnedProjectionAdmission<GltfJson>}
/// 🪢️ Holds the original aliases of one selected path until their funded reverse closure.
struct JsonAliasPath{source:Option<Identity>,entries:PagedList<Entry,{usize::MAX}>,pending:Option<Entry>,retreating:bool,closing:bool}
fn fixed(bytes:usize)->RetirementDemand{RetirementDemand{copy_bytes:bytes,depth:1,..Default::default()}}
fn invalid()->ValueError{ValueError::invariant("JSON alias path source, selection or phase differs")}
fn progressed(bytes:usize)->RetainedCloneProgress{RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()}}
impl JsonAliasPath{
 fn new()->Self{Self{source:None,entries:PagedList::new(),pending:None,retreating:false,closing:false}}
 fn terminal(&self)->bool{self.closing&&self.source.is_none()&&self.pending.is_none()&&self.entries.terminal_is_empty()}
 fn check(&self,source:RetainedCloneRef<'_,GltfJson>)->Result<(),ValueError>{if self.source.is_some_and(|id|id!=source.reference_identity()){Err(invalid())}else{Ok(())}}
 fn lookup_work(&self)->Result<u64,ValueError>{if self.entries.is_empty(){Ok(0)}else{self.entries.get_source_work_demand(self.entries.len()-1).map_err(ValueError::from)}}
 fn lookup_depth(&self)->Result<usize,ValueError>{if self.entries.is_empty(){Ok(1)}else{Ok(self.entries.next_get_depth_demand(self.entries.len()-1).map_err(ValueError::from)?.max(1))}}
 fn parent<'a>(&'a self,source:RetainedCloneRef<'a,GltfJson>,effect:&mut RetainedAllocationEffect<'_>)->Result<RetainedCloneRef<'a,GltfJson>,ValueError>{
  if self.entries.is_empty(){return Ok(source)}
  let work=self.lookup_work()?;let turn=self.entries.get_source_step(self.entries.len()-1,work);let entry=turn.result.map_err(ValueError::from)?.ok_or_else(invalid)?;if !effect.performed(u64::try_from(turn.work).map_err(|_|invalid())?)?{return Err(invalid())}entry.child.borrow()
 }
 fn advance_demand(&self,source:RetainedCloneRef<'_,GltfJson>,index:usize)->Result<(RetirementDemand,u64),ValueError>{
  if self.closing||self.retreating{return Err(invalid())}self.check(source)?;
  if self.source.is_none(){return Ok((fixed(size_of::<Option<Identity>>()),1))}
  if let Some(entry)=&self.pending{
   if entry.index!=index{return Err(invalid())}
   if entry.child.terminal_is_empty(){let child=child_projection(index);let mut demand=child.demand(source,&entry.child)?;demand.depth=demand.depth.max(self.lookup_depth()?);let work=child.work_demand(source,&entry.child)?.checked_add(self.lookup_work()?).and_then(|n|n.checked_add(SOURCE_WORK)).ok_or_else(invalid)?;return Ok((demand,work))}
   entry.child.borrow()?;return Ok((self.entries.push_reserved_source_demand().map_err(ValueError::from)?,SOURCE_WORK+self.entries.push_reserved_source_work_demand().map_err(ValueError::from)?))
  }
  if !self.entries.has_reserved_slot(){return Ok((RetirementDemand{copy_bytes:self.entries.next_reserve_copy_byte_demand().map_err(ValueError::from)?,capacity_bytes:self.entries.next_allocation_bytes().map_err(ValueError::from)?,depth:self.entries.next_reserve_depth_demand().map_err(ValueError::from)?,..Default::default()},SOURCE_WORK+self.entries.reserve_one_work_demand().map_err(ValueError::from)?))}
  Ok((fixed(size_of::<Option<Entry>>()),SOURCE_WORK+1))
 }
 fn advance(&mut self,source:RetainedCloneRef<'_,GltfJson>,index:usize,effect:&mut RetainedAllocationEffect<'_>)->Result<RetainedCloneProgress,ValueError>{
  let(d,work)=self.advance_demand(source,index)?;if !retained_clone_grant_admits(effect.grant(),d)||effect.remaining_work_units()?<work{return Ok(Default::default())}if !effect.performed(if self.source.is_some(){SOURCE_WORK}else{1})?{return Err(invalid())}
  if self.source.is_none(){self.source=Some(source.reference_identity());return Ok(progressed(d.copy_bytes))}
  if self.pending.is_none(){
   if !self.entries.has_reserved_slot(){let turn=self.entries.reserve_one_funded(effect);return match turn.result{Ok(PagedListReservationOutcome::Denied)=>Ok(Default::default()),Ok(PagedListReservationOutcome::Ready(p))=>Ok(p),Err(PagedListReservationFailure::Work(e))=>Err(e),Err(PagedListReservationFailure::Allocation{error,copied_bytes})=>Err(ValueError::from(error.refusal()).with_retained_progress(RetainedCloneProgress{copied_items:usize::from(copied_bytes!=0||error.allocated_bytes!=0),copied_bytes,retained_capacity_bytes:error.allocated_bytes,..Default::default()}))}}
   if !effect.performed(1)?{return Err(invalid())}self.pending=Some(Entry{index,child:RetainedOwnedProjectionAdmission::default()});return Ok(progressed(d.copy_bytes))
  }
  if self.pending.as_ref().is_some_and(|entry|entry.child.terminal_is_empty()){
   let parent=if self.entries.is_empty(){source}else{let q=self.lookup_work()?;let turn=self.entries.get_source_step(self.entries.len()-1,q);let entry=turn.result.map_err(ValueError::from)?.ok_or_else(invalid)?;if !effect.performed(u64::try_from(turn.work).map_err(|_|invalid())?)?{return Err(invalid())}entry.child.borrow()?};
   let mut reply=None;let pending=self.pending.as_mut().ok_or_else(invalid)?;drop(child_projection(index).admit_into(parent,&mut pending.child,effect,OriginalEffectReply::borrow(&mut reply)?)?);return reply.ok_or_else(invalid)?.map(|step|step.progress())
  }
  self.entries.push_reserved_effect(&mut self.pending,effect).result.map(|step|step.progress())
 }
 fn retreat_demand(&self,source:RetainedCloneRef<'_,GltfJson>)->Result<(RetirementDemand,u64),ValueError>{
  if self.closing||self.source.is_none(){return Err(invalid())}self.check(source)?;
  if self.retreating{let entry=self.pending.as_ref().ok_or_else(invalid)?;if !entry.child.terminal_is_empty(){return Ok((entry.child.close_demand(4096)?,SOURCE_WORK+entry.child.close_work_demand(4096)?))}return Ok((fixed(size_of::<Option<Entry>>()+size_of::<bool>()),SOURCE_WORK+1))}
  if self.pending.is_some()||self.entries.is_empty(){return Err(invalid())}
  let mut demand=self.entries.pop_source_demand().map_err(ValueError::from)?;demand.copy_bytes=demand.copy_bytes.checked_add(size_of::<bool>()).ok_or_else(invalid)?;Ok((demand,SOURCE_WORK+self.entries.pop_source_work_demand().map_err(ValueError::from)?+1))
 }
 fn retreat(&mut self,source:RetainedCloneRef<'_,GltfJson>,effect:&mut RetainedAllocationEffect<'_>)->Result<RetainedCloneProgress,ValueError>{
  let(d,work)=self.retreat_demand(source)?;if !retained_clone_grant_admits(effect.grant(),d)||effect.remaining_work_units()?<work{return Ok(Default::default())}if !effect.performed(SOURCE_WORK)?{return Err(invalid())}
  if !self.retreating{let mut progress=self.entries.pop_source_step(&mut self.pending,effect).result?.progress();if !effect.performed(1)?{return Err(invalid())}self.retreating=true;progress.copied_bytes+=size_of::<bool>();return Ok(progress)}
  let entry=self.pending.as_mut().ok_or_else(invalid)?;if !entry.child.terminal_is_empty(){return match entry.child.close_step(4096,effect){RetainedWorkPoll::Complete(turn)=>turn.result.map(|step|step.progress()).map_err(|error|error.into_value_error()),RetainedWorkPoll::Pending{..}=>Err(invalid())}}
  if !effect.performed(1)?{return Err(invalid())}self.pending=None;self.retreating=false;Ok(progressed(d.copy_bytes))
 }
 fn read_demand(&self,source:RetainedCloneRef<'_,GltfJson>)->Result<(RetirementDemand,u64),ValueError>{if self.closing||self.retreating||self.source.is_none()||self.pending.is_some(){return Err(invalid())}self.check(source)?;Ok((RetirementDemand{depth:self.lookup_depth()?,..fixed(0)},self.lookup_work()?.checked_add(SOURCE_WORK).ok_or_else(invalid)?))}
 fn read_work(&self,source:RetainedCloneRef<'_,GltfJson>)->Result<u64,ValueError>{Ok(self.read_demand(source)?.1)}
 fn read<'a>(&'a self,source:RetainedCloneRef<'a,GltfJson>,effect:&mut RetainedAllocationEffect<'_>)->Result<Option<RetainedCloneRef<'a,GltfJson>>,ValueError>{let(d,work)=self.read_demand(source)?;if !retained_clone_grant_admits(effect.grant(),d)||effect.remaining_work_units()?<work{return Ok(None)}if !effect.performed(SOURCE_WORK)?{return Err(invalid())}self.parent(source,effect).map(Some)}
 fn text_demand(&self,source:RetainedCloneRef<'_,GltfJson>)->Result<(RetirementDemand,u64),ValueError>{let(d,work)=self.read_demand(source)?;Ok((d,work.checked_add(1).ok_or_else(invalid)?))}
 fn text<'a>(&'a self,source:RetainedCloneRef<'a,GltfJson>,effect:&mut RetainedAllocationEffect<'_>)->Result<Option<semio_framework_dsl_record::native_encoding::FieldProjectionView<'a>>,ValueError>{
  use semio_framework_dsl_record::DslField;
  let(d,work)=self.text_demand(source)?;if !retained_clone_grant_admits(effect.grant(),d)||effect.remaining_work_units()?<work{return Ok(None)}
  let value=self.read(source,effect)?.ok_or_else(invalid)?;if !effect.performed(1)?{return Err(invalid())}if !matches!(value.get(),GltfJson::String(_)){return Err(invalid())}DslField::projection_view(value.get(),&[0,0,3]).map(Some)
 }
 fn close_demand(&self,source:RetainedCloneRef<'_,GltfJson>)->Result<(RetirementDemand,u64),ValueError>{
  self.check(source)?;let guard=if self.source.is_some(){SOURCE_WORK}else{0};if !self.closing{return Ok((fixed(size_of::<bool>()),guard+1))}
  if let Some(entry)=&self.pending{if !entry.child.terminal_is_empty(){return Ok((entry.child.close_demand(4096)?,guard+entry.child.close_work_demand(4096)?))}return Ok((fixed(size_of::<Option<Entry>>()),guard+1))}
  if !self.entries.is_empty(){return Ok((self.entries.pop_source_demand().map_err(ValueError::from)?,guard+self.entries.pop_source_work_demand().map_err(ValueError::from)?))}
  if !self.entries.terminal_is_empty(){return Ok((self.entries.next_release_demand().map_err(ValueError::from)?,guard+1))}
  if self.source.is_some(){return Ok((fixed(size_of::<Option<Identity>>()),guard+1))}Ok((RetirementDemand::default(),0))
 }
 fn close(&mut self,source:RetainedCloneRef<'_,GltfJson>,effect:&mut RetainedAllocationEffect<'_>)->Result<RetainedCloneProgress,ValueError>{
  let(d,work)=self.close_demand(source)?;if work==0||!retained_clone_grant_admits(effect.grant(),d)||effect.remaining_work_units()?<work{return Ok(Default::default())}if self.source.is_some()&&!effect.performed(SOURCE_WORK)?{return Err(invalid())}
  if !self.closing{if !effect.performed(1)?{return Err(invalid())}self.closing=true;return Ok(progressed(d.copy_bytes))}
  if let Some(entry)=self.pending.as_mut(){if !entry.child.terminal_is_empty(){return match entry.child.close_step(4096,effect){RetainedWorkPoll::Complete(turn)=>turn.result.map(|step|step.progress()).map_err(|error|error.into_value_error()),RetainedWorkPoll::Pending{..}=>Err(invalid())}}if !effect.performed(1)?{return Err(invalid())}self.pending=None;return Ok(progressed(d.copy_bytes))}
  if !self.entries.is_empty(){return self.entries.pop_source_step(&mut self.pending,effect).result.map(|step|step.progress())}
  if !self.entries.terminal_is_empty(){return match self.entries.release_empty_page(effect).result{Ok(PagedListReleaseOutcome::Denied)=>Ok(Default::default()),Ok(PagedListReleaseOutcome::Ready(p))=>Ok(RetainedCloneProgress{copied_items:usize::from(p.progressed),copied_bytes:p.placed_bytes,released_bytes:p.released_allocation_bytes,..Default::default()}),Err(PagedListReleaseFailure::Work(e))=>Err(e),Err(PagedListReleaseFailure::Release(e))=>Err(ValueError::from(e))}}
  if self.source.is_some(){if !effect.performed(1)?{return Err(invalid())}self.source=None;return Ok(progressed(d.copy_bytes))}Ok(Default::default())
 }
}
impl Drop for JsonAliasPath{fn drop(&mut self){assert!(std::thread::panicking()||self.terminal(),"JSON alias path requires original closure")}}

#[derive(Clone,Copy,PartialEq,Eq)]
enum FrontierPhase{Start,Node,Inspect,Key,Descend,Retreat,Complete,Closing}
/// 🧭️ Walks original JSON in ordered preorder, retaining only its paid alias path.
pub(super) struct JsonFrontier{path:JsonAliasPath,phase:FrontierPhase,next:usize}
/// 🪙️ One original-source JSON token; strings and keys borrow the retained source.
#[derive(Debug,PartialEq)]
pub(super) enum JsonToken<'a>{Null,Bool(bool),Number(f64),String(&'a str),Array(usize),Object(usize),Key(&'a str)}
impl JsonFrontier{
 pub(super) fn new()->Self{Self{path:JsonAliasPath::new(),phase:FrontierPhase::Start,next:0}}
 pub(super) fn complete(&self)->bool{self.phase==FrontierPhase::Complete}
 pub(super) fn terminal(&self)->bool{self.phase==FrontierPhase::Closing&&self.path.terminal()}
 /// 📏️ Quotes the current token reborrow; `advance` acknowledges the token.
 pub(super) fn event_demand(&self,source:RetainedCloneRef<'_,GltfJson>)->Result<(RetirementDemand,u64),ValueError>{
  if !matches!(self.phase,FrontierPhase::Node|FrontierPhase::Key){return Err(invalid())}let(d,work)=self.path.read_demand(source)?;Ok((d,work.checked_add(1).ok_or_else(invalid)?))
 }
 pub(super) fn event<'a>(&'a self,source:RetainedCloneRef<'a,GltfJson>,effect:&mut RetainedAllocationEffect<'_>)->Result<Option<JsonToken<'a>>,ValueError>{
  let(d,work)=self.event_demand(source)?;if !retained_clone_grant_admits(effect.grant(),d)||effect.remaining_work_units()?<work{return Ok(None)}let node=self.path.read(source,effect)?.ok_or_else(invalid)?;if !effect.performed(1)?{return Err(invalid())}
  Ok(Some(if self.phase==FrontierPhase::Key{let GltfJson::Object(items)=node.get() else{return Err(invalid())};JsonToken::Key(items.get(self.next).ok_or_else(invalid)?.0.as_str())}else{match node.get(){GltfJson::Null=>JsonToken::Null,GltfJson::Bool(v)=>JsonToken::Bool(*v),GltfJson::Number(v)=>JsonToken::Number(*v),GltfJson::String(v)=>JsonToken::String(v),GltfJson::Array(v)=>JsonToken::Array(v.len()),GltfJson::Object(v)=>JsonToken::Object(v.len())}}))
 }
 fn add(mut d:RetirementDemand,work:u64)->Result<(RetirementDemand,u64),ValueError>{d.copy_bytes=d.copy_bytes.checked_add(size_of::<FrontierPhase>()+size_of::<usize>()).ok_or_else(invalid)?;Ok((d,work.checked_add(1).ok_or_else(invalid)?))}
 pub(super) fn advance_demand(&self,source:RetainedCloneRef<'_,GltfJson>)->Result<(RetirementDemand,u64),ValueError>{
  self.path.check(source)?;let quote=match self.phase{FrontierPhase::Start=>self.path.advance_demand(source,0)?,FrontierPhase::Node|FrontierPhase::Key=>(fixed(0),SOURCE_WORK),FrontierPhase::Inspect=>self.path.read_demand(source)?,FrontierPhase::Descend=>self.path.advance_demand(source,self.next)?,FrontierPhase::Retreat=>self.path.retreat_demand(source)?,FrontierPhase::Complete|FrontierPhase::Closing=>return Err(invalid())};Self::add(quote.0,quote.1)
 }
 pub(super) fn advance(&mut self,source:RetainedCloneRef<'_,GltfJson>,effect:&mut RetainedAllocationEffect<'_>)->Result<RetainedCloneProgress,ValueError>{
  let(d,work)=self.advance_demand(source)?;if !retained_clone_grant_admits(effect.grant(),d)||effect.remaining_work_units()?<work{return Ok(Default::default())}let mut progress=match self.phase{
   FrontierPhase::Start=>{let p=self.path.advance(source,0,effect)?;if self.path.source.is_some(){self.phase=FrontierPhase::Node}p},
   FrontierPhase::Node=>{if !effect.performed(SOURCE_WORK)?{return Err(invalid())}self.phase=FrontierPhase::Inspect;Default::default()},
   FrontierPhase::Key=>{if !effect.performed(SOURCE_WORK)?{return Err(invalid())}self.phase=FrontierPhase::Descend;Default::default()},
   FrontierPhase::Inspect=>{let node=self.path.read(source,effect)?.ok_or_else(invalid)?;let(count,object)=match node.get(){GltfJson::Array(v)=>(v.len(),false),GltfJson::Object(v)=>(v.len(),true),_=>(0,false)};self.phase=if self.next<count{if object{FrontierPhase::Key}else{FrontierPhase::Descend}}else if self.path.entries.is_empty(){FrontierPhase::Complete}else{FrontierPhase::Retreat};Default::default()},
   FrontierPhase::Descend=>{let before=self.path.entries.len();let p=self.path.advance(source,self.next,effect)?;if self.path.entries.len()>before{self.next=0;self.phase=FrontierPhase::Node}p},
   FrontierPhase::Retreat=>{let resume=self.path.pending.as_ref().and_then(|entry|if self.path.retreating&&entry.child.terminal_is_empty(){entry.index.checked_add(1)}else{None});let p=self.path.retreat(source,effect)?;if !self.path.retreating{self.next=resume.ok_or_else(invalid)?;self.phase=FrontierPhase::Inspect}p},
   FrontierPhase::Complete|FrontierPhase::Closing=>return Err(invalid())};
  if !effect.performed(1)?{return Err(invalid())}progress.copied_items=progress.copied_items.max(1);progress.copied_bytes=progress.copied_bytes.checked_add(size_of::<FrontierPhase>()+size_of::<usize>()).ok_or_else(invalid)?;Ok(progress)
 }
 pub(super) fn close_demand(&self,source:RetainedCloneRef<'_,GltfJson>)->Result<(RetirementDemand,u64),ValueError>{if self.terminal(){return Ok((RetirementDemand::default(),0))}let(d,work)=self.path.close_demand(source)?;Self::add(d,work)}
 pub(super) fn close(&mut self,source:RetainedCloneRef<'_,GltfJson>,effect:&mut RetainedAllocationEffect<'_>)->Result<RetainedCloneProgress,ValueError>{
  let(d,work)=self.close_demand(source)?;if work==0||!retained_clone_grant_admits(effect.grant(),d)||effect.remaining_work_units()?<work{return Ok(Default::default())}let mut progress=self.path.close(source,effect)?;if !effect.performed(1)?{return Err(invalid())}self.phase=FrontierPhase::Closing;progress.copied_items=progress.copied_items.max(1);progress.copied_bytes=progress.copied_bytes.checked_add(size_of::<FrontierPhase>()+size_of::<usize>()).ok_or_else(invalid)?;Ok(progress)
 }
}

/// 🧮️ Connects ordered retained tokens to the prepared original Pack node ordinals.
pub(super) struct PackFrontier{walk:JsonFrontier,ordinal:usize}
/// 🪪️ A token and its exact original Pack node and optional object-member coordinate.
pub(super) struct PackToken<'a>{pub ordinal:usize,pub member:Option<usize>,pub token:JsonToken<'a>}
impl PackFrontier{
 pub(super) fn new()->Self{Self{walk:JsonFrontier::new(),ordinal:0}}
 pub(super) fn complete(&self)->bool{self.walk.complete()}
 pub(super) fn terminal(&self)->bool{self.walk.terminal()}
 pub(super) fn has_event(&self)->bool{matches!(self.walk.phase,FrontierPhase::Node|FrontierPhase::Key)}
 fn combine(a:(RetirementDemand,u64),b:(RetirementDemand,u64),copy:usize)->Result<(RetirementDemand,u64),ValueError>{let mut d=a.0;d.copy_bytes=d.copy_bytes.checked_add(b.0.copy_bytes).and_then(|v|v.checked_add(copy)).ok_or_else(invalid)?;d.capacity_bytes=d.capacity_bytes.checked_add(b.0.capacity_bytes).ok_or_else(invalid)?;d.release_bytes=d.release_bytes.checked_add(b.0.release_bytes).ok_or_else(invalid)?;d.depth=d.depth.max(b.0.depth);Ok((d,a.1.checked_add(b.1).and_then(|v|v.checked_add(u64::from(copy!=0))).ok_or_else(invalid)?))}
 pub(super) fn event_demand(&self,source:RetainedCloneRef<'_,GltfJson>,index:&super::json_index::JsonIndex)->Result<(RetirementDemand,u64),ValueError>{Self::combine(self.walk.event_demand(source)?,index.relation_demand(source,self.ordinal)?,0)}
 pub(super) fn event<'a>(&'a self,source:RetainedCloneRef<'a,GltfJson>,index:&super::json_index::JsonIndex,effect:&mut RetainedAllocationEffect<'_>)->Result<Option<PackToken<'a>>,ValueError>{let(d,work)=self.event_demand(source,index)?;if !retained_clone_grant_admits(effect.grant(),d)||effect.remaining_work_units()?<work{return Ok(None)}index.relation(source,self.ordinal,effect)?.ok_or_else(invalid)?;let token=self.walk.event(source,effect)?.ok_or_else(invalid)?;Ok(Some(PackToken{ordinal:self.ordinal,member:if self.walk.phase==FrontierPhase::Key{Some(self.walk.next)}else{None},token}))}
 pub(super) fn advance_demand(&self,source:RetainedCloneRef<'_,GltfJson>,index:&super::json_index::JsonIndex)->Result<(RetirementDemand,u64),ValueError>{Self::combine(self.walk.advance_demand(source)?,index.relation_demand(source,self.ordinal)?,size_of::<usize>())}
 pub(super) fn advance(&mut self,source:RetainedCloneRef<'_,GltfJson>,index:&super::json_index::JsonIndex,effect:&mut RetainedAllocationEffect<'_>)->Result<RetainedCloneProgress,ValueError>{
  let(d,work)=self.advance_demand(source,index)?;if !retained_clone_grant_admits(effect.grant(),d)||effect.remaining_work_units()?<work{return Ok(Default::default())}let(parent,first,count)=index.relation(source,self.ordinal,effect)?.ok_or_else(invalid)?;let phase=self.walk.phase;let child=if phase==FrontierPhase::Descend{if self.walk.next>=count{return Err(invalid())}Some(first.checked_add(self.walk.next).ok_or_else(invalid)?)}else{None};if phase==FrontierPhase::Retreat&&parent>=self.ordinal{return Err(invalid())}let mut progress=self.walk.advance(source,effect)?;if phase==FrontierPhase::Descend&&self.walk.phase==FrontierPhase::Node{self.ordinal=child.ok_or_else(invalid)?}else if phase==FrontierPhase::Retreat&&self.walk.phase==FrontierPhase::Inspect{self.ordinal=parent}if !effect.performed(1)?{return Err(invalid())}progress.copied_bytes=progress.copied_bytes.checked_add(size_of::<usize>()).ok_or_else(invalid)?;Ok(progress)
 }
 pub(super) fn close_demand(&self,source:RetainedCloneRef<'_,GltfJson>)->Result<(RetirementDemand,u64),ValueError>{self.walk.close_demand(source)}
 pub(super) fn close(&mut self,source:RetainedCloneRef<'_,GltfJson>,effect:&mut RetainedAllocationEffect<'_>)->Result<RetainedCloneProgress,ValueError>{self.walk.close(source,effect)}
}

#[cfg(test)]
mod tests{
 use super::*;
 use semio_framework_value::{RetainedCloneGrant,RetainedWorkOutcome,RetainedWorkPoll};
 use semio_framework_value_testing_admission::{EffectBank,Wallet};
 use semio_framework_value_testing_allocator::observe_retirement_allocations;
 use super::super::json_index::driver;
 fn grant()->RetainedCloneGrant{RetainedCloneGrant{maximum_items:1<<20,maximum_copy_bytes:1<<28,maximum_capacity_bytes:1<<28,maximum_release_bytes:1<<28,maximum_depth:128}}
 fn exact(d:RetirementDemand)->RetainedCloneGrant{RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:d.copy_bytes,maximum_capacity_bytes:d.capacity_bytes,maximum_release_bytes:d.release_bytes,maximum_depth:d.depth}}
 fn perform(bank:&mut EffectBank,quote:(RetirementDemand,u64),operation:impl FnOnce(&mut RetainedAllocationEffect<'_>)->Result<RetainedCloneProgress,ValueError>){
  let g=exact(quote.0);let((poll,_),heap)=observe_retirement_allocations(||bank.run_with_source(g,quote.1,|effect,_|{let before=effect.performed_work();let result=operation(effect);RetainedWorkPoll::Complete(RetainedWorkOutcome{result,work:effect.performed_work()-before})}));assert_ne!(bank.take_admitted(),Some(false));let RetainedWorkPoll::Complete(turn)=poll else{panic!("alias path action suspended")};assert!(turn.work>0&&turn.work<=u128::from(quote.1));let progress=turn.result.unwrap();assert_ne!(progress,RetainedCloneProgress::default());bank.post(progress,g,heap);
 }
 fn denied(bank:&mut EffectBank,quote:(RetirementDemand,u64),mut operation:impl FnMut(&mut RetainedAllocationEffect<'_>)->Result<RetainedCloneProgress,ValueError>){
  let g=exact(quote.0);let depth=quote.0.depth.checked_sub(1).map(|v|(RetainedCloneGrant{maximum_depth:v,..g},quote.1));for(short,work)in std::iter::once((g,quote.1-1)).chain(depth){let((poll,_),heap)=observe_retirement_allocations(||bank.run_with_source(short,work,|effect,_|{let before=effect.performed_work();let result=operation(effect);RetainedWorkPoll::Complete(RetainedWorkOutcome{result,work:effect.performed_work()-before})}));assert_ne!(bank.take_admitted(),Some(false));assert_eq!(heap,(0,0));assert!(matches!(poll,RetainedWorkPoll::Complete(turn) if turn.work==0&&turn.result.as_ref().is_ok_and(|p|*p==RetainedCloneProgress::default())));bank.post(Default::default(),short,heap);}
 }
 #[test]fn deep_alias_path_denies_then_closes_all_selected_prefixes(){
  let law:serde_json::Value=serde_json::from_str(include_str!("borrowed-index-deep.json")).unwrap();let depth=law["depth"].as_u64().unwrap() as usize;
  for stop in law["depths"].as_array().unwrap(){let stop=stop.as_u64().unwrap() as usize;let mut value=GltfJson::String(law["leaf"].as_str().unwrap().into());for level in (0..depth).rev(){value=GltfJson::Array(vec![value,GltfJson::Bool(level%2==0)]);}
   let mut bank=EffectBank::new(Wallet::new(grant(),1<<29));let source=driver::admit(&mut bank,value);let other=driver::admit(&mut bank,GltfJson::Null);let mut path=JsonAliasPath::new();
   while path.entries.len()<stop||path.source.is_none(){if path.pending.is_some(){assert!(path.advance_demand(source.borrow(),2).is_err());}let quote=path.advance_demand(source.borrow(),0).unwrap();assert!(quote.1>0);denied(&mut bank,quote,|effect|path.advance(source.borrow(),0,effect));assert_eq!(path.advance_demand(source.borrow(),0).unwrap(),quote);perform(&mut bank,quote,|effect|path.advance(source.borrow(),0,effect));}
   assert!(path.pending.is_none());assert!(path.advance_demand(other.borrow(),0).is_err());
   let quote=path.read_demand(source.borrow()).unwrap();if stop==depth{assert!(quote.0.depth>1)}denied(&mut bank,quote,|effect|{assert!(path.read(source.borrow(),effect)?.is_none());Ok(Default::default())});let work=quote.1;let g=bank.wallet().within(grant());let((poll,_),heap)=observe_retirement_allocations(||bank.run_with_source(g,work,|effect,_|{let before=effect.performed_work();let node=path.read(source.borrow(),effect).unwrap().unwrap();let value=node.get();if stop==depth{assert!(matches!(value,GltfJson::String(text) if text==law["leaf"].as_str().unwrap()));}else{assert!(matches!(value,GltfJson::Array(items) if items.len()==2&&matches!(&items[1],GltfJson::Bool(b) if *b==(stop%2==0))));}RetainedWorkPoll::Complete(RetainedWorkOutcome{result:Ok::<_,ValueError>(()),work:effect.performed_work()-before})}));assert!(matches!(poll,RetainedWorkPoll::Complete(_)));assert_ne!(bank.take_admitted(),Some(false));assert_eq!(heap,(0,0));bank.post(Default::default(),g,heap);
   while !path.terminal(){let quote=path.close_demand(source.borrow()).unwrap();assert!(quote.1>0);denied(&mut bank,quote,|effect|path.close(source.borrow(),effect));assert_eq!(path.close_demand(source.borrow()).unwrap(),quote);perform(&mut bank,quote,|effect|path.close(source.borrow(),effect));}
   assert_eq!(path.close_demand(source.borrow()).unwrap(),(RetirementDemand::default(),0));driver::close_source(other,&mut bank);driver::close_source(source,&mut bank);
  }
 }
 #[test]fn retreat_reuses_original_parent_and_closes_each_removed_alias(){
  let law:serde_json::Value=serde_json::from_str(include_str!("borrowed-path-retreat.json")).unwrap();
  fn json(value:&serde_json::Value)->GltfJson{match value{serde_json::Value::Array(items)=>GltfJson::Array(items.iter().map(json).collect()),serde_json::Value::String(text)=>GltfJson::String(text.clone()),_=>panic!("fixture JSON")}}
  let value=json(&law["root"]);let mut bank=EffectBank::new(Wallet::new(grant(),1<<29));let source=driver::admit(&mut bank,value);let other=driver::admit(&mut bank,GltfJson::Null);let mut path=JsonAliasPath::new();
  for (visit,step) in law["visits"].as_array().unwrap().iter().enumerate(){
   if visit>0{for _ in 0..law["retreats"][visit-1].as_u64().unwrap(){loop{let quote=path.retreat_demand(source.borrow()).unwrap();assert!(path.retreat_demand(other.borrow()).is_err());denied(&mut bank,quote,|effect|path.retreat(source.borrow(),effect));assert_eq!(path.retreat_demand(source.borrow()).unwrap(),quote);perform(&mut bank,quote,|effect|path.retreat(source.borrow(),effect));if !path.retreating{break}}}}
   let indices=step["path"].as_array().unwrap();while path.entries.len()<indices.len(){let index=indices[path.entries.len()].as_u64().unwrap() as usize;let target=path.entries.len()+1;while path.entries.len()<target{let quote=path.advance_demand(source.borrow(),index).unwrap();perform(&mut bank,quote,|effect|path.advance(source.borrow(),index,effect));}}
   let work=path.read_work(source.borrow()).unwrap();let g=bank.wallet().within(grant());let((poll,_),heap)=observe_retirement_allocations(||bank.run_with_source(g,work,|effect,_|{let before=effect.performed_work();let value=path.read(source.borrow(),effect).unwrap().unwrap();assert!(matches!(value.get(),GltfJson::String(text) if text==step["value"].as_str().unwrap()));RetainedWorkPoll::Complete(RetainedWorkOutcome{result:Ok::<_,ValueError>(()),work:effect.performed_work()-before})}));assert_ne!(bank.take_admitted(),Some(false));assert!(matches!(poll,RetainedWorkPoll::Complete(turn) if turn.result.is_ok()));assert_eq!(heap,(0,0));bank.post(Default::default(),g,heap);
  }
  while !path.terminal(){let quote=path.close_demand(source.borrow()).unwrap();perform(&mut bank,quote,|effect|path.close(source.borrow(),effect));}driver::close_source(other,&mut bank);driver::close_source(source,&mut bank);
 }
 #[test]fn retreat_cancellation_closes_every_prefix_and_reuses_source(){
  for stop in 0..4{let mut bank=EffectBank::new(Wallet::new(grant(),1<<29));let source=driver::admit(&mut bank,GltfJson::Array(vec![GltfJson::String("child".into())]));let mut path=JsonAliasPath::new();
   while path.entries.is_empty(){let quote=path.advance_demand(source.borrow(),0).unwrap();perform(&mut bank,quote,|effect|path.advance(source.borrow(),0,effect));}
   for _ in 0..stop{if path.retreating&&path.pending.is_none(){break}let quote=path.retreat_demand(source.borrow()).unwrap();perform(&mut bank,quote,|effect|path.retreat(source.borrow(),effect));if !path.retreating{break}assert!(path.advance_demand(source.borrow(),0).is_err());assert!(path.read_work(source.borrow()).is_err());}
   while !path.terminal(){let quote=path.close_demand(source.borrow()).unwrap();perform(&mut bank,quote,|effect|path.close(source.borrow(),effect));}
   let mut next=JsonAliasPath::new();while next.entries.is_empty(){let quote=next.advance_demand(source.borrow(),0).unwrap();perform(&mut bank,quote,|effect|next.advance(source.borrow(),0,effect));}while !next.terminal(){let quote=next.close_demand(source.borrow()).unwrap();perform(&mut bank,quote,|effect|next.close(source.borrow(),effect));}driver::close_source(source,&mut bank);
  }
 }
 #[test]fn multi_root_aliases_project_original_pack_text_through_sibling_retreat(){
  use crate::standards::v2_0::subsets::any::schema::snapshot::{GltfDocument,GltfMesh,GltfPrimitive};
  use crate::standards::v2_0::subsets::any::schema::snapshot_root::root_catalogue::{JsonRootCatalogue,JsonRootOwner,JsonRootStep};
  fn json(value:&serde_json::Value)->GltfJson{match value{serde_json::Value::Array(items)=>GltfJson::Array(items.iter().map(json).collect()),serde_json::Value::String(text)=>GltfJson::String(text.clone()),_=>panic!("fixture JSON")}}
  fn root(value:&serde_json::Value)->GltfJson{GltfJson::Object(value["members"].as_array().unwrap().iter().map(|row|(row[0].as_str().unwrap().into(),json(&row[1]))).collect())}
  let law:serde_json::Value=serde_json::from_str(include_str!("borrowed-multi-root.json")).unwrap();let roots=law["roots"].as_array().unwrap();let mut document=GltfDocument::default();document.asset.extensions=Some(root(&roots[0]));document.meshes.push(GltfMesh{primitives:vec![GltfPrimitive{extras:Some(root(&roots[1])),..Default::default()}],..Default::default()});document.extensions=Some(root(&roots[2]));
  let mut bank=EffectBank::new(Wallet::new(grant(),1<<29));let source=driver::admit(&mut bank,document);let mut catalogue=JsonRootCatalogue::default();let mut found=0;
  loop{let quote=catalogue.next_demand();if quote.1==0{break}let mut selected=None;perform(&mut bank,quote,|effect|{let step=catalogue.next(source.borrow(),effect)?;if let JsonRootStep::Root(location)=step{selected=Some(location)}Ok(step.progress())});let Some(location)=selected else{continue};let fixture=&roots[found];assert_eq!(location.owner(),[JsonRootOwner::Asset,JsonRootOwner::Primitive,JsonRootOwner::Document][found]);assert_eq!(location.is_extra(),fixture["field"]=="extras");
   let mut alias=RetainedOwnedProjectionAdmission::<GltfJson>::default();let quote=catalogue.alias_demand(source.borrow(),&alias).unwrap();perform(&mut bank,quote,|effect|{let mut reply=None;drop(catalogue.alias_into(source.borrow(),location,&mut alias,effect,OriginalEffectReply::borrow(&mut reply)?)?);reply.ok_or_else(invalid)?.map(|step|step.progress())});let mut path=JsonAliasPath::new();let mut prior:Vec<usize>=Vec::new();
   for visit in fixture["visits"].as_array().unwrap(){let indices:Vec<usize>=visit["path"].as_array().unwrap().iter().map(|v|v.as_u64().unwrap() as usize).collect();let common=prior.iter().zip(&indices).take_while(|(a,b)|a==b).count();while prior.len()>common{loop{let quote=path.retreat_demand(alias.borrow().unwrap()).unwrap();denied(&mut bank,quote,|effect|path.retreat(alias.borrow().unwrap(),effect));perform(&mut bank,quote,|effect|path.retreat(alias.borrow().unwrap(),effect));if !path.retreating{break}}prior.pop();}
    for &index in &indices[common..]{let target=path.entries.len()+1;while path.entries.len()<target{let quote=path.advance_demand(alias.borrow().unwrap(),index).unwrap();perform(&mut bank,quote,|effect|path.advance(alias.borrow().unwrap(),index,effect));}prior.push(index);}
    let quote=path.text_demand(alias.borrow().unwrap()).unwrap();let work=quote.1;denied(&mut bank,quote,|effect|{assert!(path.text(alias.borrow().unwrap(),effect)?.is_none());Ok(Default::default())});let g=bank.wallet().within(grant());let((poll,_),heap)=observe_retirement_allocations(||bank.run_with_source(g,work,|effect,_|{let before=effect.performed_work();let semio_framework_dsl_record::native_encoding::FieldProjectionView::Text(text)=path.text(alias.borrow().unwrap(),effect).unwrap().unwrap() else{panic!("Pack text")};assert_eq!(text,visit["text"].as_str().unwrap());RetainedWorkPoll::Complete(RetainedWorkOutcome{result:Ok::<_,ValueError>(()),work:effect.performed_work()-before})}));assert_ne!(bank.take_admitted(),Some(false));assert!(matches!(poll,RetainedWorkPoll::Complete(turn) if turn.result.is_ok()));assert_eq!(heap,(0,0));bank.post(Default::default(),g,heap);
   }
   while !path.terminal(){let quote=path.close_demand(alias.borrow().unwrap()).unwrap();perform(&mut bank,quote,|effect|path.close(alias.borrow().unwrap(),effect));}while !alias.terminal_is_empty(){let quote=(alias.close_demand(4096).unwrap(),alias.close_work_demand(4096).unwrap());perform(&mut bank,quote,|effect|match alias.close_step(4096,effect){RetainedWorkPoll::Complete(turn)=>turn.result.map(|step|step.progress()).map_err(|error|error.into_value_error()),RetainedWorkPoll::Pending{..}=>Err(invalid())});}found+=1;
  }
  assert_eq!(found,roots.len());let quote=catalogue.close_demand();perform(&mut bank,quote,|effect|catalogue.close(effect)?.ok_or_else(invalid));driver::close_source(source,&mut bank);
 }
 #[test]fn frontier_projects_ordered_original_tokens_and_cancels_every_prefix(){
  fn json(v:&serde_json::Value)->GltfJson{match v{serde_json::Value::Null=>GltfJson::Null,serde_json::Value::Bool(v)=>GltfJson::Bool(*v),serde_json::Value::Number(v)=>GltfJson::Number(v.as_f64().unwrap()),serde_json::Value::String(v)=>GltfJson::String(v.clone()),serde_json::Value::Object(v) if v.contains_key("array")=>GltfJson::Array(v["array"].as_array().unwrap().iter().map(json).collect()),serde_json::Value::Object(v)=>GltfJson::Object(v["object"].as_array().unwrap().iter().map(|r|(r[0].as_str().unwrap().into(),json(&r[1]))).collect()),_=>panic!("fixture")}}
  let law:serde_json::Value=serde_json::from_str(include_str!("borrowed-frontier.json")).unwrap();let expected=law["tokens"].as_array().unwrap();let mut total=0;
  for stop in 0..1000{if total>0&&stop>total{break}let mut bank=EffectBank::new(Wallet::new(grant(),1<<29));let source=driver::admit(&mut bank,json(&law["tree"]));let foreign=driver::admit(&mut bank,GltfJson::Null);let mut frontier=JsonFrontier::new();let mut events=0;let mut turns=0;
   while !frontier.complete()&&turns<stop{
    if matches!(frontier.phase,FrontierPhase::Node|FrontierPhase::Key){let quote=frontier.event_demand(source.borrow()).unwrap();denied(&mut bank,quote,|effect|{assert!(frontier.event(source.borrow(),effect)?.is_none());Ok(Default::default())});let g=exact(quote.0);let((poll,_),heap)=observe_retirement_allocations(||bank.run_with_source(g,quote.1,|effect,_|{let before=effect.performed_work();let token=frontier.event(source.borrow(),effect).unwrap().unwrap();let row=&expected[events];match token{JsonToken::Null=>assert_eq!(row[0],"null"),JsonToken::Bool(v)=>{assert_eq!(row[0],"bool");assert_eq!(row[1].as_bool(),Some(v))},JsonToken::Number(v)=>{assert_eq!(row[0],"number");assert_eq!(row[1].as_f64(),Some(v))},JsonToken::String(v)=>{assert_eq!(row[0],"string");assert_eq!(row[1].as_str(),Some(v))},JsonToken::Array(v)=>{assert_eq!(row[0],"array");assert_eq!(row[1].as_u64(),Some(v as u64))},JsonToken::Object(v)=>{assert_eq!(row[0],"object");assert_eq!(row[1].as_u64(),Some(v as u64))},JsonToken::Key(v)=>{assert_eq!(row[0],"key");assert_eq!(row[1].as_str(),Some(v))}}RetainedWorkPoll::Complete(RetainedWorkOutcome{result:Ok::<_,ValueError>(()),work:effect.performed_work()-before})}));assert_ne!(bank.take_admitted(),Some(false));assert!(matches!(poll,RetainedWorkPoll::Complete(turn) if turn.result.is_ok()));assert_eq!(heap,(0,0));bank.post(Default::default(),g,heap);events+=1;}
    let quote=frontier.advance_demand(source.borrow()).unwrap();if frontier.path.source.is_some(){assert!(frontier.advance_demand(foreign.borrow()).is_err())}denied(&mut bank,quote,|effect|frontier.advance(source.borrow(),effect));assert_eq!(frontier.advance_demand(source.borrow()).unwrap(),quote);perform(&mut bank,quote,|effect|frontier.advance(source.borrow(),effect));turns+=1;
   }
   if frontier.complete(){assert_eq!(events,expected.len());if total==0{total=turns;}}
   while !frontier.terminal(){let quote=frontier.close_demand(source.borrow()).unwrap();denied(&mut bank,quote,|effect|frontier.close(source.borrow(),effect));perform(&mut bank,quote,|effect|frontier.close(source.borrow(),effect));}assert_eq!(frontier.close_demand(source.borrow()).unwrap(),(RetirementDemand::default(),0));driver::close_source(foreign,&mut bank);driver::close_source(source,&mut bank);
  }
  assert!(total>0&&total<1000);
 }
 #[test]fn frontier_walks_deep_arrays_without_a_fixed_depth_limit(){
  let law:serde_json::Value=serde_json::from_str(include_str!("borrowed-frontier.json")).unwrap();let depth=law["deepDepth"].as_u64().unwrap() as usize;let mut value=GltfJson::Null;for _ in 0..depth{value=GltfJson::Array(vec![value]);}let mut bank=EffectBank::new(Wallet::new(grant(),1<<29));let source=driver::admit(&mut bank,value);let mut frontier=JsonFrontier::new();let mut events=0;
  for _ in 0..100000{if frontier.complete(){break}if frontier.phase==FrontierPhase::Node{let quote=frontier.event_demand(source.borrow()).unwrap();let g=exact(quote.0);let((poll,_),heap)=observe_retirement_allocations(||bank.run_with_source(g,quote.1,|effect,_|{let before=effect.performed_work();let token=frontier.event(source.borrow(),effect).unwrap().unwrap();if events<depth{assert!(matches!(token,JsonToken::Array(1)))}else{assert!(matches!(token,JsonToken::Null))}RetainedWorkPoll::Complete(RetainedWorkOutcome{result:Ok::<_,ValueError>(()),work:effect.performed_work()-before})}));assert_ne!(bank.take_admitted(),Some(false));assert!(matches!(poll,RetainedWorkPoll::Complete(turn) if turn.result.is_ok()));assert_eq!(heap,(0,0));bank.post(Default::default(),g,heap);events+=1;}let quote=frontier.advance_demand(source.borrow()).unwrap();perform(&mut bank,quote,|effect|frontier.advance(source.borrow(),effect));}
  assert!(frontier.complete());assert_eq!(events,depth+1);while !frontier.terminal(){let quote=frontier.close_demand(source.borrow()).unwrap();perform(&mut bank,quote,|effect|frontier.close(source.borrow(),effect));}driver::close_source(source,&mut bank);
 }
 #[test]fn selected_document_root_alias_roundtrips_and_rejects_replacement(){
  use crate::standards::v2_0::subsets::any::schema::snapshot::GltfDocument;
  use crate::standards::v2_0::subsets::any::schema::snapshot_root::root_catalogue::{JsonRootCatalogue,JsonRootStep};
  let law:serde_json::Value=serde_json::from_str(include_str!("borrowed-root-alias.json")).unwrap();
  let mut document=GltfDocument::default();document.asset.extensions=Some(serde_json::from_value(law["root"].clone()).unwrap());document.asset.extras=Some(GltfJson::String(law["replacement"].as_str().unwrap().into()));
  let mut bank=EffectBank::new(Wallet::new(grant(),1<<29));let source=driver::admit(&mut bank,document);let foreign=driver::admit(&mut bank,GltfDocument::default());
  let mut catalogue=JsonRootCatalogue::default();let mut locations=Vec::with_capacity(2);
  while locations.len()<2{let quote=catalogue.next_demand();assert!(quote.1>0);perform(&mut bank,quote,|effect|{let step=catalogue.next(source.borrow(),effect)?;if let JsonRootStep::Root(location)=step{locations.push(location)}Ok(step.progress())});}
  let mut root=RetainedOwnedProjectionAdmission::<GltfJson>::default();let mut replacement=RetainedOwnedProjectionAdmission::<GltfJson>::default();
  assert!(catalogue.alias_demand(foreign.borrow(),&root).is_err());
  let quote=catalogue.alias_demand(source.borrow(),&root).unwrap();
  denied(&mut bank,quote,|effect|{let mut reply=None;drop(catalogue.alias_into(source.borrow(),locations[0],&mut root,effect,OriginalEffectReply::borrow(&mut reply)?)?);reply.ok_or_else(invalid)?.map(|step|step.progress())});
  assert!(root.terminal_is_empty());assert_eq!(catalogue.alias_demand(source.borrow(),&root).unwrap(),quote);
  perform(&mut bank,quote,|effect|{let mut reply=None;drop(catalogue.alias_into(source.borrow(),locations[0],&mut root,effect,OriginalEffectReply::borrow(&mut reply)?)?);reply.ok_or_else(invalid)?.map(|step|step.progress())});
  assert!(std::ptr::eq(root.borrow().unwrap().get(),source.borrow().get().asset.extensions.as_ref().unwrap()));
  assert!(catalogue.alias_demand(source.borrow(),&root).is_err());
  let quote=catalogue.alias_demand(source.borrow(),&replacement).unwrap();
  perform(&mut bank,quote,|effect|{let mut reply=None;drop(catalogue.alias_into(source.borrow(),locations[1],&mut replacement,effect,OriginalEffectReply::borrow(&mut reply)?)?);reply.ok_or_else(invalid)?.map(|step|step.progress())});
  let mut path=JsonAliasPath::new();
  for index in law["indices"].as_array().unwrap(){let index=index.as_u64().unwrap() as usize;let target=path.entries.len()+1;while path.entries.len()<target{let quote=path.advance_demand(root.borrow().unwrap(),index).unwrap();perform(&mut bank,quote,|effect|path.advance(root.borrow().unwrap(),index,effect));}assert!(path.advance_demand(replacement.borrow().unwrap(),index).is_err());}
  let work=path.read_work(root.borrow().unwrap()).unwrap();let g=bank.wallet().within(grant());let((poll,_),heap)=observe_retirement_allocations(||bank.run_with_source(g,work,|effect,_|{let before=effect.performed_work();let value=path.read(root.borrow().unwrap(),effect).unwrap().unwrap();assert!(matches!(value.get(),GltfJson::String(text) if text==law["selected"].as_str().unwrap()));RetainedWorkPoll::Complete(RetainedWorkOutcome{result:Ok::<_,ValueError>(()),work:effect.performed_work()-before})}));assert_ne!(bank.take_admitted(),Some(false));assert!(matches!(poll,RetainedWorkPoll::Complete(turn) if turn.result.is_ok()));bank.post(Default::default(),g,heap);
  while !path.terminal(){let quote=path.close_demand(root.borrow().unwrap()).unwrap();perform(&mut bank,quote,|effect|path.close(root.borrow().unwrap(),effect));}
  for alias in [&mut replacement,&mut root]{while !alias.terminal_is_empty(){let quote=(alias.close_demand(4096).unwrap(),alias.close_work_demand(4096).unwrap());perform(&mut bank,quote,|effect|match alias.close_step(4096,effect){RetainedWorkPoll::Complete(turn)=>turn.result.map(|step|step.progress()).map_err(|error|error.into_value_error()),RetainedWorkPoll::Pending{..}=>Err(invalid())});}}
  let quote=catalogue.close_demand();perform(&mut bank,quote,|effect|catalogue.close(effect)?.ok_or_else(invalid));
  driver::close_source(foreign,&mut bank);driver::close_source(source,&mut bank);
 }

}
