import assert from "node:assert/strict";
import { readFileSync, mkdirSync, linkSync, unlinkSync } from "node:fs";
import { createRequire } from "node:module";
import { basename, join } from "node:path";
import { createHash } from "node:crypto";

const generated = join(import.meta.dirname, "🗑️generated");
const require = createRequire(import.meta.url);
const { IfcAPI } = require(join(generated, "web-ifc-proof", "web-ifc-api-node.js"));
const api = new IfcAPI();
await api.Init();
const [wall, earlier4, earlier2, downloads] = process.argv.slice(2);
assert.ok(wall && earlier4 && earlier2 && downloads);
const cases = [
  { path: wall, id: 8, original: "Demo Project", edited: "Recovered second IFC name" },
  { path: earlier4, id: 30, original: "NOTDEFINED", edited: "Recovery IFC4 Latest" },
  { path: earlier2, id: 13, original: "ifc silly sample scene - project", edited: "Rückgewinnung O'Brien 東京" },
];
function quoted(value) {
  return "'" + [...value].map(character => {
    const code = character.codePointAt(0);
    if (character === "'") return "''";
    if (code < 128) return character;
    assert.ok(code <= 65535);
    return "\\X2\\" + code.toString(16).toUpperCase().padStart(4, "0") + "\\X0\\";
  }).join("") + "'";
}
const verified = [];
for (const test of cases) {
  const name = basename(test.path);
  const original = readFileSync(test.path, "utf8");
  const token = quoted(test.original);
  assert.equal(original.split(token).length, 2);
  const from = join(downloads, name);
  const bytes = readFileSync(from);
  assert.deepEqual(bytes, Buffer.from(original.replace(token, () => quoted(test.edited))));
  const source = api.OpenModel(Buffer.from(original));
  const recovered = api.OpenModel(bytes);
  const ifcRecords = api.GetAllLines(source).size();
  try {
    assert.equal(api.GetAllLines(recovered).size(), ifcRecords);
    assert.equal(api.GetLine(source, test.id).Name.value, test.original);
    assert.equal(api.GetLine(recovered, test.id).Name.value, test.edited);
  } finally { api.CloseModel(source); api.CloseModel(recovered); }
  verified.push({ name, from, ifcRecords, sha256: createHash("sha256").update(bytes).digest("hex") });
}
const directory = join(generated, "ifc-recovery-browser-exports");
mkdirSync(directory);
for (const { name, from, ...proof } of verified) {
  linkSync(from, join(directory, name));
  unlinkSync(from);
  console.log(JSON.stringify({ name, ...proof }));
}
