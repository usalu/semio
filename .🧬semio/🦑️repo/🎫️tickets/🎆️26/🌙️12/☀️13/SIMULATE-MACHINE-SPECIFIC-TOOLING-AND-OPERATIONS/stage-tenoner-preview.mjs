import assert from "node:assert/strict";
const root="✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/",edits=[],pairs=["bed","fence","clamp","guard","headOne","headTwo","headThree","headFour"],snake=s=>s.replace(/[A-Z]/g,c=>"_"+c.toLowerCase());
const once=(s,a,b)=>{assert(a);assert.equal(s.split(a).length,2,a);return s.replace(a,()=>b)};
async function edit(part,fn){let p=root+part,b=globalThis.tenonerCenteredPrefix?.get(p)??await Bun.file(p).text();edits.push([p,b,fn(b)])}
const ghost=`
/// 🪚️ Draws the four authored cutter envelopes, guard and centered retained end.
pub fn tenoner_ghost_json(plan:&semio_s_artifact_process_process3d_inferences::tenoner::Plan,fixture:&[[[f64;3];2];8],state:&str)->String{
 let mut objects=Vec::new();let point=|p:[f64;3]|DslValue::Array(p.into_iter().map(DslValue::float).collect());
 let mut segment=|role:&str,a:[f64;3],b:[f64;3]|objects.push(DslValue::object([("kind".into(),DslValue::String("segment".into())),("role".into(),DslValue::String(role.into())),("state".into(),DslValue::String(state.into())),("from".into(),point(a)),("to".into(),point(b))]));
 for (role,bounds) in [("virtual-bed",fixture[0]),("virtual-fence",fixture[1]),("virtual-clamp",fixture[2]),("guard",fixture[3]),("cutter-head-1",fixture[4]),("cutter-head-2",fixture[5]),("cutter-head-3",fixture[6]),("cutter-head-4",fixture[7]),("retained-tenon",plan.core)] {
  for axis in 0..3{for a in 0..2{for b in 0..2{let mut from=bounds[0];let mut to=bounds[0];from[(axis+1)%3]=bounds[a][(axis+1)%3];from[(axis+2)%3]=bounds[b][(axis+2)%3];to[(axis+1)%3]=from[(axis+1)%3];to[(axis+2)%3]=from[(axis+2)%3];to[axis]=bounds[1][axis];segment(role,from,to);}}}
 }
 semio_framework_pack_json::to_json_string(&DslValue::Array(objects))
}
`;
await edit("🎭️modes/✏️edit/🪟️windows/🪚️workpiece/👆️placement/🦀️.rs",s=>once(s,'#[path = "🪚️circular-preview/🦀️.rs"]',ghost+'\n#[path = "🪚️circular-preview/🦀️.rs"]'));
await edit("🎭️modes/✏️edit/🪟️windows/🪚️workpiece/🦀️.rs",s=>{
 const call=s.split("\n").find(x=>x.includes("granularity, position, chosen,")&&x.includes(", locale)"));s=once(s,call,call.replace(", locale)",", None, locale)"));
 const sig=s.split("\n").find(x=>x.startsWith("pub fn render_with_route_placement("));s=once(s,sig,sig.replace(", locale: semio_plugin::Locale)",", tenoner_fixture: Option<(&[[[f64;3];2];8],f64)>, locale: semio_plugin::Locale)"));
 let pattern=pairs.flatMap(n=>[snake(n)+"_min",snake(n)+"_max"]).join(",");
 let assignments=pairs.map((n,i)=>"(*"+snake(n)+"_min,*"+snake(n)+"_max)=(fixture["+i+"][0],fixture["+i+"][1]);").join("");
 const block=`
    let tenoner_ghost=assessment.as_mut().filter(|a|matches!(a.measure,semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure::TenonerCentered{..})).and_then(|assessment|{
       let Some((fixture,authored_feed))=tenoner_fixture else{assessment.preview.state=semio_s_artifact_process_process3d_panels::preview::PreviewState::Blocked;return None};
       if selected_ids.len()!=1{assessment.preview.state=semio_s_artifact_process_process3d_panels::preview::PreviewState::Blocked;return None}
       let mut measure=assessment.measure.clone();
       let semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure::TenonerCentered{feed,${pattern},..}=&mut measure else{return None};*feed=authored_feed;${assignments}
       let scene=semio_s_artifact_process_process3d_model::snapshot::process_working_scene_from_snapshot(snapshot);
       let input=semio_s_artifact_process_process3d_kit::piece_actions::placement_input(snapshot,selected_ids);
       let producer=semio_s_artifact_process_process3d_model::snapshot::piece_producer(&input).and_then(|(id,_)|scene.steps.iter().position(|step|step.id==id)).map_or(0,|i|i+1);
       let cursor=config.resolved_up_to.unwrap_or(scene.steps.len()).min(scene.steps.len()).max(producer);
       match semio_s_artifact_process_process3d_inferences::tenoner_placement_at(&scene,cursor,&input,measure,position?){
        Ok((measure,plan))=>{assessment.preview=semio_s_artifact_process_process3d_panels::preview::assess(&assessment.capability,Some(&semio_s_artifact_process_process3d_inferences::tenoner_rule_context(&plan)));let ghost=placement::tenoner_ghost_json(&plan,fixture,assessment.preview.state.slug());assessment.measure=measure;Some(ghost)},
        Err(_)=>{assessment.preview.state=semio_s_artifact_process_process3d_panels::preview::PreviewState::Blocked;None}
       }
    });
`;
 s=once(s,"    let screw_gun_ghost=assessment.as_mut().filter(",block+"    let screw_gun_ghost=assessment.as_mut().filter(");
 s=once(s,".or(screw_gun_ghost)",".or(tenoner_ghost).or(screw_gun_ghost)");
 const z="    let Some(mut message) = active_tool else { return Ok(surface); };";
 return once(s,z,z+'\n    if active_capability.is_some_and(|(_,capability)|matches!(capability.recipe,semio_s_artifact_process_process3d_model::snapshot::MeasureRecipe::TenonerCentered { .. })) { message.push_str(if labels.is_de(){" · Holzende und Vorrichtung wählen"}else{" · select timber end and fixture"}); }');
});
export const plannedEdits=edits;console.log("Tenoner four-head and guard preview staged.");
