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
    assert.equal(after.split(anchor).length, 2, `missing or ambiguous source anchor ${file}: ${anchor}`);
    after = after.replace(anchor, replacement);
  }
  edits.push({ path, before, after });
}

const resolve = `fn vibration_progress(bounds: Option<[[f64; 3]; 2]>, previous: Option<VibrationProgress>, measure: &ProcessMeasure) -> Result<VibrationProgress, BrepError> {
    let ProcessMeasure::VibrateConcrete { needle_radius, needle_length, immersion_depth, action_radius, duration_seconds, pose } = measure else {
        return Err(BrepError::InvalidInput("expected a concrete vibration operation".into()));
    };
    let bounds = bounds.ok_or_else(|| BrepError::Operation("vibration requires an intact aligned fresh concrete box".into()))?;
    let needle = VibrationNeedle { radius: *needle_radius, length: *needle_length, immersion_depth: *immersion_depth, action_radius: *action_radius, duration_seconds: *duration_seconds };
    let region = resolve_vibration(needle, pose, bounds, true)
        .ok_or_else(|| BrepError::Operation("vibrator needle does not fit the fresh layer".into()))?;
    advance_vibration(previous, region).ok_or_else(|| BrepError::Operation("vibration insertion does not overlap the previous zone".into()))
}

`;

const admission = `/// 📳️ Checks vibration against the actual live piece at the insertion cursor.
pub fn validate_vibration_at(scene: &ProcessWorkingScene, cursor: usize, input: &str, measure: &ProcessMeasure) -> Result<(), BrepError> {
    ProcessPreviewReplay::shared(|preview| preview.validate_vibration(scene, cursor, input, measure))
}

`;

