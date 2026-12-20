//! 🪜️ Funded in-place execution of a keyed list plan: one quoted cursor step per turn, carried rows in funded custody, displaced and abandoned rows retired through the paid close ladder.
use super::{Done,Flight,Reply,RetainedFieldPreparation,conclude,retained_routed,retained_mutation_demand_fits,settle,RetainedListEdits,RetainedListPlace,RetainedListPlan,RetainedListRefusal,RetainedListTake};
use semio_framework_value::{OriginalRetirementCloseLoan,OriginalRetirementFailure,OriginalRetirementOutcome,OriginalRetirementPoll,RetainedAllocationEffect,RetainedWorkOutcome,RetirementDemand,RetirementPollExit,ValueError,ValueRefusalKind};
use semio_framework_value::retained_clone::{RetainedClone,RetainedCloneClose,RetainedCloneGrant,RetainedCloneProgress,RetainedCloneStep};
use super::patch::{RetainedRowPatch,RetainedRowPatchApply};
use super::super::ApplyCapability;
use semio_framework_value::retirement::RetireOwned;
use semio_framework_value_persistent::list::{PagedList,PagedListEditCursor,PagedListEditFailure,PagedListEditOutcome};
use std::mem::size_of;

fn invalid(reason:&'static str)->ValueError{ValueError::literal(ValueRefusalKind::InvariantViolated,reason)}
fn outcome(result:Result<Option<RetainedCloneProgress>,ValueError>,work:u128)->RetainedWorkOutcome<Option<RetainedCloneProgress>,ValueError>{RetainedWorkOutcome{result,work}}

/// 🕳️ The plan of a closing editor, which never reads a coordinate.
struct NoEdits;
impl RetainedListEdits for NoEdits{
 fn removed_len(&self)->usize{0}
 fn removed(&self,_:usize)->usize{0}
 fn moved_len(&self)->usize{0}
 fn moved(&self,_:usize)->(usize,usize){(0,0)}
 fn inserted_len(&self)->usize{0}
 fn inserted(&self,_:usize)->usize{0}
}

/// 🗄️ A list the editor can change one quoted step at a time; every step quotes its copy, capacity, release and Work before it runs.
pub trait RetainedListStore<R>{
 /// 🧭️ The position of one in-flight removal or insertion.
 type Cursor;
 fn len(&self)->usize;
 fn row(&self,at:usize)->Option<&R>;
 /// ✂️ A removal of the row at `at` that ends with the row in the caller's slot.
 fn remove_cursor(&self,at:usize)->Self::Cursor;
 /// 📌️ An insertion of the slot's row at `at` that ends with the slot empty.
 fn insert_cursor(&self,at:usize)->Self::Cursor;
 fn finished(cursor:&Self::Cursor)->bool;
 fn step_demand(&self,cursor:&Self::Cursor,slot:&Option<R>)->Result<RetirementDemand,ValueError>;
 fn step_work_demand(&self,cursor:&Self::Cursor,slot:&Option<R>)->Result<u64,ValueError>;
 /// 🔎️ Quotes the Work of lending the row at `at` for an in-place edit.
 fn row_work_demand(&self,at:usize)->Result<u64,ValueError>;
 /// 🪡️ Lends the row at `at` mutably for exactly the quoted Work, or lends nothing when `maximum` does not cover it; returns the Work performed.
 fn row_mut_step(&mut self,at:usize,maximum:u64)->Result<(Option<&mut R>,u128),ValueError>;
 /// 🎬️ Performs exactly the quoted step, or returns `None` and changes nothing when the grant does not admit it.
 fn step(&mut self,cursor:&mut Self::Cursor,slot:&mut Option<R>,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<RetainedCloneProgress>,ValueError>;
}

fn edit_refusal(failure:PagedListEditFailure)->ValueError{match failure{
 PagedListEditFailure::Edit(error)=>ValueError::literal(ValueRefusalKind::InvariantViolated,error.reason),
 PagedListEditFailure::Allocation{..}=>ValueError::literal(ValueRefusalKind::AllocationFailed,"paged list edit allocation refused"),
 PagedListEditFailure::Work(error)=>error,
}}
fn lookup_refusal(error:semio_framework_value_persistent::list::PagedListError)->ValueError{ValueError::literal(ValueRefusalKind::InvariantViolated,error.reason)}
/// 📖️ A paged list shifts one slot per step through its own edit cursor.
impl<R,const N:usize> RetainedListStore<R> for PagedList<R,N>{
 type Cursor=PagedListEditCursor;
 fn len(&self)->usize{PagedList::len(self)}
 fn row(&self,at:usize)->Option<&R>{self.get(at)}
 fn remove_cursor(&self,at:usize)->PagedListEditCursor{PagedListEditCursor::remove(at,PagedList::len(self))}
 fn insert_cursor(&self,at:usize)->PagedListEditCursor{PagedListEditCursor::insert(at,PagedList::len(self))}
 fn finished(cursor:&PagedListEditCursor)->bool{cursor.is_finished()}
 fn row_work_demand(&self,at:usize)->Result<u64,ValueError>{self.get_source_work_demand(at).map_err(lookup_refusal)}
 fn row_mut_step(&mut self,at:usize,maximum:u64)->Result<(Option<&mut R>,u128),ValueError>{let turn=self.get_mut_source_step(at,maximum);let work=u128::from(turn.work);turn.result.map(|row|(row,work)).map_err(lookup_refusal)}
 fn step_demand(&self,cursor:&PagedListEditCursor,slot:&Option<R>)->Result<RetirementDemand,ValueError>{cursor.step_demand(self,slot).map_err(edit_refusal)}
 fn step_work_demand(&self,cursor:&PagedListEditCursor,slot:&Option<R>)->Result<u64,ValueError>{cursor.step_work_demand(self,slot).map_err(edit_refusal)}
 fn step(&mut self,cursor:&mut PagedListEditCursor,slot:&mut Option<R>,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<RetainedCloneProgress>,ValueError>{
  match cursor.step(self,slot,effect){
   semio_framework_value::RetainedWorkPoll::Complete(turn)=>outcome(turn.result.map_err(edit_refusal).map(|step|match step{PagedListEditOutcome::Denied=>None,PagedListEditOutcome::Ready(step)=>Some(RetainedCloneProgress{copied_items:usize::from(step.progress.progressed),copied_bytes:step.progress.placed_bytes,retained_capacity_bytes:step.progress.allocated_bytes,released_bytes:step.progress.released_allocation_bytes})}),turn.work),
   semio_framework_value::RetainedWorkPoll::Pending{work}=>outcome(Err(invalid("paged list edit cannot pend")),work),
  }
 }
}

/// 🧭️ One vector shift is a single quoted step: growth by a fresh exact buffer, a removal or an insertion of one row.
/// A vector has no stepwise shift of its own, so its quote is the exact memmove: `(rows moved + 1) * size_of::<R>()` copy bytes and one Work unit per moved row.
pub struct RetainedVecEdit{insertion:bool,at:usize,len:usize,done:bool}
fn vec_quote<R>(list:&Vec<R>,cursor:&RetainedVecEdit,slot:&Option<R>)->Result<(RetirementDemand,u64),ValueError>{
 if cursor.done{return Ok(Default::default())}
 if cursor.len!=list.len(){return Err(invalid("vector edit length changed"))}
 let size=size_of::<R>();let head=size_of::<Option<R>>()+size_of::<usize>();
 let step=|moved:usize|Ok((RetirementDemand{copy_bytes:(moved+1)*size+head,depth:1,..Default::default()},1+moved as u64));
 if cursor.insertion{
  if cursor.at>cursor.len||slot.is_none(){return Err(invalid("vector insertion lost its row or index"))}
  if size!=0&&list.capacity()==cursor.len{return Ok((RetirementDemand{copy_bytes:cursor.len*size+head,capacity_bytes:(cursor.len+1)*size,release_bytes:list.capacity()*size,depth:1},1+cursor.len as u64))}
  step(cursor.len-cursor.at)
 }else{
  if cursor.at>=cursor.len||slot.is_some(){return Err(invalid("vector removal index is outside its list or its slot is occupied"))}
  step(cursor.len-1-cursor.at)
 }
}
/// 📚️ A vector shifts with one funded memmove per step; growth replaces the buffer by one exact allocation so that the receipt is the physical allocation and release.
impl<R> RetainedListStore<R> for Vec<R>{
 type Cursor=RetainedVecEdit;
 fn len(&self)->usize{Vec::len(self)}
 fn row(&self,at:usize)->Option<&R>{self.get(at)}
 fn remove_cursor(&self,at:usize)->RetainedVecEdit{RetainedVecEdit{insertion:false,at,len:Vec::len(self),done:false}}
 fn insert_cursor(&self,at:usize)->RetainedVecEdit{RetainedVecEdit{insertion:true,at,len:Vec::len(self),done:false}}
 fn finished(cursor:&RetainedVecEdit)->bool{cursor.done}
 fn row_work_demand(&self,at:usize)->Result<u64,ValueError>{if at<Vec::len(self){Ok(1)}else{Err(invalid("vector lookup index exceeds its list"))}}
 fn row_mut_step(&mut self,at:usize,maximum:u64)->Result<(Option<&mut R>,u128),ValueError>{if at>=Vec::len(self){return Err(invalid("vector lookup index exceeds its list"))}if maximum<1{return Ok((None,0))}Ok((self.get_mut(at),1))}
 fn step_demand(&self,cursor:&RetainedVecEdit,slot:&Option<R>)->Result<RetirementDemand,ValueError>{vec_quote(self,cursor,slot).map(|quote|quote.0)}
 fn step_work_demand(&self,cursor:&RetainedVecEdit,slot:&Option<R>)->Result<u64,ValueError>{vec_quote(self,cursor,slot).map(|quote|quote.1)}
 fn step(&mut self,cursor:&mut RetainedVecEdit,slot:&mut Option<R>,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<RetainedCloneProgress>,ValueError>{
  let (demand,quote)=match vec_quote(self,cursor,slot){Ok(quote)=>quote,Err(error)=>return outcome(Err(error),0)};
  if cursor.done{return outcome(Ok(Some(Default::default())),0)}
  if effect.maximum_work_units()==0||!retained_mutation_demand_fits(demand,effect.grant())||effect.remaining_work_units().map_or(true,|left|left<quote){return outcome(Ok(None),0)}
  let work=u128::from(quote);
  match effect.performed(quote){Ok(true)=>{},Ok(false)=>return outcome(Err(ValueError::literal(ValueRefusalKind::WorkLimit,"vector edit exceeded its original Work")),work),Err(error)=>return outcome(Err(error),work)}
  let mut progress=RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()};
  let result=(||{
   if cursor.insertion&&demand.capacity_bytes!=0{
    if effect.actual().is_some(){return Err(invalid("vector growth marker occupied"))}
    *effect.actual()=Some(0);let mut next:Vec<R>=Vec::new();
    if next.try_reserve_exact(cursor.len+1).is_err(){return Err(ValueError::literal(ValueRefusalKind::AllocationFailed,"vector growth refused"))}
    let actual=next.capacity()*size_of::<R>();*effect.actual()=Some(actual);
    if actual!=demand.capacity_bytes{return Err(invalid("vector growth missed its quote"))}
    next.append(self);std::mem::swap(self,&mut next);progress.retained_capacity_bytes=actual;progress.released_bytes=demand.release_bytes;drop(next);
   }else if cursor.insertion{
    let row=slot.take().ok_or_else(||invalid("vector insertion lost its row"))?;self.insert(cursor.at,row);cursor.len+=1;cursor.done=true;
   }else{
    *slot=Some(self.remove(cursor.at));cursor.len-=1;cursor.done=true;
   }
   Ok(Some(progress))
  })();
  outcome(result,work)
 }
}

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
enum Phase{Stage,Fill,Take,Place,Release,Done}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
enum Which{Slot,Staged,Custody(usize)}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
enum Action{Stage,Fill(usize),Edit,Stow(usize),Fetch,Begin(Which),Step,Release,Await(usize)}

/// 🪜️ Executes one validated plan in place: takes highest base index first, places lowest final index first, holds relocated rows in a funded custody and hands every abandoned row to the paid close ladder.
/// The caller funds each turn with exactly the quoted demand and Work; a turn the grant does not admit changes nothing.
pub struct RetainedListEditor<R:RetireOwned,S:RetainedListStore<R>>{
 phase:Phase,carried:usize,filled:usize,custody:Vec<Option<R>>,slot:Option<R>,staged:Option<R>,cursor:Option<S::Cursor>,
 take:Option<(usize,RetainedListTake)>,place:Option<(usize,RetainedListPlace)>,previous_take:Option<usize>,previous_place:Option<usize>,
 sweep:usize,retirement:RetainedCloneClose,closing:bool,flight:Flight,
}
impl<R:RetireOwned,S:RetainedListStore<R>> RetainedListEditor<R,S>{
 /// 🌱️ Validates the delta against the base length before any write; owns nothing yet.
 pub fn new<E:RetainedListEdits+?Sized>(plan:&RetainedListPlan<'_,E>)->Result<Self,RetainedListRefusal>{
  plan.validate()?;
  let carried=plan.moved_len();
  let mut editor=Self{phase:if carried==0{Phase::Take}else{Phase::Stage},carried,filled:0,custody:Vec::new(),slot:None,staged:None,cursor:None,take:None,place:None,previous_take:None,previous_place:None,sweep:0,retirement:Default::default(),closing:false,flight:Default::default()};
  editor.reselect(plan);Ok(editor)
 }
 fn slot_bytes()->usize{size_of::<Option<R>>()}
 fn custody_bytes(&self)->usize{self.custody.capacity().saturating_mul(Self::slot_bytes())}
 fn reselect<E:RetainedListEdits+?Sized>(&mut self,plan:&RetainedListPlan<'_,E>){loop{match self.phase{
  Phase::Take=>{if self.take.is_none(){self.take=plan.next_take(self.previous_take)}if self.take.is_none(){self.phase=Phase::Place;continue}break}
  Phase::Place=>{if self.place.is_none(){self.place=plan.next_place(self.previous_place)}if self.place.is_none(){self.phase=Phase::Release;continue}break}
  Phase::Release=>{if self.custody_bytes()==0{self.phase=Phase::Done}break}
  _=>break,
 }}}
 /// 🕳️ The inserted row the place phase waits for, until the caller stages it.
 pub fn needs_inserted(&self)->Option<usize>{match(self.phase,self.place){(Phase::Place,Some((_,RetainedListPlace::Inserted{inserted})))if !self.closing&&self.slot.is_none()&&self.cursor.is_none()&&self.staged.is_none()=>Some(inserted),_=>None}}
 /// 📥️ Hands the awaited inserted row to the editor, which owns and retires it from now on.
 pub fn stage_inserted(&mut self,row:R)->Result<(),R>{if self.needs_inserted().is_some(){self.staged=Some(row);Ok(())}else{Err(row)}}
 pub fn finished(&self)->bool{self.phase==Phase::Done}
 fn made_cursor(&self,store:&S)->Result<S::Cursor,ValueError>{
  match(self.phase,self.take,self.place){(Phase::Take,Some((at,_)),_)=>Ok(store.remove_cursor(at)),(Phase::Place,_,Some((at,_)))=>Ok(store.insert_cursor(at)),_=>Err(invalid("list editor has no selected edit"))}
 }
 fn select(&self,store:Option<&S>,body:usize)->Result<(Action,RetirementDemand,u64),ValueError>{
  let slot=Self::slot_bytes();let word=size_of::<usize>();let vector=size_of::<Vec<Option<R>>>()+word;
  let retire=|present:bool|Ok::<_,ValueError>((self.retirement.next_owner_demands::<R>(present,&None,body)?,self.retirement.next_owner_work::<R>(present,&None,body)?));
  if self.closing{return if !self.retirement.is_empty(){let(d,w)=retire(false)?;Ok((Action::Step,d,w))}
   else if self.slot.is_some(){let(d,w)=retire(true)?;Ok((Action::Begin(Which::Slot),d,w))}
   else if self.staged.is_some(){let(d,w)=retire(true)?;Ok((Action::Begin(Which::Staged),d,w))}
   else if let Some(i)=self.custody[self.sweep.min(self.custody.len())..].iter().position(Option::is_some){let(d,w)=retire(true)?;Ok((Action::Begin(Which::Custody(self.sweep+i)),d,w))}
   else if self.custody_bytes()!=0{Ok((Action::Release,RetirementDemand{copy_bytes:vector,release_bytes:self.custody_bytes(),depth:1,..Default::default()},1))}
   else{Err(invalid("list editor close is already terminal"))}}
  let store=store.ok_or_else(||invalid("list editor edit needs its list"))?;
  match self.phase{
   Phase::Stage=>Ok((Action::Stage,RetirementDemand{copy_bytes:vector,capacity_bytes:self.carried*slot,depth:1,..Default::default()},1)),
   Phase::Fill=>{let n=(self.carried-self.filled).min((body/slot.max(1)).max(1));Ok((Action::Fill(n),RetirementDemand{copy_bytes:n*slot+word,depth:1,..Default::default()},1))}
   Phase::Take=>{let(at,take)=self.take.ok_or_else(||invalid("list editor lost its take"))?;
    if !self.retirement.is_empty(){let(d,w)=retire(false)?;return Ok((Action::Step,d,w))}
    if self.cursor.as_ref().is_some_and(S::finished)&&self.slot.is_some(){return match take{
     RetainedListTake::Remove=>{let(d,w)=retire(true)?;Ok((Action::Begin(Which::Slot),d,w))}
     RetainedListTake::Carry{moved}=>Ok((Action::Stow(moved),RetirementDemand{copy_bytes:2*slot+word,depth:1,..Default::default()},1)),
    }}
    let made;let cursor=match &self.cursor{Some(cursor)=>cursor,None=>{made=store.remove_cursor(at);&made}};
    Ok((Action::Edit,store.step_demand(cursor,&self.slot)?,store.step_work_demand(cursor,&self.slot)?))}
   Phase::Place=>{let(at,place)=self.place.ok_or_else(||invalid("list editor lost its place"))?;
    if self.cursor.is_none()&&self.slot.is_none(){return match place{
     RetainedListPlace::Inserted{inserted}=>if self.staged.is_some(){Ok((Action::Fetch,RetirementDemand{copy_bytes:2*slot+word,depth:1,..Default::default()},1))}else{Ok((Action::Await(inserted),Default::default(),0))},
     RetainedListPlace::Carried{..}=>Ok((Action::Fetch,RetirementDemand{copy_bytes:2*slot+word,depth:1,..Default::default()},1)),
    }}
    let made;let cursor=match &self.cursor{Some(cursor)=>cursor,None=>{made=store.insert_cursor(at);&made}};
    Ok((Action::Edit,store.step_demand(cursor,&self.slot)?,store.step_work_demand(cursor,&self.slot)?))}
   Phase::Release=>Ok((Action::Release,RetirementDemand{copy_bytes:vector,release_bytes:self.custody_bytes(),depth:1,..Default::default()},1)),
   Phase::Done=>Err(invalid("list editor is finished")),
  }
 }
 /// 📏️ Quotes the next turn exactly; an awaited inserted row is a refusal until it is staged.
 pub fn demand<E:RetainedListEdits+?Sized>(&self,store:&S,_plan:&RetainedListPlan<'_,E>,body:usize)->Result<RetirementDemand,ValueError>{
  match self.select(Some(store),body)?{(Action::Await(_),..)=>Err(invalid("list editor awaits its inserted row")),(_,demand,_)=>Ok(demand)}
 }
 /// ⛽️ Quotes the Work the same turn performs.
 pub fn work_demand<E:RetainedListEdits+?Sized>(&self,store:&S,_plan:&RetainedListPlan<'_,E>,body:usize)->Result<u64,ValueError>{
  match self.select(Some(store),body)?{(Action::Await(_),..)=>Err(invalid("list editor awaits its inserted row")),(_,_,work)=>Ok(work)}
 }
 /// 🛑️ Stops the plan; every row the editor still holds retires through the paid close ladder, and rows already in the list stay there.
 pub fn begin_close(&mut self){self.closing=true;self.cursor=None;}
 /// 🪪️ Reports that the selected retirement needs its original Birth before the effect; native rows never do.
 pub fn requires_original_birth(&self)->bool{self.flight.idle()&&!self.retirement.is_empty()&&self.retirement.requires_original_birth()}
 /// 🪢️ Reports that the selected retirement, or the pending original action, runs under the original close controller; native rows never do.
 pub fn requires_original_control(&self)->bool{if let Some(loaned)=self.flight.loaned(){return loaned}!self.retirement.is_empty()&&self.retirement.requires_original_control()}
 /// 👶️ Settles the selected retirement's original Birth on its own original turn before its effect runs.
 pub fn original_birth_step(&mut self,original:&mut OriginalRetirementCloseLoan<'_>,grant:RetainedCloneGrant)->OriginalRetirementPoll{self.retirement.step_original_birth(original,grant)}
 /// 💤️ Reports that no original action is pending recovery.
 pub fn settled(&self)->bool{self.flight.idle()}
 pub fn terminal_is_empty(&self)->bool{self.slot.is_none()&&self.staged.is_none()&&self.custody.iter().all(Option::is_none)&&self.custody_bytes()==0&&self.retirement.is_empty()&&self.flight.idle()}
 /// 🧳️ Borrows every row the editor currently owns outside the list, for ownership checks.
 pub fn held(&self)->impl Iterator<Item=&R>{self.slot.iter().chain(self.staged.iter()).chain(self.custody.iter().flatten())}
 /// 🎬️ Performs one quoted turn of the plan, or of the close ladder once closing began, and records it in the caller's reply; a retirement that runs under the original close controller receives the loan and may pend, and its recovery turn re-enters here with `recover`.
 pub fn advance<'r,E:RetainedListEdits+?Sized>(&mut self,store:&mut S,plan:&RetainedListPlan<'_,E>,body:usize,original:Option<&mut OriginalRetirementCloseLoan<'_>>,effect:&mut RetainedAllocationEffect<'_>,reply:Reply<'r>,recover:bool)->Result<Done<'r>,ValueError>{self.advance_inner(Some(store),plan,body,original,effect,reply,recover)}
 /// 📏️ Quotes the next turn of the close ladder exactly; it needs neither the list nor the plan.
 pub fn close_demand(&self,body:usize)->Result<RetirementDemand,ValueError>{if !self.closing{return Err(invalid("list editor closure not started"))}self.select(None,body).map(|quote|quote.1)}
 /// ⛽️ Quotes the Work the same close turn performs.
 pub fn close_work_demand(&self,body:usize)->Result<u64,ValueError>{if !self.closing{return Err(invalid("list editor closure not started"))}self.select(None,body).map(|quote|quote.2)}
 /// 🧯️ Performs one quoted turn of the close ladder without the list or the plan; a closing editor never edits.
 pub fn advance_close<'r>(&mut self,body:usize,original:Option<&mut OriginalRetirementCloseLoan<'_>>,effect:&mut RetainedAllocationEffect<'_>,reply:Reply<'r>,recover:bool)->Result<Done<'r>,ValueError>{
  if !self.closing{return Err(invalid("list editor closure not started"))}
  self.advance_inner::<NoEdits>(None,&RetainedListPlan::new(&NoEdits,0),body,original,effect,reply,recover)
 }
 fn advance_inner<'r,E:RetainedListEdits+?Sized>(&mut self,mut store:Option<&mut S>,plan:&RetainedListPlan<'_,E>,body:usize,mut original:Option<&mut OriginalRetirementCloseLoan<'_>>,effect:&mut RetainedAllocationEffect<'_>,reply:Reply<'r>,recover:bool)->Result<Done<'r>,ValueError>{
  let base=effect.performed_work();let mut work:u128=0;
  let result:Result<RetainedCloneStep,RetirementPollExit>=(||{
   let mut progress=RetainedCloneProgress::default();let mut route:u8=0;let mut quoted=RetirementDemand::default();
   let action=if recover{
    route=self.flight.route().ok_or_else(||invalid("list editor has no original action"))?;
    Action::Step
   }else{
    if !self.flight.idle(){return Err(invalid("list editor requires recovery").into())}
    if self.phase==Phase::Done&&!self.closing||self.closing&&self.terminal_is_empty(){return Ok(RetainedCloneStep::Complete(Default::default()))}
    let(action,demand,quote)=self.select(store.as_deref(),body)?;
    if matches!(action,Action::Await(_)){return Err(invalid("list editor awaits its inserted row").into())}
    if effect.maximum_work_units()==0||!retained_mutation_demand_fits(demand,effect.grant())||effect.remaining_work_units()?<quote{return Ok(RetainedCloneStep::Progress(Default::default()))}
    progress=RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()};quoted=demand;
    action
   };
   let slot=Self::slot_bytes();
   match action{
    Action::Stage=>{work=1;
     if effect.actual().is_some(){return Err(invalid("list editor custody marker occupied").into())}
     *effect.actual()=Some(0);
     if self.custody.try_reserve_exact(self.carried).is_err(){return Err(ValueError::literal(ValueRefusalKind::AllocationFailed,"list editor custody refused").into())}
     let actual=self.custody.capacity()*slot;*effect.actual()=Some(actual);progress.retained_capacity_bytes=actual;
     if actual!=quoted.capacity_bytes{return Err(invalid("list editor custody missed its quote").into())}
     self.phase=Phase::Fill;
    },
    Action::Fill(n)=>{work=1;for _ in 0..n{self.custody.push(None)}self.filled+=n;if self.filled==self.carried{self.phase=Phase::Take}},
    Action::Edit=>{
     let store=store.as_deref_mut().ok_or_else(||invalid("list editor edit needs its list"))?;
     if self.cursor.is_none(){self.cursor=Some(self.made_cursor(&*store)?)}
     let cursor=self.cursor.as_mut().ok_or_else(||invalid("list editor lost its cursor"))?;
     let turn=store.step(cursor,&mut self.slot,effect);work+=turn.work;
     match turn.result?{Some(receipt)=>progress=receipt,None=>return Ok(RetainedCloneStep::Progress(Default::default()))}
     if self.phase==Phase::Place&&self.cursor.as_ref().is_some_and(S::finished)&&self.slot.is_none(){self.previous_place=self.place.take().map(|(at,_)|at);self.cursor=None}
    },
    Action::Stow(moved)=>{work=1;let at=self.take.take().map(|(at,_)|at).ok_or_else(||invalid("list editor lost its take"))?;
     if self.custody[moved].is_some(){return Err(invalid("list editor custody slot is occupied").into())}
     self.custody[moved]=self.slot.take();self.previous_take=Some(at);self.cursor=None;
    },
    Action::Fetch=>{work=1;let(at,place)=self.place.ok_or_else(||invalid("list editor lost its place"))?;
     self.slot=match place{RetainedListPlace::Inserted{..}=>self.staged.take(),RetainedListPlace::Carried{moved}=>self.custody[moved].take()};
     if self.slot.is_none(){return Err(invalid("list editor has no row to place").into())}
     self.cursor=Some(store.as_deref().ok_or_else(||invalid("list editor edit needs its list"))?.insert_cursor(at));
    },
    Action::Begin(which)=>{
     let turn=match which{Which::Slot=>self.retirement.begin_granted(&mut self.slot,effect),Which::Staged=>self.retirement.begin_granted(&mut self.staged,effect),Which::Custody(i)=>{self.sweep=i;self.retirement.begin_granted(&mut self.custody[i],effect)}};
     work+=turn.work;
     match turn.result.map_err(OriginalRetirementFailure::from)?{Some(step)=>progress=step.progress(),None=>return Ok(RetainedCloneStep::Progress(Default::default()))}
    },
    Action::Step=>{
     if !recover{
      if self.retirement.requires_original_birth(){return Err(invalid("list editor Birth must settle before effect").into())}
      route=if self.retirement.requires_original_control(){201}else{200};
      if route==201&&original.is_none(){return Err(invalid("list editor close requires original controller").into())}
     }
     let loan=if route==201{original.as_deref_mut()}else{None};
     let missing=||invalid("list editor original controller missing");
     let step=retained_routed!(self.flight,effect,recover,route,body,0,loan,work,|r| match route{
       200=>self.retirement.step_into(body,effect,r),
       201=>self.retirement.step_original_into(original.as_deref_mut().ok_or_else(missing)?,body,effect,r),
       _=>Err(invalid("list editor close route changed"))},
      match route{
       200=>self.retirement.recover_step_into(body,effect,r),
       201=>self.retirement.recover_step_original_into(original.as_deref_mut().ok_or_else(missing)?,body,effect,r),
       _=>Err(invalid("list editor close route changed"))})?;
     progress=step.progress()
    },
    Action::Release=>{work=1;let custody=std::mem::take(&mut self.custody);progress.released_bytes=custody.capacity()*slot;drop(custody);self.sweep=0;if !self.closing{self.phase=Phase::Done}},
    Action::Await(_)=>return Err(invalid("list editor awaits its inserted row").into()),
   }
   if self.retirement.is_empty()&&!self.closing&&self.phase==Phase::Take&&self.slot.is_none()&&self.cursor.as_ref().is_some_and(S::finished){self.previous_take=self.take.take().map(|(at,_)|at);self.cursor=None}
   if !self.closing{self.reselect(plan)}
   Ok(if self.closing&&self.terminal_is_empty()||!self.closing&&self.phase==Phase::Done{RetainedCloneStep::Complete(progress)}else{RetainedCloneStep::Progress(progress)})
  })();
  conclude(effect,base,result,work,|step|step.progress(),reply)
 }
}
/// 📥️ The inserted-row clone child hands its funded clone of the diff's row straight into the editor's staging slot.
impl<R:RetireOwned+RetainedClone,S:RetainedListStore<R>> RetainedListEditor<R,S>{
 /// 📏️ Quotes the exchange that moves the child's finished clone into the editor.
 pub fn stage_demand(&self,field:&RetainedFieldPreparation<R>)->Result<RetirementDemand,ValueError>{
  if self.needs_inserted().is_none(){return Err(invalid("list editor awaits no inserted row"))}
  field.exchange_demand()
 }
 /// ⛽️ Quotes the Work of the same exchange.
 pub fn stage_work_demand(&self)->u64{1}
 /// 🫱️ Moves the child's finished clone into the awaited slot in one quoted turn; a grant that does not admit it changes nothing.
 pub fn stage_from<'r>(&mut self,field:&mut RetainedFieldPreparation<R>,effect:&mut RetainedAllocationEffect<'_>,reply:Reply<'r,RetainedCloneStep,ValueError>)->Result<Done<'r,RetainedCloneStep,ValueError>,ValueError>{
  if self.needs_inserted().is_none(){return Err(invalid("list editor awaits no inserted row"))}
  field.take_into(&mut self.staged,effect,reply)
 }
}

