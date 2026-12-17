import assert from "node:assert/strict";
const root="✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/",edits=[],pairs=["bed","fence","clamp","railA","railB"],snake=s=>s.replace(/[A-Z]/g,c=>"_"+c.toLowerCase());
const once=(s,a,b)=>{assert(a);assert.equal(s.split(a).length,2,a);return s.replace(a,()=>b)};
async function edit(part,fn){let p=root+part,b=globalThis.dovetailRouterPrefix?.get(p)??await Bun.file(p).text();edits.push([p,b,fn(b)])}
await edit("🎭️modes/✏️edit/🪟️windows/🪚️workpiece/🦀️.rs",s=>{
 const call=s.split("\n").find(x=>x.includes("granularity, position, chosen,")&&x.includes(", locale)"));s=once(s,call,call.replace(", locale)",", None, locale)"));
 const sig=s.split("\n").find(x=>x.startsWith("pub fn render_with_route_placement("));s=once(s,sig,sig.replace(", locale: semio_plugin::Locale)",", dovetail_fixture: Option<(&[[[f64;3];2];5],f64,f64,f64,f64)>, locale: semio_plugin::Locale)"));
 let pattern=pairs.flatMap(n=>[snake(n)+"_min",snake(n)+"_max"]).join(",");
 let assignments=pairs.map((n,i)=>"(*"+snake(n)+"_min,*"+snake(n)+"_max)=(fixture["+i+"][0],fixture["+i+"][1]);").join("");
 const block=`
    let dovetail_ghost=assessment.as_mut().filter(|a|matches!(a.measure,semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure::DovetailRouterSocket{..})).and_then(|assessment|{
       let Some((fixture,authored_feed,entry,lift,bottom))=dovetail_fixture else{assessment.preview.state=semio_s_artifact_process_process3d_panels::preview::PreviewState::Blocked;return None};
       if selected_ids.len()!=1{assessment.preview.state=semio_s_artifact_process_process3d_panels::preview::PreviewState::Blocked;return None}
       let mut measure=assessment.measure.clone();
       let semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure::DovetailRouterSocket{route_length,entry_offset,lift_offset,body_bottom,clamped,jig_registered,exit_retraced,${pattern},..}=&mut measure else{return None};(*route_length,*entry_offset,*lift_offset,*body_bottom,*clamped,*jig_registered,*exit_retraced)=(authored_feed,entry,lift,bottom,true,true,true);${assignments}
       let scene=semio_s_artifact_process_process3d_model::snapshot::process_working_scene_from_snapshot(snapshot);
       let input=semio_s_artifact_process_process3d_kit::piece_actions::placement_input(snapshot,selected_ids);
       let producer=semio_s_artifact_process_process3d_model::snapshot::piece_producer(&input).and_then(|(id,_)|scene.steps.iter().position(|step|step.id==id)).map_or(0,|i|i+1);
       let cursor=config.resolved_up_to.unwrap_or(scene.steps.len()).min(scene.steps.len()).max(producer);
       match semio_s_artifact_process_process3d_inferences::dovetail_placement_at(&scene,cursor,&input,measure,position?){
        Ok((measure,plan))=>{assessment.preview=semio_s_artifact_process_process3d_panels::preview::assess(&assessment.capability,Some(&semio_s_artifact_process_process3d_inferences::dovetail_rule_context(&plan)));let ghost=placement::dovetail_ghost_json(&plan,&measure,fixture,assessment.preview.state.slug())?;assessment.measure=measure;Some(ghost)},
        Err(_)=>{assessment.preview.state=semio_s_artifact_process_process3d_panels::preview::PreviewState::Blocked;None}
       }
    });
`;
 s=once(s,"    let screw_gun_ghost=assessment.as_mut().filter(",block+"    let screw_gun_ghost=assessment.as_mut().filter(");
 s=once(s,".or(screw_gun_ghost)",".or(dovetail_ghost).or(screw_gun_ghost)");
 const z="    let Some(mut message) = active_tool else { return Ok(surface); };";
 return once(s,z,z+'\n    if active_capability.is_some_and(|(_,capability)|matches!(capability.recipe,semio_s_artifact_process_process3d_model::snapshot::MeasureRecipe::DovetailRouterSocket { .. })) { message.push_str(if labels.is_de(){" · Holzoberseite und Vorrichtung wählen"}else{" · select timber top and fixture"}); }');
});
export const plannedEdits=edits;console.log("Dovetail tapered cutter and guide preview staged.");
