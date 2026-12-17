import assert from "node:assert/strict";
import { readFile, writeFile } from "node:fs/promises";

const root = "✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/";
const inference = root + "💡️inferences/";
const apply = Bun.argv.includes("--apply");
const edits = [];
async function update(file, replacements) {
  const full = inference + file;
  const before = await readFile(full, "utf8");
  let after = before;
  for (const [needle, replacement] of replacements) {
    if (after.includes(replacement)) continue;
    assert.equal(after.split(needle).length, 2, `missing or ambiguous ${file}: ${needle}`);
    after = after.replace(needle, replacement);
  }
  edits.push([full, before, after]);
}
await update("🌳tree/🧮️evaluation/🦀️.rs", [
  ["use crate::annular_drilling::{", "use crate::through_profile::{resolve_profile_line, ProfileLinePlan, ProfileSettings};\nuse crate::annular_drilling::{"],
  ["piece_producer, StockMaterial};", "piece_producer, ProfileProcess, StockMaterial};"],
  ["fn certified_annular_drill(bounds:", `/// 🧱️ Checks the material and minimum gauge of the installed cutting process.
pub fn profile_stock_supported(process: ProfileProcess, material: StockMaterial, thickness: f64) -> bool {
    match process {
        ProfileProcess::Plasma => material == StockMaterial::MildSteel,
        ProfileProcess::FiberLaser => material == StockMaterial::MildSteel && thickness >= 0.0005,
        ProfileProcess::OxyFuel => material == StockMaterial::MildSteel && thickness >= 0.005,
        ProfileProcess::AbrasiveWaterjet => matches!(material, StockMaterial::MildSteel | StockMaterial::Concrete | StockMaterial::Timber),
    }
}

fn certified_through_profile(stock: Option<(StockMaterial, [[f64; 3]; 2])>, measure: &ProcessMeasure) -> Result<ProfileLinePlan, BrepError> {
    let ProcessMeasure::ThroughProfile { process, edge_start, kerf, nozzle_diameter, standoff, max_standoff, max_thickness, max_length, path, pose } = measure else {
        return Err(BrepError::InvalidInput("expected a through-profile pass".into()));
    };
    let (material, bounds) = stock.ok_or_else(|| BrepError::Operation("through-profile cutting requires certified aligned stock of a declared material".into()))?;
    let supported = profile_stock_supported(*process, material, bounds[1][2] - bounds[0][2]);
    let [[ox, oy], [dx, dy]] = *path;
    if [ox, oy] != [0.0; 2] { return Err(BrepError::InvalidInput("through-profile path must start at its declared pose".into())); }
    let [x, y, z] = pose.position;
    let settings = ProfileSettings { process: *process, edge_start: *edge_start, kerf: *kerf, nozzle_diameter: *nozzle_diameter,
        standoff: *standoff, max_standoff: *max_standoff, max_thickness: *max_thickness, max_length: *max_length };
    resolve_profile_line(settings, pose, [x + dx, y + dy, z], bounds, true, supported)
        .filter(|plan| plan.pieces.iter().all(|points| Brep::convex_prism_outline_admitted(points, plan.levels)))
        .ok_or_else(|| BrepError::Operation("profile exceeds nozzle, material or travel limits, or leaves an unsupported edge".into()))
}

fn certified_annular_drill(bounds:`],
  ["    if let ProcessMeasure::AnnularDrill { pose, stroke_depth, required_material, .. } = measure {", `    if matches!(measure, ProcessMeasure::ThroughProfile { .. }) {
        let stock = input.certified_stock.map(|material| (material, [input.bounds.min, input.bounds.max]));
        let plan = certified_through_profile(stock, measure)?;
        let mut outputs = Vec::with_capacity(plan.pieces.len());
        for profile in plan.pieces {
            let handle = kernel.convex_polygon_prism_sync(&profile, plan.levels)?;
            outputs.push(record_of(kernel, handle)?);
        }
        return Ok(StepResult { outputs, component: None, failure: None });
    }
    if let ProcessMeasure::AnnularDrill { pose, stroke_depth, required_material, .. } = measure {`],
  ["        ProcessMeasure::AnnularDrill { .. } => TreeMeasureKind::AnnularDrill,", "        ProcessMeasure::AnnularDrill { .. } => TreeMeasureKind::AnnularDrill,\n        ProcessMeasure::ThroughProfile { .. } => TreeMeasureKind::ThroughProfile,"],
  ["/// 🕳️ Resolves the mounted annular tool", `/// 🔥 Resolves the kerf, nozzle travel, and retained profiles of the selected stock.
pub fn through_profile_plan_at(scene: &ProcessWorkingScene, cursor: usize, input: &str, measure: &ProcessMeasure) -> Result<ProfileLinePlan, BrepError> {
    ProcessPreviewReplay::shared(|preview| {
        let result = replay_tree(&mut preview.replay, scene, Some(cursor)).and_then(|tree| {
            tree.require_no_failure()?;
            let piece = tree.leaves().find(|piece| piece.id == input)
                .ok_or_else(|| BrepError::Operation("through-profile input is not a live piece".into()))?;
            certified_through_profile(piece.certified_stock, measure)
        });
        preview.replay.retire_unreferenced();
        result
    })
}

/// 🎯️ Checks the identical plate and trajectory admission used for preview and replay.
pub fn validate_through_profile_at(scene: &ProcessWorkingScene, cursor: usize, input: &str, measure: &ProcessMeasure) -> Result<(), BrepError> {
    through_profile_plan_at(scene, cursor, input, measure).map(|_| ())
}

/// 🧲️ Snaps a viewport pick to an accessible edge of the selected stock for this nozzle.
pub fn snap_profile_edge_at(scene: &ProcessWorkingScene, cursor: usize, input: &str, process: ProfileProcess, position: [f64; 3]) -> Option<[f64; 3]> {
    ProcessPreviewReplay::shared(|preview| {
        let result = replay_tree(&mut preview.replay, scene, Some(cursor)).ok().and_then(|tree| {
            tree.require_no_failure().ok()?;
            let (material, bounds) = tree.leaves().find(|piece| piece.id == input)?.certified_stock?;
            if !profile_stock_supported(process, material, bounds[1][2] - bounds[0][2]) { return None; }
            snap_band_saw_edge(position, bounds)
        });
        preview.replay.retire_unreferenced();
        result
    })
}

/// 🕳️ Resolves the mounted annular tool`],
]);
await update("🌳tree/🦀️.rs", [["    AnnularDrill,", "    AnnularDrill,\n    ThroughProfile,"]]);
await update("🦀️.rs", [
  ["pub mod annular_drilling;", "pub mod annular_drilling;\n#[path = \"🔥️through-profile/🦀️.rs\"]\npub mod through_profile;"],
  ["pub use evaluation::{annular_drill_plan_at,", "pub use evaluation::{through_profile_plan_at, validate_through_profile_at, snap_profile_edge_at, profile_stock_supported, annular_drill_plan_at,"],
]);
await update("🧪️tests/🔬️unit/🦀️.rs", [[
  "//#region 🧪️KernelReplay",
  `/// 🔥 Four distinct process families partition the same certified plate along their authored pass.
#[test]
fn the_profile_tools_replay_a_diagonal_kerf_and_two_retained_pieces() {
    use semio_s_artifact_process_process3d_model::snapshot::{piece_id, ProfileProcess, StockMaterial};
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️cases/through-profile-line.json")).unwrap();
    let op = &fixture["operation"];
    let diagonal = fixture["cases"].as_array().unwrap().iter().find(|case| case["id"] == "diagonal").unwrap();
    let pose = Pose { position: serde_json::from_value(diagonal["start"].clone()).unwrap(), ..Pose::default() };
    let end: [f64; 3] = serde_json::from_value(diagonal["end"].clone()).unwrap();
    let [x, y, _] = pose.position;
    let min: [f64; 3] = serde_json::from_value(fixture["stock"]["min"].clone()).unwrap();
    let max: [f64; 3] = serde_json::from_value(fixture["stock"]["max"].clone()).unwrap();
    let field = |key| op[key].as_f64().unwrap();
    for process in [ProfileProcess::Plasma, ProfileProcess::FiberLaser, ProfileProcess::OxyFuel, ProfileProcess::AbrasiveWaterjet] {
        let mut scene = ProcessWorkingScene {
            stock: Stock { material: Some(StockMaterial::MildSteel),
                pose: Pose { position: std::array::from_fn(|axis| (min[axis] + max[axis]) * 0.5), ..Pose::default() },
                solid: WorkingSolid::Box { width: max[0] - min[0], depth: max[1] - min[1], height: max[2] - min[2] }, ..Stock::default() },
            steps: Vec::new(),
        };
        let measure = ProcessMeasure::ThroughProfile { process, edge_start: true,
            kerf: field("kerf"), nozzle_diameter: field("nozzleDiameter"), standoff: field("standoff"), max_standoff: field("maxStandoff"),
            max_thickness: field("maxThickness"), max_length: field("maxLength"), path: [[0.0, 0.0], [end[0] - x, end[1] - y]], pose: pose.clone(),
        };
        let stock = scene.stock.id.clone();
        let plan = through_profile_plan_at(&scene, 0, &stock, &measure).unwrap();
        assert_eq!(plan.process, process);
        let mut too_short = measure.clone();
        let ProcessMeasure::ThroughProfile { max_length, .. } = &mut too_short else { unreachable!() };
        *max_length = 1.0445;
        assert!(validate_through_profile_at(&scene, 0, &stock, &too_short).is_err());
        scene.steps.push(ProcessStep { id: "profile".into(), label: "Through Profile".into(), input: stock.clone(), enabled: true, origin: None, measure: measure.clone() });
        let mut replay = ProcessKernelReplay::new();
        let result = replay_tree(&mut replay, &scene, Some(1)).unwrap();
        result.require_no_failure().unwrap();
        assert_eq!(result.leaves().count(), 2);
        for (index, volume) in diagonal["volumes"].as_array().unwrap().iter().enumerate() {
            let piece = result.leaves().find(|piece| piece.id == piece_id("profile", index)).unwrap();
            let expected = volume.as_f64().unwrap();
            assert!((piece.volume - expected).abs() < expected * 1e-5, "{:?}: {}", process, piece.volume);
        }
        scene.stock.material = Some(StockMaterial::FreshConcrete);
        assert!(validate_through_profile_at(&scene, 0, &stock, &measure).is_err());
        scene.stock.material = Some(StockMaterial::Timber);
        assert_eq!(validate_through_profile_at(&scene, 0, &stock, &measure).is_ok(), process == ProfileProcess::AbrasiveWaterjet);
    }
}

//#region 🧪️KernelReplay`,
]]);
if (apply) {
  const model = await readFile(root + "📸️snapshot/📐️document-records/🦀️.rs", "utf8");
  assert(model.includes("ThroughProfile {"), "apply the coordinated through-profile model first");
  for (const [file, before] of edits) assert.equal(await readFile(file, "utf8"), before, file);
  for (const [file, before, after] of edits) {
    if (before === after) continue;
    assert.equal(await readFile(file, "utf8"), before, file);
    await writeFile(file, after);
  }
}
console.log((apply ? "Applied" : "Verified prospective") + " through-profile replay and shared editor admission");
