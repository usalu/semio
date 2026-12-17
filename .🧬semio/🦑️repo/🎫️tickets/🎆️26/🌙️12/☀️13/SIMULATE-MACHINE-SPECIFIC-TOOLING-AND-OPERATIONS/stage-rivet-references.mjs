import assert from "node:assert/strict";
import { readFile, writeFile } from "node:fs/promises";
const root = "✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/";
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
await edit("🧬️schema/🧬️mutations/🦀️.rs", [
  [`    let after_lower = match &step.measure {
        semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure::SpotWeld { lower_input, .. } => semio_s_artifact_process_process3d_model::snapshot::piece_producer(lower_input).and_then(|(producer, _)| snapshot.step_payloads.iter().position(|other| other.id == producer)).map_or(0, |position| position + 1),
        _ => 0,
    };`, `    let after_lower = step.measure.lower_input().and_then(semio_s_artifact_process_process3d_model::snapshot::piece_producer)
        .and_then(|(producer, _)| snapshot.step_payloads.iter().position(|other| other.id == producer))
        .map_or(0, |position| position + 1);`],
]);
await edit("🧬️schema/🧬️mutations/🪜️steps/🦀️.rs", [
  ["use semio_s_artifact_process_process3d_model::snapshot::{piece_producer, ProcessMeasure, ProcessStep};", "use semio_s_artifact_process_process3d_model::snapshot::{piece_producer, ProcessStep};"],
  ["use semio_s_artifact_process_process3d_model::snapshot::{piece_id, Pose};", "use semio_s_artifact_process_process3d_model::snapshot::{piece_id, Pose, ProcessMeasure};"],
  ["Validates non-consuming weld references", "Validates non-consuming member references"],
  ["if let ProcessMeasure::SpotWeld { lower_input, .. } = &step.measure {\n            if lower_input == &step.input", "if let Some(lower_input) = step.measure.lower_input() {\n            if lower_input == step.input.as_str()"],
  ["consumed.get(lower_input.as_str())", "consumed.get(lower_input)"],
]);
await edit("✏️editor/🧰️kit/🌳️piece-actions/🦀️.rs", [
  ["piece_producer, Process3dSnapshot, ProcessMeasure, ProcessStep", "piece_producer, Process3dSnapshot, ProcessStep"],
  ["piece_producer(&step.input).is_some_and(|(producer, _)| producer == step_id) || matches!(&step.measure, ProcessMeasure::SpotWeld { lower_input, .. } if piece_producer(lower_input).is_some_and(|(producer, _)| producer == step_id))", "std::iter::once(step.input.as_str()).chain(step.measure.lower_input()).filter_map(piece_producer).any(|(producer, _)| producer == step_id)"],
  ["!matches!(&child.measure, ProcessMeasure::SpotWeld { lower_input, .. } if piece_producer(lower_input).is_some_and(|(producer, _)| producer == step.id))", "!child.measure.lower_input().and_then(piece_producer).is_some_and(|(producer, _)| producer == step.id)"],
]);
await edit("✏️editor/🎮️commands/🪜️step/🦀️.rs", [
  [`            let lower = match &step.measure {
                ProcessMeasure::SpotWeld { lower_input, .. } => Some(lower_input.as_str()),
                _ => None,
            };
            let depends = std::iter::once(step.input.as_str()).chain(lower)`, "            let depends = std::iter::once(step.input.as_str()).chain(step.measure.lower_input())"],
  [`        let lower_remapped: Vec<Option<String>> = copied.iter().map(|step| match &step.measure {
            ProcessMeasure::SpotWeld { lower_input, .. } => Some(piece_producer(lower_input).and_then(|(producer, index)| copied.iter().position(|other| other.id == producer).map(|position| piece_id(&fresh_ids[position], index))).unwrap_or_else(|| lower_input.clone())),
            _ => None,
        }).collect();`, `        let lower_remapped: Vec<Option<String>> = copied.iter().map(|step| step.measure.lower_input().map(|input| {
            piece_producer(input).and_then(|(producer, index)| {
                let position = copied.iter().position(|other| other.id == producer)?;
                Some(piece_id(&fresh_ids[position], index))
            }).unwrap_or_else(|| input.to_owned())
        })).collect();`],
  ["let has_weld = copied.iter().any(|step| matches!(&step.measure, ProcessMeasure::SpotWeld { .. }));", "let has_joint = copied.iter().any(|step| step.measure.lower_input().is_some());"],
  ["if has_weld && placement.position.is_some()", "if has_joint && placement.position.is_some()"],
  ["_ if has_weld =>", "_ if has_joint =>"],
  ["if has_weld || placement.position.is_some()", "if has_joint || placement.position.is_some()"],
  ["if let ProcessMeasure::SpotWeld { lower_input, .. } = &mut step.measure {\n                *lower_input = lower_remapped[offset].clone().unwrap();", "if let (Some(lower_input), Some(target)) = (step.measure.lower_input_mut(), lower_remapped[offset].as_ref()) {\n                lower_input.clone_from(target);"],
]);
if (apply) {
  for (const [name, before] of edits) assert.equal(await readFile(name, "utf8"), before, name);
  for (const [name, before, after] of edits) {
    if (before === after) continue;
    assert.equal(await readFile(name, "utf8"), before, name);
    await writeFile(name, after);
  }
}
console.log((apply ? "Applied" : "Verified prospective") + " joint input ordering, deletion and clipboard references");
