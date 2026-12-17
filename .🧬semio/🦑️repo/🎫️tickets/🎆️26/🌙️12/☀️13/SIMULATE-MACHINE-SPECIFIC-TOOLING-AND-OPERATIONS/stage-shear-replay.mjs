import assert from "node:assert/strict";
import { readFile, writeFile } from "node:fs/promises";

const root = "✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/";
const inference = root + "💡️inferences/";
const apply = Bun.argv.includes("--apply");
const edits = [];
async function update(file, replacements) {
  const path = inference + file;
  const before = await readFile(path, "utf8");
  let after = before;
  for (const [anchor, replacement] of replacements) {
    if (after.includes(replacement)) continue;
    assert.equal(after.split(anchor).length, 2, `missing or ambiguous source ${file}: ${anchor}`);
    after = after.replace(anchor, replacement);
  }
  edits.push({ path, before, after });
}

await update("🌳tree/🧮️evaluation/🦀️.rs", [
  ["use crate::vibration::{", "use crate::shear::{resolve_shear, ShearPlan, ShearSettings};\nuse crate::vibration::{"],
  ["use semio_s_artifact_process_process3d_model::snapshot::{attachment_id, piece_id, piece_producer};",
    "use semio_s_artifact_process_process3d_model::snapshot::{attachment_id, piece_id, piece_producer, StockMaterial};"],
  ["    vibration_stock: bool,", "    certified_stock: Option<StockMaterial>,"],
  ["vibration_stock: false, vibration: None", "certified_stock: None, vibration: None"],
  ["fn vibration_progress(bounds:", `fn certified_shear(bounds: Option<[[f64; 3]; 2]>, measure: &ProcessMeasure) -> Result<ShearPlan, BrepError> {
    let ProcessMeasure::ShearSheet { gap, length, max_thickness, rake, pose } = measure else {
        return Err(BrepError::InvalidInput("expected a sheet shear".into()));
    };
    let bounds = bounds.ok_or_else(|| BrepError::Operation("shearing requires a certified aligned mild steel sheet".into()))?;
    let settings = ShearSettings { gap: *gap, length: *length, max_thickness: *max_thickness, rake: *rake };
    resolve_shear(settings, pose, bounds, true)
        .ok_or_else(|| BrepError::Operation("sheet or blade position is outside the shear limits".into()))
}

fn vibration_progress(bounds:`],
  ["vibration_stock: false, ..input.clone()", "certified_stock: input.certified_stock.map(|_| StockMaterial::Concrete), ..input.clone()"],
  ["input.vibration_stock.then_some([input.bounds.min, input.bounds.max])", "(input.certified_stock == Some(StockMaterial::FreshConcrete)).then_some([input.bounds.min, input.bounds.max])"],
  ["    let tool = tool_solid_for_measure(kernel, measure)?;", `    if matches!(measure, ProcessMeasure::ShearSheet { .. }) {
        let bounds = (input.certified_stock == Some(StockMaterial::MildSteel)).then_some([input.bounds.min, input.bounds.max]);
        let plan = certified_shear(bounds, measure)?;
        let mut outputs = Vec::with_capacity(plan.pieces.len());
        for [min, max] in plan.pieces {
            let pose = Pose { position: std::array::from_fn(|axis| min[axis] + (max[axis] - min[axis]) * 0.5), ..Pose::default() };
            let shape = WorkingSolid::Box { width: max[0] - min[0], depth: max[1] - min[1], height: max[2] - min[2] };
            let handle = solid_for_spec(kernel, &shape, &pose)?;
            let mut record = record_of(kernel, handle)?;
            record.certified_stock = input.certified_stock;
            outputs.push(record);
        }
        return Ok(StepResult { outputs, component: None, failure: None });
    }
    let tool = tool_solid_for_measure(kernel, measure)?;`],
  ["    vibration_bounds: Option<[[f64; 3]; 2]>,", "    certified_stock: Option<(StockMaterial, [[f64; 3]; 2])>,"],
  ["/// 🌳️ A replayed tree with the live kernel handle", `impl ReplayedPiece {
    fn certified_bounds(&self, material: StockMaterial) -> Option<[[f64; 3]; 2]> {
        self.certified_stock.filter(|(found, _)| *found == material).map(|(_, bounds)| bounds)
    }
}

/// 🌳️ A replayed tree with the live kernel handle`],
  ["attachment: true, curing: None, vibration_bounds: None", "attachment: true, curing: None, certified_stock: None"],
  ["vibration_bounds: record.vibration_stock.then_some([record.bounds.min, record.bounds.max])",
    "certified_stock: record.certified_stock.map(|material| (material, [record.bounds.min, record.bounds.max]))"],
  [`record.vibration_stock = scene.stock.material == Some(semio_s_artifact_process_process3d_model::snapshot::StockMaterial::FreshConcrete)
                && matches!(scene.stock.solid, WorkingSolid::Box { .. }) && scene.stock.pose.angle == 0.0;`,
    `record.certified_stock = scene.stock.material.filter(|_| matches!(scene.stock.solid, WorkingSolid::Box { .. })
                && scene.stock.pose.angle == 0.0 && scene.stock.pose.axis.iter().all(|value| value.is_finite()));`],
  ["        ProcessMeasure::VibrateConcrete { .. } => TreeMeasureKind::VibrateConcrete,",
    "        ProcessMeasure::VibrateConcrete { .. } => TreeMeasureKind::VibrateConcrete,\n        ProcessMeasure::ShearSheet { .. } => TreeMeasureKind::ShearSheet,"],
  ["//#region 🔖️Preview", `/// 📏️ Resolves the selected sheet stroke using the current cached replay prefix.
pub fn shear_plan_at(scene: &ProcessWorkingScene, cursor: usize, input: &str, measure: &ProcessMeasure) -> Result<ShearPlan, BrepError> {
    ProcessPreviewReplay::shared(|preview| preview.shear_plan(scene, cursor, input, measure))
}

/// 🗜️ Checks the same sheet fit and edge stroke as the editor preview.
pub fn validate_shear_at(scene: &ProcessWorkingScene, cursor: usize, input: &str, measure: &ProcessMeasure) -> Result<(), BrepError> {
    shear_plan_at(scene, cursor, input, measure).map(|_| ())
}

//#region 🔖️Preview`],
  ["vibration_progress(piece.vibration_bounds, piece.vibration, measure).map(|_| ())",
    "vibration_progress(piece.certified_bounds(StockMaterial::FreshConcrete), piece.vibration, measure).map(|_| ())"],
  ["    /// 📐️ The summed volume of every leaf piece", `    /// 📄️ Uses the live selected piece, including sheet outputs of prior shear strokes.
    pub fn shear_plan(&mut self, scene: &ProcessWorkingScene, cursor: usize, input: &str, measure: &ProcessMeasure) -> Result<ShearPlan, BrepError> {
        let result = replay_tree(&mut self.replay, scene, Some(cursor)).and_then(|tree| {
            let piece = tree.leaves().find(|piece| piece.id == input)
                .ok_or_else(|| BrepError::Operation("shear input is not a live sheet".into()))?;
            certified_shear(piece.certified_bounds(StockMaterial::MildSteel), measure)
        });
        self.replay.retire_unreferenced();
        result
    }

    /// 📍️ Checks the selected sheet against this replay's existing prefix.
    pub fn validate_shear(&mut self, scene: &ProcessWorkingScene, cursor: usize, input: &str, measure: &ProcessMeasure) -> Result<(), BrepError> {
        self.shear_plan(scene, cursor, input, measure).map(|_| ())
    }

    /// 📐️ The summed volume of every leaf piece`],
]);
await update("🌳tree/🦀️.rs", [["    VibrateConcrete,", "    VibrateConcrete,\n    ShearSheet,"]]);
await update("🦀️.rs", [["pub use evaluation::{", "pub use evaluation::{shear_plan_at, validate_shear_at, "]]);
await update("🧪️tests/🔬️unit/🦀️.rs", [[
  "//#region 🧪️KernelReplay",
  `/// ✂️ An exact guillotine stroke produces two actual kernel solids without chip volume.
#[test]
fn guillotine_shear_partitions_the_selected_sheet_and_preserves_volume() {
    use semio_s_artifact_process_process3d_model::snapshot::{piece_id, StockMaterial};
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️cases/sheet-shear.json")).unwrap();
    let op = &fixture["operation"];
    let field = |key: &str| op[key].as_f64().unwrap();
    let min: [f64; 3] = serde_json::from_value(fixture["sheet"]["min"].clone()).unwrap();
    let max: [f64; 3] = serde_json::from_value(fixture["sheet"]["max"].clone()).unwrap();
    let mut scene = ProcessWorkingScene {
        stock: Stock {
            material: Some(StockMaterial::MildSteel),
            pose: Pose { position: std::array::from_fn(|axis| (min[axis] + max[axis]) * 0.5), ..Pose::default() },
            solid: WorkingSolid::Box { width: max[0] - min[0], depth: max[1] - min[1], height: max[2] - min[2] },
            ..Stock::default()
        },
        steps: Vec::new(),
    };
    let measure = ProcessMeasure::ShearSheet {
        gap: field("gap"), length: field("length"), max_thickness: field("maxThickness"), rake: field("rake"),
        pose: Pose { position: serde_json::from_value(op["pose"]["position"].clone()).unwrap(), ..Pose::default() },
    };
    let stock = scene.stock.id.clone();
    let plan = shear_plan_at(&scene, 0, &stock, &measure).unwrap();
    assert_eq!(plan.pieces[0][1][1], fixture["expected"]["sharesCutPlaneAt"].as_f64().unwrap());
    let step = |id: &str, input, measure| ProcessStep {
        id: id.into(), label: "Shear Cut".into(), input, enabled: true,
        origin: Some(StepOrigin { machine_id: "guillotineShear".into(), capability_id: "shear".into() }),
        measure,
    };
    scene.steps.push(step("shear", stock.clone(), measure.clone()));
    let mut replay = ProcessKernelReplay::new();
    let before = replay_tree(&mut replay, &scene, Some(0)).unwrap();
    let original = before.leaves().next().unwrap().volume;
    let after = replay_tree(&mut replay, &scene, Some(1)).unwrap();
    after.require_no_failure().unwrap();
    let pieces: Vec<_> = after.leaves().collect();
    assert_eq!(pieces.len(), 2);
    for (index, piece) in pieces.iter().enumerate() {
        assert_eq!(piece.id, piece_id("shear", index));
        assert!((piece.volume - fixture["expected"]["volumes"][index].as_f64().unwrap()).abs() < 1e-12);
    }
    assert!((pieces.iter().map(|piece| piece.volume).sum::<f64>() - original).abs() < 1e-12);
    assert!(validate_shear_at(&scene, 1, &stock, &measure).is_err());
    let mut next = measure.clone();
    let ProcessMeasure::ShearSheet { pose, .. } = &mut next else { unreachable!() };
    pose.position[1] = -0.15;
    let selected = piece_id("shear", 0);
    assert!(validate_shear_at(&scene, 1, &selected, &next).is_ok());
    assert!(validate_shear_at(&scene, 1, &piece_id("shear", 1), &next).is_err());
    scene.steps.push(step("second", selected, next));
    let final_state = replay_tree(&mut replay, &scene, Some(2)).unwrap();
    final_state.require_no_failure().unwrap();
    assert_eq!(final_state.leaves().count(), 3);
    assert!((final_state.leaves().map(|piece| piece.volume).sum::<f64>() - original).abs() < 1e-12);
    scene.stock.material = None;
    assert!(validate_shear_at(&scene, 0, &stock, &measure).is_err());
}

//#region 🧪️KernelReplay`,
]]);

if (apply) {
  const model = await readFile(root + "📸️snapshot/📐️document-records/🦀️.rs", "utf8");
  assert(model.includes("ShearSheet {"), "apply the coordinated shear model first");
  for (const { path, before } of edits) assert.equal(await readFile(path, "utf8"), before, path);
  for (const { path, before, after } of edits) {
    if (before === after) continue;
    assert.equal(await readFile(path, "utf8"), before, path);
    await writeFile(path, after);
  }
}
console.log(`${apply ? "Applied" : "Verified prospective"} guillotine shear replay and shared editor admission`);
