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
  ["use crate::band_saw::{", "use crate::annular_drilling::{resolve_annular_drill, AnnularDrillPlan, AnnularDrillSettings};\nuse crate::band_saw::{"],
  ["fn certified_band_saw(bounds:", `fn certified_annular_drill(bounds: Option<[[f64; 3]; 2]>, measure: &ProcessMeasure) -> Result<AnnularDrillPlan, BrepError> {
    let ProcessMeasure::AnnularDrill { outer_radius, wall_thickness, stroke_depth, required_material, pose } = measure else {
        return Err(BrepError::InvalidInput("expected an annular drill".into()));
    };
    let bounds = bounds.ok_or_else(|| BrepError::Operation("annular drilling requires an aligned rectangular blank of the mounted machine's declared material".into()))?;
    let settings = AnnularDrillSettings { outer_radius: *outer_radius, wall_thickness: *wall_thickness, stroke_depth: *stroke_depth, material: *required_material };
    resolve_annular_drill(settings, pose, Some(bounds), Some(*required_material))
        .ok_or_else(|| BrepError::Operation("annular cutter cannot cross the full stock thickness with a retained core and clear stock edges".into()))
}

fn certified_band_saw(bounds:`],
  ["    if matches!(measure, ProcessMeasure::BandSawCurve { .. }) {", `    if let ProcessMeasure::AnnularDrill { pose, stroke_depth, required_material, .. } = measure {
        let bounds = (input.certified_stock == Some(*required_material)).then_some([input.bounds.min, input.bounds.max]);
        let plan = certified_annular_drill(bounds, measure)?;
        let [outside, core] = kernel.annular_drill_sync(&input.handle, pose.position, plan.outer_radius, plan.inner_radius, *stroke_depth)?;
        let mut outside = record_of(kernel, outside)?;
        outside.bore = kernel.topological_open_bore(outside.handle.as_str());
        let core = record_of(kernel, core)?;
        return Ok(StepResult { outputs: vec![outside, core], component: None, failure: None });
    }
    if matches!(measure, ProcessMeasure::BandSawCurve { .. }) {`],
  ["        ProcessMeasure::BandSawCurve { .. } => TreeMeasureKind::BandSawCurve,", "        ProcessMeasure::BandSawCurve { .. } => TreeMeasureKind::BandSawCurve,\n        ProcessMeasure::AnnularDrill { .. } => TreeMeasureKind::AnnularDrill,"],
  ["/// 🪚️ Resolves kerf walls", `/// 🕳️ Resolves the mounted annular tool against a certified stock piece at the insertion cursor.
pub fn annular_drill_plan_at(scene: &ProcessWorkingScene, cursor: usize, input: &str, measure: &ProcessMeasure) -> Result<AnnularDrillPlan, BrepError> {
    let ProcessMeasure::AnnularDrill { required_material, .. } = measure else {
        return Err(BrepError::InvalidInput("expected an annular drill".into()));
    };
    ProcessPreviewReplay::shared(|preview| {
        let bounds = preview.certified_stock_bounds(scene, cursor, input, *required_material)?;
        certified_annular_drill(bounds, measure)
    })
}

/// 🎯️ Checks the same mounting, stroke, and stock-edge clearance used by the preview.
pub fn validate_annular_drill_at(scene: &ProcessWorkingScene, cursor: usize, input: &str, measure: &ProcessMeasure) -> Result<(), BrepError> {
    annular_drill_plan_at(scene, cursor, input, measure).map(|_| ())
}

/// 🪚️ Resolves kerf walls`],
  ["preview.band_saw_bounds(scene, cursor, input)?", "preview.certified_stock_bounds(scene, cursor, input, StockMaterial::Timber)?"],
  ["preview.band_saw_bounds(scene, cursor, input)).ok()??", "preview.certified_stock_bounds(scene, cursor, input, StockMaterial::Timber)).ok()??"],
  ["    /// 🪵️ Resolves the selected timber and rejects a failed prefix before inspecting its leaves.\n    fn band_saw_bounds(&mut self, scene: &ProcessWorkingScene, cursor: usize, input: &str) -> Result<Option<[[f64; 3]; 2]>, BrepError> {",
   "    /// 📦️ Resolves the selected certified stock after verifying the replay prefix.\n    fn certified_stock_bounds(&mut self, scene: &ProcessWorkingScene, cursor: usize, input: &str, material: StockMaterial) -> Result<Option<[[f64; 3]; 2]>, BrepError> {"],
  ['BrepError::Operation("band saw input is not a live piece".into())', 'BrepError::Operation("selected input is not a live piece".into())'],
  ["Ok(piece.certified_bounds(StockMaterial::Timber))", "Ok(piece.certified_bounds(material))"],
]);
await update("🌳tree/🦀️.rs", [["    BandSawCurve,", "    BandSawCurve,\n    AnnularDrill,"]]);
await update("🦀️.rs", [["pub use evaluation::{band_saw_plan_at,", "pub use evaluation::{annular_drill_plan_at, validate_annular_drill_at, band_saw_plan_at,"]]);
await update("🧪️tests/🔬️unit/🦀️.rs", [[
  "//#region 🧪️KernelReplay",
  `/// 🕳️ An annular drill leaves a reusable core and keeps the annular removal independent of the bore volume.
#[test]
fn annular_drill_replays_a_through_bore_and_retains_the_core() {
    use semio_s_artifact_process_process3d_model::snapshot::{piece_id, StockMaterial};
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️cases/annular-drilling.json")).unwrap();
    let number = |parent: &str, key: &str| fixture[parent][key].as_f64().unwrap();
    let [width, depth, height] = ["width", "depth", "height"].map(|key| number("stock", key));
    let entry = serde_json::from_value(fixture["tool"]["entry"].clone()).unwrap();
    for (required_material, machine_id, capability_id) in [
        (StockMaterial::MildSteel, "magDrill", "annularCut"),
        (StockMaterial::Concrete, "coreDrill", "core"),
    ] {
        let mut scene = ProcessWorkingScene {
            stock: Stock { material: Some(required_material), solid: WorkingSolid::Box { width, depth, height }, ..Stock::default() },
            steps: Vec::new(),
        };
        let measure = ProcessMeasure::AnnularDrill {
            outer_radius: number("tool", "outerRadius"), wall_thickness: number("tool", "wallThickness"),
            stroke_depth: number("tool", "strokeDepth"), required_material, pose: Pose { position: entry, ..Pose::default() },
        };
        let stock = scene.stock.id.clone();
        let plan = annular_drill_plan_at(&scene, 0, &stock, &measure).unwrap();
        assert!((plan.removed_volume - number("expected", "removedVolume")).abs() < 1e-14);
        let mut invalid = measure.clone();
        let ProcessMeasure::AnnularDrill { stroke_depth, .. } = &mut invalid else { unreachable!() };
        *stroke_depth = height * 0.5;
        scene.steps.push(ProcessStep { id: "annular".into(), label: "Annular Drill".into(), input: stock.clone(), enabled: true,
            origin: Some(StepOrigin { machine_id: machine_id.into(), capability_id: capability_id.into() }), measure: invalid });
        assert!(validate_annular_drill_at(&scene, 1, &stock, &measure).is_err());
        scene.steps[0].measure = measure.clone();
        let mut replay = ProcessKernelReplay::new();
        let result = replay_tree(&mut replay, &scene, Some(1)).unwrap();
        result.require_no_failure().unwrap();
        assert_eq!(result.leaves().count(), 2);
        for (index, key) in ["outerVolume", "coreVolume"].into_iter().enumerate() {
            let piece = result.leaves().find(|piece| piece.id == piece_id("annular", index)).unwrap();
            let expected = number("expected", key);
            assert!((piece.volume - expected).abs() < expected * 1e-5, "{machine_id}: {key} volume {}", piece.volume);
            assert!(validate_annular_drill_at(&scene, 1, &piece.id, &measure).is_err());
        }
        scene.stock.material = Some(StockMaterial::Timber);
        assert!(validate_annular_drill_at(&scene, 0, &stock, &measure).is_err());
    }
}

//#region 🧪️KernelReplay`,
]]);
if (apply) {
  const model = await readFile(root + "📸️snapshot/📐️document-records/🦀️.rs", "utf8");
  assert(model.includes("AnnularDrill {"), "apply the coordinated annular drill model first");
  for (const { path, before } of edits) assert.equal(await readFile(path, "utf8"), before, path);
  for (const { path, before, after } of edits) {
    if (before === after) continue;
    assert.equal(await readFile(path, "utf8"), before, path);
    await writeFile(path, after);
  }
}
console.log((apply ? "Applied" : "Verified prospective") + " annular drill replay and shared editor admission");
