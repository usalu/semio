import assert from "node:assert/strict";
import { readFile,writeFile } from "node:fs/promises";
const root="✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/", files=[];
async function edit(part, changes){
  const file=root+part, before=await readFile(file,"utf8");
  let after=before;
  for(const [a,z] of changes){assert.equal(after.split(a).length,2,file+" "+a);after=after.replace(a,z);}
  files.push([file,before,after]);
}
const editor="✏️editor/";
const exclusion="ProcessMeasure::TwistDrill { .. } | ProcessMeasure::MoveMember { .. }";
await edit(editor+"🎭️modes/✏️edit/🪟️windows/🪚️workpiece/👆️placement/🦀️.rs",[
["        ProcessMeasure::PlaceMember { .. } => None,","        ProcessMeasure::PlaceMember { .. } | ProcessMeasure::MoveMember { .. } => None,"],
["inputs, tool, measure.pose()).ok()?", "inputs, tool, measure.pose()?).ok()?"],
["ProcessMeasure::TwistDrill { .. } => return None,",exclusion+" => return None,"],
]);
await edit(editor+"🎮️commands/🔎️inspector/🦀️.rs",[
["ProcessMeasure::TwistDrill { .. }) { return None; }",exclusion+") { return None; }"],
["ProcessMeasure::TwistDrill { .. } => return None,",exclusion+" => return None,"],
["ProcessMeasure::TwistDrill { .. } => None,",exclusion+" => None,"],
]);
const step=editor+"🎮️commands/🪜️step/🦀️.rs";
const source=await readFile(root+step,"utf8");
const first=source.indexOf("    fn pose_of(measure: &ProcessMeasure)"), mutable=source.indexOf("    fn pose_of_mut",first);
const end=source.indexOf("    pub use ", mutable);
assert(first>=0&&mutable>first&&end>mutable);
const old=source.slice(first,end);
const mutableBody=source.slice(mutable,end)
  .replace("-> &mut semio_s_artifact_process_process3d_model::snapshot::Pose","-> Option<&mut semio_s_artifact_process_process3d_model::snapshot::Pose>")
  .replace("=> pose,","=> Some(pose),\n            ProcessMeasure::MoveMember { .. } => None,");
