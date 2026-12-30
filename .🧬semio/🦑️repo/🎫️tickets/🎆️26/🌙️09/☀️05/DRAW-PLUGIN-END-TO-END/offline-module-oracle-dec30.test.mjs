import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import Ajv from "ajv";
import { validateOfflineModuleV1 } from "./offline-module-oracle-dec30.mjs";

const fixture = JSON.parse(await readFile(new URL("./offline-module-oracle-dec30.json", import.meta.url), "utf8"));
const representation = { type: "object", required: ["status", "bytes", "sha256", "mime"], properties: {
  status: { const: 200 }, mime: { type: "string", pattern: "^text/javascript(?:;|$)" },
}, anyOf: [fixture.entry, fixture.entry.content].map(({ bytes, sha256 }) => ({ properties: { bytes: { const: bytes }, sha256: { const: sha256 } } })) };
const thirdParty = new Ajv({ strict: false }).compile({ type: "object", required: ["controlled", "cache", "fetch", "import"], properties: {
  controlled: { const: true }, cache: representation, fetch: representation, import: { const: true },
} });
for (const row of fixture.cases) {
  const expected = thirdParty(row);
  assert.equal(expected, row.valid, row.id);
  assert.equal(validateOfflineModuleV1(fixture.entry, row), expected, row.id);
}
console.log(`Validated ${fixture.cases.length} offline module cases`);
