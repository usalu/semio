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
  ["use crate::shear::{", "use crate::press_brake::{resolve_air_bend, AirBendPlan, AirBendSettings};\nuse crate::shear::{"],
  ["fn certified_shear(bounds:", `fn certified_air_bend(bounds: Option<[[f64; 3]; 2]>, measure: &ProcessMeasure) -> Result<AirBendPlan, BrepError> {
    let ProcessMeasure::AirBend { die_opening, bend_length, max_stroke, bend_radius, bend_angle, max_thickness, table_length, pose } = measure else {
        return Err(BrepError::InvalidInput("expected an air bend".into()));
    };
    let bounds = bounds.ok_or_else(|| BrepError::Operation("air bending requires a certified aligned mild steel sheet".into()))?;
    let settings = AirBendSettings { die_opening: *die_opening, bend_length: *bend_length, max_stroke: *max_stroke,
        bend_radius: *bend_radius, bend_angle: *bend_angle, max_thickness: *max_thickness, table_length: *table_length };
    resolve_air_bend(settings, pose, bounds, true)
        .ok_or_else(|| BrepError::Operation("sheet, die shoulders, or stroke are outside the press-brake limits".into()))
}

fn certified_shear(bounds:`],
  ["    let tool = tool_solid_for_measure(kernel, measure)?;", `    if matches!(measure, ProcessMeasure::AirBend { .. }) {
        let bounds = (input.certified_stock == Some(StockMaterial::MildSteel)).then_some([input.bounds.min, input.bounds.max]);
        let plan = certified_air_bend(bounds, measure)?;
        let handle = kernel.bent_sheet_prism_sync(plan.span, plan.outline, plan.arc_center, plan.inside_radius, plan.thickness, plan.angle)?;
        return Ok(StepResult { outputs: vec![record_of(kernel, handle)?], component: None, failure: None });
    }
    let tool = tool_solid_for_measure(kernel, measure)?;`],
  ["        ProcessMeasure::ShearSheet { .. } => TreeMeasureKind::ShearSheet,",
    "        ProcessMeasure::ShearSheet { .. } => TreeMeasureKind::ShearSheet,\n        ProcessMeasure::AirBend { .. } => TreeMeasureKind::AirBend,"],
  ["//#region 🔖️Preview", `/// 📏️ Resolves the press-brake stroke and bent section for the current selected sheet.
pub fn air_bend_plan_at(scene: &ProcessWorkingScene, cursor: usize, input: &str, measure: &ProcessMeasure) -> Result<AirBendPlan, BrepError> {
    ProcessPreviewReplay::shared(|preview| preview.air_bend_plan(scene, cursor, input, measure))
}

/// 🗜️ Checks the die shoulder contact and stroke placement against live replay.
pub fn validate_air_bend_at(scene: &ProcessWorkingScene, cursor: usize, input: &str, measure: &ProcessMeasure) -> Result<(), BrepError> {
    air_bend_plan_at(scene, cursor, input, measure).map(|_| ())
}

//#region 🔖️Preview`],
  ["    /// 📐️ The summed volume of every leaf piece", `    /// 📄️ Looks up the selected flat sheet, including a valid output from a previous shear.
    pub fn air_bend_plan(&mut self, scene: &ProcessWorkingScene, cursor: usize, input: &str, measure: &ProcessMeasure) -> Result<AirBendPlan, BrepError> {
        let result = replay_tree(&mut self.replay, scene, Some(cursor)).and_then(|tree| {
            let piece = tree.leaves().find(|piece| piece.id == input)
                .ok_or_else(|| BrepError::Operation("press brake input is not a live sheet".into()))?;
            certified_air_bend(piece.certified_bounds(StockMaterial::MildSteel), measure)
        });
        self.replay.retire_unreferenced();
        result
    }

    /// 📐️ The summed volume of every leaf piece`],
]);
await update("🌳tree/🦀️.rs", [["    ShearSheet,", "    ShearSheet,\n    AirBend,"]]);
await update("🦀️.rs", [["pub use evaluation::{", "pub use evaluation::{air_bend_plan_at, validate_air_bend_at, "]]);
await update("🧪️tests/🔬️unit/🦀️.rs", [[
  "//#region 🧪️KernelReplay",
  `/// 🗜️ An admitted press stroke bends the actual kernel solid, conserving the section's material.
#[test]
fn air_bend_replays_the_exact_curved_sheet_and_refuses_excess_stroke() {
    use semio_s_artifact_process_process3d_model::snapshot::{piece_id, StockMaterial};
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️cases/press-brake.json")).unwrap();
    let op = &fixture["tool"];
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
    let measure = ProcessMeasure::AirBend {
        die_opening: field("dieOpening"), bend_length: field("span"), max_stroke: field("maxStroke"),
        bend_radius: field("insideRadius"), bend_angle: field("angle"), max_thickness: field("ratedThickness"),
        table_length: field("tableLength"),
        pose: Pose { position: serde_json::from_value(op["pose"]["position"].clone()).unwrap(), ..Pose::default() },
    };
    let stock = scene.stock.id.clone();
    let expected = &fixture["expected"];
    let plan = air_bend_plan_at(&scene, 0, &stock, &measure).unwrap();
    assert!((plan.stroke - expected["stroke"].as_f64().unwrap()).abs() < 1e-12);
    let mut limited = measure.clone();
    let ProcessMeasure::AirBend { max_stroke, .. } = &mut limited else { unreachable!() };
    *max_stroke = plan.stroke * 0.5;
    assert!(validate_air_bend_at(&scene, 0, &stock, &limited).is_err());
    scene.steps.push(ProcessStep { id: "bend".into(), label: "Air Bend".into(), input: stock.clone(), enabled: true,
        origin: Some(StepOrigin { machine_id: "pressBrake".into(), capability_id: "airBend".into() }), measure: measure.clone() });
    let mut replay = ProcessKernelReplay::new();
    let result = replay_tree(&mut replay, &scene, Some(1)).unwrap();
    result.require_no_failure().unwrap();
    assert_eq!(result.leaves().count(), 1);
    let piece = result.leaves().next().unwrap();
    assert_eq!(piece.id, piece_id("bend", 0));
    let volume = expected["volume"].as_f64().unwrap();
    assert!((piece.volume - volume).abs() < volume * 1e-5, "volume {} differed from {volume}", piece.volume);
    let bounds = replay.kernel().bounds_sync(&piece.handle).unwrap();
    assert!((bounds.max[2] - expected["movingNeutralTip"][1].as_f64().unwrap()).abs() < 1e-9);
    assert!((bounds.min[0] - min[0]).abs() < 1e-12);
    assert!((bounds.max[0] - max[0]).abs() < 1e-12);
    assert!(validate_air_bend_at(&scene, 1, &piece.id, &measure).is_err());
    scene.stock.material = None;
    assert!(validate_air_bend_at(&scene, 0, &stock, &measure).is_err());
}

//#region 🧪️KernelReplay`,
]]);

if (apply) {
  const model = await readFile(root + "📸️snapshot/📐️document-records/🦀️.rs", "utf8");
  assert(model.includes("AirBend {"), "apply the coordinated air-bend model first");
  for (const { path, before } of edits) assert.equal(await readFile(path, "utf8"), before, path);
  for (const { path, before, after } of edits) {
    if (before === after) continue;
    assert.equal(await readFile(path, "utf8"), before, path);
    await writeFile(path, after);
  }
}
console.log(`${apply ? "Applied" : "Verified prospective"} press-brake replay and shared editor admission`);
