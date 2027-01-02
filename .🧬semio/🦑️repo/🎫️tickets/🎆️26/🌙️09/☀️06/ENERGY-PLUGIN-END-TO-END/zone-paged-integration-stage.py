from pathlib import Path
import json,hashlib,difflib
root=Path(".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️06/ENERGY-PLUGIN-END-TO-END")
pins=json.loads((root/"zone-paged-integration-pin.json").read_text())
for name,digest in pins.items():
 p=Path(name)
 if hashlib.sha256(p.read_bytes()).hexdigest()!=digest:raise SystemExit("changed preimage: "+name)
b=Path("✏️s/🔌️plugins/🔋️energy/🔨️modules/⚡️simulation/⚙️engine")
changes={}
def edit(name,pairs):
 p=b/name;s=p.read_text();old=s
 for a,z in pairs:
  if s.count(a)!=1:raise SystemExit("anchor mismatch "+name+" "+a)
  s=s.replace(a,z)
 changes[str(p)]=(old,s)
edit("🧠️precompute/🦀️.rs",[
 ('#[path = "🧾️records-and-precomputed-model/🦀️.rs"]','#[path = "🗂️zone-geometry/🦀️.rs"]\nmod zone_geometry;\npub use zone_geometry::*;\n\n#[path = "🧾️records-and-precomputed-model/🦀️.rs"]')])
edit("🧠️precompute/🧾️records-and-precomputed-model/🦀️.rs",[
 ("pub zone_geometry: FixedTable<EntityId, ZoneGeometry>,","pub zone_geometry: ZoneGeometryTable,"),
 ('''        loop {
            if builder.backing_rejected()''','''        let mut wallet=semio_framework_value::AuthoringWallet::self_funded();
        let grant=semio_framework_value::RetainedCloneGrant { maximum_items:64,maximum_copy_bytes:1<<20,maximum_capacity_bytes:1<<20,maximum_release_bytes:1<<20,maximum_depth:128 };
        loop {
            if builder.backing_rejected()'''),
 ('''            builder.step(model)?;
        }
    }

    /// 🧱️ The next globally ordered opaque state''','''            if builder.needs_zone_effect() {
                let turn=wallet.run(grant,1<<20,|effect|builder.step_zone_original(model,effect)).map_err(|_|model::ModelRefusal { rule:model::ModelRule::CapacityExceeded,entity:0 })?.ok_or(model::ModelRefusal { rule:model::ModelRule::CapacityExceeded,entity:0 })?;
                let progress=match &turn.output { Ok(progress)=>*progress,Err(error)=>error.retained_progress() };
                wallet.post(progress).map_err(|_|model::ModelRefusal { rule:model::ModelRule::CapacityExceeded,entity:0 })?;
                turn.output.map_err(|_|model::ModelRefusal { rule:model::ModelRule::CapacityExceeded,entity:0 })?;
            } else { builder.step(model)?; }
        }
    }

    /// 🧱️ The next globally ordered opaque state''')])
