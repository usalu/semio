import assert from "node:assert/strict";
import { createHash, webcrypto } from "node:crypto";
import { readFile } from "node:fs/promises";
import { spawnSync } from "node:child_process";
import { fileURLToPath } from "node:url";
import { test } from "node:test";
import { createBrowserOfflineOwner } from "./offline-browser-owner.mjs";
import { createOfflineRuntime } from "./offline-worker-draft.mjs";

import { IDBFactory, FakeCaches, FakeLocks } from "./offline-browser-owner-fakes.mjs";
const fixture = JSON.parse(await readFile(new URL("offline-durable-cases.json", import.meta.url), "utf8"));
const sha = data => createHash("sha256").update(data).digest("hex");
const manifests = Object.fromEntries(Object.entries(fixture.releases).map(([generation, files]) => [generation, { generation, assets: Object.entries(files).map(([url, data]) => ({ url, length: Buffer.byteLength(data), sha256: sha(data) })) }]));
async function harness(name) {
  const indexedDB = new IDBFactory(), caches = new FakeCaches(), locks = new FakeLocks();
  const config = { indexedDB, caches, locks, crypto: webcrypto, origin: "https://pdf.inventory.invalid", databaseName: name, cachePrefix: name + ":", maxAssetBytes: 1024, authorizeRecovery: async proof => proof === "exclusive-recovery", authorizeManifest: async manifest => Object.values(manifests).some(known => JSON.stringify(known) === JSON.stringify(manifest)), mimeTypeForPath: path => path.endsWith(".js") ? "text/javascript" : "text/html" };
  return { indexedDB, caches, locks, config, owner: await createBrowserOfflineOwner(config) };
}
async function evaluate(scenario) {
  const h = await harness("case-" + scenario.name.replaceAll(" ", "-")), leases = new Map(), aliases = new Map(); let owner = h.owner;
  const actual = [];
  for (const { op, args, expect } of scenario.steps) {
    let value;
    if (op === "begin") { const token = await owner.begin(manifests[args[0]]); leases.set(args[0], token); aliases.set(args[0], h.config.cachePrefix + token); value = true; }
    else if (op === "stage") { const [gen, path] = args, asset = manifests[gen].assets.find(row => row.url === path); await owner.stage(leases.get(gen), asset, new Response(fixture.releases[gen][path]).body); value = true; }
    else if (op === "commit" || op === "crash") {
      try { if (op !== "crash" || args[1] === "after-publish") await owner.commit(leases.get(args[0])); value = op === "commit"; } catch { value = false; }
    } else if (op === "restart") { await owner.closeDatabase(); owner = await createBrowserOfflineOwner(h.config); value = await owner.recover("exclusive-recovery"); leases.clear(); }
    else if (op === "cancel") value = await owner.cancel(leases.get(args[0]));
    else if (op === "pin") value = await owner.pinNavigation({ resultingClientId: args[0], clientId: args[1], update: args[2], safe: args[3] });
    else if (op === "read") { const gen = await owner.pinForClient(args[0]), result = gen ? await owner.readVerified(gen, args[1]) : null; value = result ? await result.text() : null; }
    else if (op === "lose") value = await (await h.caches.open(aliases.get(args[0]))).delete(h.config.origin + args[1]);
    else if (op === "close") value = await owner.close(args[0]);
    else if (op === "evict") value = await owner.evict(args[0]);
    else throw new Error("unknown operation " + op);
    assert.deepEqual(value, expect, scenario.name + " " + op + " " + JSON.stringify(args)); actual.push(value);
  }
  await owner.closeDatabase(); return actual;
}

test("IndexedDB adapter agrees with neutral release vectors and SQLite oracle", async () => {
  const actual = [];
  for (const scenario of fixture.cases) actual.push(await evaluate(scenario));
  const path = fileURLToPath(new URL("offline-durable-oracle.py", import.meta.url));
  const run = spawnSync("repo", ["tools", "exec", "--light", "python", "--", path], { input: JSON.stringify(fixture), encoding: "utf8" });
  assert.equal(run.status, 0, run.stderr);
  const line = run.stdout.split("\n").find(value => value.startsWith("[["));
  assert.ok(line, run.stdout); assert.deepEqual(JSON.parse(line), actual);
});

test("admission verifies bytes, deadline, recovery authority and owner metadata", async () => {
  const h = await harness("failures"), o = h.owner, token = await o.begin(manifests.one), asset = manifests.one.assets[0];
  await assert.rejects(o.begin(manifests.one), /already owned/);
  await assert.rejects(o.stage(token, asset, new Response("wrong").body), /length|integrity/);
  const aborted = new AbortController(); aborted.abort();
  await assert.rejects(o.stage(token, asset, new Response(fixture.releases.one[asset.url]).body, { signal: aborted.signal }), /abort|cancel/);
  await assert.rejects(o.commit(token, { deadline: 1, clock: { now: () => 1 } }), /deadline/);
  await assert.rejects(o.recover("no authority"), /authority/);
  assert.equal(await o.cancel(token), true);
  await assert.rejects(o.stage(token, asset, new Response(fixture.releases.one[asset.url]).body), /foreign/);
  await o.closeDatabase();
});

