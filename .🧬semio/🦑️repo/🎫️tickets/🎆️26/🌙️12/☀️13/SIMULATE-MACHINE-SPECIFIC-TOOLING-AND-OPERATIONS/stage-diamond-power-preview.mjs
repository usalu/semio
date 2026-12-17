import assert from "node:assert/strict";
import {plannedEdits as projections} from "./stage-diamond-power-projections.mjs";
const path="✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🪟️windows/🪚️workpiece/👆️placement/🦀️.rs",before=projections.find(e=>e[0]===path)?.[2];assert(before);
const anchor='#[path = "🪚️circular-preview/🦀️.rs"]';assert.equal(before.split(anchor).length,2);
const code=`/// 💎️ Resolves the selected certified concrete and explicitly authored supports at the replay cursor.
pub fn selected_diamond_power(snapshot:&Process3dSnapshot,cursor:Option<usize>,selected:&[String],measure:ProcessMeasure,position:[f64;3])->Option<(ProcessMeasure,semio_s_artifact_process_process3d_inferences::diamond_power::DiamondPowerPlan)> {
 if selected.len()!=1{return None;}
 use semio_s_artifact_process_process3d_model::snapshot::{piece_producer,process_working_scene_from_snapshot};
 let scene=process_working_scene_from_snapshot(snapshot);let input=semio_s_artifact_process_process3d_kit::piece_actions::placement_input(snapshot,selected);
 let producer=piece_producer(&input).and_then(|(id,_)|scene.steps.iter().position(|step|step.id==id)).map_or(0,|i|i+1);let cursor=cursor.unwrap_or(scene.steps.len()).min(scene.steps.len()).max(producer);
 semio_s_artifact_process_process3d_inferences::diamond_power_placement_at(&scene,cursor,&input,measure,position).ok()
}
/// 🖼️ Encodes the admitted blade, guard, chassis and handle sweep bounds.
pub fn diamond_power_ghost_json(plan:&semio_s_artifact_process_process3d_inferences::diamond_power::DiamondPowerPlan,state:&str)->String {
 let mut objects=Vec::new();let point=|p:[f64;3]|DslValue::Array(p.into_iter().map(DslValue::float).collect());
 for (role,bounds) in [("blade",plan.blade_sweep),("guard",plan.guard_sweep),("head",plan.head_sweep),("handle",plan.handle_sweep)] {
  for axis in 0..3 {for a in 0..2 {for b in 0..2 {let mut from=bounds[0];let mut to=bounds[0];from[(axis+1)%3]=bounds[a][(axis+1)%3];from[(axis+2)%3]=bounds[b][(axis+2)%3];to[(axis+1)%3]=from[(axis+1)%3];to[(axis+2)%3]=from[(axis+2)%3];to[axis]=bounds[1][axis];objects.push(DslValue::object([("kind".into(),DslValue::String("segment".into())),("role".into(),DslValue::String(role.into())),("state".into(),DslValue::String(state.into())),("from".into(),point(from)),("to".into(),point(to))]));}}}
 }
 semio_framework_pack_json::to_json_string(&DslValue::Array(objects))
}

`;
let after=before.replace(anchor,code+anchor);let r=Bun.spawnSync(["/Users/ueli/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustfmt","--edition","2024","--config","skip_children=true","--emit","stdout"],{stdin:Buffer.from(after),stdout:"ignore",stderr:"pipe"});assert.equal(r.exitCode,0,r.stderr.toString());export const plannedEdits=[[path,before,after]];console.log("Diamond selected-stock preview helper staged; view integration remains pending.");
