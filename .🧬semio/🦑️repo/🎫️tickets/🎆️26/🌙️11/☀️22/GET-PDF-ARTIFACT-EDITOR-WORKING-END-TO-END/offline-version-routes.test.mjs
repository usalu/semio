import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { spawnSync } from "node:child_process";
import { readFile } from "node:fs/promises";
import { fileURLToPath } from "node:url";
import { createRequire } from "node:module";
import { test } from "node:test";
import { createVersionRegistry, makeVersionEnvelope, validVersionEnvelope, versionPaths, withVersionRoutes } from "./offline-version-routes.mjs";
import { makeSealedOfflineInventory } from "./offline-sealed-inventory.mjs";

const fixture = JSON.parse(await readFile(new URL("offline-version-routes-cases.json", import.meta.url), "utf8"));
const hash = value => createHash("sha256").update(JSON.stringify(value)).digest("hex");
const paths = Object.fromEntries(versionPaths.map(path => [decodeURIComponent(path).split("/").at(-1), path]));
const names = { bridge: paths["🌉️bridge.js"], receipt: paths["🧾️receipt.json"], shim: paths["🟨️.js"], component: paths["semio_hub_stdio_pdf_1_7_editor_prototype_component.js"], core: "/renderer-modules/pdf-editor.core.wasm.gz.bin" };
const origin = "https://pdf.inventory.invalid";
const schema = JSON.parse(await readFile(new URL("offline-version-routes.schema.json", import.meta.url), "utf8"));
const ajv = new (createRequire(import.meta.url)("ajv"))();
ajv.addSchema(schema, "version-routes");
const validateFixture = ajv.getSchema("version-routes#/definitions/fixture");
const validateEnvelope = ajv.getSchema("version-routes#/definitions/envelope");
function inventory(label) {
  const content = { schema: "semio.pdf.offline-release-inventory/v1", assets: versionPaths.map(url => ({ url, length: label.length, sha256: hash(label) })), coreRoutes: [], siteSha256: hash("site" + label), captureSha256: hash("capture" + label), componentSha256: hash("component" + label) };
  return { ...content, generation: hash(content) };
}
async function harness() {
  const releases = new Map(), pins = new Map(), bodies = new Map();
  for (const [label, token] of Object.entries(fixture.tokens)) {
    const source = inventory(label), envelope = await makeVersionEnvelope(source, token);
    releases.set(source.generation, envelope); pins.set(label, source.generation); bodies.set(source.generation, label);
  }
  const calls = [];
  const owner = { pinForClient: async client => pins.get(client), readVersionEnvelope: async generation => releases.get(generation), readVerified: async generation => bodies.has(generation) ? new Response(bodies.get(generation)) : null };
  const base = { route: async request => { calls.push(request.url); return new Response("base", { status: 201 }); } };
  return { runtime: withVersionRoutes({ origin, base, owner }), releases, pins, bodies, calls, owner, base };
}

test("four aliases resolve only under their pinned release and exact numeric query", async () => {
  assert.ok(validateFixture(fixture), JSON.stringify(validateFixture.errors));
  const h = await harness(), actual = [];
  for (const row of fixture.cases) {
    const response = await h.runtime.route({ url: origin + names[row.path] + row.query, method: row.method, mode: row.mode }, { clientId: row.client });
    const value = response.status === 503 ? null : await response.text();
    actual.push(value);
    assert.equal(value, row.expected, JSON.stringify(row));
  }
  assert.deepEqual(actual, fixture.cases.map(item => item.expected));
  const oracle = fileURLToPath(new URL("offline-version-routes-oracle.py", import.meta.url));
  const run = spawnSync("repo", ["tools", "exec", "--light", "python", "--", oracle], { input: JSON.stringify(fixture), encoding: "utf8" });
  assert.equal(run.status, 0, run.stderr);
  const match = run.stdout.split("\n").find(line => line.startsWith('["') || line.startsWith("[null"));
  assert.ok(match, run.stdout);
  assert.deepEqual(JSON.parse(match), actual);
  assert.equal(h.calls.length, 1);
  assert.match(h.calls[0], /\?h=aaaa/u);
});

