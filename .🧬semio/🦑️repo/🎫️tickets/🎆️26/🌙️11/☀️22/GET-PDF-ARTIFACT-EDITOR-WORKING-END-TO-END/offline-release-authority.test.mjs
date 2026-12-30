import assert from "node:assert/strict";
import { createHash, webcrypto } from "node:crypto";
import { createRequire } from "node:module";
import { readFile } from "node:fs/promises";
import { spawnSync } from "node:child_process";
import { fileURLToPath } from "node:url";
import { test } from "node:test";
import { prepareReleaseAuthority } from "./offline-release-authority.mjs";
import { makeSealedOfflineInventory } from "./offline-sealed-inventory.mjs";
import { makeVersionEnvelope } from "./offline-version-routes.mjs";
import { createBrowserOfflineOwner } from "./offline-browser-owner.mjs";
import { createOfflineRuntime } from "./offline-worker-draft.mjs";
import { IDBFactory, FakeCaches, FakeLocks } from "./offline-browser-owner-fakes.mjs";

const read = async name => JSON.parse(await readFile(new URL(name, import.meta.url), "utf8"));
const fixture = await read("offline-release-authority-cases.json"), schema = await read("offline-release-authority.schema.json");
const validate = new (createRequire(import.meta.url)("ajv"))().compile(schema);
const encoded = value => new TextEncoder().encode(JSON.stringify(value));
const make = async name => { const row = fixture.records[name]; return prepareReleaseAuthority({ trustedBootstrapTuple: row.head, origin: fixture.origin, inventoryBytes: encoded(row.inventory) }); };

test("trusted bootstrap tuple binds exact origin, canonical bytes, generation and token", async () => {
  const actual = [];
  for (const row of fixture.cases) {
    const source = fixture.records[row.record], head = { ...source.head, ...row.headPatch };
    if (!row.headPatch) assert.ok(validate(head), JSON.stringify(validate.errors));
    const inventory = fixture.records[row.inventoryFrom ?? row.record].inventory;
    const candidate = new TextEncoder().encode(JSON.stringify(inventory) + (row.suffix ?? ""));
    let value;
    try { await prepareReleaseAuthority({ trustedBootstrapTuple: head, origin: row.origin ?? fixture.origin, inventoryBytes: candidate }); value = "accept"; }
    catch { value = "reject"; }
    assert.equal(value, row.expect, row.name); actual.push(value);
  }
  const oracle = fileURLToPath(new URL("offline-release-authority-oracle.py", import.meta.url));
  const run = spawnSync("repo", ["tools", "exec", "--light", "python", "--", oracle], { input: JSON.stringify(fixture), encoding: "utf8" });
  assert.equal(run.status, 0, run.stderr);
  const line = run.stdout.split("\n").find(value => value.startsWith('{"preflight"'));
  assert.ok(line, run.stdout); const expected = JSON.parse(line);
  assert.deepEqual(expected.preflight, actual);
  assert.deepEqual(expected.transitions, fixture.transitions.map(item => item.accept));
});

test("bound callbacks refuse changed inventory and envelope before owner persistence", async () => {
  const authority = await make("old"), record = fixture.records.old;
  assert.equal(await authority.verifyManifest(record.inventory), true);
  assert.equal(await authority.authorizeManifest(fixture.records.fresh.inventory), false);
  const changed = structuredClone(authority.envelope); changed.token = "999";
  assert.equal(await authority.authorizeVersionEnvelope(record.inventory, changed), false);
  await assert.rejects(authority.versionForManifest(fixture.records.fresh.inventory), /unauthorized/);
  const inventory = structuredClone(authority.inventory); inventory.generation = "0".repeat(64);
  assert.equal(await authority.authorizeManifest(inventory), false);
  const indexedDB = new IDBFactory(), caches = new FakeCaches(), locks = new FakeLocks();
  const owner = await createBrowserOfflineOwner({ indexedDB, caches, locks, crypto: webcrypto, origin: fixture.origin, databaseName: "authority-reject", cachePrefix: "authority-reject:", maxAssetBytes: 4096,
    authorizeManifest: authority.authorizeManifest, versionForManifest: authority.versionForManifest, authorizeVersionEnvelope: authority.authorizeVersionEnvelope, authorizeRecovery: async () => true, mimeTypeForPath: () => "application/octet-stream" });
  await assert.rejects(owner.begin(fixture.records.fresh.inventory), /unverified manifest/);
  assert.deepEqual(await caches.keys(), []); assert.equal(await owner.pinForClient("unknown"), null);
  await owner.closeDatabase();
});

