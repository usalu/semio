import assert from "node:assert/strict";import {readFile} from "node:fs/promises";
const root="✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/",fixture=JSON.parse(await readFile(import.meta.dir+"/palletizer-layer-contract.json","utf8")),fields=fixture.recipe.settings.map(s=>s.replace(/[A-Z]/g,c=>"_"+c.toLowerCase())),names=fields.join(","),edits=[],once=(s,a,b)=>{assert(a);assert.equal(s.split(a).length,2,a);return s.replace(a,b)};async function edit(part,fn){const path=root+part,before=await readFile(path,"utf8");edits.push([path,before,fn(before)]);}const planner=root+"🛠️machine-planning/📦️palletizer/🦀️.rs";assert(!(await Bun.file(planner).exists()));edits.push([planner,null,await readFile(import.meta.dir+"/palletizer-layer-planner.rs","utf8")]);
await edit("🛠️machine-planning/🦀️.rs",s=>once(s,"pub mod pocket_jig;","pub mod pocket_jig;\n#[path = \"📦️palletizer/🦀️.rs\"]\npub mod palletizer;"));
await edit("🌳tree/🦀️.rs",s=>once(s,"    PocketJigDrill,","    PocketJigDrill,\n    PalletizeLayer,"));
await edit("🦀️.rs",s=>once(once(s,"pub use evaluation::{","pub use evaluation::{palletizer_target_at,palletizer_revision_at,palletizer_placement_at,"),"pub use semio_s_artifact_process_process3d_machine_planning::vibration;","pub use semio_s_artifact_process_process3d_machine_planning::vibration;\n                pub use semio_s_artifact_process_process3d_machine_planning::palletizer;"));
const helper=`fn certified_palletizer(source:[[f64;3];2],pickup:[[f64;3];2],pallet:[[f64;3];2],measure:&ProcessMeasure,occupied:impl IntoIterator<Item=[[f64;3];2]>)->Result<crate::palletizer::PalletizerPlan,&'static str>{
 let ProcessMeasure::PalletizeLayer {${names},payload_mass,lift_z,station,workcell_origin,..}=measure else{return Err("expected a palletizer layer")};
 if !minimum_lift.is_finite()||*minimum_lift<=0.0||*lift_z<source[0][2].max(pallet[1][2])+*minimum_lift{return Err("palletizer lift clearance is insufficient")};
 let reach=[*workcell_origin,[workcell_origin[0]+workcell_width,workcell_origin[1]+workcell_depth,workcell_origin[2]+workcell_height]];
 let machine=crate::palletizer::Palletizer {reach,lift_z:*lift_z,max_opening:*maximum_opening,jaw_thickness:*jaw_thickness,jaw_length:*jaw_length,jaw_elevation:*jaw_elevation,jaw_height:*jaw_height,release_gap:*release_gap,head_half:[*head_half_width,*head_half_depth],head_height:*head_height,head_clearance:*head_clearance,maximum_mass:*maximum_mass,maximum_stack:*maximum_stack,clearance:*clearance};
 crate::palletizer::plan_palletizing_layer(machine,source,pickup,pallet,*station,*payload_mass,occupied).map_err(|_|"the palletizer reach, mass, support or full route is invalid")
}

`;
const pair=`            let palletizing = (|| {
                let ProcessMeasure::PalletizeLayer {pickup_bed,destination_pallet,..}=&step.measure else {return Ok(None)};
                let lookup=|id:&str|by_id.get(id).copied().filter(|&i|assembly.slots[i].consumer.is_none()).ok_or("palletizer support is not live");
                let bed=lookup(pickup_bed)?;let pallet=lookup(destination_pallet)?;
                if input==bed||input==pallet||bed==pallet{return Err("palletizer members must be distinct")};
                let source=&assembly.slots[input];let bed_slot=&assembly.slots[bed];let pallet_slot=&assembly.slots[pallet];
                let member=source.member_id.as_deref().ok_or("palletizer source has no member")?;let bed_member=bed_slot.member_id.as_deref().ok_or("pickup bed has no member")?;let pallet_member=pallet_slot.member_id.as_deref().ok_or("destination pallet has no member")?;
                if member==bed_member||member==pallet_member||bed_member==pallet_member{return Err("palletizer members must have distinct physical identity")};
                if source.record.certified_stock.is_none()||bed_slot.record.certified_stock.is_none()||pallet_slot.record.certified_stock.is_none(){return Err("palletizer members must be certified aligned boxes")};
                if joined_member(member,&spot_joints,&rivet_joints){return Err("joined members cannot move individually")};
                let bounds=|slot:&Slot|[slot.record.bounds.min,slot.record.bounds.max];
                let occupied=assembly.slots.iter().enumerate().filter(|(i,s)|*i!=input&&*i!=bed&&*i!=pallet&&s.consumer.is_none()).map(|(_,s)|bounds(s));
                let plan=certified_palletizer(bounds(source),bounds(bed_slot),bounds(pallet_slot),&step.measure,occupied)?;
                Ok(Some((plan,bed_slot.signature,pallet_slot.signature)))
            })();
`;
const placement=`/// 📦️ Resolves three explicitly selected live member revisions before transport.
pub fn palletizer_placement_at(scene:&ProcessWorkingScene,cursor:usize,input:&str,measure:&ProcessMeasure)->Result<crate::palletizer::PalletizerPlan,BrepError>{
 ProcessPreviewReplay::shared(|preview|{let result=replay_tree(&mut preview.replay,scene,Some(cursor)).and_then(|tree|{tree.require_no_failure()?;
  let ProcessMeasure::PalletizeLayer {pickup_bed,destination_pallet,..}=measure else{return Err(BrepError::InvalidInput("expected palletizer".into()))};
  let get=|id:&str|tree.leaves().find(|p|p.id==id).ok_or_else(||BrepError::InvalidInput("palletizer member is not live".into()));
  let source=get(input)?;let bed=get(pickup_bed)?;let pallet=get(destination_pallet)?;
  let ids=[source.member_id(),bed.member_id(),pallet.member_id()];if ids.iter().any(Option::is_none)||ids[0]==ids[1]||ids[0]==ids[2]||ids[1]==ids[2]||source.certified_stock.is_none()||bed.certified_stock.is_none()||pallet.certified_stock.is_none(){return Err(BrepError::InvalidInput("three distinct certified box members required".into()))};
  if joined_member(ids[0].unwrap(),&tree.spot_joints,&tree.rivet_joints){return Err(BrepError::InvalidInput("joined members cannot move individually".into()))};
  let occupied=tree.leaves().filter(|other|other.id!=input&&other.id.as_str()!=pickup_bed.as_str()&&other.id.as_str()!=destination_pallet.as_str()).map(|p|p.bounds);
  certified_palletizer(source.bounds,bed.bounds,pallet.bounds,measure,occupied).map_err(|why|BrepError::InvalidInput(why.into()))
 });preview.replay.retire_unreferenced();result})
}

`;
const editorHelpers=`/// 🔑️ Binds all three live member revisions and the effective cursor.
pub fn palletizer_revision_at(snapshot:&semio_s_artifact_process_process3d_model::snapshot::Process3dSnapshot,cursor:Option<usize>,source:&str,measure:&ProcessMeasure)->Option<([u64;3],usize)>{
 let ProcessMeasure::PalletizeLayer{pickup_bed,destination_pallet,..}=measure else{return None};let scene=semio_s_artifact_process_process3d_model::snapshot::process_working_scene_from_snapshot(snapshot);let producer=semio_s_artifact_process_process3d_model::snapshot::piece_producer(source).and_then(|(id,_)|scene.steps.iter().position(|s|s.id==id)).map_or(0,|i|i+1);let cursor=cursor.unwrap_or(scene.steps.len()).min(scene.steps.len()).max(producer);
 ProcessPreviewReplay::shared(|preview|{let result=replay_tree(&mut preview.replay,&scene,Some(cursor)).ok().and_then(|tree|{tree.require_no_failure().ok()?;let get=|id:&str|tree.leaves().find(|p|p.id==id);let a=get(source)?;let b=get(pickup_bed)?;let c=get(destination_pallet)?;let ids=[a.member_id()?,b.member_id()?,c.member_id()?];if ids[0]==ids[1]||ids[0]==ids[2]||ids[1]==ids[2]||a.certified_stock.is_none()||b.certified_stock.is_none()||c.certified_stock.is_none(){return None}Some(([a.signature,b.signature,c.signature],cursor))});preview.replay.retire_unreferenced();result})
}
/// 🎯️ Requires an interior pick on the selected destination pallet's top face.
pub fn palletizer_target_at(scene:&ProcessWorkingScene,cursor:usize,source:&str,mut measure:ProcessMeasure,pointer:[f64;3])->Result<(ProcessMeasure,crate::palletizer::PalletizerPlan),BrepError>{
 let id=match &measure{ProcessMeasure::PalletizeLayer{destination_pallet,..}=>destination_pallet.clone(),_=>return Err(BrepError::InvalidInput("expected palletizer".into()))};
 let valid=ProcessPreviewReplay::shared(|preview|{let result=replay_tree(&mut preview.replay,scene,Some(cursor)).and_then(|tree|{tree.require_no_failure()?;let pallet=tree.leaves().find(|p|p.id==id).ok_or_else(||BrepError::InvalidInput("destination pallet is not live".into()))?;let [lo,hi]=pallet.bounds;let tol=(8.0*f32::EPSILON as f64*hi[2].abs().max(1.0)).min((hi[2]-lo[2])*0.001);Ok(pointer.into_iter().all(f64::is_finite)&&(pointer[2]-hi[2]).abs()<=tol&&pointer[0]>lo[0]&&pointer[0]<hi[0]&&pointer[1]>lo[1]&&pointer[1]<hi[1])});preview.replay.retire_unreferenced();result})?;if !valid{return Err(BrepError::InvalidInput("pick inside the selected pallet top".into()))}let ProcessMeasure::PalletizeLayer{station,..}=&mut measure else{unreachable!()};*station=[pointer[0],pointer[1]];let plan=palletizer_placement_at(scene,cursor,source,&measure)?;Ok((measure,plan))
}

`;
const materialTest=`
#[cfg(test)]
mod palletizer_neutral_law {
 use super::*;
 #[test] fn lifted_layer_support_and_route_are_proved_before_move(){
  let measure=ProcessMeasure::PalletizeLayer {workcell_width:2.45,workcell_depth:2.35,workcell_height:1.5,minimum_lift:0.1,maximum_opening:0.6,jaw_thickness:0.04,jaw_length:0.3,jaw_elevation:0.03,jaw_height:0.11,release_gap:0.03,head_half_width:0.28,head_half_depth:0.26,head_height:0.12,head_clearance:0.08,maximum_mass:28.0,maximum_stack:1.2,clearance:0.01,payload_mass:10.0,lift_z:0.8,station:[1.7,1.45],workcell_origin:[-0.2,-0.25,0.0],pickup_bed:"pickup".into(),destination_pallet:"pallet".into()};
  let source=[[0.15,0.2,0.2],[0.55,0.6,0.4]];let bed=[[0.0,0.0,0.0],[0.8,0.85,0.2]];let pallet=[[1.3,1.0,0.0],[2.2,1.9,0.25]];
  let plan=certified_palletizer(source,bed,pallet,&measure,[]).unwrap();for (a,b) in plan.destination.into_iter().flatten().zip([1.5,1.25,0.25,1.9,1.65,0.45]){assert!((a-b).abs()<1e-12)}
  assert!(certified_palletizer(source,bed,pallet,&measure,[[[0.95,0.85,1.1],[1.0,0.9,1.14]]]).is_err());
  let mut overweight=measure.clone();let ProcessMeasure::PalletizeLayer {payload_mass,..}=&mut overweight else{unreachable!()};*payload_mass=29.0;assert!(certified_palletizer(source,bed,pallet,&overweight,[]).is_err());
 }
}
`;
await edit("🌳tree/🧮️evaluation/🦀️.rs",s=>{s=once(s,"fn movable_member(",helper+"fn movable_member(");s=once(s,"        moved.volume = input.volume;","        moved.curing = input.curing;\n        moved.volume = input.volume;");s=once(s,"            let joint = (|| {",pair+"            let joint = (|| {");s=once(s,"            let step_signature = match &joint {",`            let step_signature = match &palletizing {Ok(Some((_,bed,pallet)))=>combine(combine(step_signature,*bed),*pallet),_=>step_signature};
            let step_signature = match &joint {`);s=once(s,"            let validation = validation.and_then(|()| rivet.as_ref().map(|_| ()).map_err(|reason| *reason));",`            let validation = validation.and_then(|()| rivet.as_ref().map(|_| ()).map_err(|reason| *reason));
            let validation = validation.and_then(|()| palletizing.as_ref().map(|_| ()).map_err(|reason| *reason));`);s=once(s,"                        let executed = if let Ok(Some((plan, _, _))) = &rivet {",`                        let executed = if let Ok(Some((plan, _, _))) = &palletizing {
                            let offset=std::array::from_fn(|i|plan.destination[0][i]-input_record.bounds.min[i]);
                            moved_member(session.kernel_mut(),&input_record,offset).map(|moved|StepResult{outputs:vec![moved],component:None,failure:None})
                        } else if let Ok(Some((plan, _, _))) = &rivet {`);s=once(s,"        let carries_member = results.len() == 1",`        if state==StepState::Failed && matches!(step.measure,ProcessMeasure::PalletizeLayer { .. }) {assembly.slots[input].consumer=None;}
        let carries_member = results.len() == 1`);s=once(s,"        ProcessMeasure::PocketJigDrill { .. } => TreeMeasureKind::PocketJigDrill,","        ProcessMeasure::PocketJigDrill { .. } => TreeMeasureKind::PocketJigDrill,\n        ProcessMeasure::PalletizeLayer { .. } => TreeMeasureKind::PalletizeLayer,");return once(s,"/// 🔍️ Uses the same two live members",placement+editorHelpers+"/// 🔍️ Uses the same two live members")+materialTest;});
for(const [path,,after] of edits){if(!path.endsWith('.rs'))continue;const r=Bun.spawnSync(["/Users/ueli/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustfmt","--edition","2024","--config","skip_children=true","--emit","stdout"],{stdin:Buffer.from(after),stdout:"ignore",stderr:"pipe"});assert.equal(r.exitCode,0,path+" "+r.stderr.toString())}assert(!Bun.argv.includes("--apply"));export const plannedEdits=edits;console.log("Palletizer three-member replay and fail-closed output staged.");
