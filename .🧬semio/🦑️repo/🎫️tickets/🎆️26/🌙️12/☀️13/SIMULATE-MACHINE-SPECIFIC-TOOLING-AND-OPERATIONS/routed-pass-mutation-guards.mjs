import assert from "node:assert/strict";
import { readFile, writeFile } from "node:fs/promises";
import { join } from "node:path";

const root = "✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema";
const apply = process.argv[2] === "--apply";
assert(process.argv.length === 2 || (apply && process.argv.length === 3));

const helpers = `/// 📏️ Bounds of the centered flat-end cutter swept between the two surveyed endpoints.
pub fn routed_pass_bounds(diameter: f64, depth: f64, path: &[[f64; 2]; 2], pose: &Pose) -> Option<([f64; 3], [f64; 3])> {
    if !diameter.is_finite() || diameter <= 0.0 || !depth.is_finite() || depth <= 0.0 || pose.angle != 0.0
        || !pose.position.iter().chain(&pose.axis).chain(path.iter().flatten()).all(|value| value.is_finite()) {
        return None;
    }
    let distance = (path[1][0] - path[0][0]).hypot(path[1][1] - path[0][1]);
    if !distance.is_finite() || distance <= 0.0 {
        return None;
    }
    let radius = diameter / 2.0;
    let min = [
        pose.position[0] + path[0][0].min(path[1][0]) - radius,
        pose.position[1] + path[0][1].min(path[1][1]) - radius,
        pose.position[2] - depth,
    ];
    let max = [
        pose.position[0] + path[0][0].max(path[1][0]) + radius,
        pose.position[1] + path[0][1].max(path[1][1]) + radius,
        pose.position[2],
    ];
    (0..3).all(|axis| min[axis].is_finite() && max[axis].is_finite() && min[axis] < max[axis]).then_some((min, max))
}

/// 🛤️ Validates the durable route against the original stock before mutation or replay.
pub fn validate_routed_step(stock_id: &str, solid: &WorkingSolid, stock_pose: &Pose, input: &str, measure: &ProcessMeasure) -> Result<(), &'static str> {
    let ProcessMeasure::RoutedPass { diameter, depth, path, pose } = measure else { return Ok(()); };
    if input != stock_id {
        return Err("A routed pass must target the original stock.");
    }
    let WorkingSolid::Box { width, depth: stock_depth, height } = solid else {
        return Err("A routed pass requires rectangular stock.");
    };
    if stock_pose.angle != 0.0 || !stock_pose.position.iter().all(|coordinate| coordinate.is_finite()) {
        return Err("Routed stock must be aligned with the machine bed.");
    }
    let size = [*width, *stock_depth, *height];
    if !size.into_iter().all(|value| value.is_finite() && value > 0.0) {
        return Err("Routed stock must have positive finite dimensions.");
    }
    let (min, max) = routed_pass_bounds(*diameter, *depth, path, pose).ok_or("The routed pass has an invalid cutter, depth, or path.")?;
    let stock_min: [f64; 3] = std::array::from_fn(|axis| stock_pose.position[axis] - size[axis] / 2.0);
    let stock_max: [f64; 3] = std::array::from_fn(|axis| stock_pose.position[axis] + size[axis] / 2.0);
    if (0..3).any(|axis| !stock_min[axis].is_finite() || !stock_max[axis].is_finite() || stock_min[axis] >= stock_max[axis]) {
        return Err("Routed stock bounds are invalid.");
    }
    let level_tolerance = 16.0 * f64::EPSILON * stock_max[2].abs().max(size[2]);
    if (max[2] - stock_max[2]).abs() > level_tolerance || min[2] < stock_min[2] - level_tolerance {
        return Err("The routed pass must start on the stock top and stay within its depth.");
    }
    if (0..2).any(|axis| min[axis] < stock_min[axis] || max[axis] > stock_max[axis]) {
        return Err("The routed cutter footprint extends outside the stock.");
    }
    Ok(())
}

`;

