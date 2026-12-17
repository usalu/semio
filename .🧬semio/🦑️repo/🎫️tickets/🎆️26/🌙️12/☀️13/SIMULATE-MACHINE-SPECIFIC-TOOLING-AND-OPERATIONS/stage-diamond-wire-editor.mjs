import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
const root="✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/";
export const plannedEdits=[];
const once=(s,a,b)=>{assert(a);assert.equal(s.split(a).length,2,"anchor: "+a);return s.replace(a,b)};
async function edit(part,fn){const file=root+part,before=await readFile(file,"utf8"),after=fn(before);assert.notEqual(before,after);plannedEdits.push([file,before,after]);}
const helperPath=root+"🎭️modes/✏️edit/🪟️windows/🪚️workpiece/👆️placement/💎️wire-preview/🦀️.rs";
assert(!(await Bun.file(helperPath).exists()));
let helper=await readFile(import.meta.dir+"/diamond-wire-preview.rs","utf8");
helper=once(helper,"use super::{DiamondWirePlan,DiamondWireRig};","use semio_s_artifact_process_process3d_inferences::diamond_wire::{DiamondWirePlan,DiamondWireRig};");
plannedEdits.push([helperPath,null,helper]);
await edit("🎮️commands/🪜️step/🦀️.rs",t=>{
 const a='        let chain = matches!(&capability.recipe,semio_s_artifact_process_process3d_model::snapshot::MeasureRecipe::ChainBarCrosscut { .. });';
 t=once(t,a,a+'\n        let wire = matches!(&capability.recipe,semio_s_artifact_process_process3d_model::snapshot::MeasureRecipe::DiamondWireCrosscut { .. });\n        if wire && payload.position.is_none() {return Err(Fault::new(semio_plugin::FaultOrigin::App,semio_plugin::FaultCode::new("process3d.wire.station-required"),ctx.labels().wire_pick.as_str().to_owned()));}');
 t=once(t,'if !twist && !dado && !horizontal_band && !chain && !matches!', 'if !twist && !dado && !horizontal_band && !chain && !wire && !matches!');
 const pos='        if chain {\n            let scene=semio_s_artifact_process_process3d_model::snapshot::process_working_scene_from_snapshot(fixture);';
 const branch=`        if wire {
            let scene=semio_s_artifact_process_process3d_model::snapshot::process_working_scene_from_snapshot(fixture);
            let cursor=insert_step_index(fixture,&step,cfg.snapshot.resolved_up_to);
            let position=payload.position.expect("wire crosscut requires a station");
            let (measure,plan)=semio_s_artifact_process_process3d_inferences::diamond_wire_placement_at(&scene,cursor,&step.input,step.measure,position)
                .map_err(|error|Fault::new(semio_plugin::FaultOrigin::App,semio_plugin::FaultCode::new("process3d.wire.invalid"),error.to_string()))?;
            let context=semio_s_artifact_process_process3d_inferences::diamond_wire_rule_context(&plan);
            let mut outcomes=parameter_range_outcomes(&capability);outcomes.extend(evaluate_capability(&capability,&context));
            if blocks(&outcomes) {
                outcomes.retain(|outcome|outcome.severity==RuleSeverity::Error);
                return Err(Fault::new(semio_plugin::FaultOrigin::App,semio_plugin::FaultCode::new("process3d.wire.stock-limit"),outcome_reason(&outcomes,locale)));
            }
            step.measure=measure;
        }
`;
 t=once(t,pos,branch+pos);
 t=once(t,' | ProcessMeasure::ChainBarCrosscut { .. } => None,',' | ProcessMeasure::ChainBarCrosscut { .. } | ProcessMeasure::DiamondWireCrosscut { .. } => None,');
 const refusal='        if copied.iter().any(|step| matches!(step.measure, ProcessMeasure::ChainBarCrosscut { .. })) { return Err(ClipboardError::ParseFailed("Chain crosscuts must be authored on the selected stock".into())); }';
 t=once(t,refusal,refusal+'\n        if copied.iter().any(|step| matches!(step.measure, ProcessMeasure::DiamondWireCrosscut { .. })) { return Err(ClipboardError::ParseFailed("Wire crosscuts must be authored on the selected concrete stock".into())); }');
 const m='/// 🏗️ Introduces a separate rectangular blank without fusing it to the active member.';
 const mod=`/// 💎️ Authors one selected-stock diamond wire crosscut.
pub mod add_diamond_wire_crosscut {
    use super::*;
    #[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "add-diamond-wire-crosscut")]
    pub struct AddDiamondWireCrosscut {pub machine_id:String,pub capability_id:String,pub position:[f64;3]}

    /// 🎯️ Uses the same selected-prefix checks as normal pointer placement.
    pub fn handle(payload:&AddDiamondWireCrosscut,doc:&ArtifactView<'_,Process3dSnapshot>,cfg:&ConfigView<'_,Process3dConfig>,ctx:&mut semio_s_artifact_process_process3d_kit::Process3dDispatchCtx)->Result<Emit<Process3dMutation,Process3dConfigMutation>,Fault> {
        let (_,capability)=find_capability(&doc.snapshot.workshop,&payload.machine_id,&payload.capability_id)
            .ok_or_else(||Fault::new(semio_plugin::FaultOrigin::App,semio_plugin::FaultCode::new("process3d.wire.invalid"),ctx.labels().wire_invalid.as_str().to_owned()))?;
        if !matches!(capability.recipe,semio_s_artifact_process_process3d_model::snapshot::MeasureRecipe::DiamondWireCrosscut { .. }) {
            return Err(Fault::new(semio_plugin::FaultOrigin::App,semio_plugin::FaultCode::new("process3d.wire.invalid"),ctx.labels().wire_invalid.as_str().to_owned()));
        }
        let request=add_step::AddStep {machine_id:payload.machine_id.clone(),capability_id:payload.capability_id.clone(),position:Some(payload.position)};
        add_step::handle(&request,doc,cfg,ctx)
    }
}

`;
 return once(t,m,mod+m);
});
await edit("🎮️commands/🌍️world/🦀️.rs",t=>{
 t=once(t,' | ProcessMeasure::ChainBarCrosscut { .. }) { return Some(step); }',' | ProcessMeasure::ChainBarCrosscut { .. } | ProcessMeasure::DiamondWireCrosscut { .. }) { return Some(step); }');
 const pos='            if matches!(step.measure, ProcessMeasure::ChainBarCrosscut { .. }) {';
 const branch=`            if matches!(step.measure, ProcessMeasure::DiamondWireCrosscut { .. }) {
                use semio_s_artifact_process_process3d_inferences::{blocks,evaluate_capability,find_capability,parameter_range_outcomes,diamond_wire_placement_at,diamond_wire_rule_context};
                let (measure,plan)=diamond_wire_placement_at(&scene,cursor,&step.input,step.measure,payload.position).ok()?;
                let origin=step.origin.as_ref()?;
                let (_,capability)=find_capability(&fixture.workshop,&origin.machine_id,&origin.capability_id)?;
                let mut outcomes=parameter_range_outcomes(capability);outcomes.extend(evaluate_capability(capability,&diamond_wire_rule_context(&plan)));
                step.measure=measure;return (!blocks(&outcomes)).then_some(step);
            }
`;
 return once(t,pos,branch+pos);
});
await edit("🎭️modes/✏️edit/🪟️windows/🪚️workpiece/👆️placement/🦀️.rs",t=>{
 t=once(t,' | ProcessMeasure::ChainBarCrosscut { .. }) { None } else {',' | ProcessMeasure::ChainBarCrosscut { .. } | ProcessMeasure::DiamondWireCrosscut { .. }) { None } else {');
 t=once(t,' | MeasureRecipe::ChainBarCrosscut { .. }) {',' | MeasureRecipe::ChainBarCrosscut { .. } | MeasureRecipe::DiamondWireCrosscut { .. }) {');
 const dim='        ProcessMeasure::ChainBarCrosscut {kerf,bar_length,max_cut_depth,bar_width,nose_radius,upper_clearance,lower_clearance,housing,handle,..} =>';
 let i=t.indexOf(dim);assert(i>=0);
 t=t.slice(0,i)+`        ProcessMeasure::DiamondWireCrosscut {wire_diameter,wire_span,max_section,guide_offset,return_offset,approach_clearance,exit_clearance,guide_pitch_radius,drive_pitch_radius,guide_width,drive_width,side_clearance,rail_half_width,drive_housing,..} => [*wire_diameter,*wire_span,*max_section,*guide_offset,*return_offset,*approach_clearance,*exit_clearance,*guide_pitch_radius,*drive_pitch_radius,*guide_width,*drive_width,*side_clearance,*rail_half_width].into_iter().chain(*drive_housing).all(|v|v.is_finite()&&v>0.0).then_some([*wire_diameter,*wire_span,*max_section]),
`+t.slice(i);
 t=once(t,' | ProcessMeasure::ChainBarCrosscut { .. } => return None,',' | ProcessMeasure::ChainBarCrosscut { .. } | ProcessMeasure::DiamondWireCrosscut { .. } => return None,');
 const a='#[path = "⛓️chain-preview/🦀️.rs"]';
 const b=`#[path = "💎️wire-preview/🦀️.rs"]
mod wire_preview;

/// 💎️ Fits one full wire rig to the selected live concrete member.
pub fn selected_diamond_wire(snapshot:&Process3dSnapshot,cursor:Option<usize>,selected:&[String],measure:ProcessMeasure,position:[f64;3])->Option<(ProcessMeasure,semio_s_artifact_process_process3d_inferences::diamond_wire::DiamondWirePlan)> {
    use semio_s_artifact_process_process3d_model::snapshot::{piece_producer,process_working_scene_from_snapshot};
    let scene=process_working_scene_from_snapshot(snapshot);
    let input=semio_s_artifact_process_process3d_kit::piece_actions::placement_input(snapshot,selected);
    let producer=piece_producer(&input).and_then(|(id,_)|scene.steps.iter().position(|step|step.id==id)).map_or(0,|i|i+1);
    let cursor=cursor.unwrap_or(scene.steps.len()).min(scene.steps.len()).max(producer);
    semio_s_artifact_process_process3d_inferences::diamond_wire_placement_at(&scene,cursor,&input,measure,position).ok()
}

/// 🖼️ Encodes tangent strands, sheaves, motor and physical clearance envelopes.
pub fn diamond_wire_ghost_json(plan:&semio_s_artifact_process_process3d_inferences::diamond_wire::DiamondWirePlan,state:&str)->Option<String> {
    let segments=wire_preview::diamond_wire_preview_segments(plan.rig,plan)?;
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
 const b=`    let wire_ghost=assessment.as_mut().filter(|a|matches!(a.measure,semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure::DiamondWireCrosscut { .. })).and_then(|assessment| {
        match placement::selected_diamond_wire(snapshot,config.resolved_up_to,selected_ids,assessment.measure.clone(),position?) {
            Some((measure,plan)) => {
                assessment.preview=semio_s_artifact_process_process3d_panels::preview::assess(&assessment.capability,Some(&semio_s_artifact_process_process3d_inferences::diamond_wire_rule_context(&plan)));
                let duration=&assessment.capability.duration;assessment.preview.duration_seconds=duration.setup_seconds+duration.seconds_per_cubic_meter*plan.removed_volume;
                assessment.measure=measure;placement::diamond_wire_ghost_json(&plan,assessment.preview.state.slug())
            }
            None => {
                use semio_s_artifact_process_process3d_model::snapshot::{CatalogText,Comparison,ParameterUnit,RuleSeverity};
                assessment.preview.state=semio_s_artifact_process_process3d_panels::preview::PreviewState::Blocked;
                assessment.preview.outcomes.push(semio_s_artifact_process_process3d_inferences::RuleOutcome {
                    rule_id:"diamond-wire-crosscut".into(),severity:RuleSeverity::Error,passed:false,has_comparison:false,
                    actual:0.0,required:0.0,comparison:Comparison::AtLeast,unit:ParameterUnit::Length,
                    message:CatalogText::new("Choose a clear wire crosscut on certified concrete.","Eine freie Seiltrennstelle auf geprüftem Beton wählen."),
                });
                None
            }
        }
    });
`;
 t=once(t,a,b+a);
 return once(t,'.or(chain_ghost).or(horizontal_band_ghost)','.or(wire_ghost).or(chain_ghost).or(horizontal_band_ghost)');
});
await edit("🗣️terminology/🦀️.rs",t=>{
 const a='        chain_crosscut: native_en';let i=t.indexOf(a);assert(i>=0);
 t=t.slice(0,i)+`        wire_crosscut: native_en "Diamond Wire Crosscut", native_de "Diamantseiltrennschnitt", reuse_en "Diamond Wire Crosscut", reuse_de "Diamantseiltrennschnitt";
        wire_pick: native_en "Choose a clear station on cured concrete", native_de "Eine freie Trennstelle auf erhärtetem Beton wählen", reuse_en "Choose a clear station on cured concrete", reuse_de "Eine freie Trennstelle auf erhärtetem Beton wählen";
        wire_invalid: native_en "Choose a clear concrete crosscut", native_de "Eine freie Betontrennstelle wählen", reuse_en "Choose a clear concrete crosscut", reuse_de "Eine freie Betontrennstelle wählen";
`+t.slice(i);
 let b='        semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure::ChainBarCrosscut { .. } => "scissors",';
 t=once(t,b,b+'\n        semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure::DiamondWireCrosscut { .. } => "scissors",');
 b='        semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure::ChainBarCrosscut { .. } => labels.chain_crosscut,';
 return once(t,b,b+'\n        semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure::DiamondWireCrosscut { .. } => labels.wire_crosscut,');
});
await edit("🦀️.rs",t=>{
 t=once(t,'use step::{add_plunge_groove,','use step::{add_diamond_wire_crosscut, add_plunge_groove,');
 let a='        "addPlungeGroove" as "add-plunge-groove" => add_plunge_groove::AddPlungeGroove,';
 t=once(t,a,a+'\n        "addDiamondWireCrosscut" as "add-diamond-wire-crosscut" => add_diamond_wire_crosscut::AddDiamondWireCrosscut,');
 a='            "addPlungeGroove" => ToolExecutionContract::bounded_first_step(8_192, 64, 1, 16_384, 7_500),';
 t=once(t,a,a+'\n            "addDiamondWireCrosscut" => ToolExecutionContract::bounded_first_step(8_192, 64, 1, 16_384, 7_500),');
 a='            .command(internal_command("addPlungeGroove", LocalizedLabel::native("Add Stopped Groove", "Tauch-Nut hinzufügen"), "document", ActionKind::Mutation))';
 t=once(t,a,a+'\n            .command(internal_command("addDiamondWireCrosscut", LocalizedLabel::native("Add Diamond Wire Crosscut", "Diamantseiltrennschnitt hinzufügen"), "document", ActionKind::Mutation))');
 a='            .command_args("addPlungeGroove", vec![';
 t=once(t,a,`            .command_args("addDiamondWireCrosscut", vec![
                ActionArgDef::text("machineId", LocalizedLabel::native("Machine", "Maschine")).required(),
                ActionArgDef::text("capabilityId", LocalizedLabel::native("Capability", "Fähigkeit")).required(),
                ActionArgDef::vector("position", LocalizedLabel::native("Cut Station", "Trennstelle"), 3).required(),
            ])
`+a);
 a='            .action_describe("addPlungeGroove",';
 return once(t,a,'            .action_describe("addDiamondWireCrosscut", LocalizedLabel::native("Cuts a certified concrete member with an installed diamond wire rig.", "Trennt ein geprüftes Betonbauteil mit einer installierten Diamantseilanlage."))\n'+a);
});
await edit("🧵️retained-commands/🦀️.rs",t=>{
 t=once(t,'    "addPlungeGroove",','    "addPlungeGroove",\n    "addDiamondWireCrosscut",');
 const a='        semio_plugin::ArtifactToolPublicationContract { tool_id: "addPlungeGroove", lanes: &[semio_plugin::ArtifactToolPublicationLane::Artifact, semio_plugin::ArtifactToolPublicationLane::Config] },';
 return once(t,a,a+'\n        semio_plugin::ArtifactToolPublicationContract { tool_id: "addDiamondWireCrosscut", lanes: &[semio_plugin::ArtifactToolPublicationLane::Artifact, semio_plugin::ArtifactToolPublicationLane::Config] },');
});
await edit("🪟️editor-impl/🦀️.rs",t=>{
 const a='            "addPlungeGroove" => {';
 const b=`            "addDiamondWireCrosscut" => Ok(Process3dCommand::AddDiamondWireCrosscut(add_diamond_wire_crosscut::AddDiamondWireCrosscut {
                machine_id:required_text(&["machineId"])?,capability_id:required_text(&["capabilityId"])?,position:position()?,
            })),
`;
 return once(t,a,b+a);
});
for(const [path,,after] of plannedEdits){const r=Bun.spawnSync(["/Users/ueli/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustfmt","--edition","2024","--config","skip_children=true","--emit","stdout"],{stdin:Buffer.from(after),stdout:"ignore",stderr:"pipe"});assert.equal(r.exitCode,0,path+" "+r.stderr.toString());}
console.log("Diamond wire editor physical preview, normal pick and explicit command staged in "+plannedEdits.length+" files; no production writes.");
