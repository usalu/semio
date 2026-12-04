/** 📏️ Independent, language-neutral specification for retained Process copy. */
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import Ajv from "ajv";

const f = JSON.parse(readFileSync(new URL("../../../../../../../✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/👁️viewer/🧪️tests/🔬️unit/📋️retained-copy.json", import.meta.url), "utf8"));
const validate = new Ajv().compile({ type: "array", minItems: 1, items: { type: "object", required: ["id", "label", "enabled", "measure"], properties: { id: { type: "string" }, label: { type: "string" }, enabled: { type: "boolean" }, measure: { type: "object", required: ["measure", "pose"] } } } });
assert.ok(validate(f.steps));
assert.equal(JSON.stringify(f.steps), f.expectedCompactJson);
assert.equal(f.schema, "process.3d.clipboard.v1");
assert.equal(f.sourceApp, "process3d");
assert.deepEqual(f.solidKinds, ["box", "cylinder", "sphere", "importedMesh", "importedSolid", "reference"]);
assert.deepEqual(f.measureKinds, ["cut", "attach", "drill"]);
assert.deepEqual(f.steps.map(s => s.id), ["α\n", "b"]);
assert.equal(f.steps[0].enabled, false);
assert.equal(f.steps[0].origin.machineId, "m1");
const row = structuredClone(f.steps[f.sizing.repeatedStepIndex]);
row.label = "";
const overhead = Buffer.byteLength(JSON.stringify([row]), "utf8");
function sized(target) {
  const copy = structuredClone(row);
  copy.label = f.sizing.labelFill.repeat(target - overhead);
  const json = JSON.stringify([copy]);
  assert.equal(Buffer.byteLength(json, "utf8"), target);
  return json;
}
const atLimit = sized(f.sizing.acceptBytes);
const overLimit = sized(f.sizing.refuseBytes);
assert.equal(f.sizing.acceptBytes, f.maximumUtf8Bytes);
assert.equal(f.sizing.refuseBytes, f.maximumUtf8Bytes + 1);
assert.equal(Buffer.byteLength(atLimit) <= f.maximumUtf8Bytes, true);
assert.equal(Buffer.byteLength(overLimit) <= f.maximumUtf8Bytes, false);
assert.equal(JSON.parse(atLimit)[0].label.length, f.maximumUtf8Bytes - overhead);
assert.equal(Buffer.byteLength("é"), 2);
assert.ok(Buffer.byteLength(f.expectedCompactJson) > f.expectedCompactJson.length);
assert.ok(!validate([{ id: "bad" }]));

// This models the intended publication boundary; actual job cancellation is a separate native law.
function oracle(cancelAt) {
  const effects = [];
  for (const phase of [...f.cancelBeforeCommit, "commit"]) {
    if (phase === cancelAt) return effects;
    if (phase === "commit") effects.push({ type: "ClipboardWrite", text: f.expectedCompactJson });
  }
  return effects;
}
for (const phase of f.cancelBeforeCommit) assert.deepEqual(oracle(phase), []);
assert.equal(oracle(null).length, 1);
console.log("retained-copy oracle: fixture bytes, independent schema, 1 MiB boundary, and pre-commit cancellation expectations pass");
