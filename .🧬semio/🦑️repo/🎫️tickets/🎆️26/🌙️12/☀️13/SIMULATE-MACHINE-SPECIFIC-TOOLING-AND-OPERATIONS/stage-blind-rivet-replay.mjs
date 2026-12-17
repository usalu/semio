import assert from "node:assert/strict";
import { readFile, writeFile } from "node:fs/promises";
const root = "✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/";
const apply = Bun.argv.includes("--apply");
const edits = [];
async function edit(file, replacements) {
  const name = root + file;
  const before = await readFile(name, "utf8");
  let after = before;
  for (const [needle, update] of replacements) {
    if (after.includes(update)) continue;
    assert.equal(after.split(needle).length, 2, name + ": " + needle);
    after = after.replace(needle, update);
  }
  edits.push([name, before, after]);
}
await edit("🔩️blind-rivet-planning/🦀️.rs", [
  ["snapshot::{Pose, StockMaterial};", "snapshot::{Pose, ProcessMeasure, StockMaterial};"],
  ["/// ↕️ Axial access", `/// 🧰️ Reads the installed rivet and nose dimensions from a durable operation.
pub fn tool_from_measure(measure: &ProcessMeasure) -> Option<BlindRivetTool> {
    let ProcessMeasure::BlindRivet { shank_radius, body_length, mandrel_radius, min_grip, max_grip, min_radial_clearance, max_radial_clearance,
        head_radius, head_height, upset_radius, upset_height, nose_radius, nose_length, .. } = measure else { return None };
    Some(BlindRivetTool {
        shank_radius: *shank_radius,
        body_length: *body_length,
        mandrel_radius: *mandrel_radius,
        min_grip: *min_grip,
        max_grip: *max_grip,
        min_radial_clearance: *min_radial_clearance,
        max_radial_clearance: *max_radial_clearance,
        head_radius: *head_radius,
        head_height: *head_height,
        upset_radius: *upset_radius,
        upset_height: *upset_height,
        nose_radius: *nose_radius,
        nose_length: *nose_length,
    })
}

/// ↕️ Axial access`],
]);
await edit("🌳tree/🧮️evaluation/🦀️.rs", [
  ["RivetSheet, resolve_blind_rivet, rivet_access, snap_rivet_pose", "RivetSheet, installed_sleeve, resolve_blind_rivet, rivet_access, snap_rivet_pose, tool_from_measure"],
  ["fn member_bounds(", `/// 🔗️ Derives the relationship between the retained sheets and the formed sleeve.
#[derive(Clone, Debug)]
pub struct RivetJoint {
    pub step_id: String,
    pub lower_member: Arc<str>,
    pub upper_member: Arc<str>,
    pub sleeve_member: String,
    pub axis: [f64; 2],
    pub grip: f64,
}

fn rivet_result(kernel: &mut Brep, input: &PieceRecord, plan: &BlindRivetPlan<'_>) -> Result<StepResult, BrepError> {
    let handle = installed_sleeve(kernel, plan)?;
    if let Err(issues) = kernel.validate_gate_sync(&handle) {
        kernel.dispose_sync(&handle);
        return Err(BrepError::Operation(format!("rivet sleeve boundary failed validation: {issues:?}")));
    }
    match record_of(kernel, handle.clone(), None) {
        Ok(sleeve) => Ok(StepResult { outputs: vec![input.clone(), sleeve], component: None, failure: None }),
        Err(error) => {
            kernel.dispose_sync(&handle);
            Err(error)
        }
    }
}

fn member_bounds(`],
  ["    pub spot_joints: Vec<SpotJoint>,", "    pub spot_joints: Vec<SpotJoint>,\n    pub rivet_joints: Vec<RivetJoint>,"],
  ["        ProcessMeasure::SpotWeld { .. } => TreeMeasureKind::SpotWeld,", "        ProcessMeasure::SpotWeld { .. } => TreeMeasureKind::SpotWeld,\n        ProcessMeasure::BlindRivet { .. } => TreeMeasureKind::BlindRivet,"],
  ["    let mut spot_joints = Vec::new();", "    let mut spot_joints = Vec::new();\n    let mut rivet_joints = Vec::new();"],
  ["step.enabled && matches!(step.measure, ProcessMeasure::PlaceMember { .. })", "step.enabled && matches!(step.measure, ProcessMeasure::PlaceMember { .. } | ProcessMeasure::BlindRivet { .. })"],
  ["            let step_signature = combine(combine(input_signature, hash_value(&step.measure)), hash_value(&step.origin));", `            let rivet = (|| {
                let ProcessMeasure::BlindRivet { lower_input, pose, .. } = &step.measure else { return Ok(None); };
                let lower_index = by_id.get(lower_input).copied()
                    .filter(|&slot| assembly.slots[slot].consumer.is_none()).ok_or("lower rivet input is not a live member")?;
                let lower = &assembly.slots[lower_index];
                let upper = &assembly.slots[input];
                let lower_member = lower.member_id.as_ref().ok_or("lower rivet input has no member identity")?;
                let upper_member = upper.member_id.as_ref().ok_or("upper rivet input has no member identity")?;
                if lower_member == upper_member { return Err("the rivet must join distinct physical members"); }
                let lower_sheet = RivetSheet { id: lower_input, material: lower.record.material.ok_or("lower rivet material is unknown")?,
                    bore: lower.record.bore.as_ref().ok_or("lower rivet input has no certified bore")? };
                let upper_sheet = RivetSheet { id: &step.input, material: upper.record.material.ok_or("upper rivet material is unknown")?,
                    bore: upper.record.bore.as_ref().ok_or("upper rivet input has no certified bore")? };
                let tool = tool_from_measure(&step.measure).ok_or("expected an installed blind rivet")?;
                let occupied = assembly.slots.iter().enumerate()
                    .filter(|(index, slot)| *index != input && *index != lower_index && slot.consumer.is_none())
                    .map(|(_, slot)| [slot.record.bounds.min, slot.record.bounds.max]);
                let plan = resolve_rivet_pair(lower_sheet, upper_sheet, tool, pose, occupied)?;
                let record = RivetJoint { step_id: step.id.clone(), lower_member: Arc::clone(lower_member), upper_member: Arc::clone(upper_member),
                    sleeve_member: piece_id(&step.id, 1), axis: plan.center, grip: plan.grip };
                Ok(Some((plan, record, lower.signature)))
            })();
            let step_signature = combine(combine(input_signature, hash_value(&step.measure)), hash_value(&step.origin));`],
  ["            let validation = semio_s_artifact_process_process3d_model::snapshot::validate_routed_step", `            let step_signature = match &rivet {
                Ok(Some((_, _, lower_signature))) => combine(step_signature, *lower_signature),
                _ => step_signature,
            };
            let validation = semio_s_artifact_process_process3d_model::snapshot::validate_routed_step`],
  ["            let result = if let Err(reason) = validation {", "            let validation = validation.and_then(|()| rivet.as_ref().map(|_| ()).map_err(|reason| *reason));\n            let result = if let Err(reason) = validation {"],
  ["                        let result = Arc::new(run_step(session.kernel_mut(), &input_record, &scene.stock.pose, &step.measure, step.origin.as_ref()).unwrap_or_else(|error| StepResult { outputs: Vec::new(), component: None, failure: Some(error) }));", `                        let executed = if let Ok(Some((plan, _, _))) = &rivet {
                            rivet_result(session.kernel_mut(), &input_record, plan)
                        } else {
                            run_step(session.kernel_mut(), &input_record, &scene.stock.pose, &step.measure, step.origin.as_ref())
                        };
                        let result = Arc::new(executed.unwrap_or_else(|error| StepResult { outputs: Vec::new(), component: None, failure: Some(error) }));`],
  ["            if result.failure.is_none() && matches!(step.measure, ProcessMeasure::ToolChange", `            if result.failure.is_none() {
                if let Ok(Some((_, record, _))) = rivet { rivet_joints.push(record); }
            }
            if result.failure.is_none() && matches!(step.measure, ProcessMeasure::ToolChange`],
  ["results.len() == 1 || matches!(step.measure, ProcessMeasure::PlaceMember { .. })", "results.len() == 1 || matches!(step.measure, ProcessMeasure::PlaceMember { .. } | ProcessMeasure::BlindRivet { .. })"],
  ["failures, machine_tools, spot_joints })", "failures, machine_tools, spot_joints, rivet_joints })"],
  ["/// 🔩️ Resolves a selected pair of distinct live bores", `fn resolve_rivet_pair<'a>(
    lower: RivetSheet<'a>, upper: RivetSheet<'a>, tool: BlindRivetTool, pose: &Pose,
    occupied: impl IntoIterator<Item = [[f64; 3]; 2]>,
) -> Result<BlindRivetPlan<'a>, &'static str> {
    let center = [pose.position[0], pose.position[1]];
    let levels = [lower.bore.origin[2], upper.bore.origin[2] + upper.bore.dimensions[2]];
    let access = rivet_access(center, levels, tool, occupied).ok_or("a neighboring member obstructs the rivet bore")?;
    resolve_blind_rivet(lower, upper, tool, access, pose)
        .ok_or("rivet requires coaxial through-bores, contact, rated grip and clear setting travel")
}

/// 🔩️ Resolves a selected pair of distinct live bores`],
  [`            let center = [pose.position[0], pose.position[1]];
            let levels = [lower.bore.origin[2], upper.bore.origin[2] + upper.bore.dimensions[2]];
            let access = rivet_access(center, levels, tool, occupied)
                .ok_or_else(|| BrepError::Operation("a neighboring member obstructs the rivet bore".into()))?;
            resolve_blind_rivet(lower, upper, tool, access, pose)
                .ok_or_else(|| BrepError::Operation("rivet requires coaxial through-bores, contact, rated grip and clear setting travel".into()))
                .map(|plan| (plan, resolved))`,
   `            resolve_rivet_pair(lower, upper, tool, pose, occupied).map_err(|reason| BrepError::Operation(reason.into()))
                .map(|plan| (plan, resolved))`],
]);
await edit("🌳tree/🦀️.rs", [["    SpotWeld,", "    SpotWeld,\n    BlindRivet,"]]);
await edit("🦀️.rs", [
  ["pub use evaluation::{blind_rivet_plan_at, blind_rivet_preview_at,", "pub use evaluation::{blind_rivet_plan_at, blind_rivet_preview_at, RivetJoint,"],
  ["ProcessMeasure::SpotWeld { .. } | ProcessMeasure::PlaceMember { .. } | ProcessMeasure::BandSawCurve", "ProcessMeasure::BlindRivet { .. } | ProcessMeasure::SpotWeld { .. } | ProcessMeasure::PlaceMember { .. } | ProcessMeasure::BandSawCurve"],
  ["ProcessMeasure::SpotWeld { .. } | ProcessMeasure::PlaceMember { .. } | ProcessMeasure::WetCure", "ProcessMeasure::BlindRivet { .. } | ProcessMeasure::SpotWeld { .. } | ProcessMeasure::PlaceMember { .. } | ProcessMeasure::WetCure"],
]);
await edit("🧪️tests/🔬️unit/🔩️blind-rivet/🦀️.rs", [
  ["blind_rivet::*, blind_rivet_plan_at, blind_rivet_preview_at", "blind_rivet::*, blind_rivet_plan_at, blind_rivet_preview_at, replay_tree, ProcessKernelReplay"],
  ["    assert!(blind_rivet_plan_at(&scene, 4, [&after_obstruction, &upper_id], tool, &pose).is_err());", `    assert!(blind_rivet_plan_at(&scene, 4, [&after_obstruction, &upper_id], tool, &pose).is_err());
    scene.steps.pop();
    let mut replay = ProcessKernelReplay::new();
    let before = replay_tree(&mut replay, &scene, None).unwrap();
    before.require_no_failure().unwrap();
    let measure = ProcessMeasure::BlindRivet { lower_input: lower_id.clone(), pose,
        shank_radius: tool.shank_radius,
        body_length: tool.body_length,
        mandrel_radius: tool.mandrel_radius,
        min_grip: tool.min_grip,
        max_grip: tool.max_grip,
        min_radial_clearance: tool.min_radial_clearance,
        max_radial_clearance: tool.max_radial_clearance,
        head_radius: tool.head_radius,
        head_height: tool.head_height,
        upset_radius: tool.upset_radius,
        upset_height: tool.upset_height,
        nose_radius: tool.nose_radius,
        nose_length: tool.nose_length,
    };
    scene.steps.push(step("install-rivet", &upper_id, measure));
    let after = replay_tree(&mut replay, &scene, None).unwrap();
    after.require_no_failure().unwrap();
    assert_eq!(after.rivet_joints.len(), 1);
    let joint = &after.rivet_joints[0];
    assert_eq!(joint.sleeve_member, piece_id("install-rivet", 1));
    let upper_after = piece_id("install-rivet", 0);
    for (prior, next) in [(&lower_id, &lower_id), (&upper_id, &upper_after)] {
        let prior = before.leaves().find(|piece| &piece.id == prior).unwrap();
        let next = after.leaves().find(|piece| &piece.id == next).unwrap();
        assert_eq!(prior.member_id(), next.member_id());
        assert_eq!(prior.volume, next.volume);
    }
    let rivet = after.leaves().find(|piece| piece.id == joint.sleeve_member).unwrap();
    assert!((rivet.volume - n("expected", "sleeveVolume")).abs() < n("expected", "sleeveVolume") * 0.005);
    assert_eq!(after.leaves().count(), 3);
    scene.steps[3].enabled = false;
    let disabled = replay_tree(&mut replay, &scene, None).unwrap();
    disabled.require_no_failure().unwrap();
    assert_eq!(disabled.leaves().count(), 2);
    assert!(disabled.rivet_joints.is_empty());`],
]);
if (apply) {
  for (const [name, before] of edits) assert.equal(await readFile(name, "utf8"), before, name);
  for (const [name, before, after] of edits) {
    if (before === after) continue;
    assert.equal(await readFile(name, "utf8"), before, name);
    await writeFile(name, after);
  }
}
console.log((apply ? "Applied" : "Verified prospective") + " blind rivet replay, permanent sleeve and joint identity");
