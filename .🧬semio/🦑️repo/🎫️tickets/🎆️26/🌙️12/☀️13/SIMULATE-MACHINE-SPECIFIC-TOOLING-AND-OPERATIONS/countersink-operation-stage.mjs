import { readFile, writeFile } from "node:fs/promises";

const base = "✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/";
const edits = new Map();
async function replace(path, before, after) {
  const text = edits.has(path) ? edits.get(path) : await readFile(path, "utf8");
  if (!text.includes(before) || text.indexOf(before) !== text.lastIndexOf(before)) throw Error(`anchor differs: ${path}`);
  edits.set(path, text.replace(before, after));
}
const records = base + "🧬️schema/📸️snapshot/📐️document-records/🦀️.rs";
await replace(records, "    /// 💧️ Keeps concrete moist without adding material.", `    /// 🔻 Removes the rim around an already certified through-bore, with pose at its top entry.
    Countersink { bore_radius: f64, top_radius: f64, depth: f64, pose: Pose },
    /// 💧️ Keeps concrete moist without adding material.`);
await replace(records, '            ProcessMeasure::Drill { .. } => "drill",', '            ProcessMeasure::Drill { .. } => "drill",\n            ProcessMeasure::Countersink { .. } => "countersink",');
await replace(records, 'ProcessMeasure::ToolChange { pose, .. } => pose,', 'ProcessMeasure::ToolChange { pose, .. } | ProcessMeasure::Countersink { pose, .. } => pose,');
const infer = base + "🧬️schema/💡️inferences/🦀️.rs";
await replace(infer, '            ProcessMeasure::Cut { tool: WorkingSolid::Frustum { bottom_radius, top_radius, height }, pose: Pose::default() }', '            ProcessMeasure::Countersink { bore_radius: bottom_radius, top_radius, depth: height, pose: Pose::default() }');
await replace(infer, '        ProcessMeasure::Cut { tool, pose } => solid_for_spec(kernel, tool, pose),', `        ProcessMeasure::Countersink { bore_radius, top_radius, depth, pose } => {
            let mut center = pose.clone();
            center.position[2] -= depth / 2.0;
            solid_for_spec(kernel, &WorkingSolid::Frustum { bottom_radius: *bore_radius, top_radius: *top_radius, height: *depth }, &center)
        }
        ProcessMeasure::Cut { tool, pose } => solid_for_spec(kernel, tool, pose),`);
