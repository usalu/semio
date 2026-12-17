import assert from "node:assert/strict";
import {resolve} from "node:path";
const root="✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/";
const prefix=globalThis.finishingOilPrefix??new Map();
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
const commands=`/// 🪣️ Commits a certified oil pad application and wipe-off over a selected timber member.
pub mod add_finishing_booth_oil_wipe {
    use super::*;
    use semio_s_artifact_process_process3d_model::snapshot::{MeasureRecipe,process_working_scene_from_snapshot};

    #[derive(Clone,Debug,PartialEq,ToValue,FromValue,semio_framework_dsl_record_derive::DslRecord,semio_framework_value::RetireOwned)]
    #[dsl(keyword="add-finishing-booth-oil-wipe")]
    pub struct AddFinishingBoothOilWipe {
        pub machine_id:String, pub capability_id:String, pub position:[f64;3],
        pub support_min:[f64;3], pub support_max:[f64;3], pub dry:bool, pub dust_free:bool, pub ventilation:bool,
    }
    pub fn handle(p:&AddFinishingBoothOilWipe,doc:&ArtifactView<'_,Process3dSnapshot>,cfg:&ConfigView<'_,Process3dConfig>,ctx:&mut semio_s_artifact_process_process3d_kit::Process3dDispatchCtx)->Result<Emit<Process3dMutation,Process3dConfigMutation>,Fault> {
        let invalid=||Fault::new(semio_plugin::FaultOrigin::App,semio_plugin::FaultCode::new("process3d.finishing-oil.invalid"),if ctx.labels().is_de(){"Holzoberfläche, Auflage und Belüftung prüfen."}else{"Check the timber surface, support and ventilation."});
        if ctx.interaction.ids.len()!=1 || !p.dry || !p.dust_free || !p.ventilation {return Err(invalid())}
        crate::world::validate_position("addFinishingBoothOilWipe",p.position)?;
        let snapshot=doc.snapshot;
        let (machine,capability)=find_capability(&snapshot.workshop,&p.machine_id,&p.capability_id).ok_or_else(invalid)?;
        if !matches!(capability.recipe,MeasureRecipe::FinishingBoothOilWipe{..}) {return Err(invalid())}
        let input=semio_s_artifact_process_process3d_kit::piece_actions::placement_input(snapshot,&ctx.interaction.ids);
        let mut measure=measure_for_capability(capability,None);
        let ProcessMeasure::FinishingBoothOilWipe{support_min,support_max,dry,dust_free,ventilation,..}=&mut measure else{return Err(invalid())};
        (*support_min,*support_max,*dry,*dust_free,*ventilation)=(p.support_min,p.support_max,p.dry,p.dust_free,p.ventilation);
        let mut step=ProcessStep{id:next_step_id(snapshot),label:capability.label.resolve(ctx.locale()).to_owned(),input,enabled:true,origin:Some(StepOrigin{machine_id:machine.id.clone(),capability_id:capability.id.clone()}),measure};
        let scene=process_working_scene_from_snapshot(snapshot);
        let cursor=insert_step_index(snapshot,&step,cfg.snapshot.resolved_up_to);
        let (resolved,plan)=semio_s_artifact_process_process3d_inferences::finishing_oil_placement_at(&scene,cursor,&step.input,step.measure,p.position).map_err(|_|invalid())?;
        let mut outcomes=parameter_range_outcomes(capability);
        outcomes.extend(evaluate_capability(capability,&semio_s_artifact_process_process3d_inferences::finishing_oil_rule_context(&plan)));
        if blocks(&outcomes){return Err(invalid())}
        step.measure=resolved;
        insert_step_emit(snapshot,cfg.snapshot,step)
    }
}

/// 🧴️ Binds the oil station’s support and surface confirmations to the selected member.
pub mod arm_finishing_booth_oil_wipe {
    use super::*;
    use semio_s_artifact_process_process3d_model::snapshot::MeasureRecipe;

    #[derive(Clone,Debug,PartialEq,ToValue,FromValue,semio_framework_dsl_record_derive::DslRecord,semio_framework_value::RetireOwned)]
    #[dsl(keyword="arm-finishing-booth-oil-wipe")]
    pub struct ArmFinishingBoothOilWipe {
        pub machine_id:String, pub capability_id:String, pub support_min:[f64;3], pub support_max:[f64;3],
        pub dry:bool, pub dust_free:bool, pub ventilation:bool,
    }
    impl ArmFinishingBoothOilWipe {
        pub fn valid_witness(&self)->bool {
            self.dry&&self.dust_free&&self.ventilation&&(0..3).all(|i|self.support_min[i].is_finite()&&self.support_max[i].is_finite()&&self.support_max[i]>self.support_min[i])
        }
    }
    pub fn handle(p:&ArmFinishingBoothOilWipe,doc:&ArtifactView<'_,Process3dSnapshot>,cfg:&ConfigView<'_,Process3dConfig>,ctx:&mut semio_s_artifact_process_process3d_kit::Process3dDispatchCtx)->Result<Emit<Process3dMutation,Process3dConfigMutation>,Fault> {
        if ctx.interaction.ids.len()!=1||!p.valid_witness()||!find_capability(&doc.snapshot.workshop,&p.machine_id,&p.capability_id).is_some_and(|(_,cap)|matches!(cap.recipe,MeasureRecipe::FinishingBoothOilWipe{..})) {return Ok(Emit::default())}
        crate::world::place_capability::handle(&crate::world::place_capability::PlaceCapability{machine_id:p.machine_id.clone(),capability_id:p.capability_id.clone()},doc,cfg,ctx)
    }
}

`;
await edit("🎮️commands/🪜️step/🦀️.rs",s=>{
    const marker="/// 🛞️ Commits a full-depth pass with two explicitly assumed wheel-support strips.";
    s=once(s,marker,commands+marker);
    const anchor=s.split("\n").find(x=>x.includes("MeasureRecipe::FloorSawCrosscut")&&x.includes("process3d.floor-saw.invalid"));
    s=once(s,anchor,anchor+`\n        if matches!(&capability.recipe,semio_s_artifact_process_process3d_model::snapshot::MeasureRecipe::FinishingBoothOilWipe { .. }) {return Err(Fault::new(semio_plugin::FaultOrigin::App,semio_plugin::FaultCode::new("process3d.finishing-oil.invalid"),if ctx.labels().is_de(){"Auflage, Belüftung und Ölfläche angeben."}else{"Provide support, ventilation and an oiling position."}));}`);
    const protectedMeasure=" | ProcessMeasure::FloorSawCrosscut { .. }";
    s=once(s,protectedMeasure," | ProcessMeasure::FinishingBoothOilWipe { .. }"+protectedMeasure);
    const clip=s.split("\n").find(x=>x.includes("Floor saw")&&x.includes("ClipboardError"));
    if(clip)s=once(s,clip,clip+`\n        if copied.iter().any(|step|matches!(step.measure,ProcessMeasure::FinishingBoothOilWipe { .. })) {return Err(ClipboardError::ParseFailed("Oil finishing requires a new timber and support witness".into()));}`);
    return s;
});
await edit("🦀️.rs",s=>{
    const importAnchor="add_floor_saw_crosscut, arm_floor_saw_crosscut,";
    s=once(s,importAnchor,importAnchor+" add_finishing_booth_oil_wipe, arm_finishing_booth_oil_wipe,");
    return inject(s,'as "add-sliding-miter" => add_sliding_miter::AddSlidingMiter,',`        "addFinishingBoothOilWipe" as "add-finishing-booth-oil-wipe" => add_finishing_booth_oil_wipe::AddFinishingBoothOilWipe,
        "armFinishingBoothOilWipe" as "arm-finishing-booth-oil-wipe" => arm_finishing_booth_oil_wipe::ArmFinishingBoothOilWipe,`);
});
await edit("🪟️editor-impl/🦀️.rs",s=>{
    const anchor='            "addDiamondPowerCrosscut" => {';
    return once(s,anchor,`            "addFinishingBoothOilWipe" | "armFinishingBoothOilWipe" => {
                let arm=action=="armFinishingBoothOilWipe";
                let point3=|key:&str|vec3_field(key).filter(|p|p.iter().all(|v|v.is_finite()));
                let checked=|key:&str|matches!(field(key),Some(DslValue::Bool(true)));
                let machine_id=if arm{string_field("machineId").unwrap_or_default()}else{required_text(&["machineId"])?};
                let capability_id=if arm{string_field("capabilityId").unwrap_or_default()}else{required_text(&["capabilityId"])?};
                let (support_min,support_max)=(point3("supportMin"),point3("supportMax"));
                let (dry,dust_free,ventilation)=(checked("dry"),checked("dustFree"),checked("ventilation"));
                if arm {
                    Ok(Process3dCommand::ArmFinishingBoothOilWipe(arm_finishing_booth_oil_wipe::ArmFinishingBoothOilWipe{machine_id,capability_id,
                        support_min:support_min.unwrap_or([0.;3]),support_max:support_max.unwrap_or([0.;3]),dry,dust_free,ventilation:ventilation&&support_min.is_some()&&support_max.is_some()}))
                } else {
                    Ok(Process3dCommand::AddFinishingBoothOilWipe(add_finishing_booth_oil_wipe::AddFinishingBoothOilWipe{machine_id,capability_id,
                        position:position()?,
                        support_min:support_min.ok_or_else(||process3d_action_fault(action,"requires a finite support minimum"))?,
                        support_max:support_max.ok_or_else(||process3d_action_fault(action,"requires a finite support maximum"))?,dry,dust_free,ventilation}))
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
