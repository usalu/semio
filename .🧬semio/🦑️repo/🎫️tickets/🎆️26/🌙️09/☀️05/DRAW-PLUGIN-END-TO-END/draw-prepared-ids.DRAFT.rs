//! 📦️ Draft: caller-funded raw Drawing ID materialization; no allocator calls.
use semio_framework_value::{RetainedAllocationEffect,RetainedCloneProgress,RetirementDemand,ValueError};
use semio_framework_value::paged::PagedUtf8;
use semio_os_kernel::DomainSelection;
use std::mem::{ManuallyDrop,size_of};

#[derive(Debug,PartialEq,Eq)]
pub enum Step { Pending, Progress, StorageReady, RowReady, Invalid }
pub struct Turn { pub step:Step,pub progress:RetainedCloneProgress }
fn turn(step:Step,bytes:usize)->Turn { Turn{step,progress:if bytes==0 {Default::default()} else {RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()}}} }

/// 🔐️ Callers fund every supplied owner, pin the exact row identity, and retire incomplete custody.
pub struct PreparedIds { selection:ManuallyDrop<Option<DomainSelection>>, chunk:usize, offset:usize, expected:usize, building:bool, anchor_target:bool, max_targets:usize }
impl PreparedIds {
 /// 🎟️ The funded selection must be private, empty, and already own its final ids capacity.
 pub fn new(selection:DomainSelection)->Result<Self,DomainSelection>{
  if !selection.ids.is_empty(){return Err(selection)}
  let max_targets=selection.ids.capacity();
  Ok(Self{selection:ManuallyDrop::new(Some(selection)),chunk:0,offset:0,expected:0,building:false,anchor_target:false,max_targets})
 }
 /// 🏦️ Fund one bounded, original vector backing before admitting any row.
 pub fn reserve_targets(&mut self,maximum:usize,effect:&mut RetainedAllocationEffect<'_>)->Result<Turn,ValueError>{
  if self.building{return Ok(turn(Step::Invalid,0))}
  let Some(selection)=self.selection.as_mut() else{return Ok(turn(Step::Invalid,0))};
  if !selection.ids.is_empty(){return Ok(turn(Step::Invalid,0))}
  if selection.ids.capacity()>=maximum && self.max_targets>=maximum{return Ok(turn(Step::StorageReady,0))}
  if selection.ids.capacity()!=0{return Ok(turn(Step::Invalid,0))}
  let capacity=maximum.checked_mul(size_of::<String>()).ok_or_else(||ValueError::invariant("target vector capacity overflow"))?;
  let demand=RetirementDemand{copy_bytes:size_of::<usize>(),capacity_bytes:capacity,depth:1,..Default::default()};
  if !semio_framework_value::retained_clone::retained_clone_grant_admits(effect.grant(),demand)||effect.remaining_work_units()?<1{return Ok(turn(Step::Pending,0))}
  if effect.actual().is_some(){return Err(ValueError::invariant("target vector allocation marker occupied"))}
  if !effect.performed(1)?{return Ok(turn(Step::Pending,0))}
  let mut ledger=semio_framework_value_persistent::work::RetainedWorkLedger::new(effect.grant());
  let result=ledger.contiguous(&mut selection.ids,maximum,effect.actual());let progress=ledger.receipt();
  result.map_err(|message|ValueError::invariant(message).with_retained_progress(progress))?;
  self.max_targets=maximum;
  let progress=RetainedCloneProgress{copied_items:1,copied_bytes:progress.copied_bytes+size_of::<usize>(),..progress};
  Ok(Turn{step:Step::Progress,progress})
 }
 /// 🧾️ Moves a separately funded empty string only when its complete length and destination slot fit.
 pub fn begin(&mut self,source:&PagedUtf8<{usize::MAX}>,storage:&mut Option<String>,effect:&mut RetainedAllocationEffect<'_>)->Result<Turn,ValueError>{
  if self.building{return Ok(turn(Step::Invalid,0))}
  let Some(selection)=self.selection.as_mut() else {return Ok(turn(Step::Invalid,0))};
  let Some(value)=storage.as_ref() else {return Ok(turn(Step::Invalid,0))};
  if source.is_empty() || !value.is_empty() || value.capacity()<source.len() || selection.ids.len()>=self.max_targets || selection.ids.len()==selection.ids.capacity(){return Ok(turn(Step::Invalid,0))}
  let bytes=size_of::<String>()+3*size_of::<usize>();
  let demand=RetirementDemand{copy_bytes:bytes,depth:1,..Default::default()};
  if !semio_framework_value::retained_clone::retained_clone_grant_admits(effect.grant(),demand)||effect.remaining_work_units()?<1{return Ok(turn(Step::Pending,0))}
  if !effect.performed(1)? {return Ok(turn(Step::Pending,0))}
  selection.ids.push(storage.take().expect("checked original owner"));self.chunk=0;self.offset=0;self.expected=source.len();self.anchor_target=false;self.building=true;
  Ok(turn(Step::Progress,bytes))
 }
 /// 🌱️ Birth an empty original inside the existing funded vector slot.
 pub fn begin_original(&mut self,source:&PagedUtf8<{usize::MAX}>,effect:&mut RetainedAllocationEffect<'_>)->Result<Turn,ValueError>{
  if self.building || source.is_empty(){return Ok(turn(Step::Invalid,0))}
  let Some(selection)=self.selection.as_mut() else{return Ok(turn(Step::Invalid,0))};
  if selection.ids.len()>=self.max_targets || selection.ids.len()==selection.ids.capacity(){return Ok(turn(Step::Invalid,0))}
  let bytes=size_of::<String>()+3*size_of::<usize>();
  if !semio_framework_value::retained_clone::retained_clone_grant_admits(effect.grant(),RetirementDemand{copy_bytes:bytes,depth:1,..Default::default()})||effect.remaining_work_units()?<1{return Ok(turn(Step::Pending,0))}
  if !effect.performed(1)?{return Ok(turn(Step::Pending,0))}
  selection.ids.push(String::new());self.chunk=0;self.offset=0;self.expected=source.len();self.anchor_target=false;self.building=true;Ok(turn(Step::Progress,bytes))
 }
 /// ⚓️ Begin a separately owned raw anchor after the selected row has been copied.
 pub fn begin_anchor(&mut self,source:&PagedUtf8<{usize::MAX}>,effect:&mut RetainedAllocationEffect<'_>)->Result<Turn,ValueError>{
  if self.building||source.is_empty(){return Ok(turn(Step::Invalid,0))}
  let Some(selection)=self.selection.as_mut() else{return Ok(turn(Step::Invalid,0))};
  if selection.anchor_id.is_some(){return Ok(turn(Step::Invalid,0))}
  let bytes=size_of::<String>()+3*size_of::<usize>();
  if !semio_framework_value::retained_clone::retained_clone_grant_admits(effect.grant(),RetirementDemand{copy_bytes:bytes,depth:1,..Default::default()})||effect.remaining_work_units()?<1{return Ok(turn(Step::Pending,0))}
  if !effect.performed(1)?{return Ok(turn(Step::Pending,0))}
  selection.anchor_id=Some(String::new());self.chunk=0;self.offset=0;self.expected=source.len();self.anchor_target=true;self.building=true;Ok(turn(Step::Progress,bytes))
 }
 /// 🏦️ Fund the current original string before writing any raw identity bytes.
 pub fn reserve_original(&mut self,effect:&mut RetainedAllocationEffect<'_>)->Result<Turn,ValueError>{
  if !self.building{return Ok(turn(Step::Invalid,0))}
  let Some(target)=self.selection.as_mut().and_then(|s|if self.anchor_target{s.anchor_id.as_mut()}else{s.ids.last_mut()}) else{return Ok(turn(Step::Invalid,0))};
  if target.capacity()>=self.expected{return Ok(turn(Step::StorageReady,0))}
  if !target.is_empty(){return Ok(turn(Step::Invalid,0))}
  let demand=RetirementDemand{capacity_bytes:self.expected,depth:1,..Default::default()};
  if !semio_framework_value::retained_clone::retained_clone_grant_admits(effect.grant(),demand)||effect.remaining_work_units()?<1{return Ok(turn(Step::Pending,0))}
  if effect.actual().is_some(){return Err(ValueError::invariant("raw id allocation marker occupied"))}
  if !effect.performed(1)?{return Ok(turn(Step::Pending,0))}
  let mut ledger=semio_framework_value_persistent::work::RetainedWorkLedger::new(effect.grant());
  let result=ledger.reserve_string(target,self.expected,effect.actual());let progress=ledger.receipt();
  result.map_err(|message|ValueError::invariant(message).with_retained_progress(progress))?;
  Ok(Turn{step:Step::Progress,progress})
 }
 /// ⏭️ Reborrow the same pinned source on every call; copies only complete UTF-8 characters.
 pub fn advance(&mut self,source:&PagedUtf8<{usize::MAX}>,effect:&mut RetainedAllocationEffect<'_>)->Result<Turn,ValueError>{
  if !self.building || source.len()!=self.expected{return Ok(turn(Step::Invalid,0))}
  let Some(selection)=self.selection.as_mut() else{return Ok(turn(Step::Invalid,0))};
  let target=if self.anchor_target{selection.anchor_id.as_mut()}else{selection.ids.last_mut()};
  let Some(target)=target else{return Ok(turn(Step::Invalid,0))};
  let chunks=source.retained_chunks();
  if self.chunk==chunks.len(){
   if target.len()!=self.expected{return Ok(turn(Step::Invalid,0))}
   if effect.remaining_work_units()?<1 || !semio_framework_value::retained_clone::retained_clone_grant_admits(effect.grant(),RetirementDemand{copy_bytes:size_of::<usize>(),depth:1,..Default::default()}){return Ok(turn(Step::Pending,0))}
   if !effect.performed(1)?{return Ok(turn(Step::Pending,0))}
   self.building=false;return Ok(turn(Step::RowReady,size_of::<usize>()))
  }
  if self.chunk>chunks.len(){return Ok(turn(Step::Invalid,0))}
  if !semio_framework_value::retained_clone::retained_clone_grant_admits(effect.grant(),RetirementDemand{copy_bytes:size_of::<usize>(),depth:1,..Default::default()}) {return Ok(turn(Step::Pending,0))}
  let result=chunks.get_source_step(self.chunk,effect.remaining_work_units()?);
  let work=u64::try_from(result.work).map_err(|_|ValueError::invariant("raw id lookup work overflow"))?;
  if work>0 && !effect.performed(work)?{return Err(ValueError::invariant("raw id lookup exceeded work authority"))}
  let Some(chunk)=result.result.map_err(ValueError::from)? else{return Ok(turn(Step::Pending,0))};
  if self.offset>chunk.len() || !chunk.is_char_boundary(self.offset){return Ok(turn(Step::Invalid,0))}
  let available=effect.grant().maximum_copy_bytes.saturating_sub(size_of::<usize>()).min(usize::try_from(effect.remaining_work_units()?).unwrap_or(usize::MAX));
  let mut end=self.offset.saturating_add(available).min(chunk.len());while !chunk.is_char_boundary(end){end-=1}
  if end==self.offset && self.offset<chunk.len(){return Ok(turn(Step::Pending,0))}
  let copied=end-self.offset;
  if target.len().checked_add(copied).map_or(true,|n|n>self.expected || n>target.capacity()){return Ok(turn(Step::Invalid,0))}
  if !semio_framework_value::retained_clone::retained_clone_grant_admits(effect.grant(),RetirementDemand{copy_bytes:copied+size_of::<usize>(),depth:1,..Default::default()}) || effect.remaining_work_units()? < (copied as u64).saturating_add(1){return Ok(turn(Step::Pending,0))}
  if !effect.performed((copied as u64)+1)?{return Ok(turn(Step::Pending,0))}
  target.push_str(&chunk[self.offset..end]);self.offset=end;
  if self.offset==chunk.len(){self.chunk+=1;self.offset=0}
  Ok(turn(Step::Progress,copied+size_of::<usize>()))
 }
 /// 🧳️ Actor must pay the move and route this exact owner to commit or paid retirement.
 pub fn take_owned(&mut self)->Option<DomainSelection>{self.selection.take()}
 pub fn row_incomplete(&self)->bool{self.building}
}
impl Drop for PreparedIds { fn drop(&mut self){if self.selection.is_some() && !std::thread::panicking(){panic!("prepared Drawing selection dropped without owner handoff")}} }
