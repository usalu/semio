import fs from 'node:fs/promises';import crypto from 'node:crypto';import {createTwoFilesPatch} from 'diff';
const root='/Users/ueli/Documents/semio/',base='✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/',rep=(s,a,z)=>{if(s.split(a).length!==2)throw Error('anchor: '+a);return s.replace(a,z)};let files=new Map(),before=new Map();async function edit(n,fn){let p=base+n,s=await fs.readFile(root+p,'utf8');before.set(p,s);files.set(p,fn(s))}
await edit('🎮️commands/🪜️step/🦀️.rs',s=>{
 let guard='        if matches!(&capability.recipe, semio_s_artifact_process_process3d_model::snapshot::MeasureRecipe::RoutedPass { .. }';s=rep(s,guard,'        if matches!(&capability.recipe,semio_s_artifact_process_process3d_model::snapshot::MeasureRecipe::PlungeGroove { .. }) {return Err(Fault::new(semio_plugin::FaultOrigin::App,semio_plugin::FaultCode::new("process3d.plunge.required"),ctx.labels().plunge_invalid.as_str().to_owned()));}\n'+guard);
 let a='/// 🏗️ Introduces a separate rectangular blank without fusing it to the active member.';
 let module=`/// 🪚️ An exact stopped circular-saw pass on the selected timber member.
pub mod add_plunge_groove {
    use super::*;
    #[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "add-plunge-groove")]
    pub struct AddPlungeGroove { pub machine_id:String, pub capability_id:String, pub start:[f64;3], pub end:[f64;3] }

    /// ➕️ Validates the selected replay prefix, tool and both world-space picks before one edit.
    pub fn handle(payload:&AddPlungeGroove,doc:&ArtifactView<'_,Process3dSnapshot>,cfg:&ConfigView<'_,Process3dConfig>,ctx:&mut semio_s_artifact_process_process3d_kit::Process3dDispatchCtx)->Result<Emit<Process3dMutation,Process3dConfigMutation>,Fault> {
        let snapshot=doc.snapshot;
        let (machine,capability)=find_capability(&snapshot.workshop,&payload.machine_id,&payload.capability_id).ok_or_else(||Fault::new(semio_plugin::FaultOrigin::App,semio_plugin::FaultCode::new("process3d.plunge.invalid"),ctx.labels().plunge_invalid.as_str().to_owned()))?;
        if !matches!(capability.recipe,semio_s_artifact_process_process3d_model::snapshot::MeasureRecipe::PlungeGroove { .. }) {return Err(Fault::new(semio_plugin::FaultOrigin::App,semio_plugin::FaultCode::new("process3d.plunge.invalid"),ctx.labels().plunge_invalid.as_str().to_owned()));}
        let input=semio_s_artifact_process_process3d_kit::piece_actions::placement_input(snapshot,&ctx.interaction.ids);
        let measure=measure_for_capability(capability,None);
        let mut step=ProcessStep {id:next_step_id(snapshot),label:capability.label.resolve(ctx.locale()).to_owned(),input,enabled:true,origin:Some(StepOrigin {machine_id:machine.id.clone(),capability_id:capability.id.clone()}),measure};
        let scene=semio_s_artifact_process_process3d_model::snapshot::process_working_scene_from_snapshot(snapshot);
        let cursor=insert_step_index(snapshot,&step,cfg.snapshot.resolved_up_to);
        let (measure,_,plan)=semio_s_artifact_process_process3d_inferences::plunge_placement_at(&scene,cursor,&step.input,step.measure,[payload.start,payload.end])
            .map_err(|error|Fault::new(semio_plugin::FaultOrigin::App,semio_plugin::FaultCode::new("process3d.plunge.invalid"),error.to_string()))?;
        let mut outcomes=parameter_range_outcomes(capability);
        outcomes.extend(evaluate_capability(capability,&semio_s_artifact_process_process3d_inferences::plunge_rule_context(&plan)));
        if blocks(&outcomes) {outcomes.retain(|outcome|outcome.severity==RuleSeverity::Error);return Err(Fault::new(semio_plugin::FaultOrigin::App,semio_plugin::FaultCode::new("process3d.plunge.stock-limit"),outcome_reason(&outcomes,ctx.locale())));}
        step.measure=measure;
        insert_step_emit(snapshot,cfg.snapshot,step)
    }
}

`;return rep(s,a,module+a)});
await edit('🫧️transient/👆️placement/🦀️.rs',s=>{let a='            Process3dCommand::WorldPointerDown(payload) if utility == chosen_utility && previous.anchor.is_none() && previous.capability().and_then(|(m, c)| semio_s_artifact_process_process3d_inferences::find_capability(&input.snapshot.workshop, m, c)).is_some_and(|(_, c)| matches!(c.recipe, semio_s_artifact_process_process3d_model::snapshot::MeasureRecipe::RoutedPass { .. })) => {';let z=`            Process3dCommand::WorldPointerDown(payload) if utility == chosen_utility && previous.anchor.is_none() && previous.capability().and_then(|(m,c)|semio_s_artifact_process_process3d_inferences::find_capability(&input.snapshot.workshop,m,c)).is_some_and(|(_,c)|matches!(c.recipe,semio_s_artifact_process_process3d_model::snapshot::MeasureRecipe::PlungeGroove { .. })) => {
                if !payload.position.iter().all(|value|value.is_finite()) {return Ok(ArtifactCommandWorkStep::Complete(emit));}
                PlacementHover {anchor:Some(payload.position),position:Some(payload.position),..previous.clone()}
            }
`;return rep(s,a,z+a)});
await edit('🧵️retained-commands/🦀️.rs',s=>{
 let a='    "addRoutedPass",';s=rep(s,a,a+'\n    "addPlungeGroove",');
 a='            if semio_s_artifact_process_process3d_inferences::find_capability(&snapshot.workshop, machine, capability).is_some_and(|(_, c)| matches!(c.recipe, semio_s_artifact_process_process3d_model::snapshot::MeasureRecipe::RoutedPass { .. })) {';
 let z=`            if semio_s_artifact_process_process3d_inferences::find_capability(&snapshot.workshop,machine,capability).is_some_and(|(_,c)|matches!(c.recipe,semio_s_artifact_process_process3d_model::snapshot::MeasureRecipe::PlungeGroove { .. })) {
                let Some(start)=hover.anchor() else{return Ok(Emit::default());};
                let command=step::add_plunge_groove::AddPlungeGroove {machine_id:machine.into(),capability_id:capability.into(),start,end:payload.position};
                let Ok(mut emit)=step::add_plunge_groove::handle(&command,&doc,&cfg,&mut ctx) else{return Ok(Emit::default());};
                emit.config_mutations.extend(workpiece::utility_request_mutation(ctx.view_state().ok(),config,"select"));
                return Ok(emit);
            }
`;s=rep(s,a,z+a);
 a='        semio_plugin::ArtifactToolPublicationContract { tool_id: "addRoutedPass", lanes: &[semio_plugin::ArtifactToolPublicationLane::Artifact, semio_plugin::ArtifactToolPublicationLane::Config] },';return rep(s,a,a+'\n        semio_plugin::ArtifactToolPublicationContract { tool_id: "addPlungeGroove", lanes: &[semio_plugin::ArtifactToolPublicationLane::Artifact, semio_plugin::ArtifactToolPublicationLane::Config] },')});
