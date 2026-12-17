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
  ["matches!(measure, ProcessMeasure::SpotWeld { .. }) { None }", "matches!(measure, ProcessMeasure::SpotWeld { .. } | ProcessMeasure::BlindRivet { .. }) { None }"],
  ["matches!(capability.recipe, MeasureRecipe::SpotWeld { .. })", "matches!(capability.recipe, MeasureRecipe::SpotWeld { .. } | MeasureRecipe::BlindRivet { .. })"],
  ["        ProcessMeasure::PlaceMember { .. } => None,", `        ProcessMeasure::PlaceMember { .. } => None,
        ProcessMeasure::BlindRivet { shank_radius, mandrel_radius, body_length, nose_radius, .. } =>
            (*shank_radius > *mandrel_radius).then_some([*shank_radius, *body_length, *nose_radius]),`],
  ["matches!(&assessment.measure, ProcessMeasure::SpotWeld { .. } | ProcessMeasure::BandSawCurve", "matches!(&assessment.measure, ProcessMeasure::SpotWeld { .. } | ProcessMeasure::BlindRivet { .. } | ProcessMeasure::BandSawCurve"],
  ["| ProcessMeasure::SpotWeld { .. } => return None,", "| ProcessMeasure::SpotWeld { .. } | ProcessMeasure::BlindRivet { .. } => return None,"],
  [`/// ⚡️ Resolves the selected pair at the same replay cursor in pointer preview and commit.
pub fn selected_spot_weld(snapshot: &Process3dSnapshot, cursor: Option<usize>, selected: &[String], measure: ProcessMeasure)
    -> Option<(String, ProcessMeasure, semio_s_artifact_process_process3d_inferences::SpotJoint)> {
    use semio_s_artifact_process_process3d_kit::piece_actions::{is_piece, target_object};
    use semio_s_artifact_process_process3d_model::snapshot::{piece_producer, process_working_scene_from_snapshot};`, `fn selected_pair<'a>(snapshot: &Process3dSnapshot, cursor: Option<usize>, selected: &'a [String]) -> Option<([&'a str; 2], usize)> {
    use semio_s_artifact_process_process3d_kit::piece_actions::{is_piece, target_object};
    use semio_s_artifact_process_process3d_model::snapshot::piece_producer;`],
  [`    let cursor = cursor.unwrap_or(len).min(len).max(producers);
    let scene = process_working_scene_from_snapshot(snapshot);
    semio_s_artifact_process_process3d_inferences::preview_spot_weld_at(&scene, cursor, inputs, measure).ok()
}`, `    Some((inputs, cursor.unwrap_or(len).min(len).max(producers)))
}

/// ⚡️ Resolves the selected weld pair at the same replay cursor in pointer preview and commit.
pub fn selected_spot_weld(snapshot: &Process3dSnapshot, cursor: Option<usize>, selected: &[String], measure: ProcessMeasure)
    -> Option<(String, ProcessMeasure, semio_s_artifact_process_process3d_inferences::SpotJoint)> {
    let (inputs, cursor) = selected_pair(snapshot, cursor, selected)?;
    let scene = semio_s_artifact_process_process3d_model::snapshot::process_working_scene_from_snapshot(snapshot);
    semio_s_artifact_process_process3d_inferences::preview_spot_weld_at(&scene, cursor, inputs, measure).ok()
}

/// 🔩️ Resolves the selected bores and persists their lower and upper revision order.
pub fn selected_blind_rivet<'a>(snapshot: &Process3dSnapshot, cursor: Option<usize>, selected: &'a [String], mut measure: ProcessMeasure)
    -> Option<(String, ProcessMeasure, semio_s_artifact_process_process3d_inferences::blind_rivet::BlindRivetPlan<'a>)> {
    let (inputs, cursor) = selected_pair(snapshot, cursor, selected)?;
    let scene = semio_s_artifact_process_process3d_model::snapshot::process_working_scene_from_snapshot(snapshot);
    let tool = semio_s_artifact_process_process3d_inferences::blind_rivet::tool_from_measure(&measure)?;
    let (plan, snapped) = semio_s_artifact_process_process3d_inferences::blind_rivet_preview_at(&scene, cursor, inputs, tool, measure.pose()).ok()?;
    let ProcessMeasure::BlindRivet { lower_input, pose, .. } = &mut measure else { return None };
    *pose = snapped;
    *lower_input = plan.members[0].into();
    Some((plan.members[1].into(), measure, plan))
}

/// 🔵 Shows the hollow sleeve, both bearing heads and the one-sided setting nose.
pub fn blind_rivet_ghost_json(plan: &semio_s_artifact_process_process3d_inferences::blind_rivet::BlindRivetPlan<'_>, state: &str) -> String {
    use semio_s_artifact_process_process3d_inferences::blind_rivet::RivetSection;
    let [x, y] = plan.center;
    let lumen = RivetSection { z: [plan.blind_upset.z[0], plan.factory_head.z[1]], radius: [plan.lumen_radius; 2] };
    let sections = [plan.blind_upset, plan.shank, plan.factory_head, lumen, plan.nose];
    let ring = |radius: f64, z: f64, index: u32| {
        let angle = std::f64::consts::TAU * f64::from(index) / 16.0;
        [x + radius * angle.cos(), y + radius * angle.sin(), z]
    };
    let mut segments = Vec::new();
    for section in sections {
        let [bottom, top] = section.z;
        let [r0, r1] = section.radius;
        for (z, radius) in [(bottom, r0), (top, r1)] {
            segments.extend((0..16).map(|i| (ring(radius, z, i), ring(radius, z, i + 1))));
        }
        segments.extend((0..16).step_by(4).map(|i| (ring(r0, bottom, i), ring(r1, top, i))));
    }
    let point = |p: [f64; 3]| DslValue::Array(p.into_iter().map(DslValue::float).collect());
    let objects = segments.into_iter().map(|(from, to)| DslValue::object([
        ("kind".into(), DslValue::String("segment".into())), ("role".into(), DslValue::String("blindRivet".into())),
        ("state".into(), DslValue::String(state.into())), ("from".into(), point(from)), ("to".into(), point(to)),
    ])).collect();
    semio_framework_pack_json::to_json_string(&DslValue::Array(objects))
}`],
]);
await edit("🎭️modes/✏️edit/🪟️windows/🪚️workpiece/🦀️.rs", [
  ["    let annular_ghost = assessment", `    let rivet_ghost = assessment.as_mut().filter(|assessment| matches!(assessment.measure, semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure::BlindRivet { .. })).and_then(|assessment| {
        if assessment.preview.state == semio_s_artifact_process_process3d_panels::preview::PreviewState::Blocked { return None; }
        match placement::selected_blind_rivet(snapshot, config.resolved_up_to, selected_ids, assessment.measure.clone()) {
            Some((_, _, plan)) => Some(placement::blind_rivet_ghost_json(&plan, assessment.preview.state.slug())),
            None => {
                use semio_s_artifact_process_process3d_model::snapshot::{CatalogText, Comparison, ParameterUnit, RuleSeverity};
                assessment.preview.state = semio_s_artifact_process_process3d_panels::preview::PreviewState::Blocked;
                assessment.preview.outcomes.push(semio_s_artifact_process_process3d_inferences::RuleOutcome {
                    rule_id: "blind-rivet-access".into(), severity: RuleSeverity::Error, passed: false, has_comparison: false,
                    actual: 0.0, required: 0.0, comparison: Comparison::AtLeast, unit: ParameterUnit::Length,
                    message: CatalogText::new("Select two contacting sheets with coaxial through-bores and clear setting travel.", "Zwei anliegende Bleche mit fluchtenden Durchgangsbohrungen und freiem Setzweg wählen."),
                });
                None
            }
        }
    });
    let annular_ghost = assessment`],
  [".or(weld_ghost).or(bend_ghost)", ".or(weld_ghost).or(rivet_ghost).or(bend_ghost)"],
]);
await edit("🎮️commands/🌍️world/🦀️.rs", [
  ["matches!(row.recipe, semio_s_artifact_process_process3d_model::snapshot::MeasureRecipe::SpotWeld { .. })", "matches!(row.recipe, semio_s_artifact_process_process3d_model::snapshot::MeasureRecipe::SpotWeld { .. } | semio_s_artifact_process_process3d_model::snapshot::MeasureRecipe::BlindRivet { .. })"],
  ["                let (input, measure, _) = placement::selected_spot_weld(fixture, cfg.snapshot.resolved_up_to, &ctx.interaction.ids, assessment.measure)?;", `                let pair = &ctx.interaction.ids;
                let cursor = cfg.snapshot.resolved_up_to;
                let (input, measure) = if matches!(assessment.measure, ProcessMeasure::BlindRivet { .. }) {
                    placement::selected_blind_rivet(fixture, cursor, pair, assessment.measure).map(|(input, measure, _)| (input, measure))
                } else {
                    placement::selected_spot_weld(fixture, cursor, pair, assessment.measure).map(|(input, measure, _)| (input, measure))
                }?;`],
]);
await edit("🎮️commands/🪜️step/🦀️.rs", [
  ["        if matches!(&capability.recipe, semio_s_artifact_process_process3d_model::snapshot::MeasureRecipe::SpotWeld { .. }) {", `        if matches!(&capability.recipe, semio_s_artifact_process_process3d_model::snapshot::MeasureRecipe::BlindRivet { .. }) {
            return Err(Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new("process3d.blind-rivet.bores-required"),
                ctx.labels().requires_rivet_bores.as_str().to_owned()));
        }
        if matches!(&capability.recipe, semio_s_artifact_process_process3d_model::snapshot::MeasureRecipe::SpotWeld { .. }) {`],
  ["| ProcessMeasure::SpotWeld { pose, .. } => pose,\n        }\n    }\n\n    fn pose_of_mut", "| ProcessMeasure::SpotWeld { pose, .. } | ProcessMeasure::BlindRivet { pose, .. } => pose,\n        }\n    }\n\n    fn pose_of_mut"],
  ["| ProcessMeasure::SpotWeld { pose, .. } => pose,\n        }\n    }\n\n    pub use", "| ProcessMeasure::SpotWeld { pose, .. } | ProcessMeasure::BlindRivet { pose, .. } => pose,\n        }\n    }\n\n    pub use"],
]);
await edit("📌️panels/🛍️catalogue/🦀️.rs", [
  ["    let needs_position = needs_position || spot_weld;", `    let blind_rivet = matches!(&capability.recipe, MeasureRecipe::BlindRivet { .. });
    let paired = spot_weld || blind_rivet;
    let needs_position = needs_position || paired;`],
  ["assess(capability, if spot_weld { None } else { ctx })", "assess(capability, if paired { None } else { ctx })"],
  ["(!spot_weld && ctx.is_none())", "(!paired && ctx.is_none())"],
  ["    if spot_weld { summary = format!", "    if blind_rivet { summary = format!(\"{} · {summary}\", labels.requires_rivet_bores.as_str()); }\n    if spot_weld { summary = format!"],
  ["else if ctx.is_none() { labels.no_valid_stock.as_str().to_owned() }", "else if !paired && ctx.is_none() { labels.no_valid_stock.as_str().to_owned() }"],
]);
await edit("📌️panels/🗿️artifact/🦀️.rs", [
  ["            ProcessMeasure::SpotWeld { .. } => TreeMeasureKind::SpotWeld,", "            ProcessMeasure::SpotWeld { .. } => TreeMeasureKind::SpotWeld,\n            ProcessMeasure::BlindRivet { .. } => TreeMeasureKind::BlindRivet,"],
  ["        TreeMeasureKind::SpotWeld => \"combine\",", "        TreeMeasureKind::SpotWeld => \"combine\",\n        TreeMeasureKind::BlindRivet => \"wrench\","],
]);
await edit("📌️panels/👁️preview/🦀️.rs", [
  ["        ProcessMeasure::SpotWeld { electrode_radius,", `        ProcessMeasure::BlindRivet { shank_radius, body_length, min_grip, max_grip, .. } =>
            format!("Ø {} × {} mm · {}–{} mm", millimetres(shank_radius * 2.0), millimetres(*body_length), millimetres(*min_grip), millimetres(*max_grip)),
        ProcessMeasure::SpotWeld { electrode_radius,`],
]);
await edit("📌️panels/🔍️inspection/🦀️.rs", [
  ["        ProcessMeasure::SpotWeld { lower_input,", `        ProcessMeasure::BlindRivet { lower_input, shank_radius, body_length, mandrel_radius, min_grip, max_grip, .. } => {
            push_field(&mut fields, "process3d-play-inspector.step.rivet-lower", if labels.is_de() { "Unteres Blech" } else { "Lower sheet" }, lower_input);
            for (id, en, de, value) in [("shank-radius", "Shank radius", "Schaftradius", shank_radius),
                ("mandrel-radius", "Mandrel radius", "Dornradius", mandrel_radius),
                ("body-length", "Body length", "Nietlänge", body_length),
                ("minimum-grip", "Minimum grip", "Mindestklemmlänge", min_grip),
                ("maximum-grip", "Maximum grip", "Maximale Klemmlänge", max_grip)] {
                push_field(&mut fields, format!("process3d-play-inspector.step.rivet-{id}"), if labels.is_de() { de } else { en }, value);
            }
        }
        ProcessMeasure::SpotWeld { lower_input,`],
  ["| ProcessMeasure::SpotWeld { pose, .. } => pose.position,", "| ProcessMeasure::SpotWeld { pose, .. } | ProcessMeasure::BlindRivet { pose, .. } => pose.position,"],
]);
await edit("🎮️commands/🔎️inspector/🦀️.rs", [
  ["| ProcessMeasure::SpotWeld { .. }) { return None; }", "| ProcessMeasure::SpotWeld { .. } | ProcessMeasure::BlindRivet { .. }) { return None; }"],
  ["| ProcessMeasure::SpotWeld { .. } => return None,", "| ProcessMeasure::SpotWeld { .. } | ProcessMeasure::BlindRivet { .. } => return None,"],
  ["| ProcessMeasure::SpotWeld { .. } => None,", "| ProcessMeasure::SpotWeld { .. } | ProcessMeasure::BlindRivet { .. } => None,"],
]);
await edit("🗣️terminology/🦀️.rs", [
  ["        spot_weld: native_en", `        blind_rivet: native_en "Blind Rivet", native_de "Blindniet", reuse_en "Blind Rivet", reuse_de "Blindniet";
        requires_rivet_bores: native_en "Select two contacting sheets with aligned through-bores", native_de "Zwei anliegende Bleche mit fluchtenden Durchgangsbohrungen wählen", reuse_en "Select two contacting sheets with aligned through-bores", reuse_de "Zwei anliegende Bleche mit fluchtenden Durchgangsbohrungen wählen";
        spot_weld: native_en`],
  ["        semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure::SpotWeld { .. } => \"combine\",", "        semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure::SpotWeld { .. } => \"combine\",\n        semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure::BlindRivet { .. } => \"wrench\","],
  ["        semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure::SpotWeld { .. } => labels.spot_weld,", "        semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure::SpotWeld { .. } => labels.spot_weld,\n        semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure::BlindRivet { .. } => labels.blind_rivet,"],
]);
if (apply) {
  for (const [name, before] of edits) assert.equal(await readFile(name, "utf8"), before, name);
  for (const [name, before, after] of edits) {
    if (before === after) continue;
    assert.equal(await readFile(name, "utf8"), before, name);
    await writeFile(name, after);
  }
}
console.log((apply ? "Applied" : "Verified prospective") + " blind rivet selection, placement and nose preview");
