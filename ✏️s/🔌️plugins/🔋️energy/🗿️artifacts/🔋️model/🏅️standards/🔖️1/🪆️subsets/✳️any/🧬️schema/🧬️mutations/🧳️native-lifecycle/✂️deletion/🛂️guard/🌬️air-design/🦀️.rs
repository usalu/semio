//! 🌬️ Restricts removing an outdoor-air row while its loop has a central-air design.
use super::*;
use crate::snapshot::state::StateOutdoorAirSystem;

/// 🛂️ One original design row is inspected per funded turn.
pub struct OutdoorAirDesignGuard{original:Bound,deleted:Bound,index:usize,allowed:Option<bool>,phase:u8,closing:bool,flight:Flight}
impl OutdoorAirDesignGuard{
 fn begin_close(&mut self){self.closing=true;self.mark_close();}
 semio_s_artifact_energy_model_native_mutations::custody_impl!(deleted,original);
}
impl Cursor for OutdoorAirDesignGuard{
 fn mark(&mut self){self.begin_close()}
 fn finished(&self)->bool{self.terminal_is_empty()}
 fn demand(&self,body:usize)->Result<RetirementDemand,ValueError>{self.close_demand(body)}
 fn work(&self,body:usize)->Result<u64,ValueError>{self.close_work_demand(body)}
 fn birth(&self)->bool{self.requires_original_birth()}
 fn control(&self)->bool{self.requires_original_control()}
 fn birth_step(&mut self,o:&mut OriginalRetirementCloseLoan<'_>,g:RetainedCloneGrant)->OriginalRetirementPoll{self.close_original_birth_step(o,g)}
 fn close<'r>(&mut self,o:Option<&mut OriginalRetirementCloseLoan<'_>>,body:usize,e:&mut RetainedAllocationEffect<'_>,r:Reply<'r>,recover:bool)->Result<Done<'r>,ValueError>{match(o,recover){(None,false)=>self.close_into(body,e,r),(None,true)=>self.recover_close_into(body,e,r),(Some(o),false)=>self.close_original_into(o,body,e,r),(Some(o),true)=>self.recover_close_original_into(o,body,e,r)}}
}
impl RowDeletionGuard<StateOutdoorAirSystem> for OutdoorAirDesignGuard{
 fn new()->Self{Self{original:Default::default(),deleted:Default::default(),index:0,allowed:None,phase:0,closing:false,flight:Default::default()}}
 fn quote(&self,row:RetainedCloneRef<'_,StateOutdoorAirSystem>,original:RetainedCloneRef<'_,EnergyModelSnapshot>,_:usize,_:u64)->Result<Quote,ValueError>{
  if self.closing||self.phase==99||!self.flight.idle(){return Err(invalid())}row.check_binding(&self.deleted.0)?;original.check_binding(&self.original.0)?;
  match self.phase{0=>Ok((nested(scalar(row.binding_copy_bytes()),1)?,row.binding_work_demand(&self.deleted.0)?)),1=>Ok((nested(scalar(original.binding_copy_bytes()),1)?,original.binding_work_demand(&self.original.0)?)),2=>{let rows=&original.get().model.systems.get().air_system_designs;if self.index<rows.len(){Ok((nested(rows.rank_observation_demand(self.index)?,2*size_of::<usize>()+1)?,rows.rank_observation_work_demand(self.index)?))}else{Ok((scalar(1),1))}},_=>Err(invalid())}
 }
 fn advance_reply<'r>(&mut self,row:RetainedCloneRef<'_,StateOutdoorAirSystem>,original:RetainedCloneRef<'_,EnergyModelSnapshot>,body:usize,max:u64,effect:&mut RetainedAllocationEffect<'_>,reply:Reply<'r>,recover:bool)->Result<Done<'r>,ValueError>{
  let q=if recover{None}else{Some(self.quote(row,original,body,max))};let g=effect.grant();
  custody::gated(effect,reply,q,max,|effect,work|{let p=match self.phase{
   0=>{let p=add(bind(row,&mut self.deleted,&mut effect.nested(child(g,1)),work)?,1)?;self.phase=1;p},
   1=>{let p=add(bind(original,&mut self.original,&mut effect.nested(child(g,1)),work)?,1)?;self.phase=2;p},
   2=>{let rows=&original.get().model.systems.get().air_system_designs;if self.index<rows.len(){let demand=rows.rank_observation_demand(self.index)?;let design=rows.get(self.index).ok_or_else(invalid)?;if design.air_loop_id==row.get().air_loop_id{self.allowed=Some(false);self.phase=99}else{self.index+=1}receipt(nested(demand,2*size_of::<usize>()+1)?)}else{self.allowed=Some(true);self.phase=99;receipt(scalar(1))}},
   _=>return Err(invalid().into())};Ok(if self.phase==99{RetainedCloneStep::Complete(p)}else{RetainedCloneStep::Progress(p)})})
 }
 fn result(&self)->Option<bool>{if self.closing{None}else{self.allowed}}
}