edit("🧠️precompute/🏗️precompute-builder/🦀️.rs",[
 ("use super::*;","use super::*;\n#[path = \"zone-funded.rs\"]\nmod zone_funded;"),
 ("    construction_cursor: Option<OpaqueConstructionCursor>,\n}","    construction_cursor: Option<OpaqueConstructionCursor>,\n    area_phase: u8,\n    surface_area_input: Option<(EntityId,ZoneGeometry)>,\n}"),
 ("            construction_cursor: None,\n        }","            construction_cursor: None,\n            area_phase: 0,\n            surface_area_input: None,\n        }"),
 ("            0 => self.output.zone_geometry.admit(model.zones.len()).is_err(),","            0 => false,"),
 ('''            PrecomputeStage::Zones => {
                if let Some(zone) = model.zones.get(self.cursor) {
                    let _ = self.output.zone_geometry.insert(zone.id, ZoneGeometry::default());
                    let _ = self.output.default_setpoints.insert(zone.id, ResolvedSetpoints { heating_c: 20.0, cooling_c: 26.0, heating_throttle_k: 2.0, cooling_throttle_k: 2.0 });
                    let _ = self.output.zone_indices.insert(zone.id, self.cursor);
                    self.output.zone_order.push(zone.id);
                    self.cursor += 1;
                } else {
                    self.advance(PrecomputeStage::Surfaces);
                }
            }''','''            PrecomputeStage::Zones => self.reject(),'''),
 ("        self.step_validated(model);\n        Ok(())","        if self.needs_zone_effect() { return Err(model::ModelRefusal { rule:model::ModelRule::CapacityExceeded,entity:0 }); }\n        self.step_validated(model);\n        Ok(())"),
 ('''        let minimum = RetainedCloneProgress {
            copied_items: 1, copied_bytes: polygon_bytes,''','''        let minimum = RetainedCloneProgress {
            copied_items: 1, copied_bytes: polygon_bytes.checked_add(std::mem::size_of::<Option<(EntityId,ZoneGeometry)>>() + std::mem::size_of::<u8>()).ok_or(())?,'''),
 ('''        if !self.output.zone_geometry.contains_key(&surface.zone_id) || self.output.surfaces.contains_key(&surface.id) { return Err(()); }''','''        if self.output.surfaces.contains_key(&surface.id) { return Err(()); }'''),
 ('''        let geometry = self.output.zone_geometry.get_mut(&surface.zone_id).expect("zone was checked");
        if matches!(surface.class, SurfaceClass::Floor | SurfaceClass::Ground) { geometry.floor_area_m2 += gross; }
        if matches!(surface.outside_boundary_condition, OutsideBoundary::OutdoorAir) {
            geometry.exterior_area_m2 += gross;
            if matches!(surface.class, SurfaceClass::ExteriorWall) { geometry.exterior_wall_area_m2 += gross; }
        }
        if matches!(surface.class, SurfaceClass::Roof | SurfaceClass::Ceiling) { geometry.roof_area_m2 += gross; }
        self.output.surface_order.push(surface.id);
        self.construction_cursor = None;
        self.cursor += 1;''','''        let mut delta=ZoneGeometry::default();
        if matches!(surface.class, SurfaceClass::Floor | SurfaceClass::Ground) { delta.floor_area_m2=gross; }
        if matches!(surface.outside_boundary_condition, OutsideBoundary::OutdoorAir) {
            delta.exterior_area_m2=gross;
            if matches!(surface.class, SurfaceClass::ExteriorWall) { delta.exterior_wall_area_m2=gross; }
        }
        if matches!(surface.class, SurfaceClass::Roof | SurfaceClass::Ceiling) { delta.roof_area_m2=gross; }
        self.surface_area_input=Some((surface.zone_id,delta));self.area_phase=1;
        self.construction_cursor = None;'''),
 ('''        let measured = |areas: &FixedTable<EntityId, f64>, id|''','''        if self.needs_zone_effect() { return Err(model::ModelRefusal { rule:model::ModelRule::CapacityExceeded,entity:0 }); }
        let measured = |areas: &FixedTable<EntityId, f64>, id|''')])
edit("🧪️sim/🏃️run/🦀️.rs",[
 ('''                } else {
                    if let Err(refusal) = builder.step_with_geometry(&self.model, &self.validation.surface_areas, &self.validation.window_areas) {''','''                } else if builder.needs_zone_effect() {
                    let grant=context.retained_grant();
                    let turn=context.with_original_effect(grant,|_,effect|builder.step_zone_original(&self.model,effect));
                    match turn {
                        Ok(Some((result,work)))=>{
                            context.consume_work(work);
                            let progress=match &result { Ok(progress)=>*progress,Err(error)=>error.retained_progress() };
                            if context.consume_retained(progress).is_err() || result.is_err() { return self.begin_fault(); }
                        },
                        Ok(None)=>{},
                        Err(_)=>return self.begin_fault(),
                    }
                } else {
                    if let Err(refusal) = builder.step_with_geometry(&self.model, &self.validation.surface_areas, &self.validation.window_areas) {''')])
