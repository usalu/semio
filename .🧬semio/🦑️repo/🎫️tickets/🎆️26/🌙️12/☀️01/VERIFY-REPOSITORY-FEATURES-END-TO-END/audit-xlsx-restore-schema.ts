/** 🧪 Validate both anchor alternatives and transport refusal cases with Ajv. */

import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { join } from "node:path";
import Ajv from "ajv";

const root = "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts";
const mutation = join(root, "📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧬️schema/🧬️mutations");
const paths = [
  join(root, "📰️xml/🏅️standards/🔖️1.0/🪆️subsets/🧱️base/🧬️schema/📸️snapshot/🔣️.json"),
  join(mutation, "🧭️cell-address/🔣️.json"),
  join(mutation, "🧭️cell-vacancy-address/🔣️.json"),
  join(mutation, "✍️set-cell/🧬️schema/🔣️.json"),
];
const ajv = new Ajv({ strict: false, validateFormats: false });
for (const path of paths) ajv.addSchema(await Bun.file(path).json());
const schema = await Bun.file(join(mutation, "🔁️restore-shared-formula/🧬️schema/🔣️.json")).json();
const validate = ajv.compile(schema);
const namespaceUri = "http://schemas.openxmlformats.org/spreadsheetml/2006/main";
const address = { partPath: "xl/worksheets/sheet1.xml", nodePath: [0, 0, 0], namespaceUri, localName: "c", revision: "1234567890abcdef" };
const worksheet = { ...address, localName: "sheetData", nodePath: [0] };
const value = { kind: "number", value: 1 };
const node = { kind: "element", name: "c", attrs: [], children: [] };
const setAnchor = { address, value, node };
const insertAnchor = { address: { worksheet, row: 1, column: 0 }, value, node };
const follower = { address: { ...address, nodePath: [0, 0, 1] }, value, node };
const member = { row: 1, column: 1 };
const payload = { mutation: "restoreSharedFormula", followers: [follower], members: [member] };

for (const anchor of [{ setAnchor }, { insertAnchor }]) {
  assert.ok(validate({ ...payload, ...anchor }), JSON.stringify(validate.errors));
}
for (const invalid of [
  payload,
  { ...payload, setAnchor, insertAnchor },
  { ...payload, setAnchor: { address, value } },
  { ...payload, setAnchor, followers: [] },
  { ...payload, setAnchor, followers: [{ address: follower.address, value }] },
  { ...payload, setAnchor, members: [] },
  { ...payload, setAnchor, members: [member, member] },
  { ...payload, setAnchor, members: [{ ...member, column: 16384 }] },
]) {
  assert.equal(validate(invalid), false, JSON.stringify(invalid));
}
console.log("Restore schema accepted both anchors and rejected eight malformed payloads");

const evidenceRoot = join(root, "📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🔮️oracles");
const catalog = await Bun.file(join(evidenceRoot, "🔣️.json")).json();
const registrySchema = await Bun.file("🧰️framework/🔨️modules/🧪️test/🧬️schema/🔣️.json").json();
const validateEvidence = ajv.compile({ $defs: registrySchema.$defs, ...registrySchema.$defs.TestEvidence });
const entries = catalog.testEvidence.filter((entry: { mutation: string }) => entry.mutation === "restore-shared-formula");
assert.deepEqual(entries.map((entry: { outcome: string }) => entry.outcome).sort(), ["applied", "rejected"]);
for (const entry of entries) {
  assert.ok(validateEvidence(entry), JSON.stringify(validateEvidence.errors));
  for (const file of entry.files) {
    const bytes = await Bun.file(join(evidenceRoot, file.path)).arrayBuffer();
    assert.equal(bytes.byteLength, file.bytes);
    assert.equal("sha256:" + createHash("sha256").update(new Uint8Array(bytes)).digest("hex"), file.sha256);
  }
}
console.log("Restoration evidence conforms to the catalog schema and all fixture digests match");
