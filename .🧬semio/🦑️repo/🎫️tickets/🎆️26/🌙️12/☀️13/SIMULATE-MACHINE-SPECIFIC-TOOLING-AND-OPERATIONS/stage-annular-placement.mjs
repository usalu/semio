import assert from "node:assert/strict";
import { readFile, writeFile } from "node:fs/promises";

const editor = "✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/";
const apply = Bun.argv.includes("--apply");
const edits = [];
async function update(file, replacements) {
  const fullPath = editor + file;
  const before = await readFile(fullPath, "utf8");
  let after = before;
  for (const [needle, replacement] of replacements) {
    if (after.includes(replacement)) continue;
    assert.equal(after.split(needle).length, 2, `missing or ambiguous ${file}: ${needle}`);
    after = after.replace(needle, replacement);
  }
  edits.push([fullPath, before, after]);
}

const window = "🎭️modes/✏️edit/🪟️windows/🪚️workpiece/";
await update(window + "👆️placement/🦀️.rs", [
  ["{Capability, Process3dSnapshot, ProcessMeasure, WorkingSolid};", "{Capability, MeasureRecipe, Process3dSnapshot, ProcessMeasure, StockMaterial, WorkingSolid};"],
  ["/// 🧲️ Validates an installed tool", `fn annular_stock_matches(snapshot: &Process3dSnapshot, recipe: &MeasureRecipe) -> bool {
    let MeasureRecipe::AnnularDrill { required_material, .. } = recipe else { return true; };
    snapshot.stock_payload.material == Some(*required_material) && snapshot.stock_pose.angle == 0.0
        && matches!(snapshot.stock_payload.solid, WorkingSolid::Box { .. })
}

/// 🧲️ Validates an installed tool`],
  ["    let stock = validation_context_for_stock(&snapshot.stock_payload)?.with_world_placement", "    if !annular_stock_matches(snapshot, &capability.recipe) { return None; }\n    let stock = validation_context_for_stock(&snapshot.stock_payload)?.with_world_placement"],
  ["    let Some(stock) = validation_context_for_stock(&snapshot.stock_payload) else", "    if !annular_stock_matches(snapshot, &capability.recipe) { return false; }\n    let Some(stock) = validation_context_for_stock(&snapshot.stock_payload) else"],
  ["        ProcessMeasure::Drill { radius, depth, .. } => Some([*radius, *radius, *depth]),",
   "        ProcessMeasure::Drill { radius, depth, .. } => Some([*radius, *radius, *depth]),\n        ProcessMeasure::AnnularDrill { outer_radius, wall_thickness, stroke_depth, .. } => Some([*wall_thickness, outer_radius - wall_thickness, *stroke_depth]),"],
  ["/// 🪚️ Renders both circular kerf edges", `/// 🕳️ Displays the hollow cutter walls and their verified through-stock travel.
pub fn annular_drill_ghost_json(plan: &semio_s_artifact_process_process3d_inferences::annular_drilling::AnnularDrillPlan, state: &str) -> String {
    let levels = [plan.stock[0][2], plan.stock[1][2]];
    let at = |radius: f64, index: u32, z| {
        let angle = std::f64::consts::TAU * f64::from(index) / 32.0;
        [plan.center[0] + radius * angle.cos(), plan.center[1] + radius * angle.sin(), z]
    };
    let mut segments = Vec::new();
    for radius in [plan.inner_radius, plan.outer_radius] {
        for z in levels {
            segments.extend((0..32).map(|index| (at(radius, index, z), at(radius, index + 1, z))));
        }
        segments.extend((0..32).step_by(8).map(|index| (at(radius, index, levels[0]), at(radius, index, levels[1]))));
    }
    for z in levels {
        segments.extend((0..32).step_by(8).map(|index| (at(plan.inner_radius, index, z), at(plan.outer_radius, index, z))));
    }
    let coord = |point: [f64; 3]| DslValue::Array(point.into_iter().map(DslValue::float).collect());
    let items = segments.into_iter().map(|(from, to)| DslValue::object([
        ("kind".into(), DslValue::String("segment".into())), ("role".into(), DslValue::String("annularDrill".into())),
        ("state".into(), DslValue::String(state.into())), ("from".into(), coord(from)), ("to".into(), coord(to)),
    ])).collect();
    semio_framework_pack_json::to_json_string(&DslValue::Array(items))
}

/// 🪚️ Renders both circular kerf edges`],
  ["| ProcessMeasure::BandSawCurve { .. } => return None,", "| ProcessMeasure::BandSawCurve { .. } | ProcessMeasure::AnnularDrill { .. } => return None,"],
]);
await update(window + "🦀️.rs", [
  ["    let mut bend_plan = None;", `    let annular_ghost = assessment.as_mut().filter(|assessment| matches!(assessment.measure, semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure::AnnularDrill { .. })).and_then(|assessment| {
        let scene = semio_s_artifact_process_process3d_model::snapshot::process_working_scene_from_snapshot(snapshot);
        let input = semio_s_artifact_process_process3d_kit::piece_actions::placement_input(snapshot, selected_ids);
        let after_producer = semio_s_artifact_process_process3d_model::snapshot::piece_producer(&input).and_then(|(producer, _)| snapshot.step_payloads.iter().position(|step| step.id == producer)).map_or(0, |index| index + 1);
        let cursor = config.resolved_up_to.unwrap_or(scene.steps.len()).min(scene.steps.len()).max(after_producer);
        match semio_s_artifact_process_process3d_inferences::annular_drill_plan_at(&scene, cursor, &input, &assessment.measure) {
            Ok(plan) => Some(placement::annular_drill_ghost_json(&plan, assessment.preview.state.slug())),
            Err(_) => {
                use semio_s_artifact_process_process3d_model::snapshot::{CatalogText, Comparison, ParameterUnit, RuleSeverity};
                assessment.preview.state = semio_s_artifact_process_process3d_panels::preview::PreviewState::Blocked;
                assessment.preview.outcomes.push(semio_s_artifact_process_process3d_inferences::RuleOutcome {
                    rule_id: "annular-drill-contact".into(), severity: RuleSeverity::Error, passed: false, has_comparison: false,
                    actual: 0.0, required: 0.0, comparison: Comparison::AtLeast, unit: ParameterUnit::Length,
                    message: CatalogText::new("The cutter needs an interior through-cut in suitable stock.", "Die Bohrkrone braucht eine durchgehende Bohrung in geeignetem Material."),
                });
                None
            }
        }
    });
    let mut bend_plan = None;`],
  ["let ghost = band_ghost.or(bend_ghost).or(shear_ghost)", "let ghost = band_ghost.or(annular_ghost).or(bend_ghost).or(shear_ghost)"],
]);
await update("🎮️commands/🌍️world/🦀️.rs", [
  ["| ProcessMeasure::ShearSheet { .. } | ProcessMeasure::AirBend { .. }) { return Some(step); }",
   "| ProcessMeasure::ShearSheet { .. } | ProcessMeasure::AirBend { .. } | ProcessMeasure::AnnularDrill { .. }) { return Some(step); }"],
  ["let result = if matches!(step.measure, ProcessMeasure::AirBend { .. }) {",
   "let result = if matches!(step.measure, ProcessMeasure::AnnularDrill { .. }) {\n                semio_s_artifact_process_process3d_inferences::validate_annular_drill_at(&scene, cursor, &step.input, &step.measure)\n            } else if matches!(step.measure, ProcessMeasure::AirBend { .. }) {"],
]);
await update("🎮️commands/🪜️step/🦀️.rs", [
  ["        if matches!(step.measure, ProcessMeasure::AirBend { .. }) {", `        if matches!(step.measure, ProcessMeasure::AnnularDrill { .. }) {
            let scene = semio_s_artifact_process_process3d_model::snapshot::process_working_scene_from_snapshot(fixture);
            let cursor = insert_step_index(fixture, &step, cfg.snapshot.resolved_up_to);
            semio_s_artifact_process_process3d_inferences::validate_annular_drill_at(&scene, cursor, &step.input, &step.measure)
                .map_err(|error| Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new("process3d.annular-drill.invalid"), error.to_string()))?;
        }
        if matches!(step.measure, ProcessMeasure::AirBend { .. }) {`],
]);
await update("📌️panels/🛍️catalogue/🦀️.rs", [
  ["        MeasureRecipe::BandSawCurve { .. } if !aligned_box", `        MeasureRecipe::AnnularDrill { required_material, .. } if !aligned_box || material != Some(*required_material) => Some(match required_material {
            StockMaterial::MildSteel => labels.requires_mild_steel_plate.as_str(),
            _ => labels.requires_cured_concrete_box.as_str(),
        }),
        MeasureRecipe::BandSawCurve { .. } if !aligned_box`],
  ["let needs_position = matches!(&capability.recipe, MeasureRecipe::BandSawCurve { .. }", "let needs_position = matches!(&capability.recipe, MeasureRecipe::AnnularDrill { .. } | MeasureRecipe::BandSawCurve { .. }"],
  ['            ("process3d-catalogue.stock-timber",', `            ("process3d-catalogue.stock-mild-steel-plate", labels.mild_steel_plate.as_str(), "box", Some(("plate", "mildSteel"))),
            ("process3d-catalogue.stock-cured-concrete", labels.cured_concrete_stock.as_str(), "box", Some(("box", "concrete"))),
            ("process3d-catalogue.stock-timber",`],
]);
await update("🎮️commands/🪵️stock/🦀️.rs", [
  ["        let fresh = payload.material == Some(StockMaterial::FreshConcrete);", "        let fresh = payload.material == Some(StockMaterial::FreshConcrete);\n        let cured = payload.material == Some(StockMaterial::Concrete);"],
  ["        let sheet = payload.material == Some(StockMaterial::MildSteel);", "        let sheet = payload.material == Some(StockMaterial::MildSteel);\n        let plate = sheet && payload.kind == \"plate\";"],
  ["            _ if sheet => WorkingSolid::Box { width: 0.8,", "            _ if plate => WorkingSolid::Box { width: 0.4, depth: 0.3, height: 0.02 },\n            _ if cured => WorkingSolid::Box { width: 0.4, depth: 0.35, height: 0.2 },\n            _ if sheet => WorkingSolid::Box { width: 0.8,"],
  ["if fresh || sheet || timber {", "if fresh || cured || sheet || timber {"],
  ["            (Some(StockMaterial::MildSteel), WorkingSolid::Box { .. }) => labels.mild_steel_sheet.as_str(),", `            (Some(StockMaterial::Concrete), WorkingSolid::Box { .. }) => labels.cured_concrete_stock.as_str(),
            (Some(StockMaterial::MildSteel), WorkingSolid::Box { .. }) if plate => labels.mild_steel_plate.as_str(),
            (Some(StockMaterial::MildSteel), WorkingSolid::Box { .. }) => labels.mild_steel_sheet.as_str(),`],
]);
await update("🦀️.rs", [[
  '                    ActionArgOption::new("box", LocalizedLabel::native("Box", "Quader")),\n                    ActionArgOption::new("cylinder", LocalizedLabel::native("Cylinder", "Zylinder")),',
  '                    ActionArgOption::new("box", LocalizedLabel::native("Box", "Quader")),\n                    ActionArgOption::new("plate", LocalizedLabel::native("Plate", "Platte")),\n                    ActionArgOption::new("cylinder", LocalizedLabel::native("Cylinder", "Zylinder")),',
]]);
await update("🗣️terminology/🦀️.rs", [[
  '        timber_stock: native_en',
  `        mild_steel_plate: native_en "Mild Steel Plate", native_de "Baustahlplatte", reuse_en "Mild Steel Plate", reuse_de "Baustahlplatte";
        cured_concrete_stock: native_en "Cured Concrete Block", native_de "Ausgehärteter Betonblock", reuse_en "Cured Concrete Block", reuse_de "Ausgehärteter Betonblock";
        requires_mild_steel_plate: native_en "Requires an aligned mild steel plate", native_de "Erfordert eine ausgerichtete Baustahlplatte", reuse_en "Requires an aligned mild steel plate", reuse_de "Erfordert eine ausgerichtete Baustahlplatte";
        requires_cured_concrete_box: native_en "Requires an aligned cured concrete block", native_de "Erfordert einen ausgerichteten ausgehärteten Betonblock", reuse_en "Requires an aligned cured concrete block", reuse_de "Erfordert einen ausgerichteten ausgehärteten Betonblock";
        timber_stock: native_en`,
]]);
await update("📌️panels/🛠️workshop/🧪️tests/🔬️unit/🧩️contributions/🦀️.rs", [
  ['                let desired = if band { "timber" } else if shear', '                let annular = matches!(&capability.recipe, MeasureRecipe::AnnularDrill { .. });\n                let desired = if let MeasureRecipe::AnnularDrill { required_material, .. } = &capability.recipe { required_material.key() } else if band { "timber" } else if shear'],
  ['let stock = if band { band_stock } else if bend', 'let stock = if annular && desired == "mildSteel" { [0.4, 0.3, 0.02] } else if annular { [0.4, 0.35, 0.2] } else if band { band_stock } else if bend'],
  ['if machine.id == "toolChanger" || fresh || shear || pilot.is_some()', 'if machine.id == "toolChanger" || fresh || shear || annular || pilot.is_some()'],
  ['if !routed && !band && pilot.is_none()', 'if !routed && !band && !annular && pilot.is_none()'],
]);
if (apply) {
  for (const [file, before] of edits) assert.equal(await readFile(file, "utf8"), before, file);
  for (const [file, before, after] of edits) {
    if (before === after) continue;
    assert.equal(await readFile(file, "utf8"), before, file);
    await writeFile(file, after);
  }
}
console.log((apply ? "Applied" : "Verified prospective") + " annular drill placement and stock in " + edits.length + " files");