await edit('🎮️commands/🌍️world/🦀️.rs',s=>{let a='        let utility = ctx.active_utility()?;';let z='        if chosen.and_then(|(m,c)|semio_s_artifact_process_process3d_inferences::find_capability(&fixture.workshop,m,c)).is_some_and(|(_,c)|matches!(c.recipe,semio_s_artifact_process_process3d_model::snapshot::MeasureRecipe::PlungeGroove { .. })) {return Ok(Emit::default());}\n';return rep(s,a,z+a)});
await edit('🦀️.rs',s=>{
 s=rep(s,'use step::{add_routed_pass,','use step::{add_plunge_groove, add_routed_pass,');
 let a='        "moveMember" as "move-member" => move_member::MoveMember,';s=rep(s,a,a+'\n        "addPlungeGroove" as "add-plunge-groove" => add_plunge_groove::AddPlungeGroove,');
 a='            "addRoutedPass" | "placeMember" | "moveMember" =>';s=rep(s,a,'            "addPlungeGroove" | "addRoutedPass" | "placeMember" | "moveMember" =>');
 a='            .command(internal_command("addRoutedPass", LocalizedLabel::native("Add Routed Pass", "Fräsbahn hinzufügen"), "document", ActionKind::Mutation))';s=rep(s,a,a+'\n            .command(internal_command("addPlungeGroove", LocalizedLabel::native("Add Stopped Groove", "Tauch-Nut hinzufügen"), "document", ActionKind::Mutation))');
 a='            .command_args("addRoutedPass", vec![';let z=`            .command_args("addPlungeGroove", vec![
                ActionArgDef::text("machineId", LocalizedLabel::native("Machine", "Maschine")).required(),
                ActionArgDef::text("capabilityId", LocalizedLabel::native("Capability", "Fähigkeit")).required(),
                ActionArgDef::vector("start", LocalizedLabel::native("Start", "Anfang"), 3).required(),
                ActionArgDef::vector("end", LocalizedLabel::native("End", "Ende"), 3).required(),
            ])
`;s=rep(s,a,z+a);
 a='            .action_describe("addRoutedPass",';return rep(s,a,'            .action_describe("addPlungeGroove", LocalizedLabel::native("Cuts a stopped groove between two points on a timber face.", "Schneidet eine Tauch-Nut zwischen zwei Punkten auf einer Holzoberfläche."))\n'+a)});
