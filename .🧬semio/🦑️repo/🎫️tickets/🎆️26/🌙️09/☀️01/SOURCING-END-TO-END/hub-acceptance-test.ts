import { strict as assert } from "node:assert";
import { createHash } from "node:crypto";
import { readFile } from "node:fs/promises";
import { verifyEvidence } from "./hub-acceptance.ts";

const fixture = JSON.parse(await readFile("🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📇️registry/🌎️hub-source/🧪️tests/🧫️fixtures/🔍️resolution/🔣️.json", "utf8"));
const ids = ["gis", "sourcing", "sourcing-module-beams", "sourcing-module-slabs", "sourcing-module-windows", "space", "stdio", "stdio-text"];
const generationId = "a".repeat(64), profileId = "fixture";
const rows: any[] = [], packages: any[] = [], producers: any[] = [], files = new Map<string, Uint8Array>();
const sha = (b: Uint8Array) => createHash("sha256").update(b).digest("hex");
for (const id of ids) {
  const entry = structuredClone(fixture.bundle.entry), manifest = JSON.parse(fixture.bundle.manifestUtf8);
  entry.pluginId = manifest.pluginId = id; entry.packageId = manifest.packageId = "semio:" + id;
  entry.extendsPluginId = id.startsWith("sourcing-module-") ? "sourcing" : null;
  entry.dependencies = entry.extendsPluginId ? ["sourcing"] : [];
  const bytes = Buffer.from(JSON.stringify(manifest) + "\n");
  entry.bundleSha256 = sha(bytes); entry.bundleByteLength = bytes.length;
  const base = "/trusted-catalog/plugin-modules/" + entry.bundleSha256;
  files.set(base, bytes);
  for (const [path, hex] of Object.entries(fixture.bundle.contents)) files.set(base + "/" + path.split("/").map(encodeURIComponent).join("/"), Buffer.from(hex as string, "hex"));
  const component = { sha256: entry.componentSha256, byteLength: 4096 }, descriptor = { sha256: entry.descriptorByteSha256, byteLength: 15 };
  rows.push(entry); packages.push({ pluginId: id, packageId: entry.packageId, version: entry.version, role: entry.extendsPluginId ? "extension" : "plugin", component, descriptor, pluginModule: { sha256: entry.bundleSha256, byteLength: bytes.length } });
  producers.push({ pluginId: id, packageId: entry.packageId, component, descriptor });
}
const selectedClosure = rows.map(({pluginId, packageId, version}) => ({pluginId, packageId, version}));
const bundleBytes = Buffer.from(JSON.stringify({ profiles: [{id: profileId, generationId, selectedClosure}], packages }));
const record = { profileId, generationId, bundle: { sha256: sha(bundleBytes), byteLength: bundleBytes.length } };
const generation = { profileId, generationId, packages: producers };
const index = { schema: "semio.os.plugin-module-index/v1", generationId, modules: rows };
const get = async (path: string) => { const bytes = files.get(path); assert.ok(bytes); return bytes; };
assert.equal(Buffer.from(await crypto.subtle.digest("SHA-256", bundleBytes)).toString("hex"), record.bundle.sha256);
assert.equal((await verifyEvidence(record, generation, bundleBytes, index, get)).ok, true);
const rootRows = rows.filter(row => !row.pluginId.startsWith("sourcing-module-"));
const rootBytes = Buffer.from(JSON.stringify({ profiles: [{id: profileId, generationId, selectedClosure: selectedClosure.filter(row => !row.pluginId.startsWith("sourcing-module-"))}], packages: packages.filter(row => !row.pluginId.startsWith("sourcing-module-")) }));
const rootRecord = { ...record, bundle: { sha256: sha(rootBytes), byteLength: rootBytes.length } };
const rootGeneration = { ...generation, packages: producers.filter(row => !row.pluginId.startsWith("sourcing-module-")) };
const rootIndex = { ...index, modules: rootRows };
const rootResult = await verifyEvidence(rootRecord, rootGeneration, rootBytes, rootIndex, get);
assert.equal(rootResult.verifiedSourcingExtensionClaims.length, 0);
assert.equal(rootResult.missingSourcingExtensionClaims.length, 3);
await assert.rejects(verifyEvidence(rootRecord, rootGeneration, rootBytes, rootIndex, get, true));
assert.equal((await verifyEvidence(record, generation, bundleBytes, index, get, true)).verifiedSourcingExtensionClaims.length, 3);
for (const mutate of [
  (x: any) => x.generationId = "b".repeat(64),
  (x: any) => x.modules.find((r: any) => r.pluginId === "sourcing-module-beams").extendsPluginId = null,
  (x: any) => x.modules.find((r: any) => r.pluginId === "sourcing").componentSha256 = "c".repeat(64),
  (x: any) => x.modules.pop(),
]) { const changed = structuredClone(index); mutate(changed); await assert.rejects(verifyEvidence(record, generation, bundleBytes, changed, get)); }
await assert.rejects(verifyEvidence(record, generation, bundleBytes, index, async path => { const data = await get(path); return path.includes("/") ? Buffer.concat([data, Buffer.from("x")]) : data; }));
console.log(JSON.stringify({ fixture: "hub-acceptance", passed: true, negativeCases: 6 }));