await replace(infer, '        ProcessMeasure::Drill { radius, depth, .. } => std::f64::consts::PI * radius * radius * depth,', '        ProcessMeasure::Drill { radius, depth, .. } => std::f64::consts::PI * radius * radius * depth,\n        ProcessMeasure::Countersink { bore_radius, top_radius, depth, .. } => std::f64::consts::PI * depth * (top_radius * top_radius + top_radius * bore_radius - 2.0 * bore_radius * bore_radius) / 3.0,');
await replace(infer, 'ProcessMeasure::ToolChange { pose, .. } => pose,', 'ProcessMeasure::ToolChange { pose, .. } | ProcessMeasure::Countersink { pose, .. } => pose,');
const evalPath = base + "🧬️schema/💡️inferences/🌳tree/🧮️evaluation/🦀️.rs";
await replace(evalPath, 'ProcessMeasure::Cut { .. } | ProcessMeasure::RoutedPass { .. } => TreeMeasureKind::Cut,', 'ProcessMeasure::Cut { .. } | ProcessMeasure::RoutedPass { .. } | ProcessMeasure::Countersink { .. } => TreeMeasureKind::Cut,');
await replace(evalPath, '    if matches!(measure, ProcessMeasure::Cut { tool: WorkingSolid::Frustum { .. }, .. }) {\n        return Err(BrepError::Operation("countersink requires a proven open bore".into()));\n    }', `    if matches!(measure, ProcessMeasure::Countersink { .. }) { certify_countersink(kernel, &input.handle, measure)?; }`);
await replace(evalPath, 'fn run_step(kernel: &mut Brep,', `fn certify_countersink(kernel: &Brep, input: &GeometryHandle, measure: &ProcessMeasure) -> Result<(), BrepError> {
    let ProcessMeasure::Countersink { bore_radius, top_radius, depth, pose } = measure else { return Err(BrepError::InvalidInput("expected countersink".into())); };
    if !top_radius.is_finite() || *top_radius <= *bore_radius || !pose.axis.iter().all(|value| value.is_finite()) || !pose.angle.is_finite() || pose.angle != 0.0
        || !kernel.certifies_open_bore(input.as_str(), pose.position, [0.0, 0.0, 1.0], *bore_radius, *top_radius, *depth) {
        return Err(BrepError::Operation("countersink requires a matching certified through-bore".into()));
    }
    Ok(())
}

/// 🔻 Proves the exact selected live input before countersink preview or commit.
pub fn validate_countersink_at(scene: &ProcessWorkingScene, cursor: usize, input: &str, measure: &ProcessMeasure) -> Result<(), BrepError> {
    let mut session = ProcessKernelReplay::new();
    let replayed = replay_tree(&mut session, scene, Some(cursor))?;
    replayed.require_no_failure()?;
    let piece = replayed.leaves().find(|piece| piece.id == input).ok_or_else(|| BrepError::Operation("selected countersink input is not a live piece".into()))?;
    certify_countersink(session.kernel(), &piece.handle, measure)
}

fn run_step(kernel: &mut Brep,`);
await replace(evalPath, '        Ok(solid) => kernel.lumps(&solid)?,', '        Ok(solid) if kernel.live_bore_preview(solid.as_str()).is_some() => vec![solid],\n        Ok(solid) => kernel.lumps(&solid)?,');
await replace(infer, 'pub use evaluation::{InstalledTool,', 'pub use evaluation::{validate_countersink_at, InstalledTool,');
const placement = base + "✏️editor/🎭️modes/✏️edit/🪟️windows/🪚️workpiece/👆️placement/🦀️.rs";
await replace(placement, '    assess(capability, Some(&stock)).state != PreviewState::Blocked && valid_tool_dimensions(&measure_for_capability(capability, None))', `    let mut preview = assess(capability, Some(&stock));
    preview.outcomes.retain(|outcome| outcome.rule_id != "countersinkBoreProof");
    !semio_s_artifact_process_process3d_inferences::blocks(&preview.outcomes) && valid_tool_dimensions(&measure_for_capability(capability, None))`);
await replace(placement, '        ProcessMeasure::Drill { radius, depth, .. } => Some([*radius, *radius, *depth]),', '        ProcessMeasure::Drill { radius, depth, .. } => Some([*radius, *radius, *depth]),\n        ProcessMeasure::Countersink { bore_radius, top_radius, depth, .. } => Some([*bore_radius, *top_radius, *depth]),');
await replace(placement, '        ProcessMeasure::Drill { radius, depth, pose } => (ghost_segments(&WorkingSolid::Cylinder { radius, height: depth }), pose),', `        ProcessMeasure::Drill { radius, depth, pose } => (ghost_segments(&WorkingSolid::Cylinder { radius, height: depth }), pose),
        ProcessMeasure::Countersink { bore_radius, top_radius, depth, mut pose } => {
            pose.position[2] -= depth / 2.0;
            (ghost_segments(&WorkingSolid::Frustum { bottom_radius: bore_radius, top_radius, height: depth }), pose)
        }`);
