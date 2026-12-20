//! 🔀️ A keyed list delta applies through one funded owner: preflight reproduces the cold algebra's key and ordering refusals one quoted byte per turn, commit places the inserted rows from funded clone children and patches rows in place at their final index, and every frontier closes child first.
use super::{RetainedListEditor,RetainedListStore,modify,modify_demand,modify_work_demand};
use super::super::patch::{RetainedNestScan,RetainedPatchNest};
use super::super::{Done,Reply,Flight,RetainedFieldPreparation,RetainedRowPatch,RetainedRowPatchApply,RetainedDiagnosticPreparation,RetainedDiagnosticSpec,RetainedDiffApply,RetainedDiffFragment,RetainedDiffPreflightAdvance,RetainedListEdits,RetainedListPlan,RetainedListRefusal,conclude,native_child,retained_mutation_demand_fits,retained_routed,settle_value};
use semio_framework_mutation_diff::{ApplyCapability,ListDeltaView};
use semio_framework_replication_mutation::{MutationMessage,Severity};
use semio_framework_value::retained_clone::{RetainedClone,RetainedCloneClose,RetainedCloneGrant,RetainedCloneProgress,RetainedCloneRef,RetainedCloneStep};
use semio_framework_value::retirement::RetireOwned;
use semio_framework_value::{OriginalRetirementCloseLoan,OriginalRetirementFailure,OriginalRetirementOutcome,OriginalRetirementPoll,RetainedAllocationEffect,RetainedWorkOutcome,RetirementDemand,RetirementPollExit,ValueError,ValueRefusalKind};
use semio_framework_value_native_owned::native_decoding::NativeDecodeControl;
use semio_framework_value::paged::Utf8Text;
use std::marker::PhantomData;
use std::mem::{size_of,ManuallyDrop};
use std::task::Poll;