await edit(step,[
[old,mutableBody],
["let anchor = copied.first().map(|step| pose_of(&step.measure).position);","let anchor = copied.iter().find_map(|step| step.measure.pose().map(|pose| pose.position));"],
[`                let pose = pose_of_mut(&mut step.measure);
                pose.position = [pose.position[0] + delta[0], pose.position[1] + delta[1], pose.position[2] + delta[2]];`,`                let Some(pose) = pose_of_mut(&mut step.measure) else { break; };
                pose.position = std::array::from_fn(|axis| pose.position[axis] + delta[axis]);`],
["        let operations = [\n            (previous.label",`        if let ProcessMeasure::MoveMember { offset } = &step.measure {
            if step.enabled && (step.measure != previous.measure || !previous.enabled) {
                let snapshot = doc.snapshot;
                let index = snapshot.step_payloads.iter().position(|row| row.id == previous.id).expect("existing step");
                let scene = semio_s_artifact_process_process3d_model::snapshot::process_working_scene_from_snapshot(snapshot);
                semio_s_artifact_process_process3d_inferences::move_member_bounds_at(&scene,index,&previous.input,*offset)
                    .map_err(|_| Fault::new(semio_plugin::FaultOrigin::App,semio_plugin::FaultCode::new("process3d.member.move"),ctx.labels().member_move_invalid.as_str().to_owned()))?;
            }
        }
        let operations = [
            (previous.label`],
]);
const inspect=editor+"📌️panels/🔍️inspection/🦀️.rs";
const ins=await readFile(root+inspect,"utf8");
const a=ins.indexOf("fn step_position("), z=ins.indexOf("/// 🏷️ The origin",a);
assert(a>=0&&z>a);
await edit(inspect,[
[ins.slice(a,z),""],
["        let ctx = validation_context_for_stock(&snapshot.stock_payload).map(|ctx| ctx.with_world_placement(&snapshot.stock_payload.pose, step_position(&step.measure)));",
 "        let ctx = validation_context_for_stock(&snapshot.stock_payload).map(|ctx| step.measure.pose().map_or(ctx, |pose| ctx.with_world_placement(&snapshot.stock_payload.pose, pose.position)));"],
["        ProcessMeasure::TwistDrill { radius,",`        ProcessMeasure::MoveMember { offset } => {
            for (axis, distance) in ["X", "Y", "Z"].into_iter().zip(offset) {
                push_field(&mut fields, &format!("process3d-play-inspector.step.move-{axis}"), axis, distance);
            }
        }
        ProcessMeasure::TwistDrill { radius,`],
]);
await edit(editor+"📌️panels/🗿️artifact/🦀️.rs",[
["            ProcessMeasure::TwistDrill { .. } => TreeMeasureKind::TwistDrill,","            ProcessMeasure::TwistDrill { .. } => TreeMeasureKind::TwistDrill,\n            ProcessMeasure::MoveMember { .. } => TreeMeasureKind::MoveMember,"],
["        TreeMeasureKind::TwistDrill => \"circle-dot\",","        TreeMeasureKind::TwistDrill => \"circle-dot\",\n        TreeMeasureKind::MoveMember => \"move\","],
]);
await edit(editor+"📌️panels/👁️preview/🦀️.rs",[
["        ProcessMeasure::TwistDrill { radius,",`        ProcessMeasure::MoveMember { offset: [x,y,z] } => format!("X {} · Y {} · Z {} mm",millimetres(*x),millimetres(*y),millimetres(*z)),
        ProcessMeasure::TwistDrill { radius,`],
]);
await edit(editor+"🗣️terminology/🦀️.rs",[
["        place_member: native_en",`        move_member: native_en "Move Member", native_de "Bauteil verschieben", reuse_en "Move Member", reuse_de "Bauteil verschieben";
        member_move_invalid: native_en "Choose one unjoined prepared member and enter a clear, nonzero offset", native_de "Ein unverbundenes vorbereitetes Bauteil auswählen und einen freien Versatz eingeben", reuse_en "Choose one unjoined prepared member and enter a clear, nonzero offset", reuse_de "Ein unverbundenes vorbereitetes Bauteil auswählen und einen freien Versatz eingeben";
        place_member: native_en`],
["::ProcessMeasure::TwistDrill { .. } => \"circle-dot\",","::ProcessMeasure::TwistDrill { .. } => \"circle-dot\",\n        semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure::MoveMember { .. } => \"move\","],
["::ProcessMeasure::TwistDrill { .. } => labels.twist_drill,","::ProcessMeasure::TwistDrill { .. } => labels.twist_drill,\n        semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure::MoveMember { .. } => labels.move_member,"],
]);
await edit(editor+"🧪️tests/🪧️pane-smoke-target/🪜️composition/🦀️.rs",[
[".measure.pose().position[0]",".measure.pose().expect(\"positioned fixture measure\").position[0]"],
["ProcessMeasure::TwistDrill { .. } => return None,",exclusion+" => return None,"],
]);
await edit(editor+"📌️panels/🛠️workshop/🧪️tests/🔬️unit/🧩️contributions/🦀️.rs",[
["step.measure.pose().position","step.measure.pose().expect(\"positioned catalogue measure\").position"],
]);
await edit("🧬️schema/💡️inferences/🧪️tests/🔬️unit/🦀️.rs",[
["].measure.pose().position","].measure.pose().expect(\"positioned fixture measure\").position"],
]);
if(Bun.argv.includes("--apply"))for(const [file,before,after] of files){assert.equal(await readFile(file,"utf8"),before,file);await writeFile(file,after);}
console.log("Verified bounded move member display, validation, clipboard and test anchors");