const window = base + "✏️editor/🎭️modes/✏️edit/🪟️windows/🪚️workpiece/🦀️.rs";
await replace(window, '    let labels = <semio_s_artifact_process_process3d_kit::editor::process3d::terminology::Process3dLabels', `    if let Some(assessment) = assessment.as_mut().filter(|assessment| matches!(assessment.measure, semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure::Countersink { .. })) {
        let scene = semio_s_artifact_process_process3d_model::snapshot::process_working_scene_from_snapshot(snapshot);
        let input = semio_s_artifact_process_process3d_kit::piece_actions::placement_input(snapshot, selected_ids);
        let after_producer = semio_s_artifact_process_process3d_model::snapshot::piece_producer(&input).and_then(|(producer, _)| snapshot.step_payloads.iter().position(|step| step.id == producer)).map_or(0, |index| index + 1);
        let cursor = config.resolved_up_to.unwrap_or(scene.steps.len()).min(scene.steps.len()).max(after_producer);
        if semio_s_artifact_process_process3d_inferences::validate_countersink_at(&scene, cursor, &input, &assessment.measure).is_ok() {
            assessment.preview.outcomes.retain(|outcome| outcome.rule_id != "countersinkBoreProof");
            assessment.preview.state = semio_s_artifact_process_process3d_panels::preview::state_of(&assessment.preview.outcomes);
        }
    }
    let labels = <semio_s_artifact_process_process3d_kit::editor::process3d::terminology::Process3dLabels`);
const command = base + "✏️editor/🎮️commands/🪜️step/🦀️.rs";
await replace(command, '            let mut outcomes = parameter_range_outcomes(capability);\n            outcomes.extend(evaluate_capability(capability, &context));', '            let mut outcomes = parameter_range_outcomes(capability);\n            outcomes.retain(|outcome| outcome.rule_id != "countersinkBoreProof");\n            outcomes.extend(evaluate_capability(capability, &context));');
await replace(command, '        insert_step_emit(fixture, cfg.snapshot, step)\n    }\n}', `        if matches!(step.measure, ProcessMeasure::Countersink { .. }) {
            let scene = semio_s_artifact_process_process3d_model::snapshot::process_working_scene_from_snapshot(fixture);
            let cursor = insert_step_index(fixture, &step, cfg.snapshot.resolved_up_to);
            semio_s_artifact_process_process3d_inferences::validate_countersink_at(&scene, cursor, &step.input, &step.measure).map_err(|error| Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new("process3d.countersink.bore"), error.to_string()))?;
        }
        insert_step_emit(fixture, cfg.snapshot, step)
    }
}`);
const inspectorCommand = base + "✏️editor/🎮️commands/🔎️inspector/🦀️.rs";
await replace(inspectorCommand, '        ProcessMeasure::RoutedPass { .. } => return None,', '        ProcessMeasure::RoutedPass { .. } | ProcessMeasure::Countersink { .. } => return None,');
await replace(inspectorCommand, '            ProcessMeasure::WetCure { .. } => None,', '            ProcessMeasure::WetCure { .. } | ProcessMeasure::Countersink { .. } => None,');
let commandSource = edits.get(command);
const commandPose = 'ProcessMeasure::ToolChange { pose, .. } => pose,';
if (commandSource.split(commandPose).length !== 3) throw Error("clipboard pose projection differs");
edits.set(command, commandSource.replaceAll(commandPose, 'ProcessMeasure::ToolChange { pose, .. } | ProcessMeasure::Countersink { pose, .. } => pose,'));
const host = "✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🔨️modules/🏠️host/🧰️owned/📏️envelope/🦀️.rs";
await replace(host, 'ProcessMeasure::ToolChange { .. } => Ok(0),', 'ProcessMeasure::ToolChange { .. } | ProcessMeasure::Countersink { .. } => Ok(0),');
const artifact = base + "✏️editor/📌️panels/🗿️artifact/🦀️.rs";
await replace(artifact, 'ProcessMeasure::Cut { .. } | ProcessMeasure::RoutedPass { .. } => TreeMeasureKind::Cut,', 'ProcessMeasure::Cut { .. } | ProcessMeasure::RoutedPass { .. } | ProcessMeasure::Countersink { .. } => TreeMeasureKind::Cut,');
const preview = base + "✏️editor/📌️panels/👁️preview/🦀️.rs";
await replace(preview, '        ProcessMeasure::ToolChange { tool_index, probe_radius, flange_offset, change_seconds, .. } =>', '        ProcessMeasure::Countersink { bore_radius, top_radius, depth, .. } => format!("Ø {}–{} × {} mm", millimetres(2.0 * bore_radius), millimetres(2.0 * top_radius), millimetres(*depth)),\n        ProcessMeasure::ToolChange { tool_index, probe_radius, flange_offset, change_seconds, .. } =>');
const inspection = base + "✏️editor/📌️panels/🔍️inspection/🦀️.rs";
await replace(inspection, '        ProcessMeasure::ToolChange { tool_index, probe_radius, flange_offset, change_seconds, reach, pose } => {', `        ProcessMeasure::Countersink { bore_radius, top_radius, depth, pose } => {
            push_field(&mut fields, "process3d-play-inspector.step.bore-radius", labels.field_bottom_radius.as_str(), bore_radius.to_string());
            push_field(&mut fields, "process3d-play-inspector.step.top-radius", labels.field_top_radius.as_str(), top_radius.to_string());
            push_field(&mut fields, "process3d-play-inspector.step.depth", labels.field_depth.as_str(), depth.to_string());
            push_field(&mut fields, "process3d-play-inspector.step.x", labels.field_pos_x.as_str(), pose.position[0].to_string());
            push_field(&mut fields, "process3d-play-inspector.step.y", labels.field_pos_y.as_str(), pose.position[1].to_string());
            push_field(&mut fields, "process3d-play-inspector.step.z", labels.field_pos_z.as_str(), pose.position[2].to_string());
        }
        ProcessMeasure::ToolChange { tool_index, probe_radius, flange_offset, change_seconds, reach, pose } => {`);
