//! 🚪️ Prevents a door removal from moving implicit siblings outside their host or into another opening.
use super::*;
use crate::snapshot::state::StateDoor;
use semio_s_plugin_energy_engine_geometry::{ApertureBayFrame, AuthoredOpeningOverlap, DoorGeometryCheck, PolygonNormal};

/// 🛂️ Every post-removal host, sibling and edge comparison advances under its own original-row quote.
pub struct DoorBayDeletionGuard {
 original:Bound, deleted:Bound, normal:PolygonNormal, frame:Option<ApertureBayFrame>, geometry:DoorGeometryCheck, overlap:AuthoredOpeningOverlap,
 ring:[[f64;3];4], other:[[f64;3];4], scan:usize, host_rank:usize, windows:usize, doors:usize, outer_rank:usize, outer_local:usize, inner_local:usize,
 outer_kind:u8, other_implicit:bool, original_bays:bool, allowed:Option<bool>, phase:u8, closing:bool, flight:Flight,
}
impl DoorBayDeletionGuard {
 fn begin_close(&mut self){self.closing=true;self.mark_close();}
 fn extra()->usize{size_of::<Self>()+6*size_of::<[f64;3]>()}
 fn count(&self)->Result<usize,ValueError>{self.windows.checked_add(self.doors).ok_or_else(invalid)}
 fn resume(&mut self){self.scan=self.outer_rank+1;self.phase=if self.outer_kind==1{7}else{13};}
 semio_s_artifact_energy_model_native_mutations::custody_impl!(deleted,original);
}
impl Cursor for DoorBayDeletionGuard {
 fn mark(&mut self){self.begin_close()}
 fn finished(&self)->bool{self.terminal_is_empty()}
 fn demand(&self,body:usize)->Result<RetirementDemand,ValueError>{self.close_demand(body)}
 fn work(&self,body:usize)->Result<u64,ValueError>{self.close_work_demand(body)}
 fn birth(&self)->bool{self.requires_original_birth()}
 fn control(&self)->bool{self.requires_original_control()}
 fn birth_step(&mut self,o:&mut OriginalRetirementCloseLoan<'_>,g:RetainedCloneGrant)->OriginalRetirementPoll{self.close_original_birth_step(o,g)}
 fn close<'r>(&mut self,o:Option<&mut OriginalRetirementCloseLoan<'_>>,body:usize,e:&mut RetainedAllocationEffect<'_>,r:Reply<'r>,recover:bool)->Result<Done<'r>,ValueError>{match(o,recover){(None,false)=>self.close_into(body,e,r),(None,true)=>self.recover_close_into(body,e,r),(Some(o),false)=>self.close_original_into(o,body,e,r),(Some(o),true)=>self.recover_close_original_into(o,body,e,r)}}
}
impl RowDeletionGuard<StateDoor> for DoorBayDeletionGuard {
 fn new()->Self{Self{original:Default::default(),deleted:Default::default(),normal:Default::default(),frame:None,geometry:Default::default(),overlap:Default::default(),ring:[[0.0;3];4],other:[[0.0;3];4],scan:0,host_rank:0,windows:0,doors:0,outer_rank:0,outer_local:0,inner_local:0,outer_kind:0,other_implicit:false,original_bays:false,allowed:None,phase:0,closing:false,flight:Default::default()}}
 fn quote(&self,row:RetainedCloneRef<'_,StateDoor>,original:RetainedCloneRef<'_,EnergyModelSnapshot>,_:usize,_:u64)->Result<Quote,ValueError>{
  if self.closing||self.phase==99||!self.flight.idle(){return Err(invalid())}row.check_binding(&self.deleted.0)?;original.check_binding(&self.original.0)?;
  if self.phase==0{return Ok((nested(scalar(row.binding_copy_bytes()),1)?,row.binding_work_demand(&self.deleted.0)?))}
  if self.phase==1{return Ok((nested(scalar(original.binding_copy_bytes()),1)?,original.binding_work_demand(&self.original.0)?))}
  let geometry=original.get().model.geometry.get();let rank=if self.phase==2{self.scan}else if matches!(self.phase,3|4|8){self.host_rank}else{self.scan};
  let(d,w)=if matches!(self.phase,2|3|4|8)&&rank<geometry.surfaces.len(){(geometry.surfaces.rank_observation_demand(rank)?,geometry.surfaces.rank_observation_work_demand(rank)?)}else if matches!(self.phase,5|7|9|10)&&rank<geometry.fenestrations.len(){(geometry.fenestrations.rank_observation_demand(rank)?,geometry.fenestrations.rank_observation_work_demand(rank)?)}else if matches!(self.phase,6|11|12|13)&&rank<geometry.doors.len(){(geometry.doors.rank_observation_demand(rank)?,geometry.doors.rank_observation_work_demand(rank)?)}else if (2..=13).contains(&self.phase){(scalar(1),1)}else{return Err(invalid())};
  Ok((nested(d,Self::extra())?,w.checked_add(1).ok_or_else(invalid)?))
 }
 fn advance_reply<'r>(&mut self,row:RetainedCloneRef<'_,StateDoor>,original:RetainedCloneRef<'_,EnergyModelSnapshot>,body:usize,max:u64,effect:&mut RetainedAllocationEffect<'_>,reply:Reply<'r>,recover:bool)->Result<Done<'r>,ValueError>{
  let q=if recover{None}else{Some(self.quote(row,original,body,max))};let g=effect.grant();
  custody::gated(effect,reply,q,max,|effect,work|{let extra=Self::extra();let(host,deleted)=if self.phase>=2{(row.get().surface_id.0,row.get().id.0)}else{(0,0)};let state=if self.phase>=2{Some(original.get().model.geometry.get())}else{None};let p=match self.phase{
   0=>{let p=add(bind(row,&mut self.deleted,&mut effect.nested(child(g,1)),work)?,1)?;self.phase=1;p},
   1=>{let p=add(bind(original,&mut self.original,&mut effect.nested(child(g,1)),work)?,1)?;self.scan=0;self.phase=2;p},
   2=>{let state=state.ok_or_else(invalid)?;let rows=&state.surfaces;if self.scan<rows.len(){let d=rows.rank_observation_demand(self.scan)?;let item=rows.get(self.scan).ok_or_else(invalid)?;if item.id.0==host{self.host_rank=self.scan;self.phase=3}else{self.scan+=1}receipt(nested(d,extra)?)}else{self.allowed=Some(false);self.phase=99;receipt(nested(scalar(1),extra)?)}},
   3=>{let state=state.ok_or_else(invalid)?;let d=state.surfaces.rank_observation_demand(self.host_rank)?;let surface=state.surfaces.get(self.host_rank).ok_or_else(invalid)?;let points=surface.vertices_m.get();if let Some(normal)=self.normal.step(points){if points.len()<3||!normal.into_iter().all(f64::is_finite)||normal==[0.0;3]{self.allowed=Some(false);self.phase=99}else{self.frame=Some(ApertureBayFrame::new(points[0],normal));self.scan=0;self.phase=4}}receipt(nested(d,extra)?)},
   4=>{let state=state.ok_or_else(invalid)?;let d=state.surfaces.rank_observation_demand(self.host_rank)?;let surface=state.surfaces.get(self.host_rank).ok_or_else(invalid)?;let points=surface.vertices_m.get();if self.scan<points.len(){self.frame.as_mut().ok_or_else(invalid)?.include(points[self.scan]);self.scan+=1}else{self.scan=0;self.phase=5}receipt(nested(d,extra)?)},
   5=>{let state=state.ok_or_else(invalid)?;let rows=&state.fenestrations;if self.scan<rows.len(){let d=rows.rank_observation_demand(self.scan)?;if rows.get(self.scan).ok_or_else(invalid)?.surface_id.0==host{self.windows=self.windows.checked_add(1).ok_or_else(invalid)?}self.scan+=1;receipt(nested(d,extra)?)}else{self.scan=0;self.phase=6;receipt(nested(scalar(1),extra)?)}},
   6=>{let state=state.ok_or_else(invalid)?;let rows=&state.doors;if self.scan<rows.len(){let d=rows.rank_observation_demand(self.scan)?;let item=rows.get(self.scan).ok_or_else(invalid)?;if item.surface_id.0==host&&(self.original_bays||item.id.0!=deleted){self.doors=self.doors.checked_add(1).ok_or_else(invalid)?}self.scan+=1;receipt(nested(d,extra)?)}else{self.scan=0;self.outer_local=0;self.phase=7;receipt(nested(scalar(1),extra)?)}},
   7=>{let state=state.ok_or_else(invalid)?;let rows=&state.fenestrations;if self.scan<rows.len(){let d=rows.rank_observation_demand(self.scan)?;let item=rows.get(self.scan).ok_or_else(invalid)?;if item.surface_id.0==host{let pos=self.outer_local;self.outer_local=self.outer_local.checked_add(1).ok_or_else(invalid)?;if item.vertices_m.get().is_empty(){self.ring=self.frame.as_ref().ok_or_else(invalid)?.rectangle(self.count()?,pos,item.area_m2,item.height_m,item.sill_height_m);self.outer_kind=1;self.outer_rank=self.scan;self.geometry=Default::default();self.phase=8}else{self.scan+=1}}else{self.scan+=1}receipt(nested(d,extra)?)}else{self.scan=0;self.outer_local=0;self.phase=13;receipt(nested(scalar(1),extra)?)}},
   8=>{let state=state.ok_or_else(invalid)?;let d=state.surfaces.rank_observation_demand(self.host_rank)?;let surface=state.surfaces.get(self.host_rank).ok_or_else(invalid)?;if let Some(valid)=self.geometry.step(surface.vertices_m.get(),&self.ring,semio_s_plugin_energy_engine_model::FENESTRATION_PLANE_TOLERANCE_M){if valid{self.scan=0;self.inner_local=0;self.phase=9}else{self.allowed=Some(false);self.phase=99}}receipt(nested(d,extra)?)},
   9=>{let state=state.ok_or_else(invalid)?;let rows=&state.fenestrations;if self.scan<rows.len(){let d=rows.rank_observation_demand(self.scan)?;let item=rows.get(self.scan).ok_or_else(invalid)?;if item.surface_id.0==host{let pos=self.inner_local;self.inner_local=self.inner_local.checked_add(1).ok_or_else(invalid)?;if self.outer_kind==1&&self.outer_rank==self.scan{self.scan+=1}else{self.other_implicit=item.vertices_m.get().is_empty();if self.other_implicit{self.other=self.frame.as_ref().ok_or_else(invalid)?.rectangle(self.count()?,pos,item.area_m2,item.height_m,item.sill_height_m)}self.overlap=Default::default();self.phase=10}}else{self.scan+=1}receipt(nested(d,extra)?)}else{self.scan=0;self.inner_local=0;self.phase=11;receipt(nested(scalar(1),extra)?)}},
   10=>{let state=state.ok_or_else(invalid)?;let rows=&state.fenestrations;let d=rows.rank_observation_demand(self.scan)?;let item=rows.get(self.scan).ok_or_else(invalid)?;let other=if self.other_implicit{&self.other[..]}else{item.vertices_m.get().as_slice()};if let Some(overlap)=self.overlap.step(&self.ring,other,self.geometry.projection_axis()){if overlap{self.allowed=Some(false);self.phase=99}else{self.scan+=1;self.phase=9}}receipt(nested(d,extra)?)},
   11=>{let state=state.ok_or_else(invalid)?;let rows=&state.doors;if self.scan<rows.len(){let d=rows.rank_observation_demand(self.scan)?;let item=rows.get(self.scan).ok_or_else(invalid)?;if item.surface_id.0==host&&(self.original_bays||item.id.0!=deleted){let pos=self.windows.checked_add(self.inner_local).ok_or_else(invalid)?;self.inner_local=self.inner_local.checked_add(1).ok_or_else(invalid)?;if self.outer_kind==2&&self.outer_rank==self.scan{self.scan+=1}else{self.other_implicit=item.vertices_m.get().is_empty();if self.other_implicit{self.other=self.frame.as_ref().ok_or_else(invalid)?.rectangle(self.count()?,pos,item.area_m2,item.height_m,item.sill_height_m)}self.overlap=Default::default();self.phase=12}}else{self.scan+=1}receipt(nested(d,extra)?)}else{self.resume();receipt(nested(scalar(1),extra)?)}},
   12=>{let state=state.ok_or_else(invalid)?;let rows=&state.doors;let d=rows.rank_observation_demand(self.scan)?;let item=rows.get(self.scan).ok_or_else(invalid)?;let other=if self.other_implicit{&self.other[..]}else{item.vertices_m.get().as_slice()};if let Some(overlap)=self.overlap.step(&self.ring,other,self.geometry.projection_axis()){if overlap{self.allowed=Some(false);self.phase=99}else{self.scan+=1;self.phase=11}}receipt(nested(d,extra)?)},
   13=>{let state=state.ok_or_else(invalid)?;let rows=&state.doors;if self.scan<rows.len(){let d=rows.rank_observation_demand(self.scan)?;let item=rows.get(self.scan).ok_or_else(invalid)?;if item.surface_id.0==host&&(self.original_bays||item.id.0!=deleted){let pos=self.windows.checked_add(self.outer_local).ok_or_else(invalid)?;self.outer_local=self.outer_local.checked_add(1).ok_or_else(invalid)?;if item.vertices_m.get().is_empty(){self.ring=self.frame.as_ref().ok_or_else(invalid)?.rectangle(self.count()?,pos,item.area_m2,item.height_m,item.sill_height_m);self.outer_kind=2;self.outer_rank=self.scan;self.geometry=Default::default();self.phase=8}else{self.scan+=1}}else{self.scan+=1}receipt(nested(d,extra)?)}else if !self.original_bays{self.original_bays=true;self.windows=0;self.doors=0;self.scan=0;self.outer_local=0;self.phase=5;receipt(nested(scalar(1),extra)?)}else{self.allowed=Some(true);self.phase=99;receipt(nested(scalar(1),extra)?)}},
   _=>return Err(invalid().into())};Ok(if self.phase==99{RetainedCloneStep::Complete(p)}else{RetainedCloneStep::Progress(p)})})
 }
 fn result(&self)->Option<bool>{if self.closing{None}else{self.allowed}}
}