test("a blocked asset stream does not hold the static metadata lock", async () => {
  const h = await harness("nonblocking"), o = h.owner, token = await o.begin(manifests.one), asset = manifests.one.assets[0];
  let release, started; const startedPromise = new Promise(resolve => { started = resolve; });
  const stream = new ReadableStream({ start(controller) { release = () => { controller.enqueue(new TextEncoder().encode(fixture.releases.one[asset.url])); controller.close(); }; started(); } });
  const staging = o.stage(token, asset, stream); await startedPromise;
  const other = await Promise.race([o.begin(manifests.two), new Promise((_, reject) => setTimeout(() => reject(new Error("metadata lock blocked")), 1000))]);
  assert.ok(other); release(); await staging;
  await o.cancel(token); await o.cancel(other); await o.closeDatabase();
});


test("cancel interrupts an outstanding stream and leaves no ready asset", async () => {
  const h = await harness("interrupt"), o = h.owner, token = await o.begin(manifests.one), asset = manifests.one.assets[0];
  let started; const active = new Promise(resolve => { started = resolve; });
  const stream = new ReadableStream({ pull() { started(); return new Promise(() => {}); } }, { highWaterMark: 0 });
  const abort = new AbortController(), work = o.stage(token, asset, stream, { signal: abort.signal });
  await active; abort.abort();
  await assert.rejects(Promise.race([work, new Promise((_, reject) => setTimeout(() => reject(new Error("stream did not cancel")), 1000))]), /cancel|abort/i);
  await assert.rejects(o.commit(token), /incomplete/);
  assert.equal(await o.cancel(token), true); await o.closeDatabase();
});

test("existing worker uses native-API adapter and preserves MIME, pins and unavailable behavior", async () => {
  const indexedDB = new IDBFactory(), caches = new FakeCaches(), locks = new FakeLocks(), origin = "https://pdf.inventory.invalid", path = "/renderer-modules/core.js";
  const make = label => { const content = { version: 1, assets: [["/", "html " + label], ["/index.html", "html " + label], [path, "core " + label]].map(([url, bytes]) => ({ url, length: Buffer.byteLength(bytes), sha256: sha(bytes) })) }; return { ...content, generation: sha(JSON.stringify(content)) }; };
  const one = make("one"), two = make("two"); let source = new Map(), network = 0;
  const owner = await createBrowserOfflineOwner({ indexedDB, caches, locks, crypto: webcrypto, origin, databaseName: "worker", cachePrefix: "worker:", maxAssetBytes: 1024, authorizeRecovery: async () => true, authorizeManifest: async manifest => [one.generation, two.generation].includes(manifest.generation), mimeTypeForPath: path => path.endsWith(".js") ? "text/javascript" : "text/html" });
  const runtime = createOfflineRuntime({ origin, owner, fetchStatic: async request => { network++; return new Response(source.get(new URL(request.url).pathname)); }, verifyManifest: async manifest => { const { generation, ...content } = manifest; return sha(JSON.stringify(content)) === generation; }, clock: { now: () => 0 } });
  const select = label => { source = new Map([["/", "html " + label], ["/index.html", "html " + label], [path, "core " + label]]); };
  const req = (url, mode = "cors", method = "GET") => ({ url: origin + url, method, mode });
  select("one"); await runtime.install(one, { deadline: 100 });
  assert.equal(await (await runtime.route(req("/", "navigate"), { resultingClientId: "old" })).text(), "html one");
  select("two"); await runtime.install(two, { deadline: 100 });
  assert.equal(await (await runtime.route(req("/", "navigate"), { clientId: "old", resultingClientId: "new", update: true, safe: true })).text(), "html two");
  const original = await runtime.route(req(path), { clientId: "old" });
  assert.equal(original.headers.get("content-type"), "text/javascript"); assert.equal(await original.text(), "core one");
  const head = await runtime.route(req(path, "cors", "HEAD"), { clientId: "new" });
  assert.equal(head.status, 200); assert.equal(head.body, null); assert.equal(head.headers.get("content-type"), "text/javascript");
  const before = network, firstCache = (await caches.keys()).find(name => name.endsWith("candidate-1"));
  await (await caches.open(firstCache)).delete(origin + "/index.html");
  assert.equal((await runtime.route(req(path), { clientId: "old" })).status, 503);
  assert.equal(await (await runtime.route(req(path), { clientId: "new" })).text(), "core two");
  assert.equal(network, before); await owner.closeDatabase();
});


