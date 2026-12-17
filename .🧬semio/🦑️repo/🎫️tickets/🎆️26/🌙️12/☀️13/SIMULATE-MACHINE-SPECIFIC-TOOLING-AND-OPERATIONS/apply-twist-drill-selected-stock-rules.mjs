import assert from "node:assert/strict";
import { readFile,writeFile } from "node:fs/promises";
const root="✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/", files=[];
async function edit(part, changes){
  const file=root+part, before=await readFile(file,"utf8");
  let after=before;
  for(const [a,z] of changes){assert.equal(after.split(a).length,2,file+" "+a);after=after.replace(a,z);}
  files.push([file,before,after]);
}
await edit("🧬️schema/💡️inferences/🌀️twist-drill-planning/🦀️.rs",[
["use semio_framework_3d_brep_engine::Brep;","use crate::ValidationContext;\nuse semio_framework_3d_brep_engine::Brep;"],
["pub struct TwistDrillPlan {","pub struct TwistDrillPlan {\n    stock: [[f64; 3]; 2],"],
["/// 🧱️ Keeps the drill's swept column",`impl TwistDrillPlan {
    /// 📦️ Evaluates installed capability rules against the selected blank and certified entry.
    pub fn validation_context(&self) -> ValidationContext {
        let [min, max] = self.stock;
        let [stock_width, stock_depth, stock_height] = std::array::from_fn(|axis| max[axis] - min[axis]);
        let pose = Pose { position: std::array::from_fn(|axis| 0.5 * (min[axis] + max[axis])), ..Pose::default() };
        ValidationContext { stock_width, stock_depth, stock_height, placement: None }.with_world_placement(&pose, self.entry)
    }
}

/// 🧱️ Keeps the drill's swept column`],
["Some(TwistDrillPlan { entry:","Some(TwistDrillPlan { stock, entry:"],
]);
await edit("✏️editor/🎭️modes/✏️edit/🪟️windows/🪚️workpiece/🦀️.rs",[
["            Ok(plan) => Some(placement::twist_drill_ghost_json(&plan,assessment.preview.state.slug())),",`            Ok(plan) => {
                assessment.preview = semio_s_artifact_process_process3d_panels::preview::assess(&assessment.capability, Some(&plan.validation_context()));
                (assessment.preview.state != semio_s_artifact_process_process3d_panels::preview::PreviewState::Blocked)
                    .then(|| placement::twist_drill_ghost_json(&plan, assessment.preview.state.slug()))
            }`],
]);
await edit("✏️editor/🎮️commands/🌍️world/🦀️.rs",[
[`            let result = if matches!(step.measure, ProcessMeasure::TwistDrill { .. }) {
                semio_s_artifact_process_process3d_inferences::twist_drill_plan_at(&scene,cursor,&step.input,&step.measure).map(|_|())
            } else if matches!(step.measure, ProcessMeasure::AnnularDrill { .. }) {`,`            if matches!(step.measure, ProcessMeasure::TwistDrill { .. }) {
                use semio_s_artifact_process_process3d_inferences::{blocks, evaluate_capability, find_capability, twist_drill_plan_at};
                let plan = twist_drill_plan_at(&scene, cursor, &step.input, &step.measure).ok()?;
                let origin = step.origin.as_ref()?;
                let (_, capability) = find_capability(&fixture.workshop, &origin.machine_id, &origin.capability_id)?;
                return (!blocks(&evaluate_capability(capability, &plan.validation_context()))).then_some(step);
            }
            let result = if matches!(step.measure, ProcessMeasure::AnnularDrill { .. }) {`],
]);
await edit("✏️editor/🎮️commands/🪜️step/🦀️.rs",[
[`            semio_s_artifact_process_process3d_inferences::twist_drill_plan_at(&scene,cursor,&step.input,&step.measure)
                .map_err(|error| Fault::new(semio_plugin::FaultOrigin::App,semio_plugin::FaultCode::new("process3d.twist-drill.invalid"),error.to_string()))?;`,`            let plan = semio_s_artifact_process_process3d_inferences::twist_drill_plan_at(&scene, cursor, &step.input, &step.measure)
                .map_err(|error| Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new("process3d.twist-drill.invalid"), error.to_string()))?;
            let mut outcomes = parameter_range_outcomes(&capability);
            outcomes.extend(evaluate_capability(&capability, &plan.validation_context()));
            if blocks(&outcomes) {
                outcomes.retain(|outcome| outcome.severity == RuleSeverity::Error);
                return Err(Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new("process3d.capability.stock-limit"), outcome_reason(&outcomes, locale)));
            }`],
]);
for(const [file,before,after] of files){assert.equal(await readFile(file,"utf8"),before,file);await writeFile(file,after);}
console.log("Applied installed twist-drill rules to certified selected-stock placement and direct authoring");
