import { readFileSync } from "node:fs";
import assert from "node:assert/strict";
import Ajv from "ajv";

const fixture = JSON.parse(readFileSync("🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/🎞️media/📥️original-media/picker-terminal-replay.json", "utf8"));
const schema = { type: "object", additionalProperties: false, required: ["operation", "generation", "revisionByte", "incarnation", "representationId", "cases"], properties: { operation: { type: "integer", minimum: 1 }, generation: { type: "integer", minimum: 0 }, revisionByte: { type: "integer", minimum: 0, maximum: 255 }, incarnation: { type: "integer", minimum: 0 }, representationId: { type: "string", minLength: 1, maxLength: 64, pattern: "^[ -~]+$" }, cases: { type: "array", minItems: 3, items: { type: "object", additionalProperties: false, required: ["result", "terminal", "replay", "commit", "replacement"], properties: { result: { enum: ["published", "published-unavailable", "refused"] }, terminal: { enum: ["accepted", "refused"] }, replay: { enum: ["accepted", "refused"] }, commit: { type: "boolean" }, replacement: { type: "boolean" } } } } } };
const validate = new Ajv({ allErrors: true }).compile(schema);
assert.equal(validate(fixture), true, JSON.stringify(validate.errors));
const bytes = Buffer.from(fixture.representationId, "ascii");
assert.equal(bytes.toString("ascii"), fixture.representationId);
assert.ok(bytes.length > 0 && bytes.length <= 64);
for (const row of fixture.cases) {
  assert.equal(row.replay, row.terminal);
  assert.equal(row.commit, row.terminal === "accepted");
  assert.equal(row.replacement, row.result === "published");
  if (!row.commit) assert.equal(row.replacement, false);
}
console.log(`validated ${fixture.cases.length} neutral terminal cases and ${bytes.length}-byte representation`);