test("version records bind exact inventory, metadata and canonical safe numeric ordinal", async () => {
  const source = inventory("old"), record = await makeVersionEnvelope(source, "101");
  assert.ok(validateEnvelope(record), JSON.stringify(validateEnvelope.errors));
  assert.equal(await validVersionEnvelope(record, source.generation), true);
  for (const token of ["", "0", "01", "-1", "+1", "1.0", "1e3", "9007199254740992", 101]) await assert.rejects(makeVersionEnvelope(source, token));
  assert.equal((await makeVersionEnvelope(source, "9007199254740991")).token, "9007199254740991");
  await assert.rejects(makeVersionEnvelope({ ...source, generation: "0".repeat(64) }, "101"), /mismatch/);
  await assert.rejects(makeVersionEnvelope({ ...source, schema: "other" }, "101"), /sealed inventory/);
  const bad = { ...record, token: "102" };
  assert.equal(await validVersionEnvelope(bad, source.generation), false);
  assert.equal(await validVersionEnvelope(record, "0".repeat(64)), false);
  assert.equal(await validVersionEnvelope({ ...record, routes: [...record.routes, record.routes[0]] }, source.generation), false);
  const h = await harness();
  h.releases.set(h.pins.get("old"), bad);
  assert.equal((await h.runtime.route({ url: origin + names.bridge + "?v=102", method: "GET", mode: "cors" }, { clientId: "old" })).status, 503);
  h.releases.delete(h.pins.get("fresh"));
  assert.equal((await h.runtime.route({ url: origin + names.bridge + "?v=202", method: "GET", mode: "cors" }, { clientId: "fresh" })).status, 503);
});

test("frozen out3 seals have exactly the declared four version assets", async () => {
  const generated = new URL("./🗑️generated/", import.meta.url), json = async name => JSON.parse(await readFile(new URL(name, generated), "utf8"));
  const site = fileURLToPath(new URL("out3", generated));
  const verified = await makeSealedOfflineInventory(site, await json("rel5-site-seal.json"), await json("rel5-coreproof.json"));
  const record = await makeVersionEnvelope(verified, "101");
  assert.equal(await validVersionEnvelope(record, verified.generation), true);
  assert.deepEqual(record.routes.map(row => row.asset), versionPaths);
  assert.equal(verified.coreRoutes.length, 3);
  for (const row of record.routes) assert.deepEqual(verified.assets.find(asset => asset.url === row.asset), { url: row.asset, length: row.length, sha256: row.sha256 });
});


test("generation custody rejects token reuse, rollback and rebinding without disturbing older pins", async () => {
  const registry = createVersionRegistry(), old = inventory("old"), fresh = inventory("fresh"), third = inventory("third");
  const first = await makeVersionEnvelope(old, "101"), second = await makeVersionEnvelope(fresh, "202");
  await registry.admit(old, "101"); await registry.admit(fresh, "202");
  assert.equal(registry.current().generation, second.generation);
  assert.equal((await registry.admit(old, "101")).generation, first.generation);
  assert.equal(registry.current().generation, second.generation);
  await assert.rejects(registry.admit(old, "303"), /already bound/);
  await assert.rejects(registry.admit(third, "202"), /increase/);
  await assert.rejects(registry.admit(third, "100"), /increase/);
  const returned = registry.read(old.generation); returned.token = "999";
  assert.equal(registry.read(old.generation).token, "101");
});

test("missing verified bytes and unpinned requests are refused without forwarding", async () => {
  const h = await harness();
  h.bodies.delete(h.pins.get("old"));
  assert.equal((await h.runtime.route({ url: origin + names.bridge + "?v=101", method: "GET", mode: "cors" }, { clientId: "old" })).status, 503);
  assert.equal((await h.runtime.route({ url: origin + names.bridge + "?v=101", method: "GET", mode: "cors" }, {})).status, 503);
  assert.equal(h.calls.length, 0);
});
