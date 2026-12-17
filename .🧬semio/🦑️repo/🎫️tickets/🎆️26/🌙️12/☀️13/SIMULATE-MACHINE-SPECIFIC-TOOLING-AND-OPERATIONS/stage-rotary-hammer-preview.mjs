import assert from "node:assert/strict";
const root="✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/",out=[];
const once=(s,a,b)=>{assert(a);assert.equal(s.split(a).length,2,a);return s.replace(a,b)};
async function edit(part,f){const p=root+part;const s=globalThis.rotaryHammerPrefix?.get(p)??await Bun.file(p).text();out.push([p,s,f(s)])}
await edit("🎭️modes/✏️edit/🪟️windows/🪚️workpiece/👆️placement/🦀️.rs",s=>{
 const helper=`
/// 🧱️ Draws the depth-stopped bore and conservative percussion-tool and fixture envelopes.
pub fn rotary_hammer_ghost_json(plan:&semio_s_artifact_process_process3d_inferences::rotary_hammer::Plan,measure:&ProcessMeasure,state:&str)->String{
 let ProcessMeasure::RotaryHammerAnchorBore{datum,radius,tip_length,table_min,table_max,clamp_min,clamp_max,..}=measure else{return "[]".into()};
 let mut objects=Vec::new();let point=|p:[f64;3]|DslValue::Array(p.into_iter().map(DslValue::float).collect());
 let mut segment=|role:&str,a:[f64;3],b:[f64;3]|objects.push(DslValue::object([("kind".into(),DslValue::String("segment".into())),("role".into(),DslValue::String(role.into())),("state".into(),DslValue::String(state.into())),("from".into(),point(a)),("to".into(),point(b))]));
 let circle=|z:f64,a:f64|[datum[0]+radius*a.cos(),datum[1]+radius*a.sin(),z];let shoulder=plan.tip+tip_length;
 for z in [datum[2],shoulder]{for i in 0..32{let a=std::f64::consts::TAU*(i as f64)/32.0;let b=std::f64::consts::TAU*((i+1) as f64)/32.0;segment("bore",circle(z,a),circle(z,b));}}
 for a in [0.0,std::f64::consts::FRAC_PI_2,std::f64::consts::PI,std::f64::consts::PI*1.5]{segment("bore",circle(datum[2],a),circle(shoulder,a));segment("bit-tip",circle(shoulder,a),[datum[0],datum[1],plan.tip]);}
 for(role,bounds) in [("bit-sweep",plan.envelopes[0]),("collar-sweep",plan.envelopes[1]),("guard-sweep",plan.envelopes[2]),("body-sweep",plan.envelopes[3]),("virtual-table",[*table_min,*table_max]),("virtual-clamp",[*clamp_min,*clamp_max])] {for axis in 0..3{for a in 0..2{for b in 0..2{let mut from=bounds[0];let mut to=bounds[0];from[(axis+1)%3]=bounds[a][(axis+1)%3];from[(axis+2)%3]=bounds[b][(axis+2)%3];to[(axis+1)%3]=from[(axis+1)%3];to[(axis+2)%3]=from[(axis+2)%3];to[axis]=bounds[1][axis];segment(role,from,to);}}}}
 semio_framework_pack_json::to_json_string(&DslValue::Array(objects))
}
`;
 return once(s,'#[path = "🪚️circular-preview/🦀️.rs"]',helper+'\n#[path = "🪚️circular-preview/🦀️.rs"]');
});
await edit("🎭️modes/✏️edit/🪟️windows/🪚️workpiece/🦀️.rs",s=>{
 const call=s.split("\n").find(x=>x.includes("granularity, position, chosen,")&&x.includes(", locale)"));s=once(s,call,call.replace(", locale)",", None, locale)"));
 const sig=s.split("\n").find(x=>x.startsWith("pub fn render_with_route_placement("));s=once(s,sig,sig.replace(", locale: semio_plugin::Locale)",", rotary_fixture: Option<&[[[f64;3];2];2]>, locale: semio_plugin::Locale)"));
 const block=`
    let rotary_ghost=assessment.as_mut().filter(|a|matches!(a.measure,semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure::RotaryHammerAnchorBore{..})).and_then(|assessment|{
       let Some(fixture)=rotary_fixture else{assessment.preview.state=semio_s_artifact_process_process3d_panels::preview::PreviewState::Blocked;return None};
       if selected_ids.len()!=1{assessment.preview.state=semio_s_artifact_process_process3d_panels::preview::PreviewState::Blocked;return None}
       let mut measure=assessment.measure.clone();
       let semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure::RotaryHammerAnchorBore{table_min,table_max,clamp_min,clamp_max,dust_extraction_confirmed,..}=&mut measure else{return None};
       (*table_min,*table_max,*clamp_min,*clamp_max,*dust_extraction_confirmed)=(fixture[0][0],fixture[0][1],fixture[1][0],fixture[1][1],true);
       let scene=semio_s_artifact_process_process3d_model::snapshot::process_working_scene_from_snapshot(snapshot);
       let input=semio_s_artifact_process_process3d_kit::piece_actions::placement_input(snapshot,selected_ids);
       let producer=semio_s_artifact_process_process3d_model::snapshot::piece_producer(&input).and_then(|(id,_)|scene.steps.iter().position(|step|step.id==id)).map_or(0,|i|i+1);
       let cursor=config.resolved_up_to.unwrap_or(scene.steps.len()).min(scene.steps.len()).max(producer);
       match semio_s_artifact_process_process3d_inferences::rotary_hammer_placement_at(&scene,cursor,&input,measure,position?){
        Ok((measure,plan))=>{assessment.preview=semio_s_artifact_process_process3d_panels::preview::assess(&assessment.capability,Some(&semio_s_artifact_process_process3d_inferences::rotary_hammer_rule_context(&plan)));let ghost=placement::rotary_hammer_ghost_json(&plan,&measure,assessment.preview.state.slug());assessment.measure=measure;Some(ghost)},
        Err(_)=>{assessment.preview.state=semio_s_artifact_process_process3d_panels::preview::PreviewState::Blocked;None}
       }
    });
`;
 s=once(s,"    let screw_gun_ghost=assessment.as_mut().filter(",block+"    let screw_gun_ghost=assessment.as_mut().filter(");
 s=once(s,".or(screw_gun_ghost).or(grinder_ghost)",".or(rotary_ghost).or(screw_gun_ghost).or(grinder_ghost)");
 const z="    let Some(mut message) = active_tool else { return Ok(surface); };";
 return once(s,z,z+'\n    if active_capability.is_some_and(|(_,capability)|matches!(capability.recipe,semio_s_artifact_process_process3d_model::snapshot::MeasureRecipe::RotaryHammerAnchorBore { .. })) { message.push_str(if labels.is_de(){" · Aufspannung und Staubabsaugung bestätigen"}else{" · confirm fixture and dust extraction"}); }');
});
export const plannedEdits=out;assert(!Bun.argv.includes("--apply"));console.log("Rotary Hammer physical preview staged.");
