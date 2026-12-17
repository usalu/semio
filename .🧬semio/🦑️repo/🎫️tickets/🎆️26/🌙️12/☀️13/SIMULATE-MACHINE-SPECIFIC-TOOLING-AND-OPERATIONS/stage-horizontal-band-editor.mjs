import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
const root="✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/";
export const plannedEdits=[];
const once=(s,a,b)=>{assert(a);assert.equal(s.split(a).length,2,"anchor: "+a);return s.replace(a,b)};
async function edit(part,fn){const file=root+part,before=await readFile(file,"utf8"),after=fn(before);assert.notEqual(before,after);plannedEdits.push([file,before,after]);}
await edit("🎮️commands/🪜️step/🦀️.rs",t=>{
 const dado='        let dado = matches!(&capability.recipe,semio_s_artifact_process_process3d_model::snapshot::MeasureRecipe::DadoCut { .. });';
 t=once(t,dado,dado+'\n        let horizontal_band = matches!(&capability.recipe,semio_s_artifact_process_process3d_model::snapshot::MeasureRecipe::HorizontalBandCrosscut { .. });\n        if horizontal_band && payload.position.is_none() { return Err(Fault::new(semio_plugin::FaultOrigin::App,semio_plugin::FaultCode::new("process3d.band.station-required"),ctx.labels().horizontal_band_pick.as_str().to_owned())); }');
 t=once(t,'if !twist && !dado && !matches!', 'if !twist && !dado && !horizontal_band && !matches!');
 const a='        if dado {\n            let scene = semio_s_artifact_process_process3d_model::snapshot::process_working_scene_from_snapshot(fixture);';
 const b=`        if horizontal_band {
            let scene = semio_s_artifact_process_process3d_model::snapshot::process_working_scene_from_snapshot(fixture);
            let cursor = insert_step_index(fixture,&step,cfg.snapshot.resolved_up_to);
            let position = payload.position.expect("horizontal band requires a station");
            let (measure,plan) = semio_s_artifact_process_process3d_inferences::horizontal_band_placement_at(&scene,cursor,&step.input,step.measure,position)
                .map_err(|error| Fault::new(semio_plugin::FaultOrigin::App,semio_plugin::FaultCode::new("process3d.band.invalid"),error.to_string()))?;
            let context=semio_s_artifact_process_process3d_inferences::horizontal_band_rule_context(&plan);
            let mut outcomes=parameter_range_outcomes(&capability);
            outcomes.extend(evaluate_capability(&capability,&context));
            if blocks(&outcomes) {
                outcomes.retain(|outcome|outcome.severity==RuleSeverity::Error);
                return Err(Fault::new(semio_plugin::FaultOrigin::App,semio_plugin::FaultCode::new("process3d.band.stock-limit"),outcome_reason(&outcomes,locale)));
            }
            step.measure=measure;
        }
`;
 t=once(t,a,b+a);
 const noPose='            ProcessMeasure::MoveMember { .. } | ProcessMeasure::DadoCut { .. } | ProcessMeasure::PlungeGroove { .. } => None,';
 t=once(t,noPose,noPose.replace(' => None,',' | ProcessMeasure::HorizontalBandCrosscut { .. } => None,'));
 const gate='        if copied.iter().any(|step| matches!(step.measure, ProcessMeasure::PlungeGroove { .. })) { return Err(ClipboardError::ParseFailed("Stopped grooves must be authored on the selected timber".into())); }';
 return once(t,gate,gate+'\n        if copied.iter().any(|step| matches!(step.measure, ProcessMeasure::HorizontalBandCrosscut { .. })) { return Err(ClipboardError::ParseFailed("Band saw crosscuts must be authored on the selected metal bar".into())); }');
});
await edit("🎮️commands/🌍️world/🦀️.rs",t=>{
 const gate='| ProcessMeasure::TwistDrill { .. } | ProcessMeasure::DadoCut { .. }) { return Some(step); }';
 t=once(t,gate,gate.replace(' })',' } | ProcessMeasure::HorizontalBandCrosscut { .. })'));
 const before='            if matches!(step.measure, ProcessMeasure::DadoCut { .. }) {';
 const branch=`            if matches!(step.measure, ProcessMeasure::HorizontalBandCrosscut { .. }) {
                use semio_s_artifact_process_process3d_inferences::{blocks,evaluate_capability,find_capability,horizontal_band_placement_at,horizontal_band_rule_context};
                let (measure,plan)=horizontal_band_placement_at(&scene,cursor,&step.input,step.measure,payload.position).ok()?;
                let origin=step.origin.as_ref()?;
                let (_,capability)=find_capability(&fixture.workshop,&origin.machine_id,&origin.capability_id)?;
                step.measure=measure;
                return (!blocks(&evaluate_capability(capability,&horizontal_band_rule_context(&plan)))).then_some(step);
            }
`;
 return once(t,before,branch+before);
});
await edit("🎭️modes/✏️edit/🪟️windows/🪚️workpiece/👆️placement/🦀️.rs",t=>{
 let a='ProcessMeasure::SpotWeld { .. } | ProcessMeasure::BlindRivet { .. } | ProcessMeasure::TwistDrill { .. } | ProcessMeasure::DadoCut { .. } | ProcessMeasure::PlungeGroove { .. }';
 t=once(t,a,a+' | ProcessMeasure::HorizontalBandCrosscut { .. }');
 a='MeasureRecipe::DadoCut { .. } | MeasureRecipe::PlungeGroove { .. }';
 t=once(t,a,a+' | MeasureRecipe::HorizontalBandCrosscut { .. }');
 a='        ProcessMeasure::DadoCut { radius,width,exposure,.. } => Some([*radius,*width,*exposure]),';
 t=once(t,a,a+'\n        ProcessMeasure::HorizontalBandCrosscut { kerf,blade_width,throat_depth,max_cut_height,minimum_clamp_length,minimum_offcut_length,approach_clearance,.. } => [*kerf,*blade_width,*throat_depth,*max_cut_height,*minimum_clamp_length,*minimum_offcut_length,*approach_clearance].into_iter().all(|v|v.is_finite()&&v>0.0).then_some([*kerf,*throat_depth,*max_cut_height]),');
 a=' | ProcessMeasure::PlungeGroove { .. } => return None,';
 t=once(t,a,' | ProcessMeasure::PlungeGroove { .. } | ProcessMeasure::HorizontalBandCrosscut { .. } => return None,');
 a='/// 🪚️ Shows both blade stations, the swept silhouette and its stopped surface opening.';
 const helper=`/// 🪚️ Fits the selected live bar at the window replay cursor.
pub fn selected_horizontal_band(
    snapshot: &Process3dSnapshot,cursor: Option<usize>,selected:&[String],measure:ProcessMeasure,position:[f64;3],
) -> Option<(ProcessMeasure,semio_s_artifact_process_process3d_inferences::horizontal_band::MetalBandsawPlan)> {
    use semio_s_artifact_process_process3d_model::snapshot::{piece_producer,process_working_scene_from_snapshot};
    let scene=process_working_scene_from_snapshot(snapshot);
    let input=semio_s_artifact_process_process3d_kit::piece_actions::placement_input(snapshot,selected);
    let producer=piece_producer(&input).and_then(|(id,_)|scene.steps.iter().position(|step|step.id==id)).map_or(0,|i|i+1);
    let cursor=cursor.unwrap_or(scene.steps.len()).min(scene.steps.len()).max(producer);
    semio_s_artifact_process_process3d_inferences::horizontal_band_placement_at(&scene,cursor,&input,measure,position).ok()
}

/// 📏️ Shows the descending band at approach and completion, and its swept slit.
pub fn horizontal_band_ghost_json(plan:&semio_s_artifact_process_process3d_inferences::horizontal_band::MetalBandsawPlan,blade_width:f64,state:&str)->String {
    let [min,max]=plan.swept_bounds;
    let blade=|z:f64| [[min[0],min[1],z],[max[0],min[1],z],[max[0],max[1],z],[min[0],max[1],z]];
    let mut segments=Vec::new();
    for z in [max[2]-blade_width,max[2],min[2],min[2]+blade_width] {
        let corners=blade(z);
        for i in 0..4 {segments.push((corners[i],corners[(i+1)%4]));}
    }
    for i in 0..4 {
        let lo=blade(min[2])[i]; let hi=blade(max[2])[i];segments.push((lo,hi));
    }
    for piece in plan.pieces {
        let [lo,hi]=piece;
        let x=if hi[0]==min[0] {hi[0]} else {lo[0]};
        let corners=[[x,lo[1],lo[2]],[x,hi[1],lo[2]],[x,hi[1],hi[2]],[x,lo[1],hi[2]]];
        for i in 0..4 {segments.push((corners[i],corners[(i+1)%4]));}
    }
    let point=|p:[f64;3]|DslValue::Array(p.into_iter().map(DslValue::float).collect());
    let objects=segments.into_iter().map(|(from,to)|DslValue::object([
        ("kind".into(),DslValue::String("segment".into())),("role".into(),DslValue::String("horizontalBandCrosscut".into())),
        ("state".into(),DslValue::String(state.into())),("from".into(),point(from)),("to".into(),point(to)),
    ])).collect();
    semio_framework_pack_json::to_json_string(&DslValue::Array(objects))
}

`;
 return once(t,a,helper+a);
});
await edit("🎭️modes/✏️edit/🪟️windows/🪚️workpiece/🦀️.rs",t=>{
 const a='    let dado_ghost = assessment.as_mut().and_then(|assessment| {';
 const z=`    let horizontal_band_ghost=assessment.as_mut().and_then(|assessment| {
        let semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure::HorizontalBandCrosscut { blade_width, .. }=&assessment.measure else {return None;};
        let blade_width=*blade_width;
        match placement::selected_horizontal_band(snapshot,config.resolved_up_to,selected_ids,assessment.measure.clone(),position?) {
            Some((measure,plan)) => {
                assessment.preview=semio_s_artifact_process_process3d_panels::preview::assess(&assessment.capability,Some(&semio_s_artifact_process_process3d_inferences::horizontal_band_rule_context(&plan)));
                let duration=&assessment.capability.duration;
                assessment.preview.duration_seconds=duration.setup_seconds+duration.seconds_per_cubic_meter*plan.removed_volume;
                assessment.measure=measure;
                Some(placement::horizontal_band_ghost_json(&plan,blade_width,assessment.preview.state.slug()))
            }
            None => {
                use semio_s_artifact_process_process3d_model::snapshot::{CatalogText,Comparison,ParameterUnit,RuleSeverity};
                assessment.preview.state=semio_s_artifact_process_process3d_panels::preview::PreviewState::Blocked;
                assessment.preview.outcomes.push(semio_s_artifact_process_process3d_inferences::RuleOutcome {
                    rule_id:"horizontal-band-station".into(),severity:RuleSeverity::Error,passed:false,has_comparison:false,
                    actual:0.0,required:0.0,comparison:Comparison::AtLeast,unit:ParameterUnit::Length,
                    message:CatalogText::new("Choose a clear crosscut station on a clamped mild-steel bar.","Eine freie Trennstelle auf einem gespannten Baustahlprofil wählen."),
                });
                None
            }
        }
    });
`;
 t=once(t,a,z+a);
 return once(t,'.or(dado_ghost).or(bend_ghost)','.or(horizontal_band_ghost).or(dado_ghost).or(bend_ghost)');
});
await edit("🗣️terminology/🦀️.rs",t=>{
 let a='        plunge_groove: native_en';
 let i=t.indexOf(a);assert(i>=0);
 t=t.slice(0,i)+`        horizontal_band: native_en "Horizontal Band Crosscut", native_de "Horizontalbandsägeschnitt", reuse_en "Horizontal Band Crosscut", reuse_de "Horizontalbandsägeschnitt";
        horizontal_band_pick: native_en "Choose a crosscut station on a mild-steel bar", native_de "Trennstelle auf einem Baustahlprofil wählen", reuse_en "Choose a crosscut station on a mild-steel bar", reuse_de "Trennstelle auf einem Baustahlprofil wählen";
`+t.slice(i);
 a='        semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure::DadoCut { .. } => "circle",';
 if(!t.includes(a))a='        semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure::DadoCut { .. } => "circle" ,';
 t=once(t,a,a+'\n        semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure::HorizontalBandCrosscut { .. } => "scissors",');
 a='        semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure::DadoCut { .. } => labels.dado_cut,';
 return once(t,a,a+'\n        semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure::HorizontalBandCrosscut { .. } => labels.horizontal_band,');
});
for(const [path,,after] of plannedEdits){const r=Bun.spawnSync(["/Users/ueli/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustfmt","--edition","2024","--config","skip_children=true","--emit","stdout"],{stdin:Buffer.from(after),stdout:"ignore",stderr:"pipe"});assert.equal(r.exitCode,0,path+" "+r.stderr.toString());}
console.log("Horizontal band one-click command and preview prospective edits verified in "+plannedEdits.length+" files; no production writes.");
