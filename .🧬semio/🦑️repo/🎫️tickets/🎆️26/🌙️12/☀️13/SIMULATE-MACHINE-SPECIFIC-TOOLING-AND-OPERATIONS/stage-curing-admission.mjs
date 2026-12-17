import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { readFileSync, writeFileSync } from "node:fs";
import { createRequire } from "node:module";

const diff = createRequire(import.meta.url)("diff");
const here = new URL("./", import.meta.url);
const sections = diff.parsePatch(readFileSync(new URL("wet-cure-combined.patch", here), "utf8"));
const originals = new Map(), updated = new Map();
for (const section of sections) {
  const path = section.oldFileName.slice(2), original = readFileSync(path, "utf8");
  const next = diff.applyPatch(original, section);
  assert.notEqual(next, false, path);
  originals.set(path, original); updated.set(path, next);
}
function edit(fragment, old, replacement) {
  const matches = [...updated.keys()].filter((path) => path.endsWith(fragment));
  assert.equal(matches.length, 1, fragment);
  const path = matches[0], value = updated.get(path);
  assert.equal(value.split(old).length, 2, fragment);
  updated.set(path, value.replace(old, replacement));
}
const helper = `/// 📐️ Conservatively requires the aligned blanket to cover the authored stock footprint.\npub fn wet_cure_covers_stock(stock: &semio_s_artifact_process_process3d_model::snapshot::Stock, measure: &ProcessMeasure) -> bool {\n    let ProcessMeasure::WetCure { blanket_width, blanket_depth, pose, .. } = measure else { return true; };\n    let Some(extent) = stock_extent(&stock.solid) else { return false; };\n    stock.pose.angle == 0.0 && pose.angle == 0.0 && crate::curing::covers_aligned_footprint(\n        [stock.pose.position[0], stock.pose.position[1]], [extent[0], extent[1]],\n        [pose.position[0], pose.position[1]], [*blanket_width, *blanket_depth],\n    )\n}\n\n`;
edit("🧬️schema/💡️inferences/🦀️.rs", "/// 📐️ Returns local stock dimensions for capability checks.", helper + "/// 📐️ Returns local stock dimensions for capability checks.");
const assessment = "    Some(PlacementAssessment { machine_id: machine.id.clone(), preview: assess(capability, Some(&stock)), capability: capability.clone(), measure })";
const replacement = `    let mut preview = assess(capability, Some(&stock));\n    if !semio_s_artifact_process_process3d_inferences::wet_cure_covers_stock(&snapshot.stock_payload, &measure) {\n        use semio_s_artifact_process_process3d_model::snapshot::{CatalogText, Comparison, ParameterUnit, RuleSeverity};\n        preview.state = PreviewState::Blocked;\n        preview.outcomes.push(semio_s_artifact_process_process3d_inferences::RuleOutcome { rule_id: "wet-cure-coverage".into(), severity: RuleSeverity::Error, passed: false, has_comparison: false, actual: 0.0, required: 0.0, comparison: Comparison::AtLeast, unit: ParameterUnit::Length, message: CatalogText::new("The blanket must cover aligned concrete stock.", "Die Matte muss den ausgerichteten Beton vollständig abdecken.") });\n    }\n    Some(PlacementAssessment { machine_id: machine.id.clone(), preview, capability: capability.clone(), measure })`;
edit("👆️placement/🦀️.rs", assessment, replacement);
const commit = "        let origin = StepOrigin { machine_id: machine.id, capability_id: capability.id.clone() };\n        let step = ProcessStep { id: next_step_id(fixture), label: capability.label.resolve(locale).to_owned(), input, enabled: true, origin: Some(origin), measure: measure_for_capability(&capability, payload.position) };";
const guarded = `        let measure = measure_for_capability(&capability, payload.position);\n        if !semio_s_artifact_process_process3d_inferences::wet_cure_covers_stock(&fixture.stock_payload, &measure) {\n            let message = semio_s_artifact_process_process3d_model::snapshot::CatalogText::new("The blanket must cover aligned concrete stock.", "Die Matte muss den ausgerichteten Beton vollständig abdecken.");\n            return Err(Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new("process3d.capability.coverage"), message.resolve(locale).to_owned()));\n        }\n        let origin = StepOrigin { machine_id: machine.id, capability_id: capability.id.clone() };\n        let step = ProcessStep { id: next_step_id(fixture), label: capability.label.resolve(locale).to_owned(), input, enabled: true, origin: Some(origin), measure };`;
edit("🎮️commands/🪜️step/🦀️.rs", commit, guarded);
let patch = "";
for (const [path, original] of originals) patch += diff.createTwoFilesPatch(`a/${path}`, `b/${path}`, original, updated.get(path), "", "");
const sha256 = (s) => createHash("sha256").update(s).digest("hex");
const anchors = { patchSha256: sha256(patch), sources: [...originals].map(([path, value]) => ({ path, sha256: sha256(value) })) };
writeFileSync(new URL("wet-cure-combined.patch", here), patch);
writeFileSync(new URL("wet-cure-combined-anchors.json", here), JSON.stringify(anchors, null, 2) + "\n");
console.log(`Added coverage admission across ${anchors.sources.length} sources`);