await edit('🪟️editor-impl/🦀️.rs',s=>{let a='            "addRoutedPass" => {';let z=`            "addPlungeGroove" => {
                let point = |key| field(key).and_then(DslValue::as_array).and_then(|values| {
                    let [x,y,z]=values else{return None;};
                    Some([x.as_f64()?,y.as_f64()?,z.as_f64()?]).filter(|coords|coords.iter().all(|value|value.is_finite()))
                }).ok_or_else(||process3d_action_fault(action,format!("requires three finite numbers in '{key}'")));
                Ok(Process3dCommand::AddPlungeGroove(add_plunge_groove::AddPlungeGroove {
                    machine_id:required_text(&["machineId"])?,capability_id:required_text(&["capabilityId"])?,start:point("start")?,end:point("end")?,
                }))
            }
`;return rep(s,a,z+a)});
await edit('🗣️terminology/🦀️.rs',s=>{
 let a='        dado_cut: native_en "Dado Groove",';let i=s.indexOf(a);if(i<0)throw Error('labels');let z=`        plunge_groove: native_en "Stopped Groove", native_de "Tauch-Nut", reuse_en "Stopped Groove", reuse_de "Tauch-Nut";
        plunge_pick_start: native_en "Choose the groove start on the timber face", native_de "Nutanfang auf der Holzoberfläche wählen", reuse_en "Choose the groove start on the timber face", reuse_de "Nutanfang auf der Holzoberfläche wählen";
        plunge_pick_end: native_en "Choose the groove end on the same face", native_de "Nutende auf derselben Oberfläche wählen", reuse_en "Choose the groove end on the same face", reuse_de "Nutende auf derselben Oberfläche wählen";
        plunge_invalid: native_en "Choose two points within the saw's safe travel", native_de "Zwei Punkte innerhalb des sicheren Sägewegs wählen", reuse_en "Choose two points within the saw's safe travel", reuse_de "Zwei Punkte innerhalb des sicheren Sägewegs wählen";
`;s=s.slice(0,i)+z+s.slice(i);
 a='        semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure::DadoCut { .. } => "circle",';s=rep(s,a,a+'\n        semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure::PlungeGroove { .. } => "circle",');
 a='        semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure::DadoCut { .. } => labels.dado_cut,';return rep(s,a,a+'\n        semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure::PlungeGroove { .. } => labels.plunge_groove,')});
let out='',anchors={};for(let [n,after] of files){let old=before.get(n);out+=createTwoFilesPatch('a/'+n,'b/'+n,old,after,'','',{context:3});anchors[n]=crypto.createHash('sha256').update(old).digest('hex')}
await fs.writeFile(new URL('./plunge-editor-primary.patch',import.meta.url),out);await fs.writeFile(new URL('./plunge-editor-primary-anchors.json',import.meta.url),JSON.stringify(anchors,null,2)+'\n');console.log('Staged groove editor primary '+files.size+' files');
