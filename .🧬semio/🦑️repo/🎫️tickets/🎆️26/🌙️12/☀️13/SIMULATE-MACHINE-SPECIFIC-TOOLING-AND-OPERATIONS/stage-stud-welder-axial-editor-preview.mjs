import assert from "node:assert/strict";import {ghost} from "./stage-stud-welder-axial-ghost.mjs";
const root="✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/",out=[];
const once=(s,a,b)=>{assert(a);assert.equal(s.split(a).length,2,a);return s.replace(a,b)};
async function edit(part,f){const p=root+part;const s=globalThis.studWelderPrefix?.get(p)??await Bun.file(p).text();out.push([p,s,f(s)])}
await edit("🎭️modes/✏️edit/🪟️windows/🪚️workpiece/👆️placement/🦀️.rs",s=>once(s,'#[path = "🪚️circular-preview/🦀️.rs"]',ghost+'\n#[path = "🪚️circular-preview/🦀️.rs"]'));
await edit("🎭️modes/✏️edit/🪟️windows/🪚️workpiece/🦀️.rs",s=>{
 const call=s.split("\n").find(x=>x.includes("granularity, position, chosen,")&&x.includes(", locale)"));s=once(s,call,call.replace(", locale)",", None, locale)"));
 const sig=s.split("\n").find(x=>x.startsWith("pub fn render_with_route_placement("));s=once(s,sig,sig.replace(", locale: semio_plugin::Locale)",", stud_fixture: Option<&[[[f64;3];2];2]>, locale: semio_plugin::Locale)"));
 const block=`
    let stud_ghost=assessment.as_mut().filter(|a|matches!(a.measure,semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure::StudWelderAxial{..})).and_then(|assessment|{
       let Some(fixture)=stud_fixture else{assessment.preview.state=semio_s_artifact_process_process3d_panels::preview::PreviewState::Blocked;return None};
       if selected_ids.len()!=1{assessment.preview.state=semio_s_artifact_process_process3d_panels::preview::PreviewState::Blocked;return None}
       let mut measure=assessment.measure.clone();
       let semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure::StudWelderAxial{table_min,table_max,clamp_min,clamp_max,contact_confirmed,clean_surface_confirmed,clamp_confirmed,..}=&mut measure else{return None};
       (*table_min,*table_max,*clamp_min,*clamp_max,*contact_confirmed,*clean_surface_confirmed,*clamp_confirmed)=(fixture[0][0],fixture[0][1],fixture[1][0],fixture[1][1],true,true,true);
       let scene=semio_s_artifact_process_process3d_model::snapshot::process_working_scene_from_snapshot(snapshot);
       let input=semio_s_artifact_process_process3d_kit::piece_actions::placement_input(snapshot,selected_ids);
       let producer=semio_s_artifact_process_process3d_model::snapshot::piece_producer(&input).and_then(|(id,_)|scene.steps.iter().position(|step|step.id==id)).map_or(0,|i|i+1);
       let cursor=config.resolved_up_to.unwrap_or(scene.steps.len()).min(scene.steps.len()).max(producer);
       match semio_s_artifact_process_process3d_inferences::stud_welder_placement_at(&scene,cursor,&input,measure,position?){
        Ok((measure,plan))=>{assessment.preview=semio_s_artifact_process_process3d_panels::preview::assess(&assessment.capability,Some(&semio_s_artifact_process_process3d_inferences::stud_welder_rule_context(&plan)));let ghost=placement::stud_welder_ghost_json(&plan,&measure,assessment.preview.state.slug(),3);assessment.measure=measure;Some(ghost)},
        Err(_)=>{assessment.preview.state=semio_s_artifact_process_process3d_panels::preview::PreviewState::Blocked;None}
       }
    });
`;
 s=once(s,"    let screw_gun_ghost=assessment.as_mut().filter(",block+"    let screw_gun_ghost=assessment.as_mut().filter(");
 s=once(s,".or(screw_gun_ghost)",".or(stud_ghost).or(screw_gun_ghost)");
 const z="    let Some(mut message) = active_tool else { return Ok(surface); };";
 return once(s,z,z+'\n    if active_capability.is_some_and(|(_,capability)|matches!(capability.recipe,semio_s_artifact_process_process3d_model::snapshot::MeasureRecipe::StudWelderAxial { .. })) { message.push_str(if labels.is_de(){" · Kontakt, Oberfläche und Spannung bestätigen"}else{" · confirm contact, surface and clamp"}); }');
});
export const plannedEdits=out;assert(!Bun.argv.includes("--apply"));console.log("Stud Welder lifecycle, fixture and fusion witness preview staged.");
