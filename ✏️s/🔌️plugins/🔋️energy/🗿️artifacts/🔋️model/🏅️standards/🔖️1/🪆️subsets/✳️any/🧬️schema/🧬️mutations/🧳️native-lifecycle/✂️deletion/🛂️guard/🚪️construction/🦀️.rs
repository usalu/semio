//! 🧱️ Preserves the original door construction required by its typed recreation.
use super::*;
use crate::snapshot::state::StateDoor;

/// 🛂️ Classifies one original construction or material row per funded turn.
pub struct DoorConstructionRestoreGuard {
 original:Bound, deleted:Bound, scan:usize, construction:usize, layer:usize, count:usize, target:u32, lane:u8, classes:u8, feasible:u8,
 allowed:Option<bool>, phase:u8, closing:bool, flight:Flight,
}
impl DoorConstructionRestoreGuard {
 fn begin_close(&mut self){self.closing=true;self.mark_close();}
 fn extra()->usize{size_of::<Self>()+2*size_of::<u32>()}
 semio_s_artifact_energy_model_native_mutations::custody_impl!(deleted,original);
}
impl Cursor for DoorConstructionRestoreGuard {
 fn mark(&mut self){self.begin_close()}
 fn finished(&self)->bool{self.terminal_is_empty()}
 fn demand(&self,body:usize)->Result<RetirementDemand,ValueError>{self.close_demand(body)}
 fn work(&self,body:usize)->Result<u64,ValueError>{self.close_work_demand(body)}
 fn birth(&self)->bool{self.requires_original_birth()}
 fn control(&self)->bool{self.requires_original_control()}
 fn birth_step(&mut self,o:&mut OriginalRetirementCloseLoan<'_>,g:RetainedCloneGrant)->OriginalRetirementPoll{self.close_original_birth_step(o,g)}
 fn close<'r>(&mut self,o:Option<&mut OriginalRetirementCloseLoan<'_>>,body:usize,e:&mut RetainedAllocationEffect<'_>,r:Reply<'r>,recover:bool)->Result<Done<'r>,ValueError>{match(o,recover){(None,false)=>self.close_into(body,e,r),(None,true)=>self.recover_close_into(body,e,r),(Some(o),false)=>self.close_original_into(o,body,e,r),(Some(o),true)=>self.recover_close_original_into(o,body,e,r)}}
}
impl RowDeletionGuard<StateDoor> for DoorConstructionRestoreGuard {
 fn new()->Self{Self{original:Default::default(),deleted:Default::default(),scan:0,construction:0,layer:0,count:0,target:0,lane:0,classes:0,feasible:3,allowed:None,phase:0,closing:false,flight:Default::default()}}
 fn quote(&self,row:RetainedCloneRef<'_,StateDoor>,original:RetainedCloneRef<'_,EnergyModelSnapshot>,_:usize,_:u64)->Result<Quote,ValueError>{
  if self.closing||self.phase==99||!self.flight.idle(){return Err(invalid())}row.check_binding(&self.deleted.0)?;original.check_binding(&self.original.0)?;
  if self.phase==0{return Ok((nested(scalar(row.binding_copy_bytes()),1)?,row.binding_work_demand(&self.deleted.0)?))}
  if self.phase==1{return Ok((nested(scalar(original.binding_copy_bytes()),1)?,original.binding_work_demand(&self.original.0)?))}
  let materials=original.get().model.materials.get();macro_rules! quote_rows{($rows:expr,$rank:expr)=>{{let rows=&$rows;let rank=$rank;if rank<rows.len(){(rows.rank_observation_demand(rank)?,rows.rank_observation_work_demand(rank)?)}else{(scalar(1),1)}}};}
  let(d,w)=match self.phase{2=>quote_rows!(materials.constructions,self.scan),3=>quote_rows!(materials.constructions,self.construction),4=>match self.lane{0=>quote_rows!(materials.materials,self.scan),1=>quote_rows!(materials.glazing_materials,self.scan),2=>quote_rows!(materials.gas_materials,self.scan),_=>(scalar(1),1)},5=>(scalar(1),1),_=>return Err(invalid())};
  Ok((nested(d,Self::extra())?,w.checked_add(1).ok_or_else(invalid)?))
 }
 fn advance_reply<'r>(&mut self,row:RetainedCloneRef<'_,StateDoor>,original:RetainedCloneRef<'_,EnergyModelSnapshot>,body:usize,max:u64,effect:&mut RetainedAllocationEffect<'_>,reply:Reply<'r>,recover:bool)->Result<Done<'r>,ValueError>{
  let q=if recover{None}else{Some(self.quote(row,original,body,max))};let g=effect.grant();
  custody::gated(effect,reply,q,max,|effect,work|{let extra=Self::extra();let state=if self.phase>=2{Some(original.get().model.materials.get())}else{None};let p=match self.phase{
   0=>{let p=add(bind(row,&mut self.deleted,&mut effect.nested(child(g,1)),work)?,1)?;self.phase=1;p},
   1=>{let p=add(bind(original,&mut self.original,&mut effect.nested(child(g,1)),work)?,1)?;self.phase=2;p},
   2=>{let rows=&state.ok_or_else(invalid)?.constructions;if self.scan<rows.len(){let d=rows.rank_observation_demand(self.scan)?;let item=rows.get(self.scan).ok_or_else(invalid)?;if item.id==row.get().construction_id{self.construction=self.scan;self.phase=3}else{self.scan+=1}receipt(nested(d,extra)?)}else{self.allowed=Some(false);self.phase=99;receipt(nested(scalar(1),extra)?)}},
   3=>{let rows=&state.ok_or_else(invalid)?.constructions;let d=rows.rank_observation_demand(self.construction)?;let item=rows.get(self.construction).ok_or_else(invalid)?;let layers=item.layer_material_ids.get();self.count=layers.len();if self.count==0{self.allowed=Some(false);self.phase=99}else if self.layer>=self.count{let valid=if self.feasible&4!=0{self.feasible&2!=0&&self.count%2==1&&self.count<2*semio_s_plugin_energy_engine_model::MAX_PANES}else{self.feasible&1!=0};self.allowed=Some(valid);self.phase=99}else{self.target=layers[self.layer].0;self.scan=0;self.lane=0;self.classes=0;self.phase=4}receipt(nested(d,extra)?)},
   4=>{let materials=state.ok_or_else(invalid)?;macro_rules! scan_rows{($rows:expr,$bit:expr)=>{{let rows=&$rows;if self.scan<rows.len(){let d=rows.rank_observation_demand(self.scan)?;let item=rows.get(self.scan).ok_or_else(invalid)?;if item.id.0==self.target{self.classes|=$bit;self.lane+=1;self.scan=0}else{self.scan+=1}receipt(nested(d,extra)?)}else{self.lane+=1;self.scan=0;receipt(nested(scalar(1),extra)?)}}};}match self.lane{0=>scan_rows!(materials.materials,1),1=>scan_rows!(materials.glazing_materials,2),2=>scan_rows!(materials.gas_materials,4),_=>{self.phase=5;receipt(nested(scalar(1),extra)?)}}},
   5=>{if self.classes&1==0{self.feasible&=!1}if self.classes&6!=0{self.feasible|=4}let needed=if self.layer%2==0{2}else{4};if self.classes&needed==0{self.feasible&=!2}self.layer+=1;self.phase=3;receipt(nested(scalar(1),extra)?)},
   _=>return Err(invalid().into())};Ok(if self.phase==99{RetainedCloneStep::Complete(p)}else{RetainedCloneStep::Progress(p)})})
 }
 fn result(&self)->Option<bool>{if self.closing{None}else{self.allowed}}
}
