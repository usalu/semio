import assert from "node:assert/strict";
import { readFile, writeFile } from "node:fs/promises";
const root = "✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/";
const apply = Bun.argv.includes("--apply");
const edits = [];
async function edit(file, replacements) {
  const name = root + file;
  const before = await readFile(name, "utf8");
  let after = before;
  for (const [needle, update] of replacements) {
    if (after.includes(update)) continue;
    assert.equal(after.split(needle).length, 2, name + ": " + needle);
    after = after.replace(needle, update);
  }
  edits.push([name, before, after]);
}

await edit("🎭️modes/✏️edit/🪟️windows/🪚️workpiece/👆️placement/🦀️.rs", [
  ["    let stock = validation_context_for_stock(&snapshot.stock_payload)?.with_world_placement(&snapshot.stock_pose, position);\n    let measure = measure_for_capability(capability, Some(position));\n    let mut preview = assess(capability, Some(&stock));", `    let measure = measure_for_capability(capability, Some(position));
    let stock = if matches!(measure, ProcessMeasure::SpotWeld { .. }) { None } else {
        Some(validation_context_for_stock(&snapshot.stock_payload)?.with_world_placement(&snapshot.stock_pose, position))
    };
    let mut preview = assess(capability, stock.as_ref());`],
  ["    let Some(stock) = validation_context_for_stock(&snapshot.stock_payload) else { return false; };", `    if matches!(capability.recipe, MeasureRecipe::SpotWeld { .. }) {
        return !semio_s_artifact_process_process3d_inferences::blocks(&assess(capability, None).outcomes)
            && valid_tool_dimensions(&measure_for_capability(capability, None));
    }
    let Some(stock) = validation_context_for_stock(&snapshot.stock_payload) else { return false; };`],
  ["        ProcessMeasure::PlaceMember { .. } => None,", `        ProcessMeasure::PlaceMember { .. } => None,
        ProcessMeasure::SpotWeld { electrode_radius, nugget_radius, lower_penetration, upper_penetration, stroke, max_stack, throat_reach, .. } =>
            [*electrode_radius, *nugget_radius, *lower_penetration, *upper_penetration, *stroke, *max_stack, *throat_reach]
                .into_iter().all(|value| value.is_finite() && value > 0.0).then_some([*electrode_radius, *stroke, *max_stack]).filter(|_| *nugget_radius <= *electrode_radius),`],
  ["    if matches!(&assessment.measure, ProcessMeasure::BandSawCurve { .. } | ProcessMeasure::ThroughProfile { .. })", "    if matches!(&assessment.measure, ProcessMeasure::SpotWeld { .. } | ProcessMeasure::BandSawCurve { .. } | ProcessMeasure::ThroughProfile { .. })"],
  ["| ProcessMeasure::PlaceMember { .. } => return None,", "| ProcessMeasure::PlaceMember { .. } | ProcessMeasure::SpotWeld { .. } => return None,"],
  ["/// 🕳️ Displays the hollow cutter", `/// ⚡️ Resolves the selected pair at the same replay cursor in pointer preview and commit.
pub fn selected_spot_weld(snapshot: &Process3dSnapshot, cursor: Option<usize>, selected: &[String], measure: ProcessMeasure)
    -> Option<(String, ProcessMeasure, semio_s_artifact_process_process3d_inferences::SpotJoint)> {
    use semio_s_artifact_process_process3d_kit::piece_actions::{is_piece, target_object};
    use semio_s_artifact_process_process3d_model::snapshot::{piece_producer, process_working_scene_from_snapshot};
    let mut pieces = selected.iter().map(|id| target_object(id)).filter(|id| is_piece(snapshot, id));
    let first = pieces.next()?;
    let second = pieces.find(|id| *id != first)?;
    if pieces.any(|id| id != first && id != second) { return None; }
    let inputs = [first, second];
    let producers = inputs.into_iter().filter_map(|input| {
        let (id, _) = piece_producer(input)?;
        snapshot.step_payloads.iter().position(|step| step.id == id).map(|index| index + 1)
    }).max().unwrap_or(0);
    let len = snapshot.step_payloads.len();
    let cursor = cursor.unwrap_or(len).min(len).max(producers);
    let scene = process_working_scene_from_snapshot(snapshot);
    semio_s_artifact_process_process3d_inferences::preview_spot_weld_at(&scene, cursor, inputs, measure).ok()
}

/// 🗜️ Shows the opposed electrodes, their throat and the bounded weld nugget.
pub fn spot_weld_ghost_json(plan: &semio_s_artifact_process_process3d_inferences::SpotJoint, state: &str) -> String {
    let [lower, upper] = plan.electrode_centers;
    let [x, y] = plan.axis;
    let extension = plan.electrode_radius;
    let end = [lower[2] - extension, upper[2] + extension];
    let back = x - plan.throat_reach;
    let mut segments = vec![
        ([x, y, end[0]], [back, y, end[0]]),
        ([back, y, end[0]], [back, y, end[1]]),
        ([back, y, end[1]], [x, y, end[1]]),
        ([x, y, end[0]], lower),
        ([x, y, end[1]], upper),
        ([x, y, plan.nugget_span[0]], [x, y, plan.nugget_span[1]]),
    ];
    let ring = |radius: f64, z: f64, index: u32| {
        let angle = std::f64::consts::TAU * f64::from(index) / 24.0;
        [x + radius * angle.cos(), y + radius * angle.sin(), z]
    };
    for (radius, z) in [(plan.electrode_radius, lower[2]), (plan.electrode_radius, upper[2]),
        (plan.nugget_radius, plan.nugget_span[0]), (plan.nugget_radius, plan.nugget_span[1])] {
        segments.extend((0..24).map(|index| (ring(radius, z, index), ring(radius, z, index + 1))));
    }
    let point = |p: [f64; 3]| DslValue::Array(p.into_iter().map(DslValue::float).collect());
    let items = segments.into_iter().map(|(from, to)| DslValue::object([
        ("kind".into(), DslValue::String("segment".into())), ("role".into(), DslValue::String("spotWeld".into())),
        ("state".into(), DslValue::String(state.into())), ("from".into(), point(from)), ("to".into(), point(to)),
    ])).collect();
    semio_framework_pack_json::to_json_string(&DslValue::Array(items))
}

/// 🕳️ Displays the hollow cutter`],
]);
await edit("🎭️modes/✏️edit/🪟️windows/🪚️workpiece/🦀️.rs", [
  ["    let annular_ghost = assessment", `    let weld_ghost = assessment.as_mut().filter(|assessment| matches!(assessment.measure, semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure::SpotWeld { .. })).and_then(|assessment| {
        if assessment.preview.state == semio_s_artifact_process_process3d_panels::preview::PreviewState::Blocked { return None; }
        match placement::selected_spot_weld(snapshot, config.resolved_up_to, selected_ids, assessment.measure.clone()) {
            Some((_, _, joint)) => Some(placement::spot_weld_ghost_json(&joint, assessment.preview.state.slug())),
            None => {
                use semio_s_artifact_process_process3d_model::snapshot::{CatalogText, Comparison, ParameterUnit, RuleSeverity};
                assessment.preview.state = semio_s_artifact_process_process3d_panels::preview::PreviewState::Blocked;
                assessment.preview.outcomes.push(semio_s_artifact_process_process3d_inferences::RuleOutcome {
                    rule_id: "spot-weld-contact".into(), severity: RuleSeverity::Error, passed: false, has_comparison: false,
                    actual: 0.0, required: 0.0, comparison: Comparison::AtLeast, unit: ParameterUnit::Length,
                    message: CatalogText::new("Select two contacting mild-steel sheets and choose a point within electrode reach.", "Zwei anliegende Baustahlbleche und einen Punkt in Reichweite der Elektroden wählen."),
                });
                None
            }
        }
    });
    let annular_ghost = assessment`],
  [".or(annular_ghost).or(bend_ghost)", ".or(annular_ghost).or(weld_ghost).or(bend_ghost)"],
]);
await edit("🎮️commands/🌍️world/🦀️.rs", [
  ["        let step = if is_countersink {", `        let step = if let Some((machine, capability)) = chosen.and_then(|(machine, capability)| {
            semio_s_artifact_process_process3d_inferences::find_capability(&fixture.workshop, machine, capability)
        }).filter(|(_, row)| matches!(row.recipe, semio_s_artifact_process_process3d_model::snapshot::MeasureRecipe::SpotWeld { .. })) {
            placement::assess_placement(fixture, utility, chosen, payload.position).and_then(|assessment| {
                if semio_s_artifact_process_process3d_inferences::blocks(&assessment.preview.outcomes) { return None; }
                let (input, measure, _) = placement::selected_spot_weld(fixture, cfg.snapshot.resolved_up_to, &ctx.interaction.ids, assessment.measure)?;
                Some(ProcessStep { id: next_step_id(fixture), label: capability.label.resolve(ctx.locale()).to_owned(), input,
                    enabled: true, origin: Some(StepOrigin { machine_id: machine.id.clone(), capability_id: capability.id.clone() }), measure })
            })
        } else if is_countersink {`],
]);
await edit("🎮️commands/🪜️step/🦀️.rs", [
  ["        if matches!(&capability.recipe, semio_s_artifact_process_process3d_model::snapshot::MeasureRecipe::RoutedPass", `        if matches!(&capability.recipe, semio_s_artifact_process_process3d_model::snapshot::MeasureRecipe::SpotWeld { .. }) {
            return Err(Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new("process3d.spot-weld.contact-required"),
                ctx.labels().requires_weld_contact.as_str().to_owned()));
        }
        if matches!(&capability.recipe, semio_s_artifact_process_process3d_model::snapshot::MeasureRecipe::RoutedPass`],
]);
await edit("📌️panels/🛍️catalogue/🦀️.rs", [
  ["    let countersink = matches!(&capability.recipe, MeasureRecipe::CountersinkCut { .. });", `    let spot_weld = matches!(&capability.recipe, MeasureRecipe::SpotWeld { .. });
    let needs_position = needs_position || spot_weld;
    let countersink = matches!(&capability.recipe, MeasureRecipe::CountersinkCut { .. });`],
  ["    let mut preview = assess(capability, ctx);", "    let mut preview = assess(capability, if spot_weld { None } else { ctx });"],
  ["    let state = if ctx.is_none() || unmet_stock.is_some()", "    let state = if (!spot_weld && ctx.is_none()) || unmet_stock.is_some()"],
  ["    if countersink { summary = format!", "    if spot_weld { summary = format!(\"{} · {summary}\", labels.requires_weld_contact.as_str()); }\n    if countersink { summary = format!"],
]);
await edit("📌️panels/🗿️artifact/🦀️.rs", [
  ["            ProcessMeasure::PlaceMember { .. } => TreeMeasureKind::PlaceMember,", "            ProcessMeasure::PlaceMember { .. } => TreeMeasureKind::PlaceMember,\n            ProcessMeasure::SpotWeld { .. } => TreeMeasureKind::SpotWeld,"],
  ["        TreeMeasureKind::PlaceMember => \"box\",", "        TreeMeasureKind::PlaceMember => \"box\",\n        TreeMeasureKind::SpotWeld => \"combine\","],
]);
await edit("📌️panels/👁️preview/🦀️.rs", [
  ["        ProcessMeasure::PlaceMember {width,depth,height,..} =>", `        ProcessMeasure::SpotWeld { electrode_radius, nugget_radius, max_stack, throat_reach, .. } => format!("Ø {} / Ø {} mm · {} mm · {} mm",
            millimetres(electrode_radius * 2.0), millimetres(nugget_radius * 2.0), millimetres(*max_stack), millimetres(*throat_reach)),
        ProcessMeasure::PlaceMember {width,depth,height,..} =>`],
]);
await edit("📌️panels/🔍️inspection/🦀️.rs", [
  ["        ProcessMeasure::ThroughProfile { process,edge_start,", `        ProcessMeasure::SpotWeld { lower_input, electrode_radius, nugget_radius, max_stack, throat_reach, .. } => {
            push_field(&mut fields, "process3d-play-inspector.step.weld-lower", if labels.is_de() { "Unteres Blech" } else { "Lower sheet" }, lower_input);
            for (id, en, de, value) in [("electrode-radius", "Electrode radius", "Elektrodenradius", electrode_radius),
                ("nugget-radius", "Nugget radius", "Schweißlinsenradius", nugget_radius), ("stack", "Maximum stack", "Maximale Paketdicke", max_stack),
                ("throat-reach", "Throat reach", "Ausladung", throat_reach)] {
                push_field(&mut fields, format!("process3d-play-inspector.step.weld-{id}"), if labels.is_de() { de } else { en }, value);
            }
        }
        ProcessMeasure::ThroughProfile { process,edge_start,`],
  ["| ProcessMeasure::PlaceMember { pose, .. } => pose.position,", "| ProcessMeasure::PlaceMember { pose, .. } | ProcessMeasure::SpotWeld { pose, .. } => pose.position,"],
]);
await edit("🎮️commands/🔎️inspector/🦀️.rs", [
  ["| ProcessMeasure::PlaceMember { .. }) { return None; }", "| ProcessMeasure::PlaceMember { .. } | ProcessMeasure::SpotWeld { .. }) { return None; }"],
  ["| ProcessMeasure::PlaceMember { .. } => return None,", "| ProcessMeasure::PlaceMember { .. } | ProcessMeasure::SpotWeld { .. } => return None,"],
  ["| ProcessMeasure::PlaceMember { .. } => None,", "| ProcessMeasure::PlaceMember { .. } | ProcessMeasure::SpotWeld { .. } => None,"],
]);
await edit("🗣️terminology/🦀️.rs", [
  ["        member_material: native_en", `        spot_weld: native_en "Spot Weld", native_de "Punktschweißen", reuse_en "Spot Weld", reuse_de "Punktschweißen";
        requires_weld_contact: native_en "Select two contacting mild-steel sheets", native_de "Zwei anliegende Baustahlbleche wählen", reuse_en "Select two contacting mild-steel sheets", reuse_de "Zwei anliegende Baustahlbleche wählen";
        member_material: native_en`],
  ["        semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure::PlaceMember { .. } => \"box\",", "        semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure::PlaceMember { .. } => \"box\",\n        semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure::SpotWeld { .. } => \"combine\","],
  ["        semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure::PlaceMember { .. } => labels.place_member,", "        semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure::PlaceMember { .. } => labels.place_member,\n        semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure::SpotWeld { .. } => labels.spot_weld,"],
]);

if (apply) {
  for (const [name, before] of edits) assert.equal(await readFile(name, "utf8"), before, name);
  for (const [name, before, after] of edits) {
    if (before === after) continue;
    assert.equal(await readFile(name, "utf8"), before, name);
    await writeFile(name, after);
  }
}
console.log((apply ? "Applied" : "Verified prospective") + " spot weld selection, placement and electrode preview");
