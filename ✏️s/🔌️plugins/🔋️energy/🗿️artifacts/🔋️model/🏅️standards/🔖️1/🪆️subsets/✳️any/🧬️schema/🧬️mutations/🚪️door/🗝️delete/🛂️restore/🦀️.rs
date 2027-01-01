//! 🛂️ Original door geometry and identity must remain admissible to its exact creation inverse.
use semio_s_artifact_energy_model_native_mutations::{custody::{self,Bound,Cursor},scalar::{Quote,invalid,scalar,nested,child,add,receipt,bind},retained::{Done,Flight,Reply}};
use semio_s_artifact_energy_model_native_mutations_lifecycle::deletion::RowDeletionGuard;
use semio_framework_value::{OriginalRetirementCloseLoan,OriginalRetirementPoll,RetainedAllocationEffect,RetirementDemand,ValueError,retained_clone::{RetainedCloneRef,RetainedCloneGrant,RetainedCloneStep}};
use semio_s_plugin_energy_engine_geometry::{AuthoredOpeningOverlap,DoorGeometryCheck,PolygonFanArea};
use crate::snapshot::{original::EnergyModelSnapshot,state::StateDoor};
use std::mem::size_of;

/// 🚪️ Checks one original row, fan triangle or edge relation per funded turn.
pub struct DoorRestoreGeometryGuard {
 original:Bound, deleted:Bound, geometry:DoorGeometryCheck, overlap:AuthoredOpeningOverlap, area:PolygonFanArea,
 scan:usize, host_rank:usize, found_host:bool, partner:Option<u32>, seen:u8, window_area:f64, door_area:f64, host_area:f64,
 allowed:Option<bool>,phase:u8,closing:bool,flight:Flight,
}
impl DoorRestoreGeometryGuard {
 fn begin_close(&mut self){self.closing=true;self.mark_close();}
 fn extra()->usize{size_of::<Self>()+6*size_of::<[f64;3]>()}
 semio_s_artifact_energy_model_native_mutations::custody_impl!(deleted,original);
}
impl Cursor for DoorRestoreGeometryGuard {
 fn mark(&mut self){self.begin_close()}
 fn finished(&self)->bool{self.terminal_is_empty()}
 fn demand(&self,body:usize)->Result<RetirementDemand,ValueError>{self.close_demand(body)}
 fn work(&self,body:usize)->Result<u64,ValueError>{self.close_work_demand(body)}
 fn birth(&self)->bool{self.requires_original_birth()}
 fn control(&self)->bool{self.requires_original_control()}
 fn birth_step(&mut self,o:&mut OriginalRetirementCloseLoan<'_>,g:RetainedCloneGrant)->OriginalRetirementPoll{self.close_original_birth_step(o,g)}
 fn close<'r>(&mut self,o:Option<&mut OriginalRetirementCloseLoan<'_>>,body:usize,e:&mut RetainedAllocationEffect<'_>,r:Reply<'r>,recover:bool)->Result<Done<'r>,ValueError>{match(o,recover){(None,false)=>self.close_into(body,e,r),(None,true)=>self.recover_close_into(body,e,r),(Some(o),false)=>self.close_original_into(o,body,e,r),(Some(o),true)=>self.recover_close_original_into(o,body,e,r)}}
}
impl RowDeletionGuard<StateDoor> for DoorRestoreGeometryGuard {
 fn new()->Self{Self{original:Default::default(),deleted:Default::default(),geometry:Default::default(),overlap:Default::default(),area:Default::default(),scan:0,host_rank:0,found_host:false,partner:None,seen:0,window_area:0.0,door_area:0.0,host_area:0.0,allowed:None,phase:0,closing:false,flight:Default::default()}}
 fn quote(&self,row:RetainedCloneRef<'_,StateDoor>,original:RetainedCloneRef<'_,EnergyModelSnapshot>,_:usize,_:u64)->Result<Quote,ValueError>{
  if self.closing||self.phase==99||!self.flight.idle(){return Err(invalid())}row.check_binding(&self.deleted.0)?;original.check_binding(&self.original.0)?;
  if self.phase==0{return Ok((nested(scalar(row.binding_copy_bytes()),1)?,row.binding_work_demand(&self.deleted.0)?))}
  if self.phase==1{return Ok((nested(scalar(original.binding_copy_bytes()),1)?,original.binding_work_demand(&self.original.0)?))}
  let state=original.get().model.geometry.get();let rank=if matches!(self.phase,3|8){self.host_rank}else{self.scan};
  let(d,w)=if matches!(self.phase,2|3|8)&&rank<state.surfaces.len(){(state.surfaces.rank_observation_demand(rank)?,state.surfaces.rank_observation_work_demand(rank)?)}else if matches!(self.phase,4|5)&&rank<state.fenestrations.len(){(state.fenestrations.rank_observation_demand(rank)?,state.fenestrations.rank_observation_work_demand(rank)?)}else if matches!(self.phase,6|7)&&rank<state.doors.len(){(state.doors.rank_observation_demand(rank)?,state.doors.rank_observation_work_demand(rank)?)}else if (2..=9).contains(&self.phase){(scalar(1),1)}else{return Err(invalid())};
  Ok((nested(d,Self::extra())?,w.checked_add(1).ok_or_else(invalid)?))
 }
 fn advance_reply<'r>(&mut self,row:RetainedCloneRef<'_,StateDoor>,original:RetainedCloneRef<'_,EnergyModelSnapshot>,body:usize,max:u64,effect:&mut RetainedAllocationEffect<'_>,reply:Reply<'r>,recover:bool)->Result<Done<'r>,ValueError>{
  let q=if recover{None}else{Some(self.quote(row,original,body,max))};let g=effect.grant();
  custody::gated(effect,reply,q,max,|effect,work|{let extra=Self::extra();let state=if self.phase>=2{Some(original.get().model.geometry.get())}else{None};let p=match self.phase{
   0=>{let p=add(bind(row,&mut self.deleted,&mut effect.nested(child(g,1)),work)?,1)?;self.phase=1;p},
   1=>{let p=add(bind(original,&mut self.original,&mut effect.nested(child(g,1)),work)?,1)?;self.phase=2;p},
   2=>{let state=state.ok_or_else(invalid)?;if self.scan<state.surfaces.len(){let d=state.surfaces.rank_observation_demand(self.scan)?;let item=state.surfaces.get(self.scan).ok_or_else(invalid)?;if item.id==row.get().id{self.allowed=Some(false);self.phase=99}else{if item.id==row.get().surface_id{if self.found_host{self.allowed=Some(false);self.phase=99}else{self.found_host=true;self.host_rank=self.scan;if let crate::model::OutsideBoundary::Interzone(partner)=item.outside_boundary_condition.get(){self.partner=Some(partner.0)}}}self.scan+=1}receipt(nested(d,extra)?)}else if !self.found_host||self.partner==Some(row.get().surface_id.0){self.allowed=Some(false);self.phase=99;receipt(nested(scalar(1),extra)?)}else{self.phase=3;receipt(nested(scalar(1),extra)?)}},
   3=>{let state=state.ok_or_else(invalid)?;let d=state.surfaces.rank_observation_demand(self.host_rank)?;let host=state.surfaces.get(self.host_rank).ok_or_else(invalid)?;let points=row.get().vertices_m.get();if points.is_empty(){self.scan=0;self.phase=4}else if let Some(valid)=self.geometry.step(host.vertices_m.get(),points,crate::model::FENESTRATION_PLANE_TOLERANCE_M){if valid{self.scan=0;self.phase=4}else{self.allowed=Some(false);self.phase=99}}receipt(nested(d,extra)?)},
   4=>{let state=state.ok_or_else(invalid)?;let rows=&state.fenestrations;if self.scan<rows.len(){let d=rows.rank_observation_demand(self.scan)?;let item=rows.get(self.scan).ok_or_else(invalid)?;if item.id==row.get().id||self.partner==Some(item.surface_id.0){self.allowed=Some(false);self.phase=99}else{if item.surface_id==row.get().surface_id{self.window_area+=item.area_m2}if item.surface_id==row.get().surface_id&&!row.get().vertices_m.get().is_empty()&&!item.vertices_m.get().is_empty(){self.overlap=Default::default();self.phase=5}else{self.scan+=1}}receipt(nested(d,extra)?)}else{self.scan=0;self.phase=6;receipt(nested(scalar(1),extra)?)}},
   5=>{let state=state.ok_or_else(invalid)?;let rows=&state.fenestrations;let d=rows.rank_observation_demand(self.scan)?;let item=rows.get(self.scan).ok_or_else(invalid)?;if let Some(overlap)=self.overlap.step(row.get().vertices_m.get(),item.vertices_m.get(),self.geometry.projection_axis()){if overlap{self.allowed=Some(false);self.phase=99}else{self.scan+=1;self.phase=4}}receipt(nested(d,extra)?)},
   6=>{let state=state.ok_or_else(invalid)?;let rows=&state.doors;if self.scan<rows.len(){let d=rows.rank_observation_demand(self.scan)?;let item=rows.get(self.scan).ok_or_else(invalid)?;if self.partner==Some(item.surface_id.0){self.allowed=Some(false);self.phase=99}else{if item.surface_id==row.get().surface_id{self.door_area+=item.area_m2}if item.id==row.get().id{self.seen=self.seen.saturating_add(1)}if self.seen>1{self.allowed=Some(false);self.phase=99}else if item.id!=row.get().id&&item.surface_id==row.get().surface_id&&!row.get().vertices_m.get().is_empty()&&!item.vertices_m.get().is_empty(){self.overlap=Default::default();self.phase=7}else{self.scan+=1}}receipt(nested(d,extra)?)}else{self.phase=8;receipt(nested(scalar(1),extra)?)}},
   7=>{let state=state.ok_or_else(invalid)?;let rows=&state.doors;let d=rows.rank_observation_demand(self.scan)?;let item=rows.get(self.scan).ok_or_else(invalid)?;if let Some(overlap)=self.overlap.step(row.get().vertices_m.get(),item.vertices_m.get(),self.geometry.projection_axis()){if overlap{self.allowed=Some(false);self.phase=99}else{self.scan+=1;self.phase=6}}receipt(nested(d,extra)?)},
   8=>{let state=state.ok_or_else(invalid)?;let d=state.surfaces.rank_observation_demand(self.host_rank)?;let host=state.surfaces.get(self.host_rank).ok_or_else(invalid)?;if let Some(area)=self.area.step(host.vertices_m.get()){self.host_area=area;self.phase=9}receipt(nested(d,extra)?)},
   9=>{let openings=self.window_area+self.door_area;let limit=self.host_area+crate::model::OPENING_AREA_TOLERANCE_M2;self.allowed=Some(self.seen==1&&openings.is_finite()&&limit.is_finite()&&openings<=limit);self.phase=99;receipt(nested(scalar(1),extra)?)},
   _=>return Err(invalid().into())};Ok(if self.phase==99{RetainedCloneStep::Complete(p)}else{RetainedCloneStep::Progress(p)})})
 }
 fn result(&self)->Option<bool>{if self.closing{None}else{self.allowed}}
}
