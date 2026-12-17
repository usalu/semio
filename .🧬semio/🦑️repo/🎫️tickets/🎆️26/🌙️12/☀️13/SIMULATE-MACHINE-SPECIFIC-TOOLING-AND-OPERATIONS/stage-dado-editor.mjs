import assert from "node:assert/strict";
import { readFile,writeFile } from "node:fs/promises";
const root="✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/", changes=[];
async function edit(part, edits) {
 const file=root+part; const before=await readFile(file,"utf8");let after=before;
 for(const [a,z] of edits){assert.equal(after.split(a).length,2,file+" "+a);after=after.replace(a,z);}
 changes.push([file,before,after]);
}
const cut="ProcessMeasure::DadoCut { .. }";
await edit("🎭️modes/✏️edit/🪟️windows/🪚️workpiece/👆️placement/🦀️.rs",[
["ProcessMeasure::BlindRivet { .. } | ProcessMeasure::TwistDrill { .. }) { None }",
 "ProcessMeasure::BlindRivet { .. } | ProcessMeasure::TwistDrill { .. } | "+cut+") { None }"],
["MeasureRecipe::BlindRivet { .. } | MeasureRecipe::TwistDrill { .. })",
 "MeasureRecipe::BlindRivet { .. } | MeasureRecipe::TwistDrill { .. } | MeasureRecipe::DadoCut { .. })"],
["        ProcessMeasure::PlaceMember { .. } | ProcessMeasure::MoveMember { .. } => None,",
 "        ProcessMeasure::PlaceMember { .. } | ProcessMeasure::MoveMember { .. } => None,\n        ProcessMeasure::DadoCut { radius,width,exposure,.. } => Some([*radius,*width,*exposure]),"],
["ProcessMeasure::TwistDrill { .. } | ProcessMeasure::MoveMember { .. } => return None,",
 "ProcessMeasure::TwistDrill { .. } | ProcessMeasure::MoveMember { .. } | "+cut+" => return None,"],
["/// 🌀️ Shows the full-diameter shaft",`/// 🪚️ Fits the fence line to the chosen revision at the window's current replay cursor.
pub fn selected_dado(
    snapshot: &Process3dSnapshot, cursor: Option<usize>, selected: &[String], measure: ProcessMeasure, position: [f64;3],
) -> Option<(ProcessMeasure,semio_s_artifact_process_process3d_inferences::dado::DadoPlan)> {
    use semio_s_artifact_process_process3d_model::snapshot::{piece_producer,process_working_scene_from_snapshot};
    let scene = process_working_scene_from_snapshot(snapshot);
    let input = semio_s_artifact_process_process3d_kit::piece_actions::placement_input(snapshot,selected);
    let producer = piece_producer(&input).and_then(|(id,_)| scene.steps.iter().position(|step| step.id==id)).map_or(0,|i|i+1);
    let cursor = cursor.unwrap_or(scene.steps.len()).min(scene.steps.len()).max(producer);
    semio_s_artifact_process_process3d_inferences::dado_placement_at(&scene,cursor,&input,measure,position).ok()
}

/// 🛤️ Shows the circular cutter at both ends of its motion and the resulting underside groove.
pub fn dado_ghost_json(plan: &semio_s_artifact_process_process3d_inferences::dado::DadoPlan, radius: f64, state: &str) -> String {
    let point = |p:[f64;3]| DslValue::Array(p.into_iter().map(DslValue::float).collect());
    let segment = |from,to| DslValue::object([
        ("kind".into(),DslValue::String("segment".into())),("role".into(),DslValue::String("dadoStack".into())),
        ("state".into(),DslValue::String(state.into())),("from".into(),point(from)),("to".into(),point(to)),
    ]);
    let [min,max] = plan.groove;
    let wheel = |center:[f64;3],side:f64,phase:u32| {
        let angle = std::f64::consts::TAU * f64::from(phase)/24.0;
        [center[0]+radius*angle.cos(),side,center[2]+radius*angle.sin()]
    };
    let mut objects = Vec::new();
    for center in plan.blade_centers {
        for side in [min[1],max[1]] {
            objects.extend((0..24).map(|phase|segment(wheel(center,side,phase),wheel(center,side,phase+1))));
        }
    }
    for y in [min[1],max[1]] {
        for z in [min[2],max[2]] { objects.push(segment([min[0],y,z],[max[0],y,z])); }
    }
    semio_framework_pack_json::to_json_string(&DslValue::Array(objects))
}

/// 🌀️ Shows the full-diameter shaft`],
]);
await edit("🎭️modes/✏️edit/🪟️windows/🪚️workpiece/🦀️.rs",[
["    let twist_ghost = assessment",`    let dado_ghost = assessment.as_mut().and_then(|assessment| {
        let semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure::DadoCut { radius, .. } = &assessment.measure else { return None; };
        let radius = *radius;
        if assessment.preview.state == semio_s_artifact_process_process3d_panels::preview::PreviewState::Blocked { return None; }
        match placement::selected_dado(snapshot,config.resolved_up_to,selected_ids,assessment.measure.clone(),position?) {
            Some((measure,plan)) => {
                assessment.measure = measure;
                Some(placement::dado_ghost_json(&plan,radius,assessment.preview.state.slug()))
            }
            None => {
                use semio_s_artifact_process_process3d_model::snapshot::{CatalogText,Comparison,ParameterUnit,RuleSeverity};
                assessment.preview.state = semio_s_artifact_process_process3d_panels::preview::PreviewState::Blocked;
                assessment.preview.outcomes.push(semio_s_artifact_process_process3d_inferences::RuleOutcome {
                    rule_id:"dado-travel".into(),severity:RuleSeverity::Error,passed:false,has_comparison:false,
                    actual:0.0,required:0.0,comparison:Comparison::AtLeast,unit:ParameterUnit::Length,
                    message:CatalogText::new("Choose a clear fence line on timber within the table travel.","Eine freie Anschlaglinie auf Holz im Tischverfahrweg wählen."),
                });
                None
            }
        }
    });
    let twist_ghost = assessment`],
[".or(twist_ghost).or(bend_ghost)",".or(twist_ghost).or(dado_ghost).or(bend_ghost)"],
]);
await edit("🎮️commands/🌍️world/🦀️.rs",[
["        let step = step.and_then(|step| {","        let step = step.and_then(|mut step| {"],
["| ProcessMeasure::TwistDrill { .. }) { return Some(step); }","| ProcessMeasure::TwistDrill { .. } | "+cut+") { return Some(step); }"],
["            if matches!(step.measure, ProcessMeasure::TwistDrill { .. }) {",`            if matches!(step.measure, ProcessMeasure::DadoCut { .. }) {
                let (measure,_) = semio_s_artifact_process_process3d_inferences::dado_placement_at(&scene,cursor,&step.input,step.measure,payload.position).ok()?;
                step.measure = measure;
                return Some(step);
            }
            if matches!(step.measure, ProcessMeasure::TwistDrill { .. }) {`],
]);
await edit("🎮️commands/🪜️step/🦀️.rs",[
["        if twist && payload.position.is_none()", `        let dado = matches!(&capability.recipe,semio_s_artifact_process_process3d_model::snapshot::MeasureRecipe::DadoCut { .. });
        if dado && payload.position.is_none() {
            return Err(Fault::new(semio_plugin::FaultOrigin::App,semio_plugin::FaultCode::new("process3d.dado.fence-required"),ctx.labels().requires_dado_fence.as_str().to_owned()));
        }
        if twist && payload.position.is_none()`],
["        if !twist && !matches!", "        if !twist && !dado && !matches!"],
["        let step = ProcessStep { id: next_step_id(fixture), label: capability.label.resolve(locale).to_owned(), input, enabled: true, origin: Some(origin), measure };\n        if twist {",`        let mut step = ProcessStep { id: next_step_id(fixture), label: capability.label.resolve(locale).to_owned(), input, enabled: true, origin: Some(origin), measure };
        if dado {
            let scene = semio_s_artifact_process_process3d_model::snapshot::process_working_scene_from_snapshot(fixture);
            let cursor = insert_step_index(fixture,&step,cfg.snapshot.resolved_up_to);
            let position = payload.position.expect("dado requires a fence pick");
            if blocks(&parameter_range_outcomes(&capability)) {
                return Err(Fault::new(semio_plugin::FaultOrigin::App,semio_plugin::FaultCode::new("process3d.dado.parameters"),ctx.labels().placement_blocked.as_str().to_owned()));
            }
            let (measure,_) = semio_s_artifact_process_process3d_inferences::dado_placement_at(&scene,cursor,&step.input,step.measure,position)
                .map_err(|error| Fault::new(semio_plugin::FaultOrigin::App,semio_plugin::FaultCode::new("process3d.dado.invalid"),error.to_string()))?;
            step.measure = measure;
        }
        if twist {`],
["            ProcessMeasure::MoveMember { .. } => None,","            ProcessMeasure::MoveMember { .. } | ProcessMeasure::DadoCut { .. } => None,"],
[`                let Some(pose) = pose_of_mut(&mut step.measure) else { break; };
                pose.position = std::array::from_fn(|axis| pose.position[axis] + delta[axis]);`,`                if let ProcessMeasure::DadoCut { feed,fence,.. } = &mut step.measure {
                    *feed = feed.map(|coordinate| coordinate+delta[0]);
                    *fence += delta[1];
                } else {
                    let Some(pose) = pose_of_mut(&mut step.measure) else { break; };
                    pose.position = std::array::from_fn(|axis| pose.position[axis] + delta[axis]);
                }`],
]);
await edit("📌️panels/🛍️catalogue/🦀️.rs",[
["    let geometry_checked = spot_weld || blind_rivet || twist_drill;",
 "    let dado = matches!(&capability.recipe,MeasureRecipe::DadoCut { .. });\n    let geometry_checked = spot_weld || blind_rivet || twist_drill || dado;"],
["    if twist_drill { summary", "    if dado { summary = format!(\"{} · {summary}\", labels.requires_dado_fence.as_str()); }\n    if twist_drill { summary"],
]);
await edit("📌️panels/🗿️artifact/🦀️.rs",[
["            ProcessMeasure::MoveMember { .. } => TreeMeasureKind::MoveMember,","            ProcessMeasure::MoveMember { .. } => TreeMeasureKind::MoveMember,\n            ProcessMeasure::DadoCut { .. } => TreeMeasureKind::DadoCut,"],
["        TreeMeasureKind::MoveMember => \"move\",","        TreeMeasureKind::MoveMember => \"move\",\n        TreeMeasureKind::DadoCut => \"circle\" ,"],
]);
await edit("📌️panels/👁️preview/🦀️.rs",[
["        ProcessMeasure::MoveMember { offset:",`        ProcessMeasure::DadoCut {radius,width,exposure,..} => format!("Ø {} mm · {} × {} mm",millimetres(2.0*radius),millimetres(*width),millimetres(*exposure)),
        ProcessMeasure::MoveMember { offset:`],
]);
await edit("📌️panels/🔍️inspection/🦀️.rs",[
["        ProcessMeasure::MoveMember { offset } => {",`        ProcessMeasure::DadoCut {radius,width,exposure,remaining_web,..} => {
            push_field(&mut fields,"process3d-play-inspector.step.dado-radius",labels.field_radius.as_str(),radius);
            push_field(&mut fields,"process3d-play-inspector.step.dado-width",labels.field_width.as_str(),width);
            push_field(&mut fields,"process3d-play-inspector.step.dado-depth",labels.field_depth.as_str(),exposure);
            push_field(&mut fields,"process3d-play-inspector.step.dado-web",if labels.is_de() {"Restwandstärke"} else {"Remaining web"},remaining_web);
        }
        ProcessMeasure::MoveMember { offset } => {`],
]);
await edit("🎮️commands/🔎️inspector/🦀️.rs",[
["ProcessMeasure::MoveMember { .. }) { return None; }","ProcessMeasure::MoveMember { .. } | "+cut+") { return None; }"],
["ProcessMeasure::MoveMember { .. } => return None,","ProcessMeasure::MoveMember { .. } | "+cut+" => return None,"],
["ProcessMeasure::MoveMember { .. } => None,","ProcessMeasure::MoveMember { .. } | "+cut+" => None,"],
]);
await edit("🗣️terminology/🦀️.rs",[
["        move_member: native_en",`        dado_cut: native_en "Dado Groove", native_de "Nut", reuse_en "Dado Groove", reuse_de "Nut";
        requires_dado_fence: native_en "Choose the groove line on the top face", native_de "Die Nutlinie auf der Oberseite wählen", reuse_en "Choose the groove line on the top face", reuse_de "Die Nutlinie auf der Oberseite wählen";
        move_member: native_en`],
["::ProcessMeasure::MoveMember { .. } => \"move\",","::ProcessMeasure::MoveMember { .. } => \"move\",\n        semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure::DadoCut { .. } => \"circle\","],
["::ProcessMeasure::MoveMember { .. } => labels.move_member,","::ProcessMeasure::MoveMember { .. } => labels.move_member,\n        semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure::DadoCut { .. } => labels.dado_cut,"],
]);
if(Bun.argv.includes("--apply"))for(const [file,before,after] of changes){assert.equal(await readFile(file,"utf8"),before,file);await writeFile(file,after);}
console.log((Bun.argv.includes("--apply")?"Mounted":"Verified prospective")+" table saw dado editor and circular stack preview");
