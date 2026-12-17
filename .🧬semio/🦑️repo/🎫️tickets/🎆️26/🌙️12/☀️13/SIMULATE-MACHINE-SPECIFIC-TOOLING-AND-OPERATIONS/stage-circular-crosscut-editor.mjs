import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
const root="✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/";
export const plannedEdits=[];
const once=(s,a,b)=>{assert(a);assert.equal(s.split(a).length,2,"anchor: "+a);return s.replace(a,b)};
async function edit(part,fn){const file=root+part,before=await readFile(file,"utf8"),after=fn(before);assert.notEqual(before,after);plannedEdits.push([file,before,after]);}
const helperPath=root+"🎭️modes/✏️edit/🪟️windows/🪚️workpiece/👆️placement/🪚️circular-preview/🦀️.rs";assert(!(await Bun.file(helperPath).exists()));
let helper=await readFile(import.meta.dir+"/circular-crosscut-preview.rs","utf8");
helper=once(helper,"use super::{CircularPlan, CircularTool};","use semio_s_artifact_process_process3d_inferences::circular::{CircularPlan, CircularTool};");plannedEdits.push([helperPath,null,helper]);
await edit("🎮️commands/🪜️step/🦀️.rs",t=>{
 const a='        let cold_saw = matches!(&capability.recipe,semio_s_artifact_process_process3d_model::snapshot::MeasureRecipe::ColdSawCrosscut { .. });';
 t=once(t,a,a+'\n        let circular = matches!(&capability.recipe,semio_s_artifact_process_process3d_model::snapshot::MeasureRecipe::CircularCrosscut { .. });\n        if circular && payload.position.is_none() {return Err(Fault::new(semio_plugin::FaultOrigin::App,semio_plugin::FaultCode::new("process3d.circular-crosscut.station-required"),ctx.labels().circular_pick.as_str().to_owned()));}');
 t=once(t,'if !twist && !dado && !horizontal_band && !chain && !wire && !cold_saw && !rip && !matches!', 'if !twist && !dado && !horizontal_band && !chain && !wire && !cold_saw && !rip && !circular && !matches!');
 const pos='        if chain {\n            let scene=semio_s_artifact_process_process3d_model::snapshot::process_working_scene_from_snapshot(fixture);';
 const branch=`        if circular {
            let scene=semio_s_artifact_process_process3d_model::snapshot::process_working_scene_from_snapshot(fixture);
            let cursor=insert_step_index(fixture,&step,cfg.snapshot.resolved_up_to);
            let position=payload.position.expect("circular crosscut requires a station");
            let (measure,plan)=semio_s_artifact_process_process3d_inferences::circular_crosscut_placement_at(&scene,cursor,&step.input,step.measure,position)
                .map_err(|error|Fault::new(semio_plugin::FaultOrigin::App,semio_plugin::FaultCode::new("process3d.circular-crosscut.invalid"),error.to_string()))?;
            let context=semio_s_artifact_process_process3d_inferences::circular_crosscut_rule_context(&plan);
            let mut outcomes=parameter_range_outcomes(&capability);outcomes.extend(evaluate_capability(&capability,&context));
            if blocks(&outcomes) {
                outcomes.retain(|outcome|outcome.severity==RuleSeverity::Error);
                return Err(Fault::new(semio_plugin::FaultOrigin::App,semio_plugin::FaultCode::new("process3d.circular-crosscut.stock-limit"),outcome_reason(&outcomes,locale)));
            }
            step.measure=measure;
        }
`;
 t=once(t,pos,branch+pos);
 t=once(t,' | ProcessMeasure::TableRip { .. } => None,',' | ProcessMeasure::TableRip { .. } | ProcessMeasure::CircularCrosscut { .. } => None,');
 const refusal='        if copied.iter().any(|step| matches!(step.measure, ProcessMeasure::ColdSawCrosscut { .. })) { return Err(ClipboardError::ParseFailed("Cold saw crosscuts must be authored on the selected steel stock".into())); }';
 return once(t,refusal,refusal+'\n        if copied.iter().any(|step| matches!(step.measure, ProcessMeasure::CircularCrosscut { .. })) { return Err(ClipboardError::ParseFailed("Circular crosscuts must be authored on the selected timber".into())); }');
});
await edit("🎮️commands/🌍️world/🦀️.rs",t=>{
 t=once(t,' | ProcessMeasure::TableRip { .. }) { return Some(step); }',' | ProcessMeasure::TableRip { .. } | ProcessMeasure::CircularCrosscut { .. }) { return Some(step); }');
 const pos='            if matches!(step.measure, ProcessMeasure::ChainBarCrosscut { .. }) {';
 const branch=`            if matches!(step.measure, ProcessMeasure::CircularCrosscut { .. }) {
                use semio_s_artifact_process_process3d_inferences::{blocks,evaluate_capability,find_capability,parameter_range_outcomes,circular_crosscut_placement_at,circular_crosscut_rule_context};
                let (measure,plan)=circular_crosscut_placement_at(&scene,cursor,&step.input,step.measure,payload.position).ok()?;
                let origin=step.origin.as_ref()?;
                let (_,capability)=find_capability(&fixture.workshop,&origin.machine_id,&origin.capability_id)?;
                let mut outcomes=parameter_range_outcomes(capability);outcomes.extend(evaluate_capability(capability,&circular_crosscut_rule_context(&plan)));
                step.measure=measure;return (!blocks(&outcomes)).then_some(step);
            }
`;
 return once(t,pos,branch+pos);
});
await edit("🎭️modes/✏️edit/🪟️windows/🪚️workpiece/👆️placement/🦀️.rs",t=>{
 t=once(t,' | ProcessMeasure::TableRip { .. }) { None } else {',' | ProcessMeasure::TableRip { .. } | ProcessMeasure::CircularCrosscut { .. }) { None } else {');
 t=once(t,' | MeasureRecipe::TableRip { .. }) {',' | MeasureRecipe::TableRip { .. } | MeasureRecipe::CircularCrosscut { .. }) {');
 const dim='        ProcessMeasure::ChainBarCrosscut {kerf,bar_length,max_cut_depth,bar_width,nose_radius,upper_clearance,lower_clearance,housing,handle,..} =>';let i=t.indexOf(dim);assert(i>=0);
 t=t.slice(0,i)+`        ProcessMeasure::CircularCrosscut {radius,kerf,travel,..} => Some([*radius,*kerf,*travel]),
`+t.slice(i);
 t=once(t,' | ProcessMeasure::TableRip { .. } => return None,',' | ProcessMeasure::TableRip { .. } | ProcessMeasure::CircularCrosscut { .. } => return None,');
 const a='#[path = "⛓️chain-preview/🦀️.rs"]';
 const b=`#[path = "🪚️circular-preview/🦀️.rs"]
mod circular_preview;

/// 🪚️ Fits the portable saw to the selected timber.
pub fn selected_circular(snapshot:&Process3dSnapshot,cursor:Option<usize>,selected:&[String],measure:ProcessMeasure,position:[f64;3])->Option<(ProcessMeasure,semio_s_artifact_process_process3d_inferences::circular::CircularPlan)> {
    use semio_s_artifact_process_process3d_model::snapshot::{piece_producer,process_working_scene_from_snapshot};
    let scene=process_working_scene_from_snapshot(snapshot);
    let input=semio_s_artifact_process_process3d_kit::piece_actions::placement_input(snapshot,selected);
    let producer=piece_producer(&input).and_then(|(id,_)|scene.steps.iter().position(|step|step.id==id)).map_or(0,|i|i+1);
    let cursor=cursor.unwrap_or(scene.steps.len()).min(scene.steps.len()).max(producer);
    semio_s_artifact_process_process3d_inferences::circular_crosscut_placement_at(&scene,cursor,&input,measure,position).ok()
}

/// 🖼️ Encodes the tilted blade, shoe and modeled upper cover.
pub fn circular_ghost_json(plan:&semio_s_artifact_process_process3d_inferences::circular::CircularPlan,measure:&ProcessMeasure,state:&str)->Option<String> {
    use semio_s_artifact_process_process3d_inferences::circular::CircularTool;
    let ProcessMeasure::CircularCrosscut {radius,kerf,exposure,tilt,travel,min_side,shoe_length,shoe_width,shoe_thickness,slot_length,slot_width,guard_thickness,guard_start_z,guard_half_width,motor_size,motor_offset,min_shoe_bearing,feed,..}=measure else{return None;};
    let tool=CircularTool {radius:*radius,kerf:*kerf,exposure:*exposure,tilt:*tilt,travel:*travel,min_side:*min_side,shoe_length:*shoe_length,shoe_width:*shoe_width,shoe_thickness:*shoe_thickness,slot_length:*slot_length,slot_width:*slot_width,guard_thickness:*guard_thickness,guard_start_z:*guard_start_z,guard_half_width:*guard_half_width,motor_size:*motor_size,motor_offset:*motor_offset,min_shoe_bearing:*min_shoe_bearing};
    let segments=circular_preview::circular_preview_segments(plan,tool,*feed)?;
    let point=|p:[f64;3]|DslValue::Array(p.into_iter().map(DslValue::float).collect());
    let objects=segments.into_iter().map(|segment|DslValue::object([
        ("kind".into(),DslValue::String("segment".into())),("role".into(),DslValue::String(segment.role.into())),
        ("state".into(),DslValue::String(state.into())),("from".into(),point(segment.from)),("to".into(),point(segment.to)),
    ])).collect();
    Some(semio_framework_pack_json::to_json_string(&DslValue::Array(objects)))
}

`;
 return once(t,a,b+a);
});
await edit("🎭️modes/✏️edit/🪟️windows/🪚️workpiece/🦀️.rs",t=>{
 const a='    let chain_ghost=assessment.as_mut().filter(|a|matches!(a.measure,semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure::ChainBarCrosscut { .. })).and_then(|assessment| {';
 const b=`    let circular_ghost=assessment.as_mut().filter(|a|matches!(a.measure,semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure::CircularCrosscut { .. })).and_then(|assessment| {
        match placement::selected_circular(snapshot,config.resolved_up_to,selected_ids,assessment.measure.clone(),position?) {
            Some((measure,plan)) => {
                assessment.preview=semio_s_artifact_process_process3d_panels::preview::assess(&assessment.capability,Some(&semio_s_artifact_process_process3d_inferences::circular_crosscut_rule_context(&plan)));
                let duration=&assessment.capability.duration;assessment.preview.duration_seconds=duration.setup_seconds+duration.seconds_per_cubic_meter*plan.removed_volume;
                assessment.measure=measure;placement::circular_ghost_json(&plan,&assessment.measure,assessment.preview.state.slug())
            }
            None => {
                use semio_s_artifact_process_process3d_model::snapshot::{CatalogText,Comparison,ParameterUnit,RuleSeverity};
                assessment.preview.state=semio_s_artifact_process_process3d_panels::preview::PreviewState::Blocked;
                assessment.preview.outcomes.push(semio_s_artifact_process_process3d_inferences::RuleOutcome {
                    rule_id:"circular-crosscut".into(),severity:RuleSeverity::Error,passed:false,has_comparison:false,
                    actual:0.0,required:0.0,comparison:Comparison::AtLeast,unit:ParameterUnit::Length,
                    message:CatalogText::new("Choose a clear crosscut on certified timber.","Eine freie Trennstelle auf geprüftem Holz wählen."),
                });
                None
            }
        }
    });
`;
 t=once(t,a,b+a);return once(t,'.or(chain_ghost).or(horizontal_band_ghost)','.or(circular_ghost).or(chain_ghost).or(horizontal_band_ghost)');
});
await edit("🗣️terminology/🦀️.rs",t=>{
 const a='        chain_crosscut: native_en';let i=t.indexOf(a);assert(i>=0);
 t=t.slice(0,i)+`        circular_crosscut: native_en "Circular Crosscut", native_de "Handkreissägetrennschnitt", reuse_en "Circular Crosscut", reuse_de "Handkreissägetrennschnitt";
        circular_pick: native_en "Choose a crosscut station on timber", native_de "Trennstelle auf Holz wählen", reuse_en "Choose a crosscut station on timber", reuse_de "Trennstelle auf Holz wählen";
`+t.slice(i);
 let b='        semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure::ChainBarCrosscut { .. } => "scissors",';
 t=once(t,b,b+'\n        semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure::CircularCrosscut { .. } => "scissors",');
 b='        semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure::ChainBarCrosscut { .. } => labels.chain_crosscut,';
 return once(t,b,b+'\n        semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure::CircularCrosscut { .. } => labels.circular_crosscut,');
});
for(const [path,,after] of plannedEdits){const r=Bun.spawnSync(["/Users/ueli/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustfmt","--edition","2024","--config","skip_children=true","--emit","stdout"],{stdin:Buffer.from(after),stdout:"ignore",stderr:"pipe"});assert.equal(r.exitCode,0,path+" "+r.stderr.toString());}
console.log("Circular saw editor, selected station and physical preview staged across "+plannedEdits.length+" files; no production writes.");