/// 🩹️ Quotes one in-place modification turn: the row lookup plus one field exchange of the staged patch.
pub fn modify_work_demand<R,S:RetainedListStore<R>,P:RetainedRowPatch<R>>(store:&S,at:usize,apply:&RetainedRowPatchApply<R,P>)->Result<u64,ValueError>{
 store.row_work_demand(at)?.checked_add(apply.exchange_work_demand()?).ok_or_else(||invalid("modification work overflow"))
}
/// 📏️ Quotes the field exchange the same modification turn performs.
pub fn modify_demand<R,P:RetainedRowPatch<R>>(apply:&RetainedRowPatchApply<R,P>)->Result<RetirementDemand,ValueError>{apply.exchange_demand()}
/// 🩹️ Patches one field of the row at `at` in place: the lookup lends the row without a clone and the field header exchange runs under the caller's grant; a turn the grant does not admit changes nothing.
pub fn modify<R,S:RetainedListStore<R>,P:RetainedRowPatch<R>>(store:&mut S,at:usize,apply:&mut RetainedRowPatchApply<R,P>,capability:ApplyCapability,effect:&mut RetainedAllocationEffect<'_>)->OriginalRetirementOutcome{
 let base=effect.performed_work();let mut work:u128=0;
 let result:Result<RetainedCloneStep,OriginalRetirementFailure>=(||{
  let demand=apply.exchange_demand()?;let lookup=store.row_work_demand(at)?;let quote=modify_work_demand(&*store,at,&*apply)?;
  if effect.maximum_work_units()==0||!retained_mutation_demand_fits(demand,effect.grant())||effect.remaining_work_units()?<quote{return Ok(RetainedCloneStep::Progress(Default::default()))}
  let(row,spent)=store.row_mut_step(at,lookup)?;work+=spent;
  let row=row.ok_or_else(||invalid("modification lookup was not admitted"))?;
  let turn=apply.exchange(row,capability,effect.grant());work+=turn.work;
  Ok(turn.result?)
 })();
 settle(effect,base,result,work)
}


#[path="🔀️diff/🦀️.rs"] mod diff_apply;
pub use diff_apply::{RetainedKeyByteCursor,RetainedKeyBytes,RetainedListDiffApply,ListNest,RetainedNestedList,retained_pair_key_byte,retained_pair_key_byte_step,retained_pair_key_len};

impl<R:RetireOwned,S:RetainedListStore<R>> Drop for RetainedListEditor<R,S>{fn drop(&mut self){assert!(std::thread::panicking()||self.terminal_is_empty(),"list editor requires funded closure")}}

#[cfg(test)]
#[path="🧪️tests/🦀️.rs"] mod tests;
