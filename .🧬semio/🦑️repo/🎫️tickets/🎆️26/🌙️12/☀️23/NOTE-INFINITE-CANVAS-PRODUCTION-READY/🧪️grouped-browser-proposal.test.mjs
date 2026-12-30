import { test } from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import Ajv from "ajv";
const load = path => JSON.parse(readFileSync(new URL(path, import.meta.url), "utf8"));
const schema = load("./🧬️grouped-browser-proposal.schema.json");
const fixture = load("../../../../../../../🧰️framework/🛍️products/💻️os/🧪️tests/👥️grouped-plugin-module/🔣️.json");
const valid = new Ajv({ strict: false }).compile(schema);
function bind(entry, manifest) {
  if (!valid(entry) || !valid(manifest)) return false;
  if (entry.pluginId !== manifest.pluginId || entry.packageId !== manifest.packageId || entry.version !== manifest.version || entry.entry !== manifest.entry || entry.descriptorByteSha256 !== manifest.descriptorSha256 || entry.group.sourceCutDigest !== manifest.sourceCutDigest || entry.group.defaultComponent !== manifest.defaultComponent || JSON.stringify(entry.group.factories) !== JSON.stringify(manifest.factories)) return false;
  if (new Set(manifest.factories.map(f => f.component)).size !== manifest.factories.length || !manifest.factories.some(f => f.component === manifest.defaultComponent)) return false;
  const files = new Map(manifest.files.map(f => [f.path, f]));
  if (files.size !== manifest.files.length || files.get(manifest.moduleDirectory + "/🛂️.descriptor.semio")?.sha256 !== manifest.descriptorSha256 || !files.has(manifest.entry)) return false;
  return manifest.factories.every(f => { const base = manifest.moduleDirectory + "/" + f.package.replaceAll("-", "_"); return files.get(base + ".component.json")?.sha256 === f.receiptSha256 && files.get(base + ".sources.json")?.sha256 === f.sourcesSha256 && files.get(base + ".transpile.json")?.sha256 === f.transpileSha256 && f.cores.every(c => files.has(c)); });
}
test("grouped selected identity, roster and files are bound", () => {
  assert.ok(bind(fixture.entry, fixture.manifest));
  for (const change of [m => m.sourceCutDigest = "0".repeat(64), m => m.descriptorSha256 = "0".repeat(64), m => m.factories[0].receiptSha256 = "0".repeat(64), m => m.extra = true, m => m.files.splice(1, 1), m => m.factories[1].component = m.factories[0].component]) { const m = structuredClone(fixture.manifest); change(m); assert.equal(bind(fixture.entry, m), false); }
  const mixed = structuredClone(fixture.entry); mixed.componentSha256 = "a".repeat(64); assert.equal(bind(mixed, fixture.manifest), false);
});
