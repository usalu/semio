import assert from "node:assert/strict";
import {resolve} from "node:path";
const root="✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/";
const prefix=globalThis.surfaceGrindPrefix??new Map();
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
const commands=`/// 🪣️ Commits a certified calibrated surface pass over a selected concrete slab.
pub mod add_concrete_surface_grind {
    use super::*;
    use semio_s_artifact_process_process3d_model::snapshot::{MeasureRecipe,process_working_scene_from_snapshot};

    #[derive(Clone,Debug,PartialEq,ToValue,FromValue,semio_framework_dsl_record_derive::DslRecord,semio_framework_value::RetireOwned)]
    #[dsl(keyword="add-concrete-surface-grind")]
    pub struct AddConcreteSurfaceGrind {
        pub machine_id:String, pub capability_id:String, pub position:[f64;3], pub feed_length:f64,
        pub platform_min:[f64;3], pub platform_max:[f64;3], pub supported:bool, pub extraction_confirmed:bool,
    }
    pub fn handle(p:&AddConcreteSurfaceGrind,doc:&ArtifactView<'_,Process3dSnapshot>,cfg:&ConfigView<'_,Process3dConfig>,ctx:&mut semio_s_artifact_process_process3d_kit::Process3dDispatchCtx)->Result<Emit<Process3dMutation,Process3dConfigMutation>,Fault> {
        let invalid=||Fault::new(semio_plugin::FaultOrigin::App,semio_plugin::FaultCode::new("process3d.surface-grind.invalid"),if ctx.labels().is_de(){"Betonplatte, Auflage und Absaugung prüfen."}else{"Check the concrete slab, support and extraction."});
        if ctx.interaction.ids.len()!=1 || !p.supported || !p.extraction_confirmed {return Err(invalid())}
        crate::world::validate_position("addConcreteSurfaceGrind",p.position)?;
        let snapshot=doc.snapshot;
        let (machine,capability)=find_capability(&snapshot.workshop,&p.machine_id,&p.capability_id).ok_or_else(invalid)?;
        if !matches!(capability.recipe,MeasureRecipe::ConcreteSurfaceGrind{..}) {return Err(invalid())}
        let input=semio_s_artifact_process_process3d_kit::piece_actions::placement_input(snapshot,&ctx.interaction.ids);
        let mut measure=measure_for_capability(capability,None);
        let ProcessMeasure::ConcreteSurfaceGrind{platform_min,platform_max,supported,extraction_confirmed,start,end,..}=&mut measure else{return Err(invalid())};
        (*platform_min,*platform_max,*supported,*extraction_confirmed)=(p.platform_min,p.platform_max,p.supported,p.extraction_confirmed);
        *start=[0.0;3];*end=[p.feed_length,0.0,0.0];
        let mut step=ProcessStep{id:next_step_id(snapshot),label:capability.label.resolve(ctx.locale()).to_owned(),input,enabled:true,origin:Some(StepOrigin{machine_id:machine.id.clone(),capability_id:capability.id.clone()}),measure};
        let scene=process_working_scene_from_snapshot(snapshot);
        let cursor=insert_step_index(snapshot,&step,cfg.snapshot.resolved_up_to);
        let (resolved,plan)=semio_s_artifact_process_process3d_inferences::surface_grind_placement_at(&scene,cursor,&step.input,step.measure,p.position).map_err(|_|invalid())?;
        let mut outcomes=parameter_range_outcomes(capability);
        outcomes.extend(evaluate_capability(capability,&semio_s_artifact_process_process3d_inferences::surface_grind_rule_context(&plan)));
        if blocks(&outcomes){return Err(invalid())}
        step.measure=resolved;
        insert_step_emit(snapshot,cfg.snapshot,step)
    }
}

/// 🧴️ Binds the grinder support and extraction attestations to the selected slab.
pub mod arm_concrete_surface_grind {
    use super::*;
    use semio_s_artifact_process_process3d_model::snapshot::MeasureRecipe;

    #[derive(Clone,Debug,PartialEq,ToValue,FromValue,semio_framework_dsl_record_derive::DslRecord,semio_framework_value::RetireOwned)]
    #[dsl(keyword="arm-concrete-surface-grind")]
    pub struct ArmConcreteSurfaceGrind {
        pub machine_id:String, pub capability_id:String, pub feed_length:f64, pub platform_min:[f64;3], pub platform_max:[f64;3],
        pub supported:bool, pub extraction_confirmed:bool,
    }
    impl ArmConcreteSurfaceGrind {
        pub fn valid_witness(&self)->bool {
            self.supported&&self.extraction_confirmed&&self.feed_length.is_finite()&&self.feed_length>0.0&&(0..3).all(|i|self.platform_min[i].is_finite()&&self.platform_max[i].is_finite()&&self.platform_max[i]>self.platform_min[i])
        }
    }
    pub fn handle(p:&ArmConcreteSurfaceGrind,doc:&ArtifactView<'_,Process3dSnapshot>,cfg:&ConfigView<'_,Process3dConfig>,ctx:&mut semio_s_artifact_process_process3d_kit::Process3dDispatchCtx)->Result<Emit<Process3dMutation,Process3dConfigMutation>,Fault> {
        if ctx.interaction.ids.len()!=1||!p.valid_witness()||!find_capability(&doc.snapshot.workshop,&p.machine_id,&p.capability_id).is_some_and(|(_,cap)|matches!(cap.recipe,MeasureRecipe::ConcreteSurfaceGrind{..})) {return Ok(Emit::default())}
        crate::world::place_capability::handle(&crate::world::place_capability::PlaceCapability{machine_id:p.machine_id.clone(),capability_id:p.capability_id.clone()},doc,cfg,ctx)
    }
}

`;
await edit("🎮️commands/🪜️step/🦀️.rs",s=>{
    const marker="/// 🛞️ Commits a full-depth pass with two explicitly assumed wheel-support strips.";
    s=once(s,marker,commands+marker);
    const anchor=s.split("\n").find(x=>x.includes("MeasureRecipe::FloorSawCrosscut")&&x.includes("process3d.floor-saw.invalid"));
    s=once(s,anchor,anchor+`\n        if matches!(&capability.recipe,semio_s_artifact_process_process3d_model::snapshot::MeasureRecipe::ConcreteSurfaceGrind { .. }) {return Err(Fault::new(semio_plugin::FaultOrigin::App,semio_plugin::FaultCode::new("process3d.surface-grind.invalid"),if ctx.labels().is_de(){"Auflage, Absaugung und Vorschub angeben."}else{"Provide support, extraction and a grinding position."}));}`);
    const protectedMeasure=" | ProcessMeasure::FloorSawCrosscut { .. }";
    s=once(s,protectedMeasure," | ProcessMeasure::ConcreteSurfaceGrind { .. }"+protectedMeasure);
    const clip=s.split("\n").find(x=>x.includes("Floor saw")&&x.includes("ClipboardError"));
    if(clip)s=once(s,clip,clip+`\n        if copied.iter().any(|step|matches!(step.measure,ProcessMeasure::ConcreteSurfaceGrind { .. })) {return Err(ClipboardError::ParseFailed("Surface grinding requires a new slab and support witness".into()));}`);
    return s;
});
await edit("🦀️.rs",s=>{
    const importAnchor="add_floor_saw_crosscut, arm_floor_saw_crosscut,";
    s=once(s,importAnchor,importAnchor+" add_concrete_surface_grind, arm_concrete_surface_grind,");
    return inject(s,'as "add-sliding-miter" => add_sliding_miter::AddSlidingMiter,',`        "addConcreteSurfaceGrind" as "add-concrete-surface-grind" => add_concrete_surface_grind::AddConcreteSurfaceGrind,
        "armConcreteSurfaceGrind" as "arm-concrete-surface-grind" => arm_concrete_surface_grind::ArmConcreteSurfaceGrind,`);
});
await edit("🪟️editor-impl/🦀️.rs",s=>{
    const anchor='            "addDiamondPowerCrosscut" => {';
    return once(s,anchor,`            "addConcreteSurfaceGrind" | "armConcreteSurfaceGrind" => {
                let arm=action=="armConcreteSurfaceGrind";
                let point3=|key:&str|vec3_field(key).filter(|p|p.iter().all(|v|v.is_finite()));
                let checked=|key:&str|matches!(field(key),Some(DslValue::Bool(true)));
                let machine_id=if arm{string_field("machineId").unwrap_or_default()}else{required_text(&["machineId"])?};
                let capability_id=if arm{string_field("capabilityId").unwrap_or_default()}else{required_text(&["capabilityId"])?};
                let (platform_min,platform_max)=(point3("platformMin"),point3("platformMax"));
                let (supported,extraction_confirmed)=(checked("supported"),checked("extractionConfirmed"));
                let feed_length=number_field("feedLength").filter(|v|v.is_finite()).unwrap_or(0.0);
                if arm {
                    Ok(Process3dCommand::ArmConcreteSurfaceGrind(arm_concrete_surface_grind::ArmConcreteSurfaceGrind{machine_id,capability_id,feed_length,
                        platform_min:platform_min.unwrap_or([0.;3]),platform_max:platform_max.unwrap_or([0.;3]),supported,extraction_confirmed:extraction_confirmed&&platform_min.is_some()&&platform_max.is_some()}))
                } else {
                    Ok(Process3dCommand::AddConcreteSurfaceGrind(add_concrete_surface_grind::AddConcreteSurfaceGrind{machine_id,capability_id,feed_length,
                        position:position()?,
                        platform_min:platform_min.ok_or_else(||process3d_action_fault(action,"requires a finite support minimum"))?,
                        platform_max:platform_max.ok_or_else(||process3d_action_fault(action,"requires a finite support maximum"))?,supported,extraction_confirmed}))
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
