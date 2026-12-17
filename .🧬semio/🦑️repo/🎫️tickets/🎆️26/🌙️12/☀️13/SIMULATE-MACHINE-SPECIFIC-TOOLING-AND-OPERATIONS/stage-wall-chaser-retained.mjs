import assert from "node:assert/strict";const root="✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/",edits=[],once=(s,a,b)=>{assert.equal(s.split(a).length,2,a);return s.replace(a,b)};
async function edit(part,fn){let path=root+part,before=globalThis.wallChaserPrefix?.get(path)??await Bun.file(path).text(),after=fn(before);assert.notEqual(before,after);edits.push([path,before,after]);}
const pm="ProcessMeasure::WallChaserTwinKerf { .. }",mr="MeasureRecipe::WallChaserTwinKerf { .. }";
await edit("🎮️commands/🌍️world/🦀️.rs",s=>{
 s=once(s,"| ProcessMeasure::BiscuitJoinerSlot { .. } | ProcessMeasure::ForstnerBore",`| ${pm} | ProcessMeasure::BiscuitJoinerSlot { .. } | ProcessMeasure::ForstnerBore`);
 let anchor="            if matches!(step.measure, ProcessMeasure::BiscuitJoinerSlot { .. }) {";
 return once(s,anchor,`            if matches!(step.measure, ${pm}) {
                use semio_s_artifact_process_process3d_inferences::{blocks,evaluate_capability,find_capability,parameter_range_outcomes,wall_chaser_placement_at,wall_chaser_rule_context};
                let (measure,plan)=wall_chaser_placement_at(&scene,cursor,&step.input,step.measure,payload.position).ok()?;
                let origin=step.origin.as_ref()?;let (_,capability)=find_capability(&fixture.workshop,&origin.machine_id,&origin.capability_id)?;
                let mut outcomes=parameter_range_outcomes(capability);outcomes.extend(evaluate_capability(capability,&wall_chaser_rule_context(&plan)));
                step.measure=measure;return (!blocks(&outcomes)).then_some(step);
            }
`+anchor);
});
await edit("📌️panels/🛍️catalogue/🦀️.rs",s=>{s=once(s,"    let biscuit = matches!",`    let wall_chaser = matches!(&capability.recipe,${mr});\n    let biscuit = matches!`);s=once(s,"let geometry_checked = ","let geometry_checked = wall_chaser || ");return once(s,"    if biscuit { summary",`    if wall_chaser { summary = format!("{} · {summary}",labels.wall_chaser_pick.as_str()); }\n    if biscuit { summary`)});
await edit("🎭️modes/✏️edit/🪟️windows/🪚️workpiece/👆️placement/🦀️.rs",s=>{
 s=s.replaceAll("| ProcessMeasure::BiscuitJoinerSlot { .. } | ProcessMeasure::ForstnerBore",`| ${pm} | ProcessMeasure::BiscuitJoinerSlot { .. } | ProcessMeasure::ForstnerBore`);
 s=once(s,"| MeasureRecipe::BiscuitJoinerSlot { .. }",`| ${mr} | MeasureRecipe::BiscuitJoinerSlot { .. }`);
 s=once(s,"        ProcessMeasure::BiscuitJoinerSlot { radius,thickness,depth,.. } =>",`        ProcessMeasure::WallChaserTwinKerf { radius,kerf,depth,.. } => (*radius > *depth).then_some([*radius,*kerf,*depth]),\n        ProcessMeasure::BiscuitJoinerSlot { radius,thickness,depth,.. } =>`);

 const a="/// 🌙️ Shows both wheel limits, the admitted crescent chord, the fence and the drive guard.";
 return once(s,a,`/// 🧱️ Shows both disc rims at both feed endpoints and the conservative housing sweeps.
pub fn wall_chaser_ghost_json(plan:&semio_s_artifact_process_process3d_inferences::wall_chaser::ChaserPlan,length:f64,radius:f64,kerf:f64,state:&str)->String {
 let point=|p:[f64;3]|DslValue::Array(p.into_iter().map(DslValue::float).collect());let mut segments=Vec::new();
 for [x,y,z] in plan.wheel_centers {for end in [0.0,length] {for face in [-kerf*0.5,kerf*0.5] {let ring=|i:u32|{let a=std::f64::consts::TAU*f64::from(i)/24.0;[x+end+radius*a.cos(),y+face,z+radius*a.sin()]};segments.extend((0..24).map(|i|("chaserDisc",ring(i),ring(i+1))));}}}
 let edges=[(0,1),(0,2),(0,4),(1,3),(1,5),(2,3),(2,6),(3,7),(4,5),(4,6),(5,7),(6,7)];
 for (role,[min,max]) in [("chaserShoeSweep",plan.shoes[0]),("chaserShoeSweep",plan.shoes[1]),("chaserGuardSweep",plan.guard),("chaserMotorSweep",plan.motor),("chaserDustSweep",plan.dust)] {let corner=|at:usize|std::array::from_fn(|axis|if at&(1<<axis)==0{min[axis]}else{max[axis]});segments.extend(edges.map(|(a,b)|(role,corner(a),corner(b))));}
 let objects=segments.into_iter().map(|(role,from,to)|DslValue::object([("kind".into(),DslValue::String("segment".into())),("role".into(),DslValue::String(role.into())),("state".into(),DslValue::String(state.into())),("from".into(),point(from)),("to".into(),point(to))])).collect();semio_framework_pack_json::to_json_string(&DslValue::Array(objects))
}
`+a);
});
await edit("🎭️modes/✏️edit/🪟️windows/🪚️workpiece/🦀️.rs",s=>{
 const a="    let biscuit_ghost = assessment.as_mut()";let start=s.indexOf(a),end=s.indexOf("    let forstner_ghost =",start);assert(start>=0&&end>start);
 let branch=s.slice(start,end).replaceAll("biscuit_ghost","wall_chaser_ghost").replaceAll("BiscuitJoinerSlot","WallChaserTwinKerf").replaceAll("biscuit_joiner_plan_at(&scene,cursor,&input,&assessment.measure)","wall_chaser_placement_at(&scene,cursor,&input,assessment.measure.clone(),position?)").replace("Ok(plan) => {","Ok((measure,plan)) => {\n                assessment.measure=measure;").replaceAll("biscuit_joiner_rule_context","wall_chaser_rule_context").replace("placement::biscuit_joiner_ghost_json(&plan, assessment.preview.state.slug())","{let semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure::WallChaserTwinKerf {length,radius,kerf,..}=&assessment.measure else {unreachable!()};placement::wall_chaser_ghost_json(&plan,*length,*radius,*kerf,assessment.preview.state.slug())}").replaceAll("biscuit-joiner-clearance","wall-chaser-clearance").replace("Choose the timber edge at the blade height.","Choose an unobstructed concrete top-face datum.").replace("Die Holzkante auf Blatthöhe wählen.","Einen freien Bezugspunkt auf der Betonoberseite wählen.");
 s=s.slice(0,start)+branch+s.slice(start);return once(s,".or(biscuit_ghost)",".or(wall_chaser_ghost).or(biscuit_ghost)");
});
for(const [p,,a] of edits){let r=Bun.spawnSync(["/Users/ueli/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustfmt","--edition","2024","--config","skip_children=true","--emit","stdout"],{stdin:Buffer.from(a),stdout:"ignore",stderr:"pipe"});assert.equal(r.exitCode,0,p+" "+r.stderr.toString())}assert(!Bun.argv.includes("--apply"));export const plannedEdits=edits;console.log("Wall chaser retained pointer, installed guidance and physical sweep preview staged.");
