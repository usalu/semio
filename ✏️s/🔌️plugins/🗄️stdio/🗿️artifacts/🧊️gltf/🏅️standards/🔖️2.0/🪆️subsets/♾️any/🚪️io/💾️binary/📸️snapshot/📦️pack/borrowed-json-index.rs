//! 🧪️ Funded ordinal-only breadth-first index of one retained glTF JSON source.
use super::*;
use crate::standards::v2_0::subsets::any::schema::snapshot::GltfJson;
use semio_framework_dsl_record::native_encoding::FieldProjectionView as V;
use semio_framework_value::{PagedList,PagedListReservationFailure,PagedListReservationOutcome,PagedListReleaseFailure,PagedListReleaseOutcome,RetainedAllocationEffect,RetainedCloneProgress,RetainedCloneStep,RetirementDemand,ValueError,ValueRefusalKind,retained_clone::{RetainedCloneRef,retained_clone_grant_admits}};
use std::mem::size_of;

const MAX_DEPTH:usize=64;
const RESOLVE_WORK:u64=(MAX_DEPTH as u64+1)*(usize::BITS as u64/2+12)+MAX_DEPTH as u64+16;
type Identity=(u64,usize,usize,usize);
#[derive(Clone,Copy)]
struct Row{parent:usize,ordinal:usize,first:usize,count:usize,depth:usize}
#[derive(Clone,Copy,PartialEq,Eq)]
enum Phase{Seed,Scan,Mark,Children,Ready}
/// 📚️ Stores only ordinals; every original JSON value is reborrowed from the caller's retained lease.
pub(super) struct JsonIndex{rows:PagedList<Row,{usize::MAX}>,source:Option<Identity>,pending:Option<Row>,parent:usize,child:usize,count:usize,depth:usize,phase:Phase,closing:bool}
fn fixed(bytes:usize)->RetirementDemand{RetirementDemand{copy_bytes:bytes,depth:1,..Default::default()}}
fn paid(effect:&mut RetainedAllocationEffect<'_>,d:RetirementDemand,work:u64)->Result<bool,ValueError>{if !retained_clone_grant_admits(effect.grant(),d)||effect.remaining_work_units()?<work{return Ok(false)}effect.performed(work)}
fn progress(bytes:usize)->RetainedCloneProgress{RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()}}
fn invalid()->ValueError{ValueError::literal(ValueRefusalKind::InvariantViolated,"borrowed JSON index source, path or phase differs")}
fn children(value:&GltfJson)->usize{match value{GltfJson::Array(values)=>values.len(),GltfJson::Object(values)=>values.len(),_=>0}}
fn child(value:&GltfJson,index:usize)->Option<&GltfJson>{match value{GltfJson::Array(values)=>values.get(index),GltfJson::Object(values)=>values.get(index).map(|(_,value)|value),_=>None}}
impl JsonIndex{
 pub(super) fn new()->Self{Self{rows:PagedList::new(),source:None,pending:Some(Row{parent:usize::MAX,ordinal:0,first:0,count:0,depth:0}),parent:0,child:0,count:0,depth:0,phase:Phase::Seed,closing:false}}
 pub(super) fn ready(&self)->bool{!self.closing&&self.phase==Phase::Ready}
 pub(super) fn terminal(&self)->bool{self.closing&&self.source.is_none()&&self.pending.is_none()&&self.rows.terminal_is_empty()}
 fn identity(&self,source:RetainedCloneRef<'_,GltfJson>)->Result<(),ValueError>{if self.source==Some(source.reference_identity()){Ok(())}else{Err(invalid())}}
 fn guard(&self,source:RetainedCloneRef<'_,GltfJson>,effect:&mut RetainedAllocationEffect<'_>)->Result<bool,ValueError>{if !paid(effect,fixed(0),1)?{return Ok(false)}self.identity(source)?;Ok(true)}
 fn row(&self,index:usize,effect:&mut RetainedAllocationEffect<'_>)->Result<Row,ValueError>{let q=self.rows.get_source_work_demand(index).map_err(ValueError::from)?;let turn=self.rows.get_source_step(index,q);let row=*turn.result.map_err(ValueError::from)?.ok_or_else(invalid)?;if !effect.performed(u64::try_from(turn.work).map_err(|_|invalid())?)?{return Err(invalid())}Ok(row)}
 fn resolve<'a>(&self,source:RetainedCloneRef<'a,GltfJson>,index:usize,effect:&mut RetainedAllocationEffect<'_>)->Result<Option<(&'a GltfJson,Row)>,ValueError>{
  if effect.remaining_work_units()?<RESOLVE_WORK{return Ok(None)}
  let target=self.row(index,effect)?;if target.depth>MAX_DEPTH{return Err(ValueError::literal(ValueRefusalKind::DepthLimit,"borrowed JSON index depth exceeds bound"))}
  let mut path=[0usize;MAX_DEPTH];let mut row=target;let mut at=index;let mut depth=0;
  while at!=0{if depth>=MAX_DEPTH||row.parent>=at{return Err(invalid())}path[depth]=row.ordinal;depth+=1;at=row.parent;row=self.row(at,effect)?;}
  if depth!=target.depth{return Err(invalid())}let mut node=source.get();for ordinal in path[..depth].iter().rev(){if !effect.performed(1)?{return Err(invalid())}node=child(node,*ordinal).ok_or_else(invalid)?;}
  Ok(Some((node,target)))
 }
 pub(super) fn step(&mut self,source:RetainedCloneRef<'_,GltfJson>,effect:&mut RetainedAllocationEffect<'_>)->Result<RetainedCloneProgress,ValueError>{
  if self.closing||self.ready(){return Err(invalid())}
  if self.source.is_none(){let d=fixed(size_of::<Option<Identity>>());if !paid(effect,d,1)?{return Ok(Default::default())}self.source=Some(source.reference_identity());return Ok(progress(d.copy_bytes))}
  if !self.guard(source,effect)?{return Ok(Default::default())}
  if self.pending.is_some(){
   if !self.rows.has_reserved_slot(){let turn=self.rows.reserve_one_funded(effect);return match turn.result{Ok(PagedListReservationOutcome::Denied)=>Ok(Default::default()),Ok(PagedListReservationOutcome::Ready(progress))=>Ok(progress),Err(PagedListReservationFailure::Work(error))=>Err(error),Err(PagedListReservationFailure::Allocation{error,copied_bytes})=>Err(ValueError::from(error.refusal()).with_retained_progress(RetainedCloneProgress{copied_items:usize::from(copied_bytes!=0||error.allocated_bytes!=0),copied_bytes,retained_capacity_bytes:error.allocated_bytes,..Default::default()}))}}
   return self.rows.push_reserved_effect(&mut self.pending,effect).result.map(|step|step.progress());
  }
  match self.phase{
   Phase::Seed=>{let d=fixed(size_of::<Phase>());if !paid(effect,d,1)?{return Ok(Default::default())}self.phase=Phase::Scan;Ok(progress(d.copy_bytes))},
   Phase::Scan if self.parent==self.rows.len()=>{let d=fixed(size_of::<Phase>());if !paid(effect,d,1)?{return Ok(Default::default())}self.phase=Phase::Ready;Ok(progress(d.copy_bytes))},
   Phase::Scan=>{let d=fixed(size_of::<Phase>());if !paid(effect,d,1)?{return Ok(Default::default())}self.phase=Phase::Mark;Ok(progress(d.copy_bytes))},
   Phase::Mark=>{
    if effect.remaining_work_units()?<RESOLVE_WORK+64{return Ok(Default::default())}let d=fixed(5*size_of::<usize>()+size_of::<Phase>());if !retained_clone_grant_admits(effect.grant(),d){return Ok(Default::default())}
    let Some((node,original))=self.resolve(source,self.parent,effect)? else{return Ok(Default::default())};let count=children(node);if count>0&&original.depth>=MAX_DEPTH{return Err(ValueError::literal(ValueRefusalKind::DepthLimit,"borrowed JSON index depth exceeds bound"))}
    let first=self.rows.len();let q=self.rows.get_source_work_demand(self.parent).map_err(ValueError::from)?;let turn=self.rows.get_mut_source_step(self.parent,q);let row=turn.result.map_err(ValueError::from)?.ok_or_else(invalid)?;let work=u64::try_from(turn.work).map_err(|_|invalid())?+1;if !effect.performed(work)?{return Err(invalid())}
    row.first=first;row.count=count;self.count=count;self.depth=original.depth;self.child=0;self.phase=Phase::Children;Ok(progress(d.copy_bytes))
   },
   Phase::Children=>{let finished=self.child==self.count;let d=fixed(if finished{size_of::<usize>()+size_of::<Phase>()}else{size_of::<Option<Row>>()+size_of::<usize>()});if !paid(effect,d,1)?{return Ok(Default::default())}
    if finished{self.parent=self.parent.checked_add(1).ok_or_else(invalid)?;self.phase=Phase::Scan}else{self.pending=Some(Row{parent:self.parent,ordinal:self.child,first:0,count:0,depth:self.depth+1});self.child=self.child.checked_add(1).ok_or_else(invalid)?;}Ok(progress(d.copy_bytes))},
   Phase::Ready=>Err(invalid()),
  }
 }
 pub(super) fn begin_close(&mut self,source:RetainedCloneRef<'_,GltfJson>,effect:&mut RetainedAllocationEffect<'_>)->Result<RetainedCloneProgress,ValueError>{if self.closing{return Ok(Default::default())}if self.source.is_some()&&!self.guard(source,effect)?{return Ok(Default::default())}let d=fixed(size_of::<bool>());if !paid(effect,d,1)?{return Ok(Default::default())}self.closing=true;Ok(progress(d.copy_bytes))}
 pub(super) fn close_step(&mut self,source:RetainedCloneRef<'_,GltfJson>,effect:&mut RetainedAllocationEffect<'_>)->Result<RetainedCloneProgress,ValueError>{
  if !self.closing{return Err(invalid())}if self.source.is_some()&&!self.guard(source,effect)?{return Ok(Default::default())}
  if self.pending.is_some(){let d=fixed(size_of::<Option<Row>>());if !paid(effect,d,1)?{return Ok(Default::default())}self.pending=None;return Ok(progress(d.copy_bytes))}
  if !self.rows.is_empty(){let mut discarded=None;return self.rows.pop_source_step(&mut discarded,effect).result.map(|step|step.progress())}
  if !self.rows.terminal_is_empty(){return match self.rows.release_empty_page(effect).result{Ok(PagedListReleaseOutcome::Denied)=>Ok(Default::default()),Ok(PagedListReleaseOutcome::Ready(step))=>Ok(RetainedCloneProgress{copied_items:usize::from(step.progressed),copied_bytes:step.placed_bytes,released_bytes:step.released_allocation_bytes,..Default::default()}),Err(PagedListReleaseFailure::Work(error))=>Err(error),Err(PagedListReleaseFailure::Release(error))=>Err(ValueError::from(error))}}
  if self.source.is_some(){let d=fixed(size_of::<Option<Identity>>());if !paid(effect,d,1)?{return Ok(Default::default())}self.source=None;return Ok(progress(d.copy_bytes))}Ok(Default::default())
 }
 /// 📖️ Pays for a bounded parent-path reconstruction before borrowing the requested original field.
 pub(super) fn view<'a>(&self,source:RetainedCloneRef<'a,GltfJson>,path:&[usize],effect:&mut RetainedAllocationEffect<'_>)->Result<Option<V<'a>>,ValueError>{
  if !self.ready(){return Err(invalid())}if !self.guard(source,effect)?{return Ok(None)}
  let output=match path{
   []=>V::Record(&[0]),[0]=>V::List(self.rows.len()),[0,index]=>{let Some((_node,_row))=self.resolve(source,*index,effect)? else{return Ok(None)};V::Record(&[0,1,2,3,4,5])},
   [0,index,field,tail @ ..]=>{let Some((node,row))=self.resolve(source,*index,effect)? else{return Ok(None)};match (*field,tail){
    (0,[])=>V::Enum(match node{GltfJson::Null=>0,GltfJson::Bool(_)=>1,GltfJson::Number(_)=>2,GltfJson::String(_)=>3,GltfJson::Array(_)=>4,GltfJson::Object(_)=>5}),
    (1,[])=>match node{GltfJson::Bool(value)=>V::Bool(*value),_=>V::Absent},
    (2,[])=>match node{GltfJson::Number(value)=>V::Float(*value),_=>V::Absent},
    (3,[])=>match node{GltfJson::String(value)=>V::Text(value),_=>V::Absent},
    (4,[])=>V::List(if let GltfJson::Array(_)=node{row.count}else{0}),
    (4,[child])=>match node{GltfJson::Array(_) if *child<row.count=>V::UInt(u64::try_from(row.first.checked_add(*child).ok_or_else(invalid)?).map_err(|_|invalid())?),_=>return Err(projection_path_error())},
    (5,[])=>V::List(if let GltfJson::Object(_)=node{row.count}else{0}),
    (5,[child])=>match node{GltfJson::Object(_) if *child<row.count=>V::Record(&[0,1]),_=>return Err(projection_path_error())},
    (5,[child,0])=>match node{GltfJson::Object(values)=>V::Text(&values.get(*child).ok_or_else(projection_path_error)?.0),_=>return Err(projection_path_error())},
    (5,[child,1])=>match node{GltfJson::Object(_) if *child<row.count=>V::UInt(u64::try_from(row.first.checked_add(*child).ok_or_else(invalid)?).map_err(|_|invalid())?),_=>return Err(projection_path_error())},
    _=>return Err(projection_path_error()),
   }},
   _=>return Err(projection_path_error()),
  };Ok(Some(output))
 }
}
impl Drop for JsonIndex{fn drop(&mut self){assert!(std::thread::panicking()||self.terminal(),"borrowed JSON index requires funded closure")}}

#[cfg(test)]
#[path="../../../../../../../../../../../../../🧰️framework/🔨️modules/🌱️value/🧪️testing/📥️admission/receiver-driver.rs"]
mod driver;
#[cfg(test)]
mod tests{
 use super::*;
 use semio_framework_value::{RetainedCloneGrant,RetainedWorkOutcome,RetainedWorkPoll};
 use semio_framework_value_testing_admission::{EffectBank,Wallet};
 use semio_framework_value_testing_allocator::observe_retirement_allocations;
 fn grant()->RetainedCloneGrant{RetainedCloneGrant{maximum_items:1<<20,maximum_copy_bytes:1<<28,maximum_capacity_bytes:1<<28,maximum_release_bytes:1<<28,maximum_depth:128}}
 fn turn(bank:&mut EffectBank,operation:impl FnOnce(&mut RetainedAllocationEffect<'_>)->Result<RetainedCloneProgress,ValueError>){
  let loan=bank.loan(1,65536);let((poll,_),heap)=observe_retirement_allocations(||bank.run(loan,4096,|effect|{let result=operation(effect);RetainedWorkPoll::Complete(RetainedWorkOutcome{result,work:effect.performed_work()})}));
  assert_ne!(bank.take_admitted(),Some(false));let RetainedWorkPoll::Complete(outcome)=poll else{panic!("index action remains pending")};bank.post(outcome.result.unwrap(),loan,heap);
 }
 fn deny(bank:&mut EffectBank,operation:impl FnOnce(&mut RetainedAllocationEffect<'_>)->Result<RetainedCloneProgress,ValueError>){
  let loan=RetainedCloneGrant{maximum_items:0,..bank.loan(1,65536)};let((poll,_),heap)=observe_retirement_allocations(||bank.run(loan,4096,|effect|{let result=operation(effect);RetainedWorkPoll::Complete(RetainedWorkOutcome{result,work:effect.performed_work()})}));
  assert_ne!(bank.take_admitted(),Some(false));let RetainedWorkPoll::Complete(outcome)=poll else{panic!("denied index action pending")};assert_eq!(outcome.work,0);assert_eq!(outcome.result.unwrap(),RetainedCloneProgress::default());assert_eq!(heap,(0,0));
 }
 fn view<'a>(bank:&mut EffectBank,index:&JsonIndex,source:RetainedCloneRef<'a,GltfJson>,path:&[usize])->V<'a>{
  let loan=bank.loan(1,65536);let((poll,_),heap)=observe_retirement_allocations(||bank.run(loan,4096,|effect|{let result=index.view(source,path,effect);RetainedWorkPoll::Complete(RetainedWorkOutcome{result,work:effect.performed_work()})}));
  assert_ne!(bank.take_admitted(),Some(false));let RetainedWorkPoll::Complete(outcome)=poll else{panic!("index view remains pending")};let value=outcome.result.unwrap().expect("funded index view");bank.post(Default::default(),loan,heap);value
 }
 fn build(root:RetainedCloneRef<'_,GltfJson>,bank:&mut EffectBank)->JsonIndex{let mut index=JsonIndex::new();for _ in 0..100000{if index.ready(){return index}turn(bank,|effect|index.step(root,effect));}panic!("index did not complete")}
 fn close(root:RetainedCloneRef<'_,GltfJson>,index:&mut JsonIndex,bank:&mut EffectBank){turn(bank,|effect|index.begin_close(root,effect));if !index.terminal(){deny(bank,|effect|index.close_step(root,effect));}for _ in 0..100000{if index.terminal(){return}turn(bank,|effect|index.close_step(root,effect));}panic!("index did not close")}
 fn asset(source:RetainedCloneRef<'_,GltfSnapshot>)->RetainedCloneRef<'_,GltfJson>{source.project(0,|snapshot|snapshot.document.asset.extras.as_ref().unwrap())}
 fn primitive(source:RetainedCloneRef<'_,GltfSnapshot>)->RetainedCloneRef<'_,GltfJson>{source.project(1,|snapshot|snapshot.document.meshes[0].primitives[0].extras.as_ref().unwrap())}
 fn document(source:RetainedCloneRef<'_,GltfSnapshot>)->RetainedCloneRef<'_,GltfJson>{source.project(2,|snapshot|snapshot.document.extras.as_ref().unwrap())}
 struct Prepared<'a>{identity:Identity,asset:&'a JsonIndex,primitive:&'a JsonIndex,document:&'a JsonIndex}
 impl<'a> Prepared<'a>{
  fn new(source:RetainedCloneRef<'_,GltfSnapshot>,a:&'a JsonIndex,p:&'a JsonIndex,d:&'a JsonIndex)->Result<Self,ValueError>{if !a.ready()||!p.ready()||!d.ready(){return Err(invalid())}a.identity(asset(source))?;p.identity(primitive(source))?;d.identity(document(source))?;Ok(Self{identity:source.reference_identity(),asset:a,primitive:p,document:d})}
  fn view<'b>(&self,source:RetainedCloneRef<'b,GltfSnapshot>,path:&[usize],effect:&mut RetainedAllocationEffect<'_>)->Result<Option<V<'b>>,ValueError>{
   if !paid(effect,fixed(0),1)?{return Ok(None)}if source.reference_identity()!=self.identity{return Err(invalid())}
   match path{[1,0,5,rest @ ..]=>self.asset.view(asset(source),rest,effect),[1,4,0,0,0,6,rest @ ..]=>self.primitive.view(primitive(source),rest,effect),[1,18,rest @ ..]=>self.document.view(document(source),rest,effect),_=>super::super::project(source.get(),path).map(Some)}
  }
 }
 fn prepared_view<'a>(bank:&mut EffectBank,prepared:&Prepared<'_>,source:RetainedCloneRef<'a,GltfSnapshot>,path:&[usize])->V<'a>{
  let loan=bank.loan(1,65536);let((poll,_),heap)=observe_retirement_allocations(||bank.run(loan,4096,|effect|{let result=prepared.view(source,path,effect);RetainedWorkPoll::Complete(RetainedWorkOutcome{result,work:effect.performed_work()})}));
  assert_ne!(bank.take_admitted(),Some(false));let RetainedWorkPoll::Complete(outcome)=poll else{panic!("prepared view pending")};let value=outcome.result.unwrap().expect("funded prepared view");bank.post(Default::default(),loan,heap);value
 }
 fn materialize(bank:&mut EffectBank,prepared:&Prepared<'_>,source:RetainedCloneRef<'_,GltfSnapshot>,path:&mut Vec<usize>)->semio_framework_dsl_record::FieldValue{
  use semio_framework_dsl_record::{FieldValue as F,RecordValue};match prepared_view(bank,prepared,source,path){
   V::Absent=>F::Absent,V::Bool(value)=>F::Bool(value),V::Int(value)=>F::Int(value),V::UInt(value)=>F::UInt(value),V::Float(value)=>F::Float(value),V::Enum(value)=>F::Enum(value),V::Text(value)=>F::Text(value.to_owned()),
   V::List(count)=>F::List((0..count).map(|index|{path.push(index);let value=materialize(bank,prepared,source,path);path.pop();value}).collect()),
   V::Tuple(count)=>F::Tuple((0..count).map(|index|{path.push(index);let value=materialize(bank,prepared,source,path);path.pop();value}).collect()),
   V::Record(fields)=>F::Record(RecordValue{fields:fields.iter().enumerate().map(|(index,id)|{path.push(index);let value=materialize(bank,prepared,source,path);path.pop();(*id,value)}).collect()}),
   _=>panic!("unsupported fixture carrier"),
  }
 }
 struct FundedJson<'a,'b>{index:&'a JsonIndex,source:RetainedCloneRef<'b,GltfJson>}
 impl FieldProjectionSource for FundedJson<'_,'_>{
  fn projection_view(&self,_:&[usize])->Result<V<'_>,ValueError>{Err(ValueError::literal(ValueRefusalKind::UnsupportedOwner,"indexed JSON requires an original effect"))}
  fn projection_work_demand(&self,_:&[usize])->Result<u64,ValueError>{Ok(RESOLVE_WORK+1)}
  fn projection_view_funded<'a>(&'a self,path:&[usize],effect:&mut RetainedAllocationEffect<'_>)->Result<Option<V<'a>>,ValueError>{
   let work=self.projection_work_demand(path)?;if !retained_clone_grant_admits(effect.grant(),fixed(0))||effect.remaining_work_units()?<work{return Ok(None)}self.index.view(self.source,path,effect)
  }
 }
 #[test]fn funded_projection_boundary_reborrows_the_issued_source_without_identity_shortcuts(){
  let law:serde_json::Value=serde_json::from_str(include_str!("funded-projection.json")).unwrap();let mut bank=EffectBank::new(Wallet::new(grant(),1<<28));let root=super::driver::admit(&mut bank,GltfJson::Object(vec![("key".into(),GltfJson::String(law["text"].as_str().unwrap().into()))]));let foreign=super::driver::admit(&mut bank,GltfJson::Null);let mut index=build(root.borrow(),&mut bank);
  {let source=FundedJson{index:&index,source:root.borrow()};let erased:&dyn FieldProjectionSource=&source;let path=[0,1,3];let work=erased.projection_work_demand(&path).unwrap();
   let loan=bank.loan(1,65536);let denied=RetainedCloneGrant{maximum_items:0,..loan};let((poll,_),heap)=observe_retirement_allocations(||bank.run(denied,work,|effect|{let result=erased.projection_view_funded(&path,effect);RetainedWorkPoll::Complete(RetainedWorkOutcome{result,work:effect.performed_work()})}));assert_ne!(bank.take_admitted(),Some(false));let RetainedWorkPoll::Complete(turn)=poll else{panic!("zero-grant projection pending")};assert_eq!(turn.work,0);assert!(turn.result.unwrap().is_none());assert_eq!(heap,(0,0));
   let((poll,_),heap)=observe_retirement_allocations(||bank.run(loan,work-1,|effect|{let result=erased.projection_view_funded(&path,effect);RetainedWorkPoll::Complete(RetainedWorkOutcome{result,work:effect.performed_work()})}));assert_ne!(bank.take_admitted(),Some(false));let RetainedWorkPoll::Complete(turn)=poll else{panic!("denied projection pending")};assert_eq!(turn.work,u128::from(law["deniedWork"].as_u64().unwrap()));assert!(turn.result.unwrap().is_none());assert_eq!(heap,(0,0));
   let((poll,_),heap)=observe_retirement_allocations(||bank.run(loan,work,|effect|{let result=erased.projection_view_funded(&path,effect);RetainedWorkPoll::Complete(RetainedWorkOutcome{result,work:effect.performed_work()})}));assert_ne!(bank.take_admitted(),Some(false));let RetainedWorkPoll::Complete(turn)=poll else{panic!("funded projection pending")};assert!(turn.work>0&&turn.work<=u128::from(work));let Some(V::Text(text))=turn.result.unwrap() else{panic!("borrowed indexed text")};let GltfJson::Object(rows)=root.borrow().get() else{panic!("root object")};let GltfJson::String(original)=&rows[0].1 else{panic!("root text")};assert_eq!(text.as_ptr(),original.as_ptr());bank.post(Default::default(),loan,heap);
  }
  assert_eq!(law["foreignSource"],"refused");{let source=FundedJson{index:&index,source:foreign.borrow()};let loan=bank.loan(1,65536);let((poll,_),heap)=observe_retirement_allocations(||bank.run(loan,RESOLVE_WORK+1,|effect|{let result=source.projection_view_funded(&[],effect);RetainedWorkPoll::Complete(RetainedWorkOutcome{result,work:effect.performed_work()})}));assert_ne!(bank.take_admitted(),Some(false));assert_eq!(heap,(0,0));assert!(matches!(poll,RetainedWorkPoll::Complete(turn) if turn.result.is_err()));}
  close(root.borrow(),&mut index,&mut bank);super::driver::close_source(foreign,&mut bank);super::driver::close_source(root,&mut bank);
 }
 #[test]fn existing_pure_sources_keep_their_default_funded_projection(){
  struct Keyed;impl FieldProjectionSource for Keyed{fn projection_view(&self,_:&[usize])->Result<V<'_>,ValueError>{Ok(V::Map(1))}fn projection_key(&self,_:&[usize],index:usize)->Result<&str,ValueError>{if index==0{Ok("key")}else{Err(projection_path_error())}}}
  let law:serde_json::Value=serde_json::from_str(include_str!("funded-projection.json")).unwrap();let text=String::from("original");let keyed=Keyed;let mut bank=EffectBank::new(Wallet::new(grant(),1<<20));let loan=bank.loan(1,65536);
  let((poll,_),heap)=observe_retirement_allocations(||bank.run(loan,0,|effect|{let result=FieldProjectionSource::projection_view_funded(&text,&[],effect);RetainedWorkPoll::Complete(RetainedWorkOutcome{result,work:effect.performed_work()})}));assert_ne!(bank.take_admitted(),Some(false));let RetainedWorkPoll::Complete(turn)=poll else{panic!("pure field pending")};assert_eq!(turn.work,u128::from(law["pureWork"].as_u64().unwrap()));let Some(V::Text(view))=turn.result.unwrap() else{panic!("pure text")};assert_eq!(view.as_ptr(),text.as_ptr());assert_eq!(heap,(0,0));
  let((poll,_),heap)=observe_retirement_allocations(||bank.run(loan,0,|effect|{let result=keyed.projection_key_view_funded(&[],0,effect);RetainedWorkPoll::Complete(RetainedWorkOutcome{result,work:effect.performed_work()})}));assert_ne!(bank.take_admitted(),Some(false));let RetainedWorkPoll::Complete(turn)=poll else{panic!("pure key pending")};assert_eq!(turn.work,0);assert_eq!(turn.result.unwrap().unwrap().len(),3);assert_eq!(heap,(0,0));
 }
 #[test]fn nonzero_quote_requires_an_authored_funded_port(){
  struct MissingPort;impl FieldProjectionSource for MissingPort{fn projection_view(&self,_:&[usize])->Result<V<'_>,ValueError>{Ok(V::UInt(1))}fn projection_work_demand(&self,_:&[usize])->Result<u64,ValueError>{Ok(1)}}
  let source=MissingPort;let mut bank=EffectBank::new(Wallet::new(grant(),1<<20));let loan=bank.loan(1,65536);let((poll,_),heap)=observe_retirement_allocations(||bank.run(loan,1,|effect|{let result=source.projection_view_funded(&[],effect);RetainedWorkPoll::Complete(RetainedWorkOutcome{result,work:effect.performed_work()})}));
  assert_ne!(bank.take_admitted(),Some(false));assert_eq!(heap,(0,0));assert!(matches!(poll,RetainedWorkPoll::Complete(turn) if turn.work==0&&turn.result.is_err()));
 }
 #[test]fn reborrowed_breadth_first_index_matches_original_and_closes_prefixes(){
  let fixture:serde_json::Value=serde_json::from_str(include_str!("borrowed-index.json")).unwrap();
  for stop in [0usize,1,5,20,usize::MAX]{
   let root=GltfJson::Object(vec![("z".into(),GltfJson::Array(vec![GltfJson::Object(vec![("inner".into(),GltfJson::Null)]),GltfJson::Number(1.5)])),("a".into(),GltfJson::String(fixture["text"].as_str().unwrap().into())),("z".into(),GltfJson::Bool(true))]);
   let mut bank=EffectBank::new(Wallet::new(grant(),1<<28));let source=super::driver::admit(&mut bank,root);let foreign=super::driver::admit(&mut bank,GltfJson::Null);let mut index=JsonIndex::new();deny(&mut bank,|effect|index.step(source.borrow(),effect));
   for _ in 0..stop.min(100000){if index.ready(){break}turn(&mut bank,|effect|index.step(source.borrow(),effect));}
   if index.source.is_some(){let loan=bank.loan(1,65536);let((poll,_),heap)=observe_retirement_allocations(||bank.run(loan,4096,|effect|{let result=if index.ready(){index.view(foreign.borrow(),&[],effect).map(|_|RetainedCloneProgress::default())}else{index.step(foreign.borrow(),effect)};RetainedWorkPoll::Complete(RetainedWorkOutcome{result,work:effect.performed_work()})}));assert_ne!(bank.take_admitted(),Some(false));assert_eq!(heap,(0,0));assert!(matches!(poll,RetainedWorkPoll::Complete(turn) if turn.result.is_err()));}
   if stop==usize::MAX{assert!(index.ready());assert!(matches!(view(&mut bank,&index,source.borrow(),&[0]),V::List(7)));for(i,expected)in fixture["kinds"].as_array().unwrap().iter().enumerate(){assert!(matches!(view(&mut bank,&index,source.borrow(),&[0,i,0]),V::Enum(value) if u64::from(value)==expected.as_u64().unwrap()));}for(i,expected)in fixture["rootOrdinals"].as_array().unwrap().iter().enumerate(){assert!(matches!(view(&mut bank,&index,source.borrow(),&[0,0,5,i,1]),V::UInt(value) if value==expected.as_u64().unwrap()));}for(i,expected)in fixture["arrayOrdinals"].as_array().unwrap().iter().enumerate(){assert!(matches!(view(&mut bank,&index,source.borrow(),&[0,1,4,i]),V::UInt(value) if value==expected.as_u64().unwrap()));}assert!(matches!(view(&mut bank,&index,source.borrow(),&[0,4,5,0,1]),V::UInt(6)));let GltfJson::Object(members)=source.borrow().get() else{panic!("fixture object")};for(i,expected)in fixture["rootNames"].as_array().unwrap().iter().enumerate(){let V::Text(name)=view(&mut bank,&index,source.borrow(),&[0,0,5,i,0]) else{panic!("member name")};assert_eq!(name,expected.as_str().unwrap());assert_eq!(name.as_ptr(),members[i].0.as_ptr());}}
   close(source.borrow(),&mut index,&mut bank);super::driver::close_source(foreign,&mut bank);super::driver::close_source(source,&mut bank);
  }
 }
 #[test]fn prepared_document_matches_mesh_and_multiple_nested_metadata_records_and_pack_bytes(){
  use crate::standards::v2_0::subsets::any::schema::snapshot::{GltfMesh,GltfMorphTarget,GltfPrimitive};
  use crate::standards::v2_0::subsets::any::io::binary::snapshot::owned_pack::{ResolvedBuffer,Snapshot};
  let fixture:serde_json::Value=serde_json::from_str(include_str!("borrowed-composite.json")).unwrap();let entries=|rows:&serde_json::Value|rows.as_array().unwrap().iter().map(|row|(row[0].as_str().unwrap().to_owned(),row[1].as_u64().unwrap() as usize)).collect::<Vec<_>>();
  let mut snapshot=GltfSnapshot::default();snapshot.buffers.push(fixture["buffer"].as_array().unwrap().iter().map(|value|value.as_u64().unwrap() as u8).collect());snapshot.document.asset.extras=Some(GltfJson::Object(vec![("z".into(),GltfJson::Array(vec![GltfJson::Null,GltfJson::String(fixture["assetLabel"].as_str().unwrap().into())])),("z".into(),GltfJson::Bool(true))]));
  let primitive_value=GltfPrimitive{attributes:entries(&fixture["attributes"]),targets:vec![GltfMorphTarget(entries(&fixture["morph"]))],extras:Some(GltfJson::Array(vec![GltfJson::Object(vec![("name".into(),GltfJson::String(fixture["primitiveLabel"].as_str().unwrap().into()))]),GltfJson::Number(1.5)])),..Default::default()};snapshot.document.meshes.push(GltfMesh{primitives:vec![primitive_value],..Default::default()});snapshot.document.extras=Some(GltfJson::Object(vec![("label".into(),GltfJson::String(fixture["documentLabel"].as_str().unwrap().into())),("empty".into(),GltfJson::Array(Vec::new()))]));
  let mut bank=EffectBank::new(Wallet::new(grant(),1<<28));let source=super::driver::admit(&mut bank,snapshot);let mut a=build(asset(source.borrow()),&mut bank);let mut p=build(primitive(source.borrow()),&mut bank);let mut d=build(document(source.borrow()),&mut bank);
  assert!(Prepared::new(source.borrow(),&d,&p,&a).is_err());{let prepared=Prepared::new(source.borrow(),&a,&p,&d).unwrap();let semio_framework_dsl_record::FieldValue::Record(projected)=materialize(&mut bank,&prepared,source.borrow(),&mut Vec::new()) else{panic!("snapshot record")};let original=source.borrow().get();let reference=Snapshot{schema:original.schema.clone(),document:original.document.clone(),buffers:original.buffers.iter().map(|bytes|ResolvedBuffer{bytes:bytes.clone()}).collect(),source_form:original.source_form};let expected=reference.__dsl_to_record();assert_eq!(projected,expected);assert_eq!(store::pack_rt::encode_document(&Snapshot::__dsl_spec(),&projected,&Default::default()).unwrap(),store::pack_rt::encode_document(&Snapshot::__dsl_spec(),&expected,&Default::default()).unwrap());}
  close(asset(source.borrow()),&mut a,&mut bank);close(primitive(source.borrow()),&mut p,&mut bank);close(document(source.borrow()),&mut d,&mut bank);super::driver::close_source(source,&mut bank);
 }
 #[test]fn deep_paths_refuse_before_unbounded_reconstruction_and_close(){
  let mut root=GltfJson::Null;for _ in 0..=MAX_DEPTH{root=GltfJson::Array(vec![root]);}
  let mut bank=EffectBank::new(Wallet::new(grant(),1<<28));let source=super::driver::admit(&mut bank,root);let mut index=JsonIndex::new();let mut refused=false;
  for _ in 0..100000{let loan=bank.loan(1,65536);let((poll,_),heap)=observe_retirement_allocations(||bank.run(loan,4096,|effect|{let result=index.step(source.borrow(),effect);RetainedWorkPoll::Complete(RetainedWorkOutcome{result,work:effect.performed_work()})}));assert_ne!(bank.take_admitted(),Some(false));let RetainedWorkPoll::Complete(outcome)=poll else{panic!("depth turn pending")};match outcome.result{Ok(progress)=>bank.post(progress,loan,heap),Err(_)=>{assert_eq!(heap,(0,0));refused=true;break}}}
  assert!(refused);close(source.borrow(),&mut index,&mut bank);super::driver::close_source(source,&mut bank);
 }

}
