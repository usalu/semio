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
await edit("🎮️commands/🪜️step/🦀️.rs", [[
  "/// ➕️ The emit that inserts",
  `/// 🏗️ Introduces a separate rectangular blank without fusing it to the active member.
pub mod place_member {
    use super::*;
    use semio_s_artifact_process_process3d_inferences::validate_member_placement_at;
    use semio_s_artifact_process_process3d_model::snapshot::{process_working_scene_from_snapshot, Pose, StockMaterial};

    #[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "place-member")]
    pub struct PlaceMember { pub dimensions: [f64; 3], pub position: [f64; 3], pub material: StockMaterial }

    /// 📦️ Validates available space before committing an independent blank at the replay cursor.
    pub fn handle(payload: &PlaceMember, doc: &ArtifactView<'_, Process3dSnapshot>, cfg: &ConfigView<'_, Process3dConfig>, ctx: &mut semio_s_artifact_process_process3d_kit::Process3dDispatchCtx) -> Result<Emit<Process3dMutation, Process3dConfigMutation>, Fault> {
        let snapshot = doc.snapshot;
        let input = semio_s_artifact_process_process3d_kit::piece_actions::placement_input(snapshot, &ctx.interaction.ids);
        let [width, depth, height] = payload.dimensions;
        let measure = ProcessMeasure::PlaceMember {
            width, depth, height, material: payload.material, pose: Pose { position: payload.position, ..Pose::default() },
        };
        let step = ProcessStep { id: next_step_id(snapshot), label: ctx.labels().place_member.as_str().to_owned(),
            input, enabled: true, origin: None, measure };
        let index = insert_step_index(snapshot, &step, cfg.snapshot.resolved_up_to);
        validate_member_placement_at(&process_working_scene_from_snapshot(snapshot), index, &step.input, &step.measure)
            .map_err(|_| Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new("process3d.member.placement"), ctx.labels().member_placement_invalid.as_str().to_owned()))?;
        insert_step_emit(snapshot, cfg.snapshot, step)
    }
}

/// ➕️ The emit that inserts`,
]]);
await edit("🦀️.rs", [
  ["use step::{add_routed_pass, add_step, drop_step, move_step,", "use step::{add_routed_pass, add_step, drop_step, move_step, place_member,"],
  ['        "addRoutedPass" as "add-routed-pass" => add_routed_pass::AddRoutedPass,', '        "addRoutedPass" as "add-routed-pass" => add_routed_pass::AddRoutedPass,\n        "placeMember" as "place-member" => place_member::PlaceMember,'],
  ['            "addRoutedPass" => ToolExecutionContract::bounded_first_step(8_192, 64, 1, 16_384, 7_500),', '            "addRoutedPass" | "placeMember" => ToolExecutionContract::bounded_first_step(8_192, 64, 1, 16_384, 7_500),'],
  ['            .action_with(internal_action("placeCapability",', '            .mutation_command("placeMember", LocalizedLabel::native("Place Member", "Bauteil platzieren"), "document")\n            .action_with(internal_action("placeCapability",'],
  ['            .command_args("addRoutedPass", vec![', `            .command_args("placeMember", vec![
                ActionArgDef::vector("dimensions", LocalizedLabel::native("Width, Depth, Height", "Breite, Tiefe, Höhe"), 3).required(),
                ActionArgDef::vector("position", LocalizedLabel::native("Lower Corner Position", "Position der unteren Ecke"), 3).required(),
                ActionArgDef::select("material", LocalizedLabel::native("Material", "Werkstoff"), vec![
                    ActionArgOption::new("mildSteel", LocalizedLabel::native("Mild Steel", "Baustahl")),
                    ActionArgOption::new("timber", LocalizedLabel::native("Timber", "Holz")),
                    ActionArgOption::new("concrete", LocalizedLabel::native("Cured Concrete", "Erhärteter Beton")),
                    ActionArgOption::new("freshConcrete", LocalizedLabel::native("Fresh Concrete", "Frischbeton")),
                ]).required(),
            ])
            .command_args("addRoutedPass", vec![`],
  ['            .action_describe("addRoutedPass",', '            .action_describe("placeMember", LocalizedLabel::native("Places a separate rectangular member using its lower corner and dimensions in metres.", "Platziert ein eigenständiges quaderförmiges Bauteil über seine untere Ecke und Abmessungen in Metern."))\n            .action_describe("addRoutedPass",'],
]);
await edit("🧵️retained-commands/🦀️.rs", [
  ['    "addRoutedPass",', '    "addRoutedPass",\n    "placeMember",'],
  ['        semio_plugin::ArtifactToolPublicationContract { tool_id: "addRoutedPass", lanes: &[semio_plugin::ArtifactToolPublicationLane::Artifact, semio_plugin::ArtifactToolPublicationLane::Config] },', '        semio_plugin::ArtifactToolPublicationContract { tool_id: "addRoutedPass", lanes: &[semio_plugin::ArtifactToolPublicationLane::Artifact, semio_plugin::ArtifactToolPublicationLane::Config] },\n        semio_plugin::ArtifactToolPublicationContract { tool_id: "placeMember", lanes: &[semio_plugin::ArtifactToolPublicationLane::Artifact, semio_plugin::ArtifactToolPublicationLane::Config] },'],
]);
await edit("🪟️editor-impl/🦀️.rs", [[
  '            "addRoutedPass" => {',
  `            "placeMember" => {
                let dimensions = vec3_field("dimensions")
                    .filter(|value| value.iter().all(|dimension| dimension.is_finite() && *dimension > 0.0))
                    .ok_or_else(|| process3d_action_fault(action, "requires three positive finite dimensions"))?;
                let material_name = required_text(&["material"])?;
                let material = semio_s_artifact_process_process3d_model::snapshot::StockMaterial::from_key(&material_name)
                    .ok_or_else(|| process3d_action_fault(action, "requires a valid member material"))?;
                Ok(Process3dCommand::PlaceMember(place_member::PlaceMember { dimensions, position: position()?, material }))
            }
            "addRoutedPass" => {`,
]]);
await edit("🗣️terminology/🦀️.rs", [[
  '        route_invalid: native_en',
  '        member_placement_invalid: native_en "The blank must have positive dimensions and clear the occupied space.", native_de "Der Rohling braucht positive Abmessungen und freien Platz.", reuse_en "The blank must have positive dimensions and clear the occupied space.", reuse_de "Der Rohling braucht positive Abmessungen und freien Platz.";\n        route_invalid: native_en',
]]);
await edit("🧪️tests/🔬️unit/🧵️command-surface/🦀️.rs", [
  ['            "addRoutedPass" => "add-routed-pass",', '            "addRoutedPass" => "add-routed-pass",\n            "placeMember" => "place-member",'],
  ['        Process3dCommand::SetStock(set_stock::SetStock { kind: "cylinder".into(), material: None }),',
   '        Process3dCommand::SetStock(set_stock::SetStock { kind: "cylinder".into(), material: None }),\n        Process3dCommand::PlaceMember(place_member::PlaceMember { dimensions: [0.125, 0.125, 0.015625], position: [5.0, 0.0, 0.0], material: semio_s_artifact_process_process3d_model::snapshot::StockMaterial::MildSteel }),'],
  ['        ("addRoutedPass", serde_json::json!({"machineId":"cncRouter","capabilityId":"pocket","position":[0,0,0],"start":[0,0]})),',
   '        ("placeMember", serde_json::json!({"dimensions":[0.125,0.125,-0.01],"position":[5,0,0],"material":"mildSteel"})),\n        ("addRoutedPass", serde_json::json!({"machineId":"cncRouter","capabilityId":"pocket","position":[0,0,0],"start":[0,0]})),'],
]);
if (apply) {
  for (const [name, before] of edits) assert.equal(await readFile(name, "utf8"), before, name);
  for (const [name, before, after] of edits) {
    if (before === after) continue;
    assert.equal(await readFile(name, "utf8"), before, name);
    await writeFile(name, after);
  }
}
console.log((apply ? "Applied" : "Verified prospective") + " accessible Place Member command and transport");