await replace(inspection, 'ProcessMeasure::ToolChange { pose, .. } => pose.position,', 'ProcessMeasure::ToolChange { pose, .. } | ProcessMeasure::Countersink { pose, .. } => pose.position,');
const paneSmoke = base + "✏️editor/🧪️tests/🪧️pane-smoke-target/🪜️composition/🦀️.rs";
await replace(paneSmoke, 'ProcessMeasure::ToolChange { .. } => return None,', 'ProcessMeasure::ToolChange { .. } | ProcessMeasure::Countersink { .. } => return None,');
const flow = base + "🧬️schema/📸️snapshot/🔀️flow-and-scene-converters/🦀️.rs";
let flowSource = await readFile(flow, "utf8");
const noChild = 'ProcessMeasure::ToolChange { .. } => None,';
if (flowSource.split(noChild).length !== 3) throw Error("flow child projection differs");
edits.set(flow, flowSource.replaceAll(noChild, 'ProcessMeasure::ToolChange { .. } | ProcessMeasure::Countersink { .. } => None,'));
await replace(flow, '        ProcessMeasure::WetCure { duration_seconds, blanket_width, blanket_depth, .. } => {', `        ProcessMeasure::Countersink { bore_radius, top_radius, depth, .. } => {
            for (key, value) in [("boreRadius", bore_radius), ("topRadius", top_radius), ("depth", depth)] { params.push(FlowParam { key: key.into(), value: value.to_string() }); }
        }
        ProcessMeasure::WetCure { duration_seconds, blanket_width, blanket_depth, .. } => {`);
await replace(flow, '        "toolChange" => ProcessMeasure::ToolChange {', `        "countersink" => {
            let bore_radius = required_positive("boreRadius")?;
            let top_radius = required_positive("topRadius")?;
            let depth = required_positive("depth")?;
            let pose = Pose { position: [required_finite("posePositionX")?, required_finite("posePositionY")?, required_finite("posePositionZ")?], axis: [required_finite("poseAxisX")?, required_finite("poseAxisY")?, required_finite("poseAxisZ")?], angle: required_finite("poseAngle")? };
            if top_radius <= bore_radius || pose.angle != 0.0 { return Err("invalid countersink".into()); }
            ProcessMeasure::Countersink { bore_radius, top_radius, depth, pose }
        }
        "toolChange" => ProcessMeasure::ToolChange {`);
