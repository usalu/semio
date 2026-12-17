import assert from "node:assert/strict";
import { Database } from "bun:sqlite";
import { buildPasteAnimatedPublication } from "./clipboard-animated-publication-candidate.ts";
import { repairClipboardConstruction } from "./clipboard-apng-construction-fix.ts";

const source = await buildPasteAnimatedPublication();
const generated = repairClipboardConstruction(source);
const paste = [...generated].find(([path]) => path.endsWith("📋️clipboard/📌️paste/🦀️.rs"))?.[1];
const layer = [...generated].find(([path]) => path.endsWith("🎞️reserved-import/🦀️.rs"))?.[1];
assert(paste && layer);
const beginning = paste.match(/if (.*?) \{\n            let bytes = size_of::<Option<ClipboardFaultStage>>/u)?.[1];
const waiting = paste.match(/(if !self\.animation_refusal_ready) \{ return Ok\(false\); \}/u)?.[1];
const faultGate = layer.match(/fn complete_layer_fault[^\n]*\n(.*?) \{/u)?.[1].trim();
const alreadyTaken = layer.match(/fn layer_completion_started[^\n]*\n([^\n]*)/u)?.[1].trim();
assert(beginning && waiting && faultGate && alreadyTaken);
assert(paste.includes("self.animation_refusal_ready = semio_framework_job::admit_original_construction_resumable("));
assert(layer.includes("self.fault_emission_ready = semio_framework_job::admit_original_construction_resumable("));

const rows = await Bun.file(new URL("./clipboard-apng-construction.fixture.json", import.meta.url)).json();
const dq = new Database(":memory:");
const oracle = dq.prepare(`select
  not $stageReady as constructStage,
  $stageReady as stageReady,
  not $completed and not $emissionReady as constructEmission,
  $completed or $emissionReady or $emissionOutput as faultTaken`);
const expression = (rust: string) => {
  const clean = rust.replace(/^if /u,"").replaceAll("self.emission.is_some()", "self.emissionPresent");
  assert.match(clean,/^[ !&|.a-z_]+$/iu);
  return new Function("self", "return Boolean(" + clean + ")") as (state: object) => boolean;
};
for (const row of rows) {
  const state = {
    animation_refusal_ready: row.stageReady,
    fault_emission_ready: row.emissionReady,
    emissionPresent: row.emissionOutput,
    completed: row.completed,
  };
  const actual = [expression(beginning)(state), !expression(waiting)(state), expression(faultGate)(state), expression(alreadyTaken)(state)];
  const reference = oracle.get({
    $stageReady: Number(row.stageReady),
    $emissionReady: Number(row.emissionReady),
    $emissionOutput: Number(row.emissionOutput),
    $completed: Number(row.completed),
  });
  assert(reference);
  assert.deepEqual(Object.values(reference).map(Boolean), row.expect, row.key);
  assert.deepEqual(actual, row.expect, row.key);
}
const oldStageGate = (r: typeof rows[number]) => !r.stageOutput || r.constructionBound;
const oldEmissionGate = (r: typeof rows[number]) => !r.completed && (!r.emissionOutput || r.constructionBound);
const oldWrong = rows.filter(r => oldStageGate(r) !== r.expect[0] || oldEmissionGate(r) !== r.expect[2]);
assert.deepEqual(oldWrong.map(r => r.key), [
  "settled-birth-retains-original-binding",
  "emission-born-awaits-source-settlement",
  "emission-settled-retains-original-binding",
  "emission-moved-to-live-completion",
  "completed-original",
]);
console.log("Clipboard construction settlement predicates and SQLite oracle passed", rows.length, "cases; V4 preimage diverges on", oldWrong.length);
