import assert from "node:assert/strict";

const readSource = path => globalThis.drumPlanerMiterPrefix?.get(path) ?? Bun.file(path).text();
const root = "✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/";
const plans = [];
const measures = "ProcessMeasure::ThicknesserPass { .. } | ProcessMeasure::JointerPass { .. }";
const recipes = "MeasureRecipe::ThicknesserPass { .. } | MeasureRecipe::JointerPass { .. }";
function patch(before, anchor, after) {
    assert(anchor && before.split(anchor).length === 2, anchor);
    return before.replace(anchor, () => after);
}
async function edit(part, action) {
    const path = root + part;
    const before = await readSource(path);
    plans.push([path, before, action(before)]);
}
function addVariant(before, selector, extra) {
    const position = before.indexOf(selector);
    assert(position >= 0, selector);
    return before.slice(0, position) + extra + before.slice(position);
}

const helper = root + "🎭️modes/✏️edit/🪟️windows/🪚️workpiece/👆️placement/🛢️planer-preview/🦀️.rs";
assert(!(await Bun.file(helper).exists()));
const preview = await Bun.file(new URL("./drum-planer-preview.rs", import.meta.url)).text();
plans.push([helper, null, patch(preview, "use super::PlanerPlan;", "use semio_s_artifact_process_process3d_inferences::planer::PlanerPlan;")]);

