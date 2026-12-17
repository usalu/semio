//! 🪟️ Source-bound physical worksheet indexing, retained independently of rendering.
use std::{mem::{ManuallyDrop, size_of}, sync::Arc};
use semio_framework_value::{OriginalRetirementFailure, RetainedAllocationEffect, RetireOwned, RetirementDemand, ValueError, ValueRefusalKind, retained_clone::{OriginalEffectReply as Reply, OriginalEffectReplyComplete as Complete, RetainedCloneProgress, RetainedCloneStep, retained_clone_grant_admits, ordered_map::{BoundedOrd, RetainedOrderedMap, RetainedOrderedMapInsertCursor, RetainedOrderedMapInsertGrant}}, retirement::{Leaf, arc_custody::ArcLease}};
use semio_s_artifact_stdio_xlsx_base_inferences::standards::v_ecma_376::subsets::base::schema::inferences::cell_address::{XlsxWorksheetAddress, XlsxWorksheetAuthority, worksheet_cells::{WorksheetCellCursor, WorksheetCellStatus}};
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::snapshot::XlsxSnapshot;

type Index = RetainedOrderedMap<u128, [usize; 3]>;
type Insertion = RetainedOrderedMapInsertCursor<u128, [usize; 3]>;
type StepReply<'a> = Reply<'a, RetainedCloneStep, OriginalRetirementFailure>;
type StepComplete<'a> = Complete<'a, RetainedCloneStep, OriginalRetirementFailure>;
const SCAN:u8=0; const INSERT:u8=1; const TAKE:u8=2; const CLOSE_BEGIN:u8=3; const CLOSE:u8=4; const READY:u8=5; const QUOTE:u8=6; const QUOTE_CLEAR:u8=7;
fn invalid(message:&'static str)->ValueError{ValueError::literal(ValueRefusalKind::InvariantViolated,message)}

#[derive(Clone,Copy)]
struct Scan(WorksheetCellCursor);
impl RetireOwned for Scan{
 type RetirementCursor=Leaf<Self>;
 fn retirement_seed(self)->Self::RetirementCursor{semio_framework_value::retirement::leaf(self)}
 fn controlled_retirement_supported()->bool{true}
 fn retirement_element_copy_bytes()->usize{size_of::<Self>()}
}

#[derive(Clone,Copy)]
struct InsertQuote(RetainedOrderedMapInsertGrant);
impl RetireOwned for InsertQuote{
 type RetirementCursor=Leaf<Self>;
 fn retirement_seed(self)->Self::RetirementCursor{semio_framework_value::retirement::leaf(self)}
 fn controlled_retirement_supported()->bool{true}
 fn retirement_element_copy_bytes()->usize{size_of::<Self>()}
}

#[derive(semio_framework_value::RetireOwned)]
#[doc(hidden)]
pub struct State<K:BoundedOrd+RetireOwned+Copy>{
 source:ArcLease<XlsxSnapshot>, address:XlsxWorksheetAddress, part:usize, generation:u64,
 cursor:Scan, map:Option<RetainedOrderedMap<K,[usize;3]>>, insertion:Option<RetainedOrderedMapInsertCursor<K,[usize;3]>>, pending:Option<(K,[usize;3])>,
 ordinal:u64, phase:u8, route:Option<u8>, quote:Option<InsertQuote>,
}

/// 🧳️ An unpublished physical index owns its exact snapshot and all partially inserted pages.
pub struct PhysicalWorksheetIndex{state:ManuallyDrop<State<u128>>,transferred:bool}
impl PhysicalWorksheetIndex{
 /// 📏️ Quotes the paid move of an authenticated worksheet and source into a fresh owner.
 pub fn birth_demand()->RetirementDemand{RetirementDemand{copy_bytes:size_of::<Self>()+size_of::<Option<Self>>(),depth:1,..Default::default()}}
 /// 🌱️ Admits the actual worksheet authority while retaining its original source allocation.
 pub fn birth(snapshot:&mut Option<Arc<XlsxSnapshot>>,authority:&mut Option<XlsxWorksheetAuthority>,generation:u64,output:&mut Option<Self>,effect:&mut RetainedAllocationEffect<'_>)->Result<Option<RetainedCloneProgress>,ValueError>{
  if output.is_some(){return Err(invalid("physical index output is occupied"))}
  let source=snapshot.as_ref().ok_or_else(||invalid("physical index source is absent"))?;
  if !authority.as_ref().ok_or_else(||invalid("physical index worksheet authority is absent"))?.matches_snapshot(source){return Err(invalid("physical index authority changed snapshot"))}
  let demand=Self::birth_demand();if !retained_clone_grant_admits(effect.grant(),demand)||effect.remaining_work_units()?<1{return Ok(None)}
  if !effect.performed(1)?{return Ok(None)}
  let source=snapshot.take().expect("validated snapshot");let (address,part)=authority.take().expect("validated authority").into_parts(&source).map_err(invalid)?;
  *output=Some(Self{state:ManuallyDrop::new(State{source:ArcLease::new(source),address,part,generation,cursor:Scan(WorksheetCellCursor::default()),map:Some(Index::new()),insertion:None,pending:None,ordinal:0,phase:SCAN,route:None,quote:None}),transferred:false});Ok(Some(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))
 }
 /// 🪪️ Checks the original source allocation and the selected generation for each turn.
 pub fn matches_source(&self,source:&Arc<XlsxSnapshot>,generation:u64)->bool{self.state.generation==generation&&self.state.source.0.as_ref().is_some_and(|original|Arc::ptr_eq(original,source))}
 /// 📏️ Quotes one bounded cursor, map insertion, transfer or close action.
 pub fn next_demand(&self,body:usize)->Result<(RetirementDemand,u64),ValueError>{
  let s=&*self.state;let insertion=||s.insertion.as_ref().ok_or_else(||invalid("physical index insertion is absent"));
  match s.phase{
   SCAN=>Ok((RetirementDemand{copy_bytes:size_of::<WorksheetCellCursor>()+size_of::<Option<(u128,[usize;3])>>()+size_of::<u64>(),depth:1,..Default::default()},1)),
   INSERT if s.insertion.is_none()=>Ok((RetirementDemand{copy_bytes:size_of::<Option<Insertion>>()+size_of::<Option<Index>>()+size_of::<Option<(u128,[usize;3])>>(),depth:1,..Default::default()},1)),
   INSERT => {
    let insertion = insertion()?;
    if insertion.refused_workspace_ready() {
     return Err(invalid("physical index insertion refused its unique path"));
    }
    if insertion.output_ready() {
     return Ok((insertion.take_output_demand(), 1));
    }
    if let Some(quote) = s.quote.as_ref() {
     return Ok((insertion.advance_demands(body, quote.0)?, insertion.advance_work_demand(body, quote.0)?));
    }
    Ok((RetirementDemand { copy_bytes: size_of::<Option<InsertQuote>>(), depth: 1, ..Default::default() }, 1))
   },
   QUOTE|QUOTE_CLEAR=>Ok((RetirementDemand{copy_bytes:size_of::<Option<InsertQuote>>(),depth:1,..Default::default()},1)),
   TAKE=>Ok((insertion()?.begin_close_demand(),insertion()?.begin_close_work_demand())),
   CLOSE_BEGIN|CLOSE=>{let i=insertion()?;if i.terminal_is_empty(){Ok((RetirementDemand{copy_bytes:size_of::<Option<Insertion>>(),depth:1,..Default::default()},1))}else{Ok((i.close_demands(body)?,i.close_work_demand(body)?))}},
   READY=>Ok((RetirementDemand::default(),0)),_=>Err(invalid("physical index phase is invalid")),
  }
 }
 /// 🚦️ Reports only physical completion; semantic worksheet validation is deliberately separate.
 pub fn physical_complete(&self)->bool{self.state.phase==READY&&self.state.route.is_none()}
 /// 📍️ Names the authenticated worksheet part this index was born for.
 pub fn worksheet_part(&self)->usize{self.state.part}
 /// 👁️ Reports whether a complete index may answer queries for exactly this original source, generation and worksheet part.
 pub fn serves(&self,source:&Arc<XlsxSnapshot>,generation:u64,part:usize)->bool{self.physical_complete()&&self.matches_source(source,generation)&&self.state.part==part}
 /// ⏭️ Advances one original paid action without retaining a reference into the snapshot.
 pub fn advance_into<'r>(&mut self,source:&Arc<XlsxSnapshot>,generation:u64,body:usize,effect:&mut RetainedAllocationEffect<'_>,reply:StepReply<'r>,recover:bool)->Result<StepComplete<'r>,ValueError>{
  if !self.matches_source(source,generation){return Err(invalid("physical index source or generation changed"))}
  if self.state.route.is_some()!=recover{return Err(invalid("physical index recovery route changed"))}
  if !recover{let(demand,work)=self.next_demand(body)?;if work==0{return Ok(reply.complete(Ok(RetainedCloneStep::Complete(Default::default()))))}if !retained_clone_grant_admits(effect.grant(),demand)||effect.remaining_work_units()?<work{return Ok(reply.complete(Ok(RetainedCloneStep::Progress(Default::default()))))}}
  let s=&mut *self.state;
  match s.phase{
   SCAN=>{
    if recover{return Err(invalid("physical scan has no pending callback"))}let demand=RetirementDemand{copy_bytes:size_of::<WorksheetCellCursor>()+size_of::<Option<(u128,[usize;3])>>()+size_of::<u64>(),depth:1,..Default::default()};
    if !effect.performed(1)?{return Ok(reply.complete(Ok(RetainedCloneStep::Progress(Default::default()))))}
    let root=source.xml_parts.get(s.part).and_then(|part|part.document.root.as_ref()).ok_or_else(||invalid("physical index worksheet root is absent"))?;
    let(_,status)=s.cursor.0.advance(root,1).map_err(invalid)?;
    match status{WorksheetCellStatus::Cell(cell)=>{let ordinal=s.ordinal;s.ordinal=ordinal.checked_add(1).ok_or_else(||invalid("physical index ordinal overflow"))?;let key=((cell.row as u128)<<96)|((cell.col as u128)<<64)|u128::from(ordinal);s.pending=Some((key,cell.path));s.phase=INSERT;},WorksheetCellStatus::Complete=>{s.cursor.0.sheet_data_index(root).map_err(invalid)?;s.phase=READY},_=>{}}
    Ok(reply.complete(Ok(RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))))
   },
   INSERT if s.insertion.is_none()=>{
    if recover{return Err(invalid("physical insertion birth has no pending callback"))}if !effect.performed(1)?{return Ok(reply.complete(Ok(RetainedCloneStep::Progress(Default::default()))))}let(key,path)=s.pending.take().ok_or_else(||invalid("physical index pending cell is absent"))?;let map=s.map.take().ok_or_else(||invalid("physical index map is absent"))?;s.insertion=Some(Insertion::new(map,key,path));Ok(reply.complete(Ok(RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:1,copied_bytes:size_of::<Option<Insertion>>()+size_of::<Option<Index>>()+size_of::<Option<(u128,[usize;3])>>(),..Default::default()}))))
   },
   INSERT if s.quote.is_none()&&!s.insertion.as_ref().expect("checked insertion").output_ready()=>{
    if recover{return Err(invalid("physical insertion quote has no recovery"))}if !effect.performed(1)?{return Ok(reply.complete(Ok(RetainedCloneStep::Progress(Default::default()))))}let q=s.insertion.as_ref().expect("checked insertion").next_advance_demands(body)?;s.quote=Some(InsertQuote(q));Ok(reply.complete(Ok(RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:1,copied_bytes:size_of::<Option<InsertQuote>>(),..Default::default()}))))
   },
   INSERT=>{
    let insertion = s.insertion.as_mut().expect("checked insertion");
    if insertion.output_ready() {
     if recover { return Err(invalid("physical insertion transfer has no recovery")); }
     let mut scope = reply.scope(&mut s.route, TAKE)?;
     drop(insertion.take_into(&mut s.map, effect, scope.borrow()?)?);
     s.phase = TAKE;
     return Ok(scope.forwarded());
    }
    let quote = s.quote.as_ref().ok_or_else(|| invalid("physical insertion quote is absent"))?.0;
    let mut scope = reply.scope(&mut s.route, INSERT)?;
    drop(if recover {
     insertion.recover_advance_into(body, quote, effect, scope.borrow()?)
    } else {
     insertion.advance_into(body, quote, effect, scope.borrow()?)
    }?);
    let complete = scope.forwarded();
    if s.route.is_none() { s.phase = QUOTE_CLEAR; }
    Ok(complete)
   },
   QUOTE|QUOTE_CLEAR=>{if recover{return Err(invalid("physical insertion quote release has no recovery"))}if !effect.performed(1)?{return Ok(reply.complete(Ok(RetainedCloneStep::Progress(Default::default()))))}s.quote=None;s.phase=INSERT;Ok(reply.complete(Ok(RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:1,copied_bytes:size_of::<Option<InsertQuote>>(),..Default::default()}))))},
   TAKE=>{if recover{return Err(invalid("physical insertion close has no recovery"))}let i=s.insertion.as_mut().ok_or_else(||invalid("physical index insertion is absent"))?;let mut scope=reply.scope(&mut s.route,CLOSE_BEGIN)?;drop(i.begin_close_into(effect,scope.borrow()?)?);s.phase=CLOSE;Ok(scope.forwarded())},
   CLOSE_BEGIN|CLOSE=>{let i=s.insertion.as_mut().ok_or_else(||invalid("physical index insertion is absent"))?;if i.terminal_is_empty(){if recover{return Err(invalid("physical insertion release has no recovery"))}if !effect.performed(1)?{return Ok(reply.complete(Ok(RetainedCloneStep::Progress(Default::default()))))}s.insertion=None;s.phase=SCAN;Ok(reply.complete(Ok(RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:1,copied_bytes:size_of::<Option<Insertion>>(),..Default::default()}))))}else{let mut scope=reply.scope(&mut s.route,CLOSE)?;drop(if recover{i.recover_close_into(body,effect,scope.borrow()?)}else{i.close_into(body,effect,scope.borrow()?)}?);Ok(scope.forwarded())}},
   READY=>Ok(reply.complete(Ok(RetainedCloneStep::Complete(Default::default())))),_=>Err(invalid("physical index phase is invalid")),
  }
 }
}
impl RetireOwned for PhysicalWorksheetIndex{
 type RetirementCursor=<State<u128> as RetireOwned>::RetirementCursor;
 fn retirement_ready(&self)->bool{self.state.route.is_none()}
 fn retirement_seed(mut self)->Self::RetirementCursor{self.transferred=true;unsafe{ManuallyDrop::take(&mut self.state)}.retirement_seed()}
 fn controlled_retirement_supported()->bool{State::<u128>::controlled_retirement_supported()}
 fn retirement_element_copy_bytes()->usize{size_of::<Self>()}
}
impl Drop for PhysicalWorksheetIndex{fn drop(&mut self){assert!(self.transferred||std::thread::panicking(),"physical worksheet index requires controlled retirement")}}

#[path = "window.rs"]
pub mod window;

#[cfg(test)]
#[path="🧪️tests/physical-owner.rs"]
mod tests;
