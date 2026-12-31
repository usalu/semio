//! 🚪️ Original door scalar and bounded Unicode-name eligibility for inverse creation.
use super::*;
use crate::snapshot::state::StateDoor;

/// 🔤️ Checks one UTF-8 character per step without copying or scanning the remaining name.
#[derive(Default)]
struct DoorScalarCheck { offset: usize, scalar_checked: bool, result: Option<bool> }
impl DoorScalarCheck {
 fn step(&mut self, name:&str, area:f64, height:f64, sill:f64)->Option<bool>{
  if self.result.is_some(){return self.result}
  if !self.scalar_checked{
   self.scalar_checked=true;
   if !area.is_finite()||area<=0.0||!height.is_finite()||height<=0.0||!sill.is_finite()||sill<0.0{self.result=Some(false);return self.result}
   return None
  }
  match name.get(self.offset..).and_then(|tail|tail.chars().next()){
   Some(c) if c.is_whitespace()=>{self.offset+=c.len_utf8();None},
   Some(_)=>{self.result=Some(true);self.result},
   None=>{self.result=Some(false);self.result},
  }
 }
}

/// 🛂️ Binds the deleted original row and snapshot, then checks its recreatable scalar fields.
pub struct DoorScalarDeletionGuard { original:Bound, deleted:Bound, check:DoorScalarCheck, phase:u8, closing:bool, flight:Flight }
impl DoorScalarDeletionGuard {
 fn begin_close(&mut self){self.closing=true;self.mark_close();}
 semio_s_artifact_energy_model_native_mutations::custody_impl!(deleted,original);
}
impl Cursor for DoorScalarDeletionGuard {
 fn mark(&mut self){self.begin_close()}
 fn finished(&self)->bool{self.terminal_is_empty()}
 fn demand(&self,body:usize)->Result<RetirementDemand,ValueError>{self.close_demand(body)}
 fn work(&self,body:usize)->Result<u64,ValueError>{self.close_work_demand(body)}
 fn birth(&self)->bool{self.requires_original_birth()}
 fn control(&self)->bool{self.requires_original_control()}
 fn birth_step(&mut self,o:&mut OriginalRetirementCloseLoan<'_>,g:RetainedCloneGrant)->OriginalRetirementPoll{self.close_original_birth_step(o,g)}
 fn close<'r>(&mut self,o:Option<&mut OriginalRetirementCloseLoan<'_>>,body:usize,e:&mut RetainedAllocationEffect<'_>,r:Reply<'r>,recover:bool)->Result<Done<'r>,ValueError>{match(o,recover){(None,false)=>self.close_into(body,e,r),(None,true)=>self.recover_close_into(body,e,r),(Some(o),false)=>self.close_original_into(o,body,e,r),(Some(o),true)=>self.recover_close_original_into(o,body,e,r)}}
}
impl RowDeletionGuard<StateDoor> for DoorScalarDeletionGuard {
 fn new()->Self{Self{original:Default::default(),deleted:Default::default(),check:Default::default(),phase:0,closing:false,flight:Default::default()}}
 fn quote(&self,row:RetainedCloneRef<'_,StateDoor>,original:RetainedCloneRef<'_,EnergyModelSnapshot>,_:usize,_:u64)->Result<Quote,ValueError>{
  if self.closing||self.phase==99||!self.flight.idle(){return Err(invalid())}
  row.check_binding(&self.deleted.0)?;original.check_binding(&self.original.0)?;
  if self.phase==0{return Ok((nested(scalar(row.binding_copy_bytes()),1)?,row.binding_work_demand(&self.deleted.0)?))}
  if self.phase==1{return Ok((nested(scalar(original.binding_copy_bytes()),1)?,original.binding_work_demand(&self.original.0)?))}
  if self.phase==2{return Ok((nested(scalar(4),size_of::<Self>())?,1))}
  Err(invalid())
 }
 fn advance_reply<'r>(&mut self,row:RetainedCloneRef<'_,StateDoor>,original:RetainedCloneRef<'_,EnergyModelSnapshot>,body:usize,max:u64,effect:&mut RetainedAllocationEffect<'_>,reply:Reply<'r>,recover:bool)->Result<Done<'r>,ValueError>{
  let q=if recover{None}else{Some(self.quote(row,original,body,max))};let g=effect.grant();
  custody::gated(effect,reply,q,max,|effect,work|{
   let p=match self.phase{
    0=>{let p=add(bind(row,&mut self.deleted,&mut effect.nested(child(g,1)),work)?,1)?;self.phase=1;p},
    1=>{let p=add(bind(original,&mut self.original,&mut effect.nested(child(g,1)),work)?,1)?;self.phase=2;p},
    2=>{let item=row.get();if self.check.step(item.name.get(),item.area_m2,item.height_m,item.sill_height_m).is_some(){self.phase=99}receipt(nested(scalar(4),size_of::<Self>())?)},
    _=>return Err(invalid().into()),
   };
   Ok(if self.phase==99{RetainedCloneStep::Complete(p)}else{RetainedCloneStep::Progress(p)})
  })
 }
 fn result(&self)->Option<bool>{if self.closing{None}else{self.check.result}}
}

#[cfg(test)]
mod tests {
 use super::DoorScalarCheck;
 fn check(name:&str, area:f64,height:f64,sill:f64)->(bool,usize){
  let mut cursor=DoorScalarCheck::default();
  for turn in 1..=name.chars().count()+2 {if let Some(result)=cursor.step(name,area,height,sill){return(result,turn)}}
  panic!("scalar check did not terminate")
 }
 #[test]
 fn scalar_and_unicode_whitespace_match_inverse_creation(){
  assert_eq!(check("",1.,2.,0.).0,false);
  assert_eq!(check(" \u{2003}\t",1.,2.,0.).0,false);
  assert_eq!(check(" \u{2003}A",1.,2.,0.),(true,4));
  for (area,height,sill) in [(0.,2.,0.),(1.,0.,0.),(1.,2.,-1.),(f64::NAN,2.,0.),(1.,f64::INFINITY,0.)]{
   assert_eq!(check("door",area,height,sill),(false,1));
  }
 }
}
