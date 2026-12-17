import assert from "node:assert/strict";
import { readFile, writeFile } from "node:fs/promises";

const editor = "✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/";
const apply = Bun.argv.includes("--apply");
const edits = [];
async function update(file, replacements) {
  const full = editor + file;
  const before = await readFile(full, "utf8");
  let after = before;
  for (const [needle, replacement] of replacements) {
    if (after.includes(replacement)) continue;
    assert.equal(after.split(needle).length, 2, `missing or ambiguous ${file}: ${needle}`);
    after = after.replace(needle, replacement);
  }
  edits.push([full, before, after]);
}
const window = "🎭️modes/✏️edit/🪟️windows/🪚️workpiece/";
const profile = "semio_s_artifact_process_process3d_model::snapshot::MeasureRecipe::ThroughProfile";
const band = "semio_s_artifact_process_process3d_model::snapshot::MeasureRecipe::BandSawCurve";

await update(window + "👆️placement/🦀️.rs", [
  ["fn annular_stock_matches(", `/// 🧱️ Checks that this installed head can make an edge-start pass on the declared stock.
pub fn profile_stock_matches(snapshot: &Process3dSnapshot, recipe: &MeasureRecipe) -> bool {
    let MeasureRecipe::ThroughProfile { process, edge_start, .. } = recipe else { return true; };
    let (Some(material), WorkingSolid::Box { height, .. }) = (snapshot.stock_payload.material, &snapshot.stock_payload.solid) else { return false; };
    *edge_start && snapshot.stock_pose.angle == 0.0 && semio_s_artifact_process_process3d_inferences::profile_stock_supported(*process, material, *height)
}

/// 🔥 Changes top-face picks into a durable nozzle-height path using installed standoff.
pub fn through_profile_measure(capability: &Capability, start: [f64; 3], end: [f64; 3]) -> Option<ProcessMeasure> {
    let mut measure = measure_for_capability(capability, Some(start));
    let ProcessMeasure::ThroughProfile { path, standoff, pose, .. } = &mut measure else { return None; };
    *path = [[0.0, 0.0], [end[0] - start[0], end[1] - start[1]]];
    pose.position[2] += *standoff;
    Some(measure)
}

fn annular_stock_matches(`],
  ["if !annular_stock_matches(snapshot, &capability.recipe) { return false; }", "if !annular_stock_matches(snapshot, &capability.recipe) || !profile_stock_matches(snapshot, &capability.recipe) { return false; }"],
  ["        ProcessMeasure::AnnularDrill { outer_radius, wall_thickness, stroke_depth, .. } => Some([*wall_thickness, outer_radius - wall_thickness, *stroke_depth]),",
   "        ProcessMeasure::AnnularDrill { outer_radius, wall_thickness, stroke_depth, .. } => Some([*wall_thickness, outer_radius - wall_thickness, *stroke_depth]),\n        ProcessMeasure::ThroughProfile { kerf, nozzle_diameter, max_thickness, standoff, max_standoff, max_length, .. } => if *standoff >= 0.0 && *standoff <= *max_standoff && *max_length > 0.0 { Some([*kerf, *nozzle_diameter, *max_thickness]) } else { None },"],
  ["if matches!(&assessment.measure, ProcessMeasure::BandSawCurve { .. })", "if matches!(&assessment.measure, ProcessMeasure::BandSawCurve { .. } | ProcessMeasure::ThroughProfile { .. })"],
  ["| ProcessMeasure::AnnularDrill { .. } => return None,", "| ProcessMeasure::AnnularDrill { .. } | ProcessMeasure::ThroughProfile { .. } => return None,"],
  ["/// 🕳️ Displays the hollow cutter walls", `/// 🔥 Draws the retained kerf walls, nozzle trajectory, and the final nozzle clearance.
pub fn through_profile_ghost_json(plan: &semio_s_artifact_process_process3d_inferences::through_profile::ProfileLinePlan) -> String {
    let [start, end] = plan.line;
    let top = plan.levels[1];
    let mut segments = vec![(start, end), (end, [end[0], end[1], top])];
    for points in &plan.pieces {
        segments.extend(points.iter().zip(points.iter().cycle().skip(1)).map(|(a, b)| ([a[0], a[1], top], [b[0], b[1], top])));
    }
    let ring = |index: u32| {
        let angle = std::f64::consts::TAU * f64::from(index) / 24.0;
        [end[0] + plan.nozzle_diameter * angle.cos() * 0.5, end[1] + plan.nozzle_diameter * angle.sin() * 0.5, end[2]]
    };
    segments.extend((0..24).map(|index| (ring(index), ring(index + 1))));
    let point = |p: [f64; 3]| DslValue::Array(p.into_iter().map(DslValue::float).collect());
    let items = segments.into_iter().map(|(from, to)| DslValue::object([
        ("kind".into(), DslValue::String("segment".into())), ("role".into(), DslValue::String(plan.process.key().into())),
        ("state".into(), DslValue::String("ok".into())), ("from".into(), point(from)), ("to".into(), point(to)),
    ])).collect();
    semio_framework_pack_json::to_json_string(&DslValue::Array(items))
}

/// 🕳️ Displays the hollow cutter walls`],
]);
await update("🫧️transient/👆️placement/🦀️.rs", [[
  "            Process3dCommand::WorldPointerDown(payload) if utility == chosen_utility && previous.anchor.is_none() && previous.capability().and_then(|(m, c)| semio_s_artifact_process_process3d_inferences::find_capability(&input.snapshot.workshop, m, c)).is_some_and(|(_, c)| matches!(c.recipe, semio_s_artifact_process_process3d_model::snapshot::MeasureRecipe::RoutedPass { .. })) => {",
  `            Process3dCommand::WorldPointerDown(payload) if utility == chosen_utility && previous.anchor.is_none() && previous.capability().and_then(|(m, c)| semio_s_artifact_process_process3d_inferences::find_capability(&input.snapshot.workshop, m, c)).is_some_and(|(_, c)| matches!(c.recipe, ${profile} { .. })) => {
                let Some((_, capability)) = previous.capability().and_then(|(m, c)| semio_s_artifact_process_process3d_inferences::find_capability(&input.snapshot.workshop, m, c)) else { return Ok(ArtifactCommandWorkStep::Complete(emit)); };
                let ${profile} { process, .. } = &capability.recipe else { return Ok(ArtifactCommandWorkStep::Complete(emit)); };
                let ids = input.interaction.selection.get(PROCESS3D_INTERACTION_DOMAIN).map(|selection| selection.ids.as_slice()).unwrap_or_default();
                let selected = semio_s_artifact_process_process3d_kit::piece_actions::placement_input(input.snapshot, ids);
                let scene = semio_s_artifact_process_process3d_model::snapshot::process_working_scene_from_snapshot(input.snapshot);
                let producer = semio_s_artifact_process_process3d_model::snapshot::piece_producer(&selected).and_then(|(producer, _)| input.snapshot.step_payloads.iter().position(|step| step.id == producer)).map_or(0, |index| index + 1);
                let cursor = input.config.resolved_up_to.unwrap_or(scene.steps.len()).min(scene.steps.len()).max(producer);
                let Some(point) = semio_s_artifact_process_process3d_inferences::snap_profile_edge_at(&scene, cursor, &selected, *process, payload.position) else { return Ok(ArtifactCommandWorkStep::Complete(emit)); };
                PlacementHover { anchor: Some(point), position: Some(point), ..previous.clone() }
            }
            Process3dCommand::WorldPointerDown(payload) if utility == chosen_utility && previous.anchor.is_none() && previous.capability().and_then(|(m, c)| semio_s_artifact_process_process3d_inferences::find_capability(&input.snapshot.workshop, m, c)).is_some_and(|(_, c)| matches!(c.recipe, semio_s_artifact_process_process3d_model::snapshot::MeasureRecipe::RoutedPass { .. })) => {`,
]]);
await update("🧵️retained-commands/🦀️.rs", [[
  `            if let Some((machine_spec, capability_spec)) = semio_s_artifact_process_process3d_inferences::find_capability(&snapshot.workshop, machine, capability).filter(|(_, c)| matches!(c.recipe, ${band} { .. })) {`,
  `            if let Some((machine_spec, capability_spec)) = semio_s_artifact_process_process3d_inferences::find_capability(&snapshot.workshop, machine, capability).filter(|(_, c)| matches!(c.recipe, ${profile} { .. })) {
                let Some(start) = hover.anchor() else { return Ok(Emit::default()); };
                let ${profile} { process, .. } = &capability_spec.recipe else { return Ok(Emit::default()); };
                let input = semio_s_artifact_process_process3d_kit::piece_actions::placement_input(snapshot, &ctx.interaction.ids);
                let scene = semio_s_artifact_process_process3d_model::snapshot::process_working_scene_from_snapshot(snapshot);
                let producer = semio_s_artifact_process_process3d_model::snapshot::piece_producer(&input).and_then(|(producer, _)| snapshot.step_payloads.iter().position(|step| step.id == producer)).map_or(0, |index| index + 1);
                let cursor = config.resolved_up_to.unwrap_or(scene.steps.len()).min(scene.steps.len()).max(producer);
                let Some(end) = semio_s_artifact_process_process3d_inferences::snap_profile_edge_at(&scene, cursor, &input, *process, payload.position) else { return Ok(Emit::default()); };
                let Some(measure) = workpiece::placement::through_profile_measure(capability_spec, start, end) else { return Ok(Emit::default()); };
                let step = semio_s_artifact_process_process3d_model::snapshot::ProcessStep { id: semio_s_artifact_process_process3d_model::next_step_id(snapshot),
                    label: capability_spec.label.resolve(ctx.locale()).to_owned(), input, enabled: true,
                    origin: Some(semio_s_artifact_process_process3d_model::snapshot::StepOrigin { machine_id: machine_spec.id.clone(), capability_id: capability_spec.id.clone() }), measure };
                let cursor = semio_s_artifact_process_process3d_mutations::insert_step_index(snapshot, &step, config.resolved_up_to);
                if semio_s_artifact_process_process3d_inferences::validate_through_profile_at(&scene, cursor, &step.input, &step.measure).is_err() { return Ok(Emit::default()); }
                let mut emit = step::insert_step_emit(snapshot, config, step)?;
                emit.config_mutations.extend(workpiece::utility_request_mutation(ctx.view_state().ok(), config, "select"));
                return Ok(emit);
            }
            if let Some((machine_spec, capability_spec)) = semio_s_artifact_process_process3d_inferences::find_capability(&snapshot.workshop, machine, capability).filter(|(_, c)| matches!(c.recipe, ${band} { .. })) {`,
]]);
await update(window + "🦀️.rs", [
  ["    let mut assessment = position.filter(|_| !routed && !band_saw)", `    let profile = active_capability.and_then(|(_, capability)| match &capability.recipe {
        ${profile} { process, .. } => Some(*process),
        _ => None,
    });
    let mut assessment = position.filter(|_| !routed && !band_saw && profile.is_none())`],
  ["    let band_plan = anchor.zip(curve_point)", `    let profile_plan = anchor.zip(position).and_then(|(start, end)| {
        let process = profile?;
        let (_, capability) = active_capability?;
        let scene = semio_s_artifact_process_process3d_model::snapshot::process_working_scene_from_snapshot(snapshot);
        let input = semio_s_artifact_process_process3d_kit::piece_actions::placement_input(snapshot, selected_ids);
        let producer = semio_s_artifact_process_process3d_model::snapshot::piece_producer(&input).and_then(|(producer, _)| snapshot.step_payloads.iter().position(|step| step.id == producer)).map_or(0, |index| index + 1);
        let cursor = config.resolved_up_to.unwrap_or(scene.steps.len()).min(scene.steps.len()).max(producer);
        let end = semio_s_artifact_process_process3d_inferences::snap_profile_edge_at(&scene, cursor, &input, process, end)?;
        let measure = placement::through_profile_measure(capability, start, end)?;
        semio_s_artifact_process_process3d_inferences::through_profile_plan_at(&scene, cursor, &input, &measure).ok()
    });
    let profile_ghost = profile_plan.as_ref().map(placement::through_profile_ghost_json);
    let band_plan = anchor.zip(curve_point)`],
  ["let ghost = band_ghost.or(annular_ghost)", "let ghost = profile_ghost.or(band_ghost).or(annular_ghost)"],
  ["    let route_instruction = routed.then", `    let profile_instruction = profile.map(|_| match (anchor, position, profile_plan.is_some()) {
        (None, _, _) => labels.profile_pick_entry.as_str(),
        (Some(start), Some(end), false) if start != end => labels.profile_invalid.as_str(),
        _ => labels.profile_pick_exit.as_str(),
    });
    let route_instruction = routed.then`],
  ["if let Some(reason) = band_instruction.or(route_instruction)", "if let Some(reason) = profile_instruction.or(band_instruction).or(route_instruction)"],
]);
await update("🎮️commands/🪜️step/🦀️.rs", [[
  `| ${band} { .. }) {`,
  `| ${band} { .. } | ${profile} { .. }) {`,
]]);
await update("📌️panels/🛍️catalogue/🦀️.rs", [
  ["        MeasureRecipe::AnnularDrill { required_material,", `        MeasureRecipe::ThroughProfile { process, edge_start, .. } if !aligned_box || !*edge_start || !material.is_some_and(|material| {
            let WorkingSolid::Box { height, .. } = &snapshot.stock_payload.solid else { return false };
            semio_s_artifact_process_process3d_inferences::profile_stock_supported(*process, material, *height)
        }) => Some(labels.requires_profile_stock.as_str()),
        MeasureRecipe::AnnularDrill { required_material,`],
  ["let needs_position = matches!(&capability.recipe, MeasureRecipe::AnnularDrill", "let needs_position = matches!(&capability.recipe, MeasureRecipe::ThroughProfile { .. } | MeasureRecipe::AnnularDrill"],
]);
await update("🗣️terminology/🦀️.rs", [[
  '        requires_timber_stock: native_en',
  `        profile_pick_entry: native_en "Choose the entry edge", native_de "Eintrittskante wählen", reuse_en "Choose the entry edge", reuse_de "Eintrittskante wählen";
        profile_pick_exit: native_en "Choose the exit edge", native_de "Austrittskante wählen", reuse_en "Choose the exit edge", reuse_de "Austrittskante wählen";
        profile_invalid: native_en "Choose a stock edge within the rated nozzle travel", native_de "Werkstückkante innerhalb des Düsenfahrwegs wählen", reuse_en "Choose a stock edge within the rated nozzle travel", reuse_de "Werkstückkante innerhalb des Düsenfahrwegs wählen";
        requires_profile_stock: native_en "Requires aligned stock supported by this cutting head", native_de "Erfordert ausgerichtetes Material für diesen Schneidkopf", reuse_en "Requires aligned stock supported by this cutting head", reuse_de "Erfordert ausgerichtetes Material für diesen Schneidkopf";
        requires_timber_stock: native_en`,
]]);
await update("📌️panels/🛠️workshop/🧪️tests/🔬️unit/🧩️contributions/🦀️.rs", [
  ['                let annular = matches!(&capability.recipe, MeasureRecipe::AnnularDrill { .. });', '                let profile = matches!(&capability.recipe, MeasureRecipe::ThroughProfile { .. });\n                let annular = matches!(&capability.recipe, MeasureRecipe::AnnularDrill { .. });'],
  ['else if band { "timber" } else if shear', 'else if band { "timber" } else if profile { "mildSteel" } else if shear'],
  ['let stock = if annular && desired == "mildSteel"', 'let stock = if profile { [0.4, 0.3, 0.01] } else if annular && desired == "mildSteel"'],
  ['                let added = if band {', `                let added = if profile {
                    let arm = Process3dCommand::PlaceCapability(place_capability::PlaceCapability { machine_id: machine.id.clone(), capability_id: capability.id.clone() });
                    assert!(!published_a_document_mutation(&context::settled_dispatch(&mut app, arm).1));
                    for (index, position) in [[-stock[0] * 0.5, 0.0, stock[2] * 0.5], [stock[0] * 0.5, 0.0, stock[2] * 0.5]].into_iter().enumerate() {
                        let click = Process3dCommand::WorldPointerDown(world_pointer_down::WorldPointerDown { position });
                        let (_, receipt) = context::settled_dispatch_with_utility(&mut app, click, PLACE_CAPABILITY_UTILITY);
                        assert_eq!(published_a_document_mutation(&receipt), index == 1, "{name}: nozzle pass pick {index}");
                    }
                    true
                } else if band {`],
  ['if !routed && !band && !annular && pilot.is_none()', 'if !routed && !band && !annular && !profile && pilot.is_none()'],
]);
if (apply) {
  for (const [file, before] of edits) assert.equal(await readFile(file, "utf8"), before, file);
  for (const [file, before, after] of edits) {
    if (before === after) continue;
    assert.equal(await readFile(file, "utf8"), before, file);
    await writeFile(file, after);
  }
}
console.log((apply ? "Applied" : "Verified prospective") + " through-profile placement in " + edits.length + " files");