name=str(b/"🧠️precompute/🏗️precompute-builder/zone-funded.rs")
changes[name]=("","//! 🎟️ Original-effect zone insertion and delayed surface-area settlement.\nuse super::*;\nuse semio_framework_value::{PagedListReservationFailure,PagedListReservationOutcome,RetainedAllocationEffect,RetainedCloneProgress,RetainedCloneStep,RetirementDemand,ValueError};\nuse std::mem::size_of;\n\nfn outcome(turn:ZoneGeometryTurn)->Result<RetainedCloneProgress,ValueError> {\n match turn {\n  ZoneGeometryTurn::Action(turn)=>turn.result.map(RetainedCloneStep::progress),\n  ZoneGeometryTurn::Reservation(turn)=>match turn.result {\n   Ok(PagedListReservationOutcome::Denied)=>Ok(Default::default()),\n   Ok(PagedListReservationOutcome::Ready(progress))=>Ok(progress),\n   Err(PagedListReservationFailure::Work(error))=>Err(error),\n   Err(PagedListReservationFailure::Allocation { error,copied_bytes })=>{\n    let progress=RetainedCloneProgress { copied_items:usize::from(copied_bytes>0||error.allocated_bytes>0),copied_bytes,retained_capacity_bytes:error.allocated_bytes,..Default::default() };\n    Err(ValueError::from(error.refusal()).with_retained_progress(progress))\n   }\n  }\n }\n}\nimpl PrecomputeBuilder {\n /// 🎟️ Only these stages use the original paged zone owner.\n pub fn needs_zone_effect(&self)->bool { self.stage==PrecomputeStage::Zones || self.area_phase!=0 }\n /// 🧱️ Advances one original zone-table operation or its O(1) publication.\n pub fn step_zone_original(&mut self,model:&Model,effect:&mut RetainedAllocationEffect<'_>)->Result<RetainedCloneProgress,ValueError> {\n  if self.stage==PrecomputeStage::Zones {\n   if self.output.zone_geometry.faulted() || self.output.zone_geometry.replaced() { return Err(ValueError::invariant(\"zone identity or order refused\")); }\n   if self.output.zone_geometry.is_busy() { return outcome(self.output.zone_geometry.step(effect)); }\n   if let Some(zone)=model.zones.get(self.cursor) {\n    if self.output.zone_geometry.len()==self.cursor {\n     let mut input=Some((zone.id,ZoneGeometry::default()));\n     return self.output.zone_geometry.begin(&mut input,effect).result.map(RetainedCloneStep::progress);\n    }\n    if self.output.zone_geometry.len()!=self.cursor+1 || self.output.zone_indices.len()!=self.cursor || self.output.default_setpoints.len()!=self.cursor || self.output.zone_order.len()!=self.cursor {\n     return Err(ValueError::invariant(\"zone publication cursor differs\"));\n    }\n    if self.output.zone_indices.len()>=self.output.zone_indices.capacity() || self.output.default_setpoints.len()>=self.output.default_setpoints.capacity() || self.output.zone_order.len()>=self.output.zone_order.capacity() {\n     return Err(ValueError::invariant(\"zone publication backing absent\"));\n    }\n    let bytes=size_of::<Option<(EntityId,ResolvedSetpoints)>>() + size_of::<Option<(EntityId,usize)>>() + size_of::<EntityId>() + size_of::<usize>();\n    let demand=RetirementDemand { copy_bytes:bytes,depth:1,..Default::default() };\n    if effect.grant().maximum_items<4 || !effect.funds(demand,4)? { return Ok(Default::default()); }\n    if !effect.performed(4)? { return Err(ValueError::invariant(\"zone publication exceeded original work\")); }\n    self.output.default_setpoints.insert_stable(zone.id,ResolvedSetpoints { heating_c:20.0,cooling_c:26.0,heating_throttle_k:2.0,cooling_throttle_k:2.0 }).map_err(|_|ValueError::invariant(\"zone setpoint publication failed\"))?;\n    self.output.zone_indices.insert_stable(zone.id,self.cursor).map_err(|_|ValueError::invariant(\"zone index publication failed\"))?;\n    self.output.zone_order.push(zone.id);self.cursor+=1;\n    return Ok(RetainedCloneProgress { copied_items:4,copied_bytes:bytes,..Default::default() });\n   }\n   let demand=RetirementDemand { copy_bytes:size_of::<PrecomputeStage>()+size_of::<usize>(),depth:1,..Default::default() };\n   if !effect.funds(demand,1)? { return Ok(Default::default()); }\n   if !effect.performed(1)? { return Err(ValueError::invariant(\"zone transition exceeded original work\")); }\n   self.advance(PrecomputeStage::Surfaces);\n   return Ok(RetainedCloneProgress { copied_items:1,copied_bytes:demand.copy_bytes,..Default::default() });\n  }\n  if self.area_phase==0 { return Err(ValueError::invariant(\"zone effect requested outside its stage\")); }\n  if self.output.zone_geometry.update_rejected() { return Err(ValueError::invariant(\"surface zone is absent\")); }\n  if self.output.zone_geometry.is_busy() { return self.output.zone_geometry.step_update(effect).result.map(RetainedCloneStep::progress); }\n  if self.surface_area_input.is_some() {\n   return self.output.zone_geometry.begin_update(&mut self.surface_area_input,effect).result.map(RetainedCloneStep::progress);\n  }\n  if self.output.surface_order.len()>=self.output.surface_order.capacity() { return Err(ValueError::invariant(\"surface order backing absent\")); }\n  let demand=RetirementDemand { copy_bytes:size_of::<EntityId>()+size_of::<usize>()+size_of::<u8>(),depth:1,..Default::default() };\n  if !effect.funds(demand,1)? { return Ok(Default::default()); }\n  if !effect.performed(1)? { return Err(ValueError::invariant(\"surface settlement exceeded original work\")); }\n  let surface=model.surfaces.get(self.cursor).ok_or_else(||ValueError::invariant(\"surface settlement source absent\"))?;\n  self.output.surface_order.push(surface.id);self.cursor+=1;self.area_phase=0;\n  Ok(RetainedCloneProgress { copied_items:1,copied_bytes:demand.copy_bytes,..Default::default() })\n }\n}\n")
out=root/"🗑️generated/zone-paged/integration.patch"
out.write_text("".join("".join(difflib.unified_diff(old.splitlines(True),new.splitlines(True),fromfile=("a/"+name if old else "/dev/null"),tofile="b/"+name)) for name,(old,new) in changes.items()))
print("verified",len(pins),"preimages; staged",len(changes),"integration owners:",out)