fn invalid(reason:&'static str)->ValueError{ValueError::literal(ValueRefusalKind::InvariantViolated,reason)}
const SCAN_BYTES:usize=size_of::<Scan>();
fn scan_demand()->RetirementDemand{RetirementDemand{copy_bytes:SCAN_BYTES,depth:1,..Default::default()}}

/// 🧷️ Keeps a position in one borrowed key as its scan advances through text chunks.
#[derive(Default)]
pub struct RetainedKeyByteCursor {
    chunk: usize,
    chunk_start: usize,
    second: bool,
}

/// 🔑️ A borrowed key or row identity. Comparison never allocates or clones.
pub trait RetainedKeyBytes{
 /// 📏️ The number of bytes of the key.
 fn key_len(&self)->usize;
 /// 🔢️ The byte at `at`, which is below `key_len`.
 fn key_byte(&self,at:usize)->u8;
 /// ▶️ Reads the selected byte or advances one storage chunk toward it.
 /// Reuse the cursor for the same key with a nondecreasing byte index.
 fn key_byte_step(&self,at:usize,_:&mut RetainedKeyByteCursor)->Poll<u8>{Poll::Ready(self.key_byte(at))}
}
impl RetainedKeyBytes for String{fn key_len(&self)->usize{self.len()}fn key_byte(&self,at:usize)->u8{self.as_bytes()[at]}}
impl RetainedKeyBytes for str{fn key_len(&self)->usize{self.len()}fn key_byte(&self,at:usize)->u8{self.as_bytes()[at]}}
impl RetainedKeyBytes for u64{fn key_len(&self)->usize{size_of::<u64>()}fn key_byte(&self,at:usize)->u8{self.to_be_bytes()[at]}}
impl<const N: usize> RetainedKeyBytes for semio_framework_value::paged::PagedUtf8<N> {
    fn key_len(&self) -> usize { self.len() }
    fn key_byte(&self, at: usize) -> u8 {
        self.bytes().nth(at).expect("key byte is within the quoted length")
    }
    fn key_byte_step(&self, at: usize, cursor: &mut RetainedKeyByteCursor) -> Poll<u8> {
        let chunk = self.text_chunk(cursor.chunk).expect("key byte is within the quoted length");
        if let Some(byte) = chunk.as_bytes().get(at - cursor.chunk_start) {
            return Poll::Ready(*byte);
        }
        cursor.chunk += 1;
        cursor.chunk_start += chunk.len();
        Poll::Pending
    }
}

/// 🔑️ Frames the first key by its byte length so distinct splits remain distinct identities.
pub fn retained_pair_key_len<K: RetainedKeyBytes + ?Sized>(first: &K, second: &K) -> usize {
    size_of::<u64>() + first.key_len() + second.key_len()
}

/// 🔢️ Reads one byte from the length prefix or one of the borrowed keys in the pair.
pub fn retained_pair_key_byte<K: RetainedKeyBytes + ?Sized>(first: &K, second: &K, at: usize) -> u8 {
    let first_len = first.key_len();
    let Some(offset) = at.checked_sub(size_of::<u64>()) else {
        return (first_len as u64).to_be_bytes()[at];
    };
    match offset.checked_sub(first_len) {
        Some(second_offset) => second.key_byte(second_offset),
        None => first.key_byte(offset),
    }
}

/// ▶️ Advances one original byte or storage chunk in a length-framed pair.
pub fn retained_pair_key_byte_step<K: RetainedKeyBytes + ?Sized>(first: &K, second: &K, at: usize, cursor: &mut RetainedKeyByteCursor) -> Poll<u8> {
    let first_len = first.key_len();
    let Some(offset) = at.checked_sub(size_of::<u64>()) else {
        return Poll::Ready((first_len as u64).to_be_bytes()[at]);
    };
    if offset < first_len {
        return first.key_byte_step(offset, cursor);
    }
    if !cursor.second {
        *cursor = RetainedKeyByteCursor { second: true, ..Default::default() };
    }
    second.key_byte_step(offset - first_len, cursor)
}

#[derive(Default)]
struct KeyComparison {
    offset: usize,
    left: RetainedKeyByteCursor,
    right: RetainedKeyByteCursor,
}

impl KeyComparison {
    fn compare<A: RetainedKeyBytes + ?Sized, B: RetainedKeyBytes + ?Sized>(&mut self, left: &A, right: &B) -> Option<bool> {
        let len = left.key_len();
        if len != right.key_len() {
            *self = Self::default();
            return Some(false);
        }
        if len == 0 {
            *self = Self::default();
            return Some(true);
        }
        let left = left.key_byte_step(self.offset, &mut self.left);
        let right = right.key_byte_step(self.offset, &mut self.right);
        let (Poll::Ready(left), Poll::Ready(right)) = (left, right) else { return None };
        if left != right || self.offset + 1 == len {
            *self = Self::default();
            return Some(left == right);
        }
        self.offset += 1;
        None
    }
}

type Refusal=(&'static str,&'static str);
const MISSING_REMOVED:Refusal=("mutation.apply.missing-target","removed row is not at its base index");
const MISSING_MOVED:Refusal=("mutation.apply.missing-target","moved row is not at its base index");
const DUPLICATE_REMOVED:Refusal=("mutation.apply.duplicate-target","removed row is named twice");
const DUPLICATE_MOVED:Refusal=("mutation.apply.duplicate-target","moved row is named twice");
const SAME_KEY:Refusal=("mutation.apply.duplicate-target","two rows of the after list carry the same key");
const MISSING_MODIFIED:Refusal=("mutation.apply.missing-target","modified row does not exist");
fn slot_refusal(refusal:RetainedListRefusal)->Refusal{match refusal{
 RetainedListRefusal::InvalidAddIndex{..}=>("mutation.apply.invalid-add-index","inserted row lies past the end of the after list"),
 RetainedListRefusal::InvalidMoveIndex{..}=>("mutation.apply.invalid-move-index","moved row lies past the end of the after list"),
 RetainedListRefusal::DuplicateTarget{..}=>("mutation.apply.duplicate-target","two rows take the same after index"),
 RetainedListRefusal::MissingTarget{section:"moved",..}=>MISSING_MOVED,
 RetainedListRefusal::MissingTarget{..}=>MISSING_REMOVED,
}}

struct Edits<'a,D>(&'a D);
impl<D:ListDeltaView> RetainedListEdits for Edits<'_,D>{
 fn removed_len(&self)->usize{self.0.removed_len()}
 fn removed(&self,index:usize)->usize{self.0.removed_index(index)}
 fn moved_len(&self)->usize{self.0.moved_len()}
 fn moved(&self,index:usize)->(usize,usize){(self.0.moved_from(index),self.0.moved_to(index))}
 fn inserted_len(&self)->usize{self.0.inserted_len()}
 fn inserted(&self,index:usize)->usize{self.0.inserted_index(index)}
}

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
enum Target{Base(usize),Inserted(usize)}
enum Cand<'a,R>{Skip,End,Row{row:&'a R,after:usize,target:Target}}
enum Find{More,Found(Target),Absent}
enum Unit{Go,Ready,Found(Target),Refuse(Refusal)}
#[derive(Clone,Copy,Debug,PartialEq,Eq,Default)]
enum Phase{#[default]Removed,Moved,Slots,Dupes,Modified,Finish,Start,Advance,Take,Ready}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
enum Sel{Make,Edit,Prepare,HandOver,FieldBegin,FieldClose,Find,Stage,Exchange,Nest,NestBegin,NestClose,PatchBegin,PatchClose,Done}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
enum Close{NestBegin,Nest,PatchBegin,Patch,FieldBegin,Field,Editor,Diag,Messages}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
enum Child{Editor,Field,Nest,Patch}

fn candidate<'a,R,S:RetainedListStore<R>,D:ListDeltaView<Row=R>>(d:&'a D,o:&'a S,plan:&RetainedListPlan<'_,Edits<'_,D>>,at:usize)->Cand<'a,R>{
 let base=o.len();
 if at<base{return match plan.final_index(at){None=>Cand::Skip,Some(after)=>match o.row(at){Some(row)=>Cand::Row{row,after,target:Target::Base(at)},None=>Cand::Skip}}}
 let k=at-base;
 if k<d.inserted_len(){Cand::Row{row:d.inserted_row(k),after:d.inserted_index(k),target:Target::Inserted(k)}}else{Cand::End}
}

#[derive(Default)]
struct Scan{phase:Phase,i:usize,j:usize,key:KeyComparison,hit:Option<usize>}
impl Scan{
 fn found(&mut self){self.i+=1;self.j=0;self.key=KeyComparison::default()}
 fn find_step<R,S:RetainedListStore<R>,D:ListDeltaView<Row=R>>(&mut self,d:&D,o:&S,plan:&RetainedListPlan<'_,Edits<'_,D>>,m:usize)->Find where R:RetainedKeyBytes,D::Key:RetainedKeyBytes{
  match candidate(d,o,plan,self.j){
   Cand::End=>Find::Absent,
   Cand::Skip=>{self.j+=1;Find::More}
   Cand::Row{row,target,..}=>match self.key.compare(d.modified_key(m),row){None=>Find::More,Some(false)=>{self.j+=1;Find::More}Some(true)=>Find::Found(target)},
  }
 }
 fn unit<R,S:RetainedListStore<R>,D:ListDeltaView<Row=R>>(&mut self,d:&D,o:&S)->Unit where R:RetainedKeyBytes,D::Key:RetainedKeyBytes{
  let edits=Edits(d);let plan=RetainedListPlan::new(&edits,o.len());
  match self.phase{
   Phase::Removed=>{
    if self.i>=d.removed_len(){self.phase=Phase::Moved;self.i=0;return Unit::Go}
    let at=d.removed_index(self.i);
    let Some(row)=o.row(at)else{return Unit::Refuse(MISSING_REMOVED)};
    match self.key.compare(d.removed_key(self.i),row){
     None=>{}
     Some(false)=>return Unit::Refuse(MISSING_REMOVED),
     Some(true)=>{if (0..self.i).any(|j|d.removed_index(j)==at){return Unit::Refuse(DUPLICATE_REMOVED)}self.i+=1}
    }
   }
   Phase::Moved=>{
    if self.i>=d.moved_len(){self.phase=Phase::Slots;self.i=0;return Unit::Go}
    let at=d.moved_from(self.i);
    let Some(row)=o.row(at)else{return Unit::Refuse(MISSING_MOVED)};
    match self.key.compare(d.moved_key(self.i),row){
     None=>{}
     Some(false)=>return Unit::Refuse(MISSING_MOVED),
     Some(true)=>{if (0..d.removed_len()).any(|j|d.removed_index(j)==at)||(0..self.i).any(|j|d.moved_from(j)==at){return Unit::Refuse(DUPLICATE_MOVED)}self.i+=1}
    }
   }
   Phase::Slots=>{match plan.validate(){Ok(())=>{self.phase=Phase::Dupes;self.i=0;self.j=0;self.key=KeyComparison::default()}Err(refusal)=>return Unit::Refuse(slot_refusal(refusal))}}
   Phase::Dupes=>{
    if self.i>=d.inserted_len(){
     if self.hit.is_some(){return Unit::Refuse(SAME_KEY)}
     self.phase=Phase::Modified;self.i=0;self.j=0;self.key=KeyComparison::default();return Unit::Go
    }
    if self.j>=o.len()+self.i{self.i+=1;self.j=0;self.key=KeyComparison::default();return Unit::Go}
    match candidate(d,o,&plan,self.j){
     Cand::Skip|Cand::End=>self.j+=1,
     Cand::Row{row,after,..}=>match self.key.compare(d.inserted_row(self.i),row){
      None=>{}
      Some(false)=>self.j+=1,
      Some(true)=>{let at=d.inserted_index(self.i).max(after);self.hit=Some(self.hit.map_or(at,|first|first.min(at)));self.j+=1}
     },
    }
   }
   Phase::Modified=>{
    if self.i>=d.modified_len(){self.phase=Phase::Finish;return Unit::Go}
    let m=self.i;
    match self.find_step(d,o,&plan,m){Find::More=>{}Find::Found(target)=>return Unit::Found(target),Find::Absent=>return Unit::Refuse(MISSING_MODIFIED)}
   }
   Phase::Finish=>return Unit::Ready,
   Phase::Start|Phase::Advance|Phase::Take|Phase::Ready=>return Unit::Refuse(MISSING_REMOVED),
  }
  Unit::Go
 }
}
/// 🔀️ Applies one positional list delta to any funded list store: preflight checks every removed and moved key at its base index, the after-list slots, the uniqueness of every inserted key and the existence of every modified key exactly as the cold algebra does; commit places inserted rows from funded clone children, moves and removes rows through the funded editor and patches rows in place; every turn quotes its demand and Work exactly.
/// A patch that rewrites the key of its own row cannot be seen before it is written, so that cold refusal is not reproduced.
pub struct RetainedListDiffApply<R,S,D>where R:RetireOwned+RetainedClone+RetainedKeyBytes+Send+Sync+'static,S:RetainedListStore<R>+Send+Sync+'static,S::Cursor:Send+'static,D:ListDeltaView<Row=R>+RetireOwned+Send+Sync+'static,D::Key:RetainedKeyBytes,D::Patch:RetainedRowPatch<R>{
 scan:Scan,refusal:Option<Refusal>,nest:<D::Patch as RetainedRowPatch<R>>::Nest,nest_target:Option<Target>,nest_done:bool,
 editor:Option<RetainedListEditor<R,S>>,field:Option<RetainedFieldPreparation<R>>,patch:RetainedRowPatchApply<R,D::Patch>,target:Option<Target>,modification:usize,
 diagnostic:RetainedDiagnosticPreparation<0>,messages:ManuallyDrop<Option<Vec<MutationMessage>>>,retirement:RetainedCloneClose,
 flight:Flight,closing:bool,prepared:bool,marker:PhantomData<fn()->(S,D)>,
}
impl<R,S,D> RetainedListDiffApply<R,S,D>where R:RetireOwned+RetainedClone+RetainedKeyBytes+Send+Sync+'static,S:RetainedListStore<R>+Send+Sync+'static,S::Cursor:Send+'static,D:ListDeltaView<Row=R>+RetireOwned+Send+Sync+'static,D::Key:RetainedKeyBytes,D::Patch:RetainedRowPatch<R>{
 /// 🧳️ Borrows every row the apply currently owns outside the list, for ownership checks.
 pub fn held(&self)->impl Iterator<Item=&R>{self.editor.iter().flat_map(|editor|editor.held()).chain(self.field.as_ref().and_then(|field|field.value()))}
 fn field(&self)->Result<&RetainedFieldPreparation<R>,ValueError>{self.field.as_ref().ok_or_else(||invalid("typed list commit lost its field"))}
 fn after_index(plan:&RetainedListPlan<'_,Edits<'_,D>>,d:&D,target:Target)->Result<usize,ValueError>{match target{Target::Base(base)=>plan.final_index(base).ok_or_else(||invalid("typed list modification lost its row")),Target::Inserted(k)=>Ok(d.inserted_index(k))}}
 fn unit(&mut self,d:&D,o:&S)->Unit{
  if let Some(target)=self.nest_target{
   let row=match target{Target::Base(at)=>o.row(at),Target::Inserted(k)=>Some(d.inserted_row(k))};
   let Some(row)=row else{return Unit::Refuse(MISSING_MODIFIED)};
   return match self.nest.scan(d.modified_patch(self.scan.i),row){RetainedNestScan::Go=>Unit::Go,RetainedNestScan::Ready=>{self.nest.reset_scan();self.nest_target=None;self.scan.found();Unit::Go}RetainedNestScan::Refuse(code,message)=>Unit::Refuse((code,message))}
  }
  match self.scan.unit(d,o){
   Unit::Found(target)=>{if <<D::Patch as RetainedRowPatch<R>>::Nest as RetainedPatchNest<R,D::Patch>>::NESTED&&<<D::Patch as RetainedRowPatch<R>>::Nest as RetainedPatchNest<R,D::Patch>>::present(d.modified_patch(self.scan.i)){self.nest_target=Some(target)}else{self.scan.found()}Unit::Go}
   other=>other,
  }
 }
 fn preflight_pick(&self,body:usize,max:u64)->Result<(RetirementDemand,u64),ValueError>{
  if self.closing||self.prepared{return Err(invalid("typed list preflight is already complete"))}
  let(demand,work)=match self.scan.phase{
   Phase::Start=>(RetainedDiagnosticPreparation::<0>::start_demand(),1),
   Phase::Advance=>(self.diagnostic.demand([],body,max)?,self.diagnostic.advance_work_demand([],body,max)?),
   Phase::Take=>(RetirementDemand{copy_bytes:size_of::<Vec<MutationMessage>>(),depth:1,..Default::default()},self.diagnostic.take_work_demand()?),
   Phase::Ready=>return Err(invalid("typed list preflight is already complete")),
   _=>(scan_demand(),1),
  };
  Ok((demand,if work<=max{work}else{0}))
 }
 fn preflight_turn(&mut self,diff:RetainedCloneRef<'_,D>,original:RetainedCloneRef<'_,S>,body:usize,max:u64,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<RetainedDiffPreflightAdvance,OriginalRetirementFailure>{
  let base=effect.performed_work();let mut work:u128=0;
  let result=(||->Result<RetainedDiffPreflightAdvance,OriginalRetirementFailure>{
   let grant=effect.grant();let(demand,quote)=self.preflight_pick(body,max)?;
   if quote==0||effect.remaining_work_units()?<quote||!retained_mutation_demand_fits(demand,grant){return Ok(RetainedDiffPreflightAdvance::Progress(Default::default()))}
   let mut progress=RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()};
   match self.scan.phase{
    Phase::Start=>{work=1;let(code,message)=self.refusal.ok_or_else(||invalid("typed list refusal is absent"))?;progress=self.diagnostic.start(RetainedDiagnosticSpec::fixed(Severity::Fatal,code,message),grant)?;self.scan.phase=Phase::Advance}
    Phase::Advance=>{let step=native_child(effect,&mut work,|e,r|self.diagnostic.advance_into([],body,max,e,r))??;progress=step.progress();if matches!(step,RetainedCloneStep::Complete(_)){self.scan.phase=Phase::Take}}
    Phase::Take=>{let turn=self.diagnostic.take(grant);work+=turn.work;let(rows,receipt)=turn.result?.ok_or_else(||invalid("typed list diagnostics are not ready"))?;*self.messages=Some(rows);self.prepared=true;self.scan.phase=Phase::Ready;return Ok(RetainedDiffPreflightAdvance::Ready(receipt,false))}
    Phase::Ready=>return Err(invalid("typed list preflight is already complete").into()),
    _=>{
     work=1;
     match self.unit(diff.get(),original.get()){
      Unit::Go=>{}
      Unit::Found(_)=>return Err(invalid("typed list scan stopped on an unresolved target").into()),
      Unit::Refuse(refusal)=>{self.refusal=Some(refusal);self.scan.phase=Phase::Start}
      Unit::Ready=>{
       let edits=Edits(diff.get());let plan=RetainedListPlan::new(&edits,original.get().len());
       self.editor=Some(RetainedListEditor::new(&plan).map_err(|_|invalid("typed list plan was rejected after preflight"))?);
       self.prepared=true;self.scan.phase=Phase::Ready;return Ok(RetainedDiffPreflightAdvance::Ready(progress,true))
      }
     }
    }
   }
   Ok(RetainedDiffPreflightAdvance::Progress(progress))
  })();
  settle_value(effect,base,result,work,RetainedDiffPreflightAdvance::progress)
 }
 fn patch_refs<'a>(diff:RetainedCloneRef<'a,D>,original:RetainedCloneRef<'a,S>,target:Target,m:usize)->(RetainedCloneRef<'a,D::Patch>,RetainedCloneRef<'a,R>){
  let patch=diff.project(m,|d:&D|d.modified_patch(m));
  let row=match target{Target::Base(at)=>original.project(at,move|o:&S|o.row(at).expect("a scanned base row")),Target::Inserted(k)=>diff.project(k,move|d:&D|d.inserted_row(k))};
  (patch,row)
 }
 fn complete(&self,d:&D)->bool{self.editor.as_ref().is_some_and(|editor|editor.finished())&&self.field.is_none()&&self.patch.terminal_is_empty()&&self.modification>=d.modified_len()}
 fn commit_pick(&self,diff:RetainedCloneRef<'_,D>,original:RetainedCloneRef<'_,S>,post:&S,body:usize,max:u64)->Result<(Sel,RetirementDemand,u64),ValueError>{
  if self.closing||!self.prepared||self.refusal.is_some(){return Err(invalid("typed list commit lacks an admitted preflight"))}
  let d=diff.get();let o=original.get();let editor=self.editor.as_ref().ok_or_else(||invalid("typed list commit lacks its editor"))?;
  let edits=Edits(d);let plan=RetainedListPlan::new(&edits,o.len());
  if !editor.finished(){
   if let Some(k)=editor.needs_inserted(){
    let source=diff.project(k,|d:&D|d.inserted_row(k));
    let Some(field)=self.field.as_ref()else{return Ok((Sel::Make,scan_demand(),1))};
    return if field.value().is_some(){Ok((Sel::HandOver,editor.stage_demand(field)?,editor.stage_work_demand()))}
    else{Ok((Sel::Prepare,field.demand(source,body,max)?,field.advance_work_demand(source,body,max)?))}
   }
   if let Some(field)=self.field.as_ref(){return if field.close_started(){Ok((Sel::FieldClose,field.close_demand(body)?,field.close_work_demand(body)?))}else{Ok((Sel::FieldBegin,field.begin_close_demand(),field.begin_close_work_demand()))}}
   return Ok((Sel::Edit,editor.demand(post,&plan,body)?,editor.work_demand(post,&plan,body)?))
  }
  let m=self.modification;
  if m>=d.modified_len()&&self.patch.terminal_is_empty(){return Ok((Sel::Done,scan_demand(),1))}
  let Some(target)=self.target else{return Ok((Sel::Find,scan_demand(),1))};
  if self.patch.close_started(){return Ok((Sel::PatchClose,self.patch.close_demand(body)?,self.patch.close_work_demand(body)?))}
  if self.patch.complete(){
   if <<D::Patch as RetainedRowPatch<R>>::Nest as RetainedPatchNest<R,D::Patch>>::NESTED{
    if !self.nest_done&&<<D::Patch as RetainedRowPatch<R>>::Nest as RetainedPatchNest<R,D::Patch>>::present(d.modified_patch(m)){
     let at=Self::after_index(&plan,d,target)?;let(patch,row)=Self::patch_refs(diff,original,target,m);
     let lookup=post.row_work_demand(at)?;let live=post.row(at).ok_or_else(||invalid("typed list nested row vanished"))?;
     let(demand,work)=self.nest.commit_demand(patch,row,live,body,max)?;
     return Ok((Sel::Nest,demand,work.checked_add(lookup).ok_or_else(||invalid("typed list nested work overflow"))?))
    }
    if !self.nest.terminal_is_empty(){
     return if self.nest.close_started(){let(demand,work)=self.nest.close_demand(body)?;Ok((Sel::NestClose,demand,work))}else{Ok((Sel::NestBegin,scan_demand(),1))}
    }
   }
   return Ok((Sel::PatchBegin,self.patch.begin_close_demand(),self.patch.begin_close_work_demand()))
  }
  if self.patch.staged(){let at=Self::after_index(&plan,d,target)?;return Ok((Sel::Exchange,modify_demand(&self.patch)?,modify_work_demand(post,at,&self.patch)?))}
  let(patch,row)=Self::patch_refs(diff,original,target,m);
  Ok((Sel::Stage,self.patch.stage_demand(patch,row,body,max)?,self.patch.stage_work_demand(patch,row,body,max)?))
 }
 fn commit_child(&self)->Option<Child>{
  let editor=self.editor.as_ref()?;
  if !editor.finished(){
   if editor.needs_inserted().is_some(){return None}
   return if self.field.is_some(){Some(Child::Field)}else{Some(Child::Editor)}
  }
  if <<D::Patch as RetainedRowPatch<R>>::Nest as RetainedPatchNest<R,D::Patch>>::NESTED&&self.patch.complete()&&!self.patch.close_started()&&!self.nest.terminal_is_empty(){return Some(Child::Nest)}
  (self.patch.close_started()||self.patch.complete()).then_some(Child::Patch)
 }
 fn commit_run<'r>(&mut self,diff:RetainedCloneRef<'_,D>,original:RetainedCloneRef<'_,S>,post:&mut S,mut loan:Option<&mut OriginalRetirementCloseLoan<'_>>,body:usize,max:u64,effect:&mut RetainedAllocationEffect<'_>,capability:ApplyCapability,reply:Reply<'r>,recover:bool)->Result<Done<'r>,ValueError>{
  let grant=effect.grant();let base=effect.performed_work();let mut work:u128=0;
  let result:Result<RetainedCloneStep,RetirementPollExit>=(||{
   let d=diff.get();let o=original.get();let edits=Edits(d);let plan=RetainedListPlan::new(&edits,o.len());let m=self.modification;let target=self.target;
   let mut route:u8=0;let mut sel=Sel::Done;let mut progress=RetainedCloneProgress::default();
   if recover{route=self.flight.route().ok_or_else(||invalid("typed list commit has no original action"))?}
   else{
    if !self.flight.idle(){return Err(invalid("typed list commit requires recovery").into())}
    let(picked,demand,quote)=self.commit_pick(diff,original,&*post,body,max)?;
    if quote==0||effect.remaining_work_units()?<quote||!retained_mutation_demand_fits(demand,grant){return Ok(RetainedCloneStep::Progress(Default::default()))}
    if self.commit_birth(){return Err(invalid("typed list commit Birth must settle before effect").into())}
    sel=picked;progress=RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()};
    route=match sel{
     Sel::Edit=>if self.editor.as_ref().is_some_and(|editor|editor.requires_original_control()){2}else{1},
     Sel::Prepare=>3,
     Sel::FieldClose=>if self.field.as_ref().is_some_and(|field|field.requires_original_control()){5}else{4},
     Sel::Stage=>6,
     Sel::PatchClose=>if self.patch.requires_original_control(){8}else{7},
     Sel::Nest=>if self.nest.commit_requires_original_control(){10}else{9},
     Sel::NestClose=>if self.nest.requires_original_control(){12}else{11},
     _=>0,
    };
    if matches!(route,2|5|8|10|12)&&loan.is_none(){return Err(invalid("typed list commit requires original controller").into())}
   }
   if route!=0{
    let first=if matches!(route,2|5|8|10|12){loan.as_deref_mut()}else{None};
    let missing=||invalid("typed list commit original controller missing");
    let absent=||invalid("typed list commit lost its child");
    let step=retained_routed!(self.flight,effect,recover,route,body,max,first,work,|r| match route{
      1=>self.editor.as_mut().ok_or_else(absent)?.advance(post,&plan,body,None,effect,r,false),
      2=>self.editor.as_mut().ok_or_else(absent)?.advance(post,&plan,body,loan.as_deref_mut(),effect,r,false),
      3=>{let k=self.editor.as_ref().and_then(|editor|editor.needs_inserted()).ok_or_else(absent)?;self.field.as_mut().ok_or_else(absent)?.advance_into(diff.project(k,|d:&D|d.inserted_row(k)),body,max,effect,r)}
      4=>self.field.as_mut().ok_or_else(absent)?.close_into(body,effect,r),
      5=>self.field.as_mut().ok_or_else(absent)?.close_original_into(loan.as_deref_mut().ok_or_else(missing)?,body,effect,r),
      6=>{let(patch,row)=Self::patch_refs(diff,original,target.ok_or_else(absent)?,m);self.patch.stage_into(patch,row,body,max,effect,r)}
      7=>self.patch.close_reply(None,body,effect,r,false),
      8=>self.patch.close_reply(loan.as_deref_mut(),body,effect,r,false),
      9|10=>{let found=target.ok_or_else(absent)?;let(patch,row)=Self::patch_refs(diff,original,found,m);let at=Self::after_index(&plan,d,found)?;let lookup=post.row_work_demand(at)?;let(live,spent)=post.row_mut_step(at,lookup)?;work+=spent;let live=live.ok_or_else(||invalid("typed list nested row was not lent"))?;self.nest.commit_reply(patch,row,live,if route==10{loan.as_deref_mut()}else{None},body,max,effect,capability,r,false)},
      11|12=>self.nest.close_reply(if route==12{loan.as_deref_mut()}else{None},body,effect,r,false),
      _=>Err(invalid("typed list commit route changed"))},
     match route{
      1=>self.editor.as_mut().ok_or_else(absent)?.advance(post,&plan,body,None,effect,r,true),
      2=>self.editor.as_mut().ok_or_else(absent)?.advance(post,&plan,body,loan.as_deref_mut(),effect,r,true),
      3=>{let k=self.editor.as_ref().and_then(|editor|editor.needs_inserted()).ok_or_else(absent)?;self.field.as_mut().ok_or_else(absent)?.recover_advance_into(diff.project(k,|d:&D|d.inserted_row(k)),body,max,effect,r)}
      4=>self.field.as_mut().ok_or_else(absent)?.recover_close_into(body,effect,r),
      5=>self.field.as_mut().ok_or_else(absent)?.recover_close_original_into(loan.as_deref_mut().ok_or_else(missing)?,body,effect,r),
      6=>{let(patch,row)=Self::patch_refs(diff,original,target.ok_or_else(absent)?,m);self.patch.recover_stage_into(patch,row,body,max,effect,r)}
      7=>self.patch.close_reply(None,body,effect,r,true),
      8=>self.patch.close_reply(loan.as_deref_mut(),body,effect,r,true),
      9|10=>{let found=target.ok_or_else(absent)?;let(patch,row)=Self::patch_refs(diff,original,found,m);let at=Self::after_index(&plan,d,found)?;let lookup=post.row_work_demand(at)?;let(live,_)=post.row_mut_step(at,lookup)?;let live=live.ok_or_else(||invalid("typed list nested row was not lent"))?;self.nest.commit_reply(patch,row,live,if route==10{loan.as_deref_mut()}else{None},body,max,effect,capability,r,true)},
      11|12=>self.nest.close_reply(if route==12{loan.as_deref_mut()}else{None},body,effect,r,true),
      _=>Err(invalid("typed list commit route changed"))})?;
    progress=step.progress();
    if matches!(route,4|5)&&self.field.as_ref().is_some_and(|field|field.terminal_is_empty()){self.field=None}
    if matches!(route,9|10)&&matches!(step,RetainedCloneStep::Complete(_)){self.nest_done=true}
    if matches!(route,7|8)&&self.patch.terminal_is_empty(){self.patch=RetainedRowPatchApply::new();self.target=None;self.nest_done=false;self.modification+=1;self.scan.j=0;self.scan.key=KeyComparison::default()}
   }else{
    match sel{
     Sel::HandOver=>{let editor=self.editor.as_mut().ok_or_else(||invalid("typed list commit lost its child"))?;let step=native_child(effect,&mut work,|e,r|editor.stage_from(self.field.as_mut().ok_or_else(||invalid("typed list commit lost its field"))?,e,r))??;progress=step.progress()}
     Sel::Make=>{work=1;self.field=Some(Default::default())}
     Sel::FieldBegin=>{let turn=self.field.as_mut().ok_or_else(||invalid("typed list commit lost its field"))?.begin_close_paid(effect);work+=turn.work;progress=turn.result?}
     Sel::PatchBegin=>{let turn=self.patch.begin_close_paid(effect);work+=turn.work;progress=turn.result?}
     Sel::NestBegin=>{work=1;self.nest.begin_close();self.nest.release_if_closed()}
     Sel::Find=>{work=1;match self.scan.find_step(d,o,&plan,m){Find::More=>{}Find::Found(found)=>{self.target=Some(found);self.scan.j=0;self.scan.key=KeyComparison::default()}Find::Absent=>return Err(invalid("typed list modification vanished after preflight").into())}}
     Sel::Exchange=>{let at=Self::after_index(&plan,d,target.ok_or_else(||invalid("typed list commit lost its child"))?)?;let turn=modify(post,at,&mut self.patch,capability,effect);work+=turn.work;progress=turn.result?.progress()}
     Sel::Done=>work=1,
     Sel::Edit|Sel::Prepare|Sel::FieldClose|Sel::Stage|Sel::PatchClose|Sel::Nest|Sel::NestClose=>return Err(invalid("typed list commit selected a routed turn without a route").into()),
    }
   }
   Ok(if self.complete(d){RetainedCloneStep::Complete(progress)}else{RetainedCloneStep::Progress(progress)})
  })();
  conclude(effect,base,result,work,|step|step.progress(),reply)
 }
 fn commit_birth(&self)->bool{match self.commit_child(){Some(Child::Editor)=>self.editor.as_ref().is_some_and(|editor|editor.requires_original_birth()),Some(Child::Field)=>self.field.as_ref().is_some_and(|field|field.requires_original_birth()),Some(Child::Nest)=>self.nest.commit_requires_original_birth(),Some(Child::Patch)=>self.patch.requires_original_birth(),None=>false}}
 fn close_birth(&self)->bool{
  if !self.closing||!self.flight.idle(){return false}
  match self.close_kind(){Some(Close::Nest)=>self.nest.requires_original_birth(),Some(Close::Patch)=>self.patch.requires_original_birth(),Some(Close::Field)=>self.field.as_ref().is_some_and(|field|field.requires_original_birth()),Some(Close::Editor)=>self.editor.as_ref().is_some_and(|editor|editor.requires_original_birth()),Some(Close::Diag)=>self.diagnostic.requires_original_birth(),Some(Close::Messages)=>!self.retirement.is_empty()&&self.retirement.requires_original_birth(),_=>false}
 }
 fn all_empty(&self)->bool{self.nest.terminal_is_empty()&&self.patch.terminal_is_empty()&&self.field.is_none()&&self.editor.as_ref().is_none_or(|editor|editor.terminal_is_empty())&&self.diagnostic.terminal_is_empty()&&self.messages.is_none()&&self.retirement.is_empty()&&self.flight.idle()}
 fn close_kind(&self)->Option<Close>{
  if <<D::Patch as RetainedRowPatch<R>>::Nest as RetainedPatchNest<R,D::Patch>>::NESTED&&!self.nest.terminal_is_empty(){return Some(if self.nest.close_started(){Close::Nest}else{Close::NestBegin})}
  if !self.patch.terminal_is_empty(){return Some(if self.patch.close_started(){Close::Patch}else{Close::PatchBegin})}
  if let Some(field)=self.field.as_ref(){return Some(if field.close_started(){Close::Field}else{Close::FieldBegin})}
  if self.editor.as_ref().is_some_and(|editor|!editor.terminal_is_empty()){return Some(Close::Editor)}
  if !self.diagnostic.terminal_is_empty(){return Some(Close::Diag)}
  if !self.retirement.is_empty()||self.messages.is_some(){return Some(Close::Messages)}
  None
 }
 fn close_pick(&self,body:usize)->Result<(Close,RetirementDemand,u64),ValueError>{
  if !self.closing{return Err(invalid("typed list closure not started"))}
  let kind=self.close_kind().ok_or_else(||invalid("typed list close is already terminal"))?;
  let editor=||self.editor.as_ref().ok_or_else(||invalid("typed list close lost its editor"));
  let(demand,work)=match kind{
   Close::NestBegin=>(scan_demand(),1),
   Close::Nest=>self.nest.close_demand(body)?,
   Close::PatchBegin=>(self.patch.begin_close_demand(),self.patch.begin_close_work_demand()),
   Close::Patch=>(self.patch.close_demand(body)?,self.patch.close_work_demand(body)?),
   Close::FieldBegin=>{let field=self.field()?;(field.begin_close_demand(),field.begin_close_work_demand())}
   Close::Field=>{let field=self.field()?;(field.close_demand(body)?,field.close_work_demand(body)?)}
   Close::Editor=>(editor()?.close_demand(body)?,editor()?.close_work_demand(body)?),
   Close::Diag=>(self.diagnostic.close_demand(body)?,self.diagnostic.close_work_demand(body)?),
   Close::Messages=>(self.retirement.next_owner_demands::<Vec<MutationMessage>>(self.messages.is_some(),&None,body)?,self.retirement.next_owner_work::<Vec<MutationMessage>>(self.messages.is_some(),&None,body)?),
  };
  Ok((kind,demand,work))
 }
}

