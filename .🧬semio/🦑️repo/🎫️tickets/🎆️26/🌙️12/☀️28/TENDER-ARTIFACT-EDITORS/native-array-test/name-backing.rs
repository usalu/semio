//! 🧪️ Isolated original-work backing for the PDF name-index migration.
use semio_framework_value_control_contract::{OriginalEffectReply,OriginalEffectReplyComplete,OriginalWorkBindingIdentity,RetainedAllocationEffect,RetainedCloneProgress,RetainedCloneStep,RetirementDemand,ValueError,retained_clone_grant_admits};
use semio_framework_value_native_array_backing::NativeArrayBacking;

const ARENA:usize=65_536;
const SLOTS:usize=512;
const BLOCK:usize=256;
const ZERO:[u8;BLOCK]=[0;BLOCK];

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct NameSlot { pub hash:u64,pub start:usize,pub len:usize }
type Bytes=NativeArrayBacking<u8,ARENA>;
type Table=NativeArrayBacking<Option<NameSlot>,SLOTS>;

/// 📦️ Fixed native arrays retain their original work until both allocations close.
pub struct NameBacking { bytes:Bytes,table:Table,byte_limit:usize,slot_limit:usize,source:Option<OriginalWorkBindingIdentity>,closing:bool }
impl NameBacking {
 pub fn new(byte_limit:usize,slot_limit:usize)->Option<Self>{if byte_limit>ARENA||slot_limit==0||slot_limit>SLOTS{return None}Some(Self{bytes:Bytes::new(),table:Table::new(),byte_limit,slot_limit,source:None,closing:false})}
 fn authenticate(&self,effect:&RetainedAllocationEffect<'_>)->Result<(),ValueError>{if !self.source.is_some_and(|source|source.matches_source(effect)){return Err(ValueError::invariant("name backing changed original Source"))}Ok(())}
 pub fn ready(&self)->bool{!self.closing&&self.bytes.reserved()&&self.table.reserved()&&self.bytes.initialized()==self.byte_limit&&self.table.initialized()==self.slot_limit}
 pub fn terminal_is_empty(&self)->bool{self.bytes.terminal_is_empty()&&self.table.terminal_is_empty()}
 pub fn begin_close(&mut self){self.closing=true;}
 pub fn byte(&self,index:usize)->Option<u8>{self.bytes.as_slice()?.get(index).copied()}
 pub fn slot(&self,index:usize)->Option<Option<NameSlot>>{self.table.as_slice()?.get(index).copied()}
 fn source_demand(mut demand:RetirementDemand)->Result<RetirementDemand,ValueError>{demand.copy_bytes=demand.copy_bytes.checked_add(std::mem::size_of::<Option<OriginalWorkBindingIdentity>>()).ok_or_else(||ValueError::invariant("source binding quote overflow"))?;Ok(demand)}
 pub fn next(&self)->Result<(RetirementDemand,u64),ValueError>{
  if self.closing {
   if self.table.initialized()>0{let n=self.table.initialized().min(BLOCK);return Ok((Table::discard_demand(n)?,Table::discard_work(n)?))}
   if self.table.reserved(){return Ok((self.table.release_demand()?,1))}
   if self.bytes.initialized()>0{let n=self.bytes.initialized().min(BLOCK);return Ok((Bytes::discard_demand(n)?,Bytes::discard_work(n)?))}
   if self.bytes.reserved(){return Ok((Self::source_demand(self.bytes.release_demand()?)?,1))}
   return Ok((RetirementDemand::default(),0));
  }
  if !self.bytes.reserved(){return Ok((Self::source_demand(Bytes::reserve_demand()?)?,1))}
  if self.bytes.initialized()<self.byte_limit{let n=(self.byte_limit-self.bytes.initialized()).min(BLOCK);return Ok((Bytes::copy_demand(n)?,Bytes::copy_work(n)?))}
  if !self.table.reserved(){return Ok((Table::reserve_demand()?,1))}
  if self.table.initialized()<self.slot_limit{let n=(self.slot_limit-self.table.initialized()).min(BLOCK);return Ok((Table::fill_none_demand(n)?,Table::fill_none_work(n)?))}
  Ok((RetirementDemand::default(),0))
 }
 pub fn step<'r>(&mut self,effect:&mut RetainedAllocationEffect<'_>,reply:OriginalEffectReply<'r,RetainedCloneStep,ValueError>)->Result<OriginalEffectReplyComplete<'r,RetainedCloneStep,ValueError>,ValueError>{
  if self.source.is_some(){self.authenticate(effect)?;}
  if self.closing {
   if self.table.initialized()>0{return self.table.discard_copy(self.table.initialized().min(BLOCK),effect,reply)}
   if self.table.reserved(){return self.table.release_into(effect,reply)}
   if self.bytes.initialized()>0{return self.bytes.discard_copy(self.bytes.initialized().min(BLOCK),effect,reply)}
   if self.bytes.reserved(){
    let d=Self::source_demand(self.bytes.release_demand()?)?;if effect.remaining_work_units()?<1||!retained_clone_grant_admits(effect.grant(),d){return Ok(reply.complete(Ok(RetainedCloneStep::Progress(RetainedCloneProgress::default()))))}
    let mut inner=None;drop(self.bytes.release_into(effect,OriginalEffectReply::borrow(&mut inner)?)?);let step=inner.take().ok_or_else(||ValueError::invariant("missing array release reply"))??;let mut p=step.progress();
    if p.copied_items!=0{self.source=None;p.copied_bytes+=std::mem::size_of::<Option<OriginalWorkBindingIdentity>>();}
    return Ok(reply.complete(Ok(RetainedCloneStep::Progress(p))));
   }
   return Ok(reply.complete(Ok(RetainedCloneStep::Complete(RetainedCloneProgress::default()))));
  }
  if !self.bytes.reserved(){
   let d=Self::source_demand(Bytes::reserve_demand()?)?;if effect.remaining_work_units()?<1||!retained_clone_grant_admits(effect.grant(),d){return Ok(reply.complete(Ok(RetainedCloneStep::Progress(RetainedCloneProgress::default()))))}
   let mut inner=None;drop(self.bytes.reserve_into(effect,OriginalEffectReply::borrow(&mut inner)?)?);let step=inner.take().ok_or_else(||ValueError::invariant("missing array reserve reply"))??;let mut p=step.progress();
   if p.copied_items!=0{self.source=Some(OriginalWorkBindingIdentity::from_effect(effect));p.copied_bytes+=std::mem::size_of::<Option<OriginalWorkBindingIdentity>>();}
   return Ok(reply.complete(Ok(RetainedCloneStep::Progress(p))));
  }
  if self.bytes.initialized()<self.byte_limit{let n=(self.byte_limit-self.bytes.initialized()).min(BLOCK);return self.bytes.copy_from_slice(&ZERO,n,effect,reply)}
  if !self.table.reserved(){return self.table.reserve_into(effect,reply)}
  if self.table.initialized()<self.slot_limit{let n=(self.slot_limit-self.table.initialized()).min(BLOCK);return self.table.fill_none_into(n,effect,reply)}
  Ok(reply.complete(Ok(RetainedCloneStep::Complete(RetainedCloneProgress::default()))))
 }
 pub fn write_byte<'r>(&mut self,index:usize,value:u8,effect:&mut RetainedAllocationEffect<'_>,reply:OriginalEffectReply<'r,RetainedCloneStep,ValueError>)->Result<OriginalEffectReplyComplete<'r,RetainedCloneStep,ValueError>,ValueError>{self.bytes.replace_copy_into(index,value,effect,reply)}
 pub fn write_slot<'r>(&mut self,index:usize,value:Option<NameSlot>,effect:&mut RetainedAllocationEffect<'_>,reply:OriginalEffectReply<'r,RetainedCloneStep,ValueError>)->Result<OriginalEffectReplyComplete<'r,RetainedCloneStep,ValueError>,ValueError>{self.table.replace_copy_into(index,value,effect,reply)}
 pub fn write_and_increment_demand()->Result<RetirementDemand,ValueError>{let mut demand=Bytes::replace_copy_demand()?;demand.copy_bytes=demand.copy_bytes.checked_add(std::mem::size_of::<usize>()).ok_or_else(||ValueError::invariant("index state quote overflow"))?;Ok(demand)}
 pub fn write_and_increment<'r>(&mut self,index:usize,value:u8,counter:&mut usize,effect:&mut RetainedAllocationEffect<'_>,reply:OriginalEffectReply<'r,RetainedCloneStep,ValueError>)->Result<OriginalEffectReplyComplete<'r,RetainedCloneStep,ValueError>,ValueError>{
  let demand=Self::write_and_increment_demand()?;if effect.remaining_work_units()?<1||!retained_clone_grant_admits(effect.grant(),demand){return Ok(reply.complete(Ok(RetainedCloneStep::Progress(RetainedCloneProgress::default()))))}
  let next=counter.checked_add(1).ok_or_else(||ValueError::invariant("index counter overflow"))?;let mut inner=None;
  drop(self.bytes.replace_copy_into(index,value,effect,OriginalEffectReply::borrow(&mut inner)?)?);
  let step=inner.take().ok_or_else(||ValueError::invariant("missing array reply"))??;let mut progress=step.progress();
  if progress.copied_items!=0{*counter=next;progress.copied_bytes=progress.copied_bytes.checked_add(std::mem::size_of::<usize>()).ok_or_else(||ValueError::invariant("index progress overflow"))?;}
  Ok(reply.complete(Ok(RetainedCloneStep::Progress(progress))))
 }
}

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum NameResult { Pending, Added, Duplicate }
#[derive(Clone,Copy,PartialEq,Eq)]
enum IndexPhase { Idle, Writing, Probe, Compare }

/// 🔐️ Exact-backed UTF-8 name index; every state transition is one original-work turn.
pub struct PaidNameIndex {
 pub backing:NameBacking, phase:IndexPhase, used:usize,start:usize,count:usize,hash:u64,
 position:usize,probes:usize,compared:usize,pending:Option<char>,pending_at:usize,result:NameResult,
 maximum_names:usize,maximum_name_bytes:usize,
}
impl PaidNameIndex {
 pub fn new(maximum_names:usize,maximum_name_bytes:usize,maximum_total_bytes:usize,slots:usize)->Option<Self>{
  if !slots.is_power_of_two()||maximum_names>slots/2||maximum_name_bytes>maximum_total_bytes{return None}
  Some(Self{backing:NameBacking::new(maximum_total_bytes,slots)?,phase:IndexPhase::Idle,used:0,start:0,count:0,hash:0xcbf29ce484222325,position:0,probes:0,compared:0,pending:None,pending_at:0,result:NameResult::Pending,maximum_names,maximum_name_bytes})
 }
 pub fn result(&self)->NameResult{self.result}
 pub fn scalar_pending(&self)->bool{self.pending.is_some()}
 pub fn header_demand()->RetirementDemand{RetirementDemand{copy_bytes:std::mem::size_of::<usize>()*5+std::mem::size_of::<u64>()+std::mem::size_of::<IndexPhase>()+std::mem::size_of::<Option<char>>()+std::mem::size_of::<NameResult>(),depth:1,..Default::default()}}
 pub fn byte_demand()->Result<RetirementDemand,ValueError>{let mut d=Self::header_demand();d.copy_bytes=d.copy_bytes.checked_add(Bytes::replace_copy_demand()?.copy_bytes).ok_or_else(||ValueError::invariant("name byte quote overflow"))?;Ok(d)}
 pub fn slot_demand()->Result<RetirementDemand,ValueError>{let mut d=Self::header_demand();d.copy_bytes=d.copy_bytes.checked_add(2*std::mem::size_of::<Option<NameSlot>>() + 2).ok_or_else(||ValueError::invariant("name slot quote overflow"))?;Ok(d)}
 fn admit(&self,effect:&mut RetainedAllocationEffect<'_>,d:RetirementDemand)->Result<bool,ValueError>{self.backing.authenticate(effect)?;if !self.backing.ready(){return Err(ValueError::invariant("name backing is not ready"))}if effect.remaining_work_units()?<1||!retained_clone_grant_admits(effect.grant(),d){return Ok(false)}if !effect.performed(1)?{return Err(ValueError::invariant("name index exceeded Work"))}Ok(true)}
 fn progress(bytes:usize)->RetainedCloneProgress{RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()}}
 fn pending<'r>(reply:OriginalEffectReply<'r,RetainedCloneStep,ValueError>)->OriginalEffectReplyComplete<'r,RetainedCloneStep,ValueError>{reply.complete(Ok(RetainedCloneStep::Progress(RetainedCloneProgress::default())))}
 pub fn begin<'r>(&mut self,effect:&mut RetainedAllocationEffect<'_>,reply:OriginalEffectReply<'r,RetainedCloneStep,ValueError>)->Result<OriginalEffectReplyComplete<'r,RetainedCloneStep,ValueError>,ValueError>{
  if self.phase!=IndexPhase::Idle||self.count>=self.maximum_names{return Err(ValueError::invariant("name index cannot begin"))}let d=Self::header_demand();if !self.admit(effect,d)?{return Ok(Self::pending(reply))}self.start=self.used;self.hash=0xcbf29ce484222325;self.phase=IndexPhase::Writing;self.result=NameResult::Pending;let bytes=std::mem::size_of::<usize>()+std::mem::size_of::<u64>()+std::mem::size_of::<IndexPhase>()+std::mem::size_of::<NameResult>();Ok(reply.complete(Ok(RetainedCloneStep::Progress(Self::progress(bytes)))))
 }
 pub fn push<'r>(&mut self,scalar:char,effect:&mut RetainedAllocationEffect<'_>,reply:OriginalEffectReply<'r,RetainedCloneStep,ValueError>)->Result<OriginalEffectReplyComplete<'r,RetainedCloneStep,ValueError>,ValueError>{
  if self.phase!=IndexPhase::Writing||self.pending.is_some_and(|c|c!=scalar){return Err(ValueError::invariant("name scalar state changed"))}self.backing.authenticate(effect)?;
  let mut encoded=[0u8;4];let bytes=scalar.encode_utf8(&mut encoded).as_bytes();let at=if self.pending.is_some(){self.pending_at}else{0};
  if self.pending.is_none()&&(self.used.checked_add(bytes.len()).is_none_or(|end|end>self.backing.byte_limit||end-self.start>self.maximum_name_bytes)){return Err(ValueError::invariant("name exceeds limit"))}
  let d=Self::byte_demand()?;if effect.remaining_work_units()?<1||!retained_clone_grant_admits(effect.grant(),d){return Ok(Self::pending(reply))}
  let mut inner=None;drop(self.backing.write_byte(self.used,bytes[at],effect,OriginalEffectReply::borrow(&mut inner)?)?);let step=inner.take().ok_or_else(||ValueError::invariant("missing name byte reply"))??;let progress=step.progress();
  if progress.copied_items!=0{self.used+=1;self.hash=(self.hash^u64::from(bytes[at])).wrapping_mul(0x100000001b3);let next=at+1;self.pending_at=if next==bytes.len(){0}else{next};self.pending=if next==bytes.len(){None}else{Some(scalar)};}
  let bytes=progress.copied_bytes+2*std::mem::size_of::<usize>()+std::mem::size_of::<u64>()+std::mem::size_of::<Option<char>>();let out=if progress.copied_items==0{progress}else{Self::progress(bytes)};Ok(reply.complete(Ok(RetainedCloneStep::Progress(out))))
 }
 pub fn finish<'r>(&mut self,effect:&mut RetainedAllocationEffect<'_>,reply:OriginalEffectReply<'r,RetainedCloneStep,ValueError>)->Result<OriginalEffectReplyComplete<'r,RetainedCloneStep,ValueError>,ValueError>{
  if self.phase!=IndexPhase::Writing||self.pending.is_some(){return Err(ValueError::invariant("name is incomplete"))}let d=Self::header_demand();if !self.admit(effect,d)?{return Ok(Self::pending(reply))}self.position=self.hash as usize&(self.backing.slot_limit-1);self.probes=0;self.compared=0;self.phase=IndexPhase::Probe;let bytes=3*std::mem::size_of::<usize>()+std::mem::size_of::<IndexPhase>();Ok(reply.complete(Ok(RetainedCloneStep::Progress(Self::progress(bytes)))))
 }
 pub fn advance<'r>(&mut self,effect:&mut RetainedAllocationEffect<'_>,reply:OriginalEffectReply<'r,RetainedCloneStep,ValueError>)->Result<OriginalEffectReplyComplete<'r,RetainedCloneStep,ValueError>,ValueError>{
  if !matches!(self.phase,IndexPhase::Probe|IndexPhase::Compare){return Err(ValueError::invariant("name index is not probing"))}self.backing.authenticate(effect)?;
  let d=Self::slot_demand()?;if effect.remaining_work_units()?<2||!retained_clone_grant_admits(effect.grant(),d){return Ok(Self::pending(reply))}if !effect.performed(1)?{return Err(ValueError::invariant("name index exceeded Work"))}
  let slot=self.backing.slot(self.position).ok_or_else(||ValueError::invariant("name slot absent"))?;
  if self.phase==IndexPhase::Probe&&slot.is_none(){
   let value=Some(NameSlot{hash:self.hash,start:self.start,len:self.used-self.start});let mut inner=None;drop(self.backing.write_slot(self.position,value,effect,OriginalEffectReply::borrow(&mut inner)?)?);let step=inner.take().ok_or_else(||ValueError::invariant("missing name slot reply"))??;let progress=step.progress();
   if progress.copied_items!=0{self.count+=1;self.phase=IndexPhase::Idle;self.result=NameResult::Added;}
   let bytes=progress.copied_bytes+std::mem::size_of::<Option<NameSlot>>()+std::mem::size_of::<usize>()+std::mem::size_of::<IndexPhase>()+std::mem::size_of::<NameResult>();let out=if progress.copied_items==0{progress}else{Self::progress(bytes)};return Ok(reply.complete(Ok(RetainedCloneStep::Progress(out))));
  }
  if self.phase==IndexPhase::Probe&&self.probes>=self.backing.slot_limit{return Err(ValueError::invariant("name index full"))}let slot=slot.expect("occupied name slot");
  let bytes=std::mem::size_of::<Option<NameSlot>>()+if self.phase==IndexPhase::Probe{self.probes+=1;if slot.hash==self.hash&&slot.len==self.used-self.start{self.compared=0;self.phase=IndexPhase::Compare;2*std::mem::size_of::<usize>()+std::mem::size_of::<IndexPhase>()}else{self.position=(self.position+1)&(self.backing.slot_limit-1);2*std::mem::size_of::<usize>()}}
  else if self.compared==slot.len{self.used=self.start;self.phase=IndexPhase::Idle;self.result=NameResult::Duplicate;std::mem::size_of::<usize>()+std::mem::size_of::<IndexPhase>()+std::mem::size_of::<NameResult>()}
  else if self.backing.byte(slot.start+self.compared)!=self.backing.byte(self.start+self.compared){self.position=(self.position+1)&(self.backing.slot_limit-1);self.phase=IndexPhase::Probe;2+std::mem::size_of::<usize>()+std::mem::size_of::<IndexPhase>()}else{self.compared+=1;2+std::mem::size_of::<usize>()};
  Ok(reply.complete(Ok(RetainedCloneStep::Progress(Self::progress(bytes)))))
 }
}

