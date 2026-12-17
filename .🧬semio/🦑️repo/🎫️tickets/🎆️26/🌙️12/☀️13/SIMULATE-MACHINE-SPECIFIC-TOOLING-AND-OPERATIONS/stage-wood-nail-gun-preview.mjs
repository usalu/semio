import assert from "node:assert/strict";import {preview} from "./stage-wood-nail-gun-preview-helper.mjs";
const root="✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/",out=[];
const once=(s,a,b)=>{assert.equal(s.split(a).length,2,a);return s.replace(a,b)};
async function edit(part,f){const p=root+part;const s=globalThis.woodNailGunPrefix?.get(p)??await Bun.file(p).text();out.push([p,s,f(s)])}
await edit("🎭️modes/✏️edit/🪟️windows/🪚️workpiece/👆️placement/🦀️.rs",s=>once(s,'#[path = "🪚️circular-preview/🦀️.rs"]',preview+'\n#[path = "🪚️circular-preview/🦀️.rs"]'));
await edit("🎭️modes/✏️edit/🪟️windows/🪚️workpiece/🦀️.rs",s=>{
 const call=s.split("\n").find(line=>line.includes("granularity, position, chosen,")&&line.includes(", locale)"));assert(call);s=once(s,call,call.replace(", locale)",", None, locale)"));
 s=once(s,"screw_gun_fixture: Option<&[[[f64;3];2];2]>, locale: semio_plugin::Locale)","screw_gun_fixture: Option<&[[[f64;3];2];2]>, nail_fixture: Option<(&str,&[[[f64;3];2];2])>, locale: semio_plugin::Locale)");
 const a="    let screw_gun_ghost=assessment.as_mut().filter(";
 const block=`
    let nail_gun_ghost=assessment.as_mut().filter(|a|matches!(a.measure,semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure::NailGunContact { .. })).and_then(|assessment| {
        let Some((backing,fixture))=nail_fixture else {assessment.preview.state=semio_s_artifact_process_process3d_panels::preview::PreviewState::Blocked;return None};
        if selected_ids.len()!=1 {assessment.preview.state=semio_s_artifact_process_process3d_panels::preview::PreviewState::Blocked;return None}
        let mut measure=assessment.measure.clone();
        let semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure::NailGunContact {backing_input,table_min,table_max,clamp_min,clamp_max,contact_depressed,trigger_intent,..}=&mut measure else{return None};
        *backing_input=backing.into();*table_min=fixture[0][0];*table_max=fixture[0][1];*clamp_min=fixture[1][0];*clamp_max=fixture[1][1];*contact_depressed=true;*trigger_intent=true;
        let scene=semio_s_artifact_process_process3d_model::snapshot::process_working_scene_from_snapshot(snapshot);
        let input=semio_s_artifact_process_process3d_kit::piece_actions::placement_input(snapshot,selected_ids);
        let producer=semio_s_artifact_process_process3d_model::snapshot::piece_producer(&input).and_then(|(id,_)|scene.steps.iter().position(|step|step.id==id)).map_or(0,|i|i+1);
        let cursor=config.resolved_up_to.unwrap_or(scene.steps.len()).min(scene.steps.len()).max(producer);
        match semio_s_artifact_process_process3d_inferences::nail_gun_placement_at(&scene,cursor,&input,measure,position?) {
            Ok((measure,plan))=>{let ghost=placement::nail_gun_ghost_json(&plan,&measure,assessment.preview.state.slug());assessment.measure=measure;Some(ghost)}
            Err(_)=>{assessment.preview.state=semio_s_artifact_process_process3d_panels::preview::PreviewState::Blocked;None}
        }
    });
`;
 s=once(s,a,block+a);s=once(s,".or(screw_gun_ghost).or(grinder_ghost)",".or(nail_gun_ghost).or(screw_gun_ghost).or(grinder_ghost)");
 const z="    let Some(mut message) = active_tool else { return Ok(surface); };";
 return once(s,z,z+'\n    if active_capability.is_some_and(|(_,capability)|matches!(capability.recipe,semio_s_artifact_process_process3d_model::snapshot::MeasureRecipe::NailGunContact { .. })) { message.push_str(if labels.is_de(){" · Unterlage, Auflagen und Auslösung bestätigen"}else{" · confirm backing, fixtures and trigger"}); }');
});
await edit("🪟️editor-impl/🦀️.rs",s=>once(s,"hover.screw_gun_fixture_for(selected_ids,doc,config.resolved_up_to), view_state.locale","hover.screw_gun_fixture_for(selected_ids,doc,config.resolved_up_to), hover.nail_fixture_for(selected_ids,doc,config.resolved_up_to), view_state.locale"));
export const plannedEdits=out;assert(!Bun.argv.includes("--apply"));console.log("Nail tool, fixtures and pointed fastener ghost staged.");
