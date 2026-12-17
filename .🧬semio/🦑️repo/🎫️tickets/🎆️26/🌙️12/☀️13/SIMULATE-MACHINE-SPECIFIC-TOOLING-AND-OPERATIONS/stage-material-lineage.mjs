import assert from "node:assert/strict";
import { readFile, writeFile } from "node:fs/promises";
const root = "✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/";
const apply = Bun.argv.includes("--apply");
const edits = [];
async function update(file, replacements) {
  const full = root + file;
  const before = await readFile(full, "utf8");
  let after = before;
  for (const [needle, replacement, occurrences = 1] of replacements) {
    if (after.includes(replacement)) continue;
    assert.equal(after.split(needle).length, occurrences + 1, `missing or ambiguous ${file}: ${needle}`);
    after = after.replaceAll(needle, replacement);
  }
  edits.push([full, before, after]);
}
await update("🌳tree/🧮️evaluation/🦀️.rs", [
  ["    certified_stock: Option<StockMaterial>,", "    material: Option<StockMaterial>,\n    certified_stock: Option<StockMaterial>,"],
  ["fn record_of(kernel: &Brep, handle: GeometryHandle)", "fn record_of(kernel: &Brep, handle: GeometryHandle, material: Option<StockMaterial>)"],
  ["bounds: BoundingBox { min: bounds.min, max: bounds.max }, curing: None, certified_stock: None,", "bounds: BoundingBox { min: bounds.min, max: bounds.max }, material, curing: None, certified_stock: None,"],
  ["record_of(kernel, handle)?", "record_of(kernel, handle, input.material)?", 5],
  ["record_of(kernel, outside)?", "record_of(kernel, outside, input.material)?"],
  ["record_of(kernel, core)?", "record_of(kernel, core, input.material)?"],
  ["record_of(kernel, fused)?", "record_of(kernel, fused, None)?"],
  ["record_of(kernel, tool)?", "record_of(kernel, tool, None)?"],
  ["record_of(kernel, lump)?", "record_of(kernel, lump, input.material)?"],
  ["PieceRecord { curing: Some(curing), certified_stock:", "PieceRecord { curing: Some(curing), material: Some(StockMaterial::Concrete), certified_stock:"],
  ["pub struct ReplayedPiece {\n    certified_stock:", "pub struct ReplayedPiece {\n    material: Option<StockMaterial>,\n    certified_stock:"],
  ["impl ReplayedPiece {\n    fn certified_bounds", `impl ReplayedPiece {
    /// 🧱️ The homogeneous declared material retained through a supported machining lineage.
    pub fn declared_material(&self) -> Option<StockMaterial> { self.material }

    fn certified_bounds`],
  ["attachment: true, curing: None, certified_stock: None,", "attachment: true, curing: None, material: None, certified_stock: None,"],
  ["attachment: false, curing: record.curing, certified_stock:", "attachment: false, curing: record.curing, material: record.material, certified_stock:"],
  ["record_of(session.kernel(), handle)?", "record_of(session.kernel(), handle, scene.stock.material)?"],
]);
await update("🧪️tests/🔬️unit/🦀️.rs", [[
  "//#region 🧪️KernelReplay",
  `/// 🧱️ A drilled part keeps its material evidence while losing its intact rectangular-stock certificate.
#[test]
fn material_evidence_survives_a_bore_without_recertifying_its_shape() {
    use semio_s_artifact_process_process3d_model::snapshot::StockMaterial;
    let stock = Stock { material: Some(StockMaterial::MildSteel),
        solid: WorkingSolid::Box { width: 0.3, depth: 0.2, height: 0.04 }, ..Stock::default() };
    let input = stock.id.clone();
    let top = Pose { position: [0.0, 0.0, 0.02], ..Pose::default() };
    let mut scene = ProcessWorkingScene { stock, steps: Vec::new() };
    let annular = ProcessMeasure::AnnularDrill { outer_radius: 0.025, wall_thickness: 0.002, stroke_depth: 0.05,
        required_material: StockMaterial::MildSteel, pose: top.clone() };
    assert!(validate_annular_drill_at(&scene, 0, &input, &annular).is_ok());
    scene.steps.push(ProcessStep { id: "pilot".into(), label: "Pilot".into(), input, enabled: true, origin: None,
        measure: ProcessMeasure::Drill { radius: 0.015, depth: 0.05, pose: top } });
    let mut replay = ProcessKernelReplay::new();
    let tree = replay_tree(&mut replay, &scene, Some(1)).unwrap();
    tree.require_no_failure().unwrap();
    let bored = tree.leaves().next().unwrap();
    assert_eq!(bored.declared_material(), Some(StockMaterial::MildSteel));
    assert!(validate_annular_drill_at(&scene, 1, &bored.id, &annular).is_err());
    scene.stock.material = None;
    let tree = replay_tree(&mut replay, &scene, Some(1)).unwrap();
    tree.require_no_failure().unwrap();
    assert_eq!(tree.leaves().next().unwrap().declared_material(), None);
}

//#region 🧪️KernelReplay`,
]]);
if (apply) {
  for (const [file, before] of edits) assert.equal(await readFile(file, "utf8"), before, file);
  for (const [file, before, after] of edits) {
    if (before === after) continue;
    assert.equal(await readFile(file, "utf8"), before, file);
    await writeFile(file, after);
  }
}
console.log((apply ? "Applied" : "Verified prospective") + " material lineage and separate stock-shape certification");
