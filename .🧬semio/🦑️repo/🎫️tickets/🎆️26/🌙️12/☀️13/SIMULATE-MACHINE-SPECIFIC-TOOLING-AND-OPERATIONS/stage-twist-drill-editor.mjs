import assert from "node:assert/strict";
import { readFile,writeFile } from "node:fs/promises";
const root="✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/", apply=Bun.argv.includes("--apply"), edits=[];
async function edit(part, changes){
  const name=root+part, before=await readFile(name,"utf8");
  let next=before;
  for(const [from,to] of changes){
    if(next.includes(to))continue;
    assert.equal(next.split(from).length,2,name+" "+from);
    next=next.replace(from,to);
  }
  edits.push([name,before,next]);
}
await edit("🎭️modes/✏️edit/🪟️windows/🪚️workpiece/👆️placement/🦀️.rs",[
  ["matches!(measure, ProcessMeasure::SpotWeld { .. } | ProcessMeasure::BlindRivet { .. }) { None }",
   "matches!(measure, ProcessMeasure::SpotWeld { .. } | ProcessMeasure::BlindRivet { .. } | ProcessMeasure::TwistDrill { .. }) { None }"],
  ["matches!(capability.recipe, MeasureRecipe::SpotWeld { .. } | MeasureRecipe::BlindRivet { .. })",
   "matches!(capability.recipe, MeasureRecipe::SpotWeld { .. } | MeasureRecipe::BlindRivet { .. } | MeasureRecipe::TwistDrill { .. })"],
  ["        ProcessMeasure::PlaceMember { .. } => None,", `        ProcessMeasure::PlaceMember { .. } => None,
        ProcessMeasure::TwistDrill { radius, point_angle, fluted_depth, stroke, .. } =>
            (0.0 < *point_angle && *point_angle < std::f64::consts::PI).then_some([*radius,*fluted_depth,*stroke]),`],
  ["| ProcessMeasure::BlindRivet { .. } => return None,", "| ProcessMeasure::BlindRivet { .. } | ProcessMeasure::TwistDrill { .. } => return None,"],
  ["/// 🕳️ Displays the hollow cutter", `/// 🌀️ Shows the full-diameter shaft and its conical tip at the accepted feed.
pub fn twist_drill_ghost_json(plan: &semio_s_artifact_process_process3d_inferences::twist_drill::TwistDrillPlan, state: &str) -> String {
    let [x,y,_] = plan.entry;
    let ring = |i:u32,z| {
        let angle = std::f64::consts::TAU * f64::from(i) / 24.0;
        [x+plan.radius*angle.cos(),y+plan.radius*angle.sin(),z]
    };
    let mut segments = Vec::new();
    for level in [plan.shoulder_z,plan.flute_top_z] {
        segments.extend((0..24).map(|i|(ring(i,level),ring(i+1,level))));
    }
    for i in (0..24).step_by(6) {
        let shoulder = ring(i,plan.shoulder_z);
        segments.push((ring(i,plan.flute_top_z),shoulder));
        segments.push((shoulder,[x,y,plan.tip_z]));
    }
    let point = |p:[f64;3]| DslValue::Array(p.into_iter().map(DslValue::float).collect());
    let objects = segments.into_iter().map(|(from,to)| DslValue::object([
        ("kind".into(),DslValue::String("segment".into())),("role".into(),DslValue::String("twistDrill".into())),
        ("state".into(),DslValue::String(state.into())),("from".into(),point(from)),("to".into(),point(to)),
    ])).collect();
    semio_framework_pack_json::to_json_string(&DslValue::Array(objects))
}

/// 🕳️ Displays the hollow cutter`],
]);
await edit("🎭️modes/✏️edit/🪟️windows/🪚️workpiece/🦀️.rs",[
  ["    let annular_ghost = assessment", `    let twist_ghost = assessment.as_mut().filter(|assessment| matches!(assessment.measure, semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure::TwistDrill { .. })).and_then(|assessment| {
        if assessment.preview.state == semio_s_artifact_process_process3d_panels::preview::PreviewState::Blocked { return None; }
        let scene = semio_s_artifact_process_process3d_model::snapshot::process_working_scene_from_snapshot(snapshot);
        let input = semio_s_artifact_process_process3d_kit::piece_actions::placement_input(snapshot, selected_ids);
        let producer = semio_s_artifact_process_process3d_model::snapshot::piece_producer(&input)
            .and_then(|(id,_)| snapshot.step_payloads.iter().position(|step| step.id==id)).map_or(0,|i|i+1);
        let cursor = config.resolved_up_to.unwrap_or(scene.steps.len()).min(scene.steps.len()).max(producer);
        match semio_s_artifact_process_process3d_inferences::twist_drill_plan_at(&scene,cursor,&input,&assessment.measure) {
            Ok(plan) => Some(placement::twist_drill_ghost_json(&plan,assessment.preview.state.slug())),
            Err(_) => {
                use semio_s_artifact_process_process3d_model::snapshot::{CatalogText,Comparison,ParameterUnit,RuleSeverity};
                assessment.preview.state = semio_s_artifact_process_process3d_panels::preview::PreviewState::Blocked;
                assessment.preview.outcomes.push(semio_s_artifact_process_process3d_inferences::RuleOutcome {
                    rule_id:"twist-drill-feed".into(),severity:RuleSeverity::Error,passed:false,has_comparison:false,
                    actual:0.0,required:0.0,comparison:Comparison::AtLeast,unit:ParameterUnit::Length,
                    message:CatalogText::new("Choose a clear position on a suitable top face within the drill stroke.",
                        "Eine freie Position auf einer geeigneten Oberseite innerhalb des Bohrhubs wählen."),
                });
                None
            }
        }
    });
    let annular_ghost = assessment`],
  [".or(rivet_ghost).or(bend_ghost)",".or(rivet_ghost).or(twist_ghost).or(bend_ghost)"],
]);
await edit("🎮️commands/🌍️world/🦀️.rs",[
  ["| ProcessMeasure::AnnularDrill { .. }) { return Some(step); }",
   "| ProcessMeasure::AnnularDrill { .. } | ProcessMeasure::TwistDrill { .. }) { return Some(step); }"],
  ["            let result = if matches!(step.measure, ProcessMeasure::AnnularDrill { .. }) {",`            let result = if matches!(step.measure, ProcessMeasure::TwistDrill { .. }) {
                semio_s_artifact_process_process3d_inferences::twist_drill_plan_at(&scene,cursor,&step.input,&step.measure).map(|_|())
            } else if matches!(step.measure, ProcessMeasure::AnnularDrill { .. }) {`],
]);
await edit("🎮️commands/🪜️step/🦀️.rs",[
  ["        if !matches!(&fixture.stock_payload.solid, semio_s_artifact_process_process3d_model::snapshot::WorkingSolid::ImportedMesh { .. }) {", `        let twist = matches!(&capability.recipe,semio_s_artifact_process_process3d_model::snapshot::MeasureRecipe::TwistDrill { .. });
        if twist && payload.position.is_none() {
            return Err(Fault::new(semio_plugin::FaultOrigin::App,semio_plugin::FaultCode::new("process3d.twist-drill.entry-required"),ctx.labels().requires_twist_entry.as_str().to_owned()));
        }
        if !twist && !matches!(&fixture.stock_payload.solid, semio_s_artifact_process_process3d_model::snapshot::WorkingSolid::ImportedMesh { .. }) {`],
  ["        if matches!(step.measure, ProcessMeasure::AnnularDrill { .. }) {", `        if twist {
            let scene = semio_s_artifact_process_process3d_model::snapshot::process_working_scene_from_snapshot(fixture);
            let cursor = insert_step_index(fixture,&step,cfg.snapshot.resolved_up_to);
            semio_s_artifact_process_process3d_inferences::twist_drill_plan_at(&scene,cursor,&step.input,&step.measure)
                .map_err(|error| Fault::new(semio_plugin::FaultOrigin::App,semio_plugin::FaultCode::new("process3d.twist-drill.invalid"),error.to_string()))?;
        }
        if matches!(step.measure, ProcessMeasure::AnnularDrill { .. }) {`],
  ["| ProcessMeasure::BlindRivet { pose, .. } => pose,\n        }\n    }\n\n    fn pose_of_mut", "| ProcessMeasure::BlindRivet { pose, .. } | ProcessMeasure::TwistDrill { pose, .. } => pose,\n        }\n    }\n\n    fn pose_of_mut"],
  ["| ProcessMeasure::BlindRivet { pose, .. } => pose,\n        }\n    }\n\n    pub use", "| ProcessMeasure::BlindRivet { pose, .. } | ProcessMeasure::TwistDrill { pose, .. } => pose,\n        }\n    }\n\n    pub use"],
]);
await edit("📌️panels/🛍️catalogue/🦀️.rs",[
  ["    let paired = spot_weld || blind_rivet;\n    let needs_position = needs_position || paired;", `    let twist_drill = matches!(&capability.recipe,MeasureRecipe::TwistDrill { .. });
    let geometry_checked = spot_weld || blind_rivet || twist_drill;
    let needs_position = needs_position || geometry_checked;`],
  ["if paired { None } else { ctx }", "if geometry_checked { None } else { ctx }"],
  ["(!paired && ctx.is_none())", "(!geometry_checked && ctx.is_none())"],
  ["else if !paired && ctx.is_none()", "else if !geometry_checked && ctx.is_none()"],
  ["    if blind_rivet { summary = format!", "    if twist_drill { summary = format!(\"{} · {summary}\", labels.requires_twist_entry.as_str()); }\n    if blind_rivet { summary = format!"],
]);
await edit("📌️panels/🗿️artifact/🦀️.rs",[
  ["            ProcessMeasure::BlindRivet { .. } => TreeMeasureKind::BlindRivet,", "            ProcessMeasure::BlindRivet { .. } => TreeMeasureKind::BlindRivet,\n            ProcessMeasure::TwistDrill { .. } => TreeMeasureKind::TwistDrill,"],
  ["        TreeMeasureKind::BlindRivet => \"wrench\",", "        TreeMeasureKind::BlindRivet => \"wrench\",\n        TreeMeasureKind::TwistDrill => \"circle-dot\","],
]);
await edit("📌️panels/👁️preview/🦀️.rs",[
  ["        ProcessMeasure::BlindRivet { shank_radius,", `        ProcessMeasure::TwistDrill { radius,point_angle,stroke,.. } =>
            format!("Ø {} mm · {:.0}° · {} mm",millimetres(radius*2.0),point_angle.to_degrees(),millimetres(*stroke)),
        ProcessMeasure::BlindRivet { shank_radius,`],
]);
await edit("📌️panels/🔍️inspection/🦀️.rs",[
  ["        ProcessMeasure::BlindRivet { lower_input,", `        ProcessMeasure::TwistDrill { radius,point_angle,fluted_depth,stroke,bore_depth,through,.. } => {
            push_field(&mut fields,"process3d-play-inspector.step.drill-radius",labels.field_radius.as_str(),radius);
            push_field(&mut fields,"process3d-play-inspector.step.drill-angle",labels.field_angle.as_str(),point_angle.to_degrees());
            push_field(&mut fields,"process3d-play-inspector.step.drill-flute",if labels.is_de(){"Nutzbare Spannutlänge"}else{"Usable flute depth"},fluted_depth);
            push_field(&mut fields,"process3d-play-inspector.step.drill-stroke",if labels.is_de(){"Spindelhub"}else{"Spindle stroke"},stroke);
            if !through { push_field(&mut fields,"process3d-play-inspector.step.drill-depth",labels.field_depth.as_str(),bore_depth); }
        }
        ProcessMeasure::BlindRivet { lower_input,`],
  ["| ProcessMeasure::BlindRivet { pose, .. } => pose.position,", "| ProcessMeasure::BlindRivet { pose, .. } | ProcessMeasure::TwistDrill { pose, .. } => pose.position,"],
]);
await edit("🎮️commands/🔎️inspector/🦀️.rs",[
  ["| ProcessMeasure::BlindRivet { .. }) { return None; }", "| ProcessMeasure::BlindRivet { .. } | ProcessMeasure::TwistDrill { .. }) { return None; }"],
  ["| ProcessMeasure::BlindRivet { .. } => return None,", "| ProcessMeasure::BlindRivet { .. } | ProcessMeasure::TwistDrill { .. } => return None,"],
  ["| ProcessMeasure::BlindRivet { .. } => None,", "| ProcessMeasure::BlindRivet { .. } | ProcessMeasure::TwistDrill { .. } => None,"],
]);
await edit("🗣️terminology/🦀️.rs",[
  ["        blind_rivet: native_en", `        twist_drill: native_en "Twist Drill", native_de "Spiralbohren", reuse_en "Twist Drill", reuse_de "Spiralbohren";
        requires_twist_entry: native_en "Choose a clear entry point on the top face", native_de "Einen freien Eintrittspunkt auf der Oberseite wählen", reuse_en "Choose a clear entry point on the top face", reuse_de "Einen freien Eintrittspunkt auf der Oberseite wählen";
        blind_rivet: native_en`],
  ["        semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure::BlindRivet { .. } => \"wrench\",", "        semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure::BlindRivet { .. } => \"wrench\",\n        semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure::TwistDrill { .. } => \"circle-dot\","],
  ["        semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure::BlindRivet { .. } => labels.blind_rivet,", "        semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure::BlindRivet { .. } => labels.blind_rivet,\n        semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure::TwistDrill { .. } => labels.twist_drill,"],
]);
if(apply){
  for(const [file,before] of edits)assert.equal(await readFile(file,"utf8"),before,file);
  for(const [file,before,next] of edits){
    assert.equal(await readFile(file,"utf8"),before,file);
    if(before!==next)await writeFile(file,next);
  }
}
console.log((apply?"Applied":"Verified prospective")+" twist drill tool placement and pointed preview");