/// 🧬️ Declares that the generated list delta `$delta` of rows `$row` is applied to the store `$store` by the funded list owner.
#[macro_export]
macro_rules! retained_list_diff_fragment{
 ($delta:ty,$row:ty,$store:ty)=>{
  impl $crate::retained::RetainedDiffFragment<$store> for $delta{
   type FragmentApply=$crate::retained::RetainedListDiffApply<$row,$store,$delta>;
  }
 };
}

impl<R,S,D> RetainedDiffApply<S,D> for RetainedListDiffApply<R,S,D>where R:RetireOwned+RetainedClone+RetainedKeyBytes+Send+Sync+'static,S:RetainedListStore<R>+Send+Sync+'static,S::Cursor:Send+'static,D:ListDeltaView<Row=R>+RetireOwned+Send+Sync+'static,D::Key:RetainedKeyBytes,D::Patch:RetainedRowPatch<R>,D:RetainedDiffFragment<S>{
 fn new()->Self{Self{scan:Scan::default(),refusal:None,nest:Default::default(),nest_target:None,nest_done:false,editor:None,field:None,patch:RetainedRowPatchApply::new(),target:None,modification:0,diagnostic:Default::default(),messages:ManuallyDrop::new(None),retirement:Default::default(),flight:Default::default(),closing:false,prepared:false,marker:PhantomData}}
 fn preflight_demand(&self,_:RetainedCloneRef<'_,D>,_:RetainedCloneRef<'_,S>,_:RetainedCloneRef<'_,S>,body:usize,max:u64)->Result<RetirementDemand,ValueError>{self.preflight_pick(body,max).map(|quote|quote.0)}
 fn preflight_work_demand(&self,_:RetainedCloneRef<'_,D>,_:RetainedCloneRef<'_,S>,_:RetainedCloneRef<'_,S>,body:usize,max:u64)->Result<u64,ValueError>{self.preflight_pick(body,max).map(|quote|quote.1)}
 fn preflight_reply<'r>(&mut self,diff:RetainedCloneRef<'_,D>,original:RetainedCloneRef<'_,S>,_:RetainedCloneRef<'_,S>,body:usize,max:u64,effect:&mut RetainedAllocationEffect<'_>,_:&mut NativeDecodeControl<'_>,reply:Reply<'r,RetainedDiffPreflightAdvance>,recover:bool)->Result<Done<'r,RetainedDiffPreflightAdvance>,ValueError>{
  if recover{return Err(invalid("typed list preflight never pends"))}
  Ok(reply.complete(self.preflight_turn(diff,original,body,max,effect).result))
 }
 fn take_messages(&mut self)->Vec<MutationMessage>{self.messages.take().unwrap_or_default()}
 fn commit_demand(&self,diff:RetainedCloneRef<'_,D>,original:RetainedCloneRef<'_,S>,post:&S,body:usize)->Result<RetirementDemand,ValueError>{self.commit_pick(diff,original,post,body,u64::MAX).map(|quote|quote.1)}
 fn commit_work_demand(&self,diff:RetainedCloneRef<'_,D>,original:RetainedCloneRef<'_,S>,post:&S,body:usize)->Result<u64,ValueError>{self.commit_pick(diff,original,post,body,u64::MAX).map(|quote|quote.2)}
 fn commit(&mut self,_:RetainedCloneRef<'_,D>,_:RetainedCloneRef<'_,S>,_:&mut S,_:&mut RetainedAllocationEffect<'_>,_:ApplyCapability)->OriginalRetirementOutcome{RetainedWorkOutcome{result:Err(invalid("typed list commit requires a retained reply").into()),work:0}}
 fn commit_requires_reply(&self)->bool{true}
 fn commit_requires_original_birth(&self)->bool{self.commit_birth()}
 fn commit_requires_original_control(&self)->bool{
  if let Some(loaned)=self.flight.loaned(){return loaned}
  match self.commit_child(){Some(Child::Editor)=>self.editor.as_ref().is_some_and(|editor|editor.requires_original_control()),Some(Child::Field)=>self.field.as_ref().is_some_and(|field|field.requires_original_control()),Some(Child::Nest)=>self.nest.commit_requires_original_control(),Some(Child::Patch)=>self.patch.requires_original_control(),None=>false}
 }
 fn commit_original_birth_step(&mut self,original:&mut OriginalRetirementCloseLoan<'_>,grant:RetainedCloneGrant)->OriginalRetirementPoll{
  match self.commit_child(){
   Some(Child::Editor)=>match self.editor.as_mut(){Some(editor)=>editor.original_birth_step(original,grant),None=>semio_framework_value::RetainedWorkPoll::Complete(RetainedWorkOutcome{result:Err(invalid("typed list commit lost its child").into()),work:0})},
   Some(Child::Field)=>match self.field.as_mut(){Some(field)=>field.close_original_birth_step(original,grant),None=>semio_framework_value::RetainedWorkPoll::Complete(RetainedWorkOutcome{result:Err(invalid("typed list commit lost its field").into()),work:0})},
   Some(Child::Nest)=>self.nest.commit_original_birth_step(original,grant),
   Some(Child::Patch)=>self.patch.close_original_birth_step(original,grant),
   None=>semio_framework_value::RetainedWorkPoll::Complete(RetainedWorkOutcome{result:Err(invalid("typed list commit has no original Birth").into()),work:0}),
  }
 }
 fn commit_reply<'r>(&mut self,diff:RetainedCloneRef<'_,D>,original:RetainedCloneRef<'_,S>,post:&mut S,body:usize,max:u64,effect:&mut RetainedAllocationEffect<'_>,capability:ApplyCapability,reply:Reply<'r>,recover:bool)->Result<Done<'r>,ValueError>{self.commit_run(diff,original,post,None,body,max,effect,capability,reply,recover)}
 fn commit_original_reply<'r>(&mut self,diff:RetainedCloneRef<'_,D>,original:RetainedCloneRef<'_,S>,post:&mut S,loan:&mut OriginalRetirementCloseLoan<'_>,body:usize,max:u64,effect:&mut RetainedAllocationEffect<'_>,capability:ApplyCapability,reply:Reply<'r>,recover:bool)->Result<Done<'r>,ValueError>{self.commit_run(diff,original,post,Some(loan),body,max,effect,capability,reply,recover)}
 fn begin_close(&mut self){self.closing=true;if let Some(editor)=self.editor.as_mut(){editor.begin_close()}self.nest.begin_close();self.nest.release_if_closed();self.diagnostic.begin_close()}
 fn close_demand(&self,body:usize)->Result<RetirementDemand,ValueError>{self.close_pick(body).map(|quote|quote.1)}
 fn close_work_demand(&self,body:usize)->Result<u64,ValueError>{self.close_pick(body).map(|quote|quote.2)}
 fn requires_original_birth(&self)->bool{self.close_birth()}
 fn requires_original_control(&self)->bool{
  if let Some(loaned)=self.flight.loaned(){return loaned}
  match self.close_kind(){Some(Close::Nest)=>self.nest.requires_original_control(),Some(Close::Patch)=>self.patch.requires_original_control(),Some(Close::Field)=>self.field.as_ref().is_some_and(|field|field.requires_original_control()),Some(Close::Editor)=>self.editor.as_ref().is_some_and(|editor|editor.requires_original_control()),Some(Close::Diag)=>self.diagnostic.requires_original_control(),Some(Close::Messages)=>!self.retirement.is_empty()&&self.retirement.requires_original_control(),_=>false}
 }
 fn close_original_birth_step(&mut self,original:&mut OriginalRetirementCloseLoan<'_>,grant:RetainedCloneGrant)->OriginalRetirementPoll{
  let refused=|reason|semio_framework_value::RetainedWorkPoll::Complete(RetainedWorkOutcome{result:Err(invalid(reason).into()),work:0});
  match self.close_kind(){
   Some(Close::Nest)=>self.nest.close_original_birth_step(original,grant),
   Some(Close::Patch)=>self.patch.close_original_birth_step(original,grant),
   Some(Close::Field)=>match self.field.as_mut(){Some(field)=>field.close_original_birth_step(original,grant),None=>refused("typed list close lost its field")},
   Some(Close::Editor)=>match self.editor.as_mut(){Some(editor)=>editor.original_birth_step(original,grant),None=>refused("typed list close lost its editor")},
   Some(Close::Diag)=>self.diagnostic.close_original_birth_step(original,grant),
   Some(Close::Messages)=>self.retirement.step_original_birth(original,grant),
   _=>refused("typed list close has no original Birth"),
  }
 }
 fn close_reply<'r>(&mut self,mut loan:Option<&mut OriginalRetirementCloseLoan<'_>>,body:usize,effect:&mut RetainedAllocationEffect<'_>,reply:Reply<'r>,recover:bool)->Result<Done<'r>,ValueError>{
  let grant=effect.grant();let base=effect.performed_work();let mut work:u128=0;
  let result:Result<RetainedCloneStep,RetirementPollExit>=(||{
   let mut route:u8=0;let mut kind=None;let mut progress=RetainedCloneProgress::default();
   if recover{route=self.flight.route().ok_or_else(||invalid("typed list close has no original action"))?}
   else{
    if !self.flight.idle(){return Err(invalid("typed list close requires recovery").into())}
    let(picked,demand,quote)=self.close_pick(body)?;
    if effect.maximum_work_units()==0||effect.remaining_work_units()?<quote||!retained_mutation_demand_fits(demand,grant){return Ok(RetainedCloneStep::Progress(Default::default()))}
    if self.close_birth(){return Err(invalid("typed list close Birth must settle before effect").into())}
    progress=RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()};kind=Some(picked);
    route=match picked{
     Close::Editor=>if self.editor.as_ref().is_some_and(|editor|editor.requires_original_control()){2}else{1},
     Close::Field=>if self.field.as_ref().is_some_and(|field|field.requires_original_control()){5}else{4},
     Close::Nest=>if self.nest.requires_original_control(){12}else{11},
     Close::Patch=>if self.patch.requires_original_control(){8}else{7},
     Close::Diag=>if self.diagnostic.requires_original_control(){10}else{9},
     _=>0,
    };
    if matches!(route,2|5|8|10|12)&&loan.is_none(){return Err(invalid("typed list close requires original controller").into())}
   }
   if route!=0{
    let first=if matches!(route,2|5|8|10|12){loan.as_deref_mut()}else{None};
    let missing=||invalid("typed list close original controller missing");
    let absent=||invalid("typed list close lost its editor");
    let step=retained_routed!(self.flight,effect,recover,route,body,0,first,work,|r| match route{
      1=>self.editor.as_mut().ok_or_else(absent)?.advance_close(body,None,effect,r,false),
      2=>self.editor.as_mut().ok_or_else(absent)?.advance_close(body,loan.as_deref_mut(),effect,r,false),
      4=>self.field.as_mut().ok_or_else(absent)?.close_into(body,effect,r),
      5=>self.field.as_mut().ok_or_else(absent)?.close_original_into(loan.as_deref_mut().ok_or_else(missing)?,body,effect,r),
      7=>self.patch.close_reply(None,body,effect,r,false),
      8=>self.patch.close_reply(loan.as_deref_mut(),body,effect,r,false),
      9=>self.diagnostic.close_into(body,effect,r),
      10=>self.diagnostic.close_original_into(loan.as_deref_mut().ok_or_else(missing)?,body,effect,r),
      11|12=>self.nest.close_reply(if route==12{loan.as_deref_mut()}else{None},body,effect,r,false),
      _=>Err(invalid("typed list close route changed"))},
     match route{
      1=>self.editor.as_mut().ok_or_else(absent)?.advance_close(body,None,effect,r,true),
      2=>self.editor.as_mut().ok_or_else(absent)?.advance_close(body,loan.as_deref_mut(),effect,r,true),
      4=>self.field.as_mut().ok_or_else(absent)?.recover_close_into(body,effect,r),
      5=>self.field.as_mut().ok_or_else(absent)?.recover_close_original_into(loan.as_deref_mut().ok_or_else(missing)?,body,effect,r),
      7=>self.patch.close_reply(None,body,effect,r,true),
      8=>self.patch.close_reply(loan.as_deref_mut(),body,effect,r,true),
      9=>self.diagnostic.recover_close_into(body,effect,r),
      10=>self.diagnostic.recover_close_original_into(loan.as_deref_mut().ok_or_else(missing)?,body,effect,r),
      11|12=>self.nest.close_reply(if route==12{loan.as_deref_mut()}else{None},body,effect,r,true),
      _=>Err(invalid("typed list close route changed"))})?;
    progress=step.progress();
    if matches!(route,4|5)&&self.field.as_ref().is_some_and(|field|field.terminal_is_empty()){self.field=None}
   }else{
    match kind{
     Some(Close::NestBegin)=>{work+=1;self.nest.begin_close();self.nest.release_if_closed()}
     Some(Close::PatchBegin)=>{let turn=self.patch.begin_close_paid(effect);work+=turn.work;progress=turn.result?}
     Some(Close::FieldBegin)=>{let turn=self.field.as_mut().ok_or_else(||invalid("typed list close lost its field"))?.begin_close_paid(effect);work+=turn.work;progress=turn.result?}
     Some(Close::Messages)=>{
      if !self.retirement.is_empty(){let step=native_child(effect,&mut work,|e,r|self.retirement.step_into(body,e,r))??;progress=step.progress()}
      else{let turn=self.retirement.begin_granted(&mut self.messages,effect);work+=turn.work;if let Some(step)=turn.result?{progress=step.progress()}}
     }
     _=>return Err(invalid("typed list close selected a routed turn without a route").into()),
    }
   }
   Ok(if self.all_empty(){RetainedCloneStep::Complete(progress)}else{RetainedCloneStep::Progress(progress)})
  })();
  conclude(effect,base,result,work,|step|step.progress(),reply)
 }
 fn terminal_is_empty(&self)->bool{self.all_empty()}
}
impl<R,S,D> Drop for RetainedListDiffApply<R,S,D>where R:RetireOwned+RetainedClone+RetainedKeyBytes+Send+Sync+'static,S:RetainedListStore<R>+Send+Sync+'static,S::Cursor:Send+'static,D:ListDeltaView<Row=R>+RetireOwned+Send+Sync+'static,D::Key:RetainedKeyBytes,D::Patch:RetainedRowPatch<R>{
 fn drop(&mut self){
  let empty=self.all_empty();
  assert!(std::thread::panicking()||empty,"typed list diff apply requires funded closure");
  if empty{unsafe{ManuallyDrop::drop(&mut self.messages)}}
 }
}