const tests = `/// 🧪️ Direct mutation paths enforce the same swept geometry and stock target as the editor.
#[test]
fn routed_step_mutations_validate_the_stock_and_resolved_path() {
    use semio_framework_value::FromValue;
    let rows: serde_json::Value = serde_json::from_str(include_str!("../../../💡️inferences/🧪️tests/🧫️cases/routed-pass.json")).unwrap();
    let min: [f64; 3] = serde_json::from_value(rows["stock"]["min"].clone()).unwrap();
    let max: [f64; 3] = serde_json::from_value(rows["stock"]["max"].clone()).unwrap();
    let stock = Stock {
        solid: WorkingSolid::Box { width: max[0] - min[0], depth: max[1] - min[1], height: max[2] - min[2] },
        pose: Pose { position: std::array::from_fn(|axis| (min[axis] + max[axis]) / 2.0), ..Pose::default() },
        ..Stock::default()
    };
    let mut base = process_working_scene_to_snapshot(&ProcessWorkingScene { stock, steps: Vec::new() }, Workshop::default());
    base.stock_payload.id = "stock-payload".into();
    base.stock_payload.pose.position[2] += 1.0;
    let mut encoded = serde_json::json!({ "measure": "routedPass", "diameter": rows["diameter"], "depth": rows["depth"], "path": rows["path"], "pose": rows["pose"] });
    let decode = |row: &serde_json::Value| ProcessMeasure::from_value(semio_framework_value::DslValue::from(row)).unwrap();
    let create = |input: &str, measure| Process3dMutation::CreateStep(CreateStep {
        index: 0, step: ProcessStep { measure, ..cut_step_on("route", input) },
    });
    let good = decode(&encoded);
    let next = round_trip(&base, &create(&base.stock_id, good.clone()));
    assert_eq!(next.step_payloads[0].measure, good);
    assert_eq!(rejection_codes(&base, &create("another-step#0", good)), ["mutation.invalid-routed-pass"]);
    for (field, invalid) in [("depth", serde_json::json!(1.0)), ("diameter", serde_json::json!(0.0)), ("path", serde_json::json!([[0.0, 0.0], [0.0, 0.0]]))] {
        let before = std::mem::replace(&mut encoded[field], invalid);
        assert_eq!(rejection_codes(&base, &create(&base.stock_id, decode(&encoded))), ["mutation.invalid-routed-pass"]);
        let replace = Process3dMutation::ReplaceStepMeasure(ReplaceStepMeasure { id: "route".into(), new_measure: decode(&encoded) });
        assert_eq!(rejection_codes(&next, &replace), ["mutation.invalid-routed-pass"]);
        encoded[field] = before;
    }
    let rebind = Process3dMutation::ChangeStepInput(ChangeStepInput { id: "route".into(), new_input: "another-step#0".into() });
    assert_eq!(rejection_codes(&next, &rebind), ["mutation.invalid-routed-pass"]);
}

`;

function guard(input, measure, id) {
  return `    if let Err(message) = semio_s_artifact_process_process3d_model::snapshot::validate_routed_step(&base.stock_id, &base.stock_payload.solid, &base.stock_pose, ${input}, ${measure}) {
        return protocol::MutationOutcome::error("mutation.invalid-routed-pass", message, [${id}.clone()]);
    }
`;
}

const changes = [
  ["📸️snapshot/📐️document-records/🦀️.rs", "/// 🎞️ One ordered step of the process timeline", helpers],
  ["📸️snapshot/🦀️.rs", "pub use document_records::{attachment_id,", "", "pub use document_records::{attachment_id, routed_pass_bounds, validate_routed_step,"],
  ["🧬️mutations/🌱create-step/🔺️diff/🦀️.rs", "    let at = payload.index.min(base.step_payloads.len());", guard("&payload.step.input", "&payload.step.measure", "payload.step.id")],
  ["🧬️mutations/📐replace-step-measure/🔺️diff/🦀️.rs", "    if existing.measure == payload.new_measure {", guard("&existing.input", "&payload.new_measure", "payload.id")],
  ["🧬️mutations/🔌change-step-input/🔺️diff/🦀️.rs", "    let others: Vec<_>", guard("&payload.new_input", "&base.step_payloads[position].measure", "payload.id")],
  ["🧬️mutations/🧪️tests/🔬️unit/🦀️.rs", "fn cut_step(id: &str) -> ProcessStep {", tests],
];
const edits = await Promise.all(changes.map(async ([name, anchor, prefix, replacement]) => {
  const path = join(root, name);
  const before = await readFile(path, "utf8");
  const insertion = replacement ?? prefix + anchor;
  assert(before.includes(insertion) || before.split(anchor).length === 2, `missing or ambiguous source anchor ${path}`);
  return { path, before, after: before.includes(insertion) ? before : before.replace(anchor, insertion) };
}));
if (apply) {
  assert(edits[0].before.includes("RoutedPass {"), "apply the routed measure schema first");
  for (const { path, before } of edits) assert.equal(await readFile(path, "utf8"), before);
  for (const { path, before, after } of edits) {
    if (before === after) continue;
    assert.equal(await readFile(path, "utf8"), before);
    await writeFile(path, after);
  }
}
console.log(`${apply ? "Applied" : "Verified prospective"} routed-pass validation on create, replace, and rebind`);