await update("🌳tree/🧮️evaluation/🦀️.rs", [
  ["use std::sync::Arc;", "use std::sync::Arc;\nuse crate::vibration::{advance_vibration, resolve_vibration, VibrationNeedle, VibrationProgress};"],
  ["    curing: Option<crate::curing::ConcreteCuringState>,", "    curing: Option<crate::curing::ConcreteCuringState>,\n    vibration_stock: bool,\n    vibration: Option<VibrationProgress>,"],
  ["bounds: BoundingBox { min: bounds.min, max: bounds.max }, curing: None", "bounds: BoundingBox { min: bounds.min, max: bounds.max }, curing: None, vibration_stock: false, vibration: None"],
  ["fn record_of(kernel:", resolve + "fn record_of(kernel:"],
  ["    let tool = tool_solid_for_measure(kernel, measure)?;", `    if matches!(measure, ProcessMeasure::VibrateConcrete { .. }) {
        let bounds = input.vibration_stock.then_some([input.bounds.min, input.bounds.max]);
        let vibration = vibration_progress(bounds, input.vibration, measure)?;
        return Ok(StepResult { outputs: vec![PieceRecord { vibration: Some(vibration), ..input.clone() }], component: None, failure: None });
    }
    let tool = tool_solid_for_measure(kernel, measure)?;`],
  ["PieceRecord { curing: Some(curing), ..input.clone() }", "PieceRecord { curing: Some(curing), vibration_stock: false, ..input.clone() }"],
  ["pub struct ReplayedPiece {", "pub struct ReplayedPiece {\n    vibration_bounds: Option<[[f64; 3]; 2]>,\n    pub vibration: Option<VibrationProgress>,"],
  ["attachment: true, curing: None", "attachment: true, curing: None, vibration_bounds: None, vibration: None"],
  ["attachment: false, curing: record.curing", "attachment: false, curing: record.curing, vibration_bounds: record.vibration_stock.then_some([record.bounds.min, record.bounds.max]), vibration: record.vibration"],
  ["record.curing = Some(crate::curing::ConcreteCuringState::default()); }", `record.curing = Some(crate::curing::ConcreteCuringState::default()); }
            record.vibration_stock = scene.stock.material == Some(semio_s_artifact_process_process3d_model::snapshot::StockMaterial::FreshConcrete)
                && matches!(scene.stock.solid, WorkingSolid::Box { .. }) && scene.stock.pose.angle == 0.0;`],
  ["        ProcessMeasure::WetCure { .. } => TreeMeasureKind::WetCure,", "        ProcessMeasure::WetCure { .. } => TreeMeasureKind::WetCure,\n        ProcessMeasure::VibrateConcrete { .. } => TreeMeasureKind::VibrateConcrete,"],
  ["//#region 🔖️Preview", admission + "//#region 🔖️Preview"],
  ["pub struct ProcessedPiece {", "pub struct ProcessedPiece {\n    pub vibration: Option<VibrationProgress>,"],
  ["    /// 📐️ The summed volume of every leaf piece", `    /// 📍️ Reuses certified stock and insertion history from the cached replay prefix.
    pub fn validate_vibration(&mut self, scene: &ProcessWorkingScene, cursor: usize, input: &str, measure: &ProcessMeasure) -> Result<(), BrepError> {
        let result = replay_tree(&mut self.replay, scene, Some(cursor)).and_then(|tree| {
            let piece = tree.leaves().find(|piece| piece.id == input)
                .ok_or_else(|| BrepError::Operation("vibration input is not a live piece".into()))?;
            vibration_progress(piece.vibration_bounds, piece.vibration, measure).map(|_| ())
        });
        self.replay.retire_unreferenced();
        result
    }

    /// 📐️ The summed volume of every leaf piece`],
  ["attachment: piece.attachment, curing: piece.curing", "attachment: piece.attachment, curing: piece.curing, vibration: piece.vibration"],
]);
await update("🌳tree/🦀️.rs", [["    WetCure,", "    WetCure,\n    VibrateConcrete,"]]);
await update("🦀️.rs", [["pub use evaluation::{", "pub use evaluation::{validate_vibration_at, "]]);
await update("🧪️tests/🔬️unit/🦀️.rs", [[
  "//#region 🧪️KernelReplay",
  `/// 📳️ Vibration uses certified fresh stock and preserves geometry while recording contiguous insertions.
#[test]
fn concrete_vibration_replay_uses_the_canonical_stock_and_cursor() {
    use semio_s_artifact_process_process3d_model::snapshot::{piece_id, StockMaterial};
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️cases/concrete-vibration.json")).unwrap();
    let operation = &fixture["operation"];
    let field = |key: &str| operation[key].as_f64().unwrap();
    let min: [f64; 3] = serde_json::from_value(fixture["stock"]["min"].clone()).unwrap();
    let max: [f64; 3] = serde_json::from_value(fixture["stock"]["max"].clone()).unwrap();
    let mut scene = ProcessWorkingScene {
        stock: Stock {
            material: Some(StockMaterial::FreshConcrete),
            pose: Pose { position: std::array::from_fn(|axis| (min[axis] + max[axis]) * 0.5), ..Pose::default() },
            solid: WorkingSolid::Box { width: max[0] - min[0], depth: max[1] - min[1], height: max[2] - min[2] },
            ..Stock::default()
        },
        steps: Vec::new(),
    };
    for (index, row) in fixture["sequence"].as_array().unwrap().iter().enumerate() {
        let input = scene.steps.last().map_or_else(|| scene.stock.id.clone(), |step| piece_id(&step.id, 0));
        let measure = ProcessMeasure::VibrateConcrete {
            needle_radius: field("needleRadius"), needle_length: field("needleLength"),
            immersion_depth: field("immersionDepth"), action_radius: field("actionRadius"), duration_seconds: field("durationSeconds"),
            pose: Pose { position: serde_json::from_value(row["position"].clone()).unwrap(), ..Pose::default() },
        };
        assert_eq!(validate_vibration_at(&scene, index, &input, &measure).is_ok(), row["admitted"].as_bool().unwrap());
        scene.steps.push(ProcessStep {
            id: format!("insertion-{index}"), label: "Vibrate".into(), input, enabled: true,
            origin: Some(StepOrigin { machine_id: "pokerVibrator".into(), capability_id: "vibrate".into() }),
            measure,
        });
    }

    let mut replay = ProcessKernelReplay::new();
    let before = replay_tree(&mut replay, &scene, Some(0)).unwrap();
    let stock = before.leaves().next().unwrap();
    assert!((stock.volume - fixture["expected"]["stockVolume"].as_f64().unwrap()).abs() < 1e-12);
    assert!(stock.vibration.is_none());
    for cursor in 1..=scene.steps.len() {
        let state = replay_tree(&mut replay, &scene, Some(cursor)).unwrap();
        let expected = &fixture["sequence"][cursor - 1];
        assert_eq!(state.require_no_failure().is_ok(), expected["admitted"].as_bool().unwrap());
        if expected["admitted"].as_bool().unwrap() {
            let result = state.leaves().next().unwrap();
            assert_eq!(result.volume, stock.volume);
            assert_eq!(result.vibration.unwrap().passes, expected["passes"].as_u64().unwrap());
            assert_eq!(result.vibration.unwrap().dwell_seconds, expected["dwellSeconds"].as_f64().unwrap());
        }
    }
    let first = scene.steps[0].measure.clone();
    scene.stock.material = Some(StockMaterial::Concrete);
    assert!(validate_vibration_at(&scene, 0, &scene.stock.id, &first).is_err());
    scene.stock.material = Some(StockMaterial::FreshConcrete);
    scene.steps.truncate(1);
    scene.steps.push(ProcessStep { id: "cure".into(), label: "Wet Cure".into(), input: piece_id("insertion-0", 0), enabled: true,
        origin: Some(StepOrigin { machine_id: "curingSystem".into(), capability_id: "wetCure".into() }),
        measure: ProcessMeasure::WetCure { duration_seconds: 259200.0, blanket_width: 2.0, blanket_depth: 2.0, pose: Pose::default() } });
    let cured = replay_tree(&mut replay, &scene, Some(2)).unwrap();
    cured.require_no_failure().unwrap();
    assert_eq!(cured.leaves().next().unwrap().vibration.unwrap().passes, 1);
    assert!(validate_vibration_at(&scene, 2, &piece_id("cure", 0), &first).is_err());
}

//#region 🧪️KernelReplay`,
]]);

if (apply) {
  const model = await readFile(root + "📸️snapshot/📐️document-records/🦀️.rs", "utf8");
  assert(model.includes("VibrateConcrete {"), "apply the coordinated vibration model first");
  for (const { path, before } of edits) assert.equal(await readFile(path, "utf8"), before, path);
  for (const { path, before, after } of edits) {
    if (before === after) continue;
    assert.equal(await readFile(path, "utf8"), before, path);
    await writeFile(path, after);
  }
}
console.log(`${apply ? "Applied" : "Verified prospective"} concrete vibration replay and shared editor admission`);
