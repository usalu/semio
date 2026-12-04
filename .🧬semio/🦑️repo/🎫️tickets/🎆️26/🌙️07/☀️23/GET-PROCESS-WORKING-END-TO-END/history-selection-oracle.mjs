import assert from "node:assert/strict";
import { readFileSync, readdirSync } from "node:fs";
import { join } from "node:path";
import Ajv from "ajv";

const base = "✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any";
const rows = JSON.parse(readFileSync(join(base, "✏️editor/🧪️tests/🧫️fixtures/history-selection.json"), "utf8"));
const validate = new Ajv().compile({ type: "array", minItems: 9, items: { type: "object", additionalProperties: false, required: ["kinds", "row", "expected"], properties: { kinds: { type: "array", items: { enum: ["step", "machine", "capability"] } }, row: { type: "string" }, expected: { type: ["string", "null"] } } } });
assert.ok(validate(rows), JSON.stringify(validate.errors));
const wrong = structuredClone(rows); wrong[0].kinds = ["unknown"];
assert.equal(validate(wrong), false);
for (const { kinds, row, expected } of rows) {
  const resolved = kinds.includes("step") && ["step-1", "machine:step-2"].includes(row) ? row : kinds.includes("machine") && row === "machine:saw" ? "saw" : null;
  assert.equal(resolved, expected);
}
const refs = [];
function walk(value) {
  if (!value || typeof value !== "object") return;
  if (value.widget === "reference") refs.push(value.ref);
  for (const child of Object.values(value)) walk(child);
}
for (const dir of readdirSync(join(base, "🧬️schema/🧬️mutations"), { withFileTypes: true })) {
  if (!dir.isDirectory()) continue;
  const path = join(base, "🧬️schema/🧬️mutations", dir.name, "🧬️schema/🔣️.json");
  try { walk(JSON.parse(readFileSync(path, "utf8"))); } catch (error) { if (error.code !== "ENOENT") throw error; }
}
assert.equal(refs.filter(ref => ["step", "machine"].includes(ref.kind)).length, 12);
assert.ok(refs.filter(ref => ["step", "machine"].includes(ref.kind)).every(ref => ref.domain === "geometry"));
const capabilityRefs = refs.filter(ref => ref.kind === "capability");
assert.equal(capabilityRefs.length, 2);
assert.ok(capabilityRefs.every(ref => ref.domain === "geometry"));
const cases = JSON.parse(readFileSync("✏️s/🔌️plugins/🏭️process/🧪️tests/👥️two-human/capability-selection.json", "utf8")).cases;
assert.equal(cases.length, 3);
for (const { id, machine, capability } of cases) {
  const match = /^capability:(\d+):/.exec(id);
  assert.ok(match, id);
  const payload = new TextEncoder().encode(id.slice(match[0].length));
  const boundary = Number(match[1]);
  const decoder = new TextDecoder("utf-8", { fatal: true });
  assert.equal(decoder.decode(payload.subarray(0, boundary)), machine);
  assert.equal(decoder.decode(payload.subarray(boundary)), capability);
}
console.log(rows.length, "selection cases,", refs.length, "widgets,", cases.length, "qualified capability identities");
