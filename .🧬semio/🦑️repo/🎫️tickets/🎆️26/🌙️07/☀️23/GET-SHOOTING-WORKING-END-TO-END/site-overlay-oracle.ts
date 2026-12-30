import Ajv from "ajv";
import { strict as assert } from "node:assert";
import { createHash } from "node:crypto";
import { readFileSync } from "node:fs";
import { homedir } from "node:os";
import { join } from "node:path";
const manifest = JSON.parse(readFileSync(join(import.meta.dir, "🗑️generated/renderer-overlay.json"), "utf8"));
const schema = { type: "object", additionalProperties: false, required: ["version", "patches"], properties: { version: { const: 2 }, patches: { type: "array", minItems: 2, items: { type: "object", additionalProperties: false, required: ["path", "baseSha256", "resultSha256", "replacements"], properties: { path: { type: "string", minLength: 1 }, baseSha256: { type: "string", pattern: "^[a-f0-9]{64}$" }, resultSha256: { type: "string", pattern: "^[a-f0-9]{64}$" }, replacements: { type: "array", minItems: 1, items: { type: "object", additionalProperties: false, required: ["before", "after"], properties: { before: { type: "string", minLength: 1 }, after: { type: "string" } } } } } } } } };
assert(new Ajv().validate(schema, manifest));
const hash = (s: string) => createHash("sha256").update(s).digest("hex");
const names = new Set<string>();
for (const row of manifest.patches) {
  assert(!names.has(row.path)); names.add(row.path);
  let source = readFileSync(join(homedir(), ".l/3f08/c/fc995e2cba31", row.path), "utf8");
  assert.equal(hash(source), row.baseSha256);
  for (const change of row.replacements) {
    assert.equal(source.split(change.before).length, 2);
    source = source.replace(change.before, () => change.after);
  }
  assert.equal(hash(source), row.resultSha256);
}
assert.equal(names.size, 5);
console.log("Ajv and independent JavaScript replay verified five overlay targets");
