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
  ["use crate::tree::{AttachmentNode,", "use crate::assembly_members::member_placement_bounds;\nuse crate::tree::{AttachmentNode,"],
  ["fn run_step(kernel: &mut Brep, input: &PieceRecord, stock_pose:", `fn member_bounds(
    measure: &ProcessMeasure,
    occupied: impl IntoIterator<Item = [[f64; 3]; 2]>,
) -> Result<Option<[[f64; 3]; 2]>, &'static str> {
    let ProcessMeasure::PlaceMember { width, depth, height, pose, .. } = measure else {
        return Ok(None);
    };
    if pose.angle != 0.0 || !pose.axis.iter().all(|value| value.is_finite()) {
        return Err("assembly blank must be axis aligned");
    }
    member_placement_bounds(pose.position, [*width, *depth, *height], occupied)
        .map(Some)
        .ok_or("blank dimensions or occupied space prevent placement")
}

fn run_step(kernel: &mut Brep, input: &PieceRecord, stock_pose:`],
  ["    if matches!(measure, ProcessMeasure::ToolChange { .. }) {", `    if let ProcessMeasure::PlaceMember { width, depth, height, material, pose } = measure {
        let handle = kernel.box_prim(*width, *depth, *height)?;
        let handle = if pose.position == [0.0; 3] { handle } else { kernel.translate(&handle, pose.position)? };
        let mut blank = record_of(kernel, handle, Some(*material))?;
        blank.certified_stock = Some(*material);
        if material.is_concrete() { blank.curing = Some(crate::curing::ConcreteCuringState::default()); }
        return Ok(StepResult { outputs: vec![input.clone(), blank], component: None, failure: None });
    }
    if matches!(measure, ProcessMeasure::ToolChange { .. }) {`],
  ["pub struct ReplayedPiece {\n    material:", "pub struct ReplayedPiece {\n    member_id: Option<Arc<str>>,\n    bounds: [[f64; 3]; 2],\n    material:"],
  ["impl ReplayedPiece {\n", `impl ReplayedPiece {
    /// 🏷️ Physical member identity across single-output operations and assembly placement.
    pub fn member_id(&self) -> Option<&str> { self.member_id.as_deref() }

`],
  ["struct Slot {\n    signature:", "struct Slot {\n    member_id: Option<Arc<str>>,\n    signature:"],
  ["        ProcessMeasure::ThroughProfile { .. } => TreeMeasureKind::ThroughProfile,", "        ProcessMeasure::ThroughProfile { .. } => TreeMeasureKind::ThroughProfile,\n        ProcessMeasure::PlaceMember { .. } => TreeMeasureKind::PlaceMember,"],
  ["attachment: true, curing: None, material: None,", "attachment: true, curing: None, member_id: None, bounds: [node.bounds.min, node.bounds.max], material: None,"],
  ["attachment: false, curing: record.curing, material: record.material,", "attachment: false, curing: record.curing, member_id: self.slots[slot].member_id.clone(), bounds: [record.bounds.min, record.bounds.max], material: record.material,"],
  ["slots: vec![Slot { signature: stock_signature,", "slots: vec![Slot { member_id: Some(Arc::from(scene.stock.id.as_str())), signature: stock_signature,"],
  ["let count = referenced.get(step.id.as_str()).map_or(1, |highest| highest + 1);", "let expected = if step.enabled && matches!(step.measure, ProcessMeasure::PlaceMember { .. }) { 2 } else { 1 };\n            let count = referenced.get(step.id.as_str()).map_or(expected, |highest| expected.max(highest + 1));"],
  ["assembly.slots.push(Slot { signature: output_signature(input_signature, output),", "assembly.slots.push(Slot { member_id: None, signature: output_signature(input_signature, output),"],
  ["            let result = if let Err(reason) = validation {", `            let validation = validation.and_then(|()| member_bounds(&step.measure, assembly.slots.iter()
                .filter(|slot| slot.consumer.is_none() || slot.consumer == Some(index))
                .map(|slot| [slot.record.bounds.min, slot.record.bounds.max])).map(|_| ()));
            let result = if let Err(reason) = validation {`],
  ["        let outputs = results.into_iter().zip(signatures).enumerate().map", `        let carries_member = results.len() == 1 || matches!(step.measure, ProcessMeasure::PlaceMember { .. });
        let input_member = assembly.slots[input].member_id.clone();
        let outputs = results.into_iter().zip(signatures).enumerate().map`],
  ["            assembly.slots.push(Slot { signature, record, producer: Some(index), index: output, consumer: None, placeholder: false });\n            let slot = assembly.slots.len() - 1;\n            by_id.insert(piece_id(&step.id, output), slot);", `            let id = piece_id(&step.id, output);
            let member_id = if output == 0 && carries_member { input_member.clone() } else { Some(Arc::from(id.as_str())) };
            assembly.slots.push(Slot { member_id, signature, record, producer: Some(index), index: output, consumer: None, placeholder: false });
            let slot = assembly.slots.len() - 1;
            by_id.insert(id, slot);`],
  ["/// 🔍️ Checks a tool change against its actual selected input", `/// 🧱️ Proves an independent blank can occupy the authored envelope at the insertion cursor.
pub fn validate_member_placement_at(scene: &ProcessWorkingScene, cursor: usize, input: &str, measure: &ProcessMeasure) -> Result<[[f64; 3]; 2], BrepError> {
    ProcessPreviewReplay::shared(|preview| {
        let result = replay_tree(&mut preview.replay, scene, Some(cursor)).and_then(|tree| {
            tree.require_no_failure()?;
            if !tree.leaves().any(|piece| piece.id == input) {
                return Err(BrepError::InvalidInput("placement input is not a live member".into()));
            }
            member_bounds(measure, tree.leaves().map(|piece| piece.bounds))
                .map_err(|reason| BrepError::InvalidInput(reason.into()))?
                .ok_or_else(|| BrepError::InvalidInput("expected an assembly-member placement".into()))
        });
        preview.replay.retire_unreferenced();
        result
    })
}

/// 🔍️ Checks a tool change against its actual selected input`],
]);
await edit("🌳tree/🦀️.rs", [["    ThroughProfile,", "    ThroughProfile,\n    PlaceMember,"]]);
await edit("🦀️.rs", [
  ["pub use evaluation::{through_profile_plan_at,", "pub use evaluation::{validate_member_placement_at, through_profile_plan_at,"],
  ["ProcessMeasure::BandSawCurve { .. } | ProcessMeasure::AnnularDrill { .. } | ProcessMeasure::ThroughProfile { .. } =>", "ProcessMeasure::PlaceMember { .. } | ProcessMeasure::BandSawCurve { .. } | ProcessMeasure::AnnularDrill { .. } | ProcessMeasure::ThroughProfile { .. } =>"],
  ["ProcessMeasure::WetCure { .. } | ProcessMeasure::ToolChange { .. } | ProcessMeasure::VibrateConcrete { .. } | ProcessMeasure::ShearSheet { .. } | ProcessMeasure::AirBend { .. } => 0.0,", "ProcessMeasure::PlaceMember { .. } | ProcessMeasure::WetCure { .. } | ProcessMeasure::ToolChange { .. } | ProcessMeasure::VibrateConcrete { .. } | ProcessMeasure::ShearSheet { .. } | ProcessMeasure::AirBend { .. } => 0.0,"],
]);
await edit("🧪️tests/🔬️unit/🦀️.rs", [[
  "/// 💧️ Wet curing passes the input geometry",
  `/// 🪵️ Replays a blank as its own member and keeps the original through the placement step.
#[test]
fn placement_preserves_member_identity_and_rejects_all_live_collisions() {
    use semio_s_artifact_process_process3d_model::snapshot::{piece_id, StockMaterial};
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️cases/member-placement.json")).unwrap();
    let [[x0, y0, z0], [x1, y1, z1]]: [[f64; 3]; 2] = serde_json::from_value(fixture["stock"].clone()).unwrap();
    let [width, depth, height]: [f64; 3] = serde_json::from_value(fixture["dimensions"].clone()).unwrap();
    let mut scene = ProcessWorkingScene::default();
    scene.stock.solid = WorkingSolid::Box { width: x1 - x0, depth: y1 - y0, height: z1 - z0 };
    scene.stock.pose.position = [(x0 + x1) / 2.0, (y0 + y1) / 2.0, (z0 + z1) / 2.0];
    scene.stock.material = Some(StockMaterial::MildSteel);
    let measure = ProcessMeasure::PlaceMember { width, depth, height, material: StockMaterial::MildSteel,
        pose: Pose { position: serde_json::from_value(fixture["cases"][0]["origin"].clone()).unwrap(), ..Pose::default() } };
    let original = scene.stock.id.clone();
    let expected: [[f64; 3]; 2] = serde_json::from_value(fixture["cases"][0]["bounds"].clone()).unwrap();
    assert_eq!(validate_member_placement_at(&scene, 0, &original, &measure).unwrap(), expected);
    scene.steps.push(ProcessStep { id: "blank".into(), label: "Blank".into(), input: original.clone(), enabled: true, origin: None, measure: measure.clone() });
    let mut replay = ProcessKernelReplay::new();
    let result = replay_tree(&mut replay, &scene, Some(1)).unwrap();
    result.require_no_failure().unwrap();
    assert_eq!(result.leaves().count(), 2);
    let base_id = piece_id("blank", 0);
    let blank_id = piece_id("blank", 1);
    let base = result.leaves().find(|piece| piece.id == base_id).unwrap();
    let blank = result.leaves().find(|piece| piece.id == blank_id).unwrap();
    assert_eq!(base.member_id(), Some(original.as_str()));
    assert_eq!(blank.member_id(), Some(blank_id.as_str()));
    assert!((blank.volume - width * depth * height).abs() < 1e-14);
    assert!(validate_member_placement_at(&scene, 1, &base_id, &measure).is_err());
    scene.steps[0].enabled = false;
    let disabled = replay_tree(&mut replay, &scene, Some(1)).unwrap();
    assert_eq!(disabled.leaves().count(), 1);
    assert_eq!(disabled.leaves().next().unwrap().member_id(), Some(original.as_str()));
}

/// 💧️ Wet curing passes the input geometry`,
]]);
if (apply) {
  const model = await readFile(root + "../📸️snapshot/📐️document-records/🦀️.rs", "utf8");
  assert(model.includes("PlaceMember {"), "apply the coordinated member placement model first");
  for (const [name, before] of edits) assert.equal(await readFile(name, "utf8"), before, name);
  for (const [name, before, after] of edits) {
    if (before === after) continue;
    assert.equal(await readFile(name, "utf8"), before, name);
    await writeFile(name, after);
  }
}
console.log((apply ? "Applied" : "Verified prospective") + " assembly-member replay and collision admission");
