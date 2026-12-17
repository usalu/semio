//! 🔤️ Resumable ordering of an expansion key against one captured authored path.
use semio_framework_value::{paged::PagedUtf8,RetainedAllocationEffect,RetainedCloneProgress,RetirementDemand,ValueError};
use std::{cmp::Ordering,mem::size_of};
type Text=PagedUtf8<{usize::MAX}>;
const SEP:&[u8]= "␟".as_bytes();
#[derive(Debug,PartialEq,Eq)]pub enum Step{Pending,Progress,Complete(Ordering),Invalid}
pub struct Turn{pub step:Step,pub progress:RetainedCloneProgress}
fn turn(step:Step,changed:bool)->Turn{Turn{step,progress:if changed{RetainedCloneProgress{copied_items:1,copied_bytes:6*size_of::<usize>(),..Default::default()}}else{Default::default()}}}
/// 🔒️ Bind one cursor to one midpoint key, actor-owned snapshot and ordinal row until completion.
#[derive(Default)]pub struct PathOrder{part:usize,chunk:usize,offset:usize,key_at:usize,separator:usize,in_separator:bool,done:Option<Ordering>}
impl PathOrder{
 fn byte(&mut self,key:&[u8],byte:u8)->Option<Ordering>{
  if self.key_at==key.len(){return Some(Ordering::Less)}
  let order=key[self.key_at].cmp(&byte);self.key_at+=1;
  (order!=Ordering::Equal).then_some(order)
 }
 /// ⏭️ All authored segments must have passed independent bounded identity validation before comparison.
 pub fn advance(&mut self,section:&str,ancestors:&[&Text],id:&Text,key:&str,effect:&mut RetainedAllocationEffect<'_>)->Result<Turn,ValueError>{
  if let Some(order)=self.done{return Ok(turn(Step::Complete(order),false))}
  let demand=RetirementDemand{copy_bytes:6*size_of::<usize>(),depth:1,..Default::default()};
  if !semio_framework_value::retained_clone::retained_clone_grant_admits(effect.grant(),demand)||effect.remaining_work_units()?<1{return Ok(turn(Step::Pending,false))}
  if self.part>ancestors.len()+1{return Ok(turn(Step::Invalid,false))}
  if self.in_separator{
   if self.separator>=SEP.len(){return Ok(turn(Step::Invalid,false))}
   if !effect.performed(1)?{return Ok(turn(Step::Pending,false))}
   let order=self.byte(key.as_bytes(),SEP[self.separator]);self.separator+=1;
   if self.separator==SEP.len(){self.in_separator=false;self.separator=0}
   if let Some(order)=order{self.done=Some(order);return Ok(turn(Step::Complete(order),true))}
   return Ok(turn(Step::Progress,true))
  }
  if self.part==0{
   if self.offset>section.len(){return Ok(turn(Step::Invalid,false))}
   if !effect.performed(1)?{return Ok(turn(Step::Pending,false))}
   if self.offset==section.len(){self.part=1;self.offset=0;self.in_separator=true;return Ok(turn(Step::Progress,true))}
   let order=self.byte(key.as_bytes(),section.as_bytes()[self.offset]);self.offset+=1;
   if let Some(order)=order{self.done=Some(order);return Ok(turn(Step::Complete(order),true))}
   return Ok(turn(Step::Progress,true))
  }
  let text=if self.part<=ancestors.len(){ancestors[self.part-1]}else{id};
  let chunks=text.retained_chunks();
  if self.chunk==chunks.len(){
   if !effect.performed(1)?{return Ok(turn(Step::Pending,false))}
   if self.part==ancestors.len()+1{let order=if self.key_at==key.len(){Ordering::Equal}else{Ordering::Greater};self.done=Some(order);return Ok(turn(Step::Complete(order),true))}
   self.part+=1;self.chunk=0;self.offset=0;self.in_separator=true;return Ok(turn(Step::Progress,true))
  }
  if self.chunk>chunks.len(){return Ok(turn(Step::Invalid,false))}
  let read=chunks.get_source_step(self.chunk,effect.remaining_work_units()?);
  let work=u64::try_from(read.work).map_err(|_|ValueError::invariant("path chunk work overflow"))?;
  if work>0&&!effect.performed(work)?{return Err(ValueError::invariant("path lookup exceeded work"))}
  let Some(chunk)=read.result.map_err(ValueError::from)? else{return Ok(turn(Step::Pending,false))};
  if self.offset>chunk.len(){return Ok(turn(Step::Invalid,false))}
  let mut changed=false;
  while self.offset<chunk.len() && effect.remaining_work_units()?>0 {
   if !effect.performed(1)?{break}
   let order=self.byte(key.as_bytes(),chunk.as_bytes()[self.offset]);self.offset+=1;changed=true;
   if let Some(order)=order{self.done=Some(order);return Ok(turn(Step::Complete(order),true))}
  }
  if self.offset==chunk.len() && effect.remaining_work_units()?>0{
   if effect.performed(1)?{self.chunk+=1;self.offset=0;changed=true}
  }
  Ok(turn(if changed{Step::Progress}else{Step::Pending},changed))
 }
}