const schema = base + "🧬️schema/";
for (const name of ["🔗️.graphql", "📸️snapshot/🔗️.graphql"]) {
  const path = schema + name;
  await replace(path, "Process3dMeasureToolChange\n", "Process3dMeasureToolChange | Process3dMeasureCountersink\n");
  await replace(path, "type Process3dMeasureToolChange {", "type Process3dMeasureCountersink { measure: String! boreRadius: Binary64Word! topRadius: Binary64Word! depth: Binary64Word! pose: Process3dPose! }\ntype Process3dMeasureToolChange {");
}
for (const name of ["🛰️.proto", "📸️snapshot/🛰️.proto"]) {
  const path = schema + name;
  await replace(path, "    Process3dMeasureToolChange tool_change = 7;", "    Process3dMeasureToolChange tool_change = 7;\n    Process3dMeasureCountersink countersink = 8;");
  await replace(path, "message Process3dMeasureToolChange {", "message Process3dMeasureCountersink { double bore_radius = 1; double top_radius = 2; double depth = 3; Process3dPose pose = 4; }\nmessage Process3dMeasureToolChange {");
}
const ts = schema + "📸️snapshot/🟦️.ts";
await replace(ts, '{measure:"toolChange";toolIndex:Binary64;probeRadius:Binary64;flangeOffset:Binary64;changeSeconds:Binary64;reach:Binary64;pose:Process3dPose};', '{measure:"toolChange";toolIndex:Binary64;probeRadius:Binary64;flangeOffset:Binary64;changeSeconds:Binary64;reach:Binary64;pose:Process3dPose}|{measure:"countersink";boreRadius:Binary64;topRadius:Binary64;depth:Binary64;pose:Process3dPose};');
await replace(ts, 'case"routedPass":return parseRoutedPass(r,pose);', 'case"countersink":return{measure:"countersink",boreRadius:parseBinary64(r.boreRadius),topRadius:parseBinary64(r.topRadius),depth:parseBinary64(r.depth),pose};case"routedPass":return parseRoutedPass(r,pose);');
const casesPath = base + "🧬️schema/💡️inferences/🧪️tests/🧫️cases/countersink-geometry.json";
const cases = JSON.parse(await readFile(casesPath, "utf8"));
for (const item of cases.cases) if (item.valid !== false) {
  item.toolVolume = item.removedVolume;
  item.removedVolume -= Math.PI * item.bottomRadius * item.bottomRadius * item.depth;
}
edits.set(casesPath, JSON.stringify(cases, null, 2) + "\n");
const rulesTest = base + "🧬️schema/💡️inferences/🧪️tests/🔬️rules/🦀️.rs";
await replace(rulesTest, '            let ProcessMeasure::Cut { tool: WorkingSolid::Frustum { bottom_radius, top_radius, height }, .. } = &measure else { panic!("expected a frustum") };\n            near(*bottom_radius, value("bottomRadius"), "bottom radius");\n            near(*top_radius, value("topRadius"), "top radius");\n            near(*height, value("depth"), "height");', '            let ProcessMeasure::Countersink { bore_radius, top_radius, depth, .. } = &measure else { panic!("expected a countersink") };\n            near(*bore_radius, value("bottomRadius"), "bottom radius");\n            near(*top_radius, value("topRadius"), "top radius");\n            near(*depth, value("depth"), "height");');
function addMeasureBranch(text) {
  const positions = [...text.matchAll(/"const"\s*:\s*"toolChange"/g)].map((match) => match.index).reverse();
  let inserted = 0;
  for (const pos of positions) {
    let stack = [], quoted = false, escaped = false;
    for (let i = 0; i < pos; i++) {
      const ch = text[i];
      if (quoted) { if (escaped) escaped = false; else if (ch === "\\") escaped = true; else if (ch === '"') quoted = false; }
      else if (ch === '"') quoted = true;
      else if (ch === "{") stack.push(i);
      else if (ch === "}") stack.pop();
    }
    const start = stack.at(-3); let depth = 0, end = -1; quoted = false; escaped = false;
    for (let i = start; i < text.length; i++) {
      const ch = text[i];
      if (quoted) { if (escaped) escaped = false; else if (ch === "\\") escaped = true; else if (ch === '"') quoted = false; }
      else if (ch === '"') quoted = true;
      else if (ch === "{") depth++;
      else if (ch === "}" && --depth === 0) { end = i + 1; break; }
    }
    const old = JSON.parse(text.slice(start, end));
    if (old.properties?.measure?.const !== "toolChange") continue;
    const item = {...old, required:["measure", "boreRadius", "topRadius", "depth", "pose"], properties:{measure:{const:"countersink"}, boreRadius:{type:"number"}, topRadius:{type:"number"}, depth:{type:"number"}, pose:old.properties.pose}};
    const indent = " ".repeat(start - text.lastIndexOf("\n", start) - 1);
    text = text.slice(0, end) + ",\n" + indent + JSON.stringify(item, null, 2).replaceAll("\n", "\n" + indent) + text.slice(end);
    inserted++;
  }
  if (!inserted) throw Error("missing ToolChange measure schema");
  JSON.parse(text);
  return text;
}
for (const name of ["🔣️.json", "🧬️mutations/🌱create-step/🧬️schema/🔣️.json", "🧬️mutations/📐replace-step-measure/🧬️schema/🔣️.json"]) {
  const path = schema + name;
  edits.set(path, addMeasureBranch(await readFile(path, "utf8")));
}
const inferenceTest = base + "🧬️schema/💡️inferences/🧪️tests/🔬️unit/🦀️.rs";
let inferenceTests = await readFile(inferenceTest, "utf8");
if (inferenceTests.includes("fn countersink_requires_certified_through_bore")) throw Error("countersink replay test already exists");
inferenceTests += `
#[test]
fn countersink_requires_certified_through_bore() {
    let stock = Stock { id: "stock".into(), solid: WorkingSolid::Box { width: 4.0, depth: 4.0, height: 4.0 }, ..Stock::default() };
    let entry = Pose { position: [0.0, 0.0, 2.0], ..Pose::default() };
    let countersink = ProcessMeasure::Countersink { bore_radius: 0.5, top_radius: 0.6, depth: 0.2, pose: entry };
    let mut scene = ProcessWorkingScene { stock, steps: vec![] };
    assert!(validate_countersink_at(&scene, 0, "stock", &countersink).is_err());
    let drill = |depth, z| ProcessStep { id: "drill".into(), label: "Drill".into(), input: "stock".into(), enabled: true, origin: None, measure: ProcessMeasure::Drill { radius: 0.5, depth, pose: Pose { position: [0.0, 0.0, z], ..Pose::default() } } };
    scene.steps.push(drill(3.0, 0.5));
    let input = semio_s_artifact_process_process3d_model::snapshot::piece_id("drill", 0);
    assert!(validate_countersink_at(&scene, 1, &input, &countersink).is_err(), "blind bore must be refused");
    scene.steps[0] = drill(6.0, 0.0);
    validate_countersink_at(&scene, 1, &input, &countersink).expect("through-bore certificate");
    let before = processed_volume(&scene, Some(1)).unwrap();
    scene.steps.push(ProcessStep { id: "sink".into(), label: "Countersink".into(), input, enabled: true, origin: None, measure: countersink.clone() });
    let after = processed_volume(&scene, Some(2)).unwrap();
    let expected = tool_volume(&countersink);
    assert!(((before - after) - expected).abs() < 1e-6 * expected.max(1.0));
}
`;
edits.set(inferenceTest, inferenceTests);
for (const [path, text] of edits) await writeFile(path, text);
