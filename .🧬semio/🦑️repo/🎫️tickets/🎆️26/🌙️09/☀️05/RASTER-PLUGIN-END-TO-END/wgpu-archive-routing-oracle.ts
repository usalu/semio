import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import Ajv from "ajv";
import { performShellOwnedTransferV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/📨️program-invocation/🟦️.ts";

const path = "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/📂️doc-open/🔖️identity-and-types/📋archive-transfer.json";
const fixture = JSON.parse(await readFile(path, "utf8"));
const valid = new Ajv().compile({ type: "object", required: ["cases"], additionalProperties: false, properties: { cases: { type: "array", minItems: 1, items: { type: "object", required: ["command", "owner", "operation"], additionalProperties: false, properties: { command: {type: "string"}, owner: {enum: ["shell", "program"]}, operation: {enum: ["export", "import", null]} } } } } });
assert(valid(fixture), JSON.stringify(valid.errors));
for (const row of fixture.cases) {
  const calls: string[] = [];
  const transfer = { exportDocumentArchive: () => calls.push("export"), importDocumentArchive: () => calls.push("import"), openNaturalFile: () => calls.push("open"), saveNaturalFile: () => calls.push("save") };
  assert.equal(performShellOwnedTransferV1(row.command, transfer), row.owner === "shell");
  assert.deepEqual(calls, row.operation === null ? [] : [row.operation]);
}
console.log(`React archive routing oracle: ${fixture.cases.length} cases passed`);

const readbackPath = path.replace("📋archive-transfer.json", "📋archive-readback.json");
const readback = JSON.parse(await readFile(readbackPath, "utf8"));
const byteList = { type: "array", items: {type: "integer", minimum: 0, maximum: 255} };
const validReadback = new Ajv().compile({ type: "object", required: ["cases"], additionalProperties: false, properties: { cases: { type: "array", minItems: 1, items: {type: "object", required: ["expected", "existing", "accepted"], additionalProperties: false, properties: {expected: byteList, existing: {anyOf: [byteList, {type: "null"}]}, accepted: {type: "boolean"}}} } } });
assert(validReadback(readback), JSON.stringify(validReadback.errors));
for (const row of readback.cases) assert.equal(row.existing === null || Buffer.from(row.expected).equals(Buffer.from(row.existing)), row.accepted);
console.log(`Node archive byte oracle: ${readback.cases.length} cases passed`);
