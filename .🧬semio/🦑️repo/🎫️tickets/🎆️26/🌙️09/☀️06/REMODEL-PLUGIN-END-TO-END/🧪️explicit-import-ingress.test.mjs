/** 🧪️ Proposed import decisions; no production implementation is exercised. */
import { createHash } from "node:crypto";
import { readFileSync } from "node:fs";
import assert from "node:assert/strict";
import Ajv from "ajv";

const schema = JSON.parse(readFileSync(new URL("./🧫️explicit-import-ingress.schema.json", import.meta.url)));
const fixture = JSON.parse(readFileSync(new URL("./🧫️explicit-import-ingress.json", import.meta.url)));
const validate = new Ajv({ allErrors: true }).compile(schema);
assert.ok(validate(fixture), JSON.stringify(validate.errors));

function decide(input) {
  if (input.memberCount !== 0) return { outcome: "recursive-fallback" };
  const selected = Buffer.from(input.selectedHex, "hex");
  if (selected.length !== input.sealLength || createHash("sha256").update(selected).digest("hex") !== input.sealSha256) return { outcome: "seal-refused" };
  let frontier = 0;
  for (const page of input.pages) {
    const bytes = Buffer.from(page.hex, "hex");
    if (page.offset !== frontier || bytes.length === 0 || !bytes.equals(selected.subarray(frontier, frontier + bytes.length))) return { outcome: "page-refused" };
    frontier += bytes.length;
  }
  if (frontier !== selected.length) return { outcome: "page-refused" };
  if (input.nativeSchema !== input.appSchema) return { outcome: "schema-refused" };
  if (input.pickerSource !== input.admittedSource || input.pickerOperation !== input.operation) return { outcome: "source-refused" };
  if (input.capturedRevision !== input.currentRevision || input.admittedWitness.some((value, index) => value !== input.currentWitness[index])) return { outcome: "stale-target" };
  if (input.cancel === "before-publish") return { outcome: "cancel-before-publish" };
  if (input.instance !== input.terminalInstance || input.operation !== input.terminalOperation) return { outcome: input.cancel === "after-publish" ? "cancel-pending" : "terminal-pending" };
  if (input.terminal === "refused") return { outcome: "terminal-refused" };
  if (input.terminal === "pending") return { outcome: input.cancel === "after-publish" ? "cancel-pending" : "terminal-pending" };
  return { outcome: "completed", document: input.nativeDocument };
}

assert.equal(new Set(fixture.cases.map(row => row.name)).size, fixture.cases.length);
for (const row of fixture.cases) {
  const input = { ...fixture.base, ...row.change };
  const result = decide(input);
  assert.equal(result.outcome, row.expected, row.name);
  assert.equal(result.document, row.expected === "completed" ? input.nativeDocument : undefined, row.name);
}
console.log(`schema and ${fixture.cases.length} proposed import decisions passed`);