await edit("🎮️commands/🪜️step/🦀️.rs", before => {
    const line = before.split("\n").find(line => line.includes("let circular = matches!"));
    let source = patch(before, line, line + `
        let planer = matches!(&capability.recipe, semio_s_artifact_process_process3d_model::snapshot::MeasureRecipe::ThicknesserPass { .. }
            | semio_s_artifact_process_process3d_model::snapshot::MeasureRecipe::JointerPass { .. });
        if planer && payload.position.is_none() {
            return Err(Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new("process3d.drum-planer.pick-required"), ctx.labels().planer_pick.as_str().to_owned()));
        }`);
    source = patch(source, "&& !circular", "&& !circular && !planer");
    source = patch(source, "        if circular {", `        if planer {
            let scene = semio_s_artifact_process_process3d_model::snapshot::process_working_scene_from_snapshot(fixture);
            let cursor = insert_step_index(fixture, &step, cfg.snapshot.resolved_up_to);
            let position = payload.position.expect("planer requires a top-face pick");
            let (measure, plan) = semio_s_artifact_process_process3d_inferences::drum_planer_placement_at(&scene, cursor, &step.input, step.measure, position)
                .map_err(|error| Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new("process3d.drum-planer.invalid"), error.to_string()))?;
            let context = semio_s_artifact_process_process3d_inferences::drum_planer_rule_context(&plan);
            let mut outcomes = parameter_range_outcomes(&capability);
            outcomes.extend(evaluate_capability(&capability, &context));
            if blocks(&outcomes) {
                outcomes.retain(|outcome| outcome.severity == RuleSeverity::Error);
                return Err(Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new("process3d.drum-planer.stock-limit"), outcome_reason(&outcomes, locale)));
            }
            step.measure = measure;
        }
        if circular {`);
    source = patch(source, (globalThis.drumPlanerMiterPrefix ? " | ProcessMeasure::SlidingMiter { .. } => None," : " | ProcessMeasure::CircularCrosscut { .. } => None,"),
        (globalThis.drumPlanerMiterPrefix ? " | ProcessMeasure::SlidingMiter { .. } | " : " | ProcessMeasure::CircularCrosscut { .. } | ") + measures + " => None,");
    return addVariant(source, "        if copied.iter().any(|step| matches!(step.measure, ProcessMeasure::CircularCrosscut",
        '        if copied.iter().any(|step| matches!(step.measure, ' + measures + ')) { return Err(ClipboardError::ParseFailed("Planer feeds must be fitted to the selected timber".into())); }\n');
});
await edit("🎮️commands/🌍️world/🦀️.rs", before => {
    let source = patch(before, (globalThis.drumPlanerMiterPrefix ? " | ProcessMeasure::SlidingMiter { .. }) { return Some(step); }" : " | ProcessMeasure::CircularCrosscut { .. }) { return Some(step); }"),
        (globalThis.drumPlanerMiterPrefix ? " | ProcessMeasure::SlidingMiter { .. } | " : " | ProcessMeasure::CircularCrosscut { .. } | ") + measures + ") { return Some(step); }");
    return patch(source, "            if matches!(step.measure, ProcessMeasure::CircularCrosscut { .. }) {", `            if matches!(step.measure, ${measures}) {
                use semio_s_artifact_process_process3d_inferences::{blocks, drum_planer_placement_at, drum_planer_rule_context, evaluate_capability, find_capability, parameter_range_outcomes};
                let (measure, plan) = drum_planer_placement_at(&scene, cursor, &step.input, step.measure, payload.position).ok()?;
                let origin = step.origin.as_ref()?;
                let (_, capability) = find_capability(&fixture.workshop, &origin.machine_id, &origin.capability_id)?;
                let mut outcomes = parameter_range_outcomes(capability);
                outcomes.extend(evaluate_capability(capability, &drum_planer_rule_context(&plan)));
                step.measure = measure;
                return (!blocks(&outcomes)).then_some(step);
            }
            if matches!(step.measure, ProcessMeasure::CircularCrosscut { .. }) {`);
});
await edit("🎭️modes/✏️edit/🪟️windows/🪚️workpiece/👆️placement/🦀️.rs", before => {
    let source = patch(before, (globalThis.drumPlanerMiterPrefix ? " | ProcessMeasure::SlidingMiter { .. }) { None } else {" : " | ProcessMeasure::CircularCrosscut { .. }) { None } else {"),
        (globalThis.drumPlanerMiterPrefix ? " | ProcessMeasure::SlidingMiter { .. } | " : " | ProcessMeasure::CircularCrosscut { .. } | ") + measures + ") { None } else {");
    source = patch(source, (globalThis.drumPlanerMiterPrefix ? " | MeasureRecipe::SlidingMiter { .. }) {" : " | MeasureRecipe::CircularCrosscut { .. }) {"), (globalThis.drumPlanerMiterPrefix ? " | MeasureRecipe::SlidingMiter { .. } | " : " | MeasureRecipe::CircularCrosscut { .. } | ") + recipes + ") {");
    source = addVariant(source, "        ProcessMeasure::CircularCrosscut {radius,kerf,travel,..}", `        ProcessMeasure::ThicknesserPass {radius,width,travel,..} | ProcessMeasure::JointerPass {radius,width,travel,..} => Some([*radius,*width,*travel]),
`);
    source = patch(source, (globalThis.drumPlanerMiterPrefix ? " | ProcessMeasure::SlidingMiter { .. } => return None," : " | ProcessMeasure::CircularCrosscut { .. } => return None,"),
        (globalThis.drumPlanerMiterPrefix ? " | ProcessMeasure::SlidingMiter { .. } | " : " | ProcessMeasure::CircularCrosscut { .. } | ") + measures + " => return None,");
    return addVariant(source, '#[path = "🪚️circular-preview/🦀️.rs"]', `#[path = "🛢️planer-preview/🦀️.rs"]
mod planer_preview;

/// 🪵️ Fits the installed planer to the selected timber face and retained replay prefix.
pub fn selected_drum_planer(snapshot: &Process3dSnapshot, cursor: Option<usize>, selected: &[String], measure: ProcessMeasure, position: [f64; 3])
    -> Option<(ProcessMeasure, semio_s_artifact_process_process3d_inferences::planer::PlanerPlan)> {
    use semio_s_artifact_process_process3d_model::snapshot::{piece_producer, process_working_scene_from_snapshot};
    let scene = process_working_scene_from_snapshot(snapshot);
    let input = semio_s_artifact_process_process3d_kit::piece_actions::placement_input(snapshot, selected);
    let producer = piece_producer(&input).and_then(|(id, _)| scene.steps.iter().position(|step| step.id == id)).map_or(0, |i| i + 1);
    let cursor = cursor.unwrap_or(scene.steps.len()).min(scene.steps.len()).max(producer);
    semio_s_artifact_process_process3d_inferences::drum_planer_placement_at(&scene, cursor, &input, measure, position).ok()
}

/// 🖼️ Encodes the cutter and the fitted planer support fixtures.
pub fn drum_planer_ghost_json(plan: &semio_s_artifact_process_process3d_inferences::planer::PlanerPlan, measure: &ProcessMeasure, state: &str) -> Option<String> {
    let segments = planer_preview::drum_planer_preview_segments(plan, matches!(measure, ProcessMeasure::ThicknesserPass { .. }))?;
    let point = |p: [f64; 3]| DslValue::Array(p.into_iter().map(DslValue::float).collect());
    let objects = segments.into_iter().map(|segment| DslValue::object([
        ("kind".into(), DslValue::String("segment".into())), ("role".into(), DslValue::String(segment.role.into())),
        ("state".into(), DslValue::String(state.into())), ("from".into(), point(segment.from)), ("to".into(), point(segment.to)),
    ])).collect();
    Some(semio_framework_pack_json::to_json_string(&DslValue::Array(objects)))
}

`);
});
await edit("🎭️modes/✏️edit/🪟️windows/🪚️workpiece/🦀️.rs", before => {
    const anchor = "    let circular_ghost=assessment.as_mut()";
    const source = addVariant(before, anchor, `    let planer_ghost=assessment.as_mut().filter(|assessment| {
        use semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure;
        matches!(assessment.measure, ${measures})
    }).and_then(|assessment| {
        match placement::selected_drum_planer(snapshot, config.resolved_up_to, selected_ids, assessment.measure.clone(), position?) {
            Some((measure, plan)) => {
                assessment.preview = semio_s_artifact_process_process3d_panels::preview::assess(&assessment.capability,
                    Some(&semio_s_artifact_process_process3d_inferences::drum_planer_rule_context(&plan)));
                let duration = &assessment.capability.duration;
                assessment.preview.duration_seconds = duration.setup_seconds + duration.seconds_per_cubic_meter * plan.removed_volume;
                assessment.measure = measure;
                placement::drum_planer_ghost_json(&plan, &assessment.measure, assessment.preview.state.slug())
            }
            None => {
                use semio_s_artifact_process_process3d_model::snapshot::{CatalogText, Comparison, ParameterUnit, RuleSeverity};
                assessment.preview.state = semio_s_artifact_process_process3d_panels::preview::PreviewState::Blocked;
                assessment.preview.outcomes.push(semio_s_artifact_process_process3d_inferences::RuleOutcome {
                    rule_id: "drum-planer".into(), severity: RuleSeverity::Error, passed: false, has_comparison: false,
                    actual: 0.0, required: 0.0, comparison: Comparison::AtLeast, unit: ParameterUnit::Length,
                    message: CatalogText::new("The selected timber needs continuous support and a clear planer feed.",
                        "Das gewählte Holz braucht durchgehende Auflage und einen freien Hobelvorschub."),
                });
                None
            }
        }
    });
`);
    return patch(source, ".or(circular_ghost)", ".or(circular_ghost).or(planer_ghost)");
});
await edit("🗣️terminology/🦀️.rs", before => {
    let source = addVariant(before, "        circular_crosscut: native_en", `        thicknesser_pass: native_en "Plane to Thickness", native_de "Auf Dicke hobeln", reuse_en "Plane to Thickness", reuse_de "Auf Dicke hobeln";
        jointer_pass: native_en "Joint Face", native_de "Abrichten", reuse_en "Joint Face", reuse_de "Abrichten";
        planer_pick: native_en "Choose the timber face for the complete planer feed", native_de "Holzfläche für den vollständigen Hobelvorschub wählen", reuse_en "Choose the timber face for the complete planer feed", reuse_de "Holzfläche für den vollständigen Hobelvorschub wählen";
`);
    const match = "        semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure::";
    source = addVariant(source, match + 'CircularCrosscut { .. } => "scissors",',
        match + "ThicknesserPass { .. } | semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure::JointerPass { .. } => \"layers\",\n");
    return addVariant(source, match + "CircularCrosscut { .. } => labels.circular_crosscut,",
        match + "ThicknesserPass { .. } => labels.thicknesser_pass,\n" + match + "JointerPass { .. } => labels.jointer_pass,\n");
});

assert(!Bun.argv.includes("--apply"));
console.log("Verified drum planer editor, selected placement and physical previews across " + plans.length + " paths");
export { plans as plannedEdits };

