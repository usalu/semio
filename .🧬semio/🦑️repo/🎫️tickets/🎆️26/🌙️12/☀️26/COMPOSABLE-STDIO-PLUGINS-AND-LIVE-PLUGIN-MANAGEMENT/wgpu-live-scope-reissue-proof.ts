import assert from "node:assert/strict";
import { Database } from "bun:sqlite";
import Ajv2020 from "ajv/dist/2020";
import fixture from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🌐️browser-host/📇️hub-discovery/🧪️tests/♻️reissue.json" with { type: "json" };
import schema from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🌐️browser-host/📇️hub-discovery/🧬️schema/🔣️.json" with { type: "json" };
import { createWgpuHubDiscoveryV1, routeWgpuHubDiscoveryV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🌐️browser-host/📇️hub-discovery/🟦️.ts";

const hash = "a".repeat(64);
const row = (pluginId: string) => ({
  pluginId, packageId: "semio:" + pluginId, version: "0.1.0", bundleSha256: hash,
  componentSha256: hash, descriptorByteSha256: hash, receiptSha256: hash,
  dependencies: [], tags: [], dialectArtifactKinds: [], extendsPluginId: null,
  bundleByteLength: 100, entry: "index.js",
});
const catalog = { schema: "semio.os.plugin-module-index/v1", generationId: hash, modules: fixture.modules.map(row) };
const signal = new AbortController().signal;
let pluginIds = fixture.before;
let revision = "1".repeat(64);
let duringCatalog: (() => void) | undefined;
const owner = createWgpuHubDiscoveryV1({ pluginIds }, { catalog: async () => { duringCatalog?.(); return catalog; } }, async () => ({ pluginIds, revision }));
const request = (op: string, value: Record<string, any> = {}) => routeWgpuHubDiscoveryV1({ op, ...value }, owner, signal);
const oracle = new Ajv2020({ strict: false }).compile(schema.$defs.Snapshot);
const db = new Database(":memory:");
const project = db.query("SELECT items.value AS id FROM json_each(?) items JOIN json_each(?) allowed ON items.value = allowed.value ORDER BY items.key");
const expected = (ids: string[]) => project.all(JSON.stringify(fixture.modules), JSON.stringify(ids)).map(row => row.id);
const first = JSON.parse((await request("plugin-generation-scoped-discover"))!);
assert(oracle(first));
assert.deepEqual(first.plugins.map(row => row.pluginId), expected(fixture.before));
assert.equal((await owner.read(signal)).admissionId, first.admissionId);
pluginIds = fixture.after;
revision = "2".repeat(64);
await assert.rejects(request("plugin-generation-scoped-check", { pluginId: "stays", admissionId: first.admissionId }), /scope superseded/);
duringCatalog = () => { revision = "3".repeat(64); };
await assert.rejects(request("plugin-generation-scoped-discover"), /scope superseded/);
duringCatalog = undefined;
const second = JSON.parse((await request("plugin-generation-scoped-discover"))!);
assert.equal(second.generationId, first.generationId);
assert.notEqual(second.admissionId, first.admissionId);
assert(oracle(second));
assert.deepEqual(second.plugins.map(row => row.pluginId), expected(fixture.after));
db.close();
await assert.rejects(request("plugin-generation-scoped-check", { pluginId: "stays", admissionId: first.admissionId }));
await assert.rejects(request("plugin-generation-scoped-check", { pluginId: "old", admissionId: second.admissionId }));
assert.deepEqual(JSON.parse((await request("plugin-generation-scoped-check", { pluginId: "new", admissionId: second.admissionId }))!), { available: true });
const grant = JSON.parse((await request("plugin-generation-scoped-grant", { pluginIds: ["new"], admissionId: second.admissionId }))!);
await assert.rejects(request("plugin-generation-scoped-discover"));
assert(owner.release(grant.token));
await owner.replaceScope({ pluginIds: ["stays"] }, signal);
pluginIds = ["old"];
assert.deepEqual((await owner.read(signal)).plugins.map(row => row.pluginId), ["stays"]);
owner.close();
console.log("PASS actual host reissue, old admission refusal in the same Hub generation, publication lease, and explicit override");
