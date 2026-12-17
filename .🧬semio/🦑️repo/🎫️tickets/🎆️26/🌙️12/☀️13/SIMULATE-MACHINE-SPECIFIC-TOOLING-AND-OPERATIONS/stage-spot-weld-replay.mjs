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
await edit("🌳tree/🧮️evaluation/🦀️.rs", [
  ["use crate::assembly_members::member_placement_bounds;", "use crate::assembly_members::{horizontal_contact_height, member_placement_bounds};\nuse crate::spot_weld::{ContactWitness, SheetWitness, SpotWeldSettings, ThroatApproach, resolve_spot_weld};"],
  ["fn member_bounds(", `/// ⚡️ The material support of a verified spot weld between two physical members.
#[derive(Clone, Debug)]
pub struct SpotJoint {
    pub step_id: String,
    pub lower_member: Arc<str>,
    pub upper_member: Arc<str>,
    pub axis: [f64; 2],
    pub nugget_radius: f64,
    pub nugget_span: [f64; 2],
    pub verified: bool,
    pub electrode_radius: f64,
    pub electrode_centers: [[f64; 3]; 2],
    pub throat_reach: f64,
    lower_bounds: [[f64; 3]; 2],
    upper_bounds: [[f64; 3]; 2],
}

type WeldMember<'a> = (&'a Arc<str>, StockMaterial, [[f64; 3]; 2]);

fn spot_joint(step_id: &str, measure: &ProcessMeasure, lower: WeldMember<'_>, upper: WeldMember<'_>) -> Result<SpotJoint, &'static str> {
    let ProcessMeasure::SpotWeld { electrode_radius, nugget_radius, lower_penetration, upper_penetration, stroke, max_stack, throat_reach, pose, .. } = measure else {
        return Err("expected a resistance spot weld");
    };
    let (lower_id, lower_material, lower_bounds) = lower;
    let (upper_id, upper_material, upper_bounds) = upper;
    let height = horizontal_contact_height(lower_bounds, upper_bounds).ok_or("sheets require an exact common face")?;
    let low = SheetWitness { id: lower_id, material: lower_material, bounds: lower_bounds };
    let high = SheetWitness { id: upper_id, material: upper_material, bounds: upper_bounds };
    let contact = ContactWitness { lower_id, upper_id, height };
    let settings = SpotWeldSettings { electrode_radius: *electrode_radius, nugget_radius: *nugget_radius,
        lower_penetration: *lower_penetration, upper_penetration: *upper_penetration, stroke: *stroke,
        max_stack: *max_stack, throat_reach: *throat_reach, approach: ThroatApproach::NegativeX };
    let plan = resolve_spot_weld(Some(low), Some(high), Some(contact), settings, pose)
        .ok_or("sheet material, contact, electrode or machine capacity prevents this weld")?;
    Ok(SpotJoint {
        step_id: step_id.into(), lower_member: Arc::clone(lower_id), upper_member: Arc::clone(upper_id),
        axis: plan.axis, nugget_radius: plan.nugget_radius, nugget_span: plan.nugget_span, verified: true,
        electrode_radius: *electrode_radius, electrode_centers: plan.electrode_centers, throat_reach: *throat_reach,
        lower_bounds, upper_bounds,
    })
}

fn member_bounds(`],
  ["    if let ProcessMeasure::PlaceMember { width, depth, height, material, pose } = measure {", `    if matches!(measure, ProcessMeasure::SpotWeld { .. }) {
        return Ok(StepResult { outputs: vec![input.clone()], component: None, failure: None });
    }
    if let ProcessMeasure::PlaceMember { width, depth, height, material, pose } = measure {`],
  ["    pub machine_tools: HashMap<String, InstalledTool>,", "    pub machine_tools: HashMap<String, InstalledTool>,\n    pub spot_joints: Vec<SpotJoint>,"],
  ["        ProcessMeasure::PlaceMember { .. } => TreeMeasureKind::PlaceMember,", "        ProcessMeasure::PlaceMember { .. } => TreeMeasureKind::PlaceMember,\n        ProcessMeasure::SpotWeld { .. } => TreeMeasureKind::SpotWeld,"],
  ["    let mut machine_tools = HashMap::new();", "    let mut machine_tools = HashMap::new();\n    let mut spot_joints = Vec::new();"],
  ["            let step_signature = combine(combine(input_signature, hash_value(&step.measure)), hash_value(&step.origin));", `            let joint = (|| {
                let ProcessMeasure::SpotWeld { lower_input, .. } = &step.measure else { return Ok(None); };
                let lower = by_id.get(lower_input).map(|&slot| &assembly.slots[slot])
                    .filter(|slot| slot.consumer.is_none()).ok_or("lower weld input is not a live member")?;
                let upper = &assembly.slots[input];
                let witness = |slot: &Slot| slot.record.certified_stock.map(|material| {
                    (material, [slot.record.bounds.min, slot.record.bounds.max])
                });
                let (lower_material, lower_bounds) = witness(lower).ok_or("lower weld input is not a certified sheet")?;
                let (upper_material, upper_bounds) = witness(upper).ok_or("upper weld input is not a certified sheet")?;
                let lower_id = lower.member_id.as_ref().ok_or("lower weld input has no member identity")?;
                let upper_id = upper.member_id.as_ref().ok_or("upper weld input has no member identity")?;
                spot_joint(&step.id, &step.measure, (lower_id, lower_material, lower_bounds), (upper_id, upper_material, upper_bounds))
                    .map(|weld| Some((weld, lower.signature)))
            })();
            let step_signature = combine(combine(input_signature, hash_value(&step.measure)), hash_value(&step.origin));
            let step_signature = match &joint {
                Ok(Some((_, lower_signature))) => combine(step_signature, *lower_signature),
                _ => step_signature,
            };`],
  ["            let result = if let Err(reason) = validation {", "            let validation = validation.and_then(|()| joint.as_ref().map(|_| ()).map_err(|reason| *reason));\n            let result = if let Err(reason) = validation {"],
  ["            if let Some(error) = &result.failure {\n                failures.push((step.id.clone(), error.clone()));\n            }", `            if let Some(error) = &result.failure {
                failures.push((step.id.clone(), error.clone()));
            } else if let Ok(Some((joint, _))) = joint {
                spot_joints.push(joint);
            }`],
  ["    Ok(ProcessTreeReplay { tree: ProcessTree { root, leaves, detached }, pieces: assembly.pieces, failures, machine_tools })", `    for joint in &mut spot_joints {
        let intact = |id: &str, bounds| assembly.pieces.iter().filter(|piece| !piece.attachment).any(|piece| {
            piece.member_id() == Some(id) && piece.certified_bounds(StockMaterial::MildSteel) == Some(bounds)
        });
        joint.verified = intact(&joint.lower_member, joint.lower_bounds) && intact(&joint.upper_member, joint.upper_bounds);
    }
    Ok(ProcessTreeReplay { tree: ProcessTree { root, leaves, detached }, pieces: assembly.pieces, failures, machine_tools, spot_joints })`],
  ["/// 🧱️ Proves an independent blank", `/// 🔍️ Uses the same two live members and electrode admission as spot-weld replay.
pub fn validate_spot_weld_at(scene: &ProcessWorkingScene, cursor: usize, upper_input: &str, measure: &ProcessMeasure) -> Result<SpotJoint, BrepError> {
    ProcessPreviewReplay::shared(|preview| {
        let result = replay_tree(&mut preview.replay, scene, Some(cursor)).and_then(|tree| {
            tree.require_no_failure()?;
            let ProcessMeasure::SpotWeld { lower_input, .. } = measure else {
                return Err(BrepError::InvalidInput("expected a resistance spot weld".into()));
            };
            let witness = |id: &str| {
                let piece = tree.leaves().find(|piece| piece.id == id)?;
                let (material, bounds) = piece.certified_stock?;
                Some((piece.member_id.as_ref()?, material, bounds))
            };
            let lower = witness(lower_input).ok_or_else(|| BrepError::InvalidInput("lower weld input is not a live certified sheet".into()))?;
            let upper = witness(upper_input).ok_or_else(|| BrepError::InvalidInput("upper weld input is not a live certified sheet".into()))?;
            spot_joint("", measure, lower, upper).map_err(|reason| BrepError::InvalidInput(reason.into()))
        });
        preview.replay.retire_unreferenced();
        result
    })
}

/// 🔧️ Orders two selected live sheet revisions by exact face contact and resolves their installed tool.
pub fn preview_spot_weld_at(scene: &ProcessWorkingScene, cursor: usize, inputs: [&str; 2], mut measure: ProcessMeasure) -> Result<(String, ProcessMeasure, SpotJoint), BrepError> {
    ProcessPreviewReplay::shared(|preview| {
        let result = replay_tree(&mut preview.replay, scene, Some(cursor)).and_then(|tree| {
            tree.require_no_failure()?;
            let witness = |id: &str| {
                let piece = tree.leaves().find(|piece| piece.id == id)?;
                let (material, bounds) = piece.certified_stock?;
                Some((piece.member_id.as_ref()?, material, bounds))
            };
            let first = witness(inputs[0]).ok_or_else(|| BrepError::InvalidInput("first weld input is not a live certified sheet".into()))?;
            let second = witness(inputs[1]).ok_or_else(|| BrepError::InvalidInput("second weld input is not a live certified sheet".into()))?;
            let (lower_input, upper_input, lower, upper) = if first.2[1][2] == second.2[0][2] {
                (inputs[0], inputs[1], first, second)
            } else {
                (inputs[1], inputs[0], second, first)
            };
            let ProcessMeasure::SpotWeld { lower_input: persisted, .. } = &mut measure else {
                return Err(BrepError::InvalidInput("expected a resistance spot weld".into()));
            };
            *persisted = lower_input.into();
            let joint = spot_joint("", &measure, lower, upper).map_err(|reason| BrepError::InvalidInput(reason.into()))?;
            Ok((upper_input.into(), measure, joint))
        });
        preview.replay.retire_unreferenced();
        result
    })
}

/// 🧱️ Proves an independent blank`],
]);
await edit("⚡️spot-weld-planning/🦀️.rs", [
  ["    let stack = high_max[2] - low_min[2];", `    if ![lower_thickness, upper_thickness].into_iter().all(|thickness| (0.0005..=0.003).contains(&thickness))
        || nugget_radius < 0.75 * lower_thickness.max(upper_thickness) { return None; }
    let stack = high_max[2] - low_min[2];`],
  ["lower_penetration > lower_thickness || upper_penetration > upper_thickness", "lower_penetration >= lower_thickness - tolerance || upper_penetration >= upper_thickness - tolerance"],
  ["        assert!(run(Some(lower), Some(upper), Some(contact), SpotWeldSettings { stroke: 0.002", `        assert!(run(Some(lower), Some(upper), Some(contact), SpotWeldSettings { lower_penetration: 0.001, ..settings }, &pose).is_none());
        assert!(run(Some(lower), Some(upper), Some(contact), SpotWeldSettings { nugget_radius: 0.001, ..settings }, &pose).is_none());
        let mut thick = lower;
        thick.bounds[0][2] = -0.0035;
        assert!(run(Some(thick), Some(upper), Some(contact), SpotWeldSettings { max_stack: 0.006, ..settings }, &pose).is_none());
        assert!(run(Some(lower), Some(upper), Some(contact), SpotWeldSettings { stroke: 0.002`],
]);
await edit("🧪️tests/🔬️unit/🦀️.rs", [
  ["/// 🕳️ An annular drill leaves", `/// ⚡️ Spot welding records a durable joint with two independent sheet identities and unchanged material volume.
#[test]
fn spot_weld_replays_two_contacting_members_and_preserves_their_identities() {
    use semio_s_artifact_process_process3d_inferences::{preview_spot_weld_at, validate_spot_weld_at};
    use semio_s_artifact_process_process3d_model::snapshot::{piece_id, StockMaterial};
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️cases/spot-weld-contact.json")).unwrap();
    let bounds = |key| -> [[f64; 3]; 2] { ["min", "max"].map(|edge| serde_json::from_value(fixture[key][edge].clone()).unwrap()) };
    let number = |parent: &str, key: &str| fixture[parent][key].as_f64().unwrap();
    let [low_min, low_max] = bounds("lower");
    let [up_min, up_max] = bounds("upper");
    let [width, depth, height] = std::array::from_fn(|i| low_max[i] - low_min[i]);
    let material = StockMaterial::MildSteel;
    let mut scene = ProcessWorkingScene {
        stock: Stock { id: "lower-sheet".into(), material: Some(material), solid: WorkingSolid::Box { width, depth, height },
            pose: Pose { position: std::array::from_fn(|axis| (low_max[axis] + low_min[axis]) * 0.5), ..Pose::default() }, ..Stock::default() },
        steps: Vec::new(),
    };
    let [width, depth, height] = std::array::from_fn(|i| up_max[i] - up_min[i]);
    scene.steps.push(ProcessStep { id: "place-sheet".into(), label: "Upper sheet".into(), input: "lower-sheet".into(), enabled: true, origin: None,
        measure: ProcessMeasure::PlaceMember { width, depth, height, material, pose: Pose { position: up_min, ..Pose::default() } } });
    let lower = piece_id("place-sheet", 0);
    let upper = piece_id("place-sheet", 1);
    let measure = ProcessMeasure::SpotWeld {
        lower_input: String::new(), electrode_radius: number("tool", "electrodeRadius"), nugget_radius: number("tool", "nuggetRadius"),
        lower_penetration: number("tool", "lowerPenetration"), upper_penetration: number("tool", "upperPenetration"),
        stroke: number("tool", "stroke"), max_stack: number("tool", "maxStack"), throat_reach: number("tool", "throatReach"),
        pose: Pose { position: serde_json::from_value(fixture["tool"]["entry"].clone()).unwrap(), ..Pose::default() },
    };
    let (selected_upper, measure, joint) = preview_spot_weld_at(&scene, 1, [&upper, &lower], measure).unwrap();
    assert_eq!(selected_upper, upper);
    assert_eq!(joint.nugget_span, [number("expected", "nuggetBottom"), number("expected", "nuggetTop")]);
    let mut overlap = measure.clone();
    let ProcessMeasure::SpotWeld { lower_input, .. } = &mut overlap else { unreachable!() };
    *lower_input = upper.clone();
    assert!(validate_spot_weld_at(&scene, 1, &upper, &overlap).is_err());
    let mut replay = ProcessKernelReplay::new();
    let before = replay_tree(&mut replay, &scene, None).unwrap();
    before.require_no_failure().unwrap();
    scene.steps.push(ProcessStep { id: "weld".into(), label: "Spot weld".into(), input: upper.clone(), enabled: true, origin: None, measure });
    let after = replay_tree(&mut replay, &scene, None).unwrap();
    after.require_no_failure().unwrap();
    assert_eq!(after.spot_joints.len(), 1);
    assert!(after.spot_joints[0].verified);
    for (prior, next) in [(&lower, lower.clone()), (&upper, piece_id("weld", 0))] {
        let prior = before.leaves().find(|piece| &piece.id == prior).unwrap();
        let next = after.leaves().find(|piece| piece.id == next).unwrap();
        assert_eq!(prior.member_id(), next.member_id());
        assert_eq!(prior.volume, next.volume);
    }
    assert_eq!(after.leaves().count(), 2);
    let ProcessMeasure::PlaceMember { pose, .. } = &mut scene.steps[0].measure else { unreachable!() };
    pose.position[2] += 0.0001;
    let result = replay_tree(&mut replay, &scene, None).unwrap();
    assert!(result.require_no_failure().is_err());
    assert!(result.spot_joints.is_empty());
}

/// 🕳️ An annular drill leaves`],
]);
await edit("🌳tree/🦀️.rs", [["    PlaceMember,", "    PlaceMember,\n    SpotWeld,"]]);
await edit("🦀️.rs", [
  ["pub mod assembly_members;", "pub mod assembly_members;\n#[path = \"⚡️spot-weld-planning/🦀️.rs\"]\npub mod spot_weld;"],
  ["pub use evaluation::{validate_member_placement_at,", "pub use evaluation::{preview_spot_weld_at, validate_spot_weld_at, SpotJoint, validate_member_placement_at,"],
  ["ProcessMeasure::PlaceMember { .. } | ProcessMeasure::BandSawCurve", "ProcessMeasure::SpotWeld { .. } | ProcessMeasure::PlaceMember { .. } | ProcessMeasure::BandSawCurve"],
  ["ProcessMeasure::PlaceMember { .. } | ProcessMeasure::WetCure", "ProcessMeasure::SpotWeld { .. } | ProcessMeasure::PlaceMember { .. } | ProcessMeasure::WetCure"],
]);
if (apply) {
  for (const [name, before] of edits) assert.equal(await readFile(name, "utf8"), before, name);
  for (const [name, before, after] of edits) {
    if (before === after) continue;
    assert.equal(await readFile(name, "utf8"), before, name);
    await writeFile(name, after);
  }
}
console.log((apply ? "Applied" : "Verified prospective") + " two-input spot-weld replay and contact admission");
