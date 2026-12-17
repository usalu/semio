import assert from "node:assert/strict";const root="✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/",edits=[],once=(s,a,b)=>{assert.equal(s.split(a).length,2,a);return s.replace(a,b)};
async function edit(part,fn){let path=root+part,before=globalThis.curingCompoundPrefix?.get(path)??await Bun.file(path).text(),after=fn(before);assert.notEqual(before,after);edits.push([path,before,after]);}
await edit("🫧️transient/👆️placement/🦀️.rs",s=>{
 s=once(s,"    grinder_member: Option<String>,","    spray_member: Option<String>,\n    spray_signature: Option<String>,\n    grinder_member: Option<String>,");
 s=once(s,"grinder_member, grinder_signature, palletizer_measure","spray_member, spray_signature, grinder_member, grinder_signature, palletizer_measure");
 s=once(s,"grinder_member: Option<String>, grinder_signature: Option<String>, palletizer_measure","spray_member: Option<String>, spray_signature: Option<String>, grinder_member: Option<String>, grinder_signature: Option<String>, palletizer_measure");
 let line=s.split("\n").find(x=>x.includes("fn grinder_confirmed_for"));assert(line);let cloned=line.replaceAll("grinder_confirmed_for","spray_ready_for").replaceAll("grinder_member","spray_member").replaceAll("grinder_signature","spray_signature");s=once(s,line,cloned+"\n"+line);
 const a="            Process3dCommand::ArmAngleGrinderParting(target) => {";
 return once(s,a,`            Process3dCommand::ArmCuringCompoundSpray(target) => {
                let selected=(|| {
                    if !target.surface_ready{return None;}
                    let armed=emit.effects.iter().any(|effect|matches!(effect,semio_plugin::Effect::SetActiveUtility {utility_id,window_id:addressed} if utility_id==chosen_utility && addressed==window_id))||(utility==chosen_utility&&previous.capability()==Some((target.machine_id.as_str(),target.capability_id.as_str())));
                    let ids=input.interaction.selection.get(PROCESS3D_INTERACTION_DOMAIN).map(|selection|selection.ids.as_slice()).unwrap_or_default();
                    if !armed||ids.len()!=1{return None;}
                    let (_,capability)=semio_s_artifact_process_process3d_inferences::find_capability(&input.snapshot.workshop,&target.machine_id,&target.capability_id)?;
                    if !matches!(capability.recipe,semio_s_artifact_process_process3d_model::snapshot::MeasureRecipe::CuringCompoundSpray{..}){return None;}
                    let selected=semio_s_artifact_process_process3d_kit::piece_actions::placement_input(input.snapshot,ids);
                    let (signature,cursor)=semio_s_artifact_process_process3d_inferences::wall_saw_panel_source_signature(input.snapshot,input.config.resolved_up_to,&selected)?;
                    Some(PlacementHover{utility:Some(chosen_utility.into()),machine_id:Some(target.machine_id.clone()),capability_id:Some(target.capability_id.clone()),spray_member:Some(ids[0].clone()),spray_signature:Some(format!("{signature}:{cursor}:{:?}",semio_s_artifact_process_process3d_inferences::measure_for_capability(capability,None))),..Default::default()})
                })();
                selected.unwrap_or_else(||{let mut cleared=previous.clone();cleared.spray_member=None;cleared.spray_signature=None;cleared})
            }
`+a);
});
await edit("🧵️retained-commands/🦀️.rs",s=>{const a="            if semio_s_artifact_process_process3d_inferences::find_capability(&snapshot.workshop,machine,capability).is_some_and(|(_,c)|matches!(c.recipe,semio_s_artifact_process_process3d_model::snapshot::MeasureRecipe::AngleGrinderParting { .. })) {";return once(s,a,`            if semio_s_artifact_process_process3d_inferences::find_capability(&snapshot.workshop,machine,capability).is_some_and(|(_,c)|matches!(c.recipe,semio_s_artifact_process_process3d_model::snapshot::MeasureRecipe::CuringCompoundSpray { .. })) {
                if !hover.spray_ready_for(&ctx.interaction.ids,snapshot,config.resolved_up_to){return Ok(Emit::default());}
                let command=step::add_curing_compound_spray::AddCuringCompoundSpray{machine_id:machine.into(),capability_id:capability.into(),position:payload.position,surface_ready:true};
                let Ok(mut emit)=step::add_curing_compound_spray::handle(&command,&doc,&cfg,&mut ctx) else{return Ok(Emit::default());};
                emit.config_mutations.extend(workpiece::utility_request_mutation(ctx.view_state().ok(),config,"select"));return Ok(emit);
            }
`+a)});
await edit("🪟️editor-impl/🦀️.rs",s=>once(s,"hover.grinder_confirmed_for(selected_ids,doc,config.resolved_up_to),","hover.grinder_confirmed_for(selected_ids,doc,config.resolved_up_to), hover.spray_ready_for(selected_ids,doc,config.resolved_up_to),"));
await edit("🎭️modes/✏️edit/🪟️windows/🪚️workpiece/👆️placement/🦀️.rs",s=>{
 s=s.replaceAll("| ProcessMeasure::AngleGrinderParting { .. }","| ProcessMeasure::CuringCompoundSpray { .. } | ProcessMeasure::AngleGrinderParting { .. }");
 s=once(s,"| MeasureRecipe::AngleGrinderParting { .. }","| MeasureRecipe::CuringCompoundSpray { .. } | MeasureRecipe::AngleGrinderParting { .. }");
 s=once(s,"        ProcessMeasure::AngleGrinderParting {wheel_radius,kerf,max_travel,..} =>", "        ProcessMeasure::CuringCompoundSpray {width,length,standoff,..} => Some([*width,*length,*standoff]),\n        ProcessMeasure::AngleGrinderParting {wheel_radius,kerf,max_travel,..} =>");
 const a="/// 🌙️ Shows both wheel limits, the admitted crescent chord, the fence and the drive guard.";
 return once(s,a,`/// 🌫️ Shows the nozzle's metered fan at both endpoints, footprint and swept head.
pub fn curing_compound_ghost_json(plan:&semio_s_artifact_process_process3d_inferences::curing_compound::SprayPlan,state:&str)->String {
 let point=|p:[f64;3]|DslValue::Array(p.into_iter().map(DslValue::float).collect());let mut segments=Vec::new();let [[x0,y0],[x1,y1]]=plan.footprint;let z=plan.stock[1][2];let corners=[[x0,y0,z],[x1,y0,z],[x1,y1,z],[x0,y1,z]];
 for i in 0..4 {segments.push(("sprayFootprint",corners[i],corners[(i+1)%4]));}for (head,low,high) in [(plan.start,corners[0],corners[1]),(plan.finish,corners[3],corners[2])] {segments.push(("sprayFan",head,low));segments.push(("sprayFan",head,high));}segments.push(("sprayFeed",plan.start,plan.finish));
 let [min,max]=plan.equipment_envelope;let edges=[(0,1),(0,2),(0,4),(1,3),(1,5),(2,3),(2,6),(3,7),(4,5),(4,6),(5,7),(6,7)];let corner=|at:usize|std::array::from_fn(|axis|if at&(1<<axis)==0{min[axis]}else{max[axis]});segments.extend(edges.map(|(a,b)|("sprayHeadSweep",corner(a),corner(b))));
 let objects=segments.into_iter().map(|(role,from,to)|DslValue::object([("kind".into(),DslValue::String("segment".into())),("role".into(),DslValue::String(role.into())),("state".into(),DslValue::String(state.into())),("from".into(),point(from)),("to".into(),point(to))])).collect();semio_framework_pack_json::to_json_string(&DslValue::Array(objects))
}
`+a);
});
await edit("🎭️modes/✏️edit/🪟️windows/🪚️workpiece/🦀️.rs",s=>{
 s=once(s,"grinder_confirmed: bool, counterbore_fixture:","grinder_confirmed: bool, spray_ready: bool, counterbore_fixture:");
 s=once(s,"None, false, None,","None, false, false, None,");
 let a="    let grinder_ghost=assessment.as_mut()",start=s.indexOf(a),end=s.indexOf("    let ",start+a.length);assert(start>=0&&end>start);
 let clone=`    let spray_ghost=assessment.as_mut().filter(|assessment|matches!(assessment.measure,semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure::CuringCompoundSpray{..})).and_then(|assessment|{
        if !spray_ready {assessment.preview.state=semio_s_artifact_process_process3d_panels::preview::PreviewState::Blocked;return None;}
        let scene=semio_s_artifact_process_process3d_model::snapshot::process_working_scene_from_snapshot(snapshot);let input=semio_s_artifact_process_process3d_kit::piece_actions::placement_input(snapshot,selected_ids);let producer=semio_s_artifact_process_process3d_model::snapshot::piece_producer(&input).and_then(|(id,_)|snapshot.step_payloads.iter().position(|step|step.id==id)).map_or(0,|i|i+1);let cursor=config.resolved_up_to.unwrap_or(scene.steps.len()).min(scene.steps.len()).max(producer);
        let mut measure=assessment.measure.clone();let semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure::CuringCompoundSpray{surface_ready,..}=&mut measure else{return None};*surface_ready=true;
        match semio_s_artifact_process_process3d_inferences::curing_compound_placement_at(&scene,cursor,&input,measure,position?) {Ok((measure,plan))=>{assessment.preview=semio_s_artifact_process_process3d_panels::preview::assess(&assessment.capability,Some(&semio_s_artifact_process_process3d_inferences::curing_compound_rule_context(&plan)));assessment.measure=measure;Some(placement::curing_compound_ghost_json(&plan,assessment.preview.state.slug()))},Err(_)=>{assessment.preview.state=semio_s_artifact_process_process3d_panels::preview::PreviewState::Blocked;None}}
    });
`;
 s=s.slice(0,start)+clone+s.slice(start);return once(s,".or(grinder_ghost)",".or(spray_ghost).or(grinder_ghost)");
});
for(const [p,,a] of edits){let r=Bun.spawnSync(["/Users/ueli/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustfmt","--edition","2024","--config","skip_children=true","--emit","stdout"],{stdin:Buffer.from(a),stdout:"ignore",stderr:"pipe"});assert.equal(r.exitCode,0,p+" "+r.stderr.toString())}assert(!Bun.argv.includes("--apply"));export const plannedEdits=edits;console.log("Curing readiness binding, revocation, retained pointer and metered spray preview staged.");