#[cfg(test)]
mod tests {
 use super::*;
 use semio_framework_value_control_contract::{RetainedCloneGrant,RetainedWorkOutcome,RetainedWorkPoll};
 use semio_framework_value_testing_effect_bank::{EffectBank,Wallet};
 fn run(bank:&mut EffectBank,d:RetirementDemand,work:u64,f:impl for<'r>FnOnce(&mut RetainedAllocationEffect<'_>,OriginalEffectReply<'r,RetainedCloneStep,ValueError>)->Result<OriginalEffectReplyComplete<'r,RetainedCloneStep,ValueError>,ValueError>)->RetainedCloneProgress{
  let g=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:d.copy_bytes,maximum_capacity_bytes:d.capacity_bytes,maximum_release_bytes:d.release_bytes,maximum_depth:d.depth};let mut reply=None;
  let ((poll,marker),heap)=semio_framework_value_testing_allocator::observe_retirement_allocations(||bank.run(g,work,|effect|{let before=effect.performed_work();drop(f(effect,OriginalEffectReply::borrow(&mut reply).unwrap()).unwrap());RetainedWorkPoll::Complete(RetainedWorkOutcome{result:reply.take().unwrap(),work:effect.performed_work()-before})}));
  let RetainedWorkPoll::Complete(turn)=poll else{panic!("missing turn")};let progress=turn.result.unwrap().progress();if let Some(bytes)=marker{assert_eq!(bytes,heap.0)}else{assert_eq!(heap.0,0)}assert_eq!(bank.take_admitted(),if turn.work==0{None}else{Some(true)});bank.post(progress,g,heap);progress
 }
 #[test]
 fn exact_arrays_survive_partial_birth_and_funded_writes_until_close(){
  for partial in [true,false]{
   let stock=RetainedCloneGrant{maximum_items:10000,maximum_copy_bytes:1<<20,maximum_capacity_bytes:1<<20,maximum_release_bytes:1<<20,maximum_depth:8};let mut bank=EffectBank::new(Wallet::new(stock,1_000_000));
   let mut index=NameBacking::new(1024,16).unwrap();let mut allocated=0;let mut released=0;
   let (d,work)=index.next().unwrap();assert_eq!(run(&mut bank,d,0,|effect,reply|index.step(effect,reply)),RetainedCloneProgress::default());
   let p=run(&mut bank,d,work,|effect,reply|index.step(effect,reply));allocated+=p.retained_capacity_bytes;
   if !partial {
    while !index.ready(){let (d,w)=index.next().unwrap();let p=run(&mut bank,d,w,|e,r|index.step(e,r));allocated+=p.retained_capacity_bytes;}
    let d=Bytes::replace_copy_demand().unwrap();run(&mut bank,d,1,|e,r|index.write_byte(2,42,e,r));assert_eq!(index.byte(2),Some(42));
    let mut counter=0;let d=NameBacking::write_and_increment_demand().unwrap();assert_eq!(run(&mut bank,d,0,|e,r|index.write_and_increment(3,43,&mut counter,e,r)),RetainedCloneProgress::default());assert_eq!(counter,0);let progress=run(&mut bank,d,1,|e,r|index.write_and_increment(3,43,&mut counter,e,r));assert_eq!(progress.copied_bytes,d.copy_bytes);assert_eq!((index.byte(3),counter),(Some(43),1));
    let value=Some(NameSlot{hash:7,start:2,len:1});let d=Table::replace_copy_demand().unwrap();run(&mut bank,d,1,|e,r|index.write_slot(1,value,e,r));assert_eq!(index.slot(1),Some(value));
   }
   index.begin_close();while !index.terminal_is_empty(){let(d,w)=index.next().unwrap();let p=run(&mut bank,d,w,|e,r|index.step(e,r));released+=p.released_bytes;}
   assert_eq!(released,allocated);
  }
 }
 #[test]
 fn funded_index_matches_neutral_unicode_and_duplicate_vectors(){
  let stock=RetainedCloneGrant{maximum_items:10000,maximum_copy_bytes:1<<20,maximum_capacity_bytes:1<<20,maximum_release_bytes:1<<20,maximum_depth:8};let mut bank=EffectBank::new(Wallet::new(stock,1_000_000));
  let mut index=PaidNameIndex::new(8,64,512,16).unwrap();
  while !index.backing.ready(){let(d,w)=index.backing.next().unwrap();run(&mut bank,d,w,|e,r|index.backing.step(e,r));}
  let vectors=include_str!("/Users/ueli/Documents/semio/✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/🧬️schema/🪪️stream-roles/🔣️name-index-vectors.txt");
  for row in vectors.lines(){let (hex,expected)=row.split_once('|').unwrap();let bytes:Vec<u8>=hex.as_bytes().chunks_exact(2).map(|pair|u8::from_str_radix(std::str::from_utf8(pair).unwrap(),16).unwrap()).collect();let Ok(text)=std::str::from_utf8(&bytes)else{assert_eq!(expected,"invalid");continue};
   let d=PaidNameIndex::header_demand();run(&mut bank,d,1,|e,r|index.begin(e,r));
   for c in text.chars(){loop{let d=PaidNameIndex::byte_demand().unwrap();run(&mut bank,d,1,|e,r|index.push(c,e,r));if !index.scalar_pending(){break}}}
   let d=PaidNameIndex::header_demand();run(&mut bank,d,1,|e,r|index.finish(e,r));
   for _ in 0..1024{if index.result()!=NameResult::Pending{break}let d=PaidNameIndex::slot_demand().unwrap();run(&mut bank,d,2,|e,r|index.advance(e,r));}
   assert_eq!(index.result(),if expected=="added"{NameResult::Added}else{NameResult::Duplicate},"{hex}");
  }
  index.backing.begin_close();while !index.backing.terminal_is_empty(){let(d,w)=index.backing.next().unwrap();run(&mut bank,d,w,|e,r|index.backing.step(e,r));}
 }
 #[test]
 fn funded_index_checks_collision_bytes_and_denied_turns(){
  let stock=RetainedCloneGrant{maximum_items:10000,maximum_copy_bytes:1<<20,maximum_capacity_bytes:1<<20,maximum_release_bytes:1<<20,maximum_depth:8};let mut bank=EffectBank::new(Wallet::new(stock,1_000_000));let mut index=PaidNameIndex::new(8,64,512,16).unwrap();
  while !index.backing.ready(){let(d,w)=index.backing.next().unwrap();run(&mut bank,d,w,|e,r|index.backing.step(e,r));}
  let mut first_hash=0;
  for text in ["ab","cd"] {
   let d=PaidNameIndex::header_demand();run(&mut bank,d,1,|e,r|index.begin(e,r));
   for c in text.chars(){let d=PaidNameIndex::byte_demand().unwrap();let before=index.used;assert_eq!(run(&mut bank,d,0,|e,r|index.push(c,e,r)),RetainedCloneProgress::default());assert_eq!(index.used,before);run(&mut bank,d,1,|e,r|index.push(c,e,r));}
   if text=="ab"{first_hash=index.hash}else{index.hash=first_hash}
   let d=PaidNameIndex::header_demand();run(&mut bank,d,1,|e,r|index.finish(e,r));
   for _ in 0..1024{if index.result()!=NameResult::Pending{break}let d=PaidNameIndex::slot_demand().unwrap();run(&mut bank,d,2,|e,r|index.advance(e,r));}
   assert_eq!(index.result(),NameResult::Added);
  }
  index.backing.begin_close();while !index.backing.terminal_is_empty(){let(d,w)=index.backing.next().unwrap();run(&mut bank,d,w,|e,r|index.backing.step(e,r));}
 }
 #[test]
 fn close_each_birth_frontier_releases_exact_original_capacity(){
  for stop in 0..9 {
   let stock=RetainedCloneGrant{maximum_items:10000,maximum_copy_bytes:1<<20,maximum_capacity_bytes:1<<20,maximum_release_bytes:1<<20,maximum_depth:8};let mut bank=EffectBank::new(Wallet::new(stock,1_000_000));let mut backing=NameBacking::new(1024,16).unwrap();let(mut allocated,mut released)=(0,0);
   for _ in 0..stop {if backing.ready(){break}let(d,w)=backing.next().unwrap();allocated+=run(&mut bank,d,w,|e,r|backing.step(e,r)).retained_capacity_bytes;}
   backing.begin_close();while !backing.terminal_is_empty(){let(d,w)=backing.next().unwrap();released+=run(&mut bank,d,w,|e,r|backing.step(e,r)).released_bytes;}
   assert_eq!(released,allocated,"frontier {stop}");
  }
 }
 #[test]
 fn foreign_source_and_short_copy_refuse_without_mutating_index(){
  let stock=RetainedCloneGrant{maximum_items:10000,maximum_copy_bytes:1<<20,maximum_capacity_bytes:1<<20,maximum_release_bytes:1<<20,maximum_depth:8};let mut bank=EffectBank::new(Wallet::new(stock,1_000_000));let mut foreign=EffectBank::new(Wallet::new(stock,1_000_000));let mut index=PaidNameIndex::new(8,64,512,16).unwrap();
  while !index.backing.ready(){let(d,w)=index.backing.next().unwrap();run(&mut bank,d,w,|e,r|index.backing.step(e,r));}
  let d=PaidNameIndex::header_demand();let mut reply=None;let g=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:d.copy_bytes,maximum_capacity_bytes:0,maximum_release_bytes:0,maximum_depth:d.depth};
  let ((poll,marker),heap)=semio_framework_value_testing_allocator::observe_retirement_allocations(||foreign.run(g,1,|effect|{let before=effect.performed_work();let refused=index.begin(effect,OriginalEffectReply::borrow(&mut reply).unwrap()).is_err();RetainedWorkPoll::Complete(RetainedWorkOutcome{result:Ok::<_,ValueError>(refused),work:effect.performed_work()-before})}));
  let RetainedWorkPoll::Complete(turn)=poll else{panic!("missing refusal")};assert!(turn.result.unwrap());assert_eq!(turn.work,0);assert!(reply.is_none());assert_eq!(marker,None);assert_eq!(heap,(0,0));assert_eq!(foreign.take_admitted(),None);foreign.post(Default::default(),g,heap);
  let short=RetainedCloneGrant{maximum_copy_bytes:d.copy_bytes-1,..g};let mut reply=None;
  let ((poll,marker),heap)=semio_framework_value_testing_allocator::observe_retirement_allocations(||bank.run(short,1,|effect|{let before=effect.performed_work();drop(index.begin(effect,OriginalEffectReply::borrow(&mut reply).unwrap()).unwrap());RetainedWorkPoll::Complete(RetainedWorkOutcome{result:reply.take().unwrap(),work:effect.performed_work()-before})}));
  let RetainedWorkPoll::Complete(turn)=poll else{panic!("missing denied turn")};assert_eq!(turn.result.unwrap().progress(),RetainedCloneProgress::default());assert_eq!(turn.work,0);assert_eq!(marker,None);assert_eq!(heap,(0,0));assert_eq!(bank.take_admitted(),None);bank.post(Default::default(),short,heap);
  run(&mut bank,d,1,|e,r|index.begin(e,r));let d=PaidNameIndex::byte_demand().unwrap();run(&mut bank,d,1,|e,r|index.push('é',e,r));assert!(index.scalar_pending());
  index.backing.begin_close();while !index.backing.terminal_is_empty(){let(d,w)=index.backing.next().unwrap();run(&mut bank,d,w,|e,r|index.backing.step(e,r));}
 }
 #[test]
 fn partial_birth_cannot_change_source_for_second_array(){
  let stock=RetainedCloneGrant{maximum_items:10000,maximum_copy_bytes:1<<20,maximum_capacity_bytes:1<<20,maximum_release_bytes:1<<20,maximum_depth:8};let mut bank=EffectBank::new(Wallet::new(stock,1_000_000));let mut foreign=EffectBank::new(Wallet::new(stock,1_000_000));let mut backing=NameBacking::new(0,16).unwrap();
  let(d,w)=backing.next().unwrap();run(&mut bank,d,w,|e,r|backing.step(e,r));let(d,w)=backing.next().unwrap();let g=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:d.copy_bytes,maximum_capacity_bytes:d.capacity_bytes,maximum_release_bytes:d.release_bytes,maximum_depth:d.depth};let mut reply=None;
  let((poll,marker),heap)=semio_framework_value_testing_allocator::observe_retirement_allocations(||foreign.run(g,w,|effect|{let before=effect.performed_work();let refused=backing.step(effect,OriginalEffectReply::borrow(&mut reply).unwrap()).is_err();RetainedWorkPoll::Complete(RetainedWorkOutcome{result:Ok::<_,ValueError>(refused),work:effect.performed_work()-before})}));
  let RetainedWorkPoll::Complete(turn)=poll else{panic!("missing refusal")};assert!(turn.result.unwrap());assert_eq!(turn.work,0);assert!(reply.is_none());assert_eq!(marker,None);assert_eq!(heap,(0,0));assert_eq!(foreign.take_admitted(),None);foreign.post(Default::default(),g,heap);assert!(!backing.table.reserved());
  backing.begin_close();while !backing.terminal_is_empty(){let(d,w)=backing.next().unwrap();run(&mut bank,d,w,|e,r|backing.step(e,r));}
 }
}
