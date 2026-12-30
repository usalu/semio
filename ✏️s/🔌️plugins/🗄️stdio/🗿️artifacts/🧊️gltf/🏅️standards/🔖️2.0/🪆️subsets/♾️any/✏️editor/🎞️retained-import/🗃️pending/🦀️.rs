//! 🗃️ An instance-owned, funded pending pick; each file keeps its original allocation.
use semio_framework_job::{admit_original_construction_settled,OriginalConstructionAdmission,OriginalConstructionDemand,OriginalSourceBinding,OriginalTurnFailure,StepContext};
use semio_framework_value::{RetainedCloneProgress,RetainedWorkOutcome,ValueError,ValueRefusalKind,retirement::controlled::ControlledRetirement};
use semio_plugin::{ArtifactInferenceSessionAccess,ArtifactInstanceOperationOwnerHandle};
use std::mem::size_of;

pub type Files=Vec<(String,Vec<u8>)>;
const SESSION:&str="stdio.gltf.pending-pick";
const MAXIMUM_FILES:usize=4096;
const MATCH_UNITS:usize=16_384;
fn invalid(message:&'static str)->ValueError{ValueError::literal(ValueRefusalKind::InvalidValue,message)}
fn limit(message:&'static str)->ValueError{ValueError::literal(ValueRefusalKind::OwnershipLimit,message)}

fn parse_sequence(text:&str)->Result<u64,ValueError>{if text.is_empty()||text.len()>19||text.len()>1&&text.starts_with('0')||!text.bytes().all(|byte|byte.is_ascii_digit()){return Err(invalid("the pick sequence is invalid"))}text.parse::<u64>().map_err(|_|invalid("the pick sequence is invalid"))}
fn lifecycle_debit(cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{let grant=cx.retained_grant();let copy=size_of::<Option<u64>>()+4*size_of::<bool>();if cx.is_cancelled()||cx.should_yield()||grant.maximum_items==0||grant.maximum_copy_bytes<copy||grant.maximum_depth==0{return Ok(false)}cx.consume_fuel(1);cx.consume_retained(RetainedCloneProgress{copied_items:1,copied_bytes:copy,..Default::default()})?;Ok(true)}

/// 🪪️ Original pick metadata donated by the initiating command.
#[derive(Default,semio_framework_value::RetireOwned)]
pub struct PickIdentity{pub sequence:Option<String>,pub mode:Option<String>,pub id:Option<String>,pub slot:Option<String>}
/// 🚦️ The shipped file operation selected by the completed pick.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum ImportMode{Open,Add,Image}
/// 🪪️ A turn-local view of the completed operation-owned target.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct PickDecision<'a>{pub mode:ImportMode,pub id:Option<&'a str>,pub slot:Option<&'a str>}
impl PickIdentity{
 fn decision(&self)->PickDecision<'_>{let mode=match self.mode.as_deref(){Some("add")=>ImportMode::Add,Some("image")=>ImportMode::Image,_=>ImportMode::Open};PickDecision{mode,id:self.id.as_deref(),slot:self.slot.as_deref()}}
}
/// 📏️ Bounds and source identity for one new pick.
#[derive(semio_framework_value::RetireOwned)]
pub struct PickStart{pub identity:PickIdentity,pub total:usize,pub file_limit:usize,pub pick_limit:usize}
/// 🔎️ Borrows the current command's original identity without copying it.
#[derive(Clone,Copy)]
pub struct PickKey<'a>{pub sequence:Option<&'a str>,pub mode:Option<&'a str>,pub id:Option<&'a str>,pub slot:Option<&'a str>}
#[derive(semio_framework_value::RetireOwned)]
struct Pick{identity:PickIdentity,total:usize,file_limit:usize,pick_limit:usize,bytes:usize,files:Files,ready:bool,stage_inflight:bool,finished:bool}

/// 🧺️ Mounted instance-owned pick and its incremental retirement frontier.
#[derive(semio_framework_value::RetireOwned)]
#[value(send_only)]
pub struct PendingPickSession{pick:ControlledRetirement<Pick>,latest:Option<u64>,active:bool,scoped:bool,complete:bool,replacing:Option<u64>,aborting:bool}
impl PendingPickSession{
 /// 🌱️ Admits an empty session under the original operation source.
 pub fn new_funded(cx:&mut StepContext<'_>)->Result<Option<Self>,OriginalTurnFailure>{
  cx.original_source_parent()?;let grant=cx.retained_grant();if cx.is_cancelled()||cx.should_yield()||grant.maximum_items==0||grant.maximum_depth==0{return Ok(None)}
  cx.consume_fuel(1);cx.consume_retained(RetainedCloneProgress{copied_items:1,..Default::default()})?;Ok(Some(Self{pick:ControlledRetirement::empty(),latest:None,active:false,scoped:false,complete:false,replacing:None,aborting:false}))
 }
 pub fn empty(&self)->bool{self.pick.terminal_is_empty()}
 /// 🟢️ Reserves a newer canonical scoped pick, draining its predecessor before admission.
 pub fn begin_sequence(&mut self,sequence:&str,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
  let value=parse_sequence(sequence)?;if self.replacing.is_some_and(|pending|pending!=value){return Err(invalid("another pick is being admitted").into())}if self.replacing.is_none(){if self.latest.is_some_and(|latest|value<=latest){return Err(invalid("the pick could not begin").into())}if !lifecycle_debit(cx)?{return Ok(false)}self.replacing=Some(value)}
  if !self.pick.terminal_is_empty(){self.abandon(cx)?;return Ok(false)}if !lifecycle_debit(cx)?{return Ok(false)}self.latest=Some(value);self.active=true;self.scoped=true;self.complete=false;self.aborting=false;self.replacing=None;Ok(true)
 }
 /// 🏁️ Finishes a published scoped pick or aborts its exact owner, with incremental drain.
 pub fn end_sequence(&mut self,sequence:&str,finish:bool,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
  let value=parse_sequence(sequence)?;let pending=self.replacing==Some(value);if !pending&&(!self.scoped||self.latest!=Some(value)||(!self.active&&!self.aborting)){return Err(invalid("the pick is not active").into())}if finish&&(!self.complete||pending){return Err(invalid("the pick is not complete").into())}if !self.aborting{if !lifecycle_debit(cx)?{return Ok(false)}self.aborting=true;self.active=false}
  if !self.pick.terminal_is_empty(){self.abandon(cx)?;return Ok(false)}if !lifecycle_debit(cx)?{return Ok(false)}if pending{self.latest=Some(value);self.replacing=None;self.scoped=true}self.aborting=false;self.complete=false;Ok(true)
 }
 /// 🗑️ Drains an unscoped host pick without affecting a scoped owner.
 pub fn abort_unscoped(&mut self,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{if self.scoped||self.replacing.is_some(){return Err(invalid("the pick requires its sequence").into())}if !self.pick.terminal_is_empty(){self.abandon(cx)?;return Ok(false)}self.complete=false;Ok(true)}
 fn validate_sequence(&self,sequence:Option<&str>)->Result<(),ValueError>{if self.replacing.is_some()||self.aborting{return Err(invalid("the file belongs to an inactive pick"))}if self.scoped{if !self.active||sequence.and_then(|s|parse_sequence(s).ok())!=self.latest{return Err(invalid("the file belongs to an inactive pick"))}}else if sequence.is_some(){return Err(invalid("the file belongs to an inactive pick"))}Ok(())}
 /// 🟢️ Donates an admitted identity and reserves one fixed metadata slot per declared file.
 pub fn begin(&mut self,source:&mut Option<PickStart>,turn:&mut BeginTurn,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
  if turn.done{return Ok(true)}
  if turn.total.is_none(){if !self.pick.terminal_is_empty(){if self.scoped{return Err(invalid("the previous pick is still owned").into())}self.abandon(cx)?;return Ok(false)}let start=source.as_ref().ok_or_else(||invalid("a pick is required"))?;self.validate_sequence(start.identity.sequence.as_deref())?;if start.total==0||start.total>MAXIMUM_FILES{return Err(invalid("the file count is invalid").into())}turn.total=Some(start.total)}
  let total=turn.total.unwrap();let capacity=total.checked_mul(size_of::<(String,Vec<u8>)>()).ok_or_else(||limit("file metadata exceeds its limit"))?;let copy=size_of::<Pick>()+size_of::<PickStart>();
  if self.pick.original().is_none()&&source.is_none(){return Err(invalid("a pick is required").into())}
  let slot=self.pick.original_slot_mut().ok_or_else(||ValueError::invariant("pick retirement is in progress"))?;
  let ready=admit_original_construction_settled(cx,&mut turn.admission,slot,OriginalConstructionDemand{items:1,copy_bytes:copy,capacity_bytes:capacity,release_bytes:0,depth:1},1,|_,actual|{
   let layout=std::alloc::Layout::array::<(String,Vec<u8>)>(total).expect("bounded file metadata layout");let pointer=unsafe{std::alloc::alloc(layout)}.cast::<(String,Vec<u8>)>();let result=if pointer.is_null(){Err(ValueError::literal(ValueRefusalKind::AllocationFailed,"file metadata allocation refused"))}else{let files=unsafe{Vec::from_raw_parts(pointer,0,total)};let allocated=layout.size();*actual=Some(allocated);let start=source.take().expect("original pick start remains in its command");Ok((Pick{identity:start.identity,total,file_limit:start.file_limit,pick_limit:start.pick_limit,bytes:0,files,ready:false,stage_inflight:false,finished:false},RetainedCloneProgress{copied_items:1,copied_bytes:copy,retained_capacity_bytes:allocated,..Default::default()}))};RetainedWorkOutcome{result,work:1}
  })?;if ready{self.pick.original_mut().expect("settled pick exists").ready=true}turn.done=ready;Ok(ready)
 }
 /// 📏️ Validates the next file and quotes the actual remaining pick capacity.
 pub fn remaining(&mut self,index:usize,total:usize,key:PickKey<'_>,check:&mut PickCheck,cx:&mut StepContext<'_>)->Result<Option<usize>,OriginalTurnFailure>{
  self.validate_sequence(key.sequence)?;let pick=self.pick.original_mut().ok_or_else(||invalid("the pick is not active"))?;if !pick.ready||pick.stage_inflight||pick.finished||total!=pick.total||index!=pick.files.len()||index>=pick.total{return Err(invalid("the files of this pick are incomplete").into())}if !check.identity.matches(&pick.identity,key,cx)?{return Ok(None)}Ok(Some(pick.pick_limit-pick.bytes))
 }
 /// 📥️ Donates one file only after incremental identity and extent validation.
 pub fn stage(&mut self,index:usize,total:usize,key:PickKey<'_>,source:&mut Option<(String,Vec<u8>)>,turn:&mut StageTurn,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
  if turn.done{return Ok(true)}
  self.validate_sequence(key.sequence)?;let pick=self.pick.original_mut().ok_or_else(||invalid("the pick is not active"))?;
  if turn.output.is_none(){if !pick.ready||pick.stage_inflight||pick.finished||total!=pick.total||index!=pick.files.len()||index>=pick.total{return Err(invalid("the files of this pick are incomplete").into())}if !turn.identity.matches(&pick.identity,key,cx)?{return Ok(false)}let file=source.as_ref().ok_or_else(||invalid("a file is required"))?;if file.1.len()>pick.file_limit{return Err(limit("the file is too large").into())}if pick.bytes.checked_add(file.1.len()).filter(|n|*n<=pick.pick_limit).is_none(){return Err(limit("the files are too large").into())}}
  let copy=size_of::<(String,Vec<u8>)>()+size_of::<Option<(String,Vec<u8>)>>();
  let ready=admit_original_construction_settled(cx,&mut turn.admission,&mut turn.output,OriginalConstructionDemand{items:1,copy_bytes:copy,capacity_bytes:0,release_bytes:0,depth:1},1,|_,_|{let file=source.take().expect("validated original file remains owned");pick.bytes+=file.1.len();pick.files.push(file);pick.stage_inflight=true;RetainedWorkOutcome{result:Ok(((),RetainedCloneProgress{copied_items:1,copied_bytes:copy,..Default::default()})),work:1}})?;if ready{pick.stage_inflight=false}turn.done=ready;Ok(ready)
 }
 /// 📤️ Donates the whole complete package into the final job without copying its files.
 pub fn finish(&mut self,key:PickKey<'_>,turn:&mut FinishTurn,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
  if turn.binding.is_some_and(|binding|!binding.matches(cx)){return Err(ValueError::invariant("completed pick source changed").into())}
  if turn.done{return Ok(true)}
  self.validate_sequence(key.sequence)?;let pick=self.pick.original_mut().ok_or_else(||invalid("the pick is not active"))?;
  if turn.output.is_none(){if !pick.ready||pick.stage_inflight||pick.finished||pick.files.len()!=pick.total{return Err(invalid("the files of this pick are incomplete").into())}if !turn.identity.matches(&pick.identity,key,cx)?{return Ok(false)}}
  let copy=size_of::<Files>()+size_of::<Option<Files>>()+size_of::<PickIdentity>()+size_of::<Option<PickIdentity>>()+size_of::<Option<OriginalSourceBinding>>()+size_of::<bool>();
  let owner=OriginalSourceBinding::borrow(cx);let binding=&mut turn.binding;let completed=&mut turn.completed;
  let ready=admit_original_construction_settled(cx,&mut turn.admission,&mut turn.output,OriginalConstructionDemand{items:1,copy_bytes:copy,capacity_bytes:0,release_bytes:0,depth:1},1,|_,_|{pick.finished=true;let files=std::mem::take(&mut pick.files);*completed=Some(std::mem::take(&mut pick.identity));*binding=Some(owner);RetainedWorkOutcome{result:Ok((files,RetainedCloneProgress{copied_items:1,copied_bytes:copy,..Default::default()})),work:1}})?;if ready{self.complete=true}turn.done=ready;Ok(ready)
 }
 /// ♻️ Drains the pick in funded steps, including after an owner-scoped Abort.
 pub fn abandon(&mut self,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{super::retirement::step(&mut self.pick,cx)}
}

/// 🏛️ Lends the mounted instance's session using an access cursor belonging to this operation.
pub fn with_session<R>(owner:&ArtifactInstanceOperationOwnerHandle,access:&mut ArtifactInferenceSessionAccess<PendingPickSession>,cx:&mut StepContext<'_>,apply:impl FnOnce(&mut PendingPickSession,&mut StepContext<'_>)->Result<R,OriginalTurnFailure>)->Result<Option<R>,OriginalTurnFailure>{owner.with_inference_session(SESSION,access,cx,PendingPickSession::new_funded,apply)?.transpose()}

/// 🧵️ Retains source binding and paid construction across interrupted turns.
#[derive(Default,semio_framework_value::RetireOwned)]
pub struct BeginTurn{admission:OriginalConstructionAdmission,total:Option<usize>,done:bool}
impl BeginTurn{pub fn done(&self)->bool{self.done}}
#[derive(Default,semio_framework_value::RetireOwned)]
struct IdentityMatch{field:usize,byte:usize,binding:Option<[(usize,usize);4]>,operation:Option<(u64,u64)>}
impl IdentityMatch{
 fn matches(&mut self,identity:&PickIdentity,key:PickKey<'_>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
  if cx.is_cancelled(){return Err(ValueError::literal(ValueRefusalKind::Canceled,"the pick was cancelled").into())}
  let stored=[identity.sequence.as_deref(),identity.mode.as_deref(),identity.id.as_deref(),identity.slot.as_deref()];let offered=[key.sequence,key.mode,key.id,key.slot];let binding=offered.map(|value|value.map_or((0,0),|text|(text.as_ptr() as usize,text.len())));let operation=(cx.operation().0,cx.generation().0);if self.binding.is_some_and(|bound|bound!=binding)||self.operation.is_some_and(|bound|bound!=operation){return Err(ValueError::invariant("pick identity source changed during validation").into())}if cx.fuel_remaining()==0{return Ok(false)}self.binding=Some(binding);self.operation=Some(operation);let mut budget=usize::try_from(cx.fuel_remaining()).unwrap_or(usize::MAX).min(MATCH_UNITS);let mut work=0usize;
  while self.field<stored.len()&&budget>0{let(left,right)=(stored[self.field],offered[self.field]);if left.is_none()!=right.is_none(){cx.consume_work((work+1) as u128);return Err(invalid("the file belongs to another pick").into())}let(left,right)=(left.unwrap_or("").as_bytes(),right.unwrap_or("").as_bytes());if left.len()!=right.len(){cx.consume_work((work+1) as u128);return Err(invalid("the file belongs to another pick").into())}if self.byte==left.len(){self.field+=1;self.byte=0;budget-=1;work+=1;continue}if left[self.byte]!=right[self.byte]{cx.consume_work((work+1) as u128);return Err(invalid("the file belongs to another pick").into())}self.byte+=1;budget-=1;work+=1;}cx.consume_work(work as u128);Ok(self.field==stored.len())
 }
}
/// 📏️ One operation's resumable, source-bound remaining-capacity check.
#[derive(Default,semio_framework_value::RetireOwned)]
pub struct PickCheck{identity:IdentityMatch}
/// 🧵️ One operation's resumable file donation.
#[derive(Default,semio_framework_value::RetireOwned)]
pub struct StageTurn{admission:OriginalConstructionAdmission,identity:IdentityMatch,output:Option<()>,done:bool}
impl StageTurn{pub fn done(&self)->bool{self.done}}
/// 🧵️ One operation's resumable completed-package donation.
#[derive(Default,semio_framework_value::RetireOwned)]
pub struct FinishTurn{admission:OriginalConstructionAdmission,identity:IdentityMatch,output:Option<Files>,completed:Option<PickIdentity>,binding:Option<OriginalSourceBinding>,done:bool}
impl FinishTurn{pub fn done(&self)->bool{self.done}
 /// 🪪️ Lends the settled original target only to the same finishing operation.
 pub fn decision(&self,cx:&StepContext<'_>)->Option<PickDecision<'_>>{if cx.is_cancelled()||!self.done||self.binding.is_none_or(|binding|!binding.matches(cx)){return None}self.completed.as_ref().map(PickIdentity::decision)}
 /// 🗂️ Lends the settled original files with their completed identity.
 pub fn files(&self)->Option<&Files>{if self.done{self.output.as_ref()}else{None}}
 /// 📦️ Borrows the settled package as part of this final work owner.
 pub fn files_mut(&mut self)->Option<&mut Option<Files>>{if self.done{Some(&mut self.output)}else{None}}}

#[cfg(test)]
#[path="🧪️tests/🦀️.rs"]
mod tests;