/// 🪆️ Names the nested list delta field of a sparse patch: its delta, its rows and its store, and how to reach them from the patch and from the row.
pub trait RetainedNestedList<R,P>:Send+'static{
 type Row:RetireOwned+RetainedClone+RetainedKeyBytes+Send+Sync+'static;
 type Store:RetainedListStore<Self::Row,Cursor:Send+'static>+Send+Sync+'static;
 type Delta:ListDeltaView<Row=Self::Row,Key:RetainedKeyBytes,Patch:RetainedRowPatch<Self::Row>>+RetireOwned+RetainedDiffFragment<Self::Store>+Send+Sync+'static;
 fn delta(patch:&P)->Option<&Self::Delta>;
 fn rows(row:&R)->&Self::Store;
 fn rows_mut(row:&mut R)->&mut Self::Store;
}
type NestChild<R,P,A>=RetainedListDiffApply<<A as RetainedNestedList<R,P>>::Row,<A as RetainedNestedList<R,P>>::Store,<A as RetainedNestedList<R,P>>::Delta>;

/// 🪆️ The funded child a row patch hosts for its nested list delta: a scan without allocation, then the list owner on the lent row, closed before the host's patch.
pub struct ListNest<R,P,A:RetainedNestedList<R,P>>{scan:Scan,child:Option<NestChild<R,P,A>>,prepared:bool,closing:bool,marker:PhantomData<fn()->(R,P)>}
impl<R,P,A:RetainedNestedList<R,P>> Default for ListNest<R,P,A>{fn default()->Self{Self{scan:Scan::default(),child:None,prepared:false,closing:false,marker:PhantomData}}}
impl<R,P,A:RetainedNestedList<R,P>> ListNest<R,P,A>{
 fn child(&self)->Result<&NestChild<R,P,A>,ValueError>{self.child.as_ref().ok_or_else(||invalid("typed list nest lost its child"))}
 fn settle(&mut self){if self.child.as_ref().is_some_and(|child|child.all_empty()){self.child=None;self.closing=false;self.prepared=false}}
}
impl<R:Send+Sync+'static,P:Send+Sync+'static,A:RetainedNestedList<R,P>> RetainedPatchNest<R,P> for ListNest<R,P,A>{
 const NESTED:bool=true;
 fn present(patch:&P)->bool{A::delta(patch).is_some()}
 fn scan(&mut self,patch:&P,row:&R)->RetainedNestScan{
  let Some(delta)=A::delta(patch)else{return RetainedNestScan::Ready};
  match self.scan.unit(delta,A::rows(row)){Unit::Go=>RetainedNestScan::Go,Unit::Ready=>RetainedNestScan::Ready,Unit::Found(_)=>{self.scan.found();RetainedNestScan::Go}Unit::Refuse((code,message))=>RetainedNestScan::Refuse(code,message)}
 }
 fn reset_scan(&mut self){self.scan=Scan::default()}
 fn refuse_demand(&self,patch:RetainedCloneRef<'_,P>,row:RetainedCloneRef<'_,R>,body:usize,max:u64)->Result<(RetirementDemand,u64),ValueError>{
  let delta=patch.project(1,|p:&P|A::delta(p).expect("a present nested delta"));let rows=row.project(1,|r:&R|A::rows(r));
  let Some(child)=self.child.as_ref()else{return Ok((scan_demand(),1))};
  Ok((child.preflight_demand(delta,rows,rows,body,max)?,child.preflight_work_demand(delta,rows,rows,body,max)?))
 }
 fn refuse_turn(&mut self,patch:RetainedCloneRef<'_,P>,row:RetainedCloneRef<'_,R>,body:usize,max:u64,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<RetainedDiffPreflightAdvance,OriginalRetirementFailure>{
  let delta=patch.project(1,|p:&P|A::delta(p).expect("a present nested delta"));let rows=row.project(1,|r:&R|A::rows(r));
  if let Some(child)=self.child.as_mut(){return child.preflight_turn(delta,rows,body,max,effect)}
  let made=effect.performed(1);
  match made{
   Ok(true)=>{self.child=Some(RetainedDiffApply::new());RetainedWorkOutcome{result:Ok(RetainedDiffPreflightAdvance::Progress(RetainedCloneProgress{copied_items:1,copied_bytes:scan_demand().copy_bytes,..Default::default()})),work:1}}
   Ok(false)=>RetainedWorkOutcome{result:Err(invalid("typed list nest cannot make its refusing child").into()),work:0},
   Err(error)=>RetainedWorkOutcome{result:Err(error.into()),work:0},
  }
 }
 fn take_messages(&mut self)->Vec<MutationMessage>{self.child.as_mut().map(|child|child.take_messages()).unwrap_or_default()}
 fn commit_demand(&self,patch:RetainedCloneRef<'_,P>,row:RetainedCloneRef<'_,R>,post:&R,body:usize,max:u64)->Result<(RetirementDemand,u64),ValueError>{
  let delta=patch.project(1,|p:&P|A::delta(p).expect("a present nested delta"));let rows=row.project(1,|r:&R|A::rows(r));
  let Some(child)=self.child.as_ref()else{return Ok((scan_demand(),1))};
  if !self.prepared{return Ok((child.preflight_demand(delta,rows,rows,body,max)?,child.preflight_work_demand(delta,rows,rows,body,max)?))}
  Ok((child.commit_demand(delta,rows,A::rows(post),body)?,child.commit_work_demand(delta,rows,A::rows(post),body)?))
 }
 fn commit_reply<'r>(&mut self,patch:RetainedCloneRef<'_,P>,row:RetainedCloneRef<'_,R>,post:&mut R,loan:Option<&mut OriginalRetirementCloseLoan<'_>>,body:usize,max:u64,effect:&mut RetainedAllocationEffect<'_>,capability:ApplyCapability,reply:Reply<'r>,recover:bool)->Result<Done<'r>,ValueError>{
  let delta=patch.project(1,|p:&P|A::delta(p).expect("a present nested delta"));let rows=row.project(1,|r:&R|A::rows(r));
  if self.child.is_none(){
   if recover||!effect.performed(1)?{return Err(invalid("typed list nest cannot make its child"))}
   self.child=Some(RetainedDiffApply::new());self.prepared=false;
   return Ok(reply.complete(Ok(RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:1,copied_bytes:scan_demand().copy_bytes,..Default::default()}))))
  }
  if !self.prepared{
   if recover{return Err(invalid("typed list nest preflight never pends"))}
   let child=self.child.as_mut().ok_or_else(||invalid("typed list nest lost its child"))?;
   let turn=child.preflight_turn(delta,rows,body,max,effect);
   let step=match turn.result{Ok(RetainedDiffPreflightAdvance::Progress(progress))=>Ok(RetainedCloneStep::Progress(progress)),Ok(RetainedDiffPreflightAdvance::Ready(progress,true))=>{self.prepared=true;Ok(RetainedCloneStep::Progress(progress))}Ok(RetainedDiffPreflightAdvance::Ready(..))=>Err(invalid("typed list nested delta was refused after its scan").into()),Err(error)=>Err(error)};
   return Ok(reply.complete(step))
  }
  let child=self.child.as_mut().ok_or_else(||invalid("typed list nest lost its child"))?;
  let post=A::rows_mut(post);
  match loan{Some(loan)=>child.commit_original_reply(delta,rows,post,loan,body,max,effect,capability,reply,recover),None=>child.commit_reply(delta,rows,post,body,max,effect,capability,reply,recover)}
 }
 fn commit_requires_original_birth(&self)->bool{self.prepared&&self.child.as_ref().is_some_and(|child|child.commit_birth())}
 fn commit_requires_original_control(&self)->bool{self.prepared&&self.child.as_ref().is_some_and(|child|child.commit_requires_original_control())}
 fn commit_original_birth_step(&mut self,original:&mut OriginalRetirementCloseLoan<'_>,grant:RetainedCloneGrant)->OriginalRetirementPoll{match self.child.as_mut(){Some(child)=>child.commit_original_birth_step(original,grant),None=>semio_framework_value::RetainedWorkPoll::Complete(RetainedWorkOutcome{result:Err(invalid("typed list nest lost its child").into()),work:0})}}
 fn begin_close(&mut self){self.closing=true;if let Some(child)=self.child.as_mut(){child.begin_close()}}
 fn release_if_closed(&mut self){self.settle()}
 fn close_started(&self)->bool{self.closing}
 fn close_demand(&self,body:usize)->Result<(RetirementDemand,u64),ValueError>{let child=self.child()?;Ok((child.close_demand(body)?,child.close_work_demand(body)?))}
 fn close_reply<'r>(&mut self,loan:Option<&mut OriginalRetirementCloseLoan<'_>>,body:usize,effect:&mut RetainedAllocationEffect<'_>,reply:Reply<'r>,recover:bool)->Result<Done<'r>,ValueError>{
  let child=self.child.as_mut().ok_or_else(||invalid("typed list nest lost its child"))?;
  let done=child.close_reply(loan,body,effect,reply,recover);
  self.settle();done
 }
 fn requires_original_birth(&self)->bool{self.child.as_ref().is_some_and(|child|child.close_birth())}
 fn requires_original_control(&self)->bool{self.child.as_ref().is_some_and(|child|RetainedDiffApply::requires_original_control(child))}
 fn close_original_birth_step(&mut self,original:&mut OriginalRetirementCloseLoan<'_>,grant:RetainedCloneGrant)->OriginalRetirementPoll{match self.child.as_mut(){Some(child)=>RetainedDiffApply::close_original_birth_step(child,original,grant),None=>semio_framework_value::RetainedWorkPoll::Complete(RetainedWorkOutcome{result:Err(invalid("typed list nest lost its child").into()),work:0})}}
 fn terminal_is_empty(&self)->bool{self.child.is_none()}
}
