import assert from "node:assert/strict";
import {resolve} from "node:path";
const root="✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/";
const prefix=globalThis.deburringEdgeEditorPrefix??new Map();
const plannedEdits=[];
function once(value,anchor,replacement) {
    assert(anchor);
    assert.equal(value.split(anchor).length,2,anchor);
    return value.replace(anchor,()=>replacement);
}
function inject(value,key,extra) {
    const line=value.split("\n").find(x=>x.includes(key));
    return once(value,line,line+"\n"+extra);
}
async function edit(part,fn) {
    const path=root+part,before=prefix.get(path)??await Bun.file(path).text(),after=fn(before);
    assert(Buffer.byteLength(resolve(path))<=256,path);
    assert.notEqual(after,before);
    plannedEdits.push([path,before,after]);
}
const commands=`/// 🪣️ Commits a guarded chamfer pass over a selected steel edge.
pub mod add_deburring_machine_edge_chamfer {
    use super::*;
    use semio_s_artifact_process_process3d_model::snapshot::{MeasureRecipe,process_working_scene_from_snapshot};

    #[derive(Clone,Debug,PartialEq,ToValue,FromValue,semio_framework_dsl_record_derive::DslRecord,semio_framework_value::RetireOwned)]
    #[dsl(keyword="add-deburring-machine-edge-chamfer")]
    pub struct AddDeburringMachineEdgeChamfer {
        pub machine_id:String, pub capability_id:String, pub position:[f64;3],
        pub support_min:[f64;3], pub support_max:[f64;3], pub travel_min:[f64;3], pub travel_max:[f64;3], pub locked:bool, pub guarded:bool, pub extraction_confirmed:bool,
    }
    pub fn handle(p:&AddDeburringMachineEdgeChamfer,doc:&ArtifactView<'_,Process3dSnapshot>,cfg:&ConfigView<'_,Process3dConfig>,ctx:&mut semio_s_artifact_process_process3d_kit::Process3dDispatchCtx)->Result<Emit<Process3dMutation,Process3dConfigMutation>,Fault> {
        let invalid=||Fault::new(semio_plugin::FaultOrigin::App,semio_plugin::FaultCode::new("process3d.edge-chamfer.invalid"),if ctx.labels().is_de(){"Stahlplatte, Spannung, Schutz und Absaugung prüfen."}else{"Check steel support, locking, guard and extraction."});
        if ctx.interaction.ids.len()!=1 || !p.locked || !p.guarded || !p.extraction_confirmed {return Err(invalid())}
        crate::world::validate_position("addDeburringMachineEdgeChamfer",p.position)?;
        let snapshot=doc.snapshot;
        let (machine,capability)=find_capability(&snapshot.workshop,&p.machine_id,&p.capability_id).ok_or_else(invalid)?;
        if !matches!(capability.recipe,MeasureRecipe::DeburringMachineEdgeChamfer{..}) {return Err(invalid())}
        let input=semio_s_artifact_process_process3d_kit::piece_actions::placement_input(snapshot,&ctx.interaction.ids);
        let mut measure=measure_for_capability(capability,None);
        let ProcessMeasure::DeburringMachineEdgeChamfer{support_min,support_max,travel_min,travel_max,locked,guarded,extraction_confirmed,..}=&mut measure else{return Err(invalid())};
        (*support_min,*support_max,*travel_min,*travel_max,*locked,*guarded,*extraction_confirmed)=(p.support_min,p.support_max,p.travel_min,p.travel_max,p.locked,p.guarded,p.extraction_confirmed);
        let mut step=ProcessStep{id:next_step_id(snapshot),label:capability.label.resolve(ctx.locale()).to_owned(),input,enabled:true,origin:Some(StepOrigin{machine_id:machine.id.clone(),capability_id:capability.id.clone()}),measure};
        let scene=process_working_scene_from_snapshot(snapshot);
        let cursor=insert_step_index(snapshot,&step,cfg.snapshot.resolved_up_to);
        let (resolved,plan)=semio_s_artifact_process_process3d_inferences::edge_chamfer_placement_at(&scene,cursor,&step.input,step.measure,p.position).map_err(|_|invalid())?;
        let mut outcomes=parameter_range_outcomes(capability);
        outcomes.extend(evaluate_capability(capability,&semio_s_artifact_process_process3d_inferences::edge_chamfer_rule_context(&plan)));
        if blocks(&outcomes){return Err(invalid())}
        step.measure=resolved;
        insert_step_emit(snapshot,cfg.snapshot,step)
    }
}

/// 🧴️ Binds the chamfer fixture, guard and extraction attestations to the selected slab.
pub mod arm_deburring_machine_edge_chamfer {
    use super::*;
    use semio_s_artifact_process_process3d_model::snapshot::MeasureRecipe;

    #[derive(Clone,Debug,PartialEq,ToValue,FromValue,semio_framework_dsl_record_derive::DslRecord,semio_framework_value::RetireOwned)]
    #[dsl(keyword="arm-deburring-machine-edge-chamfer")]
    pub struct ArmDeburringMachineEdgeChamfer {
        pub machine_id:String, pub capability_id:String, pub support_min:[f64;3], pub support_max:[f64;3], pub travel_min:[f64;3], pub travel_max:[f64;3],
        pub locked:bool, pub guarded:bool, pub extraction_confirmed:bool,
    }
    impl ArmDeburringMachineEdgeChamfer {
        pub fn valid_witness(&self)->bool {
            self.locked&&self.guarded&&self.extraction_confirmed&&(0..3).all(|i|self.support_min[i].is_finite()&&self.support_max[i].is_finite()&&self.support_max[i]>self.support_min[i]&&self.travel_min[i].is_finite()&&self.travel_max[i].is_finite()&&self.travel_max[i]>self.travel_min[i])
        }
    }
    pub fn handle(p:&ArmDeburringMachineEdgeChamfer,doc:&ArtifactView<'_,Process3dSnapshot>,cfg:&ConfigView<'_,Process3dConfig>,ctx:&mut semio_s_artifact_process_process3d_kit::Process3dDispatchCtx)->Result<Emit<Process3dMutation,Process3dConfigMutation>,Fault> {
        if ctx.interaction.ids.len()!=1||!p.valid_witness()||!find_capability(&doc.snapshot.workshop,&p.machine_id,&p.capability_id).is_some_and(|(_,cap)|matches!(cap.recipe,MeasureRecipe::DeburringMachineEdgeChamfer{..})) {return Ok(Emit::default())}
        crate::world::place_capability::handle(&crate::world::place_capability::PlaceCapability{machine_id:p.machine_id.clone(),capability_id:p.capability_id.clone()},doc,cfg,ctx)
    }
}

`;
await edit("🎮️commands/🪜️step/🦀️.rs",s=>{
    const marker="/// 🛞️ Commits a full-depth pass with two explicitly assumed wheel-support strips.";
    s=once(s,marker,commands+marker);
    const anchor=s.split("\n").find(x=>x.includes("MeasureRecipe::FloorSawCrosscut")&&x.includes("process3d.floor-saw.invalid"));
    s=once(s,anchor,anchor+`\n        if matches!(&capability.recipe,semio_s_artifact_process_process3d_model::snapshot::MeasureRecipe::DeburringMachineEdgeChamfer { .. }) {return Err(Fault::new(semio_plugin::FaultOrigin::App,semio_plugin::FaultCode::new("process3d.edge-chamfer.invalid"),if ctx.labels().is_de(){"Auflage, Schutz, Absaugung und Kante angeben."}else{"Provide support, extraction and a steel edge."}));}`);
    const protectedMeasure=" | ProcessMeasure::FloorSawCrosscut { .. }";
    s=once(s,protectedMeasure," | ProcessMeasure::DeburringMachineEdgeChamfer { .. }"+protectedMeasure);
    const clip=s.split("\n").find(x=>x.includes("Floor saw")&&x.includes("ClipboardError"));
    if(clip)s=once(s,clip,clip+`\n        if copied.iter().any(|step|matches!(step.measure,ProcessMeasure::DeburringMachineEdgeChamfer { .. })) {return Err(ClipboardError::ParseFailed("Edge chamfering requires a new steel sheet and fixture witness".into()));}`);
    return s;
});
await edit("🦀️.rs",s=>{
    const importAnchor="add_floor_saw_crosscut, arm_floor_saw_crosscut,";
    s=once(s,importAnchor,importAnchor+" add_deburring_machine_edge_chamfer, arm_deburring_machine_edge_chamfer,");
    return inject(s,'as "add-sliding-miter" => add_sliding_miter::AddSlidingMiter,',`        "addDeburringMachineEdgeChamfer" as "add-deburring-machine-edge-chamfer" => add_deburring_machine_edge_chamfer::AddDeburringMachineEdgeChamfer,
        "armDeburringMachineEdgeChamfer" as "arm-deburring-machine-edge-chamfer" => arm_deburring_machine_edge_chamfer::ArmDeburringMachineEdgeChamfer,`);
});
await edit("🪟️editor-impl/🦀️.rs",s=>{
    const anchor='            "addDiamondPowerCrosscut" => {';
    return once(s,anchor,`            "addDeburringMachineEdgeChamfer" | "armDeburringMachineEdgeChamfer" => {
                let arm=action=="armDeburringMachineEdgeChamfer";
                let point3=|key:&str|vec3_field(key).filter(|p|p.iter().all(|v|v.is_finite()));
                let checked=|key:&str|matches!(field(key),Some(DslValue::Bool(true)));
                let machine_id=if arm{string_field("machineId").unwrap_or_default()}else{required_text(&["machineId"])?};
                let capability_id=if arm{string_field("capabilityId").unwrap_or_default()}else{required_text(&["capabilityId"])?};
                let (support_min,support_max)=(point3("supportMin"),point3("supportMax"));
                let (travel_min,travel_max)=(point3("travelMin"),point3("travelMax"));
                let (locked,guarded,extraction_confirmed)=(checked("locked"),checked("guarded"),checked("extractionConfirmed"));
                if arm {
                    Ok(Process3dCommand::ArmDeburringMachineEdgeChamfer(arm_deburring_machine_edge_chamfer::ArmDeburringMachineEdgeChamfer{machine_id,capability_id,
                        support_min:support_min.unwrap_or([0.;3]),support_max:support_max.unwrap_or([0.;3]),travel_min:travel_min.unwrap_or([0.;3]),travel_max:travel_max.unwrap_or([0.;3]),locked,guarded,extraction_confirmed:extraction_confirmed&&support_min.is_some()&&support_max.is_some()&&travel_min.is_some()&&travel_max.is_some()}))
                } else {
                    Ok(Process3dCommand::AddDeburringMachineEdgeChamfer(add_deburring_machine_edge_chamfer::AddDeburringMachineEdgeChamfer{machine_id,capability_id,
                        position:position()?,
                        support_min:support_min.ok_or_else(||process3d_action_fault(action,"requires a finite support minimum"))?,
                        support_max:support_max.ok_or_else(||process3d_action_fault(action,"requires a finite support maximum"))?,travel_min:travel_min.ok_or_else(||process3d_action_fault(action,"requires a finite travel minimum"))?,travel_max:travel_max.ok_or_else(||process3d_action_fault(action,"requires a finite travel maximum"))?,locked,guarded,extraction_confirmed}))
                }
            }
`+anchor);
});
const fmt=process.env.SEMIO_PLACEMENT_RUSTFMT??Bun.which("rustfmt");
assert(fmt,"Resolve pinned rustfmt with repo tools exec --light rustup first.");
for(const [path,,after] of plannedEdits) {
    const result=Bun.spawnSync([fmt,"--edition","2024","--config","skip_children=true","--emit","stdout"],{stdin:Buffer.from(after),stdout:"ignore",stderr:"pipe"});
    assert.equal(result.exitCode,0,path+" "+result.stderr.toString());
}
export {plannedEdits};
