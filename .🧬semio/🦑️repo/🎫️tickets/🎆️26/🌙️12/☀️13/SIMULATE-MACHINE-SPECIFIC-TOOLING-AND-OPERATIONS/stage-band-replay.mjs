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
  ["use crate::press_brake::{", "use crate::band_saw::{resolve_band_saw, snap_band_saw_edge, BandSawPlan, BandSawSettings};\nuse crate::press_brake::{"],
  ["fn certified_air_bend(bounds:", `fn certified_band_saw(bounds: Option<[[f64; 3]; 2]>, measure: &ProcessMeasure) -> Result<BandSawPlan, BrepError> {
    let ProcessMeasure::BandSawCurve { kerf, blade_width, minimum_radius, throat_depth, max_cut_height, path, pose } = measure else {
        return Err(BrepError::InvalidInput("expected a band saw contour".into()));
    };
    let bounds = bounds.ok_or_else(|| BrepError::Operation("band sawing requires a certified aligned timber blank".into()))?;
    let settings = BandSawSettings { kerf: *kerf, blade_width: *blade_width, minimum_radius: *minimum_radius,
        throat_depth: *throat_depth, max_cut_height: *max_cut_height };
    resolve_band_saw(settings, path, pose, bounds, true)
        .ok_or_else(|| BrepError::Operation("contour requires adjacent stock edges, a supported blade radius, and frame clearance".into()))
}

fn certified_air_bend(bounds:`],
  ["    let tool = tool_solid_for_measure(kernel, measure)?;", `    if matches!(measure, ProcessMeasure::BandSawCurve { .. }) {
        let bounds = (input.certified_stock == Some(StockMaterial::Timber)).then_some([input.bounds.min, input.bounds.max]);
        let plan = certified_band_saw(bounds, measure)?;
        let mut outputs = Vec::with_capacity(plan.pieces.len());
        for piece in plan.pieces {
            let handle = kernel.band_saw_piece_prism_sync(&piece.outline, piece.arc_index, plan.arc.center, piece.radius, piece.sweep_angle, plan.levels)?;
            outputs.push(record_of(kernel, handle)?);
        }
        return Ok(StepResult { outputs, component: None, failure: None });
    }
    let tool = tool_solid_for_measure(kernel, measure)?;`],
  ["        ProcessMeasure::AirBend { .. } => TreeMeasureKind::AirBend,", "        ProcessMeasure::AirBend { .. } => TreeMeasureKind::AirBend,\n        ProcessMeasure::BandSawCurve { .. } => TreeMeasureKind::BandSawCurve,"],
  ["/// 📏️ Resolves the press-brake stroke", `/// 🪚️ Resolves kerf walls and blade clearance using the selected replay leaf.
pub fn band_saw_plan_at(scene: &ProcessWorkingScene, cursor: usize, input: &str, measure: &ProcessMeasure) -> Result<BandSawPlan, BrepError> {
    ProcessPreviewReplay::shared(|preview| {
        let bounds = preview.band_saw_bounds(scene, cursor, input)?;
        certified_band_saw(bounds, measure)
    })
}

/// 📍️ Applies the same contour proof at the insertion cursor as the viewport.
pub fn validate_band_saw_at(scene: &ProcessWorkingScene, cursor: usize, input: &str, measure: &ProcessMeasure) -> Result<(), BrepError> {
    band_saw_plan_at(scene, cursor, input, measure).map(|_| ())
}

/// 🧲️ Snaps a viewport pick to a certified live timber edge at the insertion cursor.
pub fn snap_band_saw_edge_at(scene: &ProcessWorkingScene, cursor: usize, input: &str, position: [f64; 3]) -> Option<[f64; 3]> {
    let bounds = ProcessPreviewReplay::shared(|preview| preview.band_saw_bounds(scene, cursor, input)).ok()??;
    snap_band_saw_edge(position, bounds)
}

/// 📏️ Resolves the press-brake stroke`],
  ["    /// 📄️ Looks up the selected flat sheet", `    /// 🪵️ Resolves the selected timber and rejects a failed prefix before inspecting its leaves.
    fn band_saw_bounds(&mut self, scene: &ProcessWorkingScene, cursor: usize, input: &str) -> Result<Option<[[f64; 3]; 2]>, BrepError> {
        let result = replay_tree(&mut self.replay, scene, Some(cursor)).and_then(|tree| {
            tree.require_no_failure()?;
            let piece = tree.leaves().find(|piece| piece.id == input)
                .ok_or_else(|| BrepError::Operation("band saw input is not a live piece".into()))?;
            Ok(piece.certified_bounds(StockMaterial::Timber))
        });
        self.replay.retire_unreferenced();
        result
    }

    /// 📄️ Looks up the selected flat sheet`],
]);
await update("🌳tree/🦀️.rs", [["    AirBend,", "    AirBend,\n    BandSawCurve,"]]);
await update("🦀️.rs", [["pub use evaluation::{air_bend_plan_at,", "pub use evaluation::{band_saw_plan_at, validate_band_saw_at, snap_band_saw_edge_at, air_bend_plan_at,"]]);
await update("🧪️tests/🔬️unit/🦀️.rs", [[
  "//#region 🧪️KernelReplay",
  `/// 🪚️ A band contour partitions the selected timber into two closed curved pieces with a measured kerf.
#[test]
fn band_saw_curve_replays_two_pieces_and_removes_only_the_kerf() {
    use semio_s_artifact_process_process3d_model::snapshot::{piece_id, StockMaterial};
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️cases/band-saw-curve.json")).unwrap();
    let min: [f64; 3] = serde_json::from_value(fixture["stock"]["min"].clone()).unwrap();
    let max: [f64; 3] = serde_json::from_value(fixture["stock"]["max"].clone()).unwrap();
    let points: [[f64; 2]; 3] = serde_json::from_value(fixture["points"].clone()).unwrap();
    let field = |key| fixture["blade"][key].as_f64().unwrap();
    let mut scene = ProcessWorkingScene {
        stock: Stock { material: Some(StockMaterial::Timber),
            pose: Pose { position: std::array::from_fn(|axis| (min[axis] + max[axis]) * 0.5), ..Pose::default() },
            solid: WorkingSolid::Box { width: max[0] - min[0], depth: max[1] - min[1], height: max[2] - min[2] },
            ..Stock::default()
        },
        steps: Vec::new(),
    };
    let [x, y] = points[0];
    let measure = ProcessMeasure::BandSawCurve { kerf: field("kerf"), blade_width: field("width"),
        minimum_radius: field("minimumRadius"), throat_depth: field("throat"), max_cut_height: field("maxHeight"),
        path: points.map(|[px, py]| [px - x, py - y]), pose: Pose { position: [x, y, max[2]], ..Pose::default() },
    };
    let stock = scene.stock.id.clone();
    assert_eq!(snap_band_saw_edge_at(&scene, 0, &stock, [x - 0.001, y, max[2] - 1e-9]), Some([x, y, max[2]]));
    assert!(validate_band_saw_at(&scene, 0, &stock, &measure).is_ok());
    let mut invalid = measure.clone();
    let ProcessMeasure::BandSawCurve { minimum_radius, .. } = &mut invalid else { unreachable!() };
    *minimum_radius = 0.11;
    scene.steps.push(ProcessStep { id: "band-curve".into(), label: "Band Saw Contour".into(), input: stock.clone(), enabled: true,
        origin: Some(StepOrigin { machine_id: "bandSaw".into(), capability_id: "curve".into() }), measure: invalid });
    assert!(validate_band_saw_at(&scene, 1, &stock, &measure).is_err());
    scene.steps[0].measure = measure.clone();
    let mut replay = ProcessKernelReplay::new();
    let result = replay_tree(&mut replay, &scene, Some(1)).unwrap();
    result.require_no_failure().unwrap();
    let mut volumes = Vec::new();
    for index in 0..2 {
        let piece = result.leaves().find(|piece| piece.id == piece_id("band-curve", index)).unwrap();
        volumes.push(piece.volume);
        assert!(validate_band_saw_at(&scene, 1, &piece.id, &measure).is_err());
    }
    assert_eq!(result.leaves().count(), 2);
    let remaining = fixture["expected"]["remainingVolume"].as_f64().unwrap();
    let kerf = fixture["expected"]["removedVolume"].as_f64().unwrap();
    assert!((volumes.into_iter().sum::<f64>() - remaining).abs() < kerf * 0.005);
    scene.stock.material = None;
    assert!(validate_band_saw_at(&scene, 0, &stock, &measure).is_err());
}

//#region 🧪️KernelReplay`,
]]);
if (apply) {
  const model = await readFile(root + "📸️snapshot/📐️document-records/🦀️.rs", "utf8");
  assert(model.includes("BandSawCurve {"), "apply the coordinated band-saw model first");
  for (const { path, before } of edits) assert.equal(await readFile(path, "utf8"), before, path);
  for (const { path, before, after } of edits) {
    if (before === after) continue;
    assert.equal(await readFile(path, "utf8"), before, path);
    await writeFile(path, after);
  }
}
console.log((apply ? "Applied" : "Verified prospective") + " band-saw replay and shared editor admission");