test("transactional owner rejects old/equal replay and concurrent late lower publication", async () => {
  const indexedDB = new IDBFactory(), caches = new FakeCaches(), locks = new FakeLocks();
  const owners = {};
  for (const name of ["old", "fresh", "newest"]) {
    const authority = await make(name);
    owners[name] = await createBrowserOfflineOwner({ indexedDB, caches, locks, crypto: webcrypto, origin: fixture.origin, databaseName: "authority-replay", cachePrefix: "authority-replay:", maxAssetBytes: 4096,
      authorizeManifest: authority.authorizeManifest, versionForManifest: authority.versionForManifest, authorizeVersionEnvelope: authority.authorizeVersionEnvelope, authorizeRecovery: async () => true, mimeTypeForPath: () => "application/octet-stream" });
  }
  const stage = async name => { const owner = owners[name], row = fixture.records[name], token = await owner.begin(row.inventory); for (const asset of row.inventory.assets) await owner.stage(token, asset, new Response(row.files[asset.url]).body); return token; };
  const old = await stage("old"); await owners.old.commit(old);
  const oldGeneration = fixture.records.old.inventory.generation;
  assert.equal(await owners.old.pinNavigation({ resultingClientId: "old-tab" }), oldGeneration);
  const fresh = await stage("fresh"), newest = await stage("newest");
  await owners.newest.commit(newest);
  await assert.rejects(owners.fresh.commit(fresh), /replay/);
  assert.equal(await owners.fresh.cancel(fresh), true);
  await assert.rejects(owners.old.begin(fixture.records.old.inventory), /replay/);
  await assert.rejects(owners.fresh.begin(fixture.records.fresh.inventory), /replay/);
  assert.equal(await owners.old.pinForClient("old-tab"), oldGeneration);
  const root = await owners.old.readVerified(oldGeneration, "/"); assert.equal(await root.text(), fixture.records.old.files["/"]);
  const active = await owners.newest.pinNavigation({ resultingClientId: "new-tab" });
  assert.equal(active, fixture.records.newest.inventory.generation);
  const versionless = await createBrowserOfflineOwner({ indexedDB, caches, locks, crypto: webcrypto, origin: fixture.origin, databaseName: "authority-replay", cachePrefix: "authority-replay:", maxAssetBytes: 4096, authorizeManifest: async () => true, authorizeRecovery: async () => true, mimeTypeForPath: () => "application/octet-stream" });
  await assert.rejects(versionless.begin(fixture.records.fresh.inventory), /replay/);
  await versionless.closeDatabase();
  for (const owner of Object.values(owners)) await owner.closeDatabase();
});


test("trusted preflight binds worker admission and a corrupt update preserves old pin", async () => {
  const indexedDB = new IDBFactory(), caches = new FakeCaches(), locks = new FakeLocks();
  const makeOwner = async name => {
    const authority = await make(name);
    const owner = await createBrowserOfflineOwner({ indexedDB, caches, locks, crypto: webcrypto, origin: fixture.origin, databaseName: "authority-worker", cachePrefix: "authority-worker:", maxAssetBytes: 4096,
      authorizeManifest: authority.authorizeManifest, versionForManifest: authority.versionForManifest, authorizeVersionEnvelope: authority.authorizeVersionEnvelope, authorizeRecovery: async () => true, mimeTypeForPath: () => "application/octet-stream" });
    const record = fixture.records[name]; let corrupt = false;
    const runtime = createOfflineRuntime({ origin: fixture.origin, owner, verifyManifest: authority.verifyManifest, clock: { now: () => 0 }, fetchStatic: async request => {
      const path = new URL(request.url).pathname, body = record.files[path];
      return new Response(corrupt && path === "/index.html" ? "corrupt" : body);
    } });
    return { authority, owner, runtime, setCorrupt: () => { corrupt = true; } };
  };
  const old = await makeOwner("old");
  await old.runtime.install(old.authority.inventory, { deadline: 100 });
  const navigation = { url: fixture.origin + "/", method: "GET", mode: "navigate" };
  const first = await old.runtime.route(navigation, { resultingClientId: "old-tab" });
  assert.equal(await first.text(), fixture.records.old.files["/"]);
  const fresh = await makeOwner("fresh"); fresh.setCorrupt();
  await assert.rejects(fresh.runtime.install(fresh.authority.inventory, { deadline: 100 }), /integrity|length/);
  const oldGeneration = fixture.records.old.inventory.generation;
  assert.equal(await old.owner.pinForClient("old-tab"), oldGeneration);
  assert.equal(await (await old.owner.readVerified(oldGeneration, "/")).text(), fixture.records.old.files["/"]);
  const next = await old.owner.pinNavigation({ clientId: "old-tab", resultingClientId: "reloaded", update: true, safe: true });
  assert.equal(next, oldGeneration);
  await fresh.owner.closeDatabase(); await old.owner.closeDatabase();
});


test("even an authorized digest cannot bless noncanonical or oversized inventory bytes", async () => {
  const row = fixture.records.old, text = JSON.stringify(row.inventory) + " ", raw = new TextEncoder().encode(text);
  const head = { ...row.head, inventorySha256: createHash("sha256").update(raw).digest("hex") };
  await assert.rejects(prepareReleaseAuthority({ trustedBootstrapTuple: head, origin: fixture.origin, inventoryBytes: raw }), /identity mismatch/);
  await assert.rejects(prepareReleaseAuthority({ trustedBootstrapTuple: row.head, origin: fixture.origin, inventoryBytes: encoded(row.inventory), maximumBytes: 2_000_001 }), /too large/);
  await assert.rejects(prepareReleaseAuthority({ trustedBootstrapTuple: row.head, origin: "http://pdf.inventory.invalid", inventoryBytes: encoded(row.inventory) }), /origin mismatch/);
});


test("the preflight binds a synthetic trusted tuple to frozen out3 inventory", async () => {
  const generated = new URL("./🗑️generated/", import.meta.url), readGenerated = async name => JSON.parse(await readFile(new URL(name, generated), "utf8"));
  const inventory = await makeSealedOfflineInventory(fileURLToPath(new URL("out3", generated)), await readGenerated("rel5-site-seal.json"), await readGenerated("rel5-coreproof.json"));
  const envelope = await makeVersionEnvelope(inventory, "101"), raw = encoded(inventory);
  const head = { schema: "semio.pdf.static-release-trust/v1", origin: fixture.origin, inventorySha256: createHash("sha256").update(raw).digest("hex"), generation: inventory.generation, siteSha256: inventory.siteSha256, captureSha256: inventory.captureSha256, componentSha256: inventory.componentSha256, token: "101", versionEnvelopeGeneration: envelope.generation };
  const authority = await prepareReleaseAuthority({ trustedBootstrapTuple: head, origin: fixture.origin, inventoryBytes: raw });
  assert.equal(await authority.verifyManifest(inventory), true);
  assert.equal(authority.envelope.generation, envelope.generation);
});