test("recovery fences new candidates without holding the metadata lock over Cache Storage", async () => {
  const h = await harness("recovery-fence"), o = h.owner;
  const first = await o.begin(manifests.one);
  for (const asset of manifests.one.assets) await o.stage(first, asset, new Response(fixture.releases.one[asset.url]).body);
  await o.commit(first);
  assert.equal(await o.pinNavigation({ resultingClientId: "old" }), "one");
  const pending = await o.begin(manifests.two);
  let release, reached;
  const started = new Promise(resolve => { reached = resolve; }), gate = new Promise(resolve => { release = resolve; });
  const keys = h.caches.keys.bind(h.caches);
  h.caches.keys = async () => { reached(); await gate; return keys(); };
  const recovery = o.recover("exclusive-recovery"); await started;
  await assert.rejects(o.begin(manifests.two), /recovery in progress/);
  assert.equal(await o.pinForClient("old"), "one");
  release(); assert.equal(await recovery, 1);
  assert.equal(await o.cancel(pending), false);
  const next = await o.begin(manifests.two); assert.ok(next);
  await o.cancel(next); await o.closeDatabase();
});

test("two owner instances cannot bind the same resulting client to different generations", async () => {
  const h = await harness("pin-race"), old = h.owner;
  for (const gen of ["one", "two"]) {
    const token = await old.begin(manifests[gen]);
    for (const asset of manifests[gen].assets) await old.stage(token, asset, new Response(fixture.releases[gen][asset.url]).body);
    await old.commit(token);
    if (gen === "one") assert.equal(await old.pinNavigation({ resultingClientId: "old" }), "one");
  }
  const other = await createBrowserOfflineOwner(h.config);
  const pins = await Promise.all([old.pinNavigation({ clientId: "old", resultingClientId: "same", update: false }), other.pinNavigation({ clientId: "old", resultingClientId: "same", update: true, safe: true })]);
  assert.equal(pins.filter(Boolean).length, 1);
  assert.equal(await old.pinForClient("same"), pins.find(Boolean));
  await other.closeDatabase(); await old.closeDatabase();
});


test("cancel during cache verification fences stale publication", async () => {
  const h = await harness("commit-cancel"), o = h.owner, token = await o.begin(manifests.one);
  for (const asset of manifests.one.assets) await o.stage(token, asset, new Response(fixture.releases.one[asset.url]).body);
  let release, reached;
  const started = new Promise(resolve => { reached = resolve; }), gate = new Promise(resolve => { release = resolve; });
  const keys = h.caches.keys.bind(h.caches);
  h.caches.keys = async () => { reached(); await gate; return keys(); };
  const pending = o.commit(token); await started;
  assert.equal(await o.cancel(token), true);
  release(); await assert.rejects(pending, /incomplete|retired/);
  assert.equal(await o.pinNavigation({ resultingClientId: "new" }), null);
  await o.closeDatabase();
});


test("reads census metadata but hash only requested bodies, and refuse eviction or tampering", async () => {
  const h = await harness("census"), original = h.owner; await original.closeDatabase();
  let hashes = 0;
  const countedCrypto = { subtle: { digest: (...args) => { hashes++; return webcrypto.subtle.digest(...args); } } };
  const o = await createBrowserOfflineOwner({ ...h.config, crypto: countedCrypto });
  const token = await o.begin(manifests.one);
  for (const asset of manifests.one.assets) await o.stage(token, asset, new Response(fixture.releases.one[asset.url]).body);
  await o.commit(token); assert.equal(await o.pinNavigation({ resultingClientId: "client" }), "one");
  hashes = 0;
  assert.equal(await (await o.readVerified("one", "/code.js")).text(), "code-one");
  assert.equal(hashes, 1);
  const cache = await h.caches.open(h.config.cachePrefix + token), rootKey = h.config.origin + "/index.html", codeKey = h.config.origin + "/code.js";
  const index = await cache.match(rootKey), originalCode = await cache.match(codeKey);
  const badMeta = new Headers(index.headers); badMeta.set("x-semio-sha256", "0".repeat(64));
  await cache.put(rootKey, new Response(fixture.releases.one["/index.html"], { headers: badMeta }));
  assert.equal(await o.readVerified("one", "/code.js"), null);
  await cache.put(rootKey, index);
  await cache.put(codeKey, new Response("x".repeat("code-one".length), { headers: originalCode.headers }));
  assert.equal(await o.readVerified("one", "/code.js"), null);
  assert.equal(await (await o.readVerified("one", "/index.html")).text(), "html-one");
  await cache.delete(rootKey);
  assert.equal(await o.readVerified("one", "/code.js"), null);
  await o.closeDatabase();
});

test("a cache mutation after match cannot change the already verified response", async () => {
  const h = await harness("census-race"), o = h.owner, token = await o.begin(manifests.one);
  for (const asset of manifests.one.assets) await o.stage(token, asset, new Response(fixture.releases.one[asset.url]).body);
  await o.commit(token);
  const cache = await h.caches.open(h.config.cachePrefix + token), codeKey = h.config.origin + "/code.js", match = cache.match.bind(cache);
  let changed = false;
  cache.match = async key => {
    const response = await match(key);
    if (!changed && key === codeKey && response) {
      changed = true;
      await cache.put(key, new Response("x".repeat("code-one".length), { headers: response.headers }));
    }
    return response;
  };
  assert.equal(await (await o.readVerified("one", "/code.js")).text(), "code-one");
  assert.equal(await o.readVerified("one", "/code.js"), null);
  await o.closeDatabase();
});
